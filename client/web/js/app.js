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
    this._showToast("Cofnięto", "text-amber-400");
  }

  async performRedo() {
    if (this.redoBtn.disabled) return;
    const charData = await eel.redo()();
    document.dispatchEvent(
      new CustomEvent("characterUpdated", { detail: charData }),
    );
    this._showToast("Ponowiono", "text-emerald-400");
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
      '<div class="text-gray-500 text-center py-20 animate-pulse bg-gray-800/40 rounded-xl border border-gray-700/50">Ładowanie graczy...</div>';
    const players = await eel.get_remote_players_list()();
    if (!players || players.length === 0) {
      gmPlayersGrid.innerHTML =
        '<div class="text-gray-500 text-center py-20 bg-gray-800/40 rounded-xl border border-gray-700/50">Brak graczy na serwerze.</div>';
      return;
    }
    gmPlayersGrid.innerHTML = "";
    players.forEach((p) => {
      const vm = p.view_model;
      const raw = p.raw_data || {};

      const name = p.name || "Nieznany Gracz";
      const level = (vm && vm.level) || p.level || 1;

      // Status
      const statusDot = p.is_online
        ? "bg-emerald-500 shadow-[0_0_8px_rgba(16,185,129,0.8)]"
        : "bg-red-500";
      const statusText = p.is_online ? "Online" : "Offline";

      // Fallback values if no view_model
      const f_str = (raw.base_str || 0) + (raw.mod_str || 0);
      const f_dex = (raw.base_dex || 0) + (raw.mod_dex || 0);
      const f_wis = (raw.base_wis || 0) + (raw.mod_wis || 0);
      const f_cha = (raw.base_cha || 0) + (raw.mod_cha || 0);
      const f_ap_total = Math.floor(1 + (level - 1) * 0.5 + f_dex * 0.5 + 0.5);
      const f_base_hp = Math.floor(10 + (level - 1) * 2 + f_str * 3 + f_wis * 0.5 + 0.5);
      const f_current_hp = Math.max(0, f_base_hp - (raw.damage_taken_magical || 0) - (raw.damage_taken_physical || 0));
      const f_defense = Math.floor(10 + (level - 1) * 0.8 + f_dex + 0.5);
      const f_stamina = Math.floor(1 + (level - 1) * 0.25 + f_cha * 0.25 + 0.5);

      // Health metrics
      const cur_hp = vm ? vm.health_split.base_current_hp : f_current_hp;
      const max_hp = vm ? vm.health_split.base_max_hp : f_base_hp;
      const hp_pct = max_hp > 0 ? Math.min(100, Math.max(0, (cur_hp / max_hp) * 100)) : 0;

      // Armor Points metrics (max_armor dynamically reflects armor pieces worn)
      const cur_armor = vm ? vm.health_split.armor_current_hp : 0;
      const max_armor = vm ? vm.health_split.armor_max_hp : 0;
      const armor_pct = max_armor > 0 ? Math.min(100, Math.max(0, (cur_armor / max_armor) * 100)) : 0;

      // Action Points (AP) metrics
      const cur_ap = vm ? vm.current_action_points : (raw.current_action_points !== undefined ? raw.current_action_points : f_ap_total);
      const max_ap = vm ? vm.ap.total : f_ap_total;
      const ap_pct = max_ap > 0 ? Math.min(100, Math.max(0, (cur_ap / max_ap) * 100)) : 0;
      const cur_ap_str = Number.isInteger(cur_ap) ? cur_ap : cur_ap.toFixed(1);
      const max_ap_str = Number.isInteger(max_ap) ? max_ap : max_ap.toFixed(1);

      // Core Stats (DEX, CHA, STR, WIS)
      const str = vm ? vm.stats.str.total : f_str;
      const dex = vm ? vm.stats.dex.total : f_dex;
      const wis = vm ? vm.stats.wis.total : f_wis;
      const cha = vm ? vm.stats.cha.total : f_cha;

      // Secondary Stats (DEF, STAM, MOVE, MANA)
      const defense = vm ? vm.defense.total : f_defense;
      const def_str = Number.isInteger(defense) ? defense : defense.toFixed(1);
      const stamina = vm ? vm.stamina.total : f_stamina;
      const stam_str = Number.isInteger(stamina) ? stamina : stamina.toFixed(1);
      const movement = vm ? vm.movement.total : 30;

      const cur_mana = vm ? (vm.magia ? vm.magia.current_mana : 0) : (raw.current_mana || 0);
      const max_mana = vm ? (vm.magia ? vm.magia.max_mana : 0) : (raw.max_mana || 0);
      const mana_pct = max_mana > 0 ? Math.min(100, Math.max(0, (cur_mana / max_mana) * 100)) : 0;

      const card = document.createElement("div");
      card.className =
        "bg-slate-900/90 border border-slate-800 rounded-xl shadow-xl hover:border-emerald-500/60 w-full relative overflow-hidden transition-all cursor-pointer";

      card.innerHTML = `
        <div class="w-full flex flex-col lg:flex-row items-stretch lg:items-center justify-between gap-6 p-4">
          
          <!-- LEFT SECTION: User Name + Status + Lvl + Health + Armor + AP bars -->
          <div class="flex-1 min-w-[300px] max-w-lg flex flex-col gap-2.5">
            <div class="flex items-center justify-between gap-2 border-b border-slate-800 pb-2">
              <div class="flex items-center gap-3">
                <h2 class="text-xl font-extrabold text-emerald-400 tracking-wide">${name}</h2>
                <span class="bg-blue-900/80 text-blue-200 border border-blue-700/60 text-xs font-bold px-2.5 py-0.5 rounded-full shadow-sm">Lvl ${level}</span>
                <div class="flex items-center gap-1.5 bg-slate-950/80 px-2.5 py-1 rounded-lg border border-slate-800">
                  <div class="w-2 h-2 rounded-full ${statusDot}"></div>
                  <span class="text-[11px] text-slate-300 font-bold">${statusText}</span>
                </div>
              </div>
              <button data-action="open-player" class="text-xs font-bold text-slate-200 hover:text-white bg-slate-800 hover:bg-slate-700 border border-slate-700 px-3 py-1.5 rounded-lg transition-all shadow-sm active:scale-95">
                Podgląd / Edycja
              </button>
            </div>

            <!-- Health UI Bar -->
            <div class="space-y-0.5">
              <div class="flex justify-between text-xs font-bold">
                <span class="text-emerald-400 uppercase tracking-wider text-[11px]">Zdrowie (HP)</span>
                <span class="text-emerald-300 font-mono font-black">${cur_hp} / ${max_hp}</span>
              </div>
              <div class="w-full bg-slate-950 h-3 rounded-full overflow-hidden p-0.5 border border-emerald-950/60 shadow-inner">
                <div class="bg-gradient-to-r from-emerald-600 to-emerald-400 h-full rounded-full transition-all duration-300 shadow" style="width: ${hp_pct}%"></div>
              </div>
            </div>

            <!-- Armor Points UI Bar -->
            <div class="space-y-0.5">
              <div class="flex justify-between text-xs font-bold">
                <span class="text-sky-300 uppercase tracking-wider text-[11px]">Pancerz (Punkty)</span>
                <span class="text-sky-200 font-mono font-black">${cur_armor} / ${max_armor}</span>
              </div>
              <div class="w-full bg-slate-950 h-3 rounded-full overflow-hidden p-0.5 border border-sky-950/60 shadow-inner">
                <div class="bg-gradient-to-r from-sky-600 to-cyan-400 h-full rounded-full transition-all duration-300 shadow" style="width: ${armor_pct}%"></div>
              </div>
            </div>

            <!-- Action Points (AP) UI Bar -->
            <div class="space-y-0.5">
              <div class="flex justify-between text-xs font-bold">
                <span class="text-amber-400 uppercase tracking-wider text-[11px]">Punkty Akcji (PA)</span>
                <span class="text-amber-300 font-mono font-black">${cur_ap_str} / ${max_ap_str}</span>
              </div>
              <div class="w-full bg-slate-950 h-3 rounded-full overflow-hidden p-0.5 border border-amber-950/60 shadow-inner">
                <div class="bg-gradient-to-r from-amber-500 to-yellow-400 h-full rounded-full transition-all duration-300 shadow" style="width: ${ap_pct}%"></div>
              </div>
            </div>
          </div>

          <!-- MIDDLE SECTION: Core Stats (Siła, Zwinność, Wiedza, Charyzma) -->
          <div class="flex-1 min-w-[280px] max-w-sm flex flex-col justify-center gap-2 px-0 lg:px-4 border-t lg:border-t-0 lg:border-l lg:border-r border-slate-800 pt-3 lg:pt-0">
            <div class="text-[11px] font-extrabold text-slate-300 uppercase tracking-wider text-center mb-0.5">Główne Statystyki</div>
            <div class="grid grid-cols-2 gap-2">
              <!-- Siła (STR) -->
              <div class="bg-orange-950/50 border border-orange-700/60 rounded-xl p-2 flex flex-col items-center justify-center shadow-sm">
                <span class="text-[10px] text-orange-400 font-black uppercase tracking-wider">Siła (SIŁ)</span>
                <span class="text-lg font-black text-orange-200 font-mono">${str}</span>
              </div>
              <!-- Zwinność (DEX) -->
              <div class="bg-emerald-950/50 border border-emerald-700/60 rounded-xl p-2 flex flex-col items-center justify-center shadow-sm">
                <span class="text-[10px] text-emerald-400 font-black uppercase tracking-wider">Zwinność (ZWI)</span>
                <span class="text-lg font-black text-emerald-200 font-mono">${dex}</span>
              </div>
              <!-- Wiedza (WIS) -->
              <div class="bg-purple-950/50 border border-purple-700/60 rounded-xl p-2 flex flex-col items-center justify-center shadow-sm">
                <span class="text-[10px] text-purple-400 font-black uppercase tracking-wider">Wiedza (WIEDZ)</span>
                <span class="text-lg font-black text-purple-200 font-mono">${wis}</span>
              </div>
              <!-- Charyzma (CHA) -->
              <div class="bg-pink-950/50 border border-pink-700/60 rounded-xl p-2 flex flex-col items-center justify-center shadow-sm">
                <span class="text-[10px] text-pink-400 font-black uppercase tracking-wider">Charyzma (CHA)</span>
                <span class="text-lg font-black text-pink-200 font-mono">${cha}</span>
              </div>
            </div>
          </div>

          <!-- RIGHT SECTION: Rest of Stats (Obrona, Wytrwałość, Ruch, Magia) -->
          <div class="flex-1 min-w-[240px] flex flex-col justify-center gap-2 border-t lg:border-t-0 border-slate-800 pt-3 lg:pt-0">
            <div class="text-[11px] font-extrabold text-slate-300 uppercase tracking-wider text-center mb-0.5">Pozostałe Statystyki</div>
            <div class="grid grid-cols-3 gap-2">
              <!-- Obrona -->
              <div class="bg-slate-950/80 border border-slate-800 rounded-xl p-2 flex flex-col items-center">
                <span class="text-[10px] text-blue-400 font-black uppercase">Obrona</span>
                <span class="text-xs font-black text-blue-300 bg-blue-950/70 px-2 py-0.5 rounded-md border border-blue-500/40 mt-0.5 font-mono">${def_str}</span>
              </div>
              <!-- Wytrwałość -->
              <div class="bg-slate-950/80 border border-slate-800 rounded-xl p-2 flex flex-col items-center">
                <span class="text-[10px] text-rose-400 font-black uppercase">Wytrwałość</span>
                <span class="text-xs font-black text-rose-300 bg-rose-950/70 px-2 py-0.5 rounded-md border border-rose-500/40 mt-0.5 font-mono">${stam_str}</span>
              </div>
              <!-- Ruch -->
              <div class="bg-slate-950/80 border border-slate-800 rounded-xl p-2 flex flex-col items-center">
                <span class="text-[10px] text-teal-400 font-black uppercase">Ruch</span>
                <span class="text-xs font-black text-teal-300 bg-teal-950/70 px-2 py-0.5 rounded-md border border-teal-500/40 mt-0.5 font-mono">${movement}</span>
              </div>
            </div>

            <!-- Magia (Mana) UI Bar (if max_mana > 0) -->
            ${max_mana > 0 ? `
            <div class="space-y-0.5 mt-1">
              <div class="flex justify-between text-xs font-bold">
                <span class="text-indigo-400 uppercase tracking-wider text-[10px]">Magia (Mana)</span>
                <span class="text-indigo-300 font-mono text-xs font-black">${cur_mana} / ${max_mana}</span>
              </div>
              <div class="w-full bg-slate-950 h-2.5 rounded-full overflow-hidden p-0.5 border border-indigo-900/40 shadow-inner">
                <div class="bg-indigo-500 h-full rounded-full transition-all duration-300" style="width: ${mana_pct}%"></div>
              </div>
            </div>
            ` : ''}
          </div>

        </div>
      `;

      const btnOpen = card.querySelector("[data-action='open-player']");
      if (btnOpen) {
        btnOpen.addEventListener("click", (e) => {
          e.stopPropagation();
          openGmPlayerView(p.name);
        });
      }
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
  const inputApiKey = document.getElementById("conn-input-apikey");
  const btnConnSave = document.getElementById("btn-conn-save");
  const btnConnTest = document.getElementById("btn-conn-test");
  const connTestResult = document.getElementById("conn-test-result");

  // Load saved config from Python backend (disk file)
  (async () => {
    try {
      const cfg = await eel.get_network_config()();
      if (cfg) {
        inputConnUrl.value = cfg.server_domain || "localhost:2137";
        inputApiKey.value = cfg.api_key || "";
      }
    } catch (e) {
      // Fallback to localStorage for backwards compat
      inputConnUrl.value = localStorage.getItem("syncDomain") || "localhost:2137";
      inputApiKey.value = localStorage.getItem("gmApiKey") || "";
    }
  })();

  function formatUrl(domain) {
    if (!domain || !domain.trim()) return "";
    return window.parseServerAddress(domain).apiUrl;
  }

  const btnReconnectSync = document.getElementById("btn-reconnect-sync");
  if (btnReconnectSync) {
    btnReconnectSync.addEventListener("click", async () => {
      window.updateSyncStatus(null, "Odświeżanie...");

      if (clientWebSocket) {
        try { clientWebSocket.close(); } catch (e) { }
        clientWebSocket = null;
      }

      try {
        const cfg = await eel.get_network_config()();
        const domain = cfg ? cfg.server_domain : (localStorage.getItem("syncDomain") || "localhost:2137");
        await eel.set_sync_config(formatUrl(domain), true)();
      } catch (e) {
        const domain = localStorage.getItem("syncDomain") || "localhost:2137";
        await eel.set_sync_config(formatUrl(domain), true)();
      }

      const charData = await eel.get_character()();
      if (charData && charData.name) {
        window.trigger_js_sync(charData);
      }

      document.dispatchEvent(new CustomEvent("forceWagonRefresh"));
    });
  }

  // Config is already applied at startup by main.py, no need to call set_sync_config here

  btnConnSave.addEventListener("click", async () => {
    const domain = inputConnUrl.value.trim();
    const apiKey = inputApiKey.value.trim();

    // Save to Python backend (persists to disk)
    await eel.save_network_config(domain, apiKey)();

    // Also update localStorage for backwards compat
    localStorage.setItem("syncDomain", domain);
    localStorage.setItem("syncServerUrl", formatUrl(domain));
    localStorage.setItem("gmApiKey", apiKey);

    // Also apply sync URL immediately via the existing path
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

window.parseServerAddress = function(inputDomain) {
  let domain = (inputDomain || "").trim();
  if (!domain) {
    domain = "localhost:2137";
  }

  const isExplicitHttps = domain.startsWith("https://") || domain.startsWith("wss://");
  const isExplicitHttp = domain.startsWith("http://") || domain.startsWith("ws://");

  const clean = domain.replace(/^https?:\/\//i, "").replace(/^wss?:\/\//i, "").split("/")[0];
  const isLocalOrIp = clean.startsWith("localhost") || clean.startsWith("127.0.0.1") || /^\d+\.\d+\.\d+\.\d+/.test(clean);

  let useHttps = false;
  if (isExplicitHttps) {
    useHttps = true;
  } else if (isExplicitHttp) {
    useHttps = false;
  } else {
    if (window.location.protocol === "https:") {
      useHttps = true;
    } else if (isLocalOrIp) {
      useHttps = false;
    } else {
      useHttps = true;
    }
  }

  const httpProto = useHttps ? "https:" : "http:";
  const wsProto = useHttps ? "wss:" : "ws:";

  return {
    cleanDomain: clean,
    httpUrl: `${httpProto}//${clean}`,
    apiUrl: `${httpProto}//${clean}/api/sync`,
    getWsUrl: (playerName) => `${wsProto}//${clean}/ws/sync/${encodeURIComponent(playerName)}`
  };
};

// ─── WebSocket Sync Logic ──────────────────────────────────────────────────
let clientWebSocket = null;
let wsPlayerName = null;

window.connectSyncWebSocket = function (playerName) {
  let domain = localStorage.getItem("syncDomain") || localStorage.getItem("syncServerUrl") || "localhost:2137";
  const server = window.parseServerAddress(domain);

  if (!clientWebSocket || clientWebSocket.readyState === WebSocket.CLOSED || wsPlayerName !== playerName) {
    wsPlayerName = playerName;
    const wsUrl = server.getWsUrl(wsPlayerName);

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
  } else if (clientWebSocket) {
    clientWebSocket.addEventListener(
      "open",
      () => {
        if (clientWebSocket && clientWebSocket.readyState === WebSocket.OPEN) {
          clientWebSocket.send(JSON.stringify(payload));
          window.updateSyncStatus(true, "Zsynchronizowano");
          setTimeout(() => window.updateSyncStatus(true, "Połączony"), 1500);
        }
      },
      { once: true }
    );
  }
};



if (typeof eel !== "undefined" && eel.expose) {
  eel.expose(window.trigger_js_sync, "trigger_js_sync");
}

if (document.readyState === "complete" || document.readyState === "interactive") {
  window.onload();
}

