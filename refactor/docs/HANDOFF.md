# Cross-Agent Handoff & Issue Board

Track active tasks, cross-crate blockers, and newly discovered issues here.
Tag every item with its owning crate: `[game-core]`, `[ui-kit]`, `[app-web]`, or `[web]`.

---

## Active Queue

* [ ] `[game-core]` Define initial `GameState`, `GameCommand`, `ServerEvent`, and `WsMessage` types from `../client/models.py` & `../client/engine.py`.
* [ ] `[app-web]` Build real screens wired to `game-core` once `game-core` models and commands are ready.
* [ ] `[web]` Optionally add automated Playwright script/CI wrapper once `@playwright/test` is needed outside manual/browser verification.

## Open Cross-Crate Issues

* [ ] `[ui-kit]` `ui_slider` (`crates/ui-kit/src/controls.rs`) clears `state.dragging` only on `!interactive`, not on `!ctx.input.down` (unlike unused `update_slider_drag`), leaving `dragging = true` after pointer release.

## Recently Completed

* [x] `[app-web]` Stripped the bloated 6-tab fake RPG reimplementation (~6,750 lines removed) and replaced it with a lean single-page `ui-kit` Widget Gallery ([lib.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/app-web/src/lib.rs) + [gallery.rs](file:///home/lukasz/VibeCoding/giera_kajzera/refactor/crates/app-web/src/gallery.rs)); `web/app.wasm` shrank from 528 KB to 276 KB.
* [x] `[ui-kit]` + `[web]` Post-feature refactor: added `ui-kit` layout/typography primitives & internal `primitives.rs`, moved hardcoded colors/dimensions into `Theme`/named constants, derived circular/pill radii from diameters, fixed `ui_toast_viewport` `×` & `ui_scroll_area` `ElementMeta`/`hit_target` compliance, added `// SAFETY:` comments in `wasm_bridge.rs`, deduplicated `web/index.html`, and added `wasm32` Clippy + strict `envImports` checks to `build.sh`.
* [x] `[ui-kit]` + `[web]` Implemented `ui_text_input`, `ui_text_area`, and editable `ui_stepper` with native `<input>` / `<textarea>` overlay protocol (`js_sync_text_overlay` + UTF-8 `wasm_on_text_input`).
* [x] `[ui-kit]` Implemented full `ui-kit` component suite with 9 passing headless tests.
* [x] `[app-web]` Restructured `refactor/` into the 3-crate Cargo workspace (`crates/game-core`, `crates/ui-kit`, `crates/app-web`, `web/`) with `#![forbid(unsafe_code)]` on `game-core` and `ui-kit`.
