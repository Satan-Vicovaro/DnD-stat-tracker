export class FightComponent {
  constructor(containerId) {
    this.containerId = containerId;
    this.characterData = null;
    this.usedSlots = new Set();
    this.openItemCards = new Set();
    this.openCheatsheets = new Set();
    this.closedQuiverAmmo = new Set();
    this.unraveledSlots = new Set();
    this.selectedActionOverride = new Map();
    this.lastUsedCosts = new Map();
    this.hoveredSlotKey = null;
    this.hoverKeybound = false;
    this.plannedBuffs = {
      Obrona: 0,
      Akcje: 0,
      Wytrwałość: 0,
      Ruch: 0,
      "Redukcja obrażeń": 0,
      "Przerzucenie kostki": 0,
      Inne: 0,
    };
  }

  async init() {
    const response = await fetch("/components/fight.html");
    const html = await response.text();
    document.getElementById(this.containerId).innerHTML = html;

    document.addEventListener("characterUpdated", (e) => {
      this.characterData = e.detail;
      this.render();
    });

    this.bindActions();

    this.characterData = await eel.get_character()();
    this.render();
  }

  bindActions() {
    const btnApply = document.getElementById("btn-apply-damage");
    btnApply.addEventListener("click", async () => {
      const amountInput = document.getElementById("fight-damage-amount");
      const amount = parseInt(amountInput.value) || 0;

      if (amount <= 0) return;

      const typeRadio = document.querySelector(
        'input[name="fight_damage_type"]:checked',
      );
      const damageType = typeRadio ? typeRadio.value : "physical";

      // Call API
      this.characterData = await eel.apply_damage(damageType, amount)();
      document.dispatchEvent(
        new CustomEvent("characterUpdated", { detail: this.characterData }),
      );

      // Optional visual feedback
      btnApply.classList.add("bg-rose-400");
      setTimeout(() => btnApply.classList.remove("bg-rose-400"), 200);
    });

    // Manual Adjustments - Base Health
    document
      .getElementById("btn-heal-health")
      .addEventListener("click", async () => {
        const amt =
          parseInt(
            document.getElementById("fight-manual-health-amount").value,
          ) || 0;
        if (amt > 0) {
          this.characterData = await eel.adjust_health(amt)();
          document.dispatchEvent(
            new CustomEvent("characterUpdated", { detail: this.characterData }),
          );
        }
      });
    document
      .getElementById("btn-damage-health")
      .addEventListener("click", async () => {
        const amt =
          parseInt(
            document.getElementById("fight-manual-health-amount").value,
          ) || 0;
        if (amt > 0) {
          this.characterData = await eel.adjust_health(-amt)();
          document.dispatchEvent(
            new CustomEvent("characterUpdated", { detail: this.characterData }),
          );
        }
      });

    // Manual Adjustments - Armor Health
    document
      .getElementById("btn-heal-armor")
      .addEventListener("click", async () => {
        const amt =
          parseInt(
            document.getElementById("fight-manual-armor-amount").value,
          ) || 0;
        if (amt > 0) {
          this.characterData = await eel.adjust_armor_health(amt)();
          document.dispatchEvent(
            new CustomEvent("characterUpdated", { detail: this.characterData }),
          );
        }
      });
    document
      .getElementById("btn-damage-armor")
      .addEventListener("click", async () => {
        const amt =
          parseInt(
            document.getElementById("fight-manual-armor-amount").value,
          ) || 0;
        if (amt > 0) {
          this.characterData = await eel.adjust_armor_health(-amt)();
          document.dispatchEvent(
            new CustomEvent("characterUpdated", { detail: this.characterData }),
          );
        }
      });

    // Action Points controls
    const dispatchAP = (data) => {
      this.characterData = data;
      document.dispatchEvent(
        new CustomEvent("characterUpdated", { detail: data }),
      );
    };

    document
      .getElementById("btn-reset-ap")
      .addEventListener("click", async () => {
        if (this.characterData && this.characterData.inventory) {
          this.characterData.inventory.forEach((item, index) => {
            if (item.item_type === "Weapon" && item.card_inputs) {
              for (let i = 0; i < item.card_inputs.length; i++) {
                item.card_inputs[i] = "";
                eel.update_item_card_input(index, i, "")();
              }
            }
          });
        }
        this.usedSlots.clear();
        this.selectedActionOverride.clear();
        this.unraveledSlots.clear();
        this.lastUsedCosts.clear();
        dispatchAP(await eel.reset_action_points()());
      });

    document
      .getElementById("btn-ap-inc")
      .addEventListener("click", async () => {
        const cur =
          parseFloat(document.getElementById("fight-ap-input").value) || 0;
        dispatchAP(await eel.set_action_points(cur + 0.5)());
      });

    document
      .getElementById("btn-ap-dec")
      .addEventListener("click", async () => {
        const cur =
          parseFloat(document.getElementById("fight-ap-input").value) || 0;
        dispatchAP(await eel.set_action_points(Math.max(0, cur - 0.5))());
      });

    document
      .getElementById("btn-ap-set")
      .addEventListener("click", async () => {
        const val = parseFloat(document.getElementById("fight-ap-input").value);
        if (!isNaN(val) && val >= 0) {
          dispatchAP(await eel.set_action_points(val)());
        }
      });
  }

  render() {
    if (!this.characterData) return;

    // 1. Render Health Bars
    const char = this.characterData;
    const split = char.health_split;
    if (split) {
      // Render Base HP
      document.getElementById("fight-base-hp-text").innerText =
        `${split.base_current_hp} / ${split.base_max_hp}`;
      const hpPct =
        split.base_max_hp > 0
          ? (split.base_current_hp / split.base_max_hp) * 100
          : 0;
      document.getElementById("fight-base-hp-bar").style.width =
        `${Math.max(0, hpPct)}%`;

      // Render Armor HP (Shield)
      const armorBar = document.getElementById("fight-armor-hp-bar");
      document.getElementById("fight-armor-hp-value").innerText =
        `${split.armor_current_hp} / ${split.armor_max_hp}`;
      const armorPct =
        split.armor_max_hp > 0
          ? (split.armor_current_hp / split.armor_max_hp) * 100
          : 0;
      armorBar.style.width = `${armorPct}%`;

      // Mitigation Badge
      const mitigationBadge = document.getElementById("fight-mitigation-badge");
      if (mitigationBadge) {
        mitigationBadge.innerText = split.current_mitigation || 0;
      }
    }

    // 2a. Render Action Points bar
    const curAP = char.current_action_points ?? 0;
    const maxAP = char.ap?.total ?? 0;
    const apText = document.getElementById("fight-ap-text");
    const apBar = document.getElementById("fight-ap-bar");
    const apInput = document.getElementById("fight-ap-input");
    if (apText)
      apText.innerText = `${Number.isInteger(curAP) ? curAP : curAP.toFixed(2)} / ${Number.isInteger(maxAP) ? maxAP : maxAP.toFixed(2)}`;
    if (apBar)
      apBar.style.width = `${maxAP > 0 ? Math.max(0, Math.min(100, (curAP / maxAP) * 100)) : 0}%`;
    // Keep input in sync only when user is not actively editing it
    if (apInput && document.activeElement !== apInput) apInput.value = curAP;

    // Magia (Mana)
    if (char.magia) {
      const manaMax = char.magia.max_mana || 0;
      const currentMana = char.magia.current_mana || 0;
      const manaPerTurn = char.magia.mana_per_turn || 0;
      const manaSpentThisTurn = char.magia.mana_spent_this_turn || 0;

      const turnManaMax = Math.min(manaPerTurn, currentMana + manaSpentThisTurn);
      const turnManaCurrent = Math.max(0, turnManaMax - manaSpentThisTurn);
      const turnManaAvailable = Math.min(currentMana, manaPerTurn - manaSpentThisTurn);

      const mCurEl = document.getElementById("fight-mana-current");
      const mMaxEl = document.getElementById("fight-mana-max");
      const mBarEl = document.getElementById("fight-mana-bar");

      if (mCurEl) mCurEl.innerText = currentMana;
      if (mMaxEl) mMaxEl.innerText = manaMax;
      if (mBarEl)
        mBarEl.style.width = `${manaMax > 0 ? (currentMana / manaMax) * 100 : 0}%`;

      const mtCurEl = document.getElementById("fight-mana-turn-current");
      const mtMaxEl = document.getElementById("fight-mana-turn-max");
      const mtBarEl = document.getElementById("fight-mana-turn-bar");

      if (mtCurEl) mtCurEl.innerText = turnManaCurrent;
      if (mtMaxEl) mtMaxEl.innerText = turnManaMax;
      if (mtBarEl)
        mtBarEl.style.width = `${turnManaMax > 0 ? (turnManaCurrent / turnManaMax) * 100 : 0}%`;

      const buffsContainer = document.getElementById(
        "fight-mana-buffs-container",
      );
      if (buffsContainer) {
        let buffsHtml = "";
        const stats = [
          "Obrona",
          "Akcje",
          "Wytrwałość",
          "Ruch",
          "Redukcja obrażeń",
          "Leczenie",
          "Przerzucenie kostki",
          "Inne",
        ];

        let totalCost = 0;
        stats.forEach((stat) => {
          totalCost += this.plannedBuffs[stat] || 0;
        });

        stats.forEach((stat) => {
          const activeBuff = char.magia.mana_buffs[stat] || 0;
          const planned = this.plannedBuffs[stat] || 0;

          buffsHtml += `
            <div class="flex items-center justify-between bg-indigo-950/60 py-1.5 px-3 rounded-lg border border-indigo-500/30">
              <div class="flex items-center gap-2 min-w-0 pr-2">
                <span class="text-xs text-indigo-200 font-bold truncate" title="${stat}">${stat}</span>
                ${activeBuff > 0 ? `<span class="text-[10px] font-mono font-bold text-emerald-400 bg-emerald-950/80 px-1.5 py-0.5 rounded border border-emerald-500/30 shrink-0">+${activeBuff}</span>` : `<span class="text-[10px] font-mono text-indigo-400/60 shrink-0">+0</span>`}
              </div>
              <div class="flex items-center gap-1.5 shrink-0">
                <button data-action="fight-mana-buff-dec" data-stat="${stat}" class="w-6 h-6 rounded bg-slate-800 text-white flex items-center justify-center font-black text-xs hover:bg-rose-600 transition-colors active:scale-95 ${planned > 0 ? "" : "opacity-40 cursor-not-allowed"}" ${planned > 0 ? "" : "disabled"}>-</button>
                <span class="text-xs font-mono font-black w-5 text-center text-amber-300">${planned}</span>
                <button data-action="fight-mana-buff-inc" data-stat="${stat}" class="w-6 h-6 rounded bg-slate-800 text-white flex items-center justify-center font-black text-xs hover:bg-emerald-600 transition-colors active:scale-95 ${turnManaAvailable - totalCost > 0 ? "" : "opacity-40 cursor-not-allowed"}" ${turnManaAvailable - totalCost > 0 ? "" : "disabled"}>+</button>
              </div>
            </div>
          `;
        });
        buffsContainer.innerHTML = buffsHtml;

        const costEl = document.getElementById("fight-mana-planned-cost");
        if (costEl) costEl.innerText = totalCost;

        const btnActivate = document.getElementById(
          "btn-mana-activate-effects",
        );
        if (btnActivate) {
          btnActivate.disabled = totalCost === 0 || totalCost > currentMana || totalCost > turnManaAvailable;
        }
      }
    }

    // 2. Render Weapons & Consumables
    const weaponsList = document.getElementById("fight-weapons-list-fullwidth");
    const weaponsEmpty = document.getElementById("fight-weapons-empty-fullwidth");
    const consList = document.getElementById("fight-consumables-list");
    const consEmpty = document.getElementById("fight-consumables-empty");

    const inventory = this.characterData.inventory || [];
    const stamina = this.characterData.stamina?.total || 1;

    let wHtml = "";
    let wCount = 0;
    let cHtml = "";
    let cCount = 0;

    inventory.forEach((item, originalIndex) => {
      if (
        (item.item_type === "Weapon" || item.subtype === "Shield") &&
        item.location === "EQUIPPED"
      ) {
        wHtml += this.renderWeaponRow(item, originalIndex, stamina);
        wCount++;
      }

      const hasConsumableEffects = item.consumable_effects
        ? Object.keys(item.consumable_effects).length > 0
        : false;
      const nameLower = (item.name || "").toLowerCase();
      const isPotion = nameLower.includes("mikstura");
      const isMagicStone =
        nameLower.includes("kamień magiczny") ||
        nameLower.includes("kamien magiczny") ||
        nameLower.includes("kamień") ||
        nameLower.includes("kamien");
      const isConsumableSubtype = item.subtype === "Consumable";

      const isConsumable =
        hasConsumableEffects || isPotion || isMagicStone || isConsumableSubtype;

      if (isConsumable) {
        cHtml += this.renderItemCard(item, originalIndex, true);
        cCount++;
      }
    });

    if (weaponsList) {
      weaponsList.innerHTML = wHtml;
      if (weaponsEmpty) weaponsEmpty.classList.toggle("hidden", wCount > 0);
    }

    if (consList) {
      consList.innerHTML = cHtml;
      if (consEmpty) consEmpty.classList.toggle("hidden", cCount > 0);
    }

    // 3. Render read-only character stats panel
    const setText = (id, val) => {
      const el = document.getElementById(id);
      if (el) el.innerText = val;
    };
    const fmt = (v) => (Number.isInteger(v) ? v : Number(v).toFixed(2));

    setText("fight-stat-name", char.name ?? "—");
    setText("fight-stat-level", char.level ?? "—");
    setText("fight-stat-hp", `${char.hp} / ${char.max_hp?.total ?? "?"}`);
    setText("fight-stat-def", fmt(char.defense?.total ?? 0));
    setText("fight-stat-ap", fmt(char.ap?.total ?? 0));
    setText("fight-stat-stam", fmt(char.stamina?.total ?? 0));
    setText("fight-stat-move", char.movement?.total ?? "—");
    setText("fight-stat-str", char.stats?.str?.total ?? "—");
    setText("fight-stat-dex", char.stats?.dex?.total ?? "—");
    setText("fight-stat-wis", char.stats?.wis?.total ?? "—");
    setText("fight-stat-cha", char.stats?.cha?.total ?? "—");

    this.bindDynamicActions();
    if (window.lucide && typeof window.lucide.createIcons === "function") {
      window.lucide.createIcons();
    }
  }

  bindDynamicActions() {
    const container = document.getElementById(this.containerId);

    // Bind Mana Buff buttons
    container
      .querySelectorAll('button[data-action="fight-mana-buff-inc"]')
      .forEach((btn) => {
        btn.addEventListener("click", (e) => {
          const stat = e.currentTarget.getAttribute("data-stat");
          this.plannedBuffs[stat] = (this.plannedBuffs[stat] || 0) + 1;
          this.render();
        });
      });
    container
      .querySelectorAll('button[data-action="fight-mana-buff-dec"]')
      .forEach((btn) => {
        btn.addEventListener("click", (e) => {
          const stat = e.currentTarget.getAttribute("data-stat");
          if (this.plannedBuffs[stat] > 0) {
            this.plannedBuffs[stat] -= 1;
            this.render();
          }
        });
      });

    // Bind Ammo +/- buttons
    container
      .querySelectorAll('button[data-action="fight-ammo-inc"]')
      .forEach((btn) => {
        btn.addEventListener("click", async (e) => {
          e.stopPropagation();
          const idx = parseInt(e.currentTarget.getAttribute("data-inventory-index"));
          if (isNaN(idx)) return;
          this.characterData = await eel.modify_item_quantity(idx, 1)();
          document.dispatchEvent(
            new CustomEvent("characterUpdated", { detail: this.characterData }),
          );
        });
      });

    container
      .querySelectorAll('button[data-action="fight-ammo-dec"]')
      .forEach((btn) => {
        btn.addEventListener("click", async (e) => {
          e.stopPropagation();
          const idx = parseInt(e.currentTarget.getAttribute("data-inventory-index"));
          if (isNaN(idx)) return;
          this.characterData = await eel.modify_item_quantity(idx, -1)();
          document.dispatchEvent(
            new CustomEvent("characterUpdated", { detail: this.characterData }),
          );
        });
      });

    const btnActivate = document.getElementById("btn-mana-activate-effects");
    if (btnActivate) {
      btnActivate.onclick = async () => {
        this.characterData = await eel.activate_mana_effects(
          this.plannedBuffs,
        )();
        for (let k in this.plannedBuffs) this.plannedBuffs[k] = 0;
        document.dispatchEvent(
          new CustomEvent("characterUpdated", { detail: this.characterData }),
        );
      };
    }

    // Bind toggle events for accordions to persist open state
    container.querySelectorAll("details[data-card-index]").forEach((el) => {
      el.addEventListener("toggle", (e) => {
        const idx = parseInt(e.currentTarget.getAttribute("data-card-index"));
        if (e.currentTarget.open) {
          this.openItemCards.add(idx);
        } else {
          this.openItemCards.delete(idx);
        }
      });
    });

    // Bind weapon inputs & hover-typing state
    container.querySelectorAll("[data-slot-card]").forEach((cardEl) => {
      const slotKey = cardEl.getAttribute("data-slot-card");
      cardEl.addEventListener("mouseenter", () => {
        this.hoveredSlotKey = slotKey;
      });
      cardEl.addEventListener("mouseleave", () => {
        if (this.hoveredSlotKey === slotKey) {
          this.hoveredSlotKey = null;
        }
      });
    });

    if (!this.hoverKeybound) {
      this.hoverKeybound = true;
      document.addEventListener("keydown", (e) => {
        if (!this.hoveredSlotKey) return;

        const targetInput = document.querySelector(
          `input[data-weapon-input="${this.hoveredSlotKey}"]`,
        );
        if (!targetInput) return;

        const active = document.activeElement;
        if (
          active &&
          active !== targetInput &&
          (active.tagName === "INPUT" || active.tagName === "TEXTAREA")
        ) {
          return;
        }

        const isNumberKey = e.key >= "0" && e.key <= "9";
        const isBackspace = e.key === "Backspace";
        const isDelete = e.key === "Delete";

        if (isNumberKey || isBackspace || isDelete) {
          targetInput.focus();

          if (active !== targetInput) {
            if (isNumberKey) {
              targetInput.value = (targetInput.value || "") + e.key;
            } else if (isBackspace || isDelete) {
              targetInput.value = (targetInput.value || "").slice(0, -1);
            }
            targetInput.dispatchEvent(new Event("input", { bubbles: true }));
          }
        }
      });
    }

    container.querySelectorAll("input[data-weapon-input]").forEach((input) => {
      input.addEventListener("input", (e) => {
        const slotKey = e.currentTarget.getAttribute("data-weapon-input");
        const [itemIndexStr, slotIndexStr] = slotKey.split("-");
        const itemIndex = parseInt(itemIndexStr);
        const slotIndex = parseInt(slotIndexStr);
        const val = e.currentTarget.value;
        this.selectedActionOverride.delete(slotKey);
        if (!this.characterData.inventory[itemIndex].card_inputs) {
            this.characterData.inventory[itemIndex].card_inputs = [];
        }
        this.characterData.inventory[itemIndex].card_inputs[slotIndex] = val;
        eel.update_item_card_input(itemIndex, slotIndex, val)();
        this.render(); // Re-render to update the displayed action

        // After re-render, focus the input again and push cursor to the end
        requestAnimationFrame(() => {
          const el = document.querySelector(
            `input[data-weapon-input="${slotKey}"]`,
          );
          if (el) {
            el.focus();
            // Hack to move cursor to the end of a type="number" input after re-render
            const val = el.value;
            el.value = "";
            el.value = val;
          }
        });
      });
    });

    // Bind cheatsheet toggle buttons
    container
      .querySelectorAll('button[data-action="fight-weapon-cheatsheet-toggle"]')
      .forEach((btn) => {
        btn.addEventListener("click", (e) => {
          const wIdx = parseInt(e.currentTarget.getAttribute("data-weapon-index"));
          if (this.openCheatsheets.has(wIdx)) {
            this.openCheatsheets.delete(wIdx);
          } else {
            this.openCheatsheets.add(wIdx);
          }
          this.render();
        });
      });

    // Bind quiver ammo toggle buttons
    container
      .querySelectorAll('button[data-action="fight-quiver-ammo-toggle"]')
      .forEach((btn) => {
        btn.addEventListener("click", (e) => {
          const wIdx = parseInt(e.currentTarget.getAttribute("data-weapon-index"));
          if (this.closedQuiverAmmo.has(wIdx)) {
            this.closedQuiverAmmo.delete(wIdx);
          } else {
            this.closedQuiverAmmo.add(wIdx);
          }
          this.render();
        });
      });

    // Bind unravel toggle buttons
    container
      .querySelectorAll('button[data-action="fight-weapon-unravel"]')
      .forEach((btn) => {
        btn.addEventListener("click", (e) => {
          const slotKey = e.currentTarget.getAttribute("data-slot-key");
          if (this.unraveledSlots.has(slotKey)) {
            this.unraveledSlots.delete(slotKey);
          } else {
            this.unraveledSlots.add(slotKey);
          }
          this.render();
        });
      });

    // Bind action selection buttons (lower tier selection)
    container
      .querySelectorAll('button[data-action="fight-weapon-select-action"]')
      .forEach((btn) => {
        btn.addEventListener("click", (e) => {
          const slotKey = e.currentTarget.getAttribute("data-slot-key");
          const actIndex = parseInt(e.currentTarget.getAttribute("data-act-index"));
          this.selectedActionOverride.set(slotKey, actIndex);
          this.render();
        });
      });

    // Bind weapon undo buttons
    container
      .querySelectorAll('button[data-action="fight-weapon-undo"]')
      .forEach((btn) => {
        btn.addEventListener("click", async (e) => {
          const slotKey = e.currentTarget.getAttribute("data-slot-key");
          this.usedSlots.delete(slotKey);
          const paidCost = this.lastUsedCosts.get(slotKey) || 0;
          if (paidCost > 0) {
            const curAP = this.characterData.current_action_points ?? 0;
            this.characterData = await eel.set_action_points(curAP + paidCost)();
            this.lastUsedCosts.delete(slotKey);
            document.dispatchEvent(
              new CustomEvent("characterUpdated", { detail: this.characterData }),
            );
          }
          this.render();
        });
      });

    // Bind weapon attack buttons
    container
      .querySelectorAll('button[data-action="fight-weapon-use"]')
      .forEach((btn) => {
        btn.addEventListener("click", async (e) => {
          const slotKey = e.currentTarget.getAttribute("data-slot-key");
          const actionCost =
            parseFloat(e.currentTarget.getAttribute("data-cost")) || 0;

          const curAP = this.characterData.current_action_points ?? 0;
          const errEl = container.querySelector(`[data-weapon-err="${slotKey}"]`);

          if (actionCost > 0 && curAP < actionCost) {
            if (errEl) {
              errEl.textContent = `Za mało PA! Potrzebujesz ${actionCost} PA, masz ${Number.isInteger(curAP) ? curAP : curAP.toFixed(2)}.`;
              errEl.classList.remove("hidden");
            }
            return;
          }
          if (errEl) errEl.classList.add("hidden");

          this.usedSlots.add(slotKey);
          this.lastUsedCosts.set(slotKey, actionCost);
          this.characterData = await eel.set_action_points(
            Math.max(0, curAP - actionCost),
          )();
          document.dispatchEvent(
            new CustomEvent("characterUpdated", { detail: this.characterData }),
          );
          this.render();
        });
      });

    container
      .querySelectorAll('button[data-action="fight-use"], button[data-action="fight-use-consumable"]')
      .forEach((btn) => {
        btn.addEventListener("click", async (e) => {
          const index = parseInt(e.currentTarget.getAttribute("data-index"));
          if (isNaN(index)) return;
          const item = this.characterData.inventory[index];
          if (!item) return;

          const paInput = container.querySelector(`input[data-pa-input="${index}"]`);
          const userPaCost = paInput ? parseFloat(paInput.value) : 1;
          const apCost = isNaN(userPaCost) || userPaCost < 0 ? 1 : userPaCost;

          const curAP = this.characterData.current_action_points ?? 0;
          const apErrEl = container.querySelector(`[data-ap-err="${index}"]`);

          if (apCost > 0 && curAP < apCost) {
            if (apErrEl) {
              apErrEl.textContent = `Za mało PA! Potrzebujesz ${apCost} PA, masz ${Number.isInteger(curAP) ? curAP : curAP.toFixed(2)}.`;
              apErrEl.classList.remove("hidden");
            }
            return;
          }
          if (apErrEl) apErrEl.classList.add("hidden");

          let overrideValue = null;
          if (item.consumable_effects && item.consumable_effects.dynamic_heal) {
            // Read value from the inline input rendered on the card
            const inputEl = container.querySelector(
              `input[data-dynamic-index="${index}"]`,
            );
            const errEl = container.querySelector(
              `[data-dynamic-err="${index}"]`,
            );
            const parsed = inputEl ? parseInt(inputEl.value) : NaN;

            if (isNaN(parsed) || parsed < 0) {
              if (errEl) {
                errEl.textContent = "Wpisz poprawną wartość (≥ 0)";
                errEl.classList.remove("hidden");
              }
              return;
            }
            if (errEl) errEl.classList.add("hidden");
            overrideValue = parsed;
          }

          this.characterData = await eel.use_inventory_item(
            index,
            overrideValue,
            apCost,
          )();
          document.dispatchEvent(
            new CustomEvent("characterUpdated", { detail: this.characterData }),
          );
        });
      });
  }

  renderItemCard(item, index, isConsumable = false) {
    const typeColor =
      item.item_type === "Weapon"
        ? "text-rose-400"
        : item.item_type === "Armor"
          ? "text-emerald-400"
          : "text-gray-400";

    // Map internal location to human readable tag
    const locMap = {
      EQUIPPED: "W Rękach",
      BACKPACK: "Plecak (2 PA)",
      BACK: "Plecy (1 PA)",
      QUIVER: "Kołczan",
      WAGON: "Wóz",
    };
    const locTag = locMap[item.location] || item.location;
    const locBadge = `<span class="bg-indigo-900/50 text-indigo-300 text-[10px] px-1.5 py-0.5 rounded border border-indigo-500/50 uppercase tracking-wider">${locTag}</span>`;

    const usesBadge =
      isConsumable && item.max_uses > 0
        ? `<span class="bg-teal-900/80 text-teal-300 text-[9px] px-1.5 py-0.5 rounded border border-teal-500/50">Użycia: ${item.current_uses}/${item.max_uses}</span>`
        : "";

    const spaceText = `<span class="text-gray-500 text-[9px]">Masa: ${item.space_taken}</span>`;

    let modsHtml = "";
    if (item.modifiers && item.modifiers.length > 0) {
      modsHtml =
        `<div class="mt-1.5 flex flex-wrap gap-1">` +
        item.modifiers
          .map(
            (m) =>
              `<span class="bg-indigo-900/50 text-indigo-300 text-[9px] px-1.5 py-0.5 rounded border border-indigo-500/30">${m.stat_name}: ${m.value > 0 ? "+" + m.value : m.value}</span>`,
          )
          .join("") +
        `</div>`;
    }

    // Handle generic properties
    let propsHtml = "";
    if (item.properties && Object.keys(item.properties).length > 0) {
      const propItems = Object.entries(item.properties)
        .map(([k, v]) => {
          let valHtml = v;
          if (typeof v === "string" && v.includes("||")) {
            const parts = v
              .split("||")
              .map((s) => s.trim())
              .filter((s) => s.length > 0);
            valHtml = `<ul class="list-disc list-outside ml-5 block w-full mt-1 font-medium">${parts.map((p) => `<li>${p}</li>`).join("")}</ul>`;
          }
          const formattedKey = k
            .replace(/_/g, " ")
            .replace(/\b\w/g, (l) => l.toUpperCase());
          return `
          <div class="bg-black/50 px-3 py-2 rounded-lg border border-slate-700 flex flex-col items-start shadow-sm flex-1 min-w-[200px]">
            <span class="text-slate-400 text-[10px] font-extrabold uppercase tracking-wide mb-1">${formattedKey}:</span>
            <span class="font-bold text-white text-xs w-full">${valHtml}</span>
          </div>
        `;
        })
        .join("");

      propsHtml = `
        <div class="mt-3">
          <h4 class="text-[11px] font-bold text-indigo-400 mb-2 uppercase tracking-wider">Właściwości</h4>
          <div class="flex flex-wrap gap-2 w-full">
            ${propItems}
          </div>
        </div>
      `;
    }

    // Actions if weapon or shield
    let actionsHtml = "";
    if (
      !isConsumable &&
      (item.item_type === "Weapon" || item.subtype === "Shield") &&
      item.actions &&
      item.actions.length > 0
    ) {
      const inputVal =
        item.card_inputs && item.card_inputs[0] !== undefined && item.card_inputs[0] !== null ? item.card_inputs[0] : "";

      let selectedAction = null;
      if (inputVal !== "") {
        const numericVal = parseInt(inputVal);
        if (!isNaN(numericVal)) {
          // Sort actions by card_value ascending
          const sortedActions = [...item.actions].sort(
            (a, b) => parseInt(a.card_value) - parseInt(b.card_value),
          );
          for (let i = sortedActions.length - 1; i >= 0; i--) {
            if (numericVal >= parseInt(sortedActions[i].card_value)) {
              selectedAction = sortedActions[i];
              break;
            }
          }
        }
      }

      let selectedActionHtml = "";
      if (selectedAction) {
        const act = selectedAction;
        let descHtml = "";
        if (act.description) {
          const parts = act.description
            .split("||")
            .map((s) => s.trim())
            .filter((s) => s.length > 0);
          if (parts.length === 1) descHtml = parts[0];
          else
            descHtml = `<ul class="list-disc list-outside space-y-1 ml-5">${parts.map((p) => `<li>${p}</li>`).join("")}</ul>`;
        }

        const isUltimate = parseInt(act.card_value) >= 10;
        const cardWrapperClasses = isUltimate
          ? "bg-black/90 rounded-lg p-3 border-2 border-amber-500/80 shadow-[0_0_15px_rgba(245,158,11,0.5)] mt-3 relative transition-all duration-300"
          : "bg-black/80 rounded-lg p-3 border-2 border-slate-600 shadow-md mt-3 relative transition-all duration-300";

        selectedActionHtml = `
          <div class="${cardWrapperClasses}">
            <div class="flex justify-between items-center text-indigo-200 mb-2 pb-2 border-b border-slate-600">
              <span class="text-sm font-extrabold tracking-wide">${act.action_name}</span>
              <span class="text-emerald-400 font-bold text-xs bg-emerald-900/40 px-2 py-1 rounded border border-emerald-500/30">AP: ${act.action_cost}</span>
            </div>
            <div class="flex flex-wrap gap-2 mb-2">
              <span class="bg-slate-800/80 px-2 py-1 rounded border border-slate-700 flex items-center shadow-inner"><span class="text-slate-400 uppercase text-[9px] font-extrabold mr-1">Odp:</span> <span class="font-bold text-white text-xs">${act.card_value !== undefined ? act.card_value : "&nbsp;"}</span></span>
              <span class="bg-slate-800/80 px-2 py-1 rounded border border-slate-700 flex items-center shadow-inner"><span class="text-slate-400 uppercase text-[9px] font-extrabold mr-1">Zas:</span> <span class="font-bold text-white text-xs">${act.range || act.range_str || "-"}</span></span>
              <span class="bg-slate-800/80 px-2 py-1 rounded border border-slate-700 flex items-center shadow-inner"><span class="text-slate-400 uppercase text-[9px] font-extrabold mr-1">Traf:</span> <span class="font-bold text-amber-400 text-xs">${act.hit_roll || "-"}</span></span>
              <span class="bg-slate-800/80 px-2 py-1 rounded border border-slate-700 flex items-center shadow-inner"><span class="text-slate-400 uppercase text-[9px] font-extrabold mr-1">Obr:</span> <span class="font-bold text-rose-400 text-xs">${act.damage_roll || "-"}</span></span>
              ${act.targets ? `<span class="bg-slate-800/80 px-2 py-1 rounded border border-slate-700 flex items-center shadow-inner"><span class="text-slate-400 uppercase text-[9px] font-extrabold mr-1">Cel:</span> <span class="font-bold text-indigo-300 text-xs">${act.targets}</span></span>` : ""}
              ${act.turn_execution ? `<span class="bg-slate-800/80 px-2 py-1 rounded border border-slate-700 flex items-center shadow-inner"><span class="text-slate-400 uppercase text-[9px] font-extrabold mr-1">Tura:</span> <span class="font-bold text-teal-300 text-xs">${act.turn_execution}</span></span>` : ""}
            </div>
            <div class="text-slate-200 italic text-xs leading-relaxed border-t border-slate-600/50 pt-2 mt-1 font-medium">${descHtml}</div>
            
            <div class="mt-3 flex flex-col gap-1">
              <button data-action="fight-weapon-use" data-index="${index}" data-cost="${act.action_cost}" class="w-full bg-rose-600 hover:bg-rose-500 text-white font-extrabold text-sm py-2 px-4 rounded-lg shadow-md transition-all active:scale-95 border border-rose-500/50 flex items-center justify-center gap-2">
                <i data-lucide="swords" class="w-4 h-4"></i> Użyj Ataku
              </button>
              <span data-weapon-err="${index}" class="hidden text-[10px] text-rose-400 font-semibold text-center mt-1"></span>
            </div>
          </div>
        `;
      } else if (inputVal !== "") {
        selectedActionHtml = `<div class="text-xs text-rose-400 mt-2 font-semibold">Brak akcji dla tej wartości.</div>`;
      }

      actionsHtml = `
        <div class="mt-2 pt-2 border-t border-gray-600">
          <div class="flex items-center justify-between gap-2 mt-2">
            <label class="text-[10px] text-amber-400 font-bold uppercase tracking-wide">🎲 Wartość karty:</label>
            <input type="number" min="0" data-weapon-input="${index}" class="w-20 bg-gray-900 border border-amber-500/60 text-white text-sm text-center rounded px-2 py-1 focus:outline-none focus:ring-1 focus:ring-amber-400 placeholder-gray-600 shadow-inner" value="${inputVal}" placeholder="np. 5">
          </div>
          ${selectedActionHtml}
        </div>
      `;
    }

    // Consumable specific UI
    let consHtml = "";
    if (isConsumable) {
      const isDynamic =
        item.consumable_effects && item.consumable_effects.dynamic_heal;
      const isHealing =
        isDynamic || (item.consumable_effects && item.consumable_effects.heal_health);

      // Default PA cost is 0 for healing items, 1 for other consumables
      let defaultPa = isHealing ? 0 : 1;
      if (item.action_cost) {
        const match = item.action_cost.match(/(\d+(?:\.\d+)?)\s*(?:pa|ap|pkt|punkt)/i);
        if (match) {
          defaultPa = parseFloat(match[1]);
        }
      }

      let dynamicInputHtml = "";
      if (isDynamic) {
        dynamicInputHtml = `
          <div class="flex items-center gap-1.5">
            <span class="text-[10px] text-amber-400 font-bold uppercase tracking-wider">Leczenie:</span>
            <input
              type="number"
              min="0"
              placeholder="np. 7"
              data-dynamic-index="${index}"
              class="w-16 bg-slate-950 border border-amber-500/60 text-white text-xs font-bold text-center rounded px-2 py-1 focus:outline-none focus:ring-1 focus:ring-amber-400"
            />
          </div>
        `;
      }

      consHtml = `
        <div class="mt-3 flex flex-col gap-2 pt-3 border-t border-slate-700">
          <div class="flex items-center gap-2 flex-wrap">
            <div class="flex items-center gap-1.5">
              <span class="text-[10px] text-amber-400 font-bold uppercase tracking-wider">Koszt PA:</span>
              <input
                type="number"
                min="0"
                step="0.5"
                value="${defaultPa}"
                data-pa-input="${index}"
                class="w-16 bg-slate-950 border border-amber-500/60 text-amber-300 text-xs font-bold text-center rounded px-2 py-1 focus:outline-none focus:ring-1 focus:ring-amber-400 font-mono"
                title="Wpisz ilość Punktów Akcji do pobrania"
              />
            </div>
            ${dynamicInputHtml}
            <button
              data-action="fight-use-consumable"
              data-index="${index}"
              class="flex-1 text-xs font-extrabold bg-teal-600 hover:bg-teal-500 text-white px-3 py-1.5 rounded-lg border border-teal-500/50 transition-all shadow-md active:scale-95 flex items-center justify-center gap-1.5 cursor-pointer"
            >
              Aktywuj / Użyj
            </button>
          </div>
          <span data-dynamic-err="${index}" class="hidden text-[10px] text-rose-400 font-semibold"></span>
          <span data-ap-err="${index}" class="hidden text-[10px] text-rose-400 font-semibold flex items-center gap-1"><span>⚡</span><span></span></span>
        </div>
      `;
    }

    const isOpen = this.openItemCards.has(index) ? "open" : "";
    const arrowIcon = `<svg class="w-4 h-4 text-gray-400 group-open:rotate-180 transition-transform mt-1 shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" /></svg>`;

    const actionBadgeHtml = item.action_cost ? `<span class="text-white">&bull;</span> <span class="bg-amber-950 text-amber-200 text-[9px] font-extrabold px-1.5 py-0.5 rounded border border-amber-500/50">Akcja: ${item.action_cost}</span>` : "";

    return `
      <details data-card-index="${index}" ${isOpen} class="bg-slate-900/90 rounded-xl border border-slate-800 mb-3 shadow-md group">
        <summary class="p-3.5 cursor-pointer select-none flex justify-between items-start hover:bg-slate-800/60 transition-colors list-none">
          <div class="flex-1 pr-3">
            <h4 class="font-bold text-white text-base leading-tight">${item.name}${item.quantity > 1 ? ` <span class="text-indigo-400 font-bold ml-1 text-sm">(x${item.quantity})</span>` : ""}</h4>
            <div class="text-[10px] font-bold uppercase tracking-wider ${typeColor} mb-1 flex items-center flex-wrap gap-1 mt-0.5">
                <span>${item.item_type}</span> <span class="text-white">&bull;</span> ${spaceText} ${actionBadgeHtml} ${usesBadge ? `<span class="text-white">&bull;</span> ${usesBadge}` : ""}
            </div>
            ${modsHtml}
          </div>
          <div class="flex flex-col items-end shrink-0 gap-1 mt-0.5">
            ${locBadge}
            ${arrowIcon}
          </div>
        </summary>
        <div class="p-4 border-t border-slate-800 bg-slate-950/70">
          <div class="grid grid-cols-1 md:grid-cols-12 gap-5 items-start">
            <div class="md:col-span-5 flex flex-col gap-3 border-b md:border-b-0 md:border-r border-slate-800/80 pb-3 md:pb-0 md:pr-4">
              ${item.description ? `<p class="text-xs text-slate-300 italic leading-relaxed">${item.description}</p>` : `<p class="text-xs text-slate-500 italic">Brak dodatkowego opisu.</p>`}
              ${propsHtml}
            </div>
            <div class="md:col-span-7 flex flex-col gap-3">
              ${actionsHtml}
              ${consHtml}
            </div>
          </div>
        </div>
      </details>
    `;
  }

  evaluateRollFormula(formula, stats) {
    if (!formula || formula === "-" || formula.toLowerCase() === "zawsze") {
      return {
        formattedFormula: formula || "-",
        formattedCalc: "-",
      };
    }

    const str = stats?.str?.total ?? 0;
    const dex = stats?.dex?.total ?? 0;
    const wis = stats?.wis?.total ?? 0;
    const cha = stats?.cha?.total ?? 0;
    const statMap = { str, dex, wis, cha };

    const inlineDice = formula.match(/(\d*d\d+)/i);
    let dicePart = "";
    let bonusExpr = formula;

    if (inlineDice) {
      dicePart = inlineDice[1];
      bonusExpr = formula.replace(inlineDice[1], "").replace(/^\+/, "").replace(/\+$|\+$/, "");
    }

    let totalBonus = 0;
    let cleaned = bonusExpr.replace(/\s+/g, "").toLowerCase();
    const terms = cleaned.match(/([+-]?[^+-]+)/g) || (cleaned ? [cleaned] : []);

    for (let term of terms) {
      let sign = 1;
      if (term.startsWith("-")) {
        sign = -1;
        term = term.slice(1);
      } else if (term.startsWith("+")) {
        term = term.slice(1);
      }

      if (!term) continue;

      let matchedStat = null;
      for (let statName of ["str", "dex", "wis", "cha"]) {
        if (term.includes(statName)) {
          matchedStat = statName;
          break;
        }
      }

      if (matchedStat) {
        let statVal = statMap[matchedStat];
        let multiplierStr = term.replace("x", "").replace(matchedStat, "").trim();

        let val = 0;
        if (!multiplierStr) {
          val = statVal;
        } else if (multiplierStr.includes("/")) {
          const fracParts = multiplierStr.split("/");
          const num = parseFloat(fracParts[0]) || 1;
          const den = parseFloat(fracParts[1]) || 1;
          val = (num / den) * statVal;
        } else {
          const mult = parseFloat(multiplierStr);
          val = isNaN(mult) ? statVal : mult * statVal;
        }

        totalBonus += sign * val;
      } else {
        const num = parseFloat(term);
        if (!isNaN(num)) {
          totalBonus += sign * num;
        }
      }
    }

    const roundedBonus = Math.round(totalBonus);

    let formattedFormula = formula;
    if (dicePart && bonusExpr) {
      const cleanBonusStr = bonusExpr.replace(/^\+/, "").replace(/\+/g, " + ");
      formattedFormula = `${dicePart} + ${cleanBonusStr}`;
    } else if (!dicePart) {
      formattedFormula = formula.replace(/\+/g, " + ");
    }

    let formattedCalc = "";
    if (dicePart) {
      formattedCalc = roundedBonus >= 0 ? `+${roundedBonus}` : `${roundedBonus}`;
    } else {
      formattedCalc = `${roundedBonus}`;
    }

    return {
      formattedFormula,
      formattedCalc,
    };
  }

  formatRollDisplay(label, formulaStr) {
    if (!formulaStr || formulaStr === "-" || formulaStr.toLowerCase() === "zawsze") {
      return `
        <div class="bg-gray-900 px-2.5 py-1 rounded border border-gray-700/80 flex items-center justify-between text-xs gap-2">
          <span class="text-gray-400 font-bold uppercase text-[10px]">${label}:</span>
          <span class="font-mono text-amber-300 font-bold text-[11px]">${formulaStr || "-"}</span>
        </div>
      `;
    }

    const stats = this.characterData?.stats || {};
    const parsed = this.evaluateRollFormula(formulaStr, stats);

    return `
      <div class="bg-gray-900 px-2.5 py-1 rounded border border-gray-700/80 flex items-center justify-between text-xs gap-2">
        <span class="text-gray-400 font-bold uppercase text-[10px]">${label}:</span>
        <div class="flex items-center gap-1.5 font-mono">
          <span class="text-amber-300 font-bold text-[11px]">${parsed.formattedFormula}</span>
          <span class="text-gray-500 font-bold">:</span>
          <span class="text-emerald-400 font-extrabold bg-emerald-950/80 px-1.5 py-0.5 rounded border border-emerald-500/40 text-[11px]">${parsed.formattedCalc}</span>
        </div>
      </div>
    `;
  }

  formatRangeDisplay(rangeStr) {
    if (!rangeStr || rangeStr === "-") return "";

    const str = rangeStr.trim();
    const lower = str.toLowerCase();

    // Omit default melee range values
    if (lower === "mele" || lower === "melee" || lower === "broń krótka" || lower === "wręcz") {
      return "";
    }

    let formattedText = str;
    if (str.includes("/")) {
      const parts = str.split("/").map((s) => s.trim());
      const numParts = parts.filter((p) => !isNaN(parseFloat(p)));
      const textParts = parts.filter((p) => isNaN(parseFloat(p)));

      if (numParts.length >= 2) {
        formattedText = `Efektywny: ${numParts[0]} | Maks: ${numParts[1]}`;
        if (textParts.length > 0) {
          formattedText += ` (${textParts.join(", ")})`;
        }
      }
    }

    return `
      <div class="bg-gray-900 px-2.5 py-1 rounded border border-gray-700/80 flex items-center justify-between text-xs gap-2">
        <span class="text-gray-400 font-bold uppercase text-[10px]">Zasięg:</span>
        <span class="font-mono text-slate-200 font-bold text-[11px]">${formattedText}</span>
      </div>
    `;
  }

  formatTargetsDisplay(targetsStr) {
    if (!targetsStr || targetsStr === "-" || targetsStr.toString().trim() === "1" || targetsStr.toString().trim() === "") {
      return "";
    }

    return `
      <div class="bg-gray-900 px-2.5 py-1 rounded border border-gray-700/80 flex items-center justify-between text-xs gap-2">
        <span class="text-gray-400 font-bold uppercase text-[10px]">Cel:</span>
        <span class="font-mono text-purple-300 font-bold text-[11px]">${targetsStr}</span>
      </div>
    `;
  }

  formatTurnExecutionDisplay(turnStr) {
    if (!turnStr || turnStr === "-") return "";

    const lower = turnStr.toString().trim().toLowerCase();
    // Omit default player turn execution
    if (lower === "gracza" || lower === "gracz") {
      return "";
    }

    return `
      <div class="bg-gray-900 px-2.5 py-1 rounded border border-gray-700/80 flex items-center justify-between text-xs gap-2">
        <span class="text-gray-400 font-bold uppercase text-[10px]">Tura:</span>
        <span class="font-mono text-teal-300 font-bold text-[11px]">${turnStr}</span>
      </div>
    `;
  }

  renderWeaponRow(item, index, stamina) {
    const locMap = {
      EQUIPPED: "W Rękach",
      BACKPACK: "Plecak (2 PA)",
      BACK: "Plecy (1 PA)",
      QUIVER: "Kołczan",
      WAGON: "Wóz",
    };
    const locTag = locMap[item.location] || item.location;
    const locBadge = `<span class="bg-amber-950/60 text-amber-300 text-[10px] px-2 py-0.5 rounded border border-amber-500/40 uppercase tracking-wider font-bold">${locTag}</span>`;

    const spaceText = `<span class="text-gray-400 text-[10px]">Masa: ${item.space_taken}</span>`;

    let modsHtml = "";
    if (item.modifiers && item.modifiers.length > 0) {
      modsHtml =
        `<div class="mt-1.5 flex flex-wrap gap-1.5">` +
        item.modifiers
          .map(
            (m) =>
              `<span class="bg-slate-800 text-amber-300 text-[10px] px-2 py-0.5 rounded border border-amber-500/30 font-semibold">${m.stat_name}: ${m.value > 0 ? "+" + m.value : m.value}</span>`,
          )
          .join("") +
        `</div>`;
    }

    let propsHtml = "";
    if (item.properties && Object.keys(item.properties).length > 0) {
      const propItems = Object.entries(item.properties)
        .map(([k, v]) => {
          let valHtml = v;
          if (typeof v === "string" && v.includes("||")) {
            const parts = v
              .split("||")
              .map((s) => s.trim())
              .filter((s) => s.length > 0);
            valHtml = parts.join(", ");
          }
          const formattedKey = k
            .replace(/_/g, " ")
            .replace(/\b\w/g, (l) => l.toUpperCase());
          return `
          <div class="bg-gray-900/80 px-2.5 py-1 rounded border border-gray-700/80 flex items-center gap-1.5 text-xs">
            <span class="text-gray-400 text-[10px] font-bold uppercase">${formattedKey}:</span>
            <span class="font-bold text-white text-xs truncate max-w-[180px]">${valHtml}</span>
          </div>
        `;
        })
        .join("");

      propsHtml = `
        <div class="mt-2 flex flex-wrap gap-1.5">
          ${propItems}
        </div>
      `;
    }

    // 1. Cheatsheet Overview Bar (Togglable, hidden by default)
    let cheatsheetHtml = "";
    if (item.actions && item.actions.length > 0) {
      const sortedAll = [...item.actions].sort(
        (a, b) => parseInt(a.card_value || 0) - parseInt(b.card_value || 0),
      );
      const isCheatsheetOpen = this.openCheatsheets.has(index);

      // Gather ammunition from inventory ONLY if item is a Ranged weapon and items are in location QUIVER
      const isRangedWeapon =
        item.subtype === "Ranged" ||
        (item.actions && item.actions.some((a) => a.range_str && !a.range_str.toLowerCase().includes("mele")));

      let quiverAmmoHtml = "";
      if (isRangedWeapon) {
        const quiverItems = (this.characterData.inventory || [])
          .map((inv, idx) => ({ ...inv, _index: idx }))
          .filter(
            (inv) => inv.location === "QUIVER" && !inv.is_active_container,
          );

        if (quiverItems.length > 0) {
          const isQuiverOpen = !this.closedQuiverAmmo.has(index);

          const ammoCardsHtml = quiverItems
            .map((ammo) => {
              const realIndex = ammo._index;
              const qty = ammo.quantity || 1;
              const spaceStr =
                ammo.space_taken !== undefined && ammo.space_taken !== null && ammo.space_taken > 0
                  ? `Masa: ${ammo.space_taken}`
                  : "";

              let actionsHtml = "";
              if (ammo.actions && ammo.actions.length > 0) {
                actionsHtml = ammo.actions
                  .map((act) => {
                    const actName = act.action_name || "Efekt amunicji";
                    const hitHtml = this.formatRollDisplay("Traf", act.hit_roll);
                    const dmgHtml = this.formatRollDisplay("Obr", act.damage_roll);
                    const rangeHtml = this.formatRangeDisplay(act.range || act.range_str);
                    const targetsHtml = this.formatTargetsDisplay(act.targets);
                    const turnHtml = this.formatTurnExecutionDisplay(act.turn_execution);
                    const descHtml = act.description ? `<div class="text-[10px] text-rose-200/80 italic mt-0.5">${act.description}</div>` : "";

                    return `
                      <div class="mt-1.5 p-2 bg-rose-950/80 rounded border border-rose-800/60 flex flex-col gap-1 text-[10px]">
                        <div class="font-bold text-amber-300 text-xs">${actName}</div>
                        ${descHtml}
                        <div class="flex flex-col gap-0.5">
                          ${hitHtml}
                          ${dmgHtml}
                          ${rangeHtml}
                          ${targetsHtml}
                          ${turnHtml}
                        </div>
                      </div>
                    `;
                  })
                  .join("");
              }

              let modsHtml = "";
              if (ammo.modifiers && ammo.modifiers.length > 0) {
                modsHtml = ammo.modifiers
                  .map(
                    (m) =>
                      `<span class="bg-rose-950/80 text-rose-300 text-[10px] px-1.5 py-0.5 rounded border border-rose-500/30">${m.stat_name}: ${m.value > 0 ? "+" + m.value : m.value}</span>`,
                  )
                  .join("");
              }

              let propsHtml = "";
              if (ammo.properties && Object.keys(ammo.properties).length > 0) {
                propsHtml = Object.entries(ammo.properties)
                  .map(([k, v]) => {
                    const formattedKey = k.replace(/_/g, " ").replace(/\b\w/g, (l) => l.toUpperCase());
                    return `
                      <div class="bg-rose-950/60 px-1.5 py-0.5 rounded border border-rose-800/50 flex items-center gap-1 text-[10px]">
                        <span class="text-rose-400/80 font-bold uppercase text-[9px]">${formattedKey}:</span>
                        <span class="font-bold text-rose-200 text-[10px]">${v}</span>
                      </div>
                    `;
                  })
                  .join("");
              }

              return `
                <div class="bg-rose-950/40 p-2.5 rounded-lg border border-rose-500/40 flex flex-col justify-between shadow-sm">
                  <div>
                    <div class="flex items-center justify-between gap-1 mb-1.5">
                      <span class="font-bold text-rose-200 text-xs truncate" title="${ammo.name}">${ammo.name}</span>
                      
                      <!-- Quantity +/- Controls -->
                      <div class="flex items-center gap-1 bg-slate-900 border border-rose-500/40 rounded px-1.5 py-0.5">
                        <button data-action="fight-ammo-dec" data-inventory-index="${realIndex}" title="Zużyj 1 amunicję" class="w-5 h-5 flex items-center justify-center bg-rose-900/80 hover:bg-rose-700 text-rose-200 font-bold rounded text-xs transition-colors cursor-pointer">-</button>
                        <span class="font-mono font-extrabold text-amber-300 text-xs px-1">${qty}</span>
                        <button data-action="fight-ammo-inc" data-inventory-index="${realIndex}" title="Dodaj 1 amunicję" class="w-5 h-5 flex items-center justify-center bg-emerald-900/80 hover:bg-emerald-700 text-emerald-200 font-bold rounded text-xs transition-colors cursor-pointer">+</button>
                      </div>
                    </div>
                    ${spaceStr ? `<div class="text-[9px] text-rose-400/80 font-mono mb-1">${spaceStr}</div>` : ""}
                    ${ammo.description ? `<div class="text-[10px] text-rose-300/70 italic leading-tight mb-1">${ammo.description}</div>` : ""}
                  </div>
                  
                  ${modsHtml || propsHtml ? `<div class="flex flex-wrap gap-1 mt-1">${modsHtml}${propsHtml}</div>` : ""}
                  ${actionsHtml}
                </div>
              `;
            })
            .join("");

          quiverAmmoHtml = `
            <div class="mt-3 pt-3 border-t border-rose-800/40">
              <div class="flex items-center justify-between">
                <button data-action="fight-quiver-ammo-toggle" data-weapon-index="${index}" class="text-[10px] font-bold bg-rose-950/80 hover:bg-rose-900 text-rose-300 px-2.5 py-1 rounded border border-rose-500/40 transition-colors flex items-center gap-1.5 cursor-pointer">
                  <svg class="w-3.5 h-3.5 text-rose-400" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10"/></svg>
                  <span>${isQuiverOpen ? "▲ Ukryj amunicję w kołczanie" : "▼ Amunicja w kołczanie"}</span>
                  <span class="text-rose-400/80 font-mono text-[9px]">(${quiverItems.length})</span>
                </button>
              </div>
              ${
                isQuiverOpen
                  ? `
                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-2 mt-2">
                  ${ammoCardsHtml}
                </div>
              `
                  : ""
              }
            </div>
          `;
        }
      }

      cheatsheetHtml = `
        <div class="mt-3 pt-3 border-t border-gray-700/80 flex flex-col gap-2">
          <div class="flex items-center justify-between">
            <button data-action="fight-weapon-cheatsheet-toggle" data-weapon-index="${index}" class="text-[10px] font-bold bg-gray-900 hover:bg-gray-800 text-amber-400 px-2.5 py-1 rounded border border-gray-700 transition-colors flex items-center gap-1.5">
              <span>${isCheatsheetOpen ? "▲ Ukryj ściągę akcji" : "▼ Ściąga kart akcji"}</span>
              <span class="text-gray-500 font-mono text-[9px]">(${sortedAll.length} warianty)</span>
            </button>
          </div>
          ${
            isCheatsheetOpen
              ? `
            <div class="overflow-x-auto mt-2 rounded-lg border border-gray-700/80 shadow-inner bg-gray-950/80">
              <table class="w-full text-left border-collapse text-xs">
                <thead>
                  <tr class="bg-gray-900/90 text-gray-400 font-semibold border-b border-gray-800 text-[11px] uppercase tracking-wider">
                    <th class="py-2 px-2.5 w-16 text-center">Karta</th>
                    <th class="py-2 px-2.5">Nazwa akcji</th>
                    <th class="py-2 px-2.5 w-12 text-center">PA</th>
                    <th class="py-2 px-2.5">Trafienie</th>
                    <th class="py-2 px-2.5">Obrażenia</th>
                    <th class="py-2 px-2.5">Zasięg</th>
                    <th class="py-2 px-2.5">Opis / Efekt</th>
                  </tr>
                </thead>
                <tbody class="divide-y divide-gray-800/60 font-mono text-[11px]">
                  ${sortedAll
                    .map((act) => {
                      const isUlt = parseInt(act.card_value || 0) >= 10;
                      const rowBg = isUlt
                        ? "bg-amber-950/20 hover:bg-amber-950/30 text-amber-100"
                        : "hover:bg-gray-900/60 text-gray-200";

                      const cardBadge = isUlt
                        ? `<span class="bg-amber-950 text-amber-300 text-[10px] px-1.5 py-0.5 rounded font-bold border border-amber-500/40">Karta ${act.card_value ?? 0}+</span>`
                        : `<span class="bg-gray-800 text-gray-300 text-[10px] px-1.5 py-0.5 rounded font-bold border border-gray-700">Karta ${act.card_value ?? 0}+</span>`;

                      const paBadge = `<span class="bg-gray-800 text-amber-300 text-[10px] px-1.5 py-0.5 rounded font-bold border border-gray-700">${act.action_cost || 1}</span>`;

                      let descText = act.description || "";
                      if (descText.includes("||")) {
                        descText = descText
                          .split("||")
                          .map((s) => s.trim())
                          .filter(Boolean)
                          .join(" • ");
                      }

                      let extraDetails = [];
                      if (act.targets && act.targets !== "-" && act.targets.toString().trim() !== "1" && act.targets.toString().trim() !== "") {
                        extraDetails.push(`Cel: ${act.targets}`);
                      }
                      if (act.turn_execution && !["gracza", "gracz", "-"].includes(act.turn_execution.toString().trim().toLowerCase())) {
                        extraDetails.push(`Tura: ${act.turn_execution}`);
                      }
                      const extraStr =
                        extraDetails.length > 0
                          ? `<div class="text-[9px] text-teal-400 font-semibold font-mono not-italic mt-0.5">${extraDetails.join(" • ")}</div>`
                          : "";

                      const hitStr = act.hit_roll ? act.hit_roll : "-";
                      const dmgStr = act.damage_roll ? act.damage_roll : "-";
                      const rangeStr = act.range || act.range_str || "-";

                      return `
                        <tr class="${rowBg} transition-colors">
                          <td class="py-2 px-2.5 text-center font-sans whitespace-nowrap">${cardBadge}</td>
                          <td class="py-2 px-2.5 font-sans font-bold ${isUlt ? "text-amber-300" : "text-white"}">${act.action_name}</td>
                          <td class="py-2 px-2.5 text-center font-sans whitespace-nowrap">${paBadge}</td>
                          <td class="py-2 px-2.5 text-cyan-300 whitespace-nowrap">${hitStr}</td>
                          <td class="py-2 px-2.5 text-rose-300 whitespace-nowrap">${dmgStr}</td>
                          <td class="py-2 px-2.5 text-slate-300 whitespace-nowrap">${rangeStr}</td>
                          <td class="py-2 px-2.5 font-sans text-gray-300 text-[10px] italic leading-tight max-w-[320px]">
                            ${descText || "-"}
                            ${extraStr}
                          </td>
                        </tr>
                      `;
                    })
                    .join("")}
                </tbody>
              </table>
            </div>
          `
              : ""
          }
          ${quiverAmmoHtml}
        </div>
      `;
    }

    // 2. Stamina Slots Grid
    let slotsHtml = "";
    for (let slotIndex = 0; slotIndex < stamina; slotIndex++) {
      const slotKey = `${index}-${slotIndex}`;
      const inputVal =
        item.card_inputs &&
        item.card_inputs[slotIndex] !== undefined &&
        item.card_inputs[slotIndex] !== null
          ? item.card_inputs[slotIndex]
          : "";

      const numericVal = parseInt(inputVal);
      const hasInput = inputVal !== "" && !isNaN(numericVal);
      const isUsed = this.usedSlots.has(slotKey);
      const isUnraveled = this.unraveledSlots.has(slotKey);

      let slotContentHtml = "";

      if (hasInput && item.actions && item.actions.length > 0) {
        // Find unlocked actions: card_value <= numericVal
        const unlockedActions = item.actions
          .filter((act) => parseInt(act.card_value || 0) <= numericVal)
          .sort((a, b) => parseInt(a.card_value || 0) - parseInt(b.card_value || 0));

        if (unlockedActions.length > 0) {
          // Default primary action is the highest unlocked action
          let primaryAction = unlockedActions[unlockedActions.length - 1];

          // Check if user manually selected an override for this slot
          if (this.selectedActionOverride.has(slotKey)) {
            const overrideIdx = this.selectedActionOverride.get(slotKey);
            const overrideAct = item.actions[overrideIdx];
            if (overrideAct && unlockedActions.includes(overrideAct)) {
              primaryAction = overrideAct;
            } else {
              this.selectedActionOverride.delete(slotKey);
            }
          }

          // Filter lower tier unlocked actions (other unlocked options available)
          const lowerUnlockedActions = unlockedActions.filter(
            (act) => act !== primaryAction,
          );

          let descHtml = "";
          if (primaryAction.description) {
            const parts = primaryAction.description
              .split("||")
              .map((s) => s.trim())
              .filter((s) => s.length > 0);
            descHtml = parts.join(" • ");
          }

          const isUltimate = parseInt(primaryAction.card_value || 0) >= 10;
          const cardBorder = isUltimate
            ? "border-2 border-amber-500/80 bg-gray-950"
            : "border border-amber-500/40 bg-gray-950";

          // Lower tier stack HTML if unraveled
          let unraveledStackHtml = "";
          if (isUnraveled && lowerUnlockedActions.length > 0) {
            const subCards = lowerUnlockedActions
              .map((act) => {
                const originalActIdx = item.actions.indexOf(act);
                return `
                <div class="bg-gray-900 border border-gray-700/80 rounded-lg p-2.5 flex flex-col gap-1.5 transition-all">
                  <div class="flex items-center justify-between text-xs">
                    <span class="font-bold text-amber-300 truncate">${act.action_name}</span>
                    <div class="flex items-center gap-1">
                      <span class="text-[10px] bg-amber-950/80 text-amber-300 font-mono px-1.5 py-0.5 rounded border border-amber-500/30">Karta ${act.card_value}+</span>
                      <span class="text-[10px] bg-gray-800 text-gray-300 font-mono px-1.5 py-0.5 rounded border border-gray-700">PA: ${act.action_cost}</span>
                    </div>
                  </div>
                  <div class="flex flex-col gap-1 text-[10px]">
                    ${this.formatRollDisplay("Traf", act.hit_roll)}
                    ${this.formatRollDisplay("Obr", act.damage_roll)}
                    ${this.formatRangeDisplay(act.range || act.range_str)}
                    ${this.formatTargetsDisplay(act.targets)}
                    ${this.formatTurnExecutionDisplay(act.turn_execution)}
                  </div>
                  ${act.description ? `<div class="text-[10px] text-gray-400 italic line-clamp-1">${act.description}</div>` : ""}
                  <button data-action="fight-weapon-select-action" data-slot-key="${slotKey}" data-act-index="${originalActIdx}" class="mt-1 w-full bg-slate-800 hover:bg-slate-700 text-amber-300 text-[11px] font-bold py-1 px-2 rounded border border-amber-500/30 transition-colors">
                    Wybierz ten wariant (Karta ${act.card_value}+)
                  </button>
                </div>
              `;
              })
              .join("");

            unraveledStackHtml = `
              <div class="mt-2.5 pt-2.5 border-t border-gray-700/80 flex flex-col gap-2">
                <div class="text-[10px] font-bold text-amber-400 uppercase tracking-wider">Niższe odblokowane warianty:</div>
                ${subCards}
              </div>
            `;
          }

          // Unravel toggle button text
          const unravelBtnHtml =
            lowerUnlockedActions.length > 0
              ? `
            <button data-action="fight-weapon-unravel" data-slot-key="${slotKey}" class="w-full mt-2 bg-gray-900 hover:bg-gray-800 text-amber-400/90 hover:text-amber-300 text-[11px] font-bold py-1 px-2 rounded border border-gray-700 flex items-center justify-center gap-1 transition-colors">
              <span>${isUnraveled ? "▲ Zwiń warianty" : `▼ Rozwiń niższe warianty (${lowerUnlockedActions.map((a) => a.card_value).join(", ")})`}</span>
            </button>
          `
              : "";

          slotContentHtml = `
            <div class="${cardBorder} rounded-xl p-3 mt-2 relative flex-1 flex flex-col ${
            isUsed ? "opacity-50 grayscale pointer-events-none" : "shadow-md"
          }">
              <div class="flex justify-between items-center text-white mb-2 pb-1.5 border-b border-gray-700">
                <div class="flex items-center gap-1.5 truncate">
                  <span class="text-sm font-extrabold tracking-wide text-amber-300 truncate">${primaryAction.action_name}</span>
                  <span class="text-[10px] font-mono bg-amber-950/80 text-amber-300 px-1.5 py-0.5 rounded border border-amber-500/40">Karta ${primaryAction.card_value}+</span>
                </div>
                <span class="text-xs font-bold bg-amber-950 text-amber-300 px-2 py-0.5 rounded border border-amber-500/40 shrink-0 ml-1">PA: ${primaryAction.action_cost}</span>
              </div>

              <!-- Stat Badges -->
              <div class="flex flex-col gap-1.5 mb-2">
                ${this.formatRollDisplay("Trafienie", primaryAction.hit_roll)}
                ${this.formatRollDisplay("Obrażenia", primaryAction.damage_roll)}
                ${this.formatRangeDisplay(primaryAction.range || primaryAction.range_str)}
                ${this.formatTargetsDisplay(primaryAction.targets)}
                ${this.formatTurnExecutionDisplay(primaryAction.turn_execution)}
              </div>

              ${descHtml ? `<div class="text-gray-300 text-xs leading-tight italic mb-2 font-normal">${descHtml}</div>` : ""}

              ${unravelBtnHtml}
              ${unraveledStackHtml}
              
              <div class="mt-auto pt-3">
                ${
                  isUsed
                    ? `
                  <div class="flex items-center justify-between gap-2 bg-gray-900 p-1.5 rounded border border-gray-700">
                    <span class="text-xs font-bold text-gray-400 uppercase tracking-wider">WYKORZYSTANE</span>
                    <button data-action="fight-weapon-undo" data-slot-key="${slotKey}" class="pointer-events-auto bg-amber-900/80 hover:bg-amber-800 text-amber-200 text-xs font-bold py-1 px-2 rounded border border-amber-500/50 transition-colors">
                      Cofnij
                    </button>
                  </div>
                `
                    : `
                  <button data-action="fight-weapon-use" data-slot-key="${slotKey}" data-cost="${primaryAction.action_cost}" class="w-full bg-rose-600 hover:bg-rose-500 text-white font-extrabold text-xs py-2 px-3 rounded-lg shadow transition-all active:scale-95 flex items-center justify-center gap-1.5">
                    Użyj Atak (${primaryAction.action_cost} PA)
                  </button>
                `
                }
                <span data-weapon-err="${slotKey}" class="hidden text-[10px] text-rose-400 font-semibold text-center mt-1"></span>
              </div>
            </div>
          `;
        } else {
          // Input value provided, but lower than minimum required card value
          const lowestReq = Math.min(...item.actions.map(a => parseInt(a.card_value || 0)));
          slotContentHtml = `
            <div class="text-xs text-rose-400 mt-2 font-semibold bg-rose-950/40 p-2.5 rounded-xl border border-rose-800/50">
              Wpisana karta (${numericVal}) jest za niska. Najniższy wariant wymaga karty ${lowestReq}+.
            </div>
          `;
        }
      } else if (hasInput) {
        slotContentHtml = `<div class="text-xs text-gray-400 mt-2 italic bg-gray-900/60 p-2.5 rounded-xl border border-gray-800">Brak zdefiniowanych kart akcji dla broni.</div>`;
      } else {
        // No input value yet for this slot
        slotContentHtml = `
          <div class="mt-2 p-3 bg-gray-900/40 rounded-xl border border-dashed border-gray-700/80 flex flex-col justify-center items-center text-center">
            <span class="text-xs text-gray-400 font-medium">Wpisz wartość zrzuconej karty, aby aktywować wariant ataku.</span>
          </div>
        `;
      }

      slotsHtml += `
        <div data-slot-card="${slotKey}" class="bg-gray-900/60 p-3 rounded-xl border border-gray-700/80 hover:border-amber-500/50 hover:bg-gray-900/80 transition-all flex flex-col min-w-0">
          <div class="flex items-center justify-between gap-2">
            <label class="text-xs text-amber-400 font-bold uppercase tracking-wider flex items-center gap-1">
              Slot ${slotIndex + 1}
            </label>
            <div class="flex items-center gap-1.5">
              <span class="text-[10px] text-gray-400 uppercase font-semibold">Karta:</span>
              <input type="number" min="0" data-weapon-input="${slotKey}" class="w-16 bg-gray-800 border border-amber-500/60 text-white text-xs font-bold text-center rounded px-2 py-1 focus:outline-none focus:ring-1 focus:ring-amber-400 placeholder-gray-500" value="${inputVal}" placeholder="np. 8" aria-label="Wartość karty dla slotu ${slotIndex + 1}">
            </div>
          </div>
          ${slotContentHtml}
        </div>
      `;
    }

    return `
      <div class="bg-gray-800 rounded-2xl border border-gray-700 shadow-lg overflow-hidden flex flex-col mb-2">
        <!-- Weapon Header Info -->
        <div class="p-4 bg-gray-900/50 border-b border-gray-700 flex flex-wrap lg:flex-nowrap gap-4 justify-between items-start">
          <div class="flex-1">
            <div class="flex items-center gap-3 mb-1">
              <h4 class="font-black text-xl text-white leading-tight flex items-center gap-2">
                [BROŃ] ${item.name}
                ${item.quantity > 1 ? `<span class="text-amber-300 text-sm">(x${item.quantity})</span>` : ""}
              </h4>
              ${locBadge}
            </div>
            <div class="text-[10px] font-bold uppercase tracking-wider text-amber-400/80 mb-1 flex items-center flex-wrap gap-2">
                <span>${item.item_type}</span> <span class="text-gray-500">&bull;</span> ${spaceText}
            </div>
            ${modsHtml}
            ${item.description ? `<p class="text-xs text-gray-300 italic mt-1.5 leading-snug">${item.description}</p>` : ""}
            ${propsHtml}
            ${cheatsheetHtml}
          </div>
        </div>

        <!-- Stamina Slots Grid -->
        <div class="p-4 bg-gray-950/40">
          <h5 class="text-xs font-bold text-amber-300 uppercase tracking-wider mb-3 flex items-center gap-2">
            Sloty Wytrwałości (${stamina})
          </h5>
          <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-3 items-stretch">
            ${slotsHtml}
          </div>
        </div>
      </div>
    `;
  }
}
