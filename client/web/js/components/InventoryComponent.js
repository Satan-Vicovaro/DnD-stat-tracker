export class InventoryComponent {
  constructor(containerId) {
    this.containerId = containerId;
    this.characterData = null;
    this.wagonItems = [];
    this.expandedItems = new Set();
  }

  async init() {
    const response = await fetch("/components/inventory.html");
    const html = await response.text();
    document.getElementById(this.containerId).innerHTML = html;

    document.addEventListener("characterUpdated", (e) => {
      this.characterData = e.detail;
      this.render();
    });

    document.addEventListener("wagonUpdated", (e) => {
      this.wagonItems = e.detail || [];
      this.render();
    });

    document.addEventListener("forceWagonRefresh", () => {
      this.fetchWagon();
    });

    document
      .getElementById("btn-add-custom-item")
      .addEventListener("click", () => {
        if (window.itemEditorModal) {
          window.itemEditorModal.openNew();
        }
      });

    this.characterData = await eel.get_character()();
    this.fetchWagon();
    this.render();
  }

  async fetchWagon() {
    try {
      let domain = localStorage.getItem("syncDomain") || "localhost:8000";
      domain = domain.trim().replace(/^https?:\/\//i, "").replace(/^wss?:\/\//i, "").split("/")[0];
      const protocol = (window.location.protocol === "https:" || domain.includes("https")) ? "https:" : "http:";
      const url = `${protocol}//${domain}/api/wagon`;

      const res = await fetch(url);
      if (res.ok) {
        this.wagonItems = await res.json();
        this.render();
      }
    } catch (e) {
      console.warn("Failed to fetch initial wagon state:", e);
    }
  }

  async setLocation(index, newLocation) {
    const item = this.characterData.inventory[index];
    if (item.location === newLocation) return;

    if (newLocation === "WAGON") {
      try {
        let domain = localStorage.getItem("syncDomain") || "localhost:8000";
        domain = domain.trim().replace(/^https?:\/\//i, "").replace(/^wss?:\/\//i, "").split("/")[0];
        const protocol = (window.location.protocol === "https:" || domain.includes("https")) ? "https:" : "http:";
        const url = `${protocol}//${domain}/api/wagon/add`;

        const res = await fetch(url, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(item)
        });

        if (res.ok) {
          // Remove from local inventory
          this.characterData = await eel.remove_inventory_item(index)();
          document.dispatchEvent(
            new CustomEvent("characterUpdated", { detail: this.characterData }),
          );
        } else {
          alert("Nie udało się dodać przedmiotu do wozu.");
          this.render(); // Reset the select dropdown
        }
      } catch (e) {
        console.error("Failed to move item to wagon", e);
        alert("Błąd połączenia z serwerem.");
        this.render(); // Reset the select dropdown
      }
      return;
    }

    item.location = newLocation;
    const response = await eel.edit_inventory_item(index, item)();
    if (response && response._action_result && !response._action_result.success) {
      alert(response._action_result.message);
    }
    this.characterData = response;
    document.dispatchEvent(
      new CustomEvent("characterUpdated", { detail: this.characterData }),
    );
  }

  async dropItem(index) {
    if (confirm("Czy na pewno chcesz wyrzucić ten przedmiot?")) {
      this.characterData = await eel.remove_inventory_item(index)();
      document.dispatchEvent(
        new CustomEvent("characterUpdated", { detail: this.characterData }),
      );
    }
  }

  render() {
    if (!this.characterData) return;

    const spaces = this.characterData.inventory_space;
    if (spaces) {
      const BAR_CLASSES = {
        "emerald-500": "bg-emerald-500 shadow-sm shadow-emerald-950",
        "amber-500": "bg-amber-500 shadow-sm shadow-amber-950",
        "indigo-500": "bg-amber-500 shadow-sm shadow-amber-950",
        "blue-500": "bg-sky-500 shadow-sm shadow-sky-950",
        "rose-500": "bg-rose-500 shadow-sm shadow-rose-950",
      };

      // Helper to update a space bar
      const updateBar = (idPrefix, spaceData, colorKey) => {
        const spaceText = document.getElementById(
          `inventory-space-${idPrefix}-text`,
        );
        const spaceBar = document.getElementById(
          `inventory-space-${idPrefix}-bar`,
        );
        if (!spaceText || !spaceBar) return;

        spaceText.innerText = `${spaceData.used.toFixed(1)} / ${spaceData.max.toFixed(1)}`;
        const pct = Math.min(
          100,
          Math.max(0, (spaceData.used / (spaceData.max || 1)) * 100),
        );
        spaceBar.style.width = `${pct}%`;

        const isOver = spaceData.used > spaceData.max;
        spaceBar.className = `h-2 rounded-full transition-all duration-500 ${isOver ? 'bg-rose-500 shadow-sm shadow-rose-950' : (BAR_CLASSES[colorKey] || 'bg-amber-500')}`;
        spaceText.className = `font-mono text-sm font-bold ${isOver ? 'text-rose-400 font-extrabold' : 'text-slate-100'}`;
      };

      updateBar("quick", spaces.quick, "emerald-500");
      updateBar("backpack", spaces.backpack, "amber-500");
      updateBar("back", spaces.back, "blue-500");

      const quiverSection = document.getElementById("section-quiver");
      if (spaces.quiver) {
        quiverSection.classList.remove("hidden");
        updateBar("quiver", spaces.quiver, "rose-500");
      }
    }

    // Render Lists
    const eqList = document.getElementById("inventory-list-equipped");
    const bpList = document.getElementById("inventory-list-backpack");
    const backList = document.getElementById("inventory-list-back");
    const quiverList = document.getElementById("inventory-list-quiver");
    const stashList = document.getElementById("inventory-list-stash");
    const clothesList = document.getElementById("inventory-list-clothes");
    const wgList = document.getElementById("inventory-list-wagon");

    let eqHtml = "",
      bpHtml = "",
      backHtml = "",
      quiverHtml = "",
      stashHtml = "",
      clothesHtml = "",
      wgHtml = "";
    let eqCount = 0,
      bpCount = 0,
      backCount = 0,
      quiverCount = 0,
      stashCount = 0,
      clothesCount = 0,
      wgCount = 0;
    let hasClothesInInventory = false;

    const inventory = this.characterData.inventory || [];

    inventory.forEach((item, index) => {
      // Show CLOTHES section if there's a clothes item or any Armor item
      if (item.is_clothes || item.item_type === "Armor") {
        hasClothesInInventory = true;
      }
      const itemHtml = this.renderItemCard(item, index);
      if (item.location === "EQUIPPED") {
        eqHtml += itemHtml;
        eqCount++;
      } else if (item.location === "BACKPACK") {
        bpHtml += itemHtml;
        bpCount++;
      } else if (item.location === "BACK") {
        backHtml += itemHtml;
        backCount++;
      } else if (item.location === "QUIVER") {
        quiverHtml += itemHtml;
        quiverCount++;
      } else if (item.location === "CLOTHES") {
        clothesHtml += itemHtml;
        clothesCount++;
      } else if (item.location === "STASH") {
        stashHtml += itemHtml;
        stashCount++;
      }
    });

    (this.wagonItems || []).forEach((item) => {
      wgHtml += this.renderWagonItemCard(item);
      wgCount++;
    });

    if (eqList) eqList.innerHTML = eqHtml;
    if (bpList) bpList.innerHTML = bpHtml;
    if (backList) backList.innerHTML = backHtml;
    if (quiverList) quiverList.innerHTML = quiverHtml;
    if (clothesList) clothesList.innerHTML = clothesHtml;
    if (stashList) stashList.innerHTML = stashHtml;
    if (wgList) wgList.innerHTML = wgHtml;

    document
      .getElementById("inventory-empty-equipped")
      ?.classList.toggle("hidden", eqCount > 0);
    document
      .getElementById("inventory-empty-backpack")
      ?.classList.toggle("hidden", bpCount > 0);
    document
      .getElementById("inventory-empty-back")
      ?.classList.toggle("hidden", backCount > 0);
    document
      .getElementById("inventory-empty-quiver")
      ?.classList.toggle("hidden", quiverCount > 0);
    document
      .getElementById("inventory-empty-clothes")
      ?.classList.toggle("hidden", clothesCount > 0);
    document
      .getElementById("inventory-empty-stash")
      ?.classList.toggle("hidden", stashCount > 0);
    document
      .getElementById("inventory-empty-wagon")
      ?.classList.toggle("hidden", wgCount > 0);

    const clothesSection = document.getElementById("section-clothes");
    // Armor space bar in CLOTHES section header
    const armorData = this.characterData.armor;
    const clothesHeader = document.getElementById("clothes-armor-space-bar");
    if (clothesHeader && armorData) {
      const maxSpace = armorData.max_space || 24;
      const usedSpace = armorData.total_used_space || 0;
      const pct = Math.min(100, (usedSpace / maxSpace) * 100);
      const remaining = armorData.remaining_space ?? maxSpace;
      clothesHeader.innerHTML = `
        <div class="flex justify-between text-[10px] font-mono text-slate-400 mb-1">
          <span>Zbroja: <span class="text-sky-300">${usedSpace}</span>/<span class="text-slate-300">${maxSpace}</span></span>
          <span class="text-sky-300">Wolne: ${remaining}</span>
        </div>
        <div class="w-full bg-slate-950 rounded-full h-1.5 overflow-hidden border border-slate-800">
          <div class="h-1.5 rounded-full transition-all duration-300 ${pct >= 100 ? 'bg-rose-500' : pct > 70 ? 'bg-amber-500' : 'bg-sky-500'}" style="width: ${pct}%"></div>
        </div>
      `;
    }

    if (clothesSection) {
      if (hasClothesInInventory) {
        clothesSection.classList.remove("hidden");
      } else {
        clothesSection.classList.add("hidden");
      }
    }

    // Bind item actions (Move, Edit, Drop)
    this.bindItemActions();
  }

  renderItemCard(item, index) {
    const key = item.item_id ? item.item_id : `item_${index}`;
    const isExpanded = this.expandedItems.has(key);

    let modsHtml = "";
    if (item.modifiers && item.modifiers.length > 0) {
      modsHtml =
        `<div class="mt-2 flex flex-wrap gap-1">` +
        item.modifiers
          .map(
            (m) =>
              `<span class="bg-slate-800 text-amber-300 text-[10px] px-1.5 py-0.5 rounded border border-amber-500/30">${m.stat_name}: ${m.value > 0 ? "+" + m.value : m.value}</span>`,
          )
          .join("") +
        `</div>`;
    }

    const typeColor =
      item.item_type === "Weapon"
        ? "text-rose-300 font-semibold"
        : item.item_type === "Armor"
          ? "text-emerald-300 font-semibold"
          : "text-slate-300 font-medium";

    // Active Container logic
    const isActive = item.is_active_container;

    // Armor-specific state (when item is in CLOTHES slot)
    const isEquippedArmor = item.item_type === "Armor" && item.location === "CLOTHES";
    const armorData = this.characterData.armor;
    let armorFragmentHtml = "";
    if (isEquippedArmor && armorData) {
      // Find this item's fragment data from the armor view
      const fragData = (armorData.types || []).find(f => f.item_id === item.item_id);
      if (fragData) {
        const hpPct = fragData.max_hp > 0 ? (fragData.current_hp / fragData.max_hp) * 100 : 100;
        const hpColor = fragData.is_broken ? "text-rose-300" : hpPct < 50 ? "text-amber-300" : "text-emerald-300";
        const hpBarColor = fragData.is_broken ? "bg-rose-600" : hpPct < 50 ? "bg-amber-500" : "bg-emerald-500";
        const brokenBadge = fragData.is_broken
          ? `<span class="text-[8px] font-extrabold bg-rose-950/80 text-rose-400 border border-rose-500/50 px-1 py-0.5 rounded uppercase">ZNISZCZONY</span>`
          : "";
        armorFragmentHtml = `
          <div class="mt-1.5 flex flex-col gap-1">
            <div class="flex items-center gap-1.5">
              <div class="flex-1 h-1.5 bg-slate-950 rounded-full overflow-hidden border border-slate-800">
                <div class="h-1.5 rounded-full transition-all duration-300 ${hpBarColor}" style="width: ${Math.max(0, hpPct)}%"></div>
              </div>
              <span class="text-[10px] font-mono font-black ${hpColor} shrink-0">${fragData.current_hp}/${fragData.max_hp} HP</span>
              ${brokenBadge}
            </div>
          </div>`;
      }
    }

    const borderClass = isEquippedArmor
      ? ((armorData?.types || []).find(f => f.item_id === item.item_id)?.is_broken
          ? "border-rose-600/70 shadow-sm"
          : "border-sky-600/60 shadow-[0_0_8px_rgba(14,165,233,0.15)]")
      : isActive
      ? "border-amber-500/80 shadow-[0_0_10px_rgba(245,158,11,0.25)]"
      : "border-slate-800 shadow-sm";
    const spaceText = isActive
      ? `<span class="text-amber-400 font-bold">Daje miejsce: ${item.granted_space}</span>`
      : isEquippedArmor
      ? `<span class="text-sky-400 font-bold">Miejsce zbroi: ${item.space_taken}</span>`
      : `<span class="text-slate-400">Masa: ${item.space_taken}</span>`;
    const activeBadge = isActive
      ? `<span class="bg-amber-900/80 text-amber-300 text-[9px] px-1.5 py-0.5 rounded border border-amber-500/50">AKTYWNE POJEMNOŚĆ</span>`
      : isEquippedArmor
      ? `<span class="bg-sky-900/80 text-sky-300 text-[9px] px-1.5 py-0.5 rounded border border-sky-500/50">ZAŁOŻONA ZBROJA</span>`
      : "";

    const hasConsumable = item.consumable_effects
      ? Object.keys(item.consumable_effects).length > 0
      : false;
    const isDynamicHeal =
      item.consumable_effects && item.consumable_effects.dynamic_heal;
    const usesBadge =
      hasConsumable && item.max_uses > 0
        ? `<span class="bg-teal-900/80 text-teal-300 text-[9px] px-1.5 py-0.5 rounded border border-teal-500/50">Użycia: ${item.current_uses}/${item.max_uses}</span>`
        : "";

    const showQuiverOption = true;

    const providesSpace =
      item.modifiers &&
      item.modifiers.some((m) => {
        const match = [
          "backpack_space",
          "quick_space",
          "quiver_space",
          "back_space",
        ].includes(m.stat_name);
        return match;
      });

    const inventory = this.characterData.inventory || [];
    const sameLocIndices = inventory
      .map((inv, i) => ({ inv, i }))
      .filter((x) => x.inv.location === item.location)
      .map((x) => x.i);

    const currentPosInLoc = sameLocIndices.indexOf(index);
    const prevIndex = currentPosInLoc > 0 ? sameLocIndices[currentPosInLoc - 1] : null;
    const nextIndex = currentPosInLoc < sameLocIndices.length - 1 ? sameLocIndices[currentPosInLoc + 1] : null;

    return `
      <div data-drag-card="true" data-drag-index="${index}" data-drag-location="${item.location}" data-item-key="${key}" class="group/card bg-slate-900/90 rounded-lg border ${borderClass} transition-all hover:border-slate-700 overflow-hidden shadow-sm">
        <!-- Card Header (Raveled View - Always Visible) -->
        <div data-action="toggle-unravel" data-key="${key}" class="flex items-center justify-between p-3 cursor-pointer select-none bg-slate-900/60 hover:bg-slate-800/50 transition-colors gap-3">
          <div class="flex items-center gap-2.5 min-w-0 flex-1">
            <svg class="w-4 h-4 text-amber-400 shrink-0 transition-transform duration-200 ${isExpanded ? 'rotate-90' : ''}" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M9 5l7 7-7 7"></path>
            </svg>
            <h4 class="font-bold text-slate-100 text-sm leading-tight truncate">
              ${item.name}${item.quantity > 1 ? ` <span class="text-amber-400 font-bold ml-1 text-xs">(x${item.quantity})</span>` : ""}
            </h4>
            <span class="text-[9px] uppercase tracking-wider ${typeColor} bg-slate-950/80 px-2 py-0.5 rounded border border-slate-800 shrink-0">
              ${item.item_type}
            </span>
            ${activeBadge ? `<span class="shrink-0">${activeBadge}</span>` : ""}
          </div>

          <!-- Far Right side: Drag Handle -->
          <div class="drag-handle flex items-center justify-center px-2 py-1.5 border-l border-slate-800/80 text-slate-500 hover:text-amber-400 cursor-grab active:cursor-grabbing shrink-0 select-none group-hover/card:text-slate-300 transition-colors touch-none" title="Chwyć i przeciągnij, aby przenieść lub zmienić kolejność">
            <svg class="w-5 h-5 pointer-events-none" fill="currentColor" viewBox="0 0 24 24">
              <path d="M9 6a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM9 12a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM9 18a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM15 6a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM15 12a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM15 18a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0z"/>
            </svg>
          </div>
        </div>

        <!-- Unraveled Details View (Visible when expanded) -->
        ${isExpanded ? `
          <div class="p-3 border-t border-slate-800/80 bg-slate-950/40">
            <div class="flex justify-between items-start gap-3">
              <!-- Left side: info -->
              <div class="flex-1 min-w-0 pr-2">
                <div class="text-xs uppercase tracking-wider ${typeColor} mb-2 flex items-center flex-wrap gap-1.5 mt-1 font-semibold">
                    <span>${item.item_type}</span> <span class="text-slate-500">&bull;</span> ${spaceText} ${usesBadge}
                </div>
                ${item.description
            ? item.description.includes("||")
              ? `<ul class="list-disc list-outside ml-4 mt-2 text-sm text-slate-200 leading-relaxed space-y-1 font-normal">${item.description
                .split("||")
                .map((p) => `<li>${p.trim()}</li>`)
                .join("")}</ul>`
              : `<p class="text-sm text-slate-200 mt-2 leading-relaxed font-normal">${item.description}</p>`
            : ""
          }
                ${modsHtml}
                ${armorFragmentHtml}
              </div>
              
              <!-- Right side: actions -->
              <div class="flex flex-col items-stretch justify-start gap-2 shrink-0 w-[140px] bg-slate-950/60 p-2 rounded-lg border border-slate-800">
                <select data-action="move" data-index="${index}" class="bg-slate-900 text-[10px] text-slate-100 border border-slate-700 rounded px-1.5 py-1 focus:outline-none focus:border-amber-500 w-full font-semibold cursor-pointer">
                  <option value="EQUIPPED" ${item.location === "EQUIPPED" ? "selected" : ""}>Podręczne</option>
                  <option value="BACKPACK" ${item.location === "BACKPACK" ? "selected" : ""}>Plecak</option>
                  <option value="BACK" ${item.location === "BACK" ? "selected" : ""}>Plecy</option>
                  ${showQuiverOption ? `<option value="QUIVER" ${item.location === "QUIVER" ? "selected" : ""}>Kołczan</option>` : ""}
                  ${item.is_clothes || item.item_type === "Armor" ? `<option value="CLOTHES" ${item.location === "CLOTHES" ? "selected" : ""}>Założone (Ubranie)</option>` : ""}
                  <option value="STASH" ${item.location === "STASH" ? "selected" : ""}>Schowek</option>
                  <option value="WAGON" class="text-amber-400 font-bold">Do Wozu (Wspólny)</option>
                </select>
                
                ${hasConsumable ? `
                  ${isDynamicHeal ? `
                    <div class="flex flex-col gap-1 w-full my-0.5">
                      <span class="text-[9px] text-amber-400 font-bold uppercase tracking-wider">🎲 Kość / Leczenie:</span>
                      <input
                        type="number"
                        min="0"
                        placeholder="np. 7"
                        data-dynamic-index="${index}"
                        class="w-full bg-slate-900 border border-amber-500/60 text-white text-xs font-bold text-center rounded px-1.5 py-1 focus:outline-none focus:border-amber-400 shadow-inner"
                        title="Wpisz wynik rzutu kością lub ilość leczenia"
                      />
                      <span data-dynamic-err="${index}" class="hidden text-[9px] text-rose-400 font-semibold text-center leading-tight"></span>
                    </div>
                  ` : ""}
                  <button data-action="use" data-index="${index}" class="text-[10px] font-bold bg-emerald-700 hover:bg-emerald-600 text-white px-2 py-1.5 rounded w-full border border-emerald-500/50 transition-colors shadow-sm cursor-pointer">Użyj przedmiotu</button>
                ` : ""}
                
                ${providesSpace ? `<button data-action="toggle_equip" data-index="${index}" class="text-[10px] font-bold ${item.is_equipped ? "bg-amber-600 hover:bg-amber-500 border-amber-500/50" : "bg-slate-800 hover:bg-slate-700 border-slate-700"} text-white px-2 py-1.5 rounded w-full border transition-colors shadow-sm cursor-pointer">${item.is_equipped ? "Zdejmij" : "Załóż"}</button>` : ""}
                
                <div class="flex gap-1 w-full justify-between mt-0.5 pt-1.5 border-t border-slate-800">
                  <button data-action="edit" data-index="${index}" class="flex-1 text-[10px] font-bold bg-slate-800 hover:bg-slate-700 text-sky-300 hover:text-sky-100 px-1 py-1 rounded border border-slate-700 transition-colors cursor-pointer">Edytuj</button>
                  <button data-action="drop" data-index="${index}" class="flex-1 text-[10px] font-bold bg-slate-800 hover:bg-slate-700 text-rose-300 hover:text-rose-100 px-1 py-1 rounded border border-slate-700 transition-colors cursor-pointer">Wyrzuć</button>
                </div>

                <div class="flex gap-1 w-full justify-between mt-0.5 pt-1 border-t border-slate-800/60">
                  <button data-action="swap_up" data-index1="${index}" data-index2="${prevIndex !== null ? prevIndex : ""}" ${prevIndex === null ? "disabled" : ""} title="Przesuń wyżej" class="flex-1 text-[10px] font-bold bg-slate-800 hover:bg-slate-700 disabled:opacity-20 disabled:pointer-events-none text-amber-300 px-1 py-1 rounded border border-slate-700 transition-colors cursor-pointer flex items-center justify-center gap-0.5">▲ Góra</button>
                  <button data-action="swap_down" data-index1="${index}" data-index2="${nextIndex !== null ? nextIndex : ""}" ${nextIndex === null ? "disabled" : ""} title="Przesuń niżej" class="flex-1 text-[10px] font-bold bg-slate-800 hover:bg-slate-700 disabled:opacity-20 disabled:pointer-events-none text-amber-300 px-1 py-1 rounded border border-slate-700 transition-colors cursor-pointer flex items-center justify-center gap-0.5">▼ Dół</button>
                </div>
              </div>
            </div>

            <!-- Full width bottom section for actions (ability cards) -->
            ${(() => {
            if (item.actions && item.actions.length > 0) {
              return `
                <details class="mt-3 group/actions border-t border-slate-800 pt-3">
                  <summary class="text-xs font-bold text-amber-400 hover:text-amber-300 uppercase tracking-wider cursor-pointer select-none flex items-center gap-2 outline-none">
                    <svg class="w-3 h-3 transition-transform group-open/actions:rotate-90" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M9 5l7 7-7 7"></path></svg>
                    Akcje (${item.actions.length})
                  </summary>
                  <div class="flex flex-wrap gap-2 mt-2">
                    ${item.actions
                  .map((act) => {
                    let descHtml = "";
                    if (act.description) {
                      const parts = act.description
                        .split("||")
                        .map((s) => s.trim())
                        .filter((s) => s.length > 0);
                      if (parts.length === 1) descHtml = parts[0];
                      else
                        descHtml = `<ul class="list-disc list-outside space-y-1 ml-4 mt-1 font-normal">${parts.map((p) => `<li>${p}</li>`).join("")}</ul>`;
                    }
                    return `
                       <div class="bg-gradient-to-b from-slate-900 via-slate-950 to-black rounded-xl p-3 border border-amber-500/30 hover:border-amber-400/60 shadow-lg shadow-black/60 flex-1 min-w-[210px] max-w-xs transition-all duration-200">
                         <div class="flex justify-between items-center mb-2 pb-1.5 border-b border-amber-500/20">
                           <span class="text-sm font-extrabold text-amber-300 tracking-wide">${act.action_name}</span>
                           <span class="text-emerald-300 font-extrabold text-[10px] bg-emerald-950/90 px-2 py-0.5 rounded-full border border-emerald-500/50 shadow-sm">PA: ${act.action_cost}</span>
                         </div>
                         <div class="flex flex-wrap gap-1.5 mb-2">
                           <span class="bg-slate-950/90 px-2 py-0.5 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-indigo-400 uppercase text-[9px] font-extrabold mr-1">Odp:</span> <span class="font-black text-indigo-200 text-xs">${act.card_value !== undefined ? act.card_value : "&nbsp;"}</span></span>
                           <span class="bg-slate-950/90 px-2 py-0.5 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-purple-400 uppercase text-[9px] font-extrabold mr-1">Zas:</span> <span class="font-black text-purple-200 text-xs">${act.range || act.range_str || "-"}</span></span>
                           <span class="bg-slate-950/90 px-2 py-0.5 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-amber-400 uppercase text-[9px] font-extrabold mr-1">Traf:</span> <span class="font-black text-amber-300 text-xs">${act.hit_roll || "-"}</span></span>
                           <span class="bg-slate-950/90 px-2 py-0.5 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-rose-400 uppercase text-[9px] font-extrabold mr-1">Obr:</span> <span class="font-black text-rose-300 text-xs">${act.damage_roll || "-"}</span></span>
                           ${act.targets ? `<span class="bg-slate-950/90 px-2 py-0.5 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-sky-400 uppercase text-[9px] font-extrabold mr-1">Cel:</span> <span class="font-black text-sky-200 text-xs">${act.targets}</span></span>` : ""}
                           ${act.turn_execution ? `<span class="bg-slate-950/90 px-2 py-0.5 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-teal-400 uppercase text-[9px] font-extrabold mr-1">Tura:</span> <span class="font-black text-teal-200 text-xs">${act.turn_execution}</span></span>` : ""}
                         </div>
                         <div class="text-slate-200 text-xs leading-relaxed border-t border-slate-800/80 pt-2 mt-1.5 font-normal">${descHtml}</div>
                       </div>
                       `;
                  })
                  .join("")}
                  </div>
                </details>
                `;
            }
            return "";
          })()}
          </div>
        ` : ""}
      </div>
    `;
  }

  renderWagonItemCard(item) {
    const key = `wagon_${item.item_id}`;
    const isExpanded = this.expandedItems.has(key);
    const typeColor =
      item.item_type === "Weapon"
        ? "text-rose-300 font-semibold"
        : item.item_type === "Armor"
          ? "text-emerald-300 font-semibold"
          : "text-slate-300 font-medium";

    return `
      <div data-drag-card="true" data-drag-item-id="${item.item_id}" data-drag-location="WAGON" data-is-wagon="true" class="group/card bg-slate-900/90 rounded-lg border border-amber-800/40 shadow-sm transition-colors overflow-hidden">
        <!-- Wagon Item Header (Raveled View) -->
        <div data-action="toggle-unravel" data-key="${key}" class="flex items-center justify-between p-3 cursor-pointer select-none bg-slate-900/60 hover:bg-slate-800/50 transition-colors gap-3">
          <div class="flex items-center gap-2.5 min-w-0 flex-1">
            <svg class="w-4 h-4 text-amber-400 shrink-0 transition-transform duration-200 ${isExpanded ? 'rotate-90' : ''}" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M9 5l7 7-7 7"></path>
            </svg>
            <h4 class="font-bold text-slate-100 text-sm leading-tight truncate">
              ${item.name}${item.quantity > 1 ? ` <span class="text-amber-400 font-bold ml-1 text-xs">(x${item.quantity})</span>` : ""}
            </h4>
            <span class="text-[9px] uppercase tracking-wider ${typeColor} bg-slate-950/80 px-2 py-0.5 rounded border border-slate-800 shrink-0">
              ${item.item_type}
            </span>
          </div>

          <!-- Far Right side: Drag Handle -->
          <div class="drag-handle flex items-center justify-center px-2 py-1.5 border-l border-slate-800/80 text-slate-500 hover:text-amber-400 cursor-grab active:cursor-grabbing shrink-0 select-none group-hover/card:text-slate-300 transition-colors touch-none" title="Chwyć i przeciągnij, aby zabrać z wozu">
            <svg class="w-5 h-5 pointer-events-none" fill="currentColor" viewBox="0 0 24 24">
              <path d="M9 6a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM9 12a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM9 18a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM15 6a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM15 12a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM15 18a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0z"/>
            </svg>
          </div>
        </div>

        <!-- Wagon Item Unraveled Details -->
        ${isExpanded ? `
          <div class="p-3 border-t border-slate-800/80 bg-slate-950/40">
            <div class="flex justify-between items-start gap-4">
              <div class="flex-1 min-w-0 pr-2">
                <div class="text-xs uppercase tracking-wider ${typeColor} mb-1 flex items-center flex-wrap gap-1 font-semibold">
                  <span class="text-slate-400">Masa: ${item.space_taken}</span>
                </div>
                ${item.description
                  ? item.description.includes("||")
                    ? `<ul class="list-disc list-outside ml-4 mt-2 text-sm text-slate-200 leading-relaxed space-y-1 font-normal">${item.description
                      .split("||")
                      .map((p) => `<li>${p.trim()}</li>`)
                      .join("")}</ul>`
                    : `<p class="text-sm text-slate-200 mt-2 leading-relaxed font-normal">${item.description}</p>`
                  : ""
                }
              </div>
              <div class="flex flex-col items-stretch justify-start gap-2 shrink-0 w-[110px]">
                <button data-action="take_from_wagon" data-id="${item.item_id}" class="text-[10px] font-bold bg-amber-600 hover:bg-amber-500 text-white px-2 py-2 rounded-lg border border-amber-500/50 transition-colors shadow-sm cursor-pointer">Zabierz z wozu</button>
              </div>
            </div>
          </div>
        ` : ""}
      </div>
    `;
  }

  bindItemActions() {
    const container = document.getElementById(this.containerId);

    // Toggle unravel (expand/collapse) on item card header click
    container.querySelectorAll('[data-action="toggle-unravel"]').forEach((header) => {
      header.addEventListener("click", (e) => {
        if (e.target.closest(".drag-handle")) return;

        const key = header.getAttribute("data-key");
        if (!key) return;

        if (this.expandedItems.has(key)) {
          this.expandedItems.delete(key);
        } else {
          this.expandedItems.add(key);
        }
        this.render();
      });
    });

    container
      .querySelectorAll('select[data-action="move"]')
      .forEach((select) => {
        select.addEventListener("change", (e) => {
          const index = parseInt(e.target.getAttribute("data-index"));
          this.setLocation(index, e.target.value);
        });
      });

    container
      .querySelectorAll('button[data-action="toggle_equip"]')
      .forEach((btn) => {
        btn.addEventListener("click", async (e) => {
          const idx = parseInt(e.currentTarget.dataset.index, 10);
          try {
            const res = await window.eel.toggle_equip_inventory_item(idx)();
            if (!res.success) {
              alert(res.message);
            } else {
              this.characterData = res.character;
              document.dispatchEvent(
                new CustomEvent("characterUpdated", {
                  detail: this.characterData,
                }),
              );
              this.render();
            }
          } catch (err) {
            console.error("Failed to toggle equip", err);
          }
        });
      });

    container.querySelectorAll('button[data-action="edit"]').forEach((btn) => {
      btn.addEventListener("click", (e) => {
        const index = parseInt(e.currentTarget.getAttribute("data-index"));
        const item = this.characterData.inventory[index];
        if (window.itemEditorModal) {
          window.itemEditorModal.openEdit(index, item);
        }
      });
    });

    container.querySelectorAll('button[data-action="drop"]').forEach((btn) => {
      btn.addEventListener("click", (e) => {
        const index = parseInt(e.currentTarget.getAttribute("data-index"));
        this.dropItem(index);
      });
    });

    container
      .querySelectorAll('button[data-action="swap_up"], button[data-action="swap_down"]')
      .forEach((btn) => {
        btn.addEventListener("click", async (e) => {
          const idx1 = parseInt(e.currentTarget.getAttribute("data-index1"));
          const idx2 = parseInt(e.currentTarget.getAttribute("data-index2"));
          if (isNaN(idx1) || isNaN(idx2)) return;

          this.characterData = await eel.swap_inventory_items(idx1, idx2)();
          document.dispatchEvent(
            new CustomEvent("characterUpdated", { detail: this.characterData }),
          );
        });
      });

    container.querySelectorAll('button[data-action="use"]').forEach((btn) => {
      btn.addEventListener("click", async (e) => {
        const index = parseInt(e.currentTarget.getAttribute("data-index"));
        const item = this.characterData.inventory[index];
        if (!item) return;

        let overrideValue = null;
        if (item.consumable_effects && item.consumable_effects.dynamic_heal) {
          const inputEl = container.querySelector(
            `input[data-dynamic-index="${index}"]`,
          );
          const errEl = container.querySelector(
            `[data-dynamic-err="${index}"]`,
          );

          let parsed = inputEl && inputEl.value !== "" ? parseInt(inputEl.value) : NaN;

          if (isNaN(parsed)) {
            // Fallback to prompt if input field was left empty
            const val = prompt(
              `Rzuć kośćmi (lub wpisz wartość leczenia) dla: ${item.name}`,
            );
            if (val === null) return; // cancelled
            parsed = parseInt(val);
          }

          if (isNaN(parsed) || parsed < 0) {
            if (errEl) {
              errEl.textContent = "Wpisz poprawną wartość (≥ 0)";
              errEl.classList.remove("hidden");
            } else {
              alert("Wprowadzono niepoprawną wartość.");
            }
            return;
          }

          if (errEl) errEl.classList.add("hidden");
          overrideValue = parsed;
        }

        this.characterData = await eel.use_inventory_item(
          index,
          overrideValue,
        )();
        document.dispatchEvent(
          new CustomEvent("characterUpdated", { detail: this.characterData }),
        );
      });
    });

    container.querySelectorAll('button[data-action="take_from_wagon"]').forEach((btn) => {
      btn.addEventListener("click", async (e) => {
        const itemId = e.currentTarget.getAttribute("data-id");
        try {
          let domain = localStorage.getItem("syncDomain") || "localhost:8000";
          domain = domain.trim().replace(/^https?:\/\//i, "").replace(/^wss?:\/\//i, "").split("/")[0];
          const protocol = (window.location.protocol === "https:" || domain.includes("https")) ? "https:" : "http:";
          const url = `${protocol}//${domain}/api/wagon/remove`;

          const res = await fetch(url, {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ item_id: itemId })
          });

          if (res.ok) {
            const data = await res.json();
            const item = data.item;
            if (item) {
              this.characterData = await eel.add_item_to_inventory_raw(item)();
              document.dispatchEvent(
                new CustomEvent("characterUpdated", { detail: this.characterData }),
              );
            }
          } else {
            alert("Przedmiot nie istnieje lub został już zabrany.");
          }
        } catch (err) {
          console.error("Failed to take item from wagon", err);
          alert("Błąd połączenia z serwerem.");
        }
      });
    });

    this.setupDragAndDrop();
  }

  setupDragAndDrop() {
    const container = document.getElementById(this.containerId);
    if (!container) return;

    // Attach pointerdown on all grab handles
    container.querySelectorAll(".drag-handle").forEach((handle) => {
      handle.addEventListener("pointerdown", (e) => {
        // Only primary mouse button or touch
        if (e.button !== 0) return;

        const card = handle.closest("[data-drag-card]");
        if (!card) return;

        e.preventDefault();
        e.stopPropagation();

        const srcIndexAttr = card.getAttribute("data-drag-index");
        const srcIndex = srcIndexAttr !== null ? parseInt(srcIndexAttr, 10) : null;
        const srcLocation = card.getAttribute("data-drag-location");
        const itemId = card.getAttribute("data-drag-item-id");
        const isWagon = card.getAttribute("data-is-wagon") === "true";

        const rect = card.getBoundingClientRect();
        const offsetX = e.clientX - rect.left;
        const offsetY = e.clientY - rect.top;

        // Create lightweight ghost element
        const ghost = card.cloneNode(true);
        ghost.id = "drag-ghost";
        ghost.style.position = "fixed";
        ghost.style.left = `${rect.left}px`;
        ghost.style.top = `${rect.top}px`;
        ghost.style.width = `${rect.width}px`;
        ghost.style.pointerEvents = "none";
        ghost.style.zIndex = "99999";
        ghost.style.opacity = "0.85";
        ghost.style.transform = "scale(1.02) rotate(1deg)";
        ghost.style.boxShadow = "0 20px 35px -5px rgba(0, 0, 0, 0.7), 0 0 15px rgba(245, 158, 11, 0.3)";
        ghost.style.transition = "none";
        document.body.appendChild(ghost);

        card.classList.add("opacity-30", "scale-[0.98]");
        document.body.style.cursor = "grabbing";
        document.body.style.userSelect = "none";

        const clearHighlights = () => {
          container.querySelectorAll("[data-drop-zone]").forEach((z) => {
            z.classList.remove("ring-2", "ring-amber-500/80", "bg-amber-500/10", "shadow-lg", "shadow-amber-500/10");
          });
          container.querySelectorAll("[data-drag-card]").forEach((c) => {
            c.classList.remove("ring-2", "ring-sky-400/80");
          });
        };

        const onPointerMove = (moveEvt) => {
          ghost.style.left = `${moveEvt.clientX - offsetX}px`;
          ghost.style.top = `${moveEvt.clientY - offsetY}px`;

          // Check target element under ghost
          ghost.style.display = "none";
          const targetEl = document.elementFromPoint(moveEvt.clientX, moveEvt.clientY);
          ghost.style.display = "";

          clearHighlights();

          if (targetEl) {
            const dropZone = targetEl.closest("[data-drop-zone]");
            const targetCard = targetEl.closest("[data-drag-card]");

            if (targetCard && targetCard !== card) {
              const targetLoc = targetCard.getAttribute("data-drag-location");
              if (targetLoc === srcLocation && !isWagon) {
                targetCard.classList.add("ring-2", "ring-sky-400/80");
              } else if (dropZone) {
                dropZone.classList.add("ring-2", "ring-amber-500/80", "bg-amber-500/10", "shadow-lg", "shadow-amber-500/10");
              }
            } else if (dropZone) {
              dropZone.classList.add("ring-2", "ring-amber-500/80", "bg-amber-500/10", "shadow-lg", "shadow-amber-500/10");
            }
          }
        };

        const onPointerUp = async (upEvt) => {
          window.removeEventListener("pointermove", onPointerMove);
          window.removeEventListener("pointerup", onPointerUp);

          if (ghost && ghost.parentNode) {
            ghost.parentNode.removeChild(ghost);
          }
          card.classList.remove("opacity-30", "scale-[0.98]");
          document.body.style.cursor = "";
          document.body.style.userSelect = "";

          clearHighlights();

          const targetEl = document.elementFromPoint(upEvt.clientX, upEvt.clientY);
          if (!targetEl) return;

          const targetCard = targetEl.closest("[data-drag-card]");
          const targetZone = targetEl.closest("[data-drop-zone]");

          // 1. Move/Swap items in the same section
          if (targetCard && targetCard !== card && !isWagon) {
            const targetIndex = parseInt(targetCard.getAttribute("data-drag-index"), 10);
            const targetLoc = targetCard.getAttribute("data-drag-location");

            if (!isNaN(targetIndex) && targetLoc === srcLocation && srcIndex !== targetIndex) {
              this.characterData = await eel.swap_inventory_items(srcIndex, targetIndex)();
              document.dispatchEvent(
                new CustomEvent("characterUpdated", { detail: this.characterData }),
              );
              return;
            }
          }

          // 2. Move items between sections
          if (targetZone) {
            const targetLocation = targetZone.getAttribute("data-drop-zone");

            if (isWagon) {
              if (targetLocation === "WAGON") return;

              try {
                let domain = localStorage.getItem("syncDomain") || "localhost:8000";
                domain = domain.trim().replace(/^https?:\/\//i, "").replace(/^wss?:\/\//i, "").split("/")[0];
                const protocol = (window.location.protocol === "https:" || domain.includes("https")) ? "https:" : "http:";
                const url = `${protocol}//${domain}/api/wagon/remove`;

                const res = await fetch(url, {
                  method: "POST",
                  headers: { "Content-Type": "application/json" },
                  body: JSON.stringify({ item_id: itemId })
                });

                if (res.ok) {
                  const data = await res.json();
                  const item = data.item;
                  if (item) {
                    this.characterData = await eel.add_item_to_inventory_raw(item)();
                    const newIndex = (this.characterData.inventory || []).length - 1;
                    if (newIndex >= 0 && targetLocation !== "BACKPACK") {
                      await this.setLocation(newIndex, targetLocation);
                    } else {
                      document.dispatchEvent(
                        new CustomEvent("characterUpdated", { detail: this.characterData }),
                      );
                    }
                  }
                } else {
                  alert("Przedmiot nie istnieje lub został już zabrany.");
                }
              } catch (err) {
                console.error("Failed to take item from wagon on pointer drop", err);
              }
            } else {
              if (targetLocation && targetLocation !== srcLocation) {
                await this.setLocation(srcIndex, targetLocation);
              }
            }
          }
        };

        window.addEventListener("pointermove", onPointerMove);
        window.addEventListener("pointerup", onPointerUp);
      });
    });
  }
}
