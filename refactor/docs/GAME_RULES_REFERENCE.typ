#set page(
  paper: "a4",
  margin: (x: 13mm, y: 12mm),
  footer: context [
    #set text(size: 7.5pt, fill: rgb("#64748b"))
    #line(length: 100%, stroke: 0.4pt + rgb("#cbd5e1"))
    #v(2pt)
    Giera Kajzera · Core Rules & Formulas Reference #h(1fr) Page #counter(page).display("1 / 1", both: true)
  ],
)

#set text(font: "Inter", size: 8.6pt, fill: rgb("#0f172a"), lang: "pl")
#set par(leading: 0.55em, spacing: 0.55em)
#show math.equation: set text(size: 8.8pt)

#let navy = rgb("#0f172a")
#let slate = rgb("#475569")
#let muted = rgb("#64748b")
#let border = rgb("#cbd5e1")
#let bg-soft = rgb("#f8fafc")
#let bg-head = rgb("#e2e8f0")
#let accent = rgb("#1d4ed8")
#let warn-bg = rgb("#fef3c7")
#let warn-bd = rgb("#d97706")
#let warn-tx = rgb("#92400e")
#let ok-bg = rgb("#dcfce7")
#let ok-bd = rgb("#16a34a")
#let ok-tx = rgb("#166534")

#let section(num, title) = {
  v(5pt)
  block(breakable: false, spacing: 3pt)[
    #grid(
      columns: (auto, 1fr),
      gutter: 6pt,
      align: horizon,
      box(
        fill: navy,
        inset: (x: 5pt, y: 2pt),
        radius: 2pt,
        text(size: 7.5pt, weight: "bold", fill: white)[#num],
      ),
      text(size: 10pt, weight: "bold", fill: navy)[#title],
    )
    #v(1.5pt)
    #line(length: 100%, stroke: 0.6pt + border)
  ]
}

#let flag(body) = box(
  fill: warn-bg,
  stroke: 0.5pt + warn-bd,
  inset: (x: 4pt, y: 1.5pt),
  radius: 2pt,
  text(size: 7.2pt, weight: "semibold", fill: warn-tx)[#body],
)

#let ok-tag(body) = box(
  fill: ok-bg,
  stroke: 0.5pt + ok-bd,
  inset: (x: 4pt, y: 1.5pt),
  radius: 2pt,
  text(size: 7.2pt, weight: "semibold", fill: ok-tx)[#body],
)

#let pill(body, fill-col: bg-soft, stroke-col: border) = box(
  fill: fill-col,
  stroke: 0.5pt + stroke-col,
  inset: (x: 5pt, y: 2.5pt),
  radius: 3pt,
  text(size: 7.8pt, weight: "medium")[#body],
)

#let card(title, accent-col: accent, body) = block(
  width: 100%,
  height: auto,
  fill: bg-soft,
  stroke: (left: 2.2pt + accent-col, rest: 0.5pt + border),
  inset: (x: 7pt, y: 5pt),
  radius: (right: 3pt),
  breakable: false,
)[
  #text(size: 8.2pt, weight: "bold", fill: accent-col)[#title]
  #v(2pt)
  #body
]

#set table(
  stroke: (x: none, y: 0.45pt + border),
  inset: (x: 5pt, y: 3.8pt),
  fill: (_, y) => if y == 0 { bg-head } else if calc.odd(y) { white } else { bg-soft },
)
#show table.cell.where(y: 0): set text(size: 7.8pt, weight: "bold", fill: navy)

// =========================================================================
// PAGE 1
// =========================================================================

#grid(
  columns: (1fr, auto),
  align: bottom,
  [
    #text(size: 15pt, weight: "bold", fill: navy)[Giera Kajzera — Rules & Formulas]
    #v(1pt)
    #text(size: 8pt, fill: muted)[Working spec for `refactor/game-core` · Armor reworked (§5–§6); remaining items marked amber]
  ],
  stack(
    dir: ltr,
    spacing: 4pt,
    ok-tag("Green = finalized"),
    flag("Amber = verify"),
  ),
)
#v(3pt)

#section("1", "Progression, Core Attributes & Modifier Pipeline")

#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  card("Stat Points & Core Attributes")[
    $ "unspent" = 3 + 2(L - 1) - ("STR"_b + "DEX"_b + "WIS"_b + "CHA"_b) $
    $ "total"_a = floor(("base"_a + "mod"_a + sum "ADD") times product "MULT" + 0.5) $
    #text(size: 7.4pt, fill: muted)[Additional core attr bonuses (`STR`, `DEX`, `WIS`, `CHA`) support two scopes: *WithDerivatives* (scales derived stats) or *AttributeOnly* (attribute only).] #ok-tag("Final")
  ],
  card("Derived Stat Resolution Order")[
    #v(2pt)
    #pill("Base Formula", fill-col: rgb("#eff6ff"), stroke-col: accent) #text(fill: muted)[→]
    #pill("+ Equipped") #text(fill: muted)[→]
    #pill("- Armor Pen") #text(fill: muted)[→]
    #pill("+ Status") #text(fill: muted)[→]
    #pill("+ Mana Buff") #text(fill: muted)[→]
    #pill("× MULT") #text(fill: muted)[→]
    #pill($floor(x + 0.5)$, fill-col: rgb("#f0fdf4"), stroke-col: rgb("#16a34a"))
    #v(3pt)
    #text(size: 7.4pt, fill: muted)[All `ADD` terms sum first (grouped by source), then each `MULT` multiplies sequentially, then round half-up.] #h(4pt) #ok-tag("Final: all stats rounded")
  ],
)

#section("2", "Derived Combat & Resource Stats")

#table(
  columns: (20%, 31%, 11%, 13%, 25%),
  align: (left, left, center, center, left),
  [Stat], [Base Formula], [Armor Pen], [Mana Buff], [Notes / Verify],
  [*Max Base HP*], [$10 + 2(L - 1) + 3 dot "STR"$], [—], [—], [$"cur" = max(0, "max" - "dmg"_"base")$],
  [*Defense* (`Obrona`)], [$10 + 0.8(L - 1) + 1.0 dot "DEX"$], [Yes], [`Obrona`], [],
  [*Max AP* (`Akcje`)], [$1 + 0.5(L - 1) + 0.5 dot "WIS"$], [Yes], [`Akcje`], [#flag("Dead code used 0.5·DEX")],
  [*Max Stamina*], [$1 + 0.25(L - 1) + 0.25 dot "CHA"$], [Yes], [`Wytrwałość`], [Drives Backpack cap],
  [*Movement* (`Ruch`)], [$30$], [Yes], [`Ruch`], [Flat base],
  [*Max Mana*], [$frac(2, 3)"WIS" + frac(1, 3)"CHA" + L$], [—], [—], [],
  [*Mana / Turn*], [$frac(1, 3)"STR" + frac(2, 3)"DEX"$], [—], [—], [#flag("Uses STR & DEX")],
)

#section("3", "Attribute Impact Matrix (What Drives What)")

#table(
  columns: (14%, 86%),
  align: (left, left),
  [Source], [Directly Scales],
  [*Level (`L`)*], [Unspent Points (`+2`), Max HP (`+2`), Defense (`+0.8`), Max AP (`+0.5`), Max Stamina (`+0.25`), Max Mana (`+1`)],
  [*STR* (`Siła`)], [Max HP (`×3`), Quick Capacity (`×2`), Mana/Turn (`×1/3`), Weapon `hit`/`dmg` formulas],
  [*DEX* (`Zwinność`)], [Defense (`×1`), Mana/Turn (`×2/3`), Weapon `hit`/`dmg` formulas],
  [*WIS* (`Wiedza`)], [Max AP (`×0.5`), Max Mana (`×2/3`)],
  [*CHA* (`Charyzma`)], [Max Stamina (`×0.25`), Max Mana (`×1/3`)],
  [*Max Stamina*], [Backpack Capacity (`×4`)],
)

#section("4", "Magic, Turn Lifecycle & Economy")

#grid(
  columns: (1.25fr, 1fr),
  gutter: 8pt,
  card("Mana Spending & Healing")[
    - *Turn budget:* $"cost" <= min("cur_mana", "mana_per_turn" - "spent_turn")$
    - *Stat buffs:* `1 mana = +1` to `Obrona`, `Akcje`, `Wytrwałość`, `Ruch`, `Redukcja obrażeń` (or tracker: `Przerzucenie kostki`, `Inne`)
    - *Healing (`Leczenie` / `heal_remaining_mana`):* $"heal" = 1 dot "mana_spent"$ (base HP only)
    - *Cancel buffs:* zeroes `mana_buffs` *without* refunding mana
  ],
  card("Turns, Day Reset & Economy")[
    - *Start Turn / Reset AP:* `AP ← max_ap`, `spent_turn ← 0`, `mana_buffs ← 0`, clear weapon `card_inputs`
    - *End Day:* `cur_mana ← max_mana`, `mana_buffs ← 0`
    - *Currency:* `Gold (G)`, `Silver (S)`, `Copper (C)` ≥ 0
    - *Payment check:* requires $G >= c_G and S >= c_S and C >= c_C$ #ok-tag("Final: exact coins, no auto-exchange")
  ],
)

#pagebreak()

// =========================================================================
// PAGE 2
// =========================================================================

#section("5", "Armor Tiers & Slots (CLOTHES Slot) — Reworked")

#table(
  columns: (15%, 7%, 8%, 9%, 9%, 10%, 9%, 9%, 24%),
  align: (left, right, right, right, right, right, right, center, left),
  [Armor Tier], [HP], [Red], [Def], [AP], [Stam], [Move], [Slots], [Full Suit @ 6 slots],
  [*Skórzana*], [+5], [0], [$0$], [$0$], [$0$], [$0$], [1], [30 HP · 0 Red · 30s repair],
  [*Półpłytowa*], [+5], [1], [$-0.5$], [$-0.25$], [$-0.125$], [$-1.0$], [1], [30 HP · 6 Red · 210s repair],
  [*Płytowa*], [+5], [3], [$-1.0$], [$-0.5$], [$-0.25$], [$-1.5$], [1], [30 HP · 18 Red · 570s repair],
  [*Stalowa*], [+5], [5], [$-2.0$], [$-1.0$], [$-0.5$], [$-2.0$], [1], [30 HP · 30 Red · 930s repair],
)

#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  card("Armor Slots & Pooled HP", accent-col: ok-bd)[
    - $"max_armor_slots" = 6 + sum "mods"$ #ok-tag("Modifiable, default 6")
    - Each worn armor fragment uses *1 slot* (mixable across tiers)
    - $"armor_max_hp" = 5 dot N$ (single shared armor HP pool)
    - $"total_hp" = "base_hp" + "armor_hp"$
  ],
  card("Penalties & Weight Rules", accent-col: ok-bd)[
    - Penalties (`Def`, `AP`, `Stam`, `Move`) are *flat per fragment* (no level scaling)
    - Worn armor keeps *100%* `redukcja` & penalties even at `0` armor HP
    - Armor in `CLOTHES` is excluded from normal inventory space
    - Non-armor in `CLOTHES`: max 1 item (new item kicks old to `BACKPACK`)
  ],
)

#section("6", "Mitigation, Damage & Whole-Armor Repair")

#block(
  width: 100%,
  fill: rgb("#eff6ff"),
  stroke: 0.6pt + accent,
  inset: (x: 8pt, y: 5pt),
  radius: 3pt,
)[
  $ R_"armor" = sum_(i in "worn") "red"_i #h(14pt) M = R_"armor" + "mana_buff"["Redukcja obrażeń"] #h(14pt) C_"full" = (1 + R_"armor") dot "armor_max_hp" $
  #v(1pt)
  #text(size: 7.5pt, fill: slate)[$M$ is computed *once* per physical hit (100% even at `0` armor HP). $C_"full"$ = silver to repair the entire armor.] #h(4pt) #ok-tag("Final")
]

#v(2pt)
#grid(
  columns: (1fr, 0.85fr, 1.35fr),
  gutter: 6pt,
  card("Physical Hit (D)", accent-col: rgb("#dc2626"))[
    1. $D_"eff" = max(0, D - M)$
    2. Subtract $D_"eff"$ from `armor_hp` (down to 0)
    3. Overflow subtracts from `base_hp`
  ],
  card("Magical Hit (D)", accent-col: rgb("#7c3aed"))[
    1. Ignores $M$ and `armor_hp`
    2. Subtracts $D$ directly from `base_hp`
  ],
  card("Repair Kit & Heal", accent-col: rgb("#16a34a"))[
    - *Whole-armor repair:* always repair full armor at $C_"full"$ silver
    - *Unified Repair Kit (`X` chosen on buy):*
      repairs `X` silver · cost $= 1.5X$ s · space $= 0.05 dot X_"rem"$ (shrinks as used)
    - *Heal (H):* restores `base_hp` only ($min(H, "dmg"_"base")$)
  ],
)

#section("7", "Weapon Action Cards & Roll Formulas")

#grid(
  columns: (1fr, 1.2fr),
  gutter: 8pt,
  card("Card Unlock & AP Cost")[
    - Unlock: $"drawn_card" >= "action.card_value"$
    - *Ultimate:* $"card_value" >= 10$
    - Cost: requires $"cur_ap" >= "cost"$, then $"cur_ap" <- "cur_ap" - "cost"$
  ],
  card("Roll Formula Evaluation")[
    - Format: `[NdM] + Σ(±c · stat)` (e.g. `d20+1/2dex`, `d8+1/2str`, `str+dex`)
    - Supported stats: `str`, `dex`, `wis`, `cha` (integers or fractions `a/b`)
    - Bonus sum rounded to nearest integer; `"zawsze"` / `"-"` bypasses calc
  ],
)

#section("8", "Inventory Capacities, Weight & AP Costs")

#table(
  columns: (18%, 35%, 27%, 10%, 10%),
  align: (left, left, left, center, center),
  [Slot], [Max Capacity], [Used Space], [Move AP], [Use AP],
  [*EQUIPPED* (Quick)], [$20 + 2 dot "STR" + sum "quick_space"$], [$sum ("space" dot "qty")$], [0], [0],
  [*BACKPACK*], [$10 + 4 dot "max_stamina" + max("backpack_space")$], [$sum ("space" dot "qty") + W_"coins"$], [2], [2],
  [*BACK*], [$20 + sum "back_space"$], [$sum ("space" dot "qty")$], [1], [1],
  [*QUIVER*], [$sum "quiver_space"$ (hidden if 0)], [$sum ("space" dot "qty")$], [0], [0],
  [*STASH / WAGON*], [$infinity$], [—], [0], [0],
)

#text(size: 7.9pt)[
  - *Coin weight (in `BACKPACK`):* $W_"coins" = 0.005 dot G + 0.004 dot S + 0.01 dot C$
  - *Containers:* only the *single best* equipped `backpack_space` item applies (mutually exclusive); `quick`/`back`/`quiver` stack. 1 unit of each active container is weight-exempt.
  - *Stacking & Consumables:* Weapons, Armor, and Shields (`"tarcza"`) never stack. Consuming decrements `current_uses` → `quantity` → deletes item. Healing consumables (`heal_health` / `dynamic_heal`) cost *0 AP* from any slot.
]

#section("9", "Deferred Items (To Resolve Later)")

#block(
  width: 100%,
  fill: warn-bg,
  stroke: 0.6pt + warn-bd,
  inset: (x: 8pt, y: 5pt),
  radius: 3pt,
)[
  #set text(size: 8pt, fill: warn-tx)
  #grid(
    columns: (1fr, 1fr),
    column-gutter: 10pt,
    row-gutter: 3pt,
    [☐ *Max AP:* `0.5·WIS` or `0.5·DEX`?],
    [☐ *Max Mana / Day:* `2·WIS + CHA` or `(2/3)WIS + (1/3)CHA + L`?],
    [☐ *Mana / Turn:* `1/3·STR + 2/3·DEX` or WIS/CHA?],
    [☐ *Mana Buff Rates:* Excel (`+0.5/+0.5/+5ft`) or flat `+1`?],
  )
]

#pagebreak()

// =========================================================================
// PAGE 3 — EXCEL vs CLIENT COMPARISON (DEFERRED OPEN ITEMS)
// =========================================================================

#section("10", "Ekwipunki.xlsx vs. client/ — Remaining Differences")

#text(size: 7.8pt, fill: ok-tx)[✓ *Finalized:* Armor rework (§5–§6) · Exact coins / no auto-exchange (§4) · Round all stats (§1).]
#v(2pt)

#table(
  columns: (21%, 43%, 36%),
  align: (left, left, left),
  [Mechanic], [`Ekwipunki.xlsx` (`Ekwipunek` sheet)], [Current `client/`],
  [*Max AP* (`Akcje`)], [$1 + 0.5(L - 1) + 0.5 dot bold("DEX")$ (`D15`)], [Used *`WIS`* instead of `DEX`],
  [*Max Mana / Day*], [$text("round")((frac(2,3)"WIS" + frac(1,3)"CHA") times 3) = bold(2"WIS" + "CHA")$], [Dropped `×3`, added $+ L$],
  [*Mana Buff Rates*], [`Akcje` +0.5 · `Wytrw` +0.5 · `Ruch` +5ft · `Obr`/`DR` +1], [Flat `1 mana = +1` for all buffs],
  [*Stamina Role*], [Drawn weapon cards (`1..4+`) + $times 4$ Backpack cap], [Only Backpack cap in engine],
)

#section("11", "Remaining Internal Ekwipunki.xlsx Contradictions")

#block(
  width: 100%,
  fill: bg-soft,
  stroke: (left: 2.2pt + warn-bd, rest: 0.5pt + border),
  inset: (x: 8pt, y: 6pt),
  radius: (right: 3pt),
)[
  #set text(size: 8.2pt)
  #grid(
    columns: (1fr,),
    row-gutter: 4pt,
    [☐ *Base vs Total stats:* `Ekwipunek` uses base `D8:D11` for HP/Def/AP/Stam, but total `E8:E11` for Mana & Quick cap. Use total everywhere?],
    [☐ *Backpacks:* `Ekwipunek` stacks `Plecak (+10)` + `Plecak podróżnika (+10)` = `+20`; `Różne` says `+10` vs `+20` (non-stacking).],
    [☐ *Healing consumables:* `Opatrunek` (`d4 + wis` in `Ekwipunek` vs `d4 per 10 HP + wis` in `Różne`); `Leki` (`50%` base max HP vs `max HP`).],
    [☐ *Weapon formulas (`Obl`):* includes `d6+1/2(dex+str)` (parentheses) and shield-break checks (`d20+12 < dmg`). Support in `game-core`?],
  )
]

