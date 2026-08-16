import json
import os
import logging
from typing import Dict, Any, List
from fastapi import FastAPI, Request, Depends, HTTPException, WebSocket, WebSocketDisconnect
from fastapi.responses import HTMLResponse
from fastapi.staticfiles import StaticFiles
from fastapi.templating import Jinja2Templates

from auth import get_current_user, get_api_key_user, get_basic_or_api_key_user, generate_api_key, list_api_keys, revoke_api_key
from models import PlayerSyncPayload, WagonItem, RemoveWagonItemRequest, GenericResponse

# Configure logging
logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

app = FastAPI(title="Game Master Sync Server")

from fastapi.middleware.cors import CORSMiddleware

app.add_middleware(
    CORSMiddleware,
    allow_origin_regex=r".*",
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Set up templates
# Assuming this file is run from the `server` directory
BASE_DIR = os.path.dirname(os.path.abspath(__file__))
templates = Jinja2Templates(directory=os.path.join(BASE_DIR, "templates"))

PLAYERS_DATA_DIR = os.path.join(BASE_DIR, "data", "players")

import threading
import time
import shutil

state_lock = threading.Lock()

def load_state() -> Dict[str, Any]:
    state = {}
    with state_lock:
        if os.path.exists(PLAYERS_DATA_DIR):
            for player_name in os.listdir(PLAYERS_DATA_DIR):
                player_dir = os.path.join(PLAYERS_DATA_DIR, player_name)
                state_file = os.path.join(player_dir, "state.json")
                if os.path.isdir(player_dir) and os.path.exists(state_file):
                    try:
                        with open(state_file, "r", encoding="utf-8") as f:
                            state[player_name] = json.load(f)
                    except Exception as e:
                        logger.error(f"Error loading state for {player_name}: {e}")
    return state

def save_player_state(player_name: str, data: Dict[str, Any]):
    # Note: caller should hold state_lock if doing read-modify-write
    player_dir = os.path.join(PLAYERS_DATA_DIR, player_name)
    os.makedirs(player_dir, exist_ok=True)
    state_file = os.path.join(player_dir, "state.json")
    try:
        with open(state_file, "w", encoding="utf-8") as f:
            json.dump(data, f, ensure_ascii=False, indent=2)
    except Exception as e:
        logger.error(f"Error saving state for {player_name}: {e}")

WAGON_FILE = os.path.join(BASE_DIR, "data", "wagon.json")

def load_wagon() -> List[Dict[str, Any]]:
    with state_lock:
        if os.path.exists(WAGON_FILE):
            try:
                with open(WAGON_FILE, "r", encoding="utf-8") as f:
                    return json.load(f)
            except Exception as e:
                logger.error(f"Error loading wagon state: {e}")
    return []

def save_wagon(data: List[Dict[str, Any]]):
    with state_lock:
        os.makedirs(os.path.join(BASE_DIR, "data"), exist_ok=True)
        try:
            with open(WAGON_FILE, "w", encoding="utf-8") as f:
                json.dump(data, f, ensure_ascii=False, indent=2)
        except Exception as e:
            logger.error(f"Error saving wagon state: {e}")

class ConnectionManager:
    def __init__(self):
        self.active_connections: Dict[str, List[WebSocket]] = {}
        self.gm_connections: List[WebSocket] = []

    async def connect(self, websocket: WebSocket, player_name: str = None):
        await websocket.accept()
        if player_name:
            if player_name not in self.active_connections:
                self.active_connections[player_name] = []
            self.active_connections[player_name].append(websocket)
        else:
            self.gm_connections.append(websocket)

    def disconnect(self, websocket: WebSocket, player_name: str = None):
        if player_name and player_name in self.active_connections:
            if websocket in self.active_connections[player_name]:
                self.active_connections[player_name].remove(websocket)
        elif websocket in self.gm_connections:
            self.gm_connections.remove(websocket)

    async def broadcast_to_gms(self, message: dict):
        for connection in self.gm_connections:
            try:
                await connection.send_json(message)
            except Exception:
                pass

    async def broadcast_to_all(self, message: dict):
        all_connections = self.gm_connections.copy()
        for conns in self.active_connections.values():
            all_connections.extend(conns)
        for connection in all_connections:
            try:
                await connection.send_json(message)
            except Exception:
                pass

manager = ConnectionManager()


@app.post("/api/sync", response_model=GenericResponse)
async def sync_player_state(payload: PlayerSyncPayload):
    """
    Receives JSON payload from the game client and updates the player state.
    Note: We aren't requiring auth for sync yet, so clients can easily push data.
    """
    try:
        data = payload.model_dump()
        player_name = payload.name
            
        if player_name == "test_ping":
            return GenericResponse(status="success", message="Pong!")
            
        with state_lock:
            data["_last_sync"] = time.time()
            save_player_state(player_name, data)
        
        logger.info(f"Successfully synced state for player: {player_name}")
        return GenericResponse(status="success", message=f"State updated for {player_name}")
    except Exception as e:
        logger.error(f"Sync failed: {e}")
        raise HTTPException(status_code=400, detail=str(e))

import uuid

@app.get("/api/wagon", response_model=List[WagonItem])
async def get_wagon_state():
    return load_wagon()

@app.post("/api/wagon/add", response_model=GenericResponse)
async def add_to_wagon(item: WagonItem):
    try:
        item_dict = item.model_dump()
        if not item_dict.get("item_id"):
            item_dict["item_id"] = str(uuid.uuid4())
            
        wagon = load_wagon()
        wagon.append(item_dict)
        save_wagon(wagon)
        
        await manager.broadcast_to_all({
            "type": "wagon_update",
            "items": wagon
        })
        return GenericResponse(status="success")
    except Exception as e:
        logger.error(f"Add to wagon failed: {e}")
        raise HTTPException(status_code=400, detail=str(e))

@app.post("/api/wagon/remove", response_model=GenericResponse)
async def remove_from_wagon(request_data: RemoveWagonItemRequest):
    try:
        item_id = request_data.item_id
        
        with state_lock:
            # We must load, modify, and save within the same lock to prevent cloning
            wagon = []
            if os.path.exists(WAGON_FILE):
                try:
                    with open(WAGON_FILE, "r", encoding="utf-8") as f:
                        wagon = json.load(f)
                except Exception:
                    pass
            
            found_item = None
            for i, item in enumerate(wagon):
                if item.get("item_id") == item_id:
                    found_item = wagon.pop(i)
                    break
                    
            if not found_item:
                raise HTTPException(status_code=404, detail="Item not found or already taken")
                
            os.makedirs(os.path.join(BASE_DIR, "data"), exist_ok=True)
            with open(WAGON_FILE, "w", encoding="utf-8") as f:
                json.dump(wagon, f, ensure_ascii=False, indent=2)
                
        await manager.broadcast_to_all({
            "type": "wagon_update",
            "items": wagon
        })
        
        return GenericResponse(status="success", item=found_item)
    except HTTPException:
        raise
    except Exception as e:
        logger.error(f"Remove from wagon failed: {e}")
        raise HTTPException(status_code=400, detail=str(e))


@app.websocket("/ws/sync/{player_name}")
async def websocket_sync(websocket: WebSocket, player_name: str):
    await manager.connect(websocket, player_name)
    try:
        while True:
            data = await websocket.receive_json()
            if player_name == "test_ping":
                await websocket.send_json({"status": "success", "message": "Pong!"})
                continue
            
            with state_lock:
                data["_last_sync"] = time.time()
                save_player_state(player_name, data)
            
            # Broadcast to GMs that this player updated
            await manager.broadcast_to_gms({
                "type": "player_update",
                "player": player_name,
                "data": data
            })
    except WebSocketDisconnect:
        manager.disconnect(websocket, player_name)
    except Exception as e:
        logger.error(f"WebSocket error for {player_name}: {e}")
        manager.disconnect(websocket, player_name)


@app.websocket("/ws/gm")
async def websocket_gm(websocket: WebSocket):
    await manager.connect(websocket, player_name=None)
    try:
        while True:
            data = await websocket.receive_json()
            # Handle messages from GM if necessary
    except WebSocketDisconnect:
        manager.disconnect(websocket, player_name=None)
    except Exception as e:
        logger.error(f"GM WebSocket error: {e}")
        manager.disconnect(websocket, player_name=None)


@app.delete("/api/players/{player_name}", response_model=GenericResponse)
async def delete_player(player_name: str, username: str = Depends(get_current_user)):
    """
    Deletes the data for a specific player. Protected by auth.
    """
    with state_lock:
        player_dir = os.path.join(PLAYERS_DATA_DIR, player_name)
        if os.path.exists(player_dir):
            try:
                shutil.rmtree(player_dir)
                logger.info(f"Deleted data for player: {player_name}")
                return GenericResponse(status="success", message=f"Deleted player {player_name}")
            except Exception as e:
                logger.error(f"Failed to delete player {player_name}: {e}")
                raise HTTPException(status_code=500, detail=f"Failed to delete player: {e}")
        else:
            raise HTTPException(status_code=404, detail="Player not found")


@app.get("/api/players", response_model=Dict[str, PlayerSyncPayload])
async def get_all_players(user: str = Depends(get_basic_or_api_key_user)):
    """
    Returns the current state of all players.
    Accepts either Basic Auth (GM dashboard) or API key (client app).
    """
    return load_state()


# --- API Key Management (protected by Basic Auth for GM only) ---

@app.post("/api/keys/generate")
async def api_generate_key(request: Request, username: str = Depends(get_current_user)):
    """Generate a new API key. Only accessible from the GM dashboard."""
    body = await request.json() if request.headers.get("content-type") == "application/json" else {}
    label = body.get("label", "")
    result = generate_api_key(label)
    return result


@app.get("/api/keys")
async def api_list_keys(username: str = Depends(get_current_user)):
    """List all API keys. Only accessible from the GM dashboard."""
    return list_api_keys()


@app.delete("/api/keys/{key}")
async def api_revoke_key(key: str, username: str = Depends(get_current_user)):
    """Revoke an API key. Only accessible from the GM dashboard."""
    if revoke_api_key(key):
        return {"status": "success", "message": "Key revoked"}
    raise HTTPException(status_code=404, detail="Key not found")


@app.get("/", response_class=HTMLResponse)
async def dashboard(request: Request, username: str = Depends(get_current_user)):
    """
    Game Master Dashboard View. Protected by auth.
    """
    return templates.TemplateResponse(
        "index.html", 
        {"request": request, "gm_name": username}
    )
