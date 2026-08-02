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

  async modifyArmor(armorName, delta) {
    let char = await eel.modify_armor_quantity(armorName, delta)();
    this.render(char);

    document.dispatchEvent(
      new CustomEvent("characterUpdated", { detail: char }),
    );
  }

  render(char) {
    if (!this.container || !char || !char.armor) return;
    const armorData = char.armor;
    const container = this.container.querySelector(".armor-list-container");
    if (!container) return;

    // Rebuild list
    container.innerHTML = "";
    let totalFragments = 0;

    armorData.types.forEach((type) => {
      totalFragments += type.quantity;

      const row = document.createElement("div");
      row.className =
        "flex justify-between items-center bg-slate-900/90 py-2 px-3 rounded-lg border border-slate-700/70 shadow-sm";

      let buttonsHtml = "";
      if (this.isReadonly) {
        buttonsHtml = `<span class="font-black text-sky-200 font-mono text-base w-6 text-center">${type.quantity}</span>`;
      } else {
        buttonsHtml = `
          <button data-action="modify-armor" data-name="${type.name}" data-delta="-1" aria-label="Decrease ${type.name}" class="w-7 h-7 rounded-lg bg-slate-800 border border-slate-700 hover:bg-rose-700 hover:border-rose-500 text-white flex items-center justify-center transition-colors font-black text-sm active:scale-95">-</button>
          <span class="font-black text-sky-200 font-mono text-base w-6 text-center">${type.quantity}</span>
          <button data-action="modify-armor" data-name="${type.name}" data-delta="1" aria-label="Increase ${type.name}" class="w-7 h-7 rounded-lg bg-slate-800 border border-slate-700 hover:bg-emerald-700 hover:border-emerald-500 text-white flex items-center justify-center transition-colors font-black text-sm active:scale-95 ${armorData.remaining_space < type.space_per_fragment ? "opacity-30 cursor-not-allowed" : ""}">+</button>
        `;
      }

      const hpColor =
        type.current_hp < type.max_hp && type.max_hp > 0
          ? "text-rose-300 font-semibold"
          : "text-emerald-300 font-semibold";
      const hpDisplay =
        type.max_hp > 0
          ? `<span class="text-xs ${hpColor} font-mono font-bold">HP: ${type.current_hp}/${type.max_hp}</span>`
          : "";

      row.innerHTML = `
        <div class="flex flex-col flex-1 pr-2">
            <span class="text-slate-100 font-bold text-xs">${type.name}</span>
            <div class="flex items-center gap-2 mt-0.5">
              <span class="text-xs text-slate-300 font-mono">${type.space_per_fragment} space / frag</span>
              ${hpDisplay}
            </div>
        </div>
        <div class="flex items-center space-x-2">
            ${buttonsHtml}
        </div>
        <div class="w-10 text-right pl-2">
            <span class="text-xs font-mono font-black text-slate-200" title="Zużyte miejsce">${type.used_space}</span>
        </div>
      `;
      container.appendChild(row);
    });

    // Bind buttons
    const btns = container.querySelectorAll("[data-action='modify-armor']");
    if (!this.isReadonly) {
      btns.forEach((btn) => {
        btn.addEventListener("click", () => {
          const name = btn.getAttribute("data-name");
          const delta = parseInt(btn.getAttribute("data-delta"));
          this.modifyArmor(name, delta);
        });
      });
    }

    const totalFragEl = this.container.querySelector(".armor-total-fragments");
    if (totalFragEl) totalFragEl.innerText = `${totalFragments} frag`;

    const split = char.health_split;
    const brokenFragments = split ? split.broken_fragments || 0 : 0;
    const brokenBadge = this.container.querySelector(".armor-broken-fragments");
    const brokenText = this.container.querySelector(".armor-broken-text");

    if (brokenBadge) {
      if (brokenFragments > 0) {
        if (brokenText) {
          brokenText.innerText = `${brokenFragments} zniszczonych! (Redukują mniej obrażeń)`;
        } else {
          brokenBadge.innerText = `${brokenFragments} zniszczonych! (Redukują mniej obrażeń)`;
        }
        brokenBadge.classList.remove("hidden");
      } else {
        brokenBadge.classList.add("hidden");
      }
    }

    const usedSpaceEl = this.container.querySelector(".armor-used-space");
    const maxSpaceEl = this.container.querySelector(".armor-max-space");
    const remSpaceEl = this.container.querySelector(".armor-remaining-space");

    if (usedSpaceEl) usedSpaceEl.innerText = armorData.total_used_space;
    if (maxSpaceEl) maxSpaceEl.innerText = armorData.max_space;
    if (remSpaceEl) remSpaceEl.innerText = armorData.remaining_space;

    const maxSpace = armorData.max_space || 24;
    const intactPct = (armorData.intact_space / maxSpace) * 100;
    const damagedPct = (armorData.damaged_space / maxSpace) * 100;

    const barIntact = this.container.querySelector(".armor-capacity-bar-intact");
    const barDamaged = this.container.querySelector(".armor-capacity-bar-damaged");

    if (barIntact) barIntact.style.width = `${intactPct}%`;
    if (barDamaged) barDamaged.style.width = `${damagedPct}%`;

    if (window.lucide && typeof window.lucide.createIcons === "function") {
      window.lucide.createIcons();
    }
  }
}
