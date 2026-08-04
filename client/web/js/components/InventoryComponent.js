export class InventoryComponent {
  constructor(containerId) {
    this.containerId = containerId;
    this.characterData = null;
    this.wagonItems = [];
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
    const nameLower = (item.name || "").toLowerCase();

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
      <div class="bg-slate-900/90 rounded-lg p-3 border ${borderClass} transition-all hover:border-slate-700">
        <div class="flex justify-between items-start gap-4">
          <!-- Left side: info -->
          <div class="flex-1 min-w-0 pr-2">
            <h4 class="font-bold text-slate-100 leading-tight">${item.name}${item.quantity > 1 ? ` <span class="text-amber-400 font-bold ml-1 text-sm">(x${item.quantity})</span>` : ""}</h4>
            <div class="text-[10px] uppercase tracking-wider ${typeColor} mb-1 flex items-center flex-wrap gap-1 mt-1">
                <span>${item.item_type}</span> <span class="text-slate-500">&bull;</span> ${spaceText} ${activeBadge} ${usesBadge}
            </div>
            ${item.description
        ? item.description.includes("||")
          ? `<ul class="list-disc list-outside ml-4 mt-1.5 text-[11px] text-slate-300 italic leading-snug">${item.description
            .split("||")
            .map((p) => `<li>${p.trim()}</li>`)
            .join("")}</ul>`
          : `<p class="text-[11px] text-slate-300 italic mt-1.5 leading-snug">${item.description}</p>`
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
            
            ${hasConsumable ? `<button data-action="use" data-index="${index}" class="text-[10px] font-bold bg-emerald-700 hover:bg-emerald-600 text-white px-2 py-1.5 rounded w-full border border-emerald-500/50 transition-colors shadow-sm cursor-pointer">Użyj przedmiotu</button>` : ""}
            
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
                    descHtml = `<ul class="list-disc list-outside space-y-0.5 ml-4">${parts.map((p) => `<li>${p}</li>`).join("")}</ul>`;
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
                     <div class="text-slate-200 italic text-[11px] leading-relaxed border-t border-slate-800/80 pt-2 mt-1.5 font-medium">${descHtml}</div>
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
    `;
  }

  renderWagonItemCard(item) {
    const typeColor =
      item.item_type === "Weapon"
        ? "text-rose-300 font-semibold"
        : item.item_type === "Armor"
          ? "text-emerald-300 font-semibold"
          : "text-slate-300 font-medium";

    return `
      <div class="bg-slate-900/90 rounded-lg p-3 border border-amber-800/40 shadow-sm transition-colors">
        <div class="flex justify-between items-start gap-4">
          <div class="flex-1 min-w-0 pr-2">
            <h4 class="font-bold text-slate-100 leading-tight">${item.name}${item.quantity > 1 ? ` <span class="text-amber-400 font-bold ml-1 text-sm">(x${item.quantity})</span>` : ""}</h4>
            <div class="text-[10px] uppercase tracking-wider ${typeColor} mb-1 flex items-center flex-wrap gap-1 mt-1">
                <span>${item.item_type}</span> <span class="text-slate-500">&bull;</span> <span class="text-slate-400">Masa: ${item.space_taken}</span>
            </div>
            ${item.description
        ? item.description.includes("||")
          ? `<ul class="list-disc list-outside ml-4 mt-1.5 text-[11px] text-slate-300 italic leading-snug">${item.description
            .split("||")
            .map((p) => `<li>${p.trim()}</li>`)
            .join("")}</ul>`
          : `<p class="text-[11px] text-slate-300 italic mt-1.5 leading-snug">${item.description}</p>`
        : ""
      }
          </div>
          <div class="flex flex-col items-stretch justify-start gap-2 shrink-0 w-[110px]">
            <button data-action="take_from_wagon" data-id="${item.item_id}" class="text-[10px] font-bold bg-amber-600 hover:bg-amber-500 text-white px-2 py-2 rounded-lg border border-amber-500/50 transition-colors shadow-sm cursor-pointer">Zabierz z wozu</button>
          </div>
        </div>
      </div>
    `;
  }

  bindItemActions() {
    const container = document.getElementById(this.containerId);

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

        let overrideValue = null;
        if (item.consumable_effects && item.consumable_effects.dynamic_heal) {
          const val = prompt(
            `Rzuć kośćmi (lub wpisz wartość leczenia) dla: ${item.name}`,
          );
          if (val === null) return; // cancelled
          const parsed = parseInt(val);
          if (isNaN(parsed) || parsed < 0) {
            alert("Wprowadzono niepoprawną wartość.");
            return;
          }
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
  }
}
