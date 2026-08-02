# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Both D&D Players (managing character stats, inventory, combat actions, spells, and equipment in real-time during tabletop RPG sessions) and the Game Master (syncing session state, combat turns, and player stats live).

## Product Purpose

A fast, interactive tabletop RPG helper and character stat tracker built for live D&D gaming sessions. It provides real-time state sync, intuitive inventory and item management, combat turn tracking, and character stat monitoring.

## Positioning

A lightweight, local-first tabletop helper with instant WebSocket synchronization between player clients and the GM server, tailored for fast-paced tabletop RPG sessions without the bloat of overly complex cloud platforms.

## Operating Context

Active live tabletop gaming sessions on desktop/laptop screens where quick access to character statistics, combat actions, status condition tracking, and inventory adjustments is critical to keeping the game moving smoothly.

## Capabilities and Constraints

- **Platform & Stack**: Desktop application running Python + Eel serving a Web UI built with HTML/JS and Tailwind CSS.
- **Real-Time Sync**: WebSocket synchronization (`sync.py` / reverse proxy `/ws/`) between player clients and the GM server.
- **Combat Engine**: Integrated combat tracker with initiative turn order, HP management, and status effects.
- **Inventory & Economy**: Equipment/armor tracking, currency/economy management, item shop, and custom item editor modal.
- **Character Management**: Core stats, spells/magic tracking, notes, and save/load system.

## Brand Commitments

- **Name**: Giera Kajzera (DnD Stat Tracker)
- **Tone & Vibe**: Functional, immersive tabletop RPG aesthetic made for friends playing D&D.

## Evidence on Hand

- Existing runnable web UI templates in [client/web/components/](file:///home/lukasz/VibeCoding/giera_kajzera/client/web/components) (`character.html`, `fight.html`, `inventory.html`, `economy.html`, `magia.html`, `armor.html`, `status_effects.html`, `item_editor_modal.html`, `saveload_modal.html`, `payment_modal.html`, `shop.html`, `notes.html`).
- Python backend modules in [client/](file:///home/lukasz/VibeCoding/giera_kajzera/client) (`api.py`, `engine.py`, `models.py`, `sync.py`, `serializer.py`).

## Product Principles

1. **Tabletop Speed & Clarity**: UI must be scannable at a glance during high-stakes combat and roleplay.
2. **Instant Live Sync**: Character stat, inventory, and status effect updates reflect immediately across player and GM views.
3. **Frictionless Control**: Editing items, modifying HP, managing spell slots, or taking turns requires minimal clicks and zero cognitive overhead.

## Accessibility & Inclusion

- High contrast text and clear visual visual status indicators for combat states, low HP warnings, and active status effects.
- Keyboard-friendly navigation and modal controls during live session gameplay.
