import eel
import logging
import os
import json
import urllib.request
import base64
import time
from engine import GameEngine

logger = logging.getLogger(__name__)

# Injected by main.py after the engine is created.
# Never import game_engine directly from engine — that would trigger disk I/O.
game_engine: "GameEngine | None" = None


@eel.expose
def get_character():
    """API endpoint for frontend to fetch character state."""
    logger.info("Frontend requested character state.")
    return game_engine.get_character_view_model()

@eel.expose
def update_name(new_name: str):
    """API endpoint to update character name."""
    game_engine.update_name(new_name)
    game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def update_notes(notes: str):
    """API endpoint to update character notes."""
    game_engine.update_notes(notes)
    game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def modify_stat(stat_name: str, delta: int):
    """API endpoint to modify a base stat."""
    if game_engine.modify_stat(stat_name, delta):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def modify_max_armor_space(delta: int):
    """API endpoint to modify max armor space capacity."""
    if game_engine.modify_max_armor_space(delta):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def set_max_armor_space(value: int):
    """API endpoint to set max armor space capacity."""
    if game_engine.set_max_armor_space(value):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def modify_armor_quantity(armor_name: str, delta: int):
    """API endpoint to modify armor fragments."""
    if game_engine.modify_armor_quantity(armor_name, delta):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def modify_money(currency_type: str, delta: int):
    """API endpoint to modify character money."""
    if game_engine.modify_money(currency_type, delta):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def set_money(currency_type: str, value: int):
    """API endpoint to set character money directly."""
    if game_engine.set_money(currency_type, value):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def add_item_to_inventory(item_data: dict, payment: dict, quantity: int = 1):
    """API endpoint to add a new item or buy from shop."""
    if game_engine.add_item_to_inventory(item_data, payment, quantity):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def add_item_to_inventory_raw(item_data: dict):
    """API endpoint to add a raw item (e.g. from shared wagon) without payment."""
    if game_engine.add_item_to_inventory_raw(item_data):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def edit_inventory_item(index: int, item_data: dict):
    """API endpoint to edit an existing inventory item."""
    res = game_engine.edit_inventory_item(index, item_data)
    if isinstance(res, tuple):
        success, msg = res
    else:
        success, msg = res, ("OK" if res else "Nieudana edycja przedmiotu.")
    if success:
        game_engine.save()
    vm = game_engine.get_character_view_model()
    vm["_action_result"] = {"success": success, "message": msg}
    return vm

@eel.expose
def update_item_card_input(index: int, slot_index: int, value: str):
    """API endpoint to update the card input value for an item without undo history."""
    if game_engine.update_item_card_input(index, slot_index, value):
        game_engine.save()
    # Note: We do NOT return the view model here because the frontend
    # immediately updates its own state to avoid input stuttering.
    return True

@eel.expose
def modify_item_quantity(index: int, delta: int):
    """API endpoint to adjust the quantity of an inventory item."""
    if game_engine.modify_item_quantity(index, delta):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def swap_inventory_items(index1: int, index2: int):
    """API endpoint to swap positions of two inventory items."""
    if game_engine.swap_inventory_items(index1, index2):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def remove_inventory_item(index: int):
    """API endpoint to remove an item from inventory."""
    if game_engine.remove_inventory_item(index):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def toggle_equip_inventory_item(index: int):
    """API endpoint to toggle equip status of an inventory item."""
    success, msg = game_engine.toggle_equip_inventory_item(index)
    return {"success": success, "message": msg, "character": game_engine.get_character_view_model()}

@eel.expose
def use_inventory_item(index: int, override_value: int = None, pa_cost: float = None):
    """API endpoint to use an item from inventory."""
    if game_engine.use_inventory_item(index, override_value, pa_cost):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def modify_level(delta: int):
    """API endpoint to modify the character level."""
    if game_engine.modify_level(delta):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def apply_damage(damage_type: str, amount: int):
    """API endpoint to apply damage to the character."""
    if game_engine.apply_damage(damage_type, amount):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def adjust_health(amount: int):
    """API endpoint to manually add or remove base health."""
    if game_engine.adjust_health(amount):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def adjust_armor_health(amount: int):
    """API endpoint to manually repair or damage armor."""
    if game_engine.adjust_armor_health(amount):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def reset_action_points():
    """API endpoint to reset current AP to maximum."""
    if game_engine.reset_action_points():
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def set_action_points(value: float):
    """API endpoint to manually set current AP."""
    if game_engine.set_action_points(value):
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def get_shop_items():
    """API endpoint for frontend to fetch shop items."""
    logger.info("Frontend requested shop items.")
    return game_engine.get_shop_data()

@eel.expose
def undo():
    """API endpoint to undo the last state mutation."""
    if game_engine.undo():
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def redo():
    """API endpoint to redo the last undone mutation."""
    if game_engine.redo():
        game_engine.save()
    return game_engine.get_character_view_model()

@eel.expose
def can_undo():
    """API endpoint to check whether undo is available."""
    return game_engine.can_undo()

@eel.expose
def create_named_save():
    """API endpoint to create a manual named save."""
    filename = game_engine.create_named_save()
    return filename

@eel.expose
def list_named_saves():
    """API endpoint to list all manual saves."""
    return game_engine.list_named_saves()

@eel.expose
def load_named_save(filename: str):
    """API endpoint to load a manual save."""
    success = game_engine.load_named_save(filename)
    if success:
        # After loading, we update the quick save so we don't lose progress on restart
        game_engine.save()
        return game_engine.get_character_view_model()
    return None


@eel.expose
def add_status_effect(effect_dict: dict):
    """API endpoint to add a new status effect."""
    game_engine.add_status_effect(effect_dict)
    game_engine.save()
    return game_engine.get_character_view_model()


@eel.expose
def remove_status_effect(status_id: str):
    """API endpoint to remove a status effect by ID."""
    game_engine.remove_status_effect(status_id)
    game_engine.save()
    return game_engine.get_character_view_model()


@eel.expose
def toggle_status_effect(status_id: str):
    """API endpoint to toggle a status effect's active state."""
    game_engine.toggle_status_effect(status_id)
    game_engine.save()
    return game_engine.get_character_view_model()


@eel.expose
def update_status_effect(status_id: str, effect_dict: dict):
    """API endpoint to update an existing status effect."""
    game_engine.update_status_effect(status_id, effect_dict)
    game_engine.save()
    return game_engine.get_character_view_model()


@eel.expose
def set_mana_config(max_val: int, current_val: int = None):
    """API endpoint to update max and current mana."""
    if game_engine.set_mana_config(max_val, current_val):
        game_engine.save()
    return game_engine.get_character_view_model()


@eel.expose
def end_day():
    """API endpoint to restore mana and clear buffs."""
    if game_engine.end_day():
        game_engine.save()
    return game_engine.get_character_view_model()


@eel.expose
def heal_remaining_mana():
    """API endpoint to heal the character using remaining mana."""
    if game_engine.heal_remaining_mana():
        game_engine.save()
    return game_engine.get_character_view_model()


@eel.expose
def activate_mana_effects(planned_buffs: dict):
    """API endpoint to apply planned buffs and spend mana."""
    if game_engine.activate_mana_effects(planned_buffs):
        game_engine.save()
    return game_engine.get_character_view_model()


@eel.expose
def cancel_mana_effects():
    """API endpoint to drop active buffs without refunding mana."""
    if game_engine.cancel_mana_effects():
        game_engine.save()
    return game_engine.get_character_view_model()


import network_config

@eel.expose
def get_network_config():
    """Return saved network config (server_domain, api_key) to the frontend."""
    return network_config.load()

@eel.expose
def save_network_config(server_domain: str, api_key: str):
    """Save network config to disk and apply it."""
    network_config.save({"server_domain": server_domain, "api_key": api_key})
    # Apply immediately
    _apply_network_config(server_domain, api_key)
    return True

def _apply_network_config(server_domain: str, api_key: str):
    """Apply network config to the running app."""
    global _api_key
    _api_key = api_key
    if hasattr(game_engine, "sync_service") and game_engine.sync_service is not None:
        url = _build_api_url(server_domain)
        game_engine.sync_service.set_config(url, True)

def _build_api_url(domain: str) -> str:
    """Convert a domain string to a full API sync URL (mirrors JS parseServerAddress)."""
    if not domain or not domain.strip():
        return ""
    d = domain.strip()
    if not d.startswith("http://") and not d.startswith("https://"):
        d = "http://" + d
    if d.endswith("/"):
        d = d[:-1]
    return d + "/api/sync"

@eel.expose
def set_sync_config(url: str, enabled: bool):
    """API endpoint to set background sync configuration."""
    if hasattr(game_engine, "sync_service") and game_engine.sync_service is not None:
        game_engine.sync_service.set_config(url, enabled)
    # Give UI a quick response
    return True


@eel.expose
def test_sync_connection(url: str):
    """API endpoint to test connection to GM server."""
    if hasattr(game_engine, "sync_service") and game_engine.sync_service is not None:
        return game_engine.sync_service.test_connection(url)
    return False

def _get_auth_header():
    return "Basic " + base64.b64encode(b"gm:password123").decode("utf-8")

# Configurable API key for GM endpoints — loaded from disk
_cfg = network_config.load()
_api_key = _cfg.get("api_key", "")

@eel.expose
def set_gm_credentials(username: str, password: str):
    """Legacy - no longer used."""
    return True

@eel.expose
def set_api_key(api_key: str):
    """API endpoint to set the API key for authenticated GM endpoints."""
    global _api_key
    _api_key = api_key
    network_config.set_value("api_key", api_key)
    logger.info("API key updated and saved")
    return True

def _get_auth_headers():
    return {
        'X-API-Key': _api_key,
        'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36'
    }

from sync import _opener

@eel.expose
def get_remote_players_list():
    """Fetches summary of all players from the GM server including full view models."""
    if not hasattr(game_engine, "sync_service") or not game_engine.sync_service:
        return []
    
    # Derive the players endpoint from the sync url
    url = game_engine.sync_service.url.replace("/api/sync", "/api/players")
    try:
        req = urllib.request.Request(url, headers=_get_auth_headers())
        with _opener.open(req, timeout=5) as response:
            players_data = json.loads(response.read().decode('utf-8'))
            now = time.time()
            summary = []
            for name, pdata in players_data.items():
                last_sync = pdata.get("_last_sync", 0)
                is_online = (now - last_sync) < 15 # Consider online if synced in last 15s
                
                vm = pdata.get("_view_model")
                if not vm:
                    try:
                        vm = game_engine.get_view_model_for_data(pdata)
                    except Exception as e:
                        logger.error(f"Error building view model for {name}: {e}")
                        vm = None

                summary.append({
                    "name": pdata.get("name", name),
                    "level": vm.get("level") if (vm and "level" in vm) else pdata.get("level", 1),
                    "is_online": is_online,
                    "view_model": vm,
                    "raw_data": pdata
                })
            return summary
    except Exception as e:
        logger.error(f"Failed to fetch remote players: {e}")
        return []

@eel.expose
def get_remote_player_view(player_name: str):
    """Fetches a specific remote player and returns their formatted view model."""
    if not hasattr(game_engine, "sync_service") or not game_engine.sync_service:
        return None
    
    url = game_engine.sync_service.url.replace("/api/sync", "/api/players")
    try:
        req = urllib.request.Request(url, headers=_get_auth_headers())
        with _opener.open(req, timeout=5) as response:
            players_data = json.loads(response.read().decode('utf-8'))
            if player_name in players_data:
                return game_engine.get_view_model_for_data(players_data[player_name])
            return None
    except Exception as e:
        logger.error(f"Failed to fetch remote player view: {e}")
        return None
