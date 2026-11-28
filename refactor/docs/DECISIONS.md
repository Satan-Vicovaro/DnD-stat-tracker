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
