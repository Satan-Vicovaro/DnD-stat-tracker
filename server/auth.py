import os
import json
import secrets
import time
import logging
from typing import Optional

from fastapi import Depends, HTTPException, Header, Request, status
from fastapi.security import HTTPBasic, HTTPBasicCredentials

logger = logging.getLogger(__name__)

# Load .env file manually (no extra dependencies)
_env_file = os.path.join(os.path.dirname(os.path.abspath(__file__)), ".env")
if os.path.exists(_env_file):
    with open(_env_file, "r") as f:
        for line in f:
            line = line.strip()
            if line and not line.startswith("#") and "=" in line:
                key, _, value = line.partition("=")
                os.environ.setdefault(key.strip(), value.strip())

GM_USERNAME = os.environ.get("GM_USERNAME", "gm")
GM_PASSWORD = os.environ.get("GM_PASSWORD", "password123")

security = HTTPBasic()

BASE_DIR = os.path.dirname(os.path.abspath(__file__))
API_KEYS_FILE = os.path.join(BASE_DIR, "data", "api_keys.json")

# --- API Key Storage ---

def _load_api_keys() -> dict:
    """Load API keys from disk."""
    if os.path.exists(API_KEYS_FILE):
        try:
            with open(API_KEYS_FILE, "r", encoding="utf-8") as f:
                return json.load(f)
        except Exception as e:
            logger.error(f"Error loading API keys: {e}")
    return {}


def _save_api_keys(keys: dict):
    """Save API keys to disk."""
    os.makedirs(os.path.dirname(API_KEYS_FILE), exist_ok=True)
    with open(API_KEYS_FILE, "w", encoding="utf-8") as f:
        json.dump(keys, f, ensure_ascii=False, indent=2)


def generate_api_key(label: str = "") -> dict:
    """Generate a new API key and save it."""
    key = secrets.token_urlsafe(32)
    keys = _load_api_keys()
    keys[key] = {
        "label": label or f"Key {len(keys) + 1}",
        "created_at": time.time(),
    }
    _save_api_keys(keys)
    return {"key": key, "label": keys[key]["label"], "created_at": keys[key]["created_at"]}


def revoke_api_key(key: str) -> bool:
    """Revoke an existing API key."""
    keys = _load_api_keys()
    if key in keys:
        del keys[key]
        _save_api_keys(keys)
        return True
    return False


def list_api_keys() -> list:
    """List all API keys (with masked values)."""
    keys = _load_api_keys()
    result = []
    for key, meta in keys.items():
        result.append({
            "key": key[:8] + "..." + key[-4:],
            "full_key": key,
            "label": meta.get("label", ""),
            "created_at": meta.get("created_at", 0),
        })
    return result


def validate_api_key(key: str) -> bool:
    """Check if an API key is valid."""
    keys = _load_api_keys()
    return key in keys


# --- Auth Dependencies ---

def get_current_user(credentials: HTTPBasicCredentials = Depends(security)):
    """
    Basic Auth for the GM dashboard web interface.
    """
    if credentials.username != GM_USERNAME or credentials.password != GM_PASSWORD:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Incorrect username or password",
            headers={"WWW-Authenticate": "Basic"},
        )
    return credentials.username


def get_api_key_user(x_api_key: Optional[str] = Header(None)):
    """
    API Key auth for client app access to protected endpoints.
    Checks the X-API-Key header.
    """
    if not x_api_key:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Missing API key. Provide X-API-Key header.",
        )
    if not validate_api_key(x_api_key):
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Invalid API key.",
        )
    return x_api_key


async def get_basic_or_api_key_user(request: Request):
    """
    Accepts either Basic Auth (GM on the dashboard) or X-API-Key (client app).
    Tries API key first (no browser popup), then falls back to Basic Auth.
    """
    # Try API key first
    api_key = request.headers.get("x-api-key")
    if api_key:
        if validate_api_key(api_key):
            return api_key
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Invalid API key.",
        )

    # Try Basic Auth
    auth_header = request.headers.get("authorization", "")
    if auth_header.lower().startswith("basic "):
        import base64
        try:
            decoded = base64.b64decode(auth_header.split(" ", 1)[1]).decode("utf-8")
            username, password = decoded.split(":", 1)
            if username == GM_USERNAME and password == GM_PASSWORD:
                return username
        except Exception:
            pass

    raise HTTPException(
        status_code=status.HTTP_401_UNAUTHORIZED,
        detail="Authentication required. Provide X-API-Key header or Basic Auth credentials.",
        headers={"WWW-Authenticate": "Basic"},
    )

