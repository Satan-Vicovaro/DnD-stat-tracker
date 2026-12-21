# Cross-Agent Handoff & Issue Board

Track active tasks, cross-crate blockers, and newly discovered issues here.
Tag every item with its owning crate: `[game-core]`, `[ui-kit]`, `[app-web]`, or `[web]`.

---

## Active Queue

* [ ] `[game-core]` Step 2: Reworked armor slots/tiers/penalties, pooled armor HP, mitigation, damage flow, whole-armor repair & shrinking repair kit (`ADR-007`).
* [ ] `[game-core]` Step 3+: Inventory & capacities, magic & status effects, combat cards/formulas, `WsMessage` sync + undo/redo.
* [ ] `[app-web]` Wire future tabs (Armor/Combat, Inventory, Magic) as each `game-core` step lands.
* [ ] `[web]` Optionally add automated Playwright script/CI wrapper once `@playwright/test` is needed outside manual/browser verification.

## Open Cross-Crate Issues

*(None currently — log bugs discovered in another crate here with reproduction details.)*

## Recently Completed

* [x] `[game-core]` + `[ui-kit]` + `[app-web]` + `[app-cli]` Rebuilt **`Postać`** to match `client/`'s exact 3-column layout ([character_screen.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/app-web/src/character_screen.rs), [lib.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/app-web/src/lib.rs)): Col 1 Character Card (name, level stepper, 2×2+1 derived stats with hover breakdown popovers using `TooltipPlacement::BelowStart`/`Below`, and 4 tinted core attribute rows with single `- / +` steppers + hover popovers), Col 2 stacked `ZBROJA` (`0 / max_armor_slots`) + `MAGIA` (`Max Mana`, `Mana na turę`, mana bar), and Col 3 `STATUSY` + compact modal editor using expandable scrollable `ui_select` dropdowns (`se-mod-stat-select`, `se-mod-op-select`, `se-mod-scope-select`) layered above modals (`Theme::modal_select_z: 140`, `UiContext::overlay_child_consumed`). Added `StatusEffect` / `StatusEffectProvider` in [status.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/game-core/src/status.rs) & [engine.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/game-core/src/engine.rs) so statuses can modify **ANY** stat (core with `+ Pochodne` / `Tylko atrybut`, derived stats, capacities, `Add`/`Mult`, and arbitrary `StatKey::Custom`). Verified with 47/47 workspace tests + live browser visual QA.

* [x] `[game-core]` + `[app-cli]` Added `GameEngine` / `GameCommand` / `DomainEvent` / `GameError` + `serde` derives in [engine.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/game-core/src/engine.rs) and created `crates/app-cli` supporting Mode 1 (interactive REPL), Mode 2 (script/batch/`-c` with `assert` checks), and Mode 3 (`--json` NDJSON headless stream), with 5 integration tests in [cli_modes.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/app-cli/tests/cli_modes.rs) (`ADR-008`).
* [x] `[game-core]` Step 1 (Character Stats): implemented `Ruleset`/`ProgressionRules`/`StatScalingRule`, `Character`/`CoreStat`/`CoreAttributes`/`AttributeBonus`, `StatKey`/`BonusScope` (`WithDerivatives` vs `AttributeOnly`)/`Modifier`/`ModifierProvider`/`StatCalculator`/`round_stat` (mathematical half-up integer rounding + cycle-safe derived-from-derived resolution), and 17 readable specification tests in [character_stats.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/game-core/tests/character_stats.rs); documented working rules in [GAME_RULES_REFERENCE.pdf](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/docs/GAME_RULES_REFERENCE.pdf) (`ADR-006`, `ADR-007`).

* [x] `[ui-kit]` + `[web]` Added tactile draggable knob (`slider_knob_w`/`slider_knob_h`) with vertical grip indicator over a slim `slider_track_h` groove to `ui_slider`, plus `cursor: pointer` for `role="slider"` and knob geometry/clamping assertions in `slider_drag_clamps_value`.
* [x] `[ui-kit]` + `[web]` Fixed focus text-shift on `ui_text_input`, `ui_text_area`, and editable `ui_stepper` by unifying `line-height: 1.3` across `js_draw_text` and native `<input>`/`<textarea>` overlays, removing extra `child_gap` in `ui_text_area`, and aligning stepper overlay `pad_x` (`space_xs`); added headless alignment regression test (`19/19` passing).
* [x] `[ui-kit]` + `[app-web]` + `[web]` Fixed `TabStyle::Underline` (`Przegląd / Szczegóły / Historia`) z-order occlusion, active background contrast, and missing badge rendering; wired live `gal-utab-panel` & `gal-p-tabs` table filtering in [gallery.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/app-web/src/gallery.rs); fixed `ui_scroll_area` infinite bottom-scroll height drift (`.clip(false, true, ...)` on scrollbar track + floored thumb metrics), thumb cursor passthrough, fast diagonal press-coordinate latching, and consecutive-click `just_pressed` bit + zero-frame-lag action re-render; added 5 headless & gallery tests for underline tabs and manual scrollbar interaction.
* [x] `[app-web]` Stripped the bloated 6-tab fake RPG reimplementation (~6,750 lines removed) and replaced it with a lean single-page `ui-kit` Widget Gallery ([lib.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/app-web/src/lib.rs) + [gallery.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/app-web/src/gallery.rs)); `web/app.wasm` shrank from 528 KB to 276 KB.
* [x] `[ui-kit]` + `[web]` Post-feature refactor: added `ui-kit` layout/typography primitives & internal `primitives.rs`, moved hardcoded colors/dimensions into `Theme`/named constants, derived circular/pill radii from diameters, fixed `ui_toast_viewport` `×` & `ui_scroll_area` `ElementMeta`/`hit_target` compliance, added `// SAFETY:` comments in `wasm_bridge.rs`, deduplicated `web/index.html`, and added `wasm32` Clippy + strict `envImports` checks to `build.sh`.
* [x] `[ui-kit]` + `[web]` Implemented `ui_text_input`, `ui_text_area`, and editable `ui_stepper` with native `<input>` / `<textarea>` overlay protocol (`js_sync_text_overlay` + UTF-8 `wasm_on_text_input`).
* [x] `[ui-kit]` Implemented full `ui-kit` component suite with 9 passing headless tests.
* [x] `[app-web]` Restructured `refactor/` into the 3-crate Cargo workspace (`crates/game-core`, `crates/ui-kit`, `crates/app-web`, `web/`) with `#![forbid(unsafe_code)]` on `game-core` and `ui-kit`.
