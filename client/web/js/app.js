import { CharacterComponent } from "./components/CharacterComponent.js";
import { ArmorComponent } from "./components/ArmorComponent.js";
import { ShopComponent } from "./components/ShopComponent.js?v=3";
import { EconomyComponent } from "./components/EconomyComponent.js";
import { PaymentModal } from "./components/PaymentModal.js";
import { ItemEditorModal } from "./components/ItemEditorModal.js";
import { InventoryComponent } from "./components/InventoryComponent.js?v=2";
import { SaveLoadModal } from "./components/SaveLoadModal.js";
import { FightComponent } from "./components/FightComponent.js";
import { StatusEffectsComponent } from "./components/StatusEffectsComponent.js";
import { NotesComponent } from "./components/NotesComponent.js";
import { MagiaComponent } from "./components/MagiaComponent.js";

// ─── Global Sync Status Helper ───────────────────────────────────────────────
window.updateSyncStatus = (isSuccess, textMsg = null) => {
  const indicator = document.getElementById("sync-indicator");
  const dot = document.getElementById("sync-dot");
  const text = document.getElementById("sync-text");

  if (!indicator) return;
  indicator.classList.remove("hidden");

  if (isSuccess === true) {
    dot.className =
      "w-2 h-2 rounded-full bg-emerald-500 shadow-[0_0_8px_rgba(16,185,129,0.8)]";
    text.textContent = textMsg || "Zsynchronizowano";
  } else if (isSuccess === false) {
    dot.className =
      "w-2 h-2 rounded-full bg-red-500 shadow-[0_0_8px_rgba(239,68,68,0.8)]";
    text.textContent = textMsg || "Błąd synchronizacji";
  } else {
    dot.className = "w-2 h-2 rounded-full bg-gray-500";
    text.textContent = textMsg || "Oczekuje...";
  }
};
// Expose to Eel
if (typeof eel !== "undefined" && eel.expose) {
  eel.expose(window.updateSyncStatus, "updateSyncStatus");
}

// ─── Undo / Redo Manager ─────────────────────────────────────────────────────

class UndoManager {
  constructor() {
    this.undoBtn = document.getElementById("btn-undo");
    this.redoBtn = document.getElementById("btn-redo");
    this.toast = document.getElementById("undo-toast");
    this._toastTimer = null;
  }

  /** Sync button enabled/disabled state from the latest view model. */
  sync(characterData) {
    this.undoBtn.disabled = !(characterData?.can_undo ?? false);
    this.redoBtn.disabled = !(characterData?.can_redo ?? false);
  }

  /** Check if focus is inside a text field (keyboard shortcut should be skipped). */
  _inTextField() {
    const tag = document.activeElement?.tagName;
    return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
  }

  async performUndo() {
    if (this.undoBtn.disabled) return;
    const charData = await eel.undo()();
    document.dispatchEvent(
      new CustomEvent("characterUpdated", { detail: charData }),
    );
    this._showToast("↩ Cofnięto", "text-indigo-400");
  }

  async performRedo() {
    if (this.redoBtn.disabled) return;
    const charData = await eel.redo()();
    document.dispatchEvent(
      new CustomEvent("characterUpdated", { detail: charData }),
    );
    this._showToast("↪ Ponowiono", "text-emerald-400");
  }

  _showToast(text, colorClass) {
    this.toast.textContent = text;
    // Reset classes then apply the colour
    this.toast.className = `text-xs font-semibold transition-opacity duration-300 pointer-events-none ${colorClass}`;
    this.toast.style.opacity = "1";
    clearTimeout(this._toastTimer);
    this._toastTimer = setTimeout(() => {
      this.toast.style.opacity = "0";
    }, 1500);
  }
}

// ─── Application initialization ──────────────────────────────────────────────

window.onload = async () => {
  // ─── Initial Routing ───────────────────────────────────────────────────────
  const appSelection = document.getElementById("app-selection");
  const appCharacter = document.getElementById("app-character");
  const appGm = document.getElementById("app-gm");

  document
    .getElementById("btn-select-character")
    .addEventListener("click", () => {
      appSelection.classList.add("hidden");
      appSelection.classList.remove("flex");
      appCharacter.classList.remove("hidden");
    });

  document.getElementById("btn-player-exit-view").addEventListener("click", () => {
    appCharacter.classList.add("hidden");
    appSelection.classList.remove("hidden");
    appSelection.classList.add("flex");
  });

  document.getElementById("btn-select-gm").addEventListener("click", () => {
    appSelection.classList.add("hidden");
    appSelection.classList.remove("flex");
    appGm.classList.remove("hidden");
    appGm.classList.add("flex");
    if (typeof fetchAndRenderPlayers === "function") fetchAndRenderPlayers();
  });

  document.getElementById("btn-gm-back").addEventListener("click", () => {
    appGm.classList.add("hidden");
    appGm.classList.remove("flex");
    appSelection.classList.remove("hidden");
    appSelection.classList.add("flex");
  });

  // Initialize Modals
  try {
    window.paymentModal = new PaymentModal("payment-modal-container");
    await window.paymentModal.init();
  } catch (e) {
    console.warn("PaymentModal init warning:", e);
  }

  // ─── GM Panel Logic ────────────────────────────────────────────────────────
  const gmPlayersGrid = document.getElementById("gm-players-grid");
  let currentGmPlayerView = null;
  let gmAutoRefreshInterval = null;

  window.fetchAndRenderPlayers = async function () {
    gmPlayersGrid.innerHTML =
      '<div class="text-gray-500 text-center col-span-full py-20 animate-pulse">Ładowanie graczy...</div>';
    const players = await eel.get_remote_players_list()();
    if (!players || players.length === 0) {
      gmPlayersGrid.innerHTML =
        '<div class="text-gray-500 text-center col-span-full py-20">Brak graczy na serwerze.</div>';
      return;
    }
    gmPlayersGrid.innerHTML = "";
    players.forEach((p) => {
      const card = document.createElement("div");
      card.className =
        "bg-gray-800 border border-gray-700 p-6 rounded-2xl shadow-lg hover:border-emerald-500 cursor-pointer transition-colors relative";
      const statusDot = p.is_online
        ? "bg-emerald-500 shadow-[0_0_8px_rgba(16,185,129,0.8)]"
        : "bg-red-500";
      const statusText = p.is_online ? "Online" : "Offline";
      card.innerHTML = `
                <div class="absolute top-4 right-4 flex items-center gap-2">
                    <div class="w-2 h-2 rounded-full ${statusDot}"></div>
                    <span class="text-xs text-gray-400 font-semibold">${statusText}</span>
                </div>
                <h2 class="text-2xl font-bold text-emerald-400 mb-2">${p.name}</h2>
                <p class="text-gray-400">Poziom: <span class="text-white font-semibold">${p.level}</span></p>
                <p class="text-gray-400">HP: <span class="text-white font-semibold">${p.hp}</span></p>
            `;
      card.addEventListener("click", () => openGmPlayerView(p.name));
      gmPlayersGrid.appendChild(card);
    });
  };

  document
    .getElementById("btn-gm-refresh-list")
    .addEventListener("click", fetchAndRenderPlayers);

  async function refreshGmPlayerView() {
    if (!currentGmPlayerView) return;
    const data = await eel.get_remote_player_view(currentGmPlayerView)();
    if (data) {
      document.dispatchEvent(
        new CustomEvent("characterUpdated", { detail: data }),
      );
      document.dispatchEvent(new CustomEvent("forceWagonRefresh"));
    }
  }

  async function openGmPlayerView(playerName) {
    currentGmPlayerView = playerName;
    document.body.classList.add("gm-readonly");
    appGm.classList.add("hidden");
    appGm.classList.remove("flex");
    appCharacter.classList.remove("hidden");
    document.getElementById("gm-view-player-name").textContent = playerName;

    // Disable regular save shortcuts etc
    document.getElementById("btn-undo").disabled = true;
    document.getElementById("btn-redo").disabled = true;
    document.getElementById("btn-load-saves").disabled = true;

    await refreshGmPlayerView();

    if (gmAutoRefreshInterval) clearInterval(gmAutoRefreshInterval);
    gmAutoRefreshInterval = setInterval(refreshGmPlayerView, 5000);
  }

  document
    .getElementById("btn-gm-refresh")
    .addEventListener("click", refreshGmPlayerView);

  document
    .getElementById("btn-gm-exit-view")
    .addEventListener("click", async () => {
      currentGmPlayerView = null;
      if (gmAutoRefreshInterval) clearInterval(gmAutoRefreshInterval);
      document.body.classList.remove("gm-readonly");
      appCharacter.classList.add("hidden");
      appGm.classList.remove("hidden");
      appGm.classList.add("flex");

      // Restore local character to UI
      const initData = await eel.get_character()();
      document.dispatchEvent(
        new CustomEvent("characterUpdated", { detail: initData }),
      );
    });

  try {
    window.itemEditorModal = new ItemEditorModal("item-editor-modal-container");
    await window.itemEditorModal.init();
  } catch (e) {
    console.warn("ItemEditorModal init warning:", e);
  }

  try {
    window.saveLoadModal = new SaveLoadModal("saveload-modal-container");
    await window.saveLoadModal.init();
  } catch (e) {
    console.warn("SaveLoadModal init warning:", e);
  }

  // Initialize View Components
  try {
    const characterView = new CharacterComponent("character-view-container");
    characterView.init();

    const armorView = new ArmorComponent("armor-view-container");
    armorView.init();

    const magiaView = new MagiaComponent("magia-view-container");
    magiaView.init();

    const economyView = new EconomyComponent(
      "economy-view-container-items",
      "economy-view-container-shop",
    );
    economyView.init();

    const inventoryView = new InventoryComponent("inventory-view-container");
    inventoryView.init();

    const fightView = new FightComponent("fight-view-container");
    fightView.init();

    const fightArmorView = new ArmorComponent("fight-armor-view-container", true);
    fightArmorView.init();

    const statusEffectsView = new StatusEffectsComponent(
      "status-effects-view-container",
    );
    statusEffectsView.init();

    const shopView = new ShopComponent("shop-view-container");
    shopView.init();

    const notesView = new NotesComponent("notes-view-container");
    notesView.init();
  } catch (e) {
    console.warn("View components init warning:", e);
  }

  // ─── Connection Panel Logic ────────────────────────────────────────────────
  const appConnection = document.getElementById("app-connection");

  document
    .getElementById("btn-select-connection")
    .addEventListener("click", () => {
      appSelection.classList.add("hidden");
      appSelection.classList.remove("flex");
      appConnection.classList.remove("hidden");
      appConnection.classList.add("flex");
    });

  document.getElementById("btn-conn-back").addEventListener("click", () => {
    appConnection.classList.add("hidden");
    appConnection.classList.remove("flex");
    appSelection.classList.remove("hidden");
    appSelection.classList.add("flex");
  });

  const inputConnUrl = document.getElementById("conn-input-url");
  const btnConnSave = document.getElementById("btn-conn-save");
  const btnConnTest = document.getElementById("btn-conn-test");
  const connTestResult = document.getElementById("conn-test-result");

  const savedDomain = localStorage.getItem("syncDomain") || "localhost:2137";

  inputConnUrl.value = savedDomain;

  function formatUrl(domain) {
    domain = domain.trim();
    if (!domain) return "";
    domain = domain.replace(/^https?:\/\//i, "");
    domain = domain.split("/")[0];
    return `http://${domain}/api/sync`;
  }

  if (savedDomain) {
    eel.set_sync_config(formatUrl(savedDomain), true)();
  }

  btnConnSave.addEventListener("click", async () => {
    const domain = inputConnUrl.value.trim();

    localStorage.setItem("syncDomain", domain);

    const fullUrl = formatUrl(domain);
    await eel.set_sync_config(fullUrl, true)();

    btnConnSave.classList.replace("bg-blue-600", "bg-emerald-600");
    btnConnSave.classList.replace("hover:bg-blue-700", "hover:bg-emerald-700");
    setTimeout(() => {
      btnConnSave.classList.replace("bg-emerald-600", "bg-blue-600");
      btnConnSave.classList.replace(
        "hover:bg-emerald-700",
        "hover:bg-blue-700",
      );
    }, 1000);

    window.updateSyncStatus(null, "Oczekuje...");
  });

  btnConnTest.addEventListener("click", async () => {
    btnConnTest.disabled = true;
    btnConnTest.textContent = "Testowanie...";
    connTestResult.classList.add("hidden");

    try {
      const fullUrl = formatUrl(inputConnUrl.value);
      if (!fullUrl) throw new Error("Invalid address");

      const success = await eel.test_sync_connection(fullUrl)();

      connTestResult.classList.remove("hidden");
      if (success) {
        connTestResult.textContent = "Połączenie udane!";
        connTestResult.className =
          "text-center text-sm font-semibold text-emerald-400 mt-2 block";
        window.updateSyncStatus(true, "Połączony");
      } else {
        connTestResult.textContent = "Błąd połączenia. Sprawdź serwer.";
        connTestResult.className =
          "text-center text-sm font-semibold text-red-400 mt-2 block";
        window.updateSyncStatus(false, "Błąd");
      }
    } catch (err) {
      connTestResult.classList.remove("hidden");
      connTestResult.textContent = "Wystąpił błąd komunikacji.";
      connTestResult.className =
        "text-center text-sm font-semibold text-red-400 mt-2 block";
      window.updateSyncStatus(false, "Błąd");
    } finally {
      btnConnTest.disabled = false;
      btnConnTest.textContent = "Testuj połączenie";
    }
  });

  // ─── Undo / Redo wiring ───────────────────────────────────────────────────
  const undoManager = new UndoManager();

  // Keep buttons in sync with every state broadcast
  document.addEventListener("characterUpdated", (e) => {
    undoManager.sync(e.detail);
  });

  // Button clicks
  undoManager.undoBtn.addEventListener("click", () =>
    undoManager.performUndo(),
  );
  undoManager.redoBtn.addEventListener("click", () =>
    undoManager.performRedo(),
  );

  document.getElementById("btn-load-saves").addEventListener("click", () => {
    window.saveLoadModal.open();
  });

  document.getElementById("btn-export-pdf").addEventListener("click", () => {
    const details = document.querySelectorAll("details");
    const previouslyClosed = [];
    details.forEach(d => {
      if (!d.hasAttribute("open")) {
        previouslyClosed.push(d);
        d.setAttribute("open", "");
      }
    });

    window.print();

    // Try to revert them back after the print dialog closes
    setTimeout(() => {
      previouslyClosed.forEach(d => d.removeAttribute("open"));
    }, 1000); // Small delay to ensure print dialog captures it
  });

  // Keyboard shortcuts
  document.addEventListener("keydown", (e) => {
    // Ctrl+S → Save
    if ((e.ctrlKey || e.metaKey) && e.key === "s") {
      e.preventDefault();
      (async () => {
        const filename = await eel.create_named_save()();
        if (filename) {
          undoManager._showToast("Zapisano!", "text-blue-400");
        }
      })();
      return;
    }

    if (undoManager._inTextField()) return;

    // Ctrl+Z → Undo
    if ((e.ctrlKey || e.metaKey) && e.key === "z" && !e.shiftKey) {
      e.preventDefault();
      undoManager.performUndo();
      return;
    }

    // Ctrl+Y or Ctrl+Shift+Z → Redo
    if (
      (e.ctrlKey || e.metaKey) &&
      (e.key === "y" || (e.key === "z" && e.shiftKey))
    ) {
      e.preventDefault();
      undoManager.performRedo();
      return;
    }
  });

  // Seed initial button state  // Initial character load
  try {
    if (typeof eel !== "undefined" && eel.get_character) {
      const initData = await eel.get_character()();
      undoManager.sync(initData);
      if (initData && initData.name) {
        window.connectSyncWebSocket(initData.name);
      }
    }
  } catch (e) {
    console.warn("Initial character load warning:", e);
  }

  document.getElementById("btn-reconnect-sync").addEventListener("click", async () => {
    if (clientWebSocket) {
      clientWebSocket.close();
    }
    const data = await eel.get_character()();
    if (data && data.name) {
      window.connectSyncWebSocket(data.name);
    }
    // Wymuś odświeżenie wozu
    document.dispatchEvent(new CustomEvent("forceWagonRefresh"));
  });

  // ─── Tab Switching Logic ──────────────────────────────────────────────────
  const tabBtns = document.querySelectorAll(".tab-btn");
  const tabPanes = document.querySelectorAll(".tab-pane");

  tabBtns.forEach((btn) => {
    btn.addEventListener("click", () => {
      // Reset all tabs
      tabBtns.forEach((b) => {
        b.classList.remove(
          "bg-gray-800",
          "text-white",
          "border-t",
          "border-l",
          "border-r",
          "border-gray-700",
        );
        b.classList.add("bg-transparent", "text-gray-400");
      });
      tabPanes.forEach((p) => {
        p.classList.remove("block");
        p.classList.add("hidden");
      });

      // Set active tab
      btn.classList.remove("bg-transparent", "text-gray-400");
      btn.classList.add(
        "bg-gray-800",
        "text-white",
        "border-t",
        "border-l",
        "border-r",
        "border-gray-700",
      );

      const targetId = btn.getAttribute("data-target");
      document.getElementById(targetId).classList.remove("hidden");
      document.getElementById(targetId).classList.add("block");
    });
  });
};

// ─── WebSocket Sync Logic ──────────────────────────────────────────────────
let clientWebSocket = null;
let wsPlayerName = null;

window.connectSyncWebSocket = function (playerName) {
  let domain = localStorage.getItem("syncDomain");
  if (!domain) domain = "localhost:8000";

  if (!clientWebSocket || clientWebSocket.readyState === WebSocket.CLOSED || wsPlayerName !== playerName) {
    wsPlayerName = playerName;
    const cleanDomain = domain.trim().replace(/^https?:\/\//i, "").replace(/^wss?:\/\//i, "").split("/")[0];
    const protocol = (window.location.protocol === "https:" || domain.includes("https")) ? "wss:" : "ws:";
    const wsUrl = `${protocol}//${cleanDomain}/ws/sync/${encodeURIComponent(wsPlayerName)}`;

    clientWebSocket = new WebSocket(wsUrl);
    window.updateSyncStatus(null, "Łączenie...");

    clientWebSocket.onopen = () => {
      window.updateSyncStatus(true, "Połączony");
    };

    clientWebSocket.onmessage = (event) => {
      try {
        const msg = JSON.parse(event.data);
        if (msg.type === "wagon_update") {
          document.dispatchEvent(new CustomEvent("wagonUpdated", { detail: msg.items }));
        }
      } catch (err) {
        console.error("Failed to parse websocket message", err);
      }
    };

    clientWebSocket.onclose = () => {
      window.updateSyncStatus(false, "Rozłączony");
      clientWebSocket = null;
    };

    clientWebSocket.onerror = (err) => {
      window.updateSyncStatus(false, "Błąd WS");
    };
  }
};

window.trigger_js_sync = function (payload) {
  window.connectSyncWebSocket(payload.name);

  if (clientWebSocket && clientWebSocket.readyState === WebSocket.OPEN) {
    clientWebSocket.send(JSON.stringify(payload));
    window.updateSyncStatus(true, "Zsynchronizowano");
    setTimeout(() => window.updateSyncStatus(true, "Połączony"), 1500);
  } else if (clientWebSocket && clientWebSocket.readyState === WebSocket.CONNECTING) {
    // If still connecting, wait for open
    const oldOnOpen = clientWebSocket.onopen;
    clientWebSocket.onopen = () => {
      if (oldOnOpen) oldOnOpen();
      clientWebSocket.send(JSON.stringify(payload));
      window.updateSyncStatus(true, "Zsynchronizowano");
      setTimeout(() => window.updateSyncStatus(true, "Połączony"), 1500);
    };
  }
};



if (typeof eel !== "undefined" && eel.expose) {
  eel.expose(window.trigger_js_sync, "trigger_js_sync");
}

if (document.readyState === "complete" || document.readyState === "interactive") {
  window.onload();
}

