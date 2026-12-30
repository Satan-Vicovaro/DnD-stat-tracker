# Architecture & Contract Decisions (ADRs)

Why key choices were made and what cross-crate contracts look like. (Rules live in `AGENTS.md`; gotchas live in `LESSONS.md`.)

---

## ADR-001: 3-Crate Workspace (`game-core`, `ui-kit`, `app-web`)
* **Date:** 2026-11-28
* **Why:** Lets parallel agents work in isolated crates without merge collisions, keeps domain rules fast to test without UI, and prevents RPG logic from leaking into reusable widgets.

## ADR-002: HTML DOM Renderer + Native `<input>` Overlay
* **Date:** 2026-11-28
* **Why:** Pooled `<div>`s via `RenderSink` give crisp Polish fonts, native Playwright `data-testid` selectors, and lowest agent bug risk; overlaying a real `<input>`/`<textarea>` on focus gives native Polish IME, selection, and clipboard while keeping `ui-kit` renderer-agnostic.

## ADR-003: Client-Side Game Logic + Command/Event WebSocket Protocol
* **Date:** 2026-11-28
* **Why:** Keeps `game-core` 100% deterministic and unit-testable without real sockets, gives instant local UI feedback, and cleanly decouples WebSocket transport from game rules.

## ADR-004: 3-Layer Testing Pyramid
* **Date:** 2026-11-28
* **Why:** Immediate-mode Clay guarantees UI matches state every frame, so heavy coverage lives in millisecond Rust unit + headless Clay tests, while Playwright stays minimal (Widget Gallery smoke tests + browser-specific edge-case regressions).

## ADR-005: Three-Phase Frame Split, Scoped `UiContext`, and Extended `RenderSink` ABI
* **Date:** 2026-11-28
* **Why:** Splitting each frame into Phase 1 (ticks, wheel routing, pre-formatted `FrameStrings`), Phase 2 (`ClayLayoutScope` borrowing `&DemoModel`/`&FrameStrings` immutably and queueing `Vec<AppAction>`), and Phase 3 (post-`end()` bounding-box overlay resolution, scroll container metric sync, and action application) avoids `'render` lifetime conflicts while keeping all widgets pure immediate-mode functions. Extending `RenderSink` with `draw_border`, `push_clip`/`pop_clip`, and `sync_text_overlay` lets `ui-kit` drive native DOM clipping and IME overlays without leaking browser APIs into `ui-kit`.

## ADR-006: Clean-Slate `game-core` Rewrite (No Legacy Compatibility)
* **Date:** 2026-11-29
* **Why:** `refactor/` is a clean rewrite with rule fixes and new extensions rather than a drop-in clone of legacy `../client/`. `game-core` will NOT carry backwards-compatibility shims for legacy `client/` save schemas, broken formulas, or legacy config formats.

## ADR-007: Reworked Armor, Exact-Coin Economy, and Universal Rounding
* **Date:** 2026-12-21
* **Why:** Locked in core domain rules for `game-core` (documented in `docs/GAME_RULES_REFERENCE.pdf`):
  * **Armor:** Replaces 24-space system with modifiable `max_armor_slots` (default `6`, 1 slot/fragment). Each fragment adds `+5` HP to a single pooled `armor_max_hp`. Flat penalties per fragment (no level scaling): `Skórzana (0/0/0/0, red 0)`, `Półpłytowa (-0.5/-0.25/-0.125/-1.0, red 1)`, `Płytowa (-1/-0.5/-0.25/-1.5, red 3)`, `Stalowa (-2/-1/-0.5/-2.0, red 5)`. Worn armor retains 100% reduction & penalties even at `0` armor HP. Whole-armor repair cost is `(1 + R_armor) * armor_max_hp` silver; unified Repair Kit takes `X` chosen on purchase (`cost = 1.5X`, dynamic `space = 0.05 * remaining_X`).
  * **Economy:** Exact denomination checks (`G >= c_G && S >= c_S && C >= c_C`), no automatic currency exchange.
  * **Rounding:** All stats round mathematically to integers (`0.5` away from zero via `round_stat`). Remaining non-armor diffs (Max AP, Max Mana/Day, Mana/Turn, Mana Buff Rates) are parameterized in `Ruleset` so they can be tweaked cleanly when decided.
  * **Dual-Scope Attribute Bonuses (`BonusScope`):** Additional bonuses on core attributes (`STR`/`DEX`/`WIS`/`CHA`) — both innate (`AttributeBonus`) and from any `ModifierProvider` (`Modifier::scope`) — support `BonusScope::WithDerivatives` (cascades into derived stats like `Defense`/`MaxHp`) or `BonusScope::AttributeOnly` (modifies only the attribute itself without changing derived stats).

## ADR-008: Headless CLI Crate (`crates/app-cli`) Sharing `GameEngine`
* **Date:** 2026-12-21
* **Why:** Added `crates/app-cli` as a native binary crate depending only on `game-core` (+ `serde`/`serde_json`), giving fast interactive playtesting (REPL), reproducible batch scripts with assertions, and machine-readable NDJSON (`--json`) over the exact same `GameEngine::apply(GameCommand) -> Result<Vec<DomainEvent>, GameError>` API that `app-web` will use — adding 0 bytes to `web/app.wasm`.

## ADR-009: Reworked Shop, Unified Worn Gear, Pocketed Clothing Fallback, Stacking/Splitting & Custom Inventory Categories
* **Date:** 2026-12-21
* **Why:** Replaced legacy `client/` shop & inventory quirks with a clean domain model shared across `game-core`, `app-cli`, and `app-web`:
  * **5-Tab Shop + Subcategories:** Organized the 59-item catalog into 5 top-level tabs (`Wszystkie`, `Broń`, `Ochrona`, `Ekwipunek`, `Zużywalne i Magia`) with grouped subcategory headers inside each tab and a mutable `Vec<ItemTemplate>` catalog on `GameEngine` (ready for a future catalog-editor panel).
  * **Unified `ItemLocation::Worn` (`Na sobie`):** Eliminated legacy's separate `is_equipped` flag. Worn armor, clothing, and exclusive containers (`Plecak`, `Kołczan`, `Pasek` — max 1 each) reside in `Worn` (weight-exempt, active modifiers); extra owned containers stay weighed in storage; equipping from a stack auto-splits 1 unit and swaps any existing exclusive container back to `Backpack`.
  * **Pocketed Clothing (`has_pockets`):** Merged legacy `Ubranie z kieszeniami` into a `+20%` modifier on any `Clothing` item. When worn: grants `+5 QuickSpace` if unarmored, and falls back to `+5 BackpackSpace` (additive on top of worn backpack) when any armor fragment is worn.
  * **Same-Section Splitting & Explicit Button Merging:** Normal stacks split by `quantity` (preserving partial `current_uses` on multi-use consumables); unified Repair Kits split and merge by `repair_kit_silver` (`0.05 * remaining_silver` space). Splitting always stays in the same section (no destination selector); merging is explicit via a per-card `Połącz` button or section-level `Połącz duplikaty`, gated by structural compatibility so customized items are never silently fused.
  * **Custom Categories & Stash Limit:** `Schowek` (`Stash`) remains permanent and unlimited by default with a user-configurable optional space limit. Players can create/rename/limit/delete custom inventory categories (unlimited by default); deleting a non-empty custom category is blocked until emptied.
  * **Zero AP Cost:** Inventory moves and item uses cost `0 AP` for now.

## ADR-010: Rust `app-server` (`axum` + SQLite), Unified Role-Routed Entry Point & Atomic Shared Wagon
* **Date:** 2026-12-29
* **Why:** Replaced the legacy Python FastAPI sync server with a workspace-native Rust backend (`crates/app-server`) sharing `game-core` directly:
  * **Single Entry Point (`/`):** Unauthenticated visitors see a login-only form (no self-registration; accounts are created by the GM). Sessions persist via `HttpOnly; SameSite=Lax` cookies backed by SQLite + Argon2id password hashes. Logging in as a `player` boots `web/app.wasm` + `/ws/player`; logging in as `gm` boots the HTML/JS GM Panel (`web/gm.js`, `web/gm.css`) + `/ws/gm`.
  * **1 Account = 1 Character + Snapshot Sync over WS:** Creating a player account atomically provisions its linked `GameEngine` character row in SQLite. Player edits automatically push `ClientWsMessage::SaveSnapshot` over WebSocket; the server persists the snapshot, syncs other open tabs of the same player via `CharacterSync`, and computes live derived stats via `game-core` (`GmCharacterSummary`) to broadcast to GMs with zero formula drift.
  * **Atomic Shared Wagon (`WagonState` + `ItemLocation::Wagon`):** Rendered as a full-featured section (`Wóz (wspólny)`) inside `Przedmioty` supporting size limits, splitting, merging, duplicate merging, custom item creation/editing, reordering, and drag-and-drop / quick-move transfers to/from personal inventory. All Wagon mutations and deposits/withdrawals execute atomically inside SQLite transactions and broadcast live via `WagonSync` (eliminating item cloning/loss).
  * **Read-Only GM SQLite Viewer (Option 4A):** GM panel includes a table browser (search, sort, pagination, pretty JSON inspector), a strictly read-only SQL console (`SQLITE_OPEN_READ_ONLY` + `PRAGMA query_only = ON`), and 1-click online `.sqlite` backups (`VACUUM INTO`).

## ADR-011: Roll20 Dice Feed via Tampermonkey Userscript (Light Version)
* **Date:** 2026-12-29
* **Why:** Show the latest Roll20 chat rolls inside the player app without a Roll20 Pro (API sandbox has no outbound HTTP).
  * **Ingest:** `tools/roll20-rolls.user.js` scrapes `.message.rollresult` in the Roll20 chat and POSTs `{ rolls: [RollEntry] }` to `POST /api/rolls` using `GM_xmlhttpRequest` (bypasses CORS / mixed-content). Auth = shared secret `X-Roll-Token` == `ROLL20_TOKEN` env; endpoint disabled when unset.
  * **Contract:** `game-core::RollEntry`/`RollDie` + `ServerWsMessage::RollFeed { rolls }` (full last-20 snapshot, oldest first). Server keeps rolls in memory only (`Hub`), de-dups by Roll20 `data-messageid`, sends the feed on player connect and on every new roll.
  * **Rendering (Clay `ui-kit`):** Upgraded from the initial HTML panel to reusable Clay components in `ui-kit/src/dice.rs` (`ui_die_token`, `ui_roll_entry_card`, `ui_roll_feed_dock`) with SVG polyhedron wireframes (`IconId::Dice`, `DieD4`..`DieD20` in `ui-kit/src/icons.rs` & `web/index.html`). Renders Roll20-style grouped cards oldest-to-newest (most recent at the bottom, auto-scrolled) without user avatars; clicking any roll populates equipped weapon stamina slot cards left-to-right, top-to-bottom (`SetWeaponSlotCard`).

## ADR-012: Quill 2 Rich-Text Notes Tab Mounted via Clay Bounding-Box Overlay
* **Date:** 2026-12-30
* **Why:** Replaces legacy `client/`'s buggy TOAST UI Editor with self-hosted Quill 2 (`web/vendor/quill.js` + `quill.snow.css`) mounted over a Clay-laid-out slot (`NOTES_HOST_CLAY_ID`) on the `Notatki` tab (`AppView::Notes`).
  * **Storage & Sync:** `GameEngine::notes: String` stores Quill Delta JSON (with automatic plain-text fallback on load), persisted inside the existing character JSON snapshot and synced via WebSocket (`SaveSnapshot` with 600ms typing debounce + immediate flush on tab switch).
  * **Loop-Free Revision Gating:** `ShowcaseApp::notes_remote_rev` increments only on remote sync (`WelcomePlayer` / `CharacterSync`), never on local typing. `wasm_bridge.rs` skips string copies when `remote_rev` is unchanged, and JS only calls `quill.setContents(..., "silent")` when `remoteRev` advances — eliminating cursor jumps and feedback loops.
  * **Input Isolation:** Global `pointerdown`, `wheel`, and `keydown` listeners in `web/index.html` ignore events inside `#notes-editor-host`, so Quill handles scrolling, selection, `Enter`, `Escape`, and `Ctrl+Z/Y` natively while Clay modals/toasts remain layered above (`z-index: 50000` vs modal/toast `1200000+`).
