# Refactor Agents Guide (`refactor/`)

This directory is the **Rust + Clay (WebAssembly)** rewrite of the client.
Legacy `../client/` is **read-only reference** — never edit files outside `refactor/` unless explicitly asked.

---

## 1. Crate Boundaries (see `docs/DECISIONS.md` for rationale & contracts)

```text
refactor/
├── Cargo.toml
├── crates/
│   ├── game-core/   # Pure game rules, models, saves, GameCommand / ServerEvent / WsMessage
│   ├── ui-kit/      # Reusable Clay widgets, Theme, RenderSink, ElementMeta, headless TestHarness
│   └── app-web/     # Thin screens, Widget Gallery, wasm_bridge.rs
└── web/             # Thin HTML DOM host (index.html) + Playwright tests
```

* **`game-core`:** Zero UI, Clay, Wasm, or networking runtime deps. UI emits `GameCommand`; `game-core` applies locally and returns outgoing `WsMessage`(s).
* **`ui-kit`:** Zero `game-core` or RPG domain knowledge. Every interactive widget MUST register `ElementMeta { test_id, role }`, have a headless Clay test, and appear in the Widget Gallery.
* **`app-web`:** Thin projection from `&GameState` + `&mut UiState` → `ui-kit` → `Vec<GameCommand>`.

---

## 2. Hard Rules

* **Zero `unsafe`** in `game-core` and `ui-kit` (`unsafe` is allowed ONLY in `app-web/src/wasm_bridge.rs`).
* **Zero `.unwrap()` / `.expect()`** outside `#[cfg(test)]`.
* **Zero hardcoded visual magic numbers** — all colors, fonts, paddings, gaps, and radii belong in `Theme` or typed `*Config` structs.
* **Text inputs** use a native HTML `<input>` / `<textarea>` overlay positioned at Clay's `boundingBox` when focused.

---

## 3. Definition of Done

1. `cargo test --workspace -- --test-threads=1` — 0 failures (`game-core` unit tests + `ui-kit` headless Clay tests).
2. `cargo clippy --workspace --all-targets -- -D warnings` — 0 warnings.
3. `bash build.sh` — builds `app.wasm` with no unexpected Wasm imports.
4. If `ui-kit/` or `web/` changed: Playwright Widget Gallery + edge-case regression tests pass.

---

## 4. Communication & Memory Protocol

Persistent memory lives in `refactor/docs/` — keep each file strictly in its lane:
* `docs/HANDOFF.md` — Active task queue & open cross-crate issues (`[game-core]`, `[ui-kit]`, `[app-web]`, `[web]`).
* `docs/LESSONS.md` — Known Clay, Rust, Wasm, and browser gotchas (*Symptom → Root cause → Fix*).
* `docs/DECISIONS.md` — Dated architectural & cross-crate contract decisions (ADRs).

**Mandatory 3-step loop on every task:**
1. **Start:** Read `docs/HANDOFF.md` and `docs/LESSONS.md` (plus `docs/DECISIONS.md` if touching contracts).
2. **During:** Report cross-crate bugs to the owning agent (`[issue] @<owner>` on the swarm board or in `docs/HANDOFF.md`). Never hack around another crate's bug in the wrong crate.
3. **Finish:** Update `docs/HANDOFF.md`, append any new gotcha to `docs/LESSONS.md`, and log any contract change in `docs/DECISIONS.md`.
