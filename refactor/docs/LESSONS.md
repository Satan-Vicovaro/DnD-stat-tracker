# Lessons Learned & Known Gotchas

Append a concise 3-line entry whenever you hit a non-obvious bug, Clay/Wasm quirk, or browser edge case.
Format: **Symptom** → **Root cause** → **Fix / Rule**.

---

## Clay & `clay-layout` (Rust)

* **`clay.id(s)` and `clay.id_index(s, 0)` collide and panic with `DuplicateId`**
  * *Root cause:* In `clay.h`, `Clay__HashString(label, 0, seed)` hashes index `0` identically to `clay.id(label)`.
  * *Fix / Rule:* Always start child/loop indices at `1 + i` (or distinct offsets) whenever the parent container uses `clay.id(s)`.

* **Elements with `backgroundColor.a == 0` emit no `RECTANGLE` render command**
  * *Root cause:* `clay.h` skips generating `CLAY_RENDER_COMMAND_TYPE_RECTANGLE` when `sharedConfig->backgroundColor.a <= 0`, dropping `data-testid` and hit-box geometry from `RenderSink`/DOM.
  * *Fix / Rule:* Use `Theme::hit_target` (`Color::rgba(0.0, 0.0, 0.0, 0.01)`) on interactive or `data-testid`-tagged transparent containers (`Checkbox`, `Toggle`, `Radio`, `Ghost` button, `Tooltip` host, table/accordion/select rows).

* **`Clay_SetPointerState` hit-testing respects enclosing clip rects and can fail on off-viewport controls**
  * *Root cause:* Pointer hit-testing checks `PointIsInsideRect(pos, clipItem->boundingBox)` inside scroll containers; controls scrolled below viewport clip boundaries cannot be clicked, and downward dropdowns near the bottom edge clip off-screen.
  * *Fix / Rule:* Flip `ui_select` menus upward when `trigger.y + trigger.height + est_menu_h > viewport_h`, and scroll scrollable containers into view in headless tests before clicking off-screen controls.

* **`percent!(var)` fails to compile with E0435 ("non-constant value in a constant")**
  * *Root cause:* `clay-layout 0.4`'s `percent!()` macro contains a `const` assertion.
  * *Fix / Rule:* Use `clay_layout::layout::Sizing::Percent(var)` for runtime percentages.

* **Lifetime error E0621 / variance error when passing `&mut ClayLayoutScope` to widget helpers**
  * *Root cause:* Mutable references to `ClayLayoutScope<'clay, 'render, _, _>` are invariant over `'clay`.
  * *Fix / Rule:* Declare widget signatures with `<'clay: 'a, 'a>(clay: &mut ClayLayoutScope<'clay, 'a, (), ()>, ...)`.

* **Borrow conflicts when opening `ui_scroll_area` over `&mut widgets.page_scroll` while closures borrow `widgets`**
  * *Root cause:* Passing `&mut widgets.page_scroll` locks the entire `WidgetStates` struct for the duration of the closure.
  * *Fix / Rule:* Because `ScrollState` is `Copy`, bind `let mut scroll = widgets.page_scroll;`, pass `&mut scroll`, and assign back immediately after `ui_scroll_area`.

* **Parallel `cargo test` fails or corrupts Clay state**
  * *Root cause:* Clay stores its active context in a global C pointer (`Clay__currentContext`).
  * *Fix / Rule:* Always run `cargo test --workspace -- --test-threads=1`.

## Browser & WebAssembly

* **Multi-line wrapped Clay text emits multiple `TEXT` commands with the same element ID**
  * *Root cause:* Clay splits wrapped lines into separate render commands carrying the parent text element's `id`, so keying DOM pool nodes by `text-${u32Id}` alone overwrites earlier lines.
  * *Fix / Rule:* Disambiguate DOM pool keys per frame with an occurrence counter (`seenKeys` -> `key`, `key-2`, `key-3`, ...).

* **Native `<input>` overlay vs. Clay rect `data-testid` strict-mode ambiguity**
  * *Root cause:* Rendering `data-testid` on both the underlying Clay rect and the focused overlay `<input>` causes strict selectors (`getByTestId(...)`) to match 2 nodes.
  * *Fix / Rule:* Track `nodeByTestId` per frame and temporarily remove `data-testid` from the overlapped Clay rect whenever `js_sync_text_overlay(active=1)` owns that `testId`.

* **Fast / synthetic Playwright `.click()` occasionally misses a click**
  * *Root cause:* `pointerdown` + `pointerup` can both fire before the next `requestAnimationFrame`, leaving `pointer.down == 0` when `update()` runs.
  * *Fix / Rule:* Latch `pointer.justPressed = 1` on `pointerdown`, pass `pointer.down || pointer.justPressed` to Wasm, and clear `justPressed` right after `update()`.

* **Negative `data-clay-id` values in DOM (e.g., `rect--854772928`)**
  * *Root cause:* Wasm passes `u32` IDs across the ABI as signed `i32` in JS.
  * *Fix / Rule:* Convert with `id >>> 0` in JS and prefer explicit `data-testid` via `ElementMeta`.

* **`#[cfg(target_arch = "wasm32")]` modules (like `wasm_bridge.rs`) are skipped by host `cargo clippy`**
  * *Root cause:* Host target `cargo clippy --workspace --all-targets` does not compile `wasm32`-gated modules.
  * *Fix / Rule:* `build.sh` runs `cargo clippy -p app-web --target wasm32-unknown-unknown -- -D warnings` alongside host Clippy so FFI code is always linted.

* **Registering `ElementMeta` on a scroll viewport (`ui_scroll_area`) without a background drops `data-testid`**
  * *Root cause:* Same Clay rule as transparent controls — `vp_decl` carrying `viewport_id` without `.background_color(...)` emits no `RECTANGLE` command, silently dropping `cfg.meta`.
  * *Fix / Rule:* Set `.background_color(t.hit_target)` on `vp_decl` whenever `cfg.meta.is_some()`.

* **Parent container `.border()` paints OVER child `.border()` (e.g., `TabStyle::Underline`)**
  * *Root cause:* Clay emits a parent's `BORDER` render command after all child commands, so a parent's bottom border gets a higher DOM `z-index` than an active child tab's 2px colored underline.
  * *Fix / Rule:* Render the tab bar baseline as a sibling 1px divider below the tab row instead of a `.border().bottom(...)` on the parent row.

* **Unclipped scrollbar track inside a `grow!()` `ui_scroll_area` drifts taller every frame when scrolled to bottom**
  * *Root cause:* Without `.clip(false, true, ...)` on `track_decl`, `spacer + thumb` fixed heights set `track_decl.minDimensions.height`; Clay's `CLAY__EPSILON = 0.01` sizing loop lets `outer_decl`/`viewport_h` grow by ~`0.01px` each frame (and prevents shrinking on viewport resize).
  * *Fix / Rule:* Set `.clip(false, true, Vector2::default())` on `track_decl` (zeroing its `minDimensions.height`) and `.floor()` `thumb_h` / `thumb_y`.

* **Rapid consecutive clicks in browser get swallowed by `down && !prev_down`**
  * *Root cause:* If a second `pointerdown`+`pointerup` arrives before an idle `down = 0` `rAF` frame runs, Wasm sees `isDown = 1` on back-to-back frames and computes `pressed = false`.
  * *Fix / Rule:* Pass an explicit `just_pressed` bit (`isDown | (pointer.justPressed ? 2 : 0)`) and latched `(pressX, pressY)` from `web/index.html` into `ShowcaseApp::update_frame`, and run an immediate settle render pass when actions are applied.

* **Text visibly shifts when clicking text inputs (`ui_text_input`, `ui_text_area`, editable `ui_stepper`)**
  * *Root cause:* Clay measures text height with `Theme::line_height_mult` (`1.3`), while `js_draw_text` rendered with `line-height: 1.15`, `#clay-overlay-input` had no `line-height`, and `ui_text_area` added `child_gap(t.space_2xs)` (`4px`) between Clay line nodes.
  * *Fix / Rule:* Keep `js_draw_text`, `#clay-overlay-input`, and `#clay-overlay-textarea` locked to `line-height: 1.3`, use `0` `child_gap` in `ui_text_area`, and match overlay `pad_x` to the unfocused Clay container padding.

* **`ui_select` inside `ui_modal` requires elevated z-index and child-consumption tracking**
  * *Root cause:* Default `Theme::select_menu_z` (`60`) is below `Theme::modal_z` (`120`), and clicking a floating option with `PointerCaptureMode::Capture` causes `clay.pointer_over(dialog_id)` to return `false`, which previously dismissed the modal.
  * *Fix / Rule:* `ui_select` now automatically switches to `Theme::modal_select_z` (`140`) when `ctx.in_overlay_layer` is true, scrolls via `SelectState::scroll` when taller than `Theme::select_max_h`, and sets `ctx.overlay_child_consumed = true` so `ui_modal` ignores backdrop/Escape dismissal while a child dropdown is open.

* **Centered tooltips (`TooltipPlacement::Below`/`Above`) on narrow left-edge tiles clip past `x = 0`**
  * *Root cause:* Attaching `CenterTop` to `CenterBottom` on a ~135px tile at `x = 36` places a 240px tooltip starting at `x < 0`.
  * *Fix / Rule:* Use `TooltipPlacement::BelowStart` or `TooltipPlacement::AboveStart` (`LeftTop`→`LeftBottom` / `LeftBottom`→`LeftTop`) on tiles near the left viewport edge.

* **Orphaned zombie DOM nodes when closing a modal with an open dropdown (or any 2-pass frame)**
  * *Root cause:* `ShowcaseApp::update_frame` calls `render_pass` twice (action pass + settle pass) inside a single `wasmExports.update()`. `js_clear()` in `web/index.html` reassigned `prevNodes = activeNodes` before `sweepUnusedNodes()` ran at end-of-frame, permanently leaking any DOM nodes removed during Pass 1 (such as an open `ui_select` menu).
  * *Fix / Rule:* Always call `sweepUnusedNodes()` at the start of `js_clear()` before swapping `prevNodes = activeNodes`.

* **`Clay Error: (type: DuplicateId)` when multiple expandable cards share a static child-button ID table**
  * *Root cause:* Inside `render_item_card`, custom-category move buttons used a per-category static ID (`CUSTOM_CAT_MV_IDS[cidx]`) rather than a per-(card, category) ID, and custom-category progress bars fell back to `"inv-bar-custom"`. Expanding 2+ cards simultaneously (or setting limits on 2+ custom categories) emitted duplicate Clay IDs in the same frame.
  * *Fix / Rule:* Any widget rendered inside a nested `(row, col)` loop must key its Clay ID on BOTH loop indices (e.g. `clay.id_index("inv-mvcat", (card_idx + 1) * 32 + (cat_idx + 1))`), and per-section `ui_progress_bar` widgets must use a dedicated per-slot ID table (`CUSTOM_CAT_BAR_IDS[ci]`).

* **Content inside a `ui_scroll_area` bleeds out top & bottom once a child `ui_text_area` scrolls above the viewport**
  * *Root cause:* Nesting a `.clip(...)` container (like `ui_text_area`) inside a scrollable `.clip(...)` container (`ui_scroll_area`) causes Clay to cull the child's `ScissorStart` when scrolled off-screen while still emitting `ScissorEnd`, prematurely popping the enclosing scroll viewport's clip off `clipStack` so all subsequent siblings render unclipped.
  * *Fix / Rule:* Never put `.clip(...)` on non-scroll leaf widgets like `ui_text_area` that can live inside a `ui_scroll_area`; cap unfocused textarea lines with `.take(rows)` instead.

* **All borders inside floating overlays (`ui_modal`, `ui_select`, `ui_tooltip_box`, `ui_toast_viewport`) disappear behind the modal backdrop**
  * *Root cause:* Upstream `clay-layout 0.4.0` (`clay.h`) omits `.zIndex = root->zIndex` when constructing `CLAY_RENDER_COMMAND_TYPE_BORDER` (and `betweenChildren` border rectangles), emitting them with `zIndex = 0` even inside `zIndex = 120` modals.
  * *Fix / Rule:* `emit_render_commands` in `ui-kit/src/context.rs` carries forward `current_z` from Clay's sorted floating root commands whenever `cmd.z_index == 0`, preserving the active floating layer `z_index` on all child borders.

* **`grow!()` container sizing fixed children from its own previous-frame `bounding_box(id).width` drifts wider every frame (e.g. `ui_budget_slider`)**
  * *Root cause:* Computing `fixed!(fill_w)` from `bounding_box(track_id).width` while `track_decl` also has `child_gap` (or unfloored fractional sums) makes children's minimum width `track_w + gap`, which expands the `grow!()` track every frame (+120px/sec at 60 FPS).
  * *Fix / Rule:* Guarantee `2*padding + sum(children) <= track_w` strictly (use `child_gap = 0`, `.floor()` segment widths, and `fixed!()` on all inner segments), and add a multi-frame (10+ frame) headless width-stability test at boundary values (`0.0`, `0.5`, `1.0`).
