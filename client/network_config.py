"""
Persistent network configuration for the client app.
Stores the server address and API key to data/network_config.json
so they survive app restarts without relying on browser localStorage.
"""

import json
import os
import logging

logger = logging.getLogger(__name__)

BASE_DIR = os.path.dirname(os.path.abspath(__file__))
CONFIG_FILE = os.path.join(BASE_DIR, "data", "network_config.json")

_DEFAULTS = {
    "server_domain": "localhost:2137",
    "api_key": "",
}


def load() -> dict:
    """Load network config from disk, returning defaults for missing keys."""
    config = dict(_DEFAULTS)
    if os.path.exists(CONFIG_FILE):
        try:
            with open(CONFIG_FILE, "r", encoding="utf-8") as f:
                saved = json.load(f)
            config.update(saved)
        except Exception as e:
            logger.error(f"Error loading network config: {e}")
    return config


def save(config: dict):
    """Persist network config to disk."""
    os.makedirs(os.path.dirname(CONFIG_FILE), exist_ok=True)
    try:
        with open(CONFIG_FILE, "w", encoding="utf-8") as f:
            json.dump(config, f, ensure_ascii=False, indent=2)
    except Exception as e:
        logger.error(f"Error saving network config: {e}")


def get(key: str, default=None):
    """Get a single config value."""
    return load().get(key, default)


def set_value(key: str, value):
    """Set a single config value and persist."""
    config = load()
    config[key] = value
    save(config)
