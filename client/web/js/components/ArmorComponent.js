export class ArmorComponent {
  constructor(containerId, isReadonly = false) {
    this.containerId = containerId;
    this.isReadonly = isReadonly;
    this.container = null;
  }

  async init() {
    const response = await fetch("/components/armor.html");
    const html = await response.text();
    this.container = document.getElementById(this.containerId);
    this.container.innerHTML = html;

    // Listen for external updates
    document.addEventListener("characterUpdated", (e) => {
      this.render(e.detail);
    });

    // Share state by fetching current state
    let char = await eel.get_character()();
    this.render(char);
  }

  render(char) {
    if (!this.container || !char || !char.armor) return;
    const armorData = char.armor;
    const container = this.container.querySelector(".armor-list-container");
    if (!container) return;

    // Rebuild list — each entry is now one armor inventory item (fragment)
    container.innerHTML = "";
    const types = armorData.types || [];

    if (types.length === 0) {
      container.innerHTML = `
        <div class="text-center text-slate-500 text-xs italic py-3">
          Brak założonej zbroi. Przejdź do Ekwipunku i przenieś zbroję do <span class="text-sky-400 font-bold">Ubranie</span>.
        </div>`;
    }

    types.forEach((frag) => {
      const row = document.createElement("div");
      const isBroken = frag.is_broken;
      const hpPct = frag.max_hp > 0 ? (frag.current_hp / frag.max_hp) * 100 : 100;

      const borderClass = isBroken
        ? "border-rose-600/70 bg-rose-950/30"
        : "border-slate-700/70 bg-slate-900/90";

      const hpColor = isBroken
        ? "text-rose-300"
        : hpPct < 50
        ? "text-amber-300"
        : "text-emerald-300";

      const hpBarColor = isBroken
        ? "bg-rose-600"
        : hpPct < 50
        ? "bg-amber-500"
        : "bg-emerald-500";

      const brokenBadge = isBroken
        ? `<span class="text-[9px] font-extrabold bg-rose-950/80 text-rose-400 border border-rose-500/50 px-1.5 py-0.5 rounded uppercase tracking-wider">ZNISZCZONY</span>`
        : "";

      const armorType = frag.armor_type || frag.subtype || "Skórzana";
      const subtypeBadgeColor = {
        Stalowa: "text-slate-200 border-slate-500/50 bg-slate-800/80",
        Płytowa: "text-blue-300 border-blue-500/50 bg-blue-950/60",
        Półpłytowa: "text-teal-300 border-teal-500/50 bg-teal-950/60",
        Skórzana: "text-amber-300 border-amber-500/50 bg-amber-950/60",
      }[armorType] || "text-slate-300 border-slate-600/50 bg-slate-800/60";

      row.className = `flex flex-col py-2 px-3 rounded-lg border ${borderClass} shadow-sm gap-1.5`;
      row.innerHTML = `
        <div class="flex justify-between items-center gap-2">
          <div class="flex items-center gap-1.5 min-w-0 flex-1">
            <span class="text-slate-100 font-bold text-xs truncate">${frag.name}</span>
            ${brokenBadge}
          </div>
          <span class="text-[9px] font-extrabold px-1.5 py-0.5 rounded border ${subtypeBadgeColor} shrink-0">${armorType}</span>
        </div>
        <div class="flex items-center gap-2">
          <div class="flex-1 h-1.5 bg-slate-950 rounded-full overflow-hidden border border-slate-800">
            <div class="h-1.5 rounded-full transition-all duration-300 ${hpBarColor}" style="width: ${Math.max(0, hpPct)}%"></div>
          </div>
          <span class="text-[10px] font-mono font-black ${hpColor} shrink-0">${frag.current_hp}/${frag.max_hp} HP</span>
        </div>
        <div class="flex items-center justify-between gap-2 text-[9px] font-mono text-slate-400">
          <span>Miejsce w Ubraniu: <span class="text-sky-300 font-bold">${frag.space_taken}</span></span>
        </div>
      `;
      container.appendChild(row);
    });

    // Broken fragments warning
    const brokenBadge = this.container.querySelector(".armor-broken-fragments");
    const brokenText = this.container.querySelector(".armor-broken-text");
    const brokenCount = types.filter((t) => t.is_broken).length;

    if (brokenBadge) {
      if (brokenCount > 0) {
        if (brokenText) {
          brokenText.innerText = `${brokenCount} zniszczonych! (Redukują mniej obrażeń)`;
        } else {
          brokenBadge.innerText = `${brokenCount} zniszczonych! (Redukują mniej obrażeń)`;
        }
        brokenBadge.classList.remove("hidden");
      } else {
        brokenBadge.classList.add("hidden");
      }
    }

    // Space bars
    const usedSpaceEl = this.container.querySelector(".armor-used-space");
    const maxSpaceEl = this.container.querySelector(".armor-max-space");
    const remSpaceEl = this.container.querySelector(".armor-remaining-space");

    if (usedSpaceEl) usedSpaceEl.innerText = armorData.total_used_space;
    if (maxSpaceEl) maxSpaceEl.innerText = armorData.max_space;
    if (remSpaceEl) remSpaceEl.innerText = armorData.remaining_space;

    const maxSpace = armorData.max_space || 24;
    const intactPct = ((armorData.intact_space || 0) / maxSpace) * 100;
    const damagedPct = ((armorData.damaged_space || 0) / maxSpace) * 100;

    const barIntact = this.container.querySelector(".armor-capacity-bar-intact");
    const barDamaged = this.container.querySelector(".armor-capacity-bar-damaged");

    if (barIntact) barIntact.style.width = `${intactPct}%`;
    if (barDamaged) barDamaged.style.width = `${damagedPct}%`;

    if (window.lucide && typeof window.lucide.createIcons === "function") {
      window.lucide.createIcons();
    }
  }
}
