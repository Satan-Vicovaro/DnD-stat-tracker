export class ShopComponent {
  constructor(containerId) {
    this.containerId = containerId;
    this.shopData = {};
    this.activeTab = "Wszystkie";
    this.searchQuery = "";
  }

  async init() {
    const response = await fetch("/components/shop.html");
    const html = await response.text();
    document.getElementById(this.containerId).innerHTML = html;

    // Fetch shop data
    this.shopData = await eel.get_shop_items()();

    // Bind search input handlers
    this.bindSearchInput();

    // Default to 'Wszystkie' or first category
    this.activeTab = "Wszystkie";

    this.render();
  }

  bindSearchInput() {
    const searchInput = document.getElementById("shop-search-input");
    const clearBtn = document.getElementById("shop-search-clear");
    if (!searchInput) return;

    searchInput.addEventListener("input", (e) => {
      this.searchQuery = e.target.value;
      clearBtn.classList.toggle("hidden", !this.searchQuery);
      this.render();
    });

    clearBtn.addEventListener("click", () => {
      this.searchQuery = "";
      searchInput.value = "";
      clearBtn.classList.add("hidden");
      this.render();
    });
  }

  getItemsForCategory(cat) {
    if (cat === "Wszystkie") {
      let allItems = [];
      for (const [categoryName, items] of Object.entries(this.shopData)) {
        if (Array.isArray(items)) {
          items.forEach((item) => {
            allItems.push({ ...item, _category: categoryName });
          });
        }
      }
      return allItems;
    }
    const categoryItems = this.shopData[cat] || [];
    return categoryItems.map((item) => ({ ...item, _category: cat }));
  }

  normalizeText(str) {
    if (str === null || str === undefined) return "";
    return String(str)
      .toLowerCase()
      .replace(/ł/g, "l")
      .replace(/Ł/g, "l")
      .normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "");
  }

  matchesSearch(item, query) {
    if (!query) return true;
    const cleanQuery = this.normalizeText(query);

    const checkText = (val) => {
      if (val === null || val === undefined) return false;
      return this.normalizeText(val).includes(cleanQuery);
    };

    if (checkText(item.name)) return true;
    if (checkText(item.weapon_name)) return true;
    if (checkText(item.item_name)) return true;
    if (checkText(item.description)) return true;
    if (checkText(item.zbroja)) return true;
    if (checkText(item.tarcza)) return true;
    if (checkText(item._category)) return true;

    if (item.actions && Array.isArray(item.actions)) {
      for (const act of item.actions) {
        if (checkText(act.action_name)) return true;
        if (checkText(act.description)) return true;
      }
    }

    for (const [key, value] of Object.entries(item)) {
      if (key.startsWith("_")) continue;
      if (checkText(key)) return true;
      if (typeof value === "string" || typeof value === "number") {
        if (checkText(value)) return true;
      } else if (Array.isArray(value)) {
        for (const elem of value) {
          if (typeof elem === "string" || typeof elem === "number") {
            if (checkText(elem)) return true;
          } else if (typeof elem === "object" && elem !== null) {
            for (const subVal of Object.values(elem)) {
              if (checkText(subVal)) return true;
            }
          }
        }
      } else if (typeof value === "object" && value !== null) {
        for (const subVal of Object.values(value)) {
          if (checkText(subVal)) return true;
        }
      }
    }

    return false;
  }

  escapeHtml(str) {
    if (!str) return "";
    return String(str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  render() {
    this.renderTabs();
    this.renderItems();
  }

  renderTabs() {
    const tabsContainer = document.getElementById("shop-tabs");
    if (!tabsContainer) return;

    const rawCategories = Object.keys(this.shopData);
    const categories = ["Wszystkie", ...rawCategories];

    tabsContainer.innerHTML = categories
      .map((cat) => {
        const isActive = cat === this.activeTab;
        const items = this.getItemsForCategory(cat);
        const matchCount = this.searchQuery
          ? items.filter((item) => this.matchesSearch(item, this.searchQuery)).length
          : items.length;

        const baseClasses =
          "px-4 py-2 rounded-md font-semibold transition-colors duration-200 cursor-pointer whitespace-nowrap border flex items-center gap-2";
        const activeClasses = isActive
          ? "bg-indigo-600 border-indigo-500 text-white"
          : "bg-gray-700 border-gray-600 text-gray-300 hover:bg-gray-600 hover:text-white";

        let badgeHtml = "";
        if (this.searchQuery) {
          const badgeColor = isActive
            ? "bg-indigo-900 text-indigo-200 border-indigo-400"
            : matchCount > 0
            ? "bg-slate-900 text-amber-400 border-slate-600"
            : "bg-slate-900 text-slate-500 border-slate-700 opacity-60";
          badgeHtml = `<span class="px-2 py-0.5 text-xs font-bold rounded-full border ${badgeColor}">${matchCount}</span>`;
        }

        return `<button class="${baseClasses} ${activeClasses}" data-tab="${cat}">
                <span>${cat}</span>${badgeHtml}
              </button>`;
      })
      .join("");

    // Bind tab clicks
    tabsContainer.querySelectorAll("button").forEach((btn) => {
      btn.addEventListener("click", (e) => {
        this.activeTab = e.currentTarget.getAttribute("data-tab");
        this.render();
      });
    });
  }

  renderItems() {
    const grid = document.getElementById("shop-items-grid");
    if (!grid) return;

    const items = this.getItemsForCategory(this.activeTab);
    const filteredItems = items.filter((item) =>
      this.matchesSearch(item, this.searchQuery)
    );

    if (filteredItems.length === 0) {
      grid.innerHTML = `
        <div class="text-center py-12 bg-slate-950/60 rounded-xl border border-slate-800 p-6 flex flex-col items-center">
          <svg class="w-12 h-12 text-slate-500 mb-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"/>
          </svg>
          <p class="text-slate-300 font-bold text-lg mb-1">Brak przedmiotów spełniających kryteria</p>
          <p class="text-slate-400 text-sm mb-4">Nie znaleziono wyników dla "${this.escapeHtml(this.searchQuery)}" w kategorii "${this.escapeHtml(this.activeTab)}".</p>
          <button id="clear-search-empty-btn" class="px-4 py-2 bg-amber-600 hover:bg-amber-500 text-white font-bold rounded-lg text-sm transition-colors shadow-md flex items-center gap-2 cursor-pointer">
            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/></svg>
            Wyczyść wyszukiwanie
          </button>
        </div>
      `;

      const clearBtn = document.getElementById("clear-search-empty-btn");
      if (clearBtn) {
        clearBtn.addEventListener("click", () => {
          this.searchQuery = "";
          const searchInput = document.getElementById("shop-search-input");
          if (searchInput) searchInput.value = "";
          const clearIconBtn = document.getElementById("shop-search-clear");
          if (clearIconBtn) clearIconBtn.classList.add("hidden");
          this.render();
        });
      }
      return;
    }

    grid.innerHTML = filteredItems
      .map((item, index) => {
        // 'name' is guaranteed by backend normalisation in get_shop_data()
        const name = item.name || "Nieznany Przedmiot";
        let cost = "?";
        if (item.cost_silver !== undefined && item.cost_silver !== null)
          cost = item.cost_silver;
        else if (
          item.quantity_or_cost !== undefined &&
          item.quantity_or_cost !== null
        )
          cost = item.quantity_or_cost;

        let detailsHtml = "";

        // If it has actions (Weapon)
        if (item.actions && item.actions.length > 0) {
          detailsHtml += `
          <div class="w-full">
            <h4 class="text-sm font-bold text-indigo-400 mb-3 uppercase tracking-wider">Akcje (${item.actions.length})</h4>
            <div class="flex flex-wrap gap-3">
              ${item.actions
                .map((act) => {
                  let descHtml = "";
                  if (act.description) {
                    const parts = act.description
                      .split("||")
                      .map((s) => s.trim())
                      .filter((s) => s.length > 0);
                    if (parts.length === 1) {
                      descHtml = parts[0];
                    } else {
                      descHtml = `<ul class="list-disc list-outside space-y-1 ml-5">${parts.map((p) => `<li>${p}</li>`).join("")}</ul>`;
                    }
                  }

                  return `
                <div class="bg-gradient-to-b from-slate-900 via-slate-950 to-black rounded-xl p-4 border border-amber-500/30 hover:border-amber-400/60 flex-1 min-w-[280px] max-w-sm shadow-xl shadow-black/70 transition-all duration-200">
                  <div class="flex justify-between items-center mb-3 pb-2 border-b border-amber-500/20">
                    <span class="text-lg font-extrabold tracking-wide text-amber-300">${act.action_name}</span>
                    <span class="text-emerald-300 font-extrabold text-sm bg-emerald-950/90 px-2.5 py-1 rounded-full border border-emerald-500/50 shadow-sm">PA: ${act.action_cost}</span>
                  </div>
                  <div class="flex flex-wrap gap-2 mb-3">
                    <span class="bg-slate-950/90 px-2.5 py-1 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-indigo-400 uppercase text-[10px] font-extrabold mr-1.5">Odp:</span> <span class="font-black text-indigo-200 text-sm">${act.card_value !== undefined ? act.card_value : "&nbsp;"}</span></span>
                    <span class="bg-slate-950/90 px-2.5 py-1 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-purple-400 uppercase text-[10px] font-extrabold mr-1.5">Zas:</span> <span class="font-black text-purple-200 text-sm">${act.range || act.range_str || "-"}</span></span>
                    <span class="bg-slate-950/90 px-2.5 py-1 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-amber-400 uppercase text-[10px] font-extrabold mr-1.5">Traf:</span> <span class="font-black text-amber-300 text-sm">${act.hit_roll || "-"}</span></span>
                    <span class="bg-slate-950/90 px-2.5 py-1 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-rose-400 uppercase text-[10px] font-extrabold mr-1.5">Obr:</span> <span class="font-black text-rose-300 text-sm">${act.damage_roll || "-"}</span></span>
                    ${act.targets ? `<span class="bg-slate-950/90 px-2.5 py-1 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-sky-400 uppercase text-[10px] font-extrabold mr-1.5">Cel:</span> <span class="font-black text-sky-200 text-sm">${act.targets}</span></span>` : ''}
                    ${act.turn_execution ? `<span class="bg-slate-950/90 px-2.5 py-1 rounded-md border border-slate-700/80 flex items-center shadow-sm"><span class="text-teal-400 uppercase text-[10px] font-extrabold mr-1.5">Tura:</span> <span class="font-black text-teal-200 text-sm">${act.turn_execution}</span></span>` : ''}
                  </div>
                  <div class="text-slate-200 italic text-sm leading-relaxed border-t border-slate-800/80 pt-3 mt-1 font-medium">${descHtml}</div>
                </div>
                `;
                })
                .join("")}
            </div>
          </div>
        `;
        }

        // Handle generic properties for other items (armor, shields, misc)
        let otherProps = [];
        const excludeKeys = [
          "weapon_name",
          "name",
          "item_name",
          "tarcza",
          "zbroja",
          "cost_silver",
          "quantity_or_cost",
          "actions",
          "_category",
        ];

        for (const [key, value] of Object.entries(item)) {
          if (!excludeKeys.includes(key) && value) {
            if (Array.isArray(value)) {
              if (value.length > 0) {
                const formattedArray = value
                  .map((v) => {
                    if (typeof v === "object" && v !== null) {
                      if (v.stat_name !== undefined && v.value !== undefined) {
                        return `${v.stat_name}: ${v.value > 0 ? "+" + v.value : v.value}`;
                      }
                      return Object.entries(v)
                        .map(([k, val]) => `${k}: ${val}`)
                        .join(", ");
                    }
                    return v;
                  })
                  .join(" || ");

                const formattedKey = key
                  .replace(/_/g, " ")
                  .replace(/\b\w/g, (l) => l.toUpperCase());
                otherProps.push({ k: formattedKey, v: formattedArray });
              }
            } else if (typeof value === "object") {
              // Nested object like effects
              for (const [subKey, subValue] of Object.entries(value)) {
                let finalVal = subValue;
                if (typeof subValue === "object" && subValue !== null) {
                  finalVal = JSON.stringify(subValue);
                }
                const formattedSubKey = subKey
                  .replace(/_/g, " ")
                  .replace(/\b\w/g, (l) => l.toUpperCase());
                otherProps.push({ k: formattedSubKey, v: finalVal });
              }
            } else {
              // Pretty format key
              const formattedKey = key
                .replace(/_/g, " ")
                .replace(/\b\w/g, (l) => l.toUpperCase());
              otherProps.push({ k: formattedKey, v: value });
            }
          }
        }

        if (otherProps.length > 0) {
          detailsHtml += `
          <div class="${item.actions && item.actions.length > 0 ? "mt-6" : ""} w-full">
            <h4 class="text-sm font-bold text-amber-400 mb-3 uppercase tracking-wider">Właściwości</h4>
            <div class="flex flex-wrap gap-3 w-full">
              ${otherProps
                .map((prop) => {
                  let valHtml = prop.v;
                  if (typeof prop.v === "string" && prop.v.includes("||")) {
                    const parts = prop.v
                      .split("||")
                      .map((s) => s.trim())
                      .filter((s) => s.length > 0);
                    valHtml = `<ul class="list-disc list-outside ml-5 block w-full mt-1 font-medium">${parts.map((p) => `<li>${p}</li>`).join("")}</ul>`;
                  }

                  return `
                <div class="bg-slate-950/80 px-4 py-3 rounded-lg border border-slate-700/70 flex flex-col items-start shadow-md w-full">
                  <span class="text-slate-400 text-xs font-extrabold uppercase tracking-wide mb-1">${prop.k}:</span>
                  <span class="font-bold text-slate-100 text-sm md:text-base w-full">${valHtml}</span>
                </div>
                `;
                })
                .join("")}
            </div>
          </div>
        `;
        }

        return `
        <details class="bg-slate-900/90 rounded-xl shadow-lg hover:shadow-xl transition-all duration-300 border border-slate-700/80 hover:border-amber-500/60 group/item">
          
          <summary class="p-4 flex justify-between items-center cursor-pointer select-none list-none outline-none">
            <!-- Left side: Name -->
            <div class="flex items-center gap-3">
              <div class="bg-slate-800 p-1.5 rounded-full group-hover/item:bg-amber-600 transition-colors">
                <svg class="w-5 h-5 text-slate-300 group-hover/item:text-white group-open/item:rotate-90 transition-transform" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M9 5l7 7-7 7"></path></svg>
              </div>
              <h3 class="text-2xl font-extrabold text-white leading-tight group-hover/item:text-amber-300 transition-colors">${name}</h3>
            </div>
            
            <!-- Right side: Cost -->
            <div class="bg-amber-500/15 text-amber-300 font-extrabold px-4 py-1.5 rounded-lg border border-amber-500/30 whitespace-nowrap flex items-center shadow-sm text-lg">
              <svg class="w-5 h-5 mr-2" fill="currentColor" viewBox="0 0 20 20"><path d="M10 2a8 8 0 100 16 8 8 0 000-16zm0 14a6 6 0 110-12 6 6 0 010 12z"/><path d="M10 6a4 4 0 100 8 4 4 0 000-8z"/></svg>
              ${cost} Ag
            </div>
          </summary>
          
          <!-- Expanded Content -->
          <div class="p-5 border-t border-slate-800 bg-slate-950/60 rounded-b-xl">
            <div class="flex flex-col md:flex-row justify-between items-start gap-6">
              <div class="flex-1 w-full flex flex-col">
                ${detailsHtml}
              </div>
              
              <!-- Right Button -->
              <div class="w-full md:w-auto flex-shrink-0 flex items-stretch md:self-end mt-4 md:mt-0">
                <button data-buy-index="${index}" class="w-full md:w-32 bg-emerald-700 hover:bg-emerald-600 text-white font-extrabold text-lg py-3 px-6 rounded-lg shadow-md transition-colors border border-emerald-500/50 whitespace-nowrap flex items-center justify-center cursor-pointer">
                  Kup
                </button>
              </div>
            </div>
          </div>
        </details>
      `;
      })
      .join("");

    // Bind Buy Buttons
    grid.querySelectorAll("button[data-buy-index]").forEach((btn) => {
      btn.addEventListener("click", (e) => {
        e.preventDefault();
        const itemIndex = parseInt(
          e.currentTarget.getAttribute("data-buy-index"),
        );
        const itemData = filteredItems[itemIndex];
        if (!itemData) return;

        const cat = itemData._category || this.activeTab;

        // Prepare data for backend format
        const purchaseData = {
          // 'name' is guaranteed by backend normalisation in get_shop_data()
          name: itemData.name || "Przedmiot",
          description: itemData.description || "Ze sklepu.",
          space_taken: itemData.space_taken || 0.0,
          cost_silver: itemData.cost_silver,
          item_type:
            itemData.item_type || (
              cat === "Broń biała" || cat === "Broń zasięgowa" || cat === "Tarcze"
                ? "Weapon"
                : cat === "Zbroje"
                  ? "Armor"
                  : "Misc"
            ),
          subtype:
            itemData.subtype || (
              cat === "Broń biała" ? "Melee" :
              cat === "Broń zasięgowa" ? "Ranged" :
              cat === "Tarcze" ? "Shield" :
              cat === "Zbroje" ? "Armor" :
              cat === "Amunicja" ? "Ammo" : "Misc"
            ),
          actions: itemData.actions || [],
          consumable_effects: itemData.consumable_effects || {},
          max_uses: itemData.max_uses ?? 1,
          current_uses: itemData.current_uses ?? 1,
          action_cost: itemData.action_cost || "",
          modifiers: itemData.modifiers || [],
          properties: itemData.properties || {},
        };

        if (window.paymentModal) {
          window.paymentModal.open(purchaseData, async (data, payment, quantity) => {
            const result = await eel.add_item_to_inventory(data, payment, quantity)();
            document.dispatchEvent(
              new CustomEvent("characterUpdated", { detail: result }),
            );
          });
        }
      });
    });
  }
}
