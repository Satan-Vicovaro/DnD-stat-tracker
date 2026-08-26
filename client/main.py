import sys
import logging
import eel

import socket

# Configure basic logging for better debugging and structure
logging.basicConfig(level=logging.INFO, format="%(asctime)s - %(levelname)s - %(message)s")
logger = logging.getLogger(__name__)

# Import API endpoints so Eel registers the @eel.expose decorators.
# This must happen before eel.start(), but game_engine is not yet set.
import api


def _find_free_port() -> int:
    """Finds an available TCP port on localhost."""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def _start_ui():
    """Starts the Eel UI with automatic browser fallback (Chrome -> Edge -> Default) and displays the URL."""
    port = _find_free_port()
    url = f"http://localhost:{port}/index.html"

    print(f"\n=======================================================", flush=True)
    print(f"  Giera Kajzera is running on port: {port}", flush=True)
    print(f"  URL: {url}", flush=True)
    print(f"=======================================================\n", flush=True)
    logger.info(f"UI Server URL: {url}")

    browser_options = [
        {"mode": "chrome", "size": (1920, 1080), "port": port},
        {"mode": "edge", "size": (1920, 1080), "port": port},
        {"mode": "default", "port": port},
    ]

    for opts in browser_options:
        mode = opts.get("mode")
        try:
            logger.info(f"Starting UI with browser mode '{mode}' on port {port}...")
            eel.start("index.html", **opts)
            return
        except (OSError, EnvironmentError) as e:
            logger.warning(f"Browser mode '{mode}' unavailable ({e}), trying next fallback...")

    logger.warning(f"No compatible browser found. Running in headless mode on port {port}.")
    print(f"-> Please open your browser and navigate to: {url}\n", flush=True)
    eel.start("index.html", mode=None, port=port)


def main():
    """Main application entry point."""
    from engine import GameEngine
    from sync import SyncService

    # Instantiate SyncService and configure callbacks
    sync_service = SyncService()

    def on_sync_success(msg):
        try:
            eel.updateSyncStatus(True, msg)()
        except Exception:
            pass

    def on_sync_error(msg):
        try:
            eel.updateSyncStatus(False, msg)()
        except Exception:
            pass

    def on_sync_pending():
        try:
            eel.updateSyncStatus(None, "Oczekuje...")()
        except Exception:
            pass

    sync_service.on_success = on_sync_success
    sync_service.on_error = on_sync_error
    sync_service.on_pending = on_sync_pending

    # Create the engine (reads autosave from disk) and inject it into the
    # api module BEFORE eel.start() opens the browser window.
    # Any JS -> Python call can only arrive after the browser connects,
    # which is after eel.start(), so the engine is guaranteed to be ready.
    api.game_engine = GameEngine()
    api.game_engine.sync_service = sync_service
    logger.info(f"Engine ready: {api.game_engine.hero.name} level {api.game_engine.hero.level}")

    # Apply saved network config (server address + API key) from disk
    import network_config
    cfg = network_config.load()
    saved_domain = cfg.get("server_domain", "localhost:2137")
    saved_api_key = cfg.get("api_key", "")
    if saved_domain:
        url = api._build_api_url(saved_domain)
        sync_service.set_config(url, True)
        logger.info(f"Loaded network config: server={saved_domain}")

    logger.info("Initializing Eel application...")
    eel.init("web")

    try:
        _start_ui()
    except (SystemExit, KeyboardInterrupt):
        logger.info("Application closing gracefully.")
        sys.exit(0)
    except Exception as e:
        logger.error(f"Unexpected error: {e}", exc_info=True)
        sys.exit(1)


if __name__ == "__main__":
    main()
