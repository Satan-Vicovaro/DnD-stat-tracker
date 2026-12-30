(() => {
  "use strict";

  window.bootGmPanel = function bootGmPanel(me, onLogout) {
    const root = document.getElementById("gm-root");
    if (!root) return;
    root.style.display = "block";

    const WS_RECONNECT_MS = 2000;
    const TOAST_TTL_MS = 4500;
    const DEFAULT_PASSWORD_LEN = 12;
    const REPAIR_KIT_SPACE_PER_SILVER = 0.05;
    const SQL_RESULT_ROW_OFFSET = 10000;
    const MIN_EPOCH_TIMESTAMP = 1_000_000_000;

    const state = {
      tab: "players", // "players" | "accounts" | "sqlite"
      wsConnected: false,
      ws: null,
      reconnectTimer: null,
      players: new Map(), // account_id -> GmCharacterSummary
      wagon: { items: [], max_space: null, rev: 1 },
      expandedWagonIds: new Set(),
      accounts: [],
      createdCreds: null,
      importDraft: null, // null | { kind: 'character' | 'wagon', filename, summary, username, password, payload, busy }
      // SQLite viewer state
      tables: [],
      selectedTable: "characters",
      browse: null,
      browsePage: 1,
      browsePageSize: 50,
      browseSearch: "",
      browseSortCol: null,
      browseSortDir: "asc",
      sqlText: "SELECT a.username, c.character_name, c.rev, datetime(c.updated_at, 'unixepoch', 'localtime') AS updated FROM characters c JOIN accounts a ON a.id = c.account_id ORDER BY c.updated_at DESC;",
      sqlResult: null,
      sqlError: null,
      // Active modal: null | { type: 'reset', account } | { type: 'delete', account } | { type: 'json', title, raw, pretty }
      modal: null,
    };

    function esc(s) {
      return String(s ?? "")
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")
        .replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;")
        .replace(/'/g, "&#39;");
    }

    function fmtNum(v) {
      if (v === null || v === undefined) return "0";
      const n = Number(v);
      if (!Number.isFinite(n)) return "0";
      return Math.abs(n - Math.round(n)) < 1e-6
        ? String(Math.round(n))
        : n.toFixed(2).replace(/\.?0+$/, "");
    }

    const CATEGORY_META = {
      melee: {
        label: "Broń biała",
        color: "var(--gm-rose)",
        svg: '<path d="M14.5 17.5 3 6V3h3l11.5 11.5"/><path d="M13 19l6-6"/><path d="M16 16l4 4"/><path d="M19 21l2-2"/>',
      },
      ranged: {
        label: "Broń zasięgowa",
        color: "var(--gm-amber)",
        svg: '<path d="M5 19c2-7 7-12 14-14"/><path d="M5 19L19 5"/><path d="M15 5h4v4"/><path d="M9 15l-4 4"/>',
      },
      ammo: {
        label: "Amunicja",
        color: "var(--gm-orange)",
        svg: '<path d="M5 19L19 5"/><path d="M13 5h6v6"/><path d="M5 15v4h4"/>',
      },
      shield: {
        label: "Tarcze",
        color: "var(--gm-sky)",
        svg: '<path d="M12 3l7 3v5c0 4.5-3 8.2-7 10-4-1.8-7-5.5-7-10V6l7-3z"/>',
      },
      armor: {
        label: "Zbroje",
        color: "var(--gm-sky)",
        svg: '<path d="M7 4l5 2 5-2 3 4-2 3v8l-6 2-6-2v-8L4 8l3-4z"/><path d="M12 6v15"/><path d="M7 11h10"/>',
      },
      clothing: {
        label: "Ubrania",
        color: "var(--gm-purple)",
        svg: '<path d="M20.4 6.6L16 3h-2a2 2 0 0 1-4 0H8L3.6 6.6a1 1 0 0 0-.2 1.3l2 3a1 1 0 0 0 1.4.3L8 10.5V20a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1v-9.5l1.2.7a1 1 0 0 0 1.4-.3l2-3a1 1 0 0 0-.2-1.3z"/>',
      },
      container: {
        label: "Pojemniki i Paski",
        color: "var(--gm-amber)",
        svg: '<path d="M4 10a4 4 0 0 1 4-4h8a4 4 0 0 1 4 4v9a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-9z"/><path d="M9 6V4a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v2"/><path d="M8 14h8v5H8z"/><path d="M8 10h8"/>',
      },
      repair_kit: {
        label: "Naprawa",
        color: "var(--gm-amber)",
        svg: '<path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.7-3.7a6 6 0 0 1-7.9 7.9l-6.9 6.9a2.1 2.1 0 0 1-3-3l6.9-6.9a6 6 0 0 1 7.9-7.9l-3.7 3.7z"/>',
      },
      consumable: {
        label: "Medykamenty i Mikstury",
        color: "var(--gm-emerald)",
        svg: '<path d="M9 3h6"/><path d="M10 3v5.2L5.2 17a2.5 2.5 0 0 0 2.2 3.7h9.2a2.5 2.5 0 0 0 2.2-3.7L14 8.2V3"/><path d="M7.5 14.5h9"/>',
      },
      supply: {
        label: "Zaopatrzenie",
        color: "var(--gm-text-secondary)",
        svg: '<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9L12 3z"/><path d="M12 12l8-4.5"/><path d="M12 12v9"/><path d="M12 12L4 7.5"/>',
      },
      magic_stone: {
        label: "Kamienie magiczne",
        color: "var(--gm-purple)",
        svg: '<path d="M6 3h12l4 6-10 12L2 9l4-6z"/><path d="M2 9h20"/><path d="M12 21L8 9l4-6 4 6-4 12z"/>',
      },
      misc: {
        label: "Inne",
        color: "var(--gm-text-secondary)",
        svg: '<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9L12 3z"/><path d="M12 12l8-4.5"/><path d="M12 12v9"/><path d="M12 12L4 7.5"/>',
      },
    };

    const ARMOR_TIER_DEFAULTS = {
      leather: { name: "Skórzana", hp: 5, red: 0, def: 0, ap: 0, stam: 0, move: 0 },
      half_plate: { name: "Półpłytowa", hp: 5, red: 1, def: 0.5, ap: 0.25, stam: 0.125, move: 1 },
      plate: { name: "Płytowa", hp: 5, red: 3, def: 1, ap: 0.5, stam: 0.25, move: 1.5 },
      steel: { name: "Stalowa", hp: 5, red: 5, def: 2, ap: 1, stam: 0.5, move: 2 },
    };

    const STAT_LABELS = {
      str: "Siła",
      dex: "Zwinność",
      wis: "Wiedza",
      cha: "Charyzma",
      max_hp: "Max HP",
      defense: "Obrona",
      max_ap: "Max PA",
      max_stamina: "Wytrwałość",
      movement: "Ruch",
      max_mana: "Max Mana",
      mana_per_turn: "Mana/tura",
      max_armor_slots: "Sloty zbroi",
      backpack_space: "Poj. Plecaka",
      quick_space: "Poj. Podręcznych",
      quiver_space: "Poj. Kołczanu",
      back_space: "Poj. Pleców",
    };

    function formatStatKey(stat) {
      if (typeof stat === "string") return STAT_LABELS[stat] || stat;
      if (stat && typeof stat === "object" && stat.custom) return stat.custom;
      return String(stat ?? "");
    }

    function formatCardsCount(n) {
      if (!n) return "";
      if (n === 1) return "1 karta";
      if (n >= 2 && n <= 4) return `${n} karty`;
      return `${n} kart`;
    }

    function pct(current, max) {
      if (!max || max <= 0) return 0;
      return Math.min(100, Math.max(0, (current / max) * 100));
    }

    function itemTotalSpace(it) {
      if (it.repair_kit_silver !== null && it.repair_kit_silver !== undefined) {
        return Number(it.repair_kit_silver) * REPAIR_KIT_SPACE_PER_SILVER;
      }
      return Math.max(0, Number(it.space_taken || 0)) * Math.max(1, Number(it.quantity || 1));
    }

    function renderWagonItemCard(it) {
      const expanded = state.expandedWagonIds.has(it.id);
      const cat = CATEGORY_META[it.category] || CATEGORY_META.misc;
      const qtyBadge =
        it.repair_kit_silver !== null && it.repair_kit_silver !== undefined
          ? `<span class="gm-badge amber">${esc(it.repair_kit_silver)} Ag</span>`
          : it.quantity > 1
            ? `<span class="gm-badge">×${esc(it.quantity)}</span>`
            : "";
      const cardsLabel = formatCardsCount((it.actions || []).length);
      const cardsBadge = cardsLabel ? `<span class="gm-badge sky">${esc(cardsLabel)}</span>` : "";
      const totalSpace = itemTotalSpace(it);

      let bodyHtml = "";
      if (expanded) {
        const parts = [];

        // Armor stats table
        if (it.armor_tier && ARMOR_TIER_DEFAULTS[it.armor_tier]) {
          const def = ARMOR_TIER_DEFAULTS[it.armor_tier];
          const ov = it.armor_override;
          const hp = ov ? ov.hp_per_fragment : def.hp;
          const red = ov ? ov.reduction_per_fragment : def.red;
          const dPen = ov ? ov.defense_penalty : def.def;
          const aPen = ov ? ov.ap_penalty : def.ap;
          const sPen = ov ? ov.stamina_penalty : def.stam;
          const mPen = ov ? ov.movement_penalty : def.move;
          parts.push(`
            <div class="gm-table-wrap">
              <table class="gm-table">
                <thead>
                  <tr>
                    <th>Typ zbroi</th>
                    <th>HP / fragm.</th>
                    <th>Redukcja</th>
                    <th>Kara Obrony</th>
                    <th>Kara PA</th>
                    <th>Kara Wytrz.</th>
                    <th>Kara Ruchu</th>
                  </tr>
                </thead>
                <tbody>
                  <tr>
                    <td><strong>${esc(def.name)}</strong></td>
                    <td class="gm-cell-mono">+${esc(hp)}</td>
                    <td class="gm-cell-mono">${esc(red)}</td>
                    <td class="gm-cell-mono">${dPen > 0 ? `-${fmtNum(dPen)}` : "0"}</td>
                    <td class="gm-cell-mono">${aPen > 0 ? `-${fmtNum(aPen)}` : "0"}</td>
                    <td class="gm-cell-mono">${sPen > 0 ? `-${fmtNum(sPen)}` : "0"}</td>
                    <td class="gm-cell-mono">${mPen > 0 ? `-${fmtNum(mPen)}` : "0"}</td>
                  </tr>
                </tbody>
              </table>
            </div>
          `);
        }

        // Action cards grid
        if ((it.actions || []).length > 0) {
          const actionCards = it.actions
            .map((act) => {
              const actBullets = String(act.description || "")
                .split("||")
                .map((s) => s.trim())
                .filter(Boolean);
              const dash = (v) => (!v || String(v).trim().toLowerCase() === "x" ? "—" : String(v).trim());
              return `
                <div class="gm-wagon-action-card">
                  <div class="gm-wagon-action-head">
                    <div class="gm-wagon-action-title">
                      <span class="gm-badge amber">#${esc(act.card_value)}</span>
                      <span>${esc(act.action_name)}</span>
                    </div>
                    <span class="gm-badge sky">${fmtNum(act.action_cost)} PA</span>
                  </div>
                  <div class="gm-wagon-action-stats">
                    <span>Trafienie: <strong>${esc(dash(act.hit_roll))}</strong></span>
                    <span>Obrażenia: <strong>${esc(dash(act.damage_roll))}</strong></span>
                    <span>Zasięg: <strong>${esc(dash(act.range))}</strong></span>
                    <span>Cele: <strong>${esc(dash(act.targets))}</strong></span>
                    <span>Tura: <strong>${esc(dash(act.turn_execution))}</strong></span>
                  </div>
                  ${
                    actBullets.length > 0
                      ? `<ul class="gm-wagon-bullets">${actBullets.map((b) => `<li>${esc(b)}</li>`).join("")}</ul>`
                      : ""
                  }
                </div>
              `;
            })
            .join("");
          parts.push(`<div class="gm-wagon-actions-grid">${actionCards}</div>`);
        }

        // Description bullets
        const descBullets = String(it.description || "")
          .split("||")
          .map((s) => s.trim())
          .filter((s) => s && !(it.armor_tier && s.startsWith("1 slot zbroi")));
        if (descBullets.length > 0) {
          parts.push(
            `<ul class="gm-wagon-bullets">${descBullets.map((b) => `<li>${esc(b)}</li>`).join("")}</ul>`,
          );
        }

        // Extra item tags & stat modifiers
        const chips = [];
        if (it.container) {
          const kindLabel =
            it.container.kind === "backpack"
              ? "Plecak"
              : it.container.kind === "quiver"
                ? "Kołczan"
                : "Pasek";
          chips.push(`<span class="gm-badge sky">Pojemnik (${kindLabel}): +${fmtNum(it.container.bonus_space)}</span>`);
        }
        if (it.has_pockets) {
          chips.push(`<span class="gm-badge sky">Kieszenie (+5)</span>`);
        }
        if (it.consumable) {
          chips.push(
            `<span class="gm-badge online">Użycia: ${esc(it.current_uses ?? 1)} / ${esc(it.consumable.max_uses)}</span>`,
          );
        }
        if (it.repair_kit_silver !== null && it.repair_kit_silver !== undefined) {
          chips.push(`<span class="gm-badge amber">Budżet napraw: ${esc(it.repair_kit_silver)} Ag</span>`);
        }
        if (it.magic_capacity !== null && it.magic_capacity !== undefined) {
          chips.push(`<span class="gm-badge purple">Pojemność many: ${esc(it.magic_capacity)}</span>`);
        }
        for (const m of it.modifiers || []) {
          const opStr =
            m.op === "mult"
              ? `×${fmtNum(m.value)}`
              : `${Number(m.value) >= 0 ? "+" : ""}${fmtNum(m.value)}`;
          chips.push(`<span class="gm-badge amber">${esc(formatStatKey(m.stat))}: ${esc(opStr)}</span>`);
        }
        if (chips.length > 0) {
          parts.push(`<div class="gm-meta-row">${chips.join("")}</div>`);
        }

        if (parts.length === 0) {
          parts.push(`<div class="gm-muted">Brak dodatkowego opisu i właściwości.</div>`);
        }

        bodyHtml = `<div class="gm-wagon-body">${parts.join("")}</div>`;
      }

      return `
        <div class="gm-wagon-card ${expanded ? "expanded" : ""}">
          <button type="button" class="gm-wagon-header" data-action="toggle-wagon-item" data-id="${esc(it.id)}">
            <span class="gm-wagon-icon" style="color:${cat.color}">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">${cat.svg}</svg>
            </span>
            <span class="gm-wagon-main">
              <span class="gm-wagon-name">${esc(it.name)}</span>
              ${qtyBadge}
              <span class="gm-badge">${esc(cat.label)}</span>
              ${cardsBadge}
            </span>
            <span class="gm-wagon-space" title="Zajmowane miejsce">${fmtNum(totalSpace)}</span>
            <span class="gm-wagon-chev">▸</span>
          </button>
          ${bodyHtml}
        </div>
      `;
    }

    function fmtTs(epoch) {
      if (!epoch) return "—";
      try {
        return new Date(Number(epoch) * 1000).toLocaleString("pl-PL");
      } catch (_) {
        return String(epoch);
      }
    }

    function randomPassword(len = DEFAULT_PASSWORD_LEN) {
      const alphabet = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$";
      const arr = new Uint32Array(len);
      crypto.getRandomValues(arr);
      let out = "";
      for (let i = 0; i < len; i++) {
        out += alphabet[arr[i] % alphabet.length];
      }
      return out;
    }

    async function copyText(text) {
      try {
        await navigator.clipboard.writeText(text);
        toast("Skopiowano do schowka", "ok");
      } catch (_) {
        const ta = document.createElement("textarea");
        ta.value = text;
        document.body.appendChild(ta);
        ta.select();
        document.execCommand("copy");
        document.body.removeChild(ta);
        toast("Skopiowano do schowka", "ok");
      }
    }

    function toast(msg, kind = "ok") {
      let box = document.getElementById("gm-toasts");
      if (!box) {
        box = document.createElement("div");
        box.id = "gm-toasts";
        box.className = "gm-toasts";
        document.body.appendChild(box);
      }
      const el = document.createElement("div");
      el.className = `gm-toast ${kind}`;
      el.textContent = msg;
      box.appendChild(el);
      setTimeout(() => el.remove(), TOAST_TTL_MS);
    }

    async function apiJson(url, options = {}) {
      const resp = await fetch(url, {
        credentials: "same-origin",
        headers: {
          "Content-Type": "application/json",
          ...(options.headers || {}),
        },
        ...options,
      });
      const data = await resp.json().catch(() => ({}));
      if (!resp.ok) {
        throw new Error(data.error || `HTTP ${resp.status}`);
      }
      return data;
    }

    // --- Live WebSocket ---
    function connectGmWs() {
      if (state.reconnectTimer) {
        clearTimeout(state.reconnectTimer);
        state.reconnectTimer = null;
      }
      const proto = window.location.protocol === "https:" ? "wss:" : "ws:";
      const ws = new WebSocket(`${proto}//${window.location.host}/ws/gm`);
      state.ws = ws;

      ws.onopen = () => {
        state.wsConnected = true;
        render();
      };

      ws.onmessage = (ev) => {
        try {
          const msg = JSON.parse(ev.data);
          switch (msg.type) {
            case "initial_state":
              state.players.clear();
              for (const p of msg.players || []) {
                state.players.set(p.account_id, p);
              }
              if (msg.wagon) state.wagon = msg.wagon;
              render();
              break;
            case "player_updated":
              if (msg.player) {
                state.players.set(msg.player.account_id, msg.player);
                syncAccountPresenceFromPlayer(msg.player);
                render();
              }
              break;
            case "player_presence": {
              const existing = state.players.get(msg.account_id);
              if (existing) {
                existing.online = msg.online;
                existing.active_connections = msg.active_connections;
                if (msg.last_seen_at) existing.last_seen_at = msg.last_seen_at;
              }
              const acc = state.accounts.find((a) => a.id === msg.account_id);
              if (acc) {
                acc.online = msg.online;
                acc.active_connections = msg.active_connections;
                if (msg.last_seen_at) acc.last_seen_at = msg.last_seen_at;
              }
              render();
              break;
            }
            case "player_removed":
              state.players.delete(msg.account_id);
              state.accounts = state.accounts.filter((a) => a.id !== msg.account_id);
              render();
              break;
            case "wagon_sync":
              if (msg.wagon) {
                state.wagon = msg.wagon;
                render();
              }
              break;
          }
        } catch (err) {
          console.error("GM WS parse error:", err);
        }
      };

      ws.onclose = () => {
        state.wsConnected = false;
        render();
        state.reconnectTimer = setTimeout(connectGmWs, WS_RECONNECT_MS);
      };
    }

    function syncAccountPresenceFromPlayer(p) {
      const acc = state.accounts.find((a) => a.id === p.account_id);
      if (acc) {
        acc.character_name = p.character_name;
        acc.online = p.online;
        acc.active_connections = p.active_connections;
        if (p.last_seen_at) acc.last_seen_at = p.last_seen_at;
      }
    }

    // --- Data loaders ---
    async function loadAccounts() {
      try {
        state.accounts = await apiJson("/api/gm/accounts");
        render();
      } catch (err) {
        toast(`Błąd ładowania kont: ${err.message}`, "err");
      }
    }

    async function loadTables() {
      try {
        const res = await apiJson("/api/gm/db/tables");
        state.tables = res.tables || [];
        if (
          state.tables.length > 0 &&
          !state.tables.some((t) => t.name === state.selectedTable)
        ) {
          state.selectedTable = state.tables[0].name;
        }
        await loadTableRows();
      } catch (err) {
        toast(`Błąd ładowania tabel SQLite: ${err.message}`, "err");
      }
    }

    async function loadTableRows() {
      if (!state.selectedTable) return;
      const params = new URLSearchParams({
        page: String(state.browsePage),
        page_size: String(state.browsePageSize),
      });
      if (state.browseSearch.trim()) {
        params.set("search", state.browseSearch.trim());
      }
      if (state.browseSortCol) {
        params.set("sort_col", state.browseSortCol);
        params.set("sort_dir", state.browseSortDir);
      }
      try {
        state.browse = await apiJson(
          `/api/gm/db/tables/${encodeURIComponent(state.selectedTable)}?${params.toString()}`,
        );
        render();
      } catch (err) {
        toast(`Błąd odczytu tabeli: ${err.message}`, "err");
      }
    }

    async function runSqlConsole() {
      state.sqlError = null;
      try {
        state.sqlResult = await apiJson("/api/gm/db/query", {
          method: "POST",
          body: JSON.stringify({ sql: state.sqlText }),
        });
      } catch (err) {
        state.sqlResult = null;
        state.sqlError = err.message;
      }
      render();
    }

    // --- Render helpers ---
    function renderPlayerCard(p) {
      const hpPct = pct(p.hp_current, p.hp_max);
      const armorPct = pct(p.armor_current, p.armor_max);
      const apPct = pct(p.ap_current, p.ap_max);
      const manaPct = pct(p.mana_current, p.mana_max);

      const statusBadge = p.online
        ? `<span class="gm-badge online"><span class="gm-dot online"></span>Online${p.active_connections > 1 ? ` (${p.active_connections})` : ""}</span>`
        : `<span class="gm-badge offline" title="Ostatnio: ${esc(fmtTs(p.last_seen_at))}"><span class="gm-dot offline"></span>Offline</span>`;

      const statusesHtml =
        (p.active_statuses || []).length > 0
          ? p.active_statuses.map((s) => `<span class="gm-badge purple">${esc(s)}</span>`).join("")
          : `<span class="gm-muted">Brak aktywnych statusów</span>`;

      return `
        <div class="gm-player-card ${p.online ? "online" : ""}">
          <div class="gm-player-col">
            <div class="gm-player-head">
              <div class="gm-player-title">
                <span class="gm-player-name">${esc(p.character_name)}</span>
                <span class="gm-badge amber">Poz. ${esc(p.level)}</span>
                <span class="gm-player-user">@${esc(p.username)}</span>
              </div>
              ${statusBadge}
            </div>

            <div class="gm-bar-group">
              <div class="gm-bar-label">
                <span style="color:var(--gm-emerald)">Zdrowie</span>
                <span class="gm-bar-val" style="color:var(--gm-emerald)">${p.hp_current} / ${p.hp_max}</span>
              </div>
              <div class="gm-bar-track"><div class="gm-bar-fill hp" style="width:${hpPct}%"></div></div>
            </div>

            <div class="gm-bar-group">
              <div class="gm-bar-label">
                <span style="color:var(--gm-sky)">Pancerz · Red. ${p.armor_reduction} · ${p.armor_slots_used}/${p.armor_slots_max}</span>
                <span class="gm-bar-val" style="color:var(--gm-sky)">${p.armor_current} / ${p.armor_max}</span>
              </div>
              <div class="gm-bar-track"><div class="gm-bar-fill armor" style="width:${armorPct}%"></div></div>
            </div>

            <div class="gm-bar-group">
              <div class="gm-bar-label">
                <span style="color:var(--gm-amber)">Punkty Akcji</span>
                <span class="gm-bar-val" style="color:var(--gm-amber)">${fmtNum(p.ap_current)} / ${fmtNum(p.ap_max)}</span>
              </div>
              <div class="gm-bar-track"><div class="gm-bar-fill ap" style="width:${apPct}%"></div></div>
            </div>

            <div class="gm-bar-group">
              <div class="gm-bar-label">
                <span style="color:#a855f7">Mana na dzień${p.mana_per_turn > 0 ? ` · ${p.mana_per_turn}/turę` : ""}</span>
                <span class="gm-bar-val" style="color:#c084fc">${p.mana_current} / ${p.mana_max}</span>
              </div>
              <div class="gm-bar-track"><div class="gm-bar-fill mana" style="width:${manaPct}%"></div></div>
            </div>
          </div>

          <div class="gm-player-col mid">
            <div class="gm-col-caption">Główne Statystyki</div>
            <div class="gm-core-grid">
              <div class="gm-stat-tile str"><span class="lbl">Siła</span><span class="val">${p.str_total}</span></div>
              <div class="gm-stat-tile dex"><span class="lbl">Zwinność</span><span class="val">${p.dex_total}</span></div>
              <div class="gm-stat-tile wis"><span class="lbl">Wiedza</span><span class="val">${p.wis_total}</span></div>
              <div class="gm-stat-tile cha"><span class="lbl">Charyzma</span><span class="val">${p.cha_total}</span></div>
            </div>
          </div>

          <div class="gm-player-col" style="justify-content:center;">
            <div class="gm-col-caption">Pozostałe Statystyki</div>
            <div class="gm-derived-grid">
              <div class="gm-derived-tile"><span class="lbl" style="color:var(--gm-sky)">Obrona</span><span class="val">${p.defense}</span></div>
              <div class="gm-derived-tile"><span class="lbl" style="color:var(--gm-rose)">Wytrwałość</span><span class="val">${p.stamina}</span></div>
              <div class="gm-derived-tile"><span class="lbl" style="color:var(--gm-emerald)">Ruch</span><span class="val">${p.movement}</span></div>
            </div>
            <div class="gm-meta-row">
              <span class="gm-badge amber">${p.wallet.gold} Au · ${p.wallet.silver} Ag · ${p.wallet.copper} Cu</span>
              <span class="gm-badge">${p.item_count} przedm.</span>
            </div>
            <div class="gm-meta-row">${statusesHtml}</div>
          </div>
        </div>
      `;
    }

    function renderWagonPanel() {
      const wagonItems = state.wagon.items || [];
      const wagonUsed = wagonItems.reduce((sum, it) => sum + itemTotalSpace(it), 0);
      const hasMax = state.wagon.max_space !== null && state.wagon.max_space !== undefined;
      const wagonMax = hasMax ? Number(state.wagon.max_space) : null;
      const wagonOver = hasMax && wagonUsed > wagonMax + 1e-6;
      const wagonPct = hasMax ? (wagonMax > 0 ? pct(wagonUsed, wagonMax) : wagonUsed > 0 ? 100 : 0) : 0;
      const wagonCap = hasMax ? `${fmtNum(wagonUsed)} / ${fmtNum(wagonMax)}` : `${fmtNum(wagonUsed)} / ∞`;
      const allExpanded =
        wagonItems.length > 0 && wagonItems.every((it) => state.expandedWagonIds.has(it.id));

      const wagonListHtml =
        wagonItems.length === 0
          ? `<div class="gm-muted" style="margin-top:8px;">Wóz jest pusty.</div>`
          : `<div class="gm-wagon-list">${wagonItems.map(renderWagonItemCard).join("")}</div>`;

      return `
        <div class="gm-panel">
          <div class="gm-panel-header" style="margin-bottom:${hasMax ? "8px" : "4px"};">
            <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap;">
              <h2 class="gm-panel-title">Wóz</h2>
              <span class="gm-badge ${wagonOver ? "rose" : "amber"}">${wagonCap}</span>
              <span class="gm-badge">${wagonItems.length} poz.</span>
            </div>
            ${
              wagonItems.length > 0
                ? `<button class="gm-btn sm" data-action="toggle-all-wagon">${allExpanded ? "Zwiń wszystkie" : "Rozwiń wszystkie"}</button>`
                : ""
            }
          </div>
          ${
            hasMax
              ? `<div class="gm-bar-track" style="height:8px;"><div class="gm-bar-fill ${wagonOver ? "over" : "ap"}" style="width:${wagonPct}%"></div></div>`
              : ""
          }
          ${wagonListHtml}
        </div>
      `;
    }

    function renderPlayersTab() {
      const list = Array.from(state.players.values()).sort((a, b) => {
        if (a.online !== b.online) return a.online ? -1 : 1;
        return a.username.localeCompare(b.username, "pl");
      });

      const cardsHtml =
        list.length === 0
          ? `<div class="gm-panel"><div class="gm-muted">Brak kont graczy. Przejdź do zakładki <strong>Konta</strong>, aby utworzyć pierwszego gracza.</div></div>`
          : list.map(renderPlayerCard).join("");

      return `
        <div class="gm-players-list">${cardsHtml}</div>
        ${renderWagonPanel()}
      `;
    }

    function renderAccountsTab() {
      const credsBanner = state.createdCreds
        ? `
          <div class="gm-banner">
            <div>
              <strong>Utworzono konto!</strong>
              Login: <code>${esc(state.createdCreds.username)}</code> ·
              Hasło: <code>${esc(state.createdCreds.password)}</code>
              ${state.createdCreds.character_name ? `· Postać: <strong>${esc(state.createdCreds.character_name)}</strong>` : ""}
            </div>
            <div style="display:flex;gap:8px;">
              <button class="gm-btn sm emerald" data-action="copy-created-creds">Kopiuj dane logowania</button>
              <button class="gm-btn sm" data-action="dismiss-created-creds">Zamknij</button>
            </div>
          </div>
        `
        : "";

      const rowsHtml = state.accounts
        .map((a) => {
          const isSelf = a.id === me.account_id;
          const isGm = a.role === "gm";
          const presence = isGm
            ? `<span class="gm-badge purple">GM</span>`
            : a.online
              ? `<span class="gm-badge online"><span class="gm-dot online"></span>Online (${a.active_connections})</span>`
              : `<span class="gm-badge offline"><span class="gm-dot offline"></span>Offline</span>`;

          return `
            <tr>
              <td>${presence}</td>
              <td class="gm-cell-mono"><strong>${esc(a.username)}</strong></td>
              <td>${a.character_name ? esc(a.character_name) : '<span class="gm-null">—</span>'}</td>
              <td><span class="gm-badge ${isGm ? "purple" : "sky"}">${isGm ? "GM" : "Gracz"}</span></td>
              <td class="gm-muted">${esc(fmtTs(a.last_seen_at))}</td>
              <td class="gm-muted">${esc(fmtTs(a.created_at))}</td>
              <td>
                <div style="display:flex;gap:6px;flex-wrap:wrap;">
                  <button class="gm-btn sm sky" data-action="open-reset" data-id="${a.id}">Resetuj hasło</button>
                  ${
                    !isSelf && !isGm
                      ? `<button class="gm-btn sm danger" data-action="open-delete" data-id="${a.id}">Usuń</button>`
                      : ""
                  }
                </div>
              </td>
            </tr>
          `;
        })
        .join("");

      return `
        <div class="gm-panel">
          <div class="gm-panel-header">
            <h2 class="gm-panel-title">Nowe konto gracza</h2>
          </div>
          <form id="gm-create-account-form" class="gm-form-grid">
            <div class="gm-field">
              <label for="new-acc-user">Login</label>
              <input id="new-acc-user" class="gm-input" type="text" required minlength="2" placeholder="np. khorak" autocomplete="off" />
            </div>
            <div class="gm-field">
              <label for="new-acc-char">Nazwa postaci</label>
              <input id="new-acc-char" class="gm-input" type="text" placeholder="opcjonalnie" autocomplete="off" />
            </div>
            <div class="gm-field">
              <label for="new-acc-pass">Hasło</label>
              <div class="gm-input-row">
                <input id="new-acc-pass" class="gm-input" type="text" required minlength="4" placeholder="min. 4 znaki" autocomplete="off" />
                <button type="button" class="gm-btn sm" data-action="gen-create-pass">Generuj</button>
              </div>
            </div>
            <div class="gm-field">
              <button type="submit" class="gm-btn primary">Utwórz konto</button>
            </div>
          </form>
          ${credsBanner}
        </div>

        <div class="gm-panel">
          <div class="gm-panel-header">
            <h2 class="gm-panel-title">Import ze starej wersji (JSON)</h2>
            <span class="gm-muted" style="font-size:12px;">Postać (*.json) lub Wóz (wagon.json) · notatki są pomijane</span>
          </div>
          <form id="gm-import-json-form" class="gm-form-grid">
            <div class="gm-field" style="grid-column: 1 / -1;">
              <label for="gm-import-file">Plik JSON</label>
              <div class="gm-input-row">
                <input id="gm-import-file" class="gm-input" type="file" accept=".json,application/json" />
                ${
                  state.importDraft
                    ? `<button type="button" class="gm-btn sm" data-action="clear-import-draft">Wyczyść</button>`
                    : ""
                }
              </div>
              ${
                state.importDraft
                  ? `<div style="margin-top:6px;font-size:12px;">
                       <span class="gm-badge ${state.importDraft.kind === "wagon" ? "amber" : "emerald"}">
                         ${esc(state.importDraft.filename)}
                       </span>
                       <span class="gm-muted" style="margin-left:8px;">${esc(state.importDraft.summary)}</span>
                     </div>`
                  : ""
              }
            </div>
            ${
              state.importDraft && state.importDraft.kind === "character"
                ? `
                  <div class="gm-field">
                    <label for="gm-import-user">Login konta</label>
                    <input id="gm-import-user" class="gm-input" type="text" required minlength="2" value="${esc(state.importDraft.username)}" placeholder="np. khorak" autocomplete="off" />
                  </div>
                  <div class="gm-field">
                    <label for="gm-import-pass">Hasło (dla nowego konta)</label>
                    <div class="gm-input-row">
                      <input id="gm-import-pass" class="gm-input" type="text" required minlength="4" value="${esc(state.importDraft.password)}" placeholder="min. 4 znaki" autocomplete="off" />
                      <button type="button" class="gm-btn sm" data-action="gen-import-pass">Generuj</button>
                    </div>
                  </div>
                `
                : ""
            }
            ${
              state.importDraft
                ? `
                  <div class="gm-field">
                    <button type="submit" class="gm-btn emerald" ${state.importDraft.busy ? "disabled" : ""}>
                      ${
                        state.importDraft.busy
                          ? "Importowanie…"
                          : state.importDraft.kind === "wagon"
                            ? "Importuj Wóz"
                            : "Importuj i utwórz konto"
                      }
                    </button>
                  </div>
                `
                : ""
            }
          </form>
        </div>

        <div class="gm-panel">
          <div class="gm-panel-header">
            <h2 class="gm-panel-title">Konta (${state.accounts.length})</h2>
            <button class="gm-btn sm" data-action="refresh-accounts">Odśwież</button>
          </div>
          <div class="gm-table-wrap">
            <table class="gm-table">
              <thead>
                <tr>
                  <th>Status</th>
                  <th>Login</th>
                  <th>Postać</th>
                  <th>Rola</th>
                  <th>Ostatnio widziany</th>
                  <th>Utworzono</th>
                  <th>Akcje</th>
                </tr>
              </thead>
              <tbody>${rowsHtml || '<tr><td colspan="7" class="gm-muted">Brak kont.</td></tr>'}</tbody>
            </table>
          </div>
        </div>
      `;
    }

    function renderCellValue(colName, val, rowIndex) {
      if (val === null || val === undefined) {
        return `<span class="gm-null">NULL</span>`;
      }
      const str = typeof val === "string" ? val : JSON.stringify(val);
      const looksJson =
        (colName.endsWith("_json") ||
          (typeof val === "string" &&
            ((val.startsWith("{") && val.endsWith("}")) ||
              (val.startsWith("[") && val.endsWith("]"))))) &&
        str.length > 2;

      if (looksJson) {
        const previewLen = str.length;
        return `<button class="gm-btn sm sky" data-action="inspect-json" data-col="${esc(colName)}" data-row="${rowIndex}">{ JSON } ${(previewLen / 1024).toFixed(1)} KB</button>`;
      }

      if (
        (colName.endsWith("_at") || colName === "expires_at") &&
        typeof val === "number" &&
        val > MIN_EPOCH_TIMESTAMP
      ) {
        return `<span class="gm-cell-mono" title="${esc(String(val))}">${esc(fmtTs(val))}</span>`;
      }

      return `<div class="gm-cell-mono" title="${esc(str)}">${esc(str)}</div>`;
    }

    function renderSqliteTab() {
      const selectedMeta = state.tables.find((t) => t.name === state.selectedTable);

      const sidebarHtml = state.tables
        .map(
          (t) => `
          <button class="gm-table-item ${t.name === state.selectedTable ? "active" : ""}" data-action="select-table" data-table="${esc(t.name)}">
            <span>${esc(t.name)}</span>
            <span class="gm-badge">${t.row_count}</span>
          </button>
        `,
        )
        .join("");

      const schemaHtml = selectedMeta
        ? `
          <div class="gm-schema-box">
            <div class="gm-muted" style="font-weight:700;margin-bottom:4px;">Kolumny: ${esc(selectedMeta.name)}</div>
            ${selectedMeta.columns
              .map(
                (c) => `
                <div class="gm-schema-col">
                  <span>${c.pk ? "🔑 " : ""}${esc(c.name)}</span>
                  <span class="gm-muted">${esc(c.col_type || "ANY")}</span>
                </div>
              `,
              )
              .join("")}
          </div>
        `
        : "";

      const b = state.browse;
      const totalPages = b ? Math.max(1, Math.ceil(b.total_rows / b.page_size)) : 1;

      const browseTableHtml = b
        ? `
          <div class="gm-table-wrap">
            <table class="gm-table">
              <thead>
                <tr>
                  ${b.columns
                    .map((c) => {
                      const arrow =
                        state.browseSortCol === c
                          ? state.browseSortDir === "asc"
                            ? " ▲"
                            : " ▼"
                          : "";
                      return `<th class="sortable" data-action="sort-col" data-col="${esc(c)}">${esc(c)}${arrow}</th>`;
                    })
                    .join("")}
                </tr>
              </thead>
              <tbody>
                ${
                  b.rows.length === 0
                    ? `<tr><td colspan="${Math.max(1, b.columns.length)}" class="gm-muted">Brak pasujących wierszy.</td></tr>`
                    : b.rows
                        .map(
                          (row, rIdx) => `
                          <tr>
                            ${row
                              .map(
                                (cell, cIdx) =>
                                  `<td>${renderCellValue(b.columns[cIdx], cell, rIdx)}</td>`,
                              )
                              .join("")}
                          </tr>
                        `,
                        )
                        .join("")
                }
              </tbody>
            </table>
          </div>
          <div class="gm-pagination">
            <span>Wiersze: <strong>${b.total_rows}</strong> · Strona <strong>${b.page}</strong> z <strong>${totalPages}</strong></span>
            <div style="display:flex;gap:6px;">
              <button class="gm-btn sm" data-action="page-prev" ${b.page <= 1 ? "disabled" : ""}>← Poprzednia</button>
              <button class="gm-btn sm" data-action="page-next" ${b.page >= totalPages ? "disabled" : ""}>Następna →</button>
            </div>
          </div>
        `
        : `<div class="gm-muted">Wybierz tabelę z listy po lewej.</div>`;

      const sqlOutHtml = state.sqlError
        ? `<div class="gm-banner error">${esc(state.sqlError)}</div>`
        : state.sqlResult
          ? `
            <div class="gm-toolbar-row" style="margin-top:10px;margin-bottom:6px;">
              <span class="gm-muted">Wynik: <strong>${state.sqlResult.row_count}</strong> wierszy w <strong>${state.sqlResult.elapsed_ms} ms</strong>${state.sqlResult.truncated ? " (limit 500 wierszy)" : ""}</span>
            </div>
            <div class="gm-table-wrap">
              <table class="gm-table">
                <thead>
                  <tr>${state.sqlResult.columns.map((c) => `<th>${esc(c)}</th>`).join("")}</tr>
                </thead>
                <tbody>
                  ${
                    state.sqlResult.rows.length === 0
                      ? `<tr><td colspan="${Math.max(1, state.sqlResult.columns.length)}" class="gm-muted">Zapytanie nie zwróciło wierszy.</td></tr>`
                      : state.sqlResult.rows
                          .map(
                            (row, rIdx) => `
                            <tr>
                              ${row
                                .map(
                                  (cell, cIdx) =>
                                    `<td>${renderCellValue(state.sqlResult.columns[cIdx] || "", cell, SQL_RESULT_ROW_OFFSET + rIdx)}</td>`,
                                )
                                .join("")}
                            </tr>
                          `,
                          )
                          .join("")
                  }
                </tbody>
              </table>
            </div>
          `
          : "";

      return `
        <div class="gm-db-layout">
          <div class="gm-panel gm-db-sidebar">
            <div class="gm-panel-header" style="margin-bottom:6px;">
              <h2 class="gm-panel-title">Tabele SQLite</h2>
              <button class="gm-btn sm" data-action="refresh-db">Odśwież</button>
            </div>
            ${sidebarHtml || '<div class="gm-muted">Ładowanie…</div>'}
            ${schemaHtml}
            <div style="margin-top:10px;padding-top:10px;border-top:1px solid var(--gm-border);">
              <a href="/api/gm/db/backup" class="gm-btn emerald" style="width:100%;text-decoration:none;">⬇ Pobierz backup (.sqlite)</a>
            </div>
          </div>

          <div class="gm-db-main">
            <div class="gm-panel">
              <div class="gm-toolbar-row">
                <h2 class="gm-panel-title">Tabela: <code>${esc(state.selectedTable)}</code></h2>
                <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
                  <input id="gm-db-search" class="gm-input" style="width:240px;" type="search" placeholder="Szukaj we wszystkich kolumnach…" value="${esc(state.browseSearch)}" />
                  <button class="gm-btn sm primary" data-action="apply-db-search">Szukaj</button>
                </div>
              </div>
              ${browseTableHtml}
            </div>

            <div class="gm-panel">
              <div class="gm-panel-header" style="margin-bottom:8px;">
                <h2 class="gm-panel-title">Konsola SQL</h2>
                <span class="gm-badge sky">READ-ONLY</span>
              </div>
              <div class="gm-presets">
                <button class="gm-btn sm" data-action="sql-preset" data-sql="SELECT a.id, a.username, c.character_name, c.rev, datetime(c.updated_at, 'unixepoch', 'localtime') AS updated FROM accounts a LEFT JOIN characters c ON c.account_id = a.id ORDER BY a.id;">Konta i postacie</button>
                <button class="gm-btn sm" data-action="sql-preset" data-sql="SELECT id, sort_order, name, category, quantity, space_taken FROM wagon_items ORDER BY sort_order;">Zawartość Wozu</button>
                <button class="gm-btn sm" data-action="sql-preset" data-sql="SELECT s.account_id, a.username, datetime(s.created_at, 'unixepoch', 'localtime') AS logged_in, datetime(s.expires_at, 'unixepoch', 'localtime') AS expires FROM sessions s JOIN accounts a ON a.id = s.account_id ORDER BY s.created_at DESC;">Aktywne sesje</button>
                <button class="gm-btn sm" data-action="sql-preset" data-sql="SELECT character_name, rev, length(state_json) AS json_bytes FROM characters ORDER BY json_bytes DESC;">Rozmiar snapshotów</button>
              </div>
              <textarea id="gm-sql-input" class="gm-textarea" spellcheck="false">${esc(state.sqlText)}</textarea>
              <div style="display:flex;justify-content:flex-end;margin-top:8px;">
                <button class="gm-btn primary" data-action="run-sql">▶ Wykonaj zapytanie (Ctrl+Enter)</button>
              </div>
              ${sqlOutHtml}
            </div>
          </div>
        </div>
      `;
    }

    function renderModal() {
      const m = state.modal;
      if (!m) return "";

      if (m.type === "reset") {
        return `
          <div class="gm-modal-backdrop" data-action="close-modal-backdrop">
            <div class="gm-modal">
              <div class="gm-modal-header">
                <h3>Resetuj hasło: ${esc(m.account.username)}</h3>
                <button class="gm-btn sm" data-action="close-modal">✕</button>
              </div>
              <div class="gm-muted">Zresetowanie hasła natychmiast wyloguje aktywne sesje tego użytkownika.</div>
              <div class="gm-field">
                <label for="gm-reset-pass-input">Nowe hasło</label>
                <div class="gm-input-row">
                  <input id="gm-reset-pass-input" class="gm-input" type="text" value="${esc(m.newPassword || "")}" placeholder="min. 4 znaki" autocomplete="off" />
                  <button class="gm-btn sm" data-action="gen-reset-pass">Generuj</button>
                  <button class="gm-btn sm sky" data-action="copy-reset-pass">Kopiuj</button>
                </div>
              </div>
              <div class="gm-modal-footer">
                <button class="gm-btn" data-action="close-modal">Anuluj</button>
                <button class="gm-btn primary" data-action="confirm-reset">Zapisz nowe hasło</button>
              </div>
            </div>
          </div>
        `;
      }

      if (m.type === "delete") {
        return `
          <div class="gm-modal-backdrop" data-action="close-modal-backdrop">
            <div class="gm-modal">
              <div class="gm-modal-header">
                <h3 style="color:var(--gm-rose);">Usuń konto gracza</h3>
                <button class="gm-btn sm" data-action="close-modal">✕</button>
              </div>
              <div style="font-size:14px;line-height:1.5;">
                Czy na pewno chcesz trwale usunąć konto <strong>${esc(m.account.username)}</strong>
                ${m.account.character_name ? `(postać: <strong>${esc(m.account.character_name)}</strong>)` : ""}?
                <br/><span class="gm-muted">Wszystkie dane postaci i sesje tego gracza zostaną bezpowrotnie usunięte.</span>
              </div>
              <div class="gm-modal-footer">
                <button class="gm-btn" data-action="close-modal">Anuluj</button>
                <button class="gm-btn danger-solid" data-action="confirm-delete">Usuń trwale</button>
              </div>
            </div>
          </div>
        `;
      }

      if (m.type === "json") {
        return `
          <div class="gm-modal-backdrop" data-action="close-modal-backdrop">
            <div class="gm-modal wide">
              <div class="gm-modal-header">
                <h3>Podgląd JSON: <code>${esc(m.title)}</code></h3>
                <div style="display:flex;gap:8px;">
                  <button class="gm-btn sm sky" data-action="copy-json-modal">Kopiuj JSON</button>
                  <button class="gm-btn sm" data-action="close-modal">✕ Zamknij</button>
                </div>
              </div>
              <pre class="gm-json-pre">${esc(m.pretty)}</pre>
            </div>
          </div>
        `;
      }

      return "";
    }

    function render() {
      const onlineCount = Array.from(state.players.values()).filter((p) => p.online).length;
      const totalPlayers = state.players.size;

      const bodyHtml =
        state.tab === "players"
          ? renderPlayersTab()
          : state.tab === "accounts"
            ? renderAccountsTab()
            : renderSqliteTab();

      root.innerHTML = `
        <div class="gm-shell">
          <header class="gm-header">
            <div class="gm-brand">
              <h1>Giera Kajzera • GM</h1>
              <span class="gm-badge ${state.wsConnected ? "online" : "amber"}">
                <span class="gm-dot ${state.wsConnected ? "online" : "offline"}"></span>
                ${state.wsConnected ? "Live WS" : "Łączenie…"}
              </span>
            </div>

            <nav class="gm-nav">
              <button class="gm-tab-btn ${state.tab === "players" ? "active" : ""}" data-action="switch-tab" data-tab="players">
                Gracze na żywo
                <span class="gm-badge ${onlineCount > 0 ? "online" : ""}">${onlineCount}/${totalPlayers}</span>
              </button>
              <button class="gm-tab-btn ${state.tab === "accounts" ? "active" : ""}" data-action="switch-tab" data-tab="accounts">
                Konta
              </button>
              <button class="gm-tab-btn ${state.tab === "sqlite" ? "active" : ""}" data-action="switch-tab" data-tab="sqlite">
                Baza SQLite
              </button>
            </nav>

            <div class="gm-header-right">
              <span class="gm-muted">Zalogowano jako <strong style="color:var(--gm-text)">${esc(me.username)}</strong></span>
              <button class="gm-btn sm danger" data-action="logout">Wyloguj</button>
            </div>
          </header>

          ${bodyHtml}
        </div>
        ${renderModal()}
      `;

      wireDomListeners();
    }

    function wireDomListeners() {
      const createForm = document.getElementById("gm-create-account-form");
      if (createForm) {
        createForm.onsubmit = async (e) => {
          e.preventDefault();
          const username = document.getElementById("new-acc-user").value.trim();
          const character_name = document.getElementById("new-acc-char").value.trim();
          const password = document.getElementById("new-acc-pass").value;
          try {
            const created = await apiJson("/api/gm/accounts", {
              method: "POST",
              body: JSON.stringify({
                username,
                password,
                character_name: character_name || null,
              }),
            });
            state.createdCreds = {
              username: created.username,
              password,
              character_name: created.character_name,
            };
            toast(`Utworzono konto ${created.username}`, "ok");
            await loadAccounts();
          } catch (err) {
            toast(err.message, "err");
          }
        };
      }

      const importFile = document.getElementById("gm-import-file");
      if (importFile) {
        importFile.onchange = async () => {
          const file = importFile.files && importFile.files[0];
          if (!file) return;
          try {
            const text = await file.text();
            const parsed = JSON.parse(text);
            if (Array.isArray(parsed)) {
              state.importDraft = {
                kind: "wagon",
                filename: file.name,
                summary: `Wóz · ${parsed.length} przedmiotów`,
                username: "",
                password: "",
                payload: parsed,
                busy: false,
              };
            } else if (parsed && typeof parsed === "object" && typeof parsed.name === "string") {
              const stem = file.name.replace(/\.json$/i, "").replace(/[^a-zA-Z0-9._-]/g, "").toLowerCase();
              const lvl = parsed.level ?? 1;
              const itemsCount = Array.isArray(parsed.inventory) ? parsed.inventory.length : 0;
              const statusCount = Array.isArray(parsed.status_effects) ? parsed.status_effects.length : 0;
              state.importDraft = {
                kind: "character",
                filename: file.name,
                summary: `Postać: ${parsed.name} · Poz. ${lvl} · ${itemsCount} przedm. · ${statusCount} statusów`,
                username: stem || parsed.name.toLowerCase().replace(/\s+/g, "_"),
                password: randomPassword(12),
                payload: parsed,
                busy: false,
              };
            } else {
              toast("Nie rozpoznano formatu JSON (oczekiwano postaci lub tablicy Wozu).", "err");
              return;
            }
            render();
          } catch (err) {
            toast(`Nieprawidłowy plik JSON: ${err.message}`, "err");
          }
        };
      }

      const importForm = document.getElementById("gm-import-json-form");
      if (importForm) {
        importForm.onsubmit = async (e) => {
          e.preventDefault();
          const draft = state.importDraft;
          if (!draft || draft.busy) return;
          draft.busy = true;
          render();
          try {
            if (draft.kind === "wagon") {
              const res = await apiJson("/api/gm/import/wagon", {
                method: "POST",
                body: JSON.stringify({ items: draft.payload }),
              });
              toast(`Zaimportowano Wóz (${res.items_migrated} przedm.)`, "ok");
              state.importDraft = null;
              render();
            } else {
              const userInp = document.getElementById("gm-import-user");
              const passInp = document.getElementById("gm-import-pass");
              const username = userInp ? userInp.value.trim() : draft.username;
              const password = passInp ? passInp.value : draft.password;
              const res = await apiJson("/api/gm/import/character", {
                method: "POST",
                body: JSON.stringify({
                  username,
                  password,
                  export: draft.payload,
                }),
              });
              if (res.created) {
                state.createdCreds = {
                  username: res.username,
                  password,
                  character_name: res.character_name,
                };
              }
              const verb = res.created ? "Utworzono i zmigrowano" : "Zaktualizowano";
              toast(
                `${verb}: ${res.character_name} (${res.items_migrated} przedm., ${res.status_effects_migrated} statusów)`,
                "ok",
              );
              state.importDraft = null;
              await loadAccounts();
            }
          } catch (err) {
            if (state.importDraft) state.importDraft.busy = false;
            toast(err.message, "err");
            render();
          }
        };
      }

      const sqlInput = document.getElementById("gm-sql-input");
      if (sqlInput) {
        sqlInput.oninput = () => {
          state.sqlText = sqlInput.value;
        };
        sqlInput.onkeydown = (e) => {
          if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
            e.preventDefault();
            runSqlConsole();
          }
        };
      }

      const dbSearch = document.getElementById("gm-db-search");
      if (dbSearch) {
        dbSearch.onkeydown = (e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            state.browseSearch = dbSearch.value;
            state.browsePage = 1;
            loadTableRows();
          }
        };
      }
    }

    root.addEventListener("click", async (e) => {
      const target = e.target.closest("[data-action]");
      if (!target) return;
      const action = target.getAttribute("data-action");

      if (action === "close-modal-backdrop" && e.target !== target) return;

      switch (action) {
        case "switch-tab": {
          const tab = target.getAttribute("data-tab");
          state.tab = tab;
          render();
          if (tab === "accounts") await loadAccounts();
          if (tab === "sqlite") await loadTables();
          break;
        }
        case "logout":
          if (state.ws) state.ws.close();
          if (state.reconnectTimer) clearTimeout(state.reconnectTimer);
          await onLogout();
          break;
        case "toggle-wagon-item": {
          const id = Number(target.getAttribute("data-id"));
          if (state.expandedWagonIds.has(id)) {
            state.expandedWagonIds.delete(id);
          } else {
            state.expandedWagonIds.add(id);
          }
          render();
          break;
        }
        case "toggle-all-wagon": {
          const items = state.wagon.items || [];
          const allExpanded =
            items.length > 0 && items.every((it) => state.expandedWagonIds.has(it.id));
          if (allExpanded) {
            state.expandedWagonIds.clear();
          } else {
            for (const it of items) state.expandedWagonIds.add(it.id);
          }
          render();
          break;
        }
        case "gen-create-pass": {
          const inp = document.getElementById("new-acc-pass");
          if (inp) inp.value = randomPassword(12);
          break;
        }
        case "gen-import-pass": {
          const inp = document.getElementById("gm-import-pass");
          const pw = randomPassword(12);
          if (inp) inp.value = pw;
          if (state.importDraft) state.importDraft.password = pw;
          break;
        }
        case "clear-import-draft":
          state.importDraft = null;
          render();
          break;
        case "copy-created-creds":
          if (state.createdCreds) {
            await copyText(
              `Login: ${state.createdCreds.username}\nHasło: ${state.createdCreds.password}`,
            );
          }
          break;
        case "dismiss-created-creds":
          state.createdCreds = null;
          render();
          break;
        case "refresh-accounts":
          await loadAccounts();
          break;
        case "open-reset": {
          const id = Number(target.getAttribute("data-id"));
          const account = state.accounts.find((a) => a.id === id);
          if (account) {
            state.modal = { type: "reset", account, newPassword: randomPassword(12) };
            render();
          }
          break;
        }
        case "gen-reset-pass": {
          const inp = document.getElementById("gm-reset-pass-input");
          const pass = randomPassword(12);
          if (state.modal) state.modal.newPassword = pass;
          if (inp) inp.value = pass;
          break;
        }
        case "copy-reset-pass": {
          const inp = document.getElementById("gm-reset-pass-input");
          if (inp && inp.value) await copyText(inp.value);
          break;
        }
        case "confirm-reset": {
          const inp = document.getElementById("gm-reset-pass-input");
          const new_password = inp ? inp.value : "";
          if (!state.modal || state.modal.type !== "reset") break;
          try {
            await apiJson(`/api/gm/accounts/${state.modal.account.id}/reset-password`, {
              method: "POST",
              body: JSON.stringify({ new_password }),
            });
            toast(`Hasło dla ${state.modal.account.username} zostało zmienione`, "ok");
            state.modal = null;
            render();
          } catch (err) {
            toast(err.message, "err");
          }
          break;
        }
        case "open-delete": {
          const id = Number(target.getAttribute("data-id"));
          const account = state.accounts.find((a) => a.id === id);
          if (account) {
            state.modal = { type: "delete", account };
            render();
          }
          break;
        }
        case "confirm-delete": {
          if (!state.modal || state.modal.type !== "delete") break;
          const acc = state.modal.account;
          try {
            await apiJson(`/api/gm/accounts/${acc.id}`, { method: "DELETE" });
            toast(`Usunięto konto ${acc.username}`, "ok");
            state.modal = null;
            await loadAccounts();
          } catch (err) {
            toast(err.message, "err");
          }
          break;
        }
        case "close-modal":
        case "close-modal-backdrop":
          state.modal = null;
          render();
          break;
        case "refresh-db":
          await loadTables();
          break;
        case "select-table":
          state.selectedTable = target.getAttribute("data-table");
          state.browsePage = 1;
          state.browseSearch = "";
          state.browseSortCol = null;
          await loadTableRows();
          break;
        case "apply-db-search": {
          const inp = document.getElementById("gm-db-search");
          state.browseSearch = inp ? inp.value : "";
          state.browsePage = 1;
          await loadTableRows();
          break;
        }
        case "sort-col": {
          const col = target.getAttribute("data-col");
          if (state.browseSortCol === col) {
            state.browseSortDir = state.browseSortDir === "asc" ? "desc" : "asc";
          } else {
            state.browseSortCol = col;
            state.browseSortDir = "asc";
          }
          await loadTableRows();
          break;
        }
        case "page-prev":
          if (state.browsePage > 1) {
            state.browsePage -= 1;
            await loadTableRows();
          }
          break;
        case "page-next":
          state.browsePage += 1;
          await loadTableRows();
          break;
        case "sql-preset":
          state.sqlText = target.getAttribute("data-sql") || "";
          render();
          await runSqlConsole();
          break;
        case "run-sql": {
          const ta = document.getElementById("gm-sql-input");
          if (ta) state.sqlText = ta.value;
          await runSqlConsole();
          break;
        }
        case "inspect-json": {
          const col = target.getAttribute("data-col") || "json";
          const rIdx = Number(target.getAttribute("data-row"));
          let rawVal = null;
          if (rIdx >= SQL_RESULT_ROW_OFFSET && state.sqlResult) {
            const cIdx = state.sqlResult.columns.indexOf(col);
            const row = state.sqlResult.rows[rIdx - SQL_RESULT_ROW_OFFSET];
            if (row && cIdx >= 0) rawVal = row[cIdx];
          } else if (state.browse) {
            const cIdx = state.browse.columns.indexOf(col);
            const row = state.browse.rows[rIdx];
            if (row && cIdx >= 0) rawVal = row[cIdx];
          }
          let pretty = String(rawVal ?? "");
          try {
            pretty = JSON.stringify(
              typeof rawVal === "string" ? JSON.parse(rawVal) : rawVal,
              null,
              2,
            );
          } catch (_) {
            // keep raw string
          }
          state.modal = { type: "json", title: col, raw: pretty, pretty };
          render();
          break;
        }
        case "copy-json-modal":
          if (state.modal && state.modal.type === "json") {
            await copyText(state.modal.pretty);
          }
          break;
      }
    });

    render();
    connectGmWs();
    loadAccounts();
  };
})();
