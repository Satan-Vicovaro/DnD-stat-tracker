#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod battle_screen;
mod character_screen;
mod economy_bar;
mod gallery;
mod inventory_screen;
mod item_components;
mod notes_screen;
mod roll_feed_dock;
mod shop_screen;
mod strip_showcase;

#[cfg(target_arch = "wasm32")]
mod wasm_bridge;

use std::collections::{BTreeMap, BTreeSet};

use clay_layout::{
    Clay, ClayLayoutScope, Declaration, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding},
    math::{BoundingBox, Dimensions, Vector2},
};
use game_core::{
    ClientWsMessage, GameEngine, ItemLocation, ServerWsMessage, WagonCommand, WagonState,
};
use ui_kit::{
    context::{
        ElementMeta, FocusState, InputState, MetaRegistry, RenderSink, UiContext,
        emit_render_commands, emit_text_overlay,
    },
    controls::{ButtonConfig, ButtonSize, ButtonStyle, SliderState, ui_button},
    display::{ChipStyle, ui_chip},
    dice::RollFeedDockOutcome,
    layout::{ScrollAreaConfig, ScrollState, ui_grow, ui_scroll_area, ui_text, ui_text_nowrap},
    overlays::{TabItem, TabStyle, TabsConfig, ToastView, ui_tabs, ui_toast_viewport},
    theme::{FONT_SANS_BOLD, Theme, Tone},
};

use crate::{
    battle_screen::{
        BattleScreenState, BattleScreenStrings, BattleUiAction, FIELD_BATTLE_AP,
        FIELD_BATTLE_ARMOR_STEP, FIELD_BATTLE_DMG, FIELD_BATTLE_HP_STEP, parse_slot_input_field,
        render_battle_ap_bar, render_battle_screen,
    },
    character_screen::{
        CharacterScreenState, CharacterScreenStrings, CharacterUiAction, StatusModalControls,
        render_character_screen, render_status_modal,
    },
    economy_bar::handle_economy_text_input,
    gallery::{
        GalleryAction, GalleryState, GalleryStrings, GalleryWidgets, render_demo_modal,
        render_gallery,
    },
    inventory_screen::{
        InventoryScreenState, InventoryScreenStrings, InventoryUiAction, ItemModalControls,
        UseItemKind, parse_heal_input_field, render_inventory_modals, render_inventory_screen,
    },
    notes_screen::{FIELD_NOTES_EDITOR, NOTES_HOST_CLAY_ID, render_notes_screen},
    roll_feed_dock::{RollFeedStrings, RollFeedUiState, render_roll_feed_dock},
    shop_screen::{
        ShopScreenState, ShopScreenStrings, ShopUiAction, render_shop_payment_modal,
        render_shop_screen,
    },
    strip_showcase::{StripShowcaseAction, StripShowcaseState, render_strip_showcase},
};

const MIN_VIEWPORT_WIDTH: f32 = 320.0;
const MIN_VIEWPORT_HEIGHT: f32 = 240.0;
const KEY_ESCAPE: i32 = 1;
const KEY_ENTER: i32 = 2;
const TOAST_DURATION_SECS: f32 = 4.5;
const SNAPSHOT_TYPING_DEBOUNCE_SECS: f32 = 0.25;
const NOTES_TYPING_DEBOUNCE_SECS: f32 = 0.6;
const TOAST_IDS: [&str; 4] = ["toast-0", "toast-1", "toast-2", "toast-3"];
const TOAST_DISMISS_IDS: [&str; 4] = [
    "toast-dismiss-0",
    "toast-dismiss-1",
    "toast-dismiss-2",
    "toast-dismiss-3",
];

const APP_TABS: [TabItem<'static>; 5] = [
    TabItem::new(
        "Postać",
        Tone::Amber,
        Some(ElementMeta::new("nav-tab-character", "tab")),
    ),
    TabItem::new(
        "Przedmioty",
        Tone::Sky,
        Some(ElementMeta::new("nav-tab-inventory", "tab")),
    ),
    TabItem::new(
        "Sklep",
        Tone::Emerald,
        Some(ElementMeta::new("nav-tab-shop", "tab")),
    ),
    TabItem::new(
        "Walka",
        Tone::Rose,
        Some(ElementMeta::new("nav-tab-battle", "tab")),
    ),
    TabItem::new(
        "Notatki",
        Tone::Purple,
        Some(ElementMeta::new("nav-tab-notes", "tab")),
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppView {
    Character,
    Battle,
    Inventory,
    Shop,
    Notes,
    StripVariants,
    Gallery,
}

pub struct ShowcaseApp {
    clay: Clay,
    theme: Theme,
    meta: MetaRegistry,
    focus: FocusState,
    hide_focused_text: bool,
    prev_down: bool,
    pending_scroll_dx: f32,
    pending_scroll_dy: f32,
    pending_escape: bool,
    pending_enter: bool,

    pub view: AppView,
    pub engine: GameEngine,
    pub wagon: WagonState,
    pub online_mode: bool,
    pub ws_connected: bool,
    pub account_username: Option<String>,
    pub snapshot_rev: u64,
    snapshot_dirty: bool,
    snapshot_debounce: f32,
    notes_remote_rev: u64,
    notes_slot_bbox: Option<BoundingBox>,
    next_request_id: u64,
    pub pending_deposit_ids: BTreeSet<u64>,
    pending_deposit_requests: BTreeMap<u64, u64>,
    outgoing_ws: Vec<ClientWsMessage>,
    pending_logout: bool,
    pub char_ui: CharacterScreenState,
    pub char_strings: CharacterScreenStrings,
    pub battle_ui: BattleScreenState,
    pub battle_strings: BattleScreenStrings,
    pub inv_ui: InventoryScreenState,
    pub inv_strings: InventoryScreenStrings,
    pub shop_ui: ShopScreenState,
    pub shop_strings: ShopScreenStrings,
    pub strip_ui: StripShowcaseState,
    pub roll_feed: RollFeedUiState,
    roll_feed_strings: RollFeedStrings,
    pub state: GalleryState,
    pub widgets: GalleryWidgets,
    pub strings: GalleryStrings,
    pending_view: Option<AppView>,
}

impl ShowcaseApp {
    pub fn new<F>(width: f32, height: f32, hide_focused_text: bool, measure_width: F) -> Self
    where
        F: Fn(&str, u16, u16) -> f32 + 'static,
    {
        let theme = Theme::default();
        let line_height_mult = theme.line_height_mult;

        let mut clay = Clay::new(Dimensions::new(
            width.max(MIN_VIEWPORT_WIDTH),
            height.max(MIN_VIEWPORT_HEIGHT),
        ));
        clay.set_measure_text_function(move |text, cfg| {
            Dimensions::new(
                measure_width(text, cfg.font_id, cfg.font_size),
                f32::from(cfg.font_size) * line_height_mult,
            )
        });

        let engine = GameEngine::default();
        let wagon = WagonState::default();
        let char_ui = CharacterScreenState::from_engine(&engine);
        let mut char_strings = CharacterScreenStrings::default();
        char_strings.rebuild(&engine, &char_ui);

        let battle_ui = BattleScreenState::from_engine(&engine);
        let mut battle_strings = BattleScreenStrings::default();
        battle_strings.rebuild(&engine, &battle_ui);

        let inv_ui = InventoryScreenState::default();
        let mut inv_strings = InventoryScreenStrings::default();
        inv_strings.rebuild(&engine, &wagon, &inv_ui);

        let shop_ui = ShopScreenState::default();
        let mut shop_strings = ShopScreenStrings::default();
        shop_strings.rebuild(&engine, &shop_ui);

        let state = GalleryState::default();
        let widgets = GalleryWidgets::default();
        let mut strings = GalleryStrings::default();
        strings.rebuild(&state, &widgets);

        Self {
            clay,
            theme,
            meta: MetaRegistry::default(),
            focus: FocusState::default(),
            hide_focused_text,
            prev_down: false,
            pending_scroll_dx: 0.0,
            pending_scroll_dy: 0.0,
            pending_escape: false,
            pending_enter: false,
            view: AppView::Character,
            engine,
            wagon,
            online_mode: false,
            ws_connected: false,
            account_username: None,
            snapshot_rev: 0,
            snapshot_dirty: false,
            snapshot_debounce: 0.0,
            notes_remote_rev: 1,
            notes_slot_bbox: None,
            next_request_id: 1,
            pending_deposit_ids: BTreeSet::new(),
            pending_deposit_requests: BTreeMap::new(),
            outgoing_ws: Vec::new(),
            pending_logout: false,
            char_ui,
            char_strings,
            battle_ui,
            battle_strings,
            inv_ui,
            inv_strings,
            shop_ui,
            shop_strings,
            strip_ui: StripShowcaseState::default(),
            roll_feed: RollFeedUiState::default(),
            roll_feed_strings: RollFeedStrings::default(),
            state,
            widgets,
            strings,
            pending_view: None,
        }
    }

    pub fn on_ws_status(&mut self, connected: bool) {
        self.online_mode = true;
        self.ws_connected = connected;
        if !connected {
            self.pending_deposit_ids.clear();
            self.pending_deposit_requests.clear();
        }
    }

    pub fn take_outgoing_ws(&mut self) -> Vec<ClientWsMessage> {
        std::mem::take(&mut self.outgoing_ws)
    }

    pub fn take_pending_logout(&mut self) -> bool {
        std::mem::take(&mut self.pending_logout)
    }

    fn alloc_request_id(&mut self) -> u64 {
        let id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1);
        id
    }

    fn mark_snapshot_dirty(&mut self, debounce_secs: f32) {
        if !self.online_mode {
            return;
        }
        self.snapshot_dirty = true;
        self.snapshot_debounce = if debounce_secs <= 0.0 {
            0.0
        } else {
            debounce_secs
        };
    }

    fn flush_snapshot_if_ready(&mut self, dt: f32) {
        if !self.online_mode || !self.ws_connected || self.snapshot_rev == 0 || !self.snapshot_dirty
        {
            return;
        }
        if self.snapshot_debounce > 0.0 {
            self.snapshot_debounce = (self.snapshot_debounce - dt).max(0.0);
        }
        if self.snapshot_debounce <= 0.0 {
            self.snapshot_dirty = false;
            self.outgoing_ws.push(ClientWsMessage::SaveSnapshot {
                base_rev: self.snapshot_rev,
                state: Box::new(self.engine.clone()),
            });
        }
    }

    fn sync_ui_after_remote_engine(&mut self) {
        self.char_ui = CharacterScreenState::from_engine(&self.engine);
        self.battle_ui = BattleScreenState::from_engine(&self.engine);
        self.inv_ui.drag = None;
        self.notes_remote_rev = self.notes_remote_rev.saturating_add(1);
    }

    pub fn notes_editor_overlay(&self) -> Option<(BoundingBox, &str, u64)> {
        if self.view != AppView::Notes || self.is_modal_open() {
            return None;
        }
        let bbox = self.notes_slot_bbox?;
        Some((bbox, self.engine.notes.as_str(), self.notes_remote_rev))
    }

    pub fn on_ws_message(&mut self, payload: &str) {
        self.online_mode = true;
        let msg: ServerWsMessage = match serde_json::from_str(payload) {
            Ok(m) => m,
            Err(err) => {
                self.state.toasts.push(
                    format!("Błąd wiadomości serwera: {err}"),
                    Tone::Rose,
                    TOAST_DURATION_SECS,
                );
                return;
            }
        };

        match msg {
            ServerWsMessage::WelcomePlayer {
                username,
                rev,
                state,
                wagon,
            } => {
                self.account_username = Some(username);
                self.snapshot_rev = rev;
                self.engine = *state;
                self.wagon = wagon;
                self.snapshot_dirty = false;
                self.snapshot_debounce = 0.0;
                self.pending_deposit_ids.clear();
                self.pending_deposit_requests.clear();
                self.sync_ui_after_remote_engine();
            }
            ServerWsMessage::SnapshotSaved { rev } => {
                self.snapshot_rev = rev;
            }
            ServerWsMessage::CharacterSync { rev, state } => {
                self.snapshot_rev = rev;
                self.engine = *state;
                self.snapshot_dirty = false;
                self.sync_ui_after_remote_engine();
            }
            ServerWsMessage::WagonSync { wagon } => {
                self.wagon = wagon;
            }
            ServerWsMessage::WagonDepositAck {
                request_id,
                local_item_id,
                character_rev,
                state,
            } => {
                self.pending_deposit_requests.remove(&request_id);
                self.pending_deposit_ids.remove(&local_item_id);
                self.inv_ui.expanded_item_ids.remove(&local_item_id);
                self.snapshot_rev = character_rev;
                self.engine = *state;
                self.snapshot_dirty = false;
                self.snapshot_debounce = 0.0;
            }
            ServerWsMessage::WagonWithdrawAck {
                request_id: _,
                item: _,
                destination: _,
                character_rev,
                state,
            } => {
                self.snapshot_rev = character_rev;
                self.engine = *state;
                self.snapshot_dirty = false;
                self.snapshot_debounce = 0.0;
            }
            ServerWsMessage::Error {
                message,
                request_id,
            } => {
                if let Some(req_id) = request_id
                    && let Some(local_id) = self.pending_deposit_requests.remove(&req_id)
                {
                    self.pending_deposit_ids.remove(&local_id);
                }
                self.state
                    .toasts
                    .push(message, Tone::Rose, TOAST_DURATION_SECS);
            }
            ServerWsMessage::ForceLogout { reason } => {
                self.state
                    .toasts
                    .push(reason, Tone::Rose, TOAST_DURATION_SECS);
                self.pending_logout = true;
            }
            ServerWsMessage::RollFeed { rolls } => {
                self.roll_feed.set_rolls(rolls);
            }
            ServerWsMessage::Pong => {}
        }
    }

    fn dispatch_wagon_command(&mut self, command: WagonCommand, expected_rev: Option<u64>) {
        if self.online_mode {
            if !self.ws_connected {
                self.state.toasts.push(
                    "Brak połączenia z serwerem — poczekaj na wznowienie.".to_string(),
                    Tone::Amber,
                    TOAST_DURATION_SECS,
                );
                return;
            }
            self.outgoing_ws.push(ClientWsMessage::WagonAction {
                command,
                expected_rev,
            });
        } else if let Err(err) = self.wagon.apply(command) {
            self.state
                .toasts
                .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
        }
    }

    fn dispatch_wagon_deposit(
        &mut self,
        local_item_id: u64,
        anchor_id: Option<u64>,
        after: bool,
    ) {
        if self.pending_deposit_ids.contains(&local_item_id) {
            return;
        }
        let Some(item) = self
            .engine
            .inventory
            .iter()
            .find(|i| i.id == local_item_id)
            .cloned()
        else {
            return;
        };

        if self.online_mode {
            if !self.ws_connected {
                self.state.toasts.push(
                    "Brak połączenia z serwerem — nie można przenieść do Wozu.".to_string(),
                    Tone::Amber,
                    TOAST_DURATION_SECS,
                );
                return;
            }
            let request_id = self.alloc_request_id();
            self.pending_deposit_ids.insert(local_item_id);
            self.pending_deposit_requests
                .insert(request_id, local_item_id);
            self.snapshot_dirty = false;
            self.snapshot_debounce = 0.0;
            self.outgoing_ws.push(ClientWsMessage::WagonDeposit {
                request_id,
                local_item_id,
                player_state: Some(Box::new(self.engine.clone())),
                anchor_id,
                after,
            });
        } else {
            self.wagon.deposit_item(item, anchor_id, after);
            let _ = self
                .engine
                .apply(game_core::GameCommand::RemoveItem { id: local_item_id });
            self.inv_ui.expanded_item_ids.remove(&local_item_id);
        }
    }

    fn dispatch_wagon_withdraw(
        &mut self,
        wagon_item_id: u64,
        destination: ItemLocation,
        anchor_id: Option<u64>,
        after: bool,
    ) {
        if self.online_mode {
            if !self.ws_connected {
                self.state.toasts.push(
                    "Brak połączenia z serwerem — nie można zabrać z Wozu.".to_string(),
                    Tone::Amber,
                    TOAST_DURATION_SECS,
                );
                return;
            }
            let request_id = self.alloc_request_id();
            self.snapshot_dirty = false;
            self.snapshot_debounce = 0.0;
            self.outgoing_ws.push(ClientWsMessage::WagonWithdraw {
                request_id,
                wagon_item_id,
                destination,
                player_state: Some(Box::new(self.engine.clone())),
                anchor_id,
                after,
            });
        } else {
            match self.wagon.withdraw_item(wagon_item_id) {
                Ok(item) => {
                    self.inv_ui.expanded_wagon_ids.remove(&wagon_item_id);
                    self.engine
                        .receive_external_item(item, destination, anchor_id, after);
                }
                Err(err) => {
                    self.state
                        .toasts
                        .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                }
            }
        }
    }

    pub fn on_text_input(&mut self, field_id: &str, text: &str) {
        if field_id == FIELD_NOTES_EDITOR {
            if self.engine.notes != text {
                let _ = self.engine.apply(game_core::GameCommand::SetNotes {
                    content: text.to_string(),
                });
                self.mark_snapshot_dirty(NOTES_TYPING_DEBOUNCE_SECS);
            }
            return;
        }
        if handle_economy_text_input(&mut self.engine, field_id, text) {
            self.mark_snapshot_dirty(SNAPSHOT_TYPING_DEBOUNCE_SECS);
            return;
        }
        if self
            .char_ui
            .handle_text_input(&mut self.engine, field_id, text)
        {
            self.mark_snapshot_dirty(SNAPSHOT_TYPING_DEBOUNCE_SECS);
            return;
        }
        if self.inv_ui.handle_text_input(field_id, text) {
            return;
        }
        if let Some(slot_idx) = parse_heal_input_field(field_id)
            && let Some(Some(item_id)) = self.inv_strings.heal_input_map.get(slot_idx).copied()
        {
            self.inv_ui.heal_drafts.insert(item_id, text.to_string());
            return;
        }
        if self.shop_ui.handle_text_input(field_id, text) {
            return;
        }
        if self.handle_battle_text_input(field_id, text) {
            self.mark_snapshot_dirty(SNAPSHOT_TYPING_DEBOUNCE_SECS);
            return;
        }
        match field_id {
            "gal-text" => self.state.text_val = text.to_string(),
            "gal-search" => self.state.search_val = text.to_string(),
            "gal-pass" => self.state.pass_val = text.to_string(),
            "gal-ta" => self.state.area_val = text.to_string(),
            "gal-stepper" | "gal-counter" => {
                if let Ok(v) = text.trim().parse::<i32>() {
                    self.state.stepper_val = v.clamp(0, 99);
                }
            }
            _ => {}
        }
    }

    pub fn on_wheel(&mut self, dx: f32, dy: f32) {
        self.pending_scroll_dx += dx;
        self.pending_scroll_dy += dy;
    }

    pub fn on_key_code(&mut self, code: i32) {
        match code {
            KEY_ESCAPE => self.pending_escape = true,
            KEY_ENTER => self.pending_enter = true,
            _ => {}
        }
    }

    fn clear_pending_actions(&mut self) {
        self.widgets.actions.clear();
        self.char_ui.actions.clear();
        self.battle_ui.actions.clear();
        self.inv_ui.actions.clear();
        self.shop_ui.actions.clear();
        self.strip_ui.actions.clear();
        self.roll_feed.pending_outcome = RollFeedDockOutcome::default();
        self.pending_view = None;
    }

    fn handle_battle_text_input(&mut self, field_id: &str, text: &str) -> bool {
        match field_id {
            FIELD_BATTLE_AP => {
                self.battle_ui.ap_draft = text.to_string();
                true
            }
            FIELD_BATTLE_DMG => {
                self.battle_ui.damage_draft = text.to_string();
                true
            }
            FIELD_BATTLE_HP_STEP => {
                self.battle_ui.hp_step_draft = text.to_string();
                true
            }
            FIELD_BATTLE_ARMOR_STEP => {
                self.battle_ui.armor_step_draft = text.to_string();
                true
            }
            _ => {
                if let Some(slot_in_idx) = parse_slot_input_field(field_id)
                    && let Some(&(item_id, slot_index)) =
                        self.battle_strings.slot_input_map.get(slot_in_idx)
                {
                    let key = (item_id, slot_index);
                    self.battle_ui.slot_drafts.insert(key, text.to_string());
                    self.battle_ui.slot_errors.remove(&key);
                    let card_value = if text.trim().is_empty() {
                        None
                    } else {
                        text.trim().parse::<i32>().ok()
                    };
                    let _ = self.engine.apply(game_core::GameCommand::SetWeaponSlotCard {
                        item_id,
                        slot_index,
                        card_value,
                    });
                    return true;
                }
                false
            }
        }
    }

    fn is_modal_open(&self) -> bool {
        (self.view == AppView::Gallery && self.state.modal_open)
            || (self.view == AppView::Character && self.char_ui.status_modal.open)
            || (self.view == AppView::Inventory && self.inv_ui.any_modal_open())
            || (self.view == AppView::Shop && self.shop_ui.payment_modal.open)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        width: f32,
        height: f32,
        mouse_x: f32,
        mouse_y: f32,
        down: bool,
        dt: f32,
        sink: &mut impl RenderSink,
    ) {
        self.update_frame(width, height, mouse_x, mouse_y, down, false, dt, sink);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_frame(
        &mut self,
        width: f32,
        height: f32,
        mouse_x: f32,
        mouse_y: f32,
        down: bool,
        explicit_press: bool,
        dt: f32,
        sink: &mut impl RenderSink,
    ) {
        let clamped_w = width.max(MIN_VIEWPORT_WIDTH);
        let clamped_h = height.max(MIN_VIEWPORT_HEIGHT);
        let scroll_dx = std::mem::take(&mut self.pending_scroll_dx);
        let scroll_dy = std::mem::take(&mut self.pending_scroll_dy);
        let key_escape = std::mem::take(&mut self.pending_escape);
        let key_enter = std::mem::take(&mut self.pending_enter);

        let input = InputState {
            width: clamped_w,
            height: clamped_h,
            mouse_x,
            mouse_y,
            down,
            pressed: explicit_press || (down && !self.prev_down),
            scroll_dx,
            scroll_dy,
            key_escape,
            key_enter,
            dt,
        };
        self.prev_down = down;

        self.widgets.ro_toggle.tick(dt);
        self.widgets.demo_toggle.tick(dt);
        self.widgets.slider.tick(dt);
        self.inv_ui.split_modal.slider.tick(dt);
        self.inv_ui.repair_modal.slider.tick(dt);
        self.inv_ui.expanded_item_ids.tick(dt);
        self.inv_ui.expanded_wagon_ids.tick(dt);
        self.shop_ui.expanded_ids.tick(dt);
        self.char_ui.status_modal.controls.active_toggle.tick(dt);
        self.char_ui.tick_bars(&self.engine, dt);
        self.battle_ui.tick_bars(&self.engine, dt);
        self.state.toasts.tick(dt);

        self.clay
            .set_layout_dimensions(Dimensions::new(clamped_w, clamped_h));
        self.clay
            .pointer_state(Vector2::new(mouse_x, mouse_y), down);

        if scroll_dy.abs() > f32::EPSILON {
            if self.view == AppView::Character && self.char_ui.status_modal.open {
                let c = &mut self.char_ui.status_modal.controls;
                if !c.any_dropdown_open() {
                    c.draft_scroll.apply_wheel(&self.clay, scroll_dy);
                }
            } else if self.view == AppView::Inventory && self.inv_ui.item_modal.open {
                let c = &mut self.inv_ui.item_modal.controls;
                if !c.any_dropdown_open() {
                    c.scroll.apply_wheel(&self.clay, scroll_dy);
                }
            } else if !self.is_modal_open() {
                let mut consumed = self.view == AppView::Battle
                    && !self.roll_feed.collapsed
                    && !self.roll_feed.rolls.is_empty()
                    && self.roll_feed.scroll.apply_wheel(&self.clay, scroll_dy);
                if !consumed && self.view == AppView::Gallery {
                    consumed = self.widgets.table_scroll.apply_wheel(&self.clay, scroll_dy);
                }
                if !consumed {
                    self.widgets.page_scroll.apply_wheel(&self.clay, scroll_dy);
                }
            }
        }

        self.render_pass(input, sink);

        let gallery_actions = std::mem::take(&mut self.widgets.actions);
        let char_actions = std::mem::take(&mut self.char_ui.actions);
        let battle_actions = std::mem::take(&mut self.battle_ui.actions);
        let inv_actions = std::mem::take(&mut self.inv_ui.actions);
        let shop_actions = std::mem::take(&mut self.shop_ui.actions);
        let strip_actions = std::mem::take(&mut self.strip_ui.actions);
        let roll_outcome = std::mem::take(&mut self.roll_feed.pending_outcome);
        let next_view = self.pending_view.take();

        if !gallery_actions.is_empty()
            || !char_actions.is_empty()
            || !battle_actions.is_empty()
            || !inv_actions.is_empty()
            || !shop_actions.is_empty()
            || !strip_actions.is_empty()
            || roll_outcome.toggled
            || roll_outcome.clicked_index.is_some()
            || next_view.is_some()
        {
            if let Some(target_view) = next_view {
                if self.view == AppView::Notes && target_view != AppView::Notes && self.snapshot_dirty
                {
                    self.snapshot_debounce = 0.0;
                }
                self.view = target_view;
                self.widgets.page_scroll.offset_y = 0.0;
                self.inv_ui.drag = None;
                self.focus.blur();
                if target_view == AppView::Battle {
                    self.battle_ui.snap_bars(&self.engine.combat_snapshot());
                } else if target_view == AppView::Character {
                    self.char_ui.snap_bars(&self.engine);
                }
            }
            let prev_engine = self.online_mode.then(|| self.engine.clone());
            self.apply_actions(gallery_actions);
            self.apply_character_actions(char_actions);
            self.apply_battle_actions(battle_actions);
            self.apply_inventory_actions(inv_actions);
            self.apply_shop_actions(shop_actions);
            self.apply_strip_actions(strip_actions);
            if roll_outcome.toggled {
                self.roll_feed.toggle_collapsed();
            }
            if let Some(roll_idx) = roll_outcome.clicked_index {
                self.populate_battle_cards_from_roll(roll_idx);
            }
            if let Some(prev) = prev_engine
                && prev != self.engine
            {
                self.mark_snapshot_dirty(0.0);
            }
            let settle_input = InputState {
                pressed: false,
                scroll_dx: 0.0,
                scroll_dy: 0.0,
                key_escape: false,
                key_enter: false,
                dt: 0.0,
                ..input
            };
            self.render_pass(settle_input, sink);
            self.clear_pending_actions();
        }
        self.flush_snapshot_if_ready(dt);
    }

    fn render_pass(&mut self, input: InputState, sink: &mut impl RenderSink) {
        self.meta.clear();
        self.focus.begin_frame(input.pressed, input.key_escape);
        self.clear_pending_actions();

        match self.view {
            AppView::Character => self.char_strings.rebuild(&self.engine, &self.char_ui),
            AppView::Battle => {
                self.battle_ui
                    .sync_from_engine(&self.engine, self.focus.is_focused(FIELD_BATTLE_AP));
                self.battle_strings.rebuild(&self.engine, &self.battle_ui);
            }
            AppView::Inventory => {
                self.inv_strings
                    .rebuild(&self.engine, &self.wagon, &self.inv_ui);
            }
            AppView::Shop => self.shop_strings.rebuild(&self.engine, &self.shop_ui),
            AppView::Notes => {}
            AppView::StripVariants => {}
            AppView::Gallery => self.strings.rebuild(&self.state, &self.widgets),
        }

        self.roll_feed_strings.rebuild(&self.roll_feed.rolls);

        let view = self.view;
        let overlay_blocking = self.is_modal_open();
        let mut status_controls = self.char_ui.status_modal.controls;
        let mut char_actions = Vec::new();
        let mut battle_actions = Vec::new();
        let mut split_slider = self.inv_ui.split_modal.slider;
        let mut repair_slider = self.inv_ui.repair_modal.slider;
        let mut item_controls = self.inv_ui.item_modal.controls;
        let mut inv_actions = Vec::new();
        let mut shop_actions = Vec::new();
        let mut strip_actions = Vec::new();
        let mut roll_feed_scroll = self.roll_feed.scroll;
        let mut roll_feed_outcome = RollFeedDockOutcome::default();
        let mut next_view: Option<AppView> = None;
        let mut logout_clicked = false;

        let (pending_ov, notes_slot_id) = {
            let mut ctx = UiContext::new(input, &self.theme, &mut self.meta, &mut self.focus);
            ctx.hide_focused_text = self.hide_focused_text;
            ctx.read_only = self.state.read_only;
            ctx.overlay_blocking = overlay_blocking;

            let mut root = RootRenderCtx {
                view,
                online_mode: self.online_mode,
                ws_connected: self.ws_connected,
                account_username: self.account_username.as_deref(),
                logout_clicked: &mut logout_clicked,
                engine: &self.engine,
                char_ui: &self.char_ui,
                status_controls: &mut status_controls,
                char_strings: &self.char_strings,
                char_actions: &mut char_actions,
                battle_ui: &self.battle_ui,
                battle_strings: &self.battle_strings,
                battle_actions: &mut battle_actions,
                inv_ui: &self.inv_ui,
                inv_strings: &self.inv_strings,
                split_slider: &mut split_slider,
                repair_slider: &mut repair_slider,
                item_controls: &mut item_controls,
                inv_actions: &mut inv_actions,
                shop_ui: &self.shop_ui,
                shop_strings: &self.shop_strings,
                shop_actions: &mut shop_actions,
                strip_ui: &self.strip_ui,
                strip_actions: &mut strip_actions,
                roll_feed_collapsed: self.roll_feed.collapsed,
                roll_feed_scroll: &mut roll_feed_scroll,
                roll_feed_strings: &self.roll_feed_strings,
                roll_feed_outcome: &mut roll_feed_outcome,
                state: &self.state,
                strings: &self.strings,
                widgets: &mut self.widgets,
                next_view: &mut next_view,
            };

            let mut clay = self.clay.begin::<(), ()>();
            render_root(&mut clay, &mut ctx, &mut root);
            let slot_id = (view == AppView::Notes).then(|| clay.id(NOTES_HOST_CLAY_ID));
            let ov = ctx.take_overlay_owned();
            let cmds = clay.end();
            emit_render_commands(cmds, ctx.meta, sink);
            (ov, slot_id)
        };

        self.notes_slot_bbox = if !overlay_blocking {
            notes_slot_id.and_then(|id| self.clay.bounding_box(id))
        } else {
            None
        };

        self.char_ui.status_modal.controls = status_controls;
        self.char_ui.actions = char_actions;
        self.battle_ui.actions = battle_actions;
        self.inv_ui.split_modal.slider = split_slider;
        self.inv_ui.repair_modal.slider = repair_slider;
        self.inv_ui.item_modal.controls = item_controls;
        self.inv_ui.actions = inv_actions;
        self.shop_ui.actions = shop_actions;
        self.strip_ui.actions = strip_actions;
        self.roll_feed.scroll = roll_feed_scroll;
        self.roll_feed.pending_outcome = roll_feed_outcome;
        self.pending_view = next_view;
        if logout_clicked {
            self.pending_logout = true;
        }

        emit_text_overlay(&self.clay, pending_ov.as_ref(), sink);
        self.focus.end_frame(input.pressed);
        self.widgets.page_scroll.sync_metrics(&self.clay);
        if self.view == AppView::Battle
            && !self.roll_feed.collapsed
            && !self.roll_feed.rolls.is_empty()
        {
            self.roll_feed.scroll.sync_metrics(&self.clay);
            if self.roll_feed.scroll_to_bottom && self.roll_feed.scroll.viewport_h > 0.0 {
                self.roll_feed.scroll.offset_y = self.roll_feed.scroll.max_scroll();
                self.roll_feed.scroll_to_bottom = false;
            }
        }
        if self.view == AppView::Gallery {
            self.widgets.table_scroll.sync_metrics(&self.clay);
        } else if self.view == AppView::Character && self.char_ui.status_modal.open {
            self.char_ui
                .status_modal
                .controls
                .draft_scroll
                .sync_metrics(&self.clay);
        } else if self.view == AppView::Inventory && self.inv_ui.item_modal.open {
            self.inv_ui
                .item_modal
                .controls
                .scroll
                .sync_metrics(&self.clay);
        }
    }

    fn apply_character_actions(&mut self, actions: Vec<CharacterUiAction>) {
        for action in actions {
            match action {
                CharacterUiAction::Command(cmd) => {
                    let is_end_day = matches!(cmd, game_core::GameCommand::EndDay);
                    let is_heal_mana = matches!(cmd, game_core::GameCommand::HealRemainingMana);
                    let hp_before = self.engine.combat_snapshot().base_current_hp;
                    match self.engine.apply(cmd) {
                        Ok(_) => {
                            if is_end_day {
                                self.battle_ui.clear_round_ui();
                                self.battle_ui.snap_bars(&self.engine.combat_snapshot());
                                self.state.toasts.push(
                                    "Zakończono dzień — przywrócono manę i PA.".to_string(),
                                    Tone::Purple,
                                    TOAST_DURATION_SECS,
                                );
                            } else if is_heal_mana {
                                let snap = self.engine.combat_snapshot();
                                let healed = (snap.base_current_hp - hp_before).max(0);
                                if healed > 0 {
                                    self.battle_ui.record_hp_adjust(healed);
                                }
                                self.battle_ui.snap_bars(&snap);
                                self.state.toasts.push(
                                    format!(
                                        "Uleczono +{healed} HP za pozostałą manę ({}/{} HP).",
                                        snap.base_current_hp, snap.base_max_hp
                                    ),
                                    Tone::Emerald,
                                    TOAST_DURATION_SECS,
                                );
                            }
                        }
                        Err(err) => {
                            self.state
                                .toasts
                                .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                        }
                    }
                }
                CharacterUiAction::OpenNewStatusModal => {
                    self.focus.blur();
                    self.char_ui.status_modal.open_new();
                }
                CharacterUiAction::OpenEditStatusModal(id) => {
                    if let Some(se) = self.engine.status_effects.iter().find(|s| s.id == id) {
                        self.focus.blur();
                        self.char_ui.status_modal.open_edit(se);
                    }
                }
                CharacterUiAction::CloseStatusModal => {
                    self.char_ui.status_modal.close();
                    self.focus.blur();
                }
                CharacterUiAction::SetModalStat(idx) => {
                    self.char_ui.status_modal.stat_idx = idx;
                }
                CharacterUiAction::SetModalOp(op) => {
                    self.char_ui.status_modal.op_idx = op;
                }
                CharacterUiAction::SetModalScope(scope) => {
                    self.char_ui.status_modal.scope_idx = scope;
                }
                CharacterUiAction::AddDraftModifier => {
                    if let Err(msg) = self.char_ui.status_modal.try_add_draft_modifier() {
                        self.state.toasts.push(msg, Tone::Rose, TOAST_DURATION_SECS);
                    }
                }
                CharacterUiAction::RemoveDraftModifier(idx) => {
                    if idx < self.char_ui.status_modal.modifiers.len() {
                        self.char_ui.status_modal.modifiers.remove(idx);
                    }
                }
                CharacterUiAction::SaveStatusModal => {
                    let cmd = self.char_ui.status_modal.build_save_command();
                    match self.engine.apply(cmd) {
                        Ok(_) => {
                            self.char_ui.status_modal.close();
                            self.focus.blur();
                        }
                        Err(err) => {
                            self.state
                                .toasts
                                .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                        }
                    }
                }
            }
        }
    }

    fn apply_battle_actions(&mut self, actions: Vec<BattleUiAction>) {
        use game_core::GameCommand;
        for action in actions {
            match action {
                BattleUiAction::Command(cmd) => {
                    let is_next_round = matches!(cmd, GameCommand::NextRound);
                    let is_end_day = matches!(cmd, GameCommand::EndDay);
                    match self.engine.apply(cmd) {
                        Ok(_) => {
                            if is_next_round {
                                self.battle_ui.clear_round_ui();
                                self.focus.blur();
                            } else if is_end_day {
                                self.battle_ui.planned_mana_buffs.clear();
                                self.state.toasts.push(
                                    "Koniec Dnia — pula many odnowiona.".to_string(),
                                    Tone::Purple,
                                    TOAST_DURATION_SECS,
                                );
                            }
                        }
                        Err(err) => {
                            self.state
                                .toasts
                                .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                        }
                    }
                }
                BattleUiAction::ApplyDamageDraft => {
                    let raw = self.battle_ui.damage_draft.trim().parse::<i32>();
                    match raw {
                        Ok(amount) if amount > 0 => {
                            let damage_type = self.battle_ui.damage_type;
                            match self.engine.apply(GameCommand::ApplyDamage {
                                damage_type,
                                amount,
                            }) {
                                Ok(events) => {
                                    for ev in events {
                                        if let game_core::DomainEvent::DamageApplied {
                                            damage_type,
                                            raw_amount,
                                            mitigation,
                                            armor_absorbed,
                                            base_hp_damage,
                                        } = ev
                                        {
                                            self.battle_ui.record_damage(
                                                damage_type,
                                                raw_amount,
                                                mitigation,
                                                armor_absorbed,
                                                base_hp_damage,
                                            );
                                        }
                                    }
                                    self.battle_ui.damage_draft = "1".to_string();
                                    self.focus.blur();
                                }
                                Err(err) => {
                                    self.state.toasts.push(
                                        err.to_string(),
                                        Tone::Rose,
                                        TOAST_DURATION_SECS,
                                    );
                                }
                            }
                        }
                        _ => {
                            self.state.toasts.push(
                                "Wpisz poprawną wartość obrażeń (> 0).".to_string(),
                                Tone::Rose,
                                TOAST_DURATION_SECS,
                            );
                        }
                    }
                }
                BattleUiAction::SetApFromDraft => {
                    let normalized = self.battle_ui.ap_draft.trim().replace(',', ".");
                    match normalized.parse::<f64>() {
                        Ok(value) if value.is_finite() && value >= 0.0 => {
                            if let Err(err) =
                                self.engine.apply(GameCommand::SetActionPoints { value })
                            {
                                self.state.toasts.push(
                                    err.to_string(),
                                    Tone::Rose,
                                    TOAST_DURATION_SECS,
                                );
                            }
                            self.focus.blur();
                        }
                        _ => {
                            self.state.toasts.push(
                                "Wpisz poprawną wartość PA (≥ 0).".to_string(),
                                Tone::Rose,
                                TOAST_DURATION_SECS,
                            );
                        }
                    }
                }
                BattleUiAction::AdjustHpByDraft { heal } => {
                    let step = self
                        .battle_ui
                        .hp_step_draft
                        .trim()
                        .parse::<i32>()
                        .unwrap_or(1)
                        .abs();
                    if step > 0 {
                        let delta = if heal { step } else { -step };
                        match self.engine.apply(GameCommand::AdjustBaseHealth { delta }) {
                            Ok(_) => self.battle_ui.record_hp_adjust(delta),
                            Err(err) => {
                                self.state
                                    .toasts
                                    .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                            }
                        }
                    }
                }
                BattleUiAction::AdjustArmorByDraft { repair } => {
                    let step = self
                        .battle_ui
                        .armor_step_draft
                        .trim()
                        .parse::<i32>()
                        .unwrap_or(1)
                        .abs();
                    if step > 0 {
                        // AdjustArmorDamage: positive increases damage taken, negative repairs
                        let delta = if repair { -step } else { step };
                        match self.engine.apply(GameCommand::AdjustArmorDamage { delta }) {
                            Ok(_) => self.battle_ui.record_armor_adjust(repair, step),
                            Err(err) => {
                                self.state
                                    .toasts
                                    .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                            }
                        }
                    }
                }
                BattleUiAction::SetDamageType(damage_type) => {
                    self.battle_ui.damage_type = damage_type;
                }
                BattleUiAction::AdjustPlannedMana { kind, delta } => {
                    let snap = self.engine.combat_snapshot();
                    let cur_total = self.battle_ui.planned_mana_total();
                    let cur = self
                        .battle_ui
                        .planned_mana_buffs
                        .get(&kind)
                        .copied()
                        .unwrap_or(0);
                    let next = if delta > 0 {
                        if cur_total < snap.turn_mana_available {
                            cur.saturating_add(delta)
                        } else {
                            cur
                        }
                    } else {
                        (cur + delta).max(0)
                    };
                    if next <= 0 {
                        self.battle_ui.planned_mana_buffs.remove(&kind);
                    } else {
                        self.battle_ui.planned_mana_buffs.insert(kind, next);
                    }
                }
                BattleUiAction::ActivatePlannedMana => {
                    let buffs = self.battle_ui.planned_mana_buffs.clone();
                    match self
                        .engine
                        .apply(GameCommand::ActivateManaEffects { buffs })
                    {
                        Ok(_) => {
                            self.battle_ui.planned_mana_buffs.clear();
                        }
                        Err(err) => {
                            self.state
                                .toasts
                                .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                        }
                    }
                }
                BattleUiAction::ToggleCheatsheet(item_id) => {
                    self.battle_ui.open_cheatsheets.toggle(item_id);
                }
                BattleUiAction::ToggleQuiverAmmo(item_id) => {
                    self.battle_ui.open_quiver_ammo.toggle(item_id);
                }
                BattleUiAction::UseWeaponSlot {
                    item_id,
                    slot_index,
                } => {
                    let key = (item_id, slot_index);
                    match self.engine.apply(GameCommand::UseWeaponSlotAction {
                        item_id,
                        slot_index,
                    }) {
                        Ok(_) => {
                            self.battle_ui.slot_errors.remove(&key);
                        }
                        Err(err) => {
                            let msg = err.to_string();
                            self.battle_ui.slot_errors.insert(key, msg.clone());
                            self.state.toasts.push(msg, Tone::Rose, TOAST_DURATION_SECS);
                        }
                    }
                }
                BattleUiAction::ClearVitalLog => {
                    self.battle_ui.clear_vital_log();
                }
            }
        }
    }

    fn command_touches_pending_deposit(&self, cmd: &game_core::GameCommand) -> bool {
        match cmd {
            game_core::GameCommand::UpdateItem { id, .. }
            | game_core::GameCommand::RemoveItem { id }
            | game_core::GameCommand::MoveItem { id, .. }
            | game_core::GameCommand::EquipItem { id }
            | game_core::GameCommand::UnequipItem { id }
            | game_core::GameCommand::SplitItem { id, .. }
            | game_core::GameCommand::UseItem { id, .. }
            | game_core::GameCommand::ModifyItemQuantity { id, .. }
            | game_core::GameCommand::MoveItemRelative { id, .. } => {
                self.pending_deposit_ids.contains(id)
            }
            game_core::GameCommand::SwapItems {
                first_id,
                second_id,
            } => {
                self.pending_deposit_ids.contains(first_id)
                    || self.pending_deposit_ids.contains(second_id)
            }
            game_core::GameCommand::MergeItems {
                target_id,
                source_id,
            } => {
                self.pending_deposit_ids.contains(target_id)
                    || self.pending_deposit_ids.contains(source_id)
            }
            _ => false,
        }
    }

    fn toggle_inventory_expand(&mut self, id: u64, is_wagon: bool) {
        let reveals = if is_wagon {
            &mut self.inv_ui.expanded_wagon_ids
        } else {
            &mut self.inv_ui.expanded_item_ids
        };
        reveals.toggle(id);
    }

    fn handle_inventory_drop(
        &mut self,
        dragged_id: u64,
        from_location: ItemLocation,
        target_item: Option<(u64, ItemLocation, inventory_screen::ItemDropZone)>,
        target_section: Option<ItemLocation>,
    ) {
        let from_wagon = from_location == ItemLocation::Wagon;

        if let Some((other_id, other_loc, zone)) = target_item {
            let to_wagon = other_loc == ItemLocation::Wagon;
            match (from_wagon, to_wagon) {
                (true, true) => {
                    let wcmd = match zone {
                        inventory_screen::ItemDropZone::Swap => WagonCommand::SwapItems {
                            first_id: dragged_id,
                            second_id: other_id,
                        },
                        inventory_screen::ItemDropZone::Before => WagonCommand::MoveItemRelative {
                            id: dragged_id,
                            anchor_id: other_id,
                            after: false,
                        },
                        inventory_screen::ItemDropZone::After => WagonCommand::MoveItemRelative {
                            id: dragged_id,
                            anchor_id: other_id,
                            after: true,
                        },
                    };
                    self.dispatch_wagon_command(wcmd, None);
                }
                (false, true) => {
                    let after = matches!(zone, inventory_screen::ItemDropZone::After);
                    self.dispatch_wagon_deposit(dragged_id, Some(other_id), after);
                }
                (true, false) => {
                    let after = matches!(zone, inventory_screen::ItemDropZone::After);
                    self.dispatch_wagon_withdraw(dragged_id, other_loc, Some(other_id), after);
                }
                (false, false) => {
                    let cmd = match zone {
                        inventory_screen::ItemDropZone::Swap => game_core::GameCommand::SwapItems {
                            first_id: dragged_id,
                            second_id: other_id,
                        },
                        inventory_screen::ItemDropZone::Before => {
                            game_core::GameCommand::MoveItemRelative {
                                id: dragged_id,
                                anchor_id: other_id,
                                after: false,
                            }
                        }
                        inventory_screen::ItemDropZone::After => {
                            game_core::GameCommand::MoveItemRelative {
                                id: dragged_id,
                                anchor_id: other_id,
                                after: true,
                            }
                        }
                    };
                    if let Err(err) = self.engine.apply(cmd) {
                        self.state
                            .toasts
                            .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                    }
                }
            }
        } else if let Some(dest) = target_section
            && dest != from_location
        {
            if from_wagon {
                self.dispatch_wagon_withdraw(dragged_id, dest, None, false);
            } else if dest == ItemLocation::Wagon {
                self.dispatch_wagon_deposit(dragged_id, None, false);
            } else if let Err(err) = self.engine.apply(game_core::GameCommand::MoveItem {
                id: dragged_id,
                destination: dest,
            }) {
                self.state
                    .toasts
                    .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
            }
        }
    }

    fn apply_inventory_actions(&mut self, actions: Vec<InventoryUiAction>) {
        for action in actions {
            match action {
                InventoryUiAction::Command(cmd) => {
                    if self.command_touches_pending_deposit(&cmd) {
                        continue;
                    }
                    if let Err(err) = self.engine.apply(cmd) {
                        self.state
                            .toasts
                            .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                    }
                }
                InventoryUiAction::WagonCommand(cmd) => {
                    self.dispatch_wagon_command(cmd, None);
                }
                InventoryUiAction::DepositToWagon(local_id) => {
                    self.dispatch_wagon_deposit(local_id, None, false);
                }
                InventoryUiAction::WithdrawFromWagon { id, destination } => {
                    self.dispatch_wagon_withdraw(id, destination, None, false);
                }
                InventoryUiAction::ToggleExpand { id, is_wagon } => {
                    self.toggle_inventory_expand(id, is_wagon);
                }
                InventoryUiAction::StartDrag {
                    item_id,
                    from_location,
                    is_wearable,
                    start_x,
                    start_y,
                } => {
                    if from_location != ItemLocation::Wagon
                        && self.pending_deposit_ids.contains(&item_id)
                    {
                        continue;
                    }
                    self.inv_ui.drag = Some(inventory_screen::InventoryDragState {
                        item_id,
                        from_location,
                        is_wearable,
                        start_x,
                        start_y,
                        active: false,
                    });
                }
                InventoryUiAction::ActivateDrag => {
                    if let Some(drag) = &mut self.inv_ui.drag {
                        drag.active = true;
                    }
                }
                InventoryUiAction::FinishClick { id, is_wagon } => {
                    self.inv_ui.drag = None;
                    self.toggle_inventory_expand(id, is_wagon);
                }
                InventoryUiAction::FinishDrop {
                    dragged_id,
                    from_location,
                    target_item,
                    target_section,
                } => {
                    self.inv_ui.drag = None;
                    self.handle_inventory_drop(
                        dragged_id,
                        from_location,
                        target_item,
                        target_section,
                    );
                }
                InventoryUiAction::CancelDrag => {
                    self.inv_ui.drag = None;
                }
                InventoryUiAction::OpenSplitModal { id, is_wagon } => {
                    if !is_wagon && self.pending_deposit_ids.contains(&id) {
                        continue;
                    }
                    let found = if is_wagon {
                        self.wagon.items.iter().find(|i| i.id == id)
                    } else {
                        self.engine.inventory.iter().find(|i| i.id == id)
                    };
                    if let Some(item) = found {
                        self.focus.blur();
                        self.inv_ui.split_modal.open_for(item);
                    }
                }
                InventoryUiAction::CloseSplitModal => {
                    self.inv_ui.split_modal.close();
                    self.focus.blur();
                }
                InventoryUiAction::SetSplitAmount(amount) => {
                    self.inv_ui.split_modal.set_amount(amount);
                }
                InventoryUiAction::ConfirmSplit => {
                    if self.inv_ui.split_modal.is_wagon {
                        let cmd = WagonCommand::SplitItem {
                            id: self.inv_ui.split_modal.item_id,
                            split_amount: self.inv_ui.split_modal.split_amount,
                        };
                        self.dispatch_wagon_command(cmd, None);
                        self.inv_ui.split_modal.close();
                        self.focus.blur();
                    } else {
                        let cmd = game_core::GameCommand::SplitItem {
                            id: self.inv_ui.split_modal.item_id,
                            split_amount: self.inv_ui.split_modal.split_amount,
                        };
                        match self.engine.apply(cmd) {
                            Ok(_) => {
                                self.inv_ui.split_modal.close();
                                self.focus.blur();
                            }
                            Err(err) => {
                                self.state.toasts.push(
                                    err.to_string(),
                                    Tone::Rose,
                                    TOAST_DURATION_SECS,
                                );
                            }
                        }
                    }
                }
                InventoryUiAction::UseConsumable { id, is_wagon, kind } => {
                    self.handle_use_consumable(id, is_wagon, kind);
                }
                InventoryUiAction::OpenRepairModal(kit_id) => {
                    if self.pending_deposit_ids.contains(&kit_id) {
                        continue;
                    }
                    let armor = self.engine.armor_snapshot();
                    if armor.armor_max_hp <= 0 {
                        self.state.toasts.push(
                            "Nie masz założonej zbroi do naprawy.".to_string(),
                            Tone::Amber,
                            TOAST_DURATION_SECS,
                        );
                        continue;
                    }
                    if armor.armor_damage_taken <= 0 {
                        self.state.toasts.push(
                            "Pancerz jest w pełni sprawny (brak uszkodzeń).".to_string(),
                            Tone::Sky,
                            TOAST_DURATION_SECS,
                        );
                        continue;
                    }
                    if let Some(item) = self.engine.inventory.iter().find(|i| i.id == kit_id) {
                        self.focus.blur();
                        self.inv_ui.repair_modal.open_for(item, &armor);
                    }
                }
                InventoryUiAction::CloseRepairModal => {
                    self.inv_ui.repair_modal.close();
                    self.focus.blur();
                }
                InventoryUiAction::SetRepairHp(hp) => {
                    let max_hp = self.inv_ui.repair_modal.max_repairable_hp;
                    self.inv_ui.repair_modal.repair_hp = hp.clamp(1, max_hp.max(1));
                }
                InventoryUiAction::ConfirmRepairModal => {
                    self.handle_confirm_repair_modal();
                }
                InventoryUiAction::OpenCreateCategoryModal => {
                    self.focus.blur();
                    self.inv_ui.cat_modal.open_create();
                }
                InventoryUiAction::OpenRenameCategoryModal(id) => {
                    if let Some(cat) = self.engine.custom_categories.iter().find(|c| c.id == id) {
                        self.focus.blur();
                        self.inv_ui.cat_modal.open_rename(id, &cat.name);
                    }
                }
                InventoryUiAction::OpenLimitModal(loc) => {
                    let current = match loc {
                        ItemLocation::Stash => self.engine.stash_max_space,
                        ItemLocation::Wagon => self.wagon.max_space,
                        ItemLocation::Custom { id } => self
                            .engine
                            .custom_categories
                            .iter()
                            .find(|c| c.id == id)
                            .and_then(|c| c.max_space),
                        _ => None,
                    };
                    self.focus.blur();
                    self.inv_ui.cat_modal.open_limit(loc, current);
                }
                InventoryUiAction::CloseCategoryModal => {
                    self.inv_ui.cat_modal.close();
                    self.focus.blur();
                }
                InventoryUiAction::ToggleCategoryUnlimited => {
                    self.inv_ui.cat_modal.unlimited = !self.inv_ui.cat_modal.unlimited;
                }
                InventoryUiAction::ConfirmCategoryModal => {
                    if self.inv_ui.cat_modal.mode
                        == inventory_screen::CategoryModalMode::SetLimit(ItemLocation::Wagon)
                    {
                        match self.inv_ui.cat_modal.parse_limit() {
                            Ok(max_space) => {
                                self.dispatch_wagon_command(
                                    WagonCommand::SetSpaceLimit { max_space },
                                    None,
                                );
                                self.inv_ui.cat_modal.close();
                                self.focus.blur();
                            }
                            Err(msg) => {
                                self.state.toasts.push(msg, Tone::Rose, TOAST_DURATION_SECS);
                            }
                        }
                    } else {
                        match self.inv_ui.cat_modal.build_command() {
                            Ok(cmd) => match self.engine.apply(cmd) {
                                Ok(_) => {
                                    self.inv_ui.cat_modal.close();
                                    self.focus.blur();
                                }
                                Err(err) => {
                                    self.state.toasts.push(
                                        err.to_string(),
                                        Tone::Rose,
                                        TOAST_DURATION_SECS,
                                    );
                                }
                            },
                            Err(msg) => {
                                self.state.toasts.push(msg, Tone::Rose, TOAST_DURATION_SECS);
                            }
                        }
                    }
                }
                InventoryUiAction::OpenNewItemModal => {
                    self.focus.blur();
                    self.inv_ui.item_modal.open_new();
                }
                InventoryUiAction::OpenEditItemModal { id, is_wagon } => {
                    if !is_wagon && self.pending_deposit_ids.contains(&id) {
                        continue;
                    }
                    let found = if is_wagon {
                        self.wagon.items.iter().find(|i| i.id == id)
                    } else {
                        self.engine.inventory.iter().find(|i| i.id == id)
                    };
                    if let Some(item) = found {
                        self.focus.blur();
                        let rev = is_wagon.then_some(self.wagon.rev);
                        self.inv_ui.item_modal.open_edit(item, rev);
                    }
                }
                InventoryUiAction::CloseItemModal => {
                    self.inv_ui.item_modal.close();
                    self.focus.blur();
                }
                InventoryUiAction::SetItemCategory(idx) => {
                    self.inv_ui.item_modal.category_idx = idx;
                }
                InventoryUiAction::SetItemArmorTier(idx) => {
                    self.inv_ui.item_modal.apply_armor_tier_preset(idx);
                }
                InventoryUiAction::ResetItemArmorPreset => {
                    let tier_idx = self.inv_ui.item_modal.armor_tier_idx;
                    self.inv_ui.item_modal.apply_armor_tier_preset(tier_idx);
                }
                InventoryUiAction::SetItemContainerKind(idx) => {
                    self.inv_ui.item_modal.apply_container_kind_preset(idx);
                }
                InventoryUiAction::SetItemModStat(idx) => {
                    self.inv_ui.item_modal.mod_stat_idx = idx;
                }
                InventoryUiAction::SetItemModOp(idx) => {
                    self.inv_ui.item_modal.mod_op_idx = idx;
                }
                InventoryUiAction::SetItemModScope(idx) => {
                    self.inv_ui.item_modal.mod_scope_idx = idx;
                }
                InventoryUiAction::ToggleItemPockets => {
                    self.inv_ui.item_modal.has_pockets = !self.inv_ui.item_modal.has_pockets;
                }
                InventoryUiAction::ToggleItemWillPay => {
                    self.inv_ui.item_modal.will_pay = !self.inv_ui.item_modal.will_pay;
                }
                InventoryUiAction::AddItemDraftModifier => {
                    if let Err(msg) = self.inv_ui.item_modal.try_add_modifier() {
                        self.state.toasts.push(msg, Tone::Rose, TOAST_DURATION_SECS);
                    }
                }
                InventoryUiAction::RemoveItemDraftModifier(idx) => {
                    if idx < self.inv_ui.item_modal.modifiers.len() {
                        self.inv_ui.item_modal.modifiers.remove(idx);
                    }
                }
                InventoryUiAction::AddItemDraftAction => {
                    self.inv_ui.item_modal.add_action();
                }
                InventoryUiAction::SelectItemDraftAction(idx) => {
                    self.inv_ui.item_modal.select_action(Some(idx));
                }
                InventoryUiAction::RemoveItemDraftAction(idx) => {
                    self.inv_ui.item_modal.remove_action(idx);
                }
                InventoryUiAction::ConfirmItemModal => {
                    if self.inv_ui.item_modal.is_wagon {
                        let expected_rev = self.inv_ui.item_modal.wagon_edit_rev;
                        match self.inv_ui.item_modal.build_wagon_command() {
                            Ok(wcmd) => {
                                self.dispatch_wagon_command(wcmd, expected_rev);
                                self.inv_ui.item_modal.close();
                                self.focus.blur();
                            }
                            Err(msg) => {
                                self.state.toasts.push(msg, Tone::Rose, TOAST_DURATION_SECS);
                            }
                        }
                    } else {
                        match self.inv_ui.item_modal.build_command() {
                            Ok(cmd) => match self.engine.apply(cmd) {
                                Ok(_) => {
                                    self.inv_ui.item_modal.close();
                                    self.focus.blur();
                                }
                                Err(err) => {
                                    self.state.toasts.push(
                                        err.to_string(),
                                        Tone::Rose,
                                        TOAST_DURATION_SECS,
                                    );
                                }
                            },
                            Err(msg) => {
                                self.state.toasts.push(msg, Tone::Rose, TOAST_DURATION_SECS);
                            }
                        }
                    }
                }
            }
        }
    }

    fn handle_use_consumable(&mut self, id: u64, is_wagon: bool, kind: UseItemKind) {
        if is_wagon {
            let name = self
                .wagon
                .items
                .iter()
                .find(|i| i.id == id)
                .map(|i| i.name.clone())
                .unwrap_or_else(|| "Przedmiot".to_string());
            self.dispatch_wagon_command(WagonCommand::UseItem { id }, None);
            self.state.toasts.push(
                format!("Użyto z wozu: {name}"),
                Tone::Sky,
                TOAST_DURATION_SECS,
            );
            return;
        }
        if self.pending_deposit_ids.contains(&id) {
            return;
        }
        let Some(item_name) = self
            .engine
            .inventory
            .iter()
            .find(|i| i.id == id)
            .map(|i| i.name.clone())
        else {
            return;
        };
        let heal_override = match kind {
            UseItemKind::HealWithInput => {
                let raw = self
                    .inv_ui
                    .heal_drafts
                    .get(&id)
                    .map(|s| s.trim())
                    .unwrap_or("");
                match raw.parse::<i32>() {
                    Ok(v) if v > 0 => Some(v),
                    _ => {
                        self.state.toasts.push(
                            "Podaj wartość leczenia (HP) obok przycisku Użyj.".to_string(),
                            Tone::Amber,
                            TOAST_DURATION_SECS,
                        );
                        return;
                    }
                }
            }
            UseItemKind::HealHalfMaxHp => {
                let max_hp = self.engine.combat_snapshot().base_max_hp;
                Some(((max_hp as f64) / 2.0).round() as i32)
            }
            UseItemKind::GenericConsumable | UseItemKind::RepairKit | UseItemKind::None => None,
        };
        let hp_before = self.engine.combat_snapshot().base_current_hp;
        match self.engine.apply(game_core::GameCommand::UseItem { id, heal_override }) {
            Ok(events) => {
                let (remaining_qty, removed, heal_amount) = events
                    .iter()
                    .find_map(|ev| match ev {
                        game_core::DomainEvent::ItemUsed {
                            remaining_quantity,
                            removed,
                            heal_amount,
                            ..
                        } => Some((*remaining_quantity, *removed, *heal_amount)),
                        _ => None,
                    })
                    .unwrap_or((0, false, None));
                if removed {
                    self.inv_ui.expanded_item_ids.remove(&id);
                    self.inv_ui.heal_drafts.remove(&id);
                }
                if let Some(req_heal) = heal_amount
                    && req_heal > 0
                {
                    let snap = self.engine.combat_snapshot();
                    let actual = (snap.base_current_hp - hp_before).max(0);
                    if actual > 0 {
                        self.battle_ui.record_hp_adjust(actual);
                    }
                    self.battle_ui.snap_bars(&snap);
                    self.state.toasts.push(
                        format!(
                            "Użyto: {item_name} (+{actual} HP · {}/{} HP)",
                            snap.base_current_hp, snap.base_max_hp
                        ),
                        Tone::Emerald,
                        TOAST_DURATION_SECS,
                    );
                } else {
                    let suffix = if removed {
                        "zużyto ostatnią sztukę".to_string()
                    } else {
                        format!("pozostało: {remaining_qty}")
                    };
                    self.state.toasts.push(
                        format!("Użyto: {item_name} ({suffix})"),
                        Tone::Sky,
                        TOAST_DURATION_SECS,
                    );
                }
            }
            Err(err) => {
                self.state
                    .toasts
                    .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
            }
        }
    }

    fn handle_confirm_repair_modal(&mut self) {
        let kit_id = self.inv_ui.repair_modal.kit_id;
        let hp_amount = self.inv_ui.repair_modal.repair_hp;
        match self.engine.apply(game_core::GameCommand::RepairArmorWithKit {
            kit_id,
            hp_amount,
        }) {
            Ok(events) => {
                let silver_cost = events
                    .iter()
                    .find_map(|e| match e {
                        game_core::DomainEvent::ArmorRepaired { silver_cost, .. } => {
                            Some(*silver_cost)
                        }
                        _ => None,
                    })
                    .unwrap_or(0);
                if !self.engine.inventory.iter().any(|i| i.id == kit_id) {
                    self.inv_ui.expanded_item_ids.remove(&kit_id);
                }
                self.inv_ui.repair_modal.close();
                self.focus.blur();
                let armor = self.engine.armor_snapshot();
                self.battle_ui.record_armor_adjust(true, hp_amount);
                self.battle_ui.snap_bars(&self.engine.combat_snapshot());
                self.state.toasts.push(
                    format!(
                        "Naprawiono pancerz: +{hp_amount} HP ({}/{} HP · koszt: {silver_cost} Ag)",
                        armor.armor_current_hp, armor.armor_max_hp
                    ),
                    Tone::Emerald,
                    TOAST_DURATION_SECS,
                );
            }
            Err(err) => {
                self.state
                    .toasts
                    .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
            }
        }
    }

    fn apply_shop_actions(&mut self, actions: Vec<ShopUiAction>) {
        for action in actions {
            match action {
                ShopUiAction::Command(cmd) => {
                    if let Err(err) = self.engine.apply(cmd) {
                        self.state
                            .toasts
                            .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                    }
                }
                ShopUiAction::SelectTab(tab) => {
                    self.shop_ui.active_tab = tab;
                    self.widgets.page_scroll.offset_y = 0.0;
                }
                ShopUiAction::ClearSearch => {
                    self.shop_ui.search_query.clear();
                }
                ShopUiAction::ToggleExpand(id) => {
                    self.shop_ui.expanded_ids.toggle(id);
                }
                ShopUiAction::OpenBuyModal(template_id) => {
                    if let Some(tpl) = self
                        .engine
                        .shop_catalog
                        .iter()
                        .find(|t| t.id == template_id)
                        .cloned()
                    {
                        self.focus.blur();
                        self.shop_ui.payment_modal.open_for(&tpl);
                    }
                }
                ShopUiAction::CloseBuyModal => {
                    self.shop_ui.payment_modal.close();
                    self.focus.blur();
                }
                ShopUiAction::PaymentQtyDelta(delta) => {
                    let next = (self.shop_ui.payment_modal.quantity as i32 + delta).clamp(1, 999);
                    self.shop_ui.payment_modal.quantity = next as u32;
                    self.shop_ui.payment_modal.qty_input = next.to_string();
                    self.shop_ui.payment_modal.recalculate_suggested_silver();
                }
                ShopUiAction::PaymentTogglePockets => {
                    self.shop_ui.payment_modal.with_pockets =
                        !self.shop_ui.payment_modal.with_pockets;
                    self.shop_ui.payment_modal.recalculate_suggested_silver();
                }
                ShopUiAction::PaymentBudgetDelta(delta) => {
                    let next =
                        (self.shop_ui.payment_modal.repair_budget as i32 + delta).clamp(1, 100_000);
                    self.shop_ui.payment_modal.repair_budget = next as u32;
                    self.shop_ui.payment_modal.repair_budget_input = next.to_string();
                    self.shop_ui.payment_modal.recalculate_suggested_silver();
                }
                ShopUiAction::ConfirmBuy => {
                    if let Some(cmd) = self.shop_ui.payment_modal.build_command() {
                        match self.engine.apply(cmd) {
                            Ok(_) => {
                                let name = self.shop_ui.payment_modal.item_name.clone();
                                self.shop_ui.payment_modal.close();
                                self.focus.blur();
                                self.state.toasts.push(
                                    format!("Dodano do ekwipunku: {name}"),
                                    Tone::Emerald,
                                    TOAST_DURATION_SECS,
                                );
                            }
                            Err(err) => {
                                self.state.toasts.push(
                                    err.to_string(),
                                    Tone::Rose,
                                    TOAST_DURATION_SECS,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    fn apply_actions(&mut self, actions: Vec<GalleryAction>) {
        for action in actions {
            match action {
                GalleryAction::ToggleReadOnly(on) => self.state.read_only = on,
                GalleryAction::OpenModal => {
                    self.focus.blur();
                    self.state.modal_open = true;
                }
                GalleryAction::CloseModal => {
                    self.state.modal_open = false;
                    self.focus.blur();
                }
                GalleryAction::PushToast(msg, tone) => {
                    self.state.toasts.push(msg, tone, TOAST_DURATION_SECS);
                }
                GalleryAction::DismissToast(id) => self.state.toasts.dismiss(id),
                GalleryAction::ClickButton(lbl) => {
                    self.state.clicks += 1;
                    self.state
                        .toasts
                        .push(format!("Kliknięto: {lbl}"), Tone::Primary, TOAST_DURATION_SECS);
                }
                GalleryAction::ClearSearch => self.state.search_val.clear(),
                GalleryAction::StepperDelta(d) => {
                    self.state.stepper_val = (self.state.stepper_val + d).clamp(0, 99);
                }
                GalleryAction::ToggleCheckbox => self.state.checked = !self.state.checked,
                GalleryAction::PickRadio(i) => self.state.radio_idx = i,
                GalleryAction::PickSegment(i) => self.state.seg_idx = i,
                GalleryAction::PickSelect(i) => self.state.select_idx = i,
                GalleryAction::PickUnderlineTab(i) => self.state.tab_underline = i,
                GalleryAction::PickPillsTab(i) => {
                    self.state.tab_pills = i;
                    self.widgets.table_scroll.offset_y = 0.0;
                }
                GalleryAction::DismissAlert => self.state.alert_open = false,
                GalleryAction::RestoreAlert => self.state.alert_open = true,
                GalleryAction::SelectRow(r) => self.state.selected_row = Some(r),
            }
        }
    }

    fn apply_strip_actions(&mut self, actions: Vec<StripShowcaseAction>) {
        for action in actions {
            match action {
                StripShowcaseAction::SetFilter(filter) => {
                    self.strip_ui.filter = filter;
                }
                StripShowcaseAction::ToggleSortA(col) => {
                    self.strip_ui.sort_a = Some(ui_kit::table::TableSort::toggled(
                        self.strip_ui.sort_a,
                        col,
                    ));
                }
                StripShowcaseAction::ToggleCheckB(idx) => {
                    if !self.strip_ui.checked_b.remove(&idx) {
                        self.strip_ui.checked_b.insert(idx);
                    }
                }
                StripShowcaseAction::ToggleCheckAllB => {
                    self.strip_ui.toggle_check_all_b();
                }
                StripShowcaseAction::ToggleExpandC(idx) => {
                    if !self.strip_ui.expanded_c.remove(&idx) {
                        self.strip_ui.expanded_c.insert(idx);
                    }
                }
                StripShowcaseAction::DemoFeedback(msg) => {
                    self.state.toasts.push(msg, Tone::Sky, TOAST_DURATION_SECS);
                }
            }
        }
    }

    fn populate_battle_cards_from_roll(&mut self, roll_idx: usize) {
        let Some(values) = self.roll_feed.card_values_for(roll_idx) else {
            return;
        };
        let stamina_slots = self.engine.combat_snapshot().stamina_slots;
        let weapon_ids: Vec<u64> = self
            .engine
            .inventory
            .iter()
            .filter(|i| {
                i.location == ItemLocation::Equipped
                    && matches!(
                        i.category,
                        game_core::ItemCategory::Melee
                            | game_core::ItemCategory::Ranged
                            | game_core::ItemCategory::Shield
                    )
            })
            .map(|i| i.id)
            .collect();

        if weapon_ids.is_empty() || stamina_slots == 0 {
            self.state.toasts.push(
                "Brak wyekwipowanej broni do uzupełnienia kart.".to_string(),
                Tone::Amber,
                TOAST_DURATION_SECS,
            );
            return;
        }

        let empty_slots: Vec<(u64, usize)> = weapon_ids
            .into_iter()
            .flat_map(|item_id| (0..stamina_slots).map(move |slot_index| (item_id, slot_index)))
            .filter(|key| {
                let slot_empty = self
                    .engine
                    .combat
                    .weapon_slots
                    .get(key)
                    .map(|s| s.card_input.is_none() && !s.used)
                    .unwrap_or(true);
                let draft_empty = self
                    .battle_ui
                    .slot_drafts
                    .get(key)
                    .map(|d| d.trim().is_empty())
                    .unwrap_or(true);
                slot_empty && draft_empty
            })
            .collect();

        if empty_slots.is_empty() {
            self.state.toasts.push(
                "Wszystkie sloty kart są już zajęte.".to_string(),
                Tone::Amber,
                TOAST_DURATION_SECS,
            );
            return;
        }

        let filled_count = values.len().min(empty_slots.len());
        for (&(item_id, slot_index), &val) in
            empty_slots.iter().zip(values.iter()).take(filled_count)
        {
            let key = (item_id, slot_index);
            self.battle_ui.slot_drafts.insert(key, val.to_string());
            self.battle_ui.slot_errors.remove(&key);
            let _ = self.engine.apply(game_core::GameCommand::SetWeaponSlotCard {
                item_id,
                slot_index,
                card_value: Some(val),
            });
        }

        let summary: Vec<String> = values
            .iter()
            .take(filled_count)
            .map(i32::to_string)
            .collect();
        self.state.toasts.push(
            format!("Wpisano karty: {}", summary.join(", ")),
            Tone::Sky,
            TOAST_DURATION_SECS,
        );
    }
}

struct RootRenderCtx<'render, 'frame> {
    view: AppView,
    online_mode: bool,
    ws_connected: bool,
    account_username: Option<&'render str>,
    logout_clicked: &'frame mut bool,
    engine: &'render GameEngine,
    char_ui: &'render CharacterScreenState,
    status_controls: &'frame mut StatusModalControls,
    char_strings: &'render CharacterScreenStrings,
    char_actions: &'frame mut Vec<CharacterUiAction>,
    battle_ui: &'render BattleScreenState,
    battle_strings: &'render BattleScreenStrings,
    battle_actions: &'frame mut Vec<BattleUiAction>,
    inv_ui: &'render InventoryScreenState,
    inv_strings: &'render InventoryScreenStrings,
    split_slider: &'frame mut SliderState,
    repair_slider: &'frame mut SliderState,
    item_controls: &'frame mut ItemModalControls,
    inv_actions: &'frame mut Vec<InventoryUiAction>,
    shop_ui: &'render ShopScreenState,
    shop_strings: &'render ShopScreenStrings,
    shop_actions: &'frame mut Vec<ShopUiAction>,
    strip_ui: &'render StripShowcaseState,
    strip_actions: &'frame mut Vec<StripShowcaseAction>,
    roll_feed_collapsed: bool,
    roll_feed_scroll: &'frame mut ScrollState,
    roll_feed_strings: &'render RollFeedStrings,
    roll_feed_outcome: &'frame mut RollFeedDockOutcome,
    state: &'render GalleryState,
    strings: &'render GalleryStrings,
    widgets: &'frame mut GalleryWidgets,
    next_view: &'frame mut Option<AppView>,
}

#[allow(clippy::too_many_arguments)]
fn render_top_toolbar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    view: AppView,
    online_mode: bool,
    ws_connected: bool,
    account_username: Option<&'render str>,
    logout_clicked: &mut bool,
    next_view: &mut Option<AppView>,
) {
    let t = ctx.theme;
    let mut header = Declaration::new();
    header
        .id(clay.id("TopToolbar"))
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
        .child_gap(t.space_lg)
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Left,
            LayoutAlignmentY::Center,
        ))
        .direction(LayoutDirection::LeftToRight)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_panel);

    clay.with(&header, |clay| {
        ui_text(
            clay,
            "Giera Kajzera",
            FONT_SANS_BOLD,
            t.font_md,
            t.text_primary,
        );

        let selected_tab = match view {
            AppView::Character => 0,
            AppView::Inventory => 1,
            AppView::Shop => 2,
            AppView::Battle => 3,
            AppView::Notes => 4,
            AppView::StripVariants | AppView::Gallery => usize::MAX,
        };

        let mut tab_slot = Declaration::new();
        tab_slot.layout().end();
        clay.with(&tab_slot, |clay| {
            if let Some(picked) = ui_tabs(
                clay,
                ctx,
                &TabsConfig {
                    id: "app-nav-tabs",
                    items: &APP_TABS,
                    selected: selected_tab,
                    style: TabStyle::Underline,
                    bypass_readonly: true,
                },
            ) {
                let target = match picked {
                    0 => AppView::Character,
                    1 => AppView::Inventory,
                    2 => AppView::Shop,
                    3 => AppView::Battle,
                    _ => AppView::Notes,
                };
                if target != view {
                    *next_view = Some(target);
                }
            }
        });

        ui_grow(clay, |_| {});

        if online_mode {
            ui_chip(
                clay,
                ctx,
                if ws_connected {
                    "● Online"
                } else {
                    "○ Łączenie…"
                },
                if ws_connected {
                    Tone::Emerald
                } else {
                    Tone::Amber
                },
                ChipStyle::Subtle,
            );
            if let Some(uname) = account_username {
                ui_text_nowrap(clay, uname, FONT_SANS_BOLD, t.font_xs, t.text_secondary);
            }
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Subtle(Tone::Rose),
                    size: ButtonSize::Sm,
                    bypass_readonly: true,
                    meta: Some(ElementMeta::new("tb-logout", "button")),
                    ..ButtonConfig::new("tb-logout", "Wyloguj")
                },
            ) {
                *logout_clicked = true;
            }
        }
    });
}

fn render_app_toasts<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    state: &'render GalleryState,
    widgets: &mut GalleryWidgets,
) {
    let toast_views: Vec<ToastView<'_>> = state
        .toasts
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let slot = i.min(TOAST_IDS.len() - 1);
            ToastView::from_entry(
                e,
                Some(ElementMeta::new(TOAST_IDS[slot], "status")),
                Some(ElementMeta::new(TOAST_DISMISS_IDS[slot], "button")),
            )
        })
        .collect();
    if let Some(dismissed_id) = ui_toast_viewport(clay, ctx, "app-toasts", &toast_views) {
        widgets
            .actions
            .push(GalleryAction::DismissToast(dismissed_id));
    }
}

fn render_root<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    root: &mut RootRenderCtx<'render, '_>,
) {
    let t = ctx.theme;
    let mut root_decl = Declaration::new();
    root_decl
        .id(clay.id("AppRoot"))
        .layout()
        .width(grow!())
        .height(grow!())
        .padding(Padding::new(t.space_lg, t.space_lg, t.space_md, t.space_md))
        .child_gap(t.space_md)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .background_color(t.bg_canvas);

    clay.with(&root_decl, |clay| {
        render_top_toolbar(
            clay,
            ctx,
            root.view,
            root.online_mode,
            root.ws_connected,
            root.account_username,
            root.logout_clicked,
            root.next_view,
        );

        if root.view == AppView::Battle {
            render_battle_ap_bar(
                clay,
                ctx,
                root.battle_ui,
                root.battle_strings,
                root.battle_actions,
            );
        }

        if root.view == AppView::Notes {
            render_notes_screen(clay, ctx);
            return;
        }

        let mut page_scroll = root.widgets.page_scroll;
        let battle_scroll_y = page_scroll.offset_y;
        ui_scroll_area(
            clay,
            ctx,
            &ScrollAreaConfig {
                padding: t.space_2xs,
                gap: t.space_md,
                meta: Some(ElementMeta::new("page-scroll", "region")),
                scrollbar_meta: Some(ElementMeta::new("page-scrollbar", "scrollbar")),
                ..ScrollAreaConfig::new("page-scroll", grow!())
            },
            &mut page_scroll,
            |clay, ctx| match root.view {
                AppView::Character => {
                    render_character_screen(
                        clay,
                        ctx,
                        root.engine,
                        root.char_ui,
                        root.char_strings,
                        root.char_actions,
                    );
                }
                AppView::Battle => {
                    render_battle_screen(
                        clay,
                        ctx,
                        root.battle_ui,
                        root.battle_strings,
                        battle_scroll_y,
                        root.battle_actions,
                        |clay, ctx, max_height| {
                            *root.roll_feed_outcome = render_roll_feed_dock(
                                clay,
                                ctx,
                                root.roll_feed_collapsed,
                                max_height,
                                root.roll_feed_scroll,
                                root.roll_feed_strings,
                            );
                        },
                    );
                }
                AppView::Inventory => {
                    render_inventory_screen(
                        clay,
                        ctx,
                        root.engine,
                        root.inv_ui,
                        root.inv_strings,
                        root.inv_actions,
                    );
                }
                AppView::Shop => {
                    render_shop_screen(
                        clay,
                        ctx,
                        root.engine,
                        root.shop_ui,
                        root.shop_strings,
                        root.shop_actions,
                    );
                }
                AppView::Notes => {}
                AppView::StripVariants => {
                    render_strip_showcase(clay, ctx, root.strip_ui, root.strip_actions);
                }
                AppView::Gallery => {
                    render_gallery(clay, ctx, root.state, root.strings, root.widgets);
                }
            },
        );
        root.widgets.page_scroll = page_scroll;
    });

    if root.view == AppView::Character && root.char_ui.status_modal.open {
        render_status_modal(
            clay,
            ctx,
            root.char_ui,
            root.status_controls,
            root.char_strings,
            root.char_actions,
        );
    }

    if root.view == AppView::Inventory && root.inv_ui.any_modal_open() {
        render_inventory_modals(
            clay,
            ctx,
            root.inv_ui,
            root.inv_strings,
            root.split_slider,
            root.repair_slider,
            root.item_controls,
            root.inv_actions,
        );
    }

    if root.view == AppView::Shop && root.shop_ui.payment_modal.open {
        render_shop_payment_modal(clay, ctx, root.shop_ui, root.shop_strings, root.shop_actions);
    }

    if root.view == AppView::Gallery && root.state.modal_open {
        render_demo_modal(clay, ctx, root.widgets);
    }

    render_app_toasts(clay, ctx, root.state, root.widgets);
}

#[cfg(test)]
mod tests {
    use game_core::{CoreStat, StatKey};
    use ui_kit::testing::{HeadlessSink, measure_text_approx};

    use super::*;

    const TEST_W: f32 = 1280.0;
    const TEST_H: f32 = 860.0;
    const TEST_DT: f32 = 0.016;

    fn new_test_app() -> (ShowcaseApp, HeadlessSink) {
        let app = ShowcaseApp::new(TEST_W, TEST_H, false, |text, font_id, size| {
            measure_text_approx(text, font_id, size, 1.3).width
        });
        (app, HeadlessSink::default())
    }

    fn new_gallery_app() -> (ShowcaseApp, HeadlessSink) {
        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(!sink.has_test_id("nav-tab-variants"));
        assert!(!sink.has_test_id("tb-toggle-gallery"));
        assert!(!sink.has_test_id("tb-readonly"));
        app.view = AppView::Gallery;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        (app, sink)
    }

    fn has_animating_reveals(app: &ShowcaseApp) -> bool {
        app.inv_ui.expanded_item_ids.is_animating()
            || app.inv_ui.expanded_wagon_ids.is_animating()
            || app.shop_ui.expanded_ids.is_animating()
            || app.battle_ui.open_cheatsheets.is_animating()
            || app.battle_ui.open_quiver_ammo.is_animating()
    }

    fn click_test_id(app: &mut ShowcaseApp, sink: &mut HeadlessSink, test_id: &str) {
        for _ in 0..15 {
            if !has_animating_reveals(app) {
                break;
            }
            app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, sink);
        }
        if !app.is_modal_open() && !test_id.starts_with("gal-sel-") {
            if !sink.has_test_id(test_id) {
                app.on_wheel(0.0, 420.0);
                app.update(TEST_W, TEST_H, 640.0, 450.0, false, TEST_DT, sink);
            }
            if sink.has_test_id(test_id) {
                let (_, cy) = sink.center_of(test_id);
                if cy > 780.0 {
                    app.on_wheel(0.0, cy - 450.0);
                    app.update(TEST_W, TEST_H, 640.0, 450.0, false, TEST_DT, sink);
                }
            }
        }
        let (x, y) = sink.center_of(test_id);
        app.update(TEST_W, TEST_H, x, y, false, TEST_DT, sink);
        app.update(TEST_W, TEST_H, x, y, true, TEST_DT, sink);
        app.update(TEST_W, TEST_H, x, y, false, TEST_DT, sink);
    }

    // ------------------------------------------------------------------
    // Character Tab ("Postać") 3-Column Layout & Status Effects Tests
    // ------------------------------------------------------------------

    #[test]
    fn character_tab_renders_3_column_client_layout_and_edits_name_level_and_stats() {
        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        // All 3 columns present: Character Card, Armor + Magia, Statusy
        assert_eq!(app.view, AppView::Character);
        assert!(sink.has_text("PODSTAWOWE ATRYBUTY"));
        assert!(sink.has_test_id("char-armor-card"));
        assert!(sink.has_test_id("char-magia-card"));
        assert!(sink.has_test_id("char-status-card"));
        assert!(sink.has_text("Punkty: 3"));
        assert!(sink.has_text("0 / 6"));
        assert!(sink.has_text("Brak statusów"));

        // Edit name
        click_test_id(&mut app, &mut sink, "char-name-input");
        app.on_text_input("char-name", "Geralt");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert_eq!(app.engine.character.name, "Geralt");

        // Increase level 1 -> 2, then spend 3 points into STR
        click_test_id(&mut app, &mut sink, "char-level-inc");
        assert_eq!(app.engine.character.level, 2);
        assert!(sink.has_text("Punkty: 5"));

        for _ in 0..3 {
            click_test_id(&mut app, &mut sink, "char-str-inc");
        }
        assert_eq!(app.engine.character.attributes.base(CoreStat::Str), 3);
        assert_eq!(app.engine.stat_total(&StatKey::MaxHp), 21); // 10 + 2 + 9
        assert!(sink.has_text("Punkty: 2"));
    }

    fn pick_modal_select(
        app: &mut ShowcaseApp,
        sink: &mut HeadlessSink,
        trigger_id: &str,
        option_id: &str,
    ) {
        click_test_id(app, sink, trigger_id);
        assert!(app.char_ui.status_modal.open, "modal must stay open when opening dropdown");

        // Scroll inside the floating select menu if the option is below the visible menu viewport
        let trig = sink.bbox_of(trigger_id);
        let menu_x = trig.x + trig.width * 0.5;
        let menu_y = trig.y + trig.height + 60.0;
        let visible_top = trig.y + trig.height + 6.0;
        let visible_bottom = trig.y + trig.height + 220.0;
        for _ in 0..8 {
            let opt = sink.bbox_of(option_id);
            let cy = opt.y + opt.height * 0.5;
            if cy >= visible_top && cy <= visible_bottom {
                break;
            }
            let delta = if cy > visible_bottom { 120.0 } else { -120.0 };
            app.on_wheel(0.0, delta);
            app.update(TEST_W, TEST_H, menu_x, menu_y, false, TEST_DT, sink);
        }

        click_test_id(app, sink, option_id);
        assert!(app.char_ui.status_modal.open, "modal must stay open after picking option");
    }

    #[test]
    fn status_modal_can_add_any_attribute_core_derived_armor_slots_and_custom() {
        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        // Open "+ Dodaj status" modal
        click_test_id(&mut app, &mut sink, "se-add-btn");
        assert!(app.char_ui.status_modal.open);
        assert!(sink.has_test_id("se-modal-dialog"));
        assert_eq!(sink.role_of("se-mod-stat-select"), Some("combobox"));

        // Enter status title
        click_test_id(&mut app, &mut sink, "se-input-title");
        app.on_text_input("se-input-title", "Błogosławieństwo");

        // 1) Add core attribute with AttributeOnly: +3 ZWI (DEX = 3, Defense NOT boosted by DEX)
        pick_modal_select(&mut app, &mut sink, "se-mod-stat-select", "se-stat-dex");
        pick_modal_select(&mut app, &mut sink, "se-mod-scope-select", "se-scope-direct");
        app.on_text_input("se-mod-value", "3");
        click_test_id(&mut app, &mut sink, "se-mod-add-btn");

        // 2) Add derived stat: +4 Obrona (picked from the single expandable stat list)
        pick_modal_select(&mut app, &mut sink, "se-mod-stat-select", "se-stat-def");
        app.on_text_input("se-mod-value", "4");
        click_test_id(&mut app, &mut sink, "se-mod-add-btn");

        // 3) Add derived armor slots: +2 Sloty zbroi (requires scrolling inside dropdown!)
        pick_modal_select(&mut app, &mut sink, "se-mod-stat-select", "se-stat-armor-slots");
        app.on_text_input("se-mod-value", "2");
        click_test_id(&mut app, &mut sink, "se-mod-add-btn");

        // 4) Add arbitrary custom attribute: +7 Szczęście (last option in dropdown)
        pick_modal_select(&mut app, &mut sink, "se-mod-stat-select", "se-stat-custom");
        app.on_text_input("se-mod-custom-name", "Szczęście");
        app.on_text_input("se-mod-value", "7");
        click_test_id(&mut app, &mut sink, "se-mod-add-btn");

        // Save status modal
        click_test_id(&mut app, &mut sink, "se-modal-save");
        assert!(!app.char_ui.status_modal.open);
        assert_eq!(app.engine.status_effects.len(), 1);

        // Verify ALL 4 modifiers took effect in game-core & rendered UI
        assert_eq!(app.engine.stat_total(&StatKey::Dex), 3);
        assert_eq!(app.engine.stat_total_for_derivatives(&StatKey::Dex), 0);
        assert_eq!(app.engine.stat_total(&StatKey::Defense), 14); // 10 base + 4 direct
        assert_eq!(app.engine.stat_total(&StatKey::MaxArmorSlots), 8); // 6 + 2
        assert_eq!(app.engine.stat_total(&StatKey::custom("Szczęście")), 7);
        assert!(sink.has_text("Błogosławieństwo"));
        assert!(sink.has_text("+7 Szczęście"));
        assert!(sink.has_text("0 / 8"));
        assert!(sink.has_text("poch: 0"));

        // Toggle status OFF -> everything reverts cleanly
        click_test_id(&mut app, &mut sink, "se-toggle-0");
        assert_eq!(app.engine.stat_total(&StatKey::Dex), 0);
        assert_eq!(app.engine.stat_total(&StatKey::Defense), 10);
        assert_eq!(app.engine.stat_total(&StatKey::MaxArmorSlots), 6);
        assert_eq!(app.engine.stat_total(&StatKey::custom("Szczęście")), 0);
        assert!(sink.has_text("0 / 6"));

        // Delete status -> list returns to "Brak statusów"
        click_test_id(&mut app, &mut sink, "se-del-0");
        assert!(app.engine.status_effects.is_empty());
        assert!(sink.has_text("Brak statusów"));

        // Regression: unraveling the stat dropdown and then closing the modal via × / Anuluj
        // must cleanly close both modal and dropdown with zero leftover dropdown nodes.
        click_test_id(&mut app, &mut sink, "se-add-btn");
        assert!(app.char_ui.status_modal.open);
        click_test_id(&mut app, &mut sink, "se-mod-stat-select");
        assert!(app.char_ui.status_modal.controls.stat_select.open);
        assert!(sink.has_test_id("se-stat-str"));

        click_test_id(&mut app, &mut sink, "se-modal-close");
        assert!(!app.char_ui.status_modal.open);
        assert!(!app.char_ui.status_modal.controls.stat_select.open);
        assert!(!sink.has_test_id("se-stat-str"));
        assert!(!sink.has_test_id("se-modal-dialog"));
    }

    // ------------------------------------------------------------------
    // Widget Gallery Regression Tests
    // ------------------------------------------------------------------

    #[test]
    fn gallery_renders_and_handles_inputs_select_and_controls() {
        let (mut app, mut sink) = new_gallery_app();
        assert!(sink.has_text("Przyciski & Kontrolki"));

        click_test_id(&mut app, &mut sink, "gal-text-input");
        app.on_text_input("gal-text", "Żółć łucznika");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert_eq!(app.state.text_val, "Żółć łucznika");

        click_test_id(&mut app, &mut sink, "gal-select");
        click_test_id(&mut app, &mut sink, "gal-sel-2");
        assert_eq!(app.state.select_idx, 2);

        click_test_id(&mut app, &mut sink, "gal-btn-pri");
        assert_eq!(app.state.clicks, 1);
    }

    #[test]
    fn gallery_modal_alert_and_table_interact() {
        let (mut app, mut sink) = new_gallery_app();

        click_test_id(&mut app, &mut sink, "gal-alert-x");
        assert!(!app.state.alert_open);
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(sink.has_test_id("gal-empty-btn"));

        click_test_id(&mut app, &mut sink, "gal-open-modal");
        assert!(app.state.modal_open);
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(sink.has_test_id("modal-dialog"));

        click_test_id(&mut app, &mut sink, "modal-ok");
        assert!(!app.state.modal_open);
    }

    #[test]
    fn gallery_underline_and_pill_tabs_switch_panels_and_filter_table() {
        let (mut app, mut sink) = new_gallery_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        assert_eq!(app.state.tab_underline, 0);
        assert!(sink.has_test_id("gal-utab-0"));
        assert!(sink.has_test_id("gal-utab-1"));
        assert!(sink.has_test_id("gal-utab-2"));
        assert!(sink.has_test_id("gal-utab-panel"));
        assert!(sink.has_text("Zakładka: Przegląd"));

        let (x1, y1) = sink.center_of("gal-utab-1");
        app.update_frame(TEST_W, TEST_H, x1, y1, true, true, TEST_DT, &mut sink);
        assert_eq!(app.state.tab_underline, 1);
        assert!(sink.has_text("Zakładka: Szczegóły"));
        let tab1 = sink.find_rect("gal-utab-1").expect("gal-utab-1");
        assert_eq!(tab1.color, app.theme.palette(Tone::Sky).bg_subtle);
        assert!(sink.borders.iter().any(|b| {
            b.bbox == tab1.bbox
                && b.border.bottom == app.theme.border_thick
                && b.border.color == app.theme.palette(Tone::Sky).border
        }));

        let (x2, y2) = sink.center_of("gal-utab-2");
        app.update_frame(TEST_W, TEST_H, x2, y2, true, true, TEST_DT, &mut sink);
        assert_eq!(app.state.tab_underline, 2);
        assert!(sink.has_text("Zakładka: Historia"));
        let tab2 = sink.find_rect("gal-utab-2").expect("gal-utab-2");
        assert_eq!(tab2.color, app.theme.palette(Tone::Purple).bg_subtle);
        assert!(sink.borders.iter().any(|b| {
            b.bbox == tab2.bbox
                && b.border.bottom == app.theme.border_thick
                && b.border.color == app.theme.palette(Tone::Purple).border
        }));
        app.update(TEST_W, TEST_H, x2, y2, false, TEST_DT, &mut sink);

        click_test_id(&mut app, &mut sink, "gal-utab-0");
        assert_eq!(app.state.tab_underline, 0);
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(sink.has_text("Zakładka: Przegląd"));

        assert!(sink.has_test_id("gal-row-0"));
        click_test_id(&mut app, &mut sink, "gal-ptab-1");
        assert_eq!(app.state.tab_pills, 1);
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(!sink.has_test_id("gal-row-0"));
        assert!(sink.has_test_id("gal-row-2"));
        assert!(sink.has_test_id("gal-row-5"));

        click_test_id(&mut app, &mut sink, "gal-ptab-0");
        assert_eq!(app.state.tab_pills, 0);
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(sink.has_test_id("gal-row-0"));
    }

    #[test]
    fn gallery_manual_page_and_table_scrollbar_dragging() {
        const COMPACT_H: f32 = 720.0;
        let mut app = ShowcaseApp::new(TEST_W, COMPACT_H, false, |text, font_id, size| {
            measure_text_approx(text, font_id, size, 1.3).width
        });
        let mut sink = HeadlessSink::default();

        app.view = AppView::Gallery;
        app.update(TEST_W, COMPACT_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert_eq!(app.view, AppView::Gallery);

        app.update(TEST_W, COMPACT_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        app.update(TEST_W, COMPACT_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(app.widgets.page_scroll.max_scroll() > 40.0);
        assert!(sink.has_test_id("page-scrollbar"));
        assert_eq!(sink.role_of("page-scrollbar"), Some("scrollbar"));

        let page_track = sink.bbox_of("page-scrollbar");
        let ptx = page_track.x + page_track.width * 0.5;
        let grab_y = page_track.y + 12.0;
        let utab_y_before = sink.bbox_of("gal-utab-0").y;

        app.update(TEST_W, COMPACT_H, ptx, grab_y, false, TEST_DT, &mut sink);
        app.update(TEST_W, COMPACT_H, ptx, grab_y, true, TEST_DT, &mut sink);
        assert!(app.widgets.page_scroll.dragging);
        assert!(app.widgets.page_scroll.offset_y.abs() < 0.01);

        app.update(
            TEST_W,
            COMPACT_H,
            ptx - 100.0,
            page_track.y + page_track.height,
            true,
            TEST_DT,
            &mut sink,
        );
        let max_page_scroll = app.widgets.page_scroll.max_scroll();
        assert!((app.widgets.page_scroll.offset_y - max_page_scroll).abs() < 0.5);
        assert!(sink.bbox_of("gal-utab-0").y < utab_y_before - 20.0);

        app.update(TEST_W, COMPACT_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(!app.widgets.page_scroll.dragging);
        let settled_track_h = sink.bbox_of("page-scrollbar").height;
        let settled_offset = app.widgets.page_scroll.offset_y;
        for _ in 0..25 {
            app.update(TEST_W, COMPACT_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        }
        assert!(
            (sink.bbox_of("page-scrollbar").height - settled_track_h).abs() < 0.01,
            "page scrollbar height drifted"
        );
        assert!(
            (app.widgets.page_scroll.offset_y - settled_offset).abs() < 0.01,
            "page scroll offset drifted"
        );

        assert!(app.widgets.table_scroll.max_scroll() > 20.0);
        assert!(sink.has_test_id("gal-table-scrollbar"));
        let tbl_track = sink.bbox_of("gal-table-scrollbar");
        let ttx = tbl_track.x + tbl_track.width * 0.5;
        let row0_y_before = sink.bbox_of("gal-row-0").y;

        let tbl_bottom_y = tbl_track.y + tbl_track.height - 4.0;
        app.update(TEST_W, COMPACT_H, ttx, tbl_bottom_y, false, TEST_DT, &mut sink);
        app.update(TEST_W, COMPACT_H, ttx, tbl_bottom_y, true, TEST_DT, &mut sink);
        app.update(TEST_W, COMPACT_H, ttx, tbl_bottom_y, false, TEST_DT, &mut sink);
        assert!(app.widgets.table_scroll.offset_y > app.widgets.table_scroll.max_scroll() * 0.7);
        assert!(sink.bbox_of("gal-row-0").y < row0_y_before - 10.0);

        let tbl_top_y = tbl_track.y + 4.0;
        app.update(TEST_W, COMPACT_H, ttx, tbl_top_y, false, TEST_DT, &mut sink);
        app.update(TEST_W, COMPACT_H, ttx, tbl_top_y, true, TEST_DT, &mut sink);
        app.update(TEST_W, COMPACT_H, ttx, tbl_top_y, false, TEST_DT, &mut sink);
        assert!(app.widgets.table_scroll.offset_y < app.widgets.table_scroll.max_scroll() * 0.2);

        let page_top_y = page_track.y + 4.0;
        app.update(TEST_W, COMPACT_H, ptx, page_top_y, false, TEST_DT, &mut sink);
        app.update(TEST_W, COMPACT_H, ptx, page_top_y, true, TEST_DT, &mut sink);
        app.update(TEST_W, COMPACT_H, ptx, page_top_y, false, TEST_DT, &mut sink);
        assert!(app.widgets.page_scroll.offset_y < 1.0);
    }

    // ------------------------------------------------------------------
    // Shop ("Sklep") & Inventory ("Przedmioty") Headless Clay UI Tests
    // ------------------------------------------------------------------

    #[test]
    fn shop_tab_filters_buys_pocketed_clothing_and_repair_kit_via_payment_modal() {
        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        // Navigate to Sklep tab
        click_test_id(&mut app, &mut sink, "nav-tab-shop");
        assert_eq!(app.view, AppView::Shop);
        assert!(sink.has_test_id("economy-bar"));
        assert!(sink.has_test_id("shop-tab-all"));
        assert!(sink.has_test_id("shop-tab-weapons"));
        assert!(sink.has_test_id("shop-tab-protection"));
        assert!(sink.has_test_id("shop-tab-gear"));
        assert!(sink.has_test_id("shop-tab-consumables"));

        // Set 500 silver via Economy bar
        app.on_text_input("eco-silver", "500");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert_eq!(app.engine.wallet.silver, 500);

        // Filter to Ekwipunek tab + search "mieszczan" -> Kup is visible immediately without expanding
        click_test_id(&mut app, &mut sink, "shop-tab-gear");
        app.on_text_input("shop-search-input", "mieszczan");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(sink.has_text("Ubrania mieszczańskie"));
        assert!(sink.has_test_id("shop-buy-0"));

        click_test_id(&mut app, &mut sink, "shop-buy-0");
        assert!(app.shop_ui.payment_modal.open);
        assert!(app.shop_ui.expanded_ids.is_empty());
        assert_eq!(app.shop_ui.payment_modal.silver_input, "50");

        // Toggle "Z kieszeniami (+20%)" -> suggested silver updates to 60
        click_test_id(&mut app, &mut sink, "shop-pay-pockets");
        assert!(app.shop_ui.payment_modal.with_pockets);
        assert_eq!(app.shop_ui.payment_modal.silver_input, "60");

        // Typing a quantity directly into the editable quantity stepper updates quantity & suggested silver
        click_test_id(&mut app, &mut sink, "shop-pay-qty-val");
        app.on_text_input("shop-pay-qty", "3");
        assert_eq!(app.shop_ui.payment_modal.quantity, 3);
        assert_eq!(app.shop_ui.payment_modal.silver_input, "180");
        app.on_text_input("shop-pay-qty", "1");
        assert_eq!(app.shop_ui.payment_modal.quantity, 1);
        assert_eq!(app.shop_ui.payment_modal.silver_input, "60");

        click_test_id(&mut app, &mut sink, "shop-pay-confirm");
        assert!(!app.shop_ui.payment_modal.open);
        assert_eq!(app.engine.wallet.silver, 440);
        assert_eq!(app.engine.inventory.len(), 1);
        assert!(app.engine.inventory[0].has_pockets);

        // Switch to Zużywalne i Magia tab, search "zestaw naprawczy", open modal, bump budget +10 (100 -> 110 Ag -> cost 165 Ag), confirm
        click_test_id(&mut app, &mut sink, "shop-tab-consumables");
        app.on_text_input("shop-search-input", "zestaw naprawczy");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "shop-item-0");
        click_test_id(&mut app, &mut sink, "shop-buy-0");
        assert!(app.shop_ui.payment_modal.is_repair_kit);
        assert_eq!(app.shop_ui.payment_modal.repair_budget, 100);
        assert_eq!(app.shop_ui.payment_modal.silver_input, "150");

        click_test_id(&mut app, &mut sink, "shop-pay-budget-inc");
        assert_eq!(app.shop_ui.payment_modal.repair_budget, 110);
        assert_eq!(app.shop_ui.payment_modal.silver_input, "165");

        click_test_id(&mut app, &mut sink, "shop-pay-confirm");
        assert!(!app.shop_ui.payment_modal.open);
        assert_eq!(app.engine.wallet.silver, 275);
        assert_eq!(app.engine.inventory.len(), 2);
        assert_eq!(app.engine.inventory[1].repair_kit_silver, Some(110));
    }

    #[test]
    fn inventory_tab_equips_splits_merges_repair_kits_and_manages_custom_categories() {
        use game_core::{GameCommand, ItemLocation, Payment};

        let (mut app, mut sink) = new_test_app();
        // Seed inventory cleanly via engine commands
        app.engine
            .apply(GameCommand::BuyCatalogItem {
                template_id: "cons-mikstura-mala".to_string(),
                quantity: 5,
                payment: Payment::ZERO,
                with_pockets: false,
                repair_budget_silver: None,
            })
            .expect("buy 5 potions");
        app.engine
            .apply(GameCommand::BuyCatalogItem {
                template_id: "cloth-mieszczanskie".to_string(),
                quantity: 1,
                payment: Payment::ZERO,
                with_pockets: true,
                repair_budget_silver: None,
            })
            .expect("buy pocketed outfit");
        app.engine
            .apply(GameCommand::BuyCatalogItem {
                template_id: "armor-skorzana".to_string(),
                quantity: 1,
                payment: Payment::ZERO,
                with_pockets: false,
                repair_budget_silver: None,
            })
            .expect("buy leather armor");
        app.engine
            .apply(GameCommand::BuyCatalogItem {
                template_id: "repair-kit".to_string(),
                quantity: 1,
                payment: Payment::ZERO,
                with_pockets: false,
                repair_budget_silver: Some(100),
            })
            .expect("buy repair kit");

        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "nav-tab-inventory");
        assert_eq!(app.view, AppView::Inventory);

        // 1) Split 5x Mała mikstura (slot 0) via Split Modal -> stays in Backpack (3x + 2x)
        click_test_id(&mut app, &mut sink, "inv-item-0");
        click_test_id(&mut app, &mut sink, "inv-split-0");
        assert!(app.inv_ui.split_modal.open);
        assert_eq!(app.inv_ui.split_modal.split_amount, 2); // half of 5
        click_test_id(&mut app, &mut sink, "inv-split-confirm");
        assert!(!app.inv_ui.split_modal.open);
        let potions: Vec<_> = app
            .engine
            .inventory
            .iter()
            .filter(|i| i.name == "Mała mikstura")
            .collect();
        assert_eq!(potions.len(), 2);
        assert_eq!(potions[0].quantity, 3);
        assert_eq!(potions[1].quantity, 2);
        assert_eq!(potions[0].location, ItemLocation::Backpack);
        assert_eq!(potions[1].location, ItemLocation::Backpack);

        // 2) Merge back to 5x via the dedicated Merge button on card 0
        click_test_id(&mut app, &mut sink, "inv-merge-0");
        let merged_potions: Vec<_> = app
            .engine
            .inventory
            .iter()
            .filter(|i| i.name == "Mała mikstura")
            .collect();
        assert_eq!(merged_potions.len(), 1);
        assert_eq!(merged_potions[0].quantity, 5);

        // 3) Equip pocketed outfit (slot 1) -> QuickSpace +5 (20 -> 25), then equip armor (slot 2) -> falls back to Backpack (+5)
        click_test_id(&mut app, &mut sink, "inv-item-1");
        click_test_id(&mut app, &mut sink, "inv-equip-1");
        assert_eq!(app.engine.stat_total(&StatKey::QuickSpace), 25);

        // After equipping outfit, outfit is now slot 0 (in Worn), potions=slot 1, leather=slot 2
        click_test_id(&mut app, &mut sink, "inv-item-2");
        click_test_id(&mut app, &mut sink, "inv-equip-2");
        assert_eq!(app.engine.stat_total(&StatKey::QuickSpace), 20);
        assert_eq!(app.engine.stat_total(&StatKey::BackpackSpace), 19); // 14 + 5 fallback
        app.widgets.page_scroll.offset_y = 0.0;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        // Verify Postać -> ZBROJA panel reflects the worn Leather armor (1 / 6, 5/5 HP card + legend)
        click_test_id(&mut app, &mut sink, "nav-tab-character");
        assert!(sink.has_text("1 / 6"));
        assert!(sink.has_text("5/5 HP"));
        assert!(sink.has_text("CAŁE"));
        assert!(sink.has_text("ZNISZCZONE"));

        // 4) Back to Przedmioty: create custom category, set Stash limit, block deleting non-empty custom category
        click_test_id(&mut app, &mut sink, "nav-tab-inventory");
        click_test_id(&mut app, &mut sink, "inv-add-cat-btn");
        assert!(app.inv_ui.cat_modal.open);
        app.on_text_input("inv-cat-name", "Juki konia");
        click_test_id(&mut app, &mut sink, "inv-cat-save");
        assert_eq!(app.engine.custom_categories.len(), 1);
        assert_eq!(app.engine.custom_categories[0].name, "Juki konia");
        assert_eq!(app.engine.custom_categories[0].max_space, None);

        // Move potions into custom category via engine, then attempt to click Usuń -> blocked!
        let potion_id = app
            .engine
            .inventory
            .iter()
            .find(|i| i.name == "Mała mikstura")
            .expect("potion")
            .id;
        let cat_id = app.engine.custom_categories[0].id;
        app.engine
            .apply(GameCommand::MoveItem {
                id: potion_id,
                destination: ItemLocation::Custom { id: cat_id },
            })
            .expect("move potion");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        click_test_id(&mut app, &mut sink, "inv-cat-del-0");
        assert_eq!(
            app.engine.custom_categories.len(),
            1,
            "non-empty custom category must not be deleted"
        );

        // Customize Stash space limit (unlimited -> 40)
        click_test_id(&mut app, &mut sink, "inv-stash-limit-btn");
        click_test_id(&mut app, &mut sink, "inv-cat-unlimited");
        app.on_text_input("inv-cat-limit", "40");
        click_test_id(&mut app, &mut sink, "inv-cat-save");
        assert_eq!(app.engine.stash_max_space, Some(40.0));

        // 5) Split Repair Kit by remaining_silver via UI Split Modal (100 Ag -> 50 + 50) & merge back
        // Current slot order: Worn (0=outfit, 1=leather), Backpack (2=repair kit), Custom (3=potions)
        click_test_id(&mut app, &mut sink, "inv-item-2");
        click_test_id(&mut app, &mut sink, "inv-split-2");
        assert!(app.inv_ui.split_modal.open);
        assert!(app.inv_ui.split_modal.is_repair_kit);
        assert_eq!(app.inv_ui.split_modal.split_amount, 50);
        click_test_id(&mut app, &mut sink, "inv-split-confirm");
        let kits: Vec<_> = app
            .engine
            .inventory
            .iter()
            .filter(|i| i.is_repair_kit())
            .collect();
        assert_eq!(kits.len(), 2);
        assert_eq!(kits[0].repair_kit_silver, Some(50));
        assert_eq!(kits[1].repair_kit_silver, Some(50));
        assert_eq!(kits[0].location, ItemLocation::Backpack);
        assert_eq!(kits[1].location, ItemLocation::Backpack);

        // Merge the two 50 Ag Repair Kits back into one 100 Ag kit via Merge button
        click_test_id(&mut app, &mut sink, "inv-merge-2");
        let merged_kits: Vec<_> = app
            .engine
            .inventory
            .iter()
            .filter(|i| i.is_repair_kit())
            .collect();
        assert_eq!(merged_kits.len(), 1);
        assert_eq!(merged_kits[0].repair_kit_silver, Some(100));
    }

    fn drag_test_id(
        app: &mut ShowcaseApp,
        sink: &mut HeadlessSink,
        from_id: &str,
        to_id: &str,
    ) {
        let (x1, y1) = sink.center_of(from_id);
        let (x2, y2) = sink.center_of(to_id);
        // Hover start, press down
        app.update(TEST_W, TEST_H, x1, y1, false, TEST_DT, sink);
        app.update(TEST_W, TEST_H, x1, y1, true, TEST_DT, sink);
        // Drag over target (activates drag ghost + drop highlight)
        app.update(TEST_W, TEST_H, x2, y2, true, TEST_DT, sink);
        assert!(
            sink.has_test_id("inv-drag-ghost"),
            "drag ghost must render while dragging {from_id} -> {to_id}"
        );
        // Release on target
        app.update(TEST_W, TEST_H, x2, y2, false, TEST_DT, sink);
        assert!(app.inv_ui.drag.is_none());
    }

    #[test]
    fn inventory_drag_and_drop_moves_between_sections_equips_to_worn_and_swaps_items() {
        use game_core::{GameCommand, ItemLocation, Payment};

        let (mut app, mut sink) = new_test_app();
        // Seed 3 items in Backpack: Miecz długi, Sztylet, Zbroja skórzana
        for tpl in ["melee-miecz-dlugi", "melee-topor", "armor-skorzana"] {
            app.engine
                .apply(GameCommand::BuyCatalogItem {
                    template_id: tpl.to_string(),
                    quantity: 1,
                    payment: Payment::ZERO,
                    with_pockets: false,
                    repair_budget_silver: None,
                })
                .expect("buy item");
        }
        let sword_id = app.engine.inventory[0].id;
        let dagger_id = app.engine.inventory[1].id;
        let leather_id = app.engine.inventory[2].id;

        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "nav-tab-inventory");
        assert_eq!(app.view, AppView::Inventory);

        // 1) Drag Miecz długi (inv-item-0 in Plecak) -> Podręczne (inv-sec-eq)
        drag_test_id(&mut app, &mut sink, "inv-item-0", "inv-sec-eq");
        assert_eq!(
            app.engine
                .inventory
                .iter()
                .find(|i| i.id == sword_id)
                .unwrap()
                .location,
            ItemLocation::Equipped
        );

        // 2) Cross-section swap: drag Miecz długi (now inv-item-0 in Podręczne) onto Sztylet (inv-item-1 in Plecak)
        drag_test_id(&mut app, &mut sink, "inv-item-0", "inv-item-1");
        assert_eq!(
            app.engine
                .inventory
                .iter()
                .find(|i| i.id == dagger_id)
                .unwrap()
                .location,
            ItemLocation::Equipped
        );
        assert_eq!(
            app.engine
                .inventory
                .iter()
                .find(|i| i.id == sword_id)
                .unwrap()
                .location,
            ItemLocation::Backpack
        );

        // 3) Same-section swap: drag Miecz długi (inv-item-1 in Plecak) onto Zbroja skórzana (inv-item-2 in Plecak)
        let pos_sword_before = app
            .engine
            .inventory
            .iter()
            .position(|i| i.id == sword_id)
            .unwrap();
        let pos_leather_before = app
            .engine
            .inventory
            .iter()
            .position(|i| i.id == leather_id)
            .unwrap();
        drag_test_id(&mut app, &mut sink, "inv-item-1", "inv-item-2");
        assert_eq!(
            app.engine
                .inventory
                .iter()
                .position(|i| i.id == sword_id)
                .unwrap(),
            pos_leather_before
        );
        assert_eq!(
            app.engine
                .inventory
                .iter()
                .position(|i| i.id == leather_id)
                .unwrap(),
            pos_sword_before
        );

        // 4) Drag wearable Zbroja skórzana (now inv-item-1 in Plecak) -> Na sobie (inv-sec-worn) equips it!
        drag_test_id(&mut app, &mut sink, "inv-item-1", "inv-sec-worn");
        assert_eq!(
            app.engine
                .inventory
                .iter()
                .find(|i| i.id == leather_id)
                .unwrap()
                .location,
            ItemLocation::Worn
        );

        // 5) Insert between 2 items: add a 3rd item to Backpack so Backpack has [sword, potion]
        // and drag dagger from Podręczne right into the top edge of potion -> lands in the middle: [sword, dagger, potion]!
        app.engine
            .apply(GameCommand::BuyCatalogItem {
                template_id: "melee-buzdygan".to_string(),
                quantity: 1,
                payment: Payment::ZERO,
                with_pockets: false,
                repair_budget_silver: None,
            })
            .expect("buy potion");
        let potion_id = app.engine.inventory.last().unwrap().id;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        // Slot indices now: Worn (0=leather), Podręczne (1=dagger), Plecak (2=sword, 3=potion)
        let (x1, y1) = sink.center_of("inv-item-1");
        let potion_box = sink.bbox_of("inv-item-3");
        let x2 = potion_box.x + potion_box.width * 0.5;
        let y2 = potion_box.y + 2.0; // top edge of potion -> InsertBefore(potion) = between sword and potion!

        app.update(TEST_W, TEST_H, x1, y1, false, TEST_DT, &mut sink);
        app.update(TEST_W, TEST_H, x1, y1, true, TEST_DT, &mut sink);
        app.update(TEST_W, TEST_H, x2, y2, true, TEST_DT, &mut sink);
        assert!(
            sink.has_test_id("inv-drop-line"),
            "insertion line must render when hovering top/bottom edge of an item"
        );
        app.update(TEST_W, TEST_H, x2, y2, false, TEST_DT, &mut sink);

        let backpack_order: Vec<u64> = app
            .engine
            .inventory
            .iter()
            .filter(|i| i.location == ItemLocation::Backpack)
            .map(|i| i.id)
            .collect();
        assert_eq!(backpack_order, vec![sword_id, dagger_id, potion_id]);

        // 6) Same-section organize: drag potion (now inv-item-3) to top edge of sword (inv-item-1) -> [potion, sword, dagger]
        let (px, py) = sink.center_of("inv-item-3");
        let sword_box = sink.bbox_of("inv-item-1");
        let sx = sword_box.x + sword_box.width * 0.5;
        let sy = sword_box.y + 2.0;

        app.update(TEST_W, TEST_H, px, py, false, TEST_DT, &mut sink);
        app.update(TEST_W, TEST_H, px, py, true, TEST_DT, &mut sink);
        app.update(TEST_W, TEST_H, sx, sy, true, TEST_DT, &mut sink);
        assert!(sink.has_test_id("inv-drop-line"));
        app.update(TEST_W, TEST_H, sx, sy, false, TEST_DT, &mut sink);

        let backpack_order_after: Vec<u64> = app
            .engine
            .inventory
            .iter()
            .filter(|i| i.location == ItemLocation::Backpack)
            .map(|i| i.id)
            .collect();
        assert_eq!(backpack_order_after, vec![potion_id, sword_id, dagger_id]);
    }

    #[test]
    fn table_variants_tab_renders_all_four_variants_and_interacts_cleanly() {
        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        app.view = AppView::StripVariants;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert_eq!(app.view, AppView::StripVariants);
        assert!(sink.has_test_id("var-sec-a"));
        assert!(sink.has_test_id("var-sec-b"));
        assert!(sink.has_test_id("var-sec-c"));
        assert!(sink.has_test_id("var-sec-d"));
        assert!(sink.has_test_id("tbl-variant-a"));

        // Variant A: clicking sortable Price header flips Desc -> Asc
        assert_eq!(
            app.strip_ui.sort_a,
            Some(ui_kit::table::TableSort {
                col: 4,
                dir: ui_kit::table::SortDirection::Desc,
            })
        );
        click_test_id(&mut app, &mut sink, "tbl-a-sort-price");
        assert_eq!(
            app.strip_ui.sort_a,
            Some(ui_kit::table::TableSort {
                col: 4,
                dir: ui_kit::table::SortDirection::Asc,
            })
        );

        // Filter to Variant B: multi-select checkboxes + select all
        click_test_id(&mut app, &mut sink, "var-filter-b");
        assert!(!sink.has_test_id("var-sec-a"));
        assert!(sink.has_test_id("var-sec-b"));
        assert!(sink.has_test_id("tbl-variant-b"));
        assert_eq!(app.strip_ui.checked_b.len(), 1);
        click_test_id(&mut app, &mut sink, "tbl-b-chk-all");
        assert_eq!(app.strip_ui.checked_b.len(), 4);

        // Filter to Variant C: expandable detail drawer rows
        click_test_id(&mut app, &mut sink, "var-filter-c");
        assert!(sink.has_test_id("var-sec-c"));
        assert!(sink.has_test_id("tbl-variant-c"));
        assert!(app.strip_ui.expanded_c.contains(&0));
        assert!(!app.strip_ui.expanded_c.contains(&1));
        click_test_id(&mut app, &mut sink, "tbl-c-row-1");
        assert!(app.strip_ui.expanded_c.contains(&1));

        // Filter to Variant D: compact striped ledger with totals footer
        click_test_id(&mut app, &mut sink, "var-filter-d");
        assert!(sink.has_test_id("var-sec-d"));
        assert!(sink.has_test_id("tbl-variant-d"));
        assert!(sink.has_text("BILANS SESJI"));

        // Filter back to All
        click_test_id(&mut app, &mut sink, "var-filter-all");
        assert!(sink.has_test_id("var-sec-a"));
        assert!(sink.has_test_id("var-sec-b"));
        assert!(sink.has_test_id("var-sec-c"));
        assert!(sink.has_test_id("var-sec-d"));
    }

    #[test]
    fn morningstar_action_cards_have_equal_widths_and_matched_row_heights() {
        use game_core::{GameCommand, Payment};

        let (mut app, mut sink) = new_test_app();
        app.engine
            .apply(GameCommand::BuyCatalogItem {
                template_id: "melee-morningstar".to_string(),
                quantity: 1,
                payment: Payment::ZERO,
                with_pockets: false,
                repair_budget_silver: None,
            })
            .expect("buy morningstar");

        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "nav-tab-inventory");
        click_test_id(&mut app, &mut sink, "inv-item-0");

        // Morning star dwuręczny has 4 action cards (2 rows × 2 columns)
        let card_boxes: Vec<_> = sink
            .rects
            .iter()
            .filter(|r| r.meta.is_some_and(|m| m.test_id == "action-card"))
            .map(|r| r.bbox)
            .collect();
        assert_eq!(card_boxes.len(), 4, "expected 4 action cards");
        let (b0, b1, b2, b3) = (card_boxes[0], card_boxes[1], card_boxes[2], card_boxes[3]);

        // All 4 cards must have identical width!
        assert!(
            (b0.width - b1.width).abs() < 1.0,
            "row 1 widths differ: {} vs {}",
            b0.width,
            b1.width
        );
        assert!(
            (b2.width - b3.width).abs() < 1.0,
            "row 2 widths differ: {} vs {}",
            b2.width,
            b3.width
        );
        assert!(
            (b0.width - b2.width).abs() < 1.0,
            "row 1 vs row 2 widths differ: {} vs {}",
            b0.width,
            b2.width
        );
        // Each row's two cards must have identical height!
        assert!(
            (b0.height - b1.height).abs() < 1.0,
            "row 1 heights differ: {} vs {}",
            b0.height,
            b1.height
        );
        assert!(
            (b2.height - b3.height).abs() < 1.0,
            "row 2 heights differ: {} vs {}",
            b2.height,
            b3.height
        );
    }

    #[test]
    fn item_editor_preserves_adds_edits_and_deletes_action_cards() {
        use game_core::{GameCommand, Payment};

        let (mut app, mut sink) = new_test_app();
        app.engine
            .apply(GameCommand::BuyCatalogItem {
                template_id: "melee-morningstar".to_string(),
                quantity: 1,
                payment: Payment::ZERO,
                with_pockets: false,
                repair_budget_silver: None,
            })
            .expect("buy morningstar");
        assert_eq!(app.engine.inventory[0].actions.len(), 4);

        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "nav-tab-inventory");
        click_test_id(&mut app, &mut sink, "inv-item-0");
        click_test_id(&mut app, &mut sink, "inv-edit-0");
        assert!(app.inv_ui.item_modal.open);
        assert_eq!(app.inv_ui.item_modal.actions.len(), 4);

        // Regression test: saving without touching cards must NOT wipe existing action cards!
        click_test_id(&mut app, &mut sink, "inv-item-save");
        assert!(!app.inv_ui.item_modal.open);
        assert_eq!(
            app.engine.inventory[0].actions.len(),
            4,
            "editing an item must preserve existing action cards"
        );

        // Re-open, add a 5th action card, edit its fields, and save
        click_test_id(&mut app, &mut sink, "inv-edit-0");
        click_test_id(&mut app, &mut sink, "ie-act-add-btn");
        assert_eq!(app.inv_ui.item_modal.actions.len(), 5);
        assert_eq!(app.inv_ui.item_modal.selected_action_idx, Some(4));

        app.on_text_input(inventory_screen::FIELD_ACT_NAME, "Specjalny Cios");
        app.on_text_input(inventory_screen::FIELD_ACT_COST, "2.5");
        app.on_text_input(inventory_screen::FIELD_ACT_VAL, "7");
        app.on_text_input(inventory_screen::FIELD_ACT_HIT, "1k20+3");
        app.on_text_input(inventory_screen::FIELD_ACT_DMG, "2k8+4");
        app.on_text_input(inventory_screen::FIELD_ACT_RANGE, "2m");
        app.on_text_input(inventory_screen::FIELD_ACT_TARGETS, "2");
        app.on_text_input(inventory_screen::FIELD_ACT_TURN, "Gracza/Wroga");
        app.on_text_input(inventory_screen::FIELD_ACT_DESC, "Ogłusza||Odrzuca");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        click_test_id(&mut app, &mut sink, "inv-item-save");
        assert_eq!(app.engine.inventory[0].actions.len(), 5);
        let added = &app.engine.inventory[0].actions[4];
        assert_eq!(added.action_name, "Specjalny Cios");
        assert!((added.action_cost - 2.5).abs() < 1e-6);
        assert_eq!(added.card_value, 7);
        assert_eq!(added.hit_roll, "1k20+3");
        assert_eq!(added.damage_roll, "2k8+4");
        // Scroll page down so the 3rd row of action cards is inside the 800px viewport
        app.on_wheel(0.0, 350.0);
        app.update(TEST_W, TEST_H, 640.0, 450.0, false, TEST_DT, &mut sink);
        assert!(sink.has_text("Specjalny Cios"));

        // Scroll back up so inv-edit-0 is visible, delete the first action card, and save
        app.on_wheel(0.0, -350.0);
        app.update(TEST_W, TEST_H, 640.0, 450.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "inv-edit-0");
        click_test_id(&mut app, &mut sink, "ie-act-del-0");
        click_test_id(&mut app, &mut sink, "inv-item-save");
        assert_eq!(app.engine.inventory[0].actions.len(), 4);
    }

    #[test]
    fn item_editor_creates_armor_with_tier_preset_and_custom_overrides() {
        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "nav-tab-inventory");
        click_test_id(&mut app, &mut sink, "inv-add-item-btn");
        assert!(app.inv_ui.item_modal.open);

        app.on_text_input(inventory_screen::FIELD_ITEM_NAME, "Zbroja Mistrzowska");
        // Pick category "Zbroje" (menu opens scrolled to bottom on "Inne", so scroll menu up first)
        click_test_id(&mut app, &mut sink, "ie-cat-select");
        let trig = sink.bbox_of("ie-cat-select");
        app.on_wheel(0.0, -300.0);
        app.update(
            TEST_W,
            TEST_H,
            trig.x + trig.width * 0.5,
            trig.y + trig.height + 40.0,
            false,
            TEST_DT,
            &mut sink,
        );
        click_test_id(&mut app, &mut sink, "ie-cat-armor");
        // Pick tier "Płytowa" -> auto-fills Plate preset (HP 5, Red 3, Def 1, AP 0.5, Stam 0.25, Move 1.5)
        click_test_id(&mut app, &mut sink, "ie-tier-select");
        click_test_id(&mut app, &mut sink, "ie-tier-2");
        assert_eq!(app.inv_ui.item_modal.armor_hp_input, "5");
        assert_eq!(app.inv_ui.item_modal.armor_red_input, "3");
        assert_eq!(app.inv_ui.item_modal.armor_def_pen_input, "1");
        assert_eq!(app.inv_ui.item_modal.armor_ap_pen_input, "0.5");

        // Override HP=8, Reduction=4, Defense penalty=0
        app.on_text_input(inventory_screen::FIELD_ARMOR_HP, "8");
        app.on_text_input(inventory_screen::FIELD_ARMOR_RED, "4");
        app.on_text_input(inventory_screen::FIELD_ARMOR_DEF_PEN, "0");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        click_test_id(&mut app, &mut sink, "inv-item-save");
        assert!(!app.inv_ui.item_modal.open);
        assert_eq!(app.engine.inventory.len(), 1);

        // Equip to Worn and verify pooled ArmorSnapshot reflects custom stats
        click_test_id(&mut app, &mut sink, "inv-item-0");
        click_test_id(&mut app, &mut sink, "inv-equip-0");
        let snap = app.engine.armor_snapshot();
        assert_eq!(snap.armor_max_hp, 8);
        assert_eq!(snap.total_reduction, 4);
    }

    #[test]
    fn item_editor_adds_and_removes_individual_modifiers() {
        use game_core::StatKey;

        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "nav-tab-inventory");
        click_test_id(&mut app, &mut sink, "inv-add-item-btn");

        app.on_text_input(inventory_screen::FIELD_ITEM_NAME, "Amulet Mocy");
        // Scroll modal body down so modifier controls are visible in viewport
        let (sx, sy) = sink.center_of("inv-item-scroll");
        app.on_wheel(0.0, 400.0);
        app.update(TEST_W, TEST_H, sx, sy, false, TEST_DT, &mut sink);

        // Add modifier #1: SIŁ +2
        app.on_text_input(inventory_screen::FIELD_ITEM_MOD_VAL, "2");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "ie-mod-add-btn");
        assert_eq!(app.inv_ui.item_modal.modifiers.len(), 1);

        // Add modifier #2: Max HP +10
        click_test_id(&mut app, &mut sink, "ie-mod-stat-select");
        click_test_id(&mut app, &mut sink, "ie-stat-hp");
        app.on_text_input(inventory_screen::FIELD_ITEM_MOD_VAL, "10");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "ie-mod-add-btn");
        assert_eq!(app.inv_ui.item_modal.modifiers.len(), 2);

        // Remove the FIRST modifier (index 0), leaving only Max HP +10
        app.on_wheel(0.0, 400.0);
        app.update(TEST_W, TEST_H, sx, sy, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "ie-mod-rm-0");
        assert_eq!(app.inv_ui.item_modal.modifiers.len(), 1);
        assert_eq!(app.inv_ui.item_modal.modifiers[0].stat, StatKey::MaxHp);

        click_test_id(&mut app, &mut sink, "inv-item-save");
        assert_eq!(app.engine.inventory.len(), 1);
        assert_eq!(app.engine.inventory[0].modifiers.len(), 1);
        assert_eq!(app.engine.inventory[0].modifiers[0].stat, StatKey::MaxHp);
    }

    #[test]
    fn item_editor_shows_action_cards_only_for_weapons_shields_and_ammo() {
        use game_core::ItemCategory;

        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "nav-tab-inventory");
        click_test_id(&mut app, &mut sink, "inv-add-item-btn");
        assert!(app.inv_ui.item_modal.open);

        // Verify all 12 categories: Action Cards section appears ONLY when cat.has_combat_actions()
        for (cat_idx, cat) in ItemCategory::ALL.iter().enumerate() {
            app.inv_ui.item_modal.category_idx = cat_idx;
            app.inv_ui.item_modal.controls.scroll.offset_y = 0.0;
            app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
            let has_act_btn = sink.has_test_id("ie-act-add-btn");
            assert_eq!(
                has_act_btn,
                cat.has_combat_actions(),
                "category {cat:?} has_combat_actions()={} but ie-act-add-btn rendered={has_act_btn}",
                cat.has_combat_actions()
            );
            assert!(
                sink.has_test_id("ie-mod-table"),
                "redesigned modifiers table must always render for {cat:?}"
            );
        }
    }

    #[test]
    fn battle_tab_sticky_ap_bar_damage_calculator_and_no_consumables_belt() {
        use game_core::{CoreStat, DomainEvent, GameCommand, Payment};

        let (mut app, mut sink) = new_test_app();
        app.engine.apply(GameCommand::SetLevel { level: 5 }).unwrap();
        app.engine
            .apply(GameCommand::ModifyBaseStat {
                stat: CoreStat::Str,
                delta: 3,
            })
            .unwrap();
        // Equip 2 Plate armor fragments (10 Armor HP, 6 reduction)
        for _ in 0..2 {
            let ev = app
                .engine
                .apply(GameCommand::BuyCatalogItem {
                    template_id: "armor-plytowa".into(),
                    quantity: 1,
                    payment: Payment::default(),
                    with_pockets: false,
                    repair_budget_silver: None,
                })
                .unwrap();
            let id = ev
                .iter()
                .find_map(|e| match e {
                    DomainEvent::ItemAdded { item, .. } => Some(item.id),
                    _ => None,
                })
                .unwrap();
            app.engine.apply(GameCommand::EquipItem { id }).unwrap();
        }

        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "nav-tab-battle");
        assert_eq!(app.view, AppView::Battle);

        // Sticky AP bar sits OUTSIDE/ABOVE page-scroll so scrolling never hides it,
        // and stays compact/centered instead of spanning the entire viewport width
        let ap_bar_box = sink.bbox_of("battle-ap-bar");
        let scroll_box = sink.bbox_of("page-scroll");
        assert!(
            ap_bar_box.y + ap_bar_box.height <= scroll_box.y + 1.0,
            "sticky AP bar must be pinned above page-scroll"
        );
        assert!(
            ap_bar_box.width <= 900.0 && ap_bar_box.x > 40.0,
            "sticky AP bar should be centered and narrower than the full viewport"
        );
        // Consumables belt and Szczegóły Zbroi drawer were removed per user request
        assert!(!sink.has_text("Przedmioty Użytkowe"));
        assert!(!sink.has_test_id("battle-armor-drawer-btn"));

        // Physical damage: 10 - 6 reduction = 4 absorbed by armor (10 -> 6); no preview box rendered
        let base_max = app.engine.combat_snapshot().base_max_hp;
        app.on_text_input(battle_screen::FIELD_BATTLE_DMG, "10");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(!sink.has_text_containing("Po redukcji"));
        click_test_id(&mut app, &mut sink, "battle-apply-dmg-btn");
        assert_eq!(app.engine.combat_snapshot().armor_current_hp, 6);
        assert_eq!(app.engine.combat_snapshot().base_current_hp, base_max);

        // Magical damage: 5 bypasses armor and reduction -> hits Base HP directly
        click_test_id(&mut app, &mut sink, "battle-dmg-type-magical");
        app.on_text_input(battle_screen::FIELD_BATTLE_DMG, "5");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "battle-apply-dmg-btn");
        assert_eq!(app.engine.combat_snapshot().armor_current_hp, 6);
        assert_eq!(app.engine.combat_snapshot().base_current_hp, base_max - 5);

        // Verify HP bar glides smoothly & holds a trailing ghost bar on damage, then settles
        let target_hp_ratio = (base_max - 5) as f32 / base_max as f32;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, 0.05, &mut sink);
        assert!(
            app.battle_ui.hp_bar.current < 1.0 && app.battle_ui.hp_bar.current > target_hp_ratio,
            "HP bar should smoothly animate toward target: current={}, target={target_hp_ratio}",
            app.battle_ui.hp_bar.current
        );
        assert!(
            app.battle_ui.hp_bar.trailing > app.battle_ui.hp_bar.current,
            "HP bar should display a trailing damage-ghost bar"
        );
        for _ in 0..40 {
            app.update(TEST_W, TEST_H, 0.0, 0.0, false, 0.05, &mut sink);
        }
        assert!((app.battle_ui.hp_bar.current - target_hp_ratio).abs() < 0.01);
        assert!((app.battle_ui.hp_bar.trailing - target_hp_ratio).abs() < 0.01);

        // Manual Base HP heal (+1)
        click_test_id(&mut app, &mut sink, "battle-hp-inc");
        assert_eq!(app.engine.combat_snapshot().base_current_hp, base_max - 4);
        assert!(sink.has_test_id("battle-vital-log"));
        assert!(sink.has_text("+1 HP"));
        assert!(sink.has_text("Leczenie"));

        // Sticky AP controls: uniform heights, no round counter, -0.5 then Next Round resets AP
        assert!(!sink.has_text("Runda 1"));
        assert!(sink.has_text("Nowa runda →"));
        let expected_h = sink.bbox_of("battle-ap-input").height;
        for tid in [
            "battle-ap-dec",
            "battle-ap-set",
            "battle-ap-inc",
            "battle-next-round",
        ] {
            let h = sink.bbox_of(tid).height;
            assert!(
                (h - expected_h).abs() < 0.5,
                "sticky AP bar control {tid} height ({h}) must match input height ({expected_h})"
            );
        }
        let max_ap = app.engine.combat_snapshot().max_ap;
        click_test_id(&mut app, &mut sink, "battle-ap-dec");
        assert!((app.engine.combat_snapshot().current_ap - (max_ap - 0.5)).abs() < 1e-6);
        click_test_id(&mut app, &mut sink, "battle-next-round");
        assert_eq!(app.engine.combat.round_number, 2);
        assert!((app.engine.combat_snapshot().current_ap - max_ap).abs() < 1e-6);
    }

    #[test]
    fn battle_tab_magic_buffs_activate_cancel_and_end_day() {
        use game_core::{CoreStat, GameCommand, StatKey};

        let (mut app, mut sink) = new_test_app();
        app.engine.apply(GameCommand::SetLevel { level: 5 }).unwrap();
        for stat in [CoreStat::Str, CoreStat::Dex, CoreStat::Wis] {
            app.engine
                .apply(GameCommand::ModifyBaseStat { stat, delta: 3 })
                .unwrap();
        }
        let def_before = app.engine.stat_total(&StatKey::Defense);
        let mana_max = app.engine.combat_snapshot().max_mana;
        assert!(mana_max >= 5);

        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "nav-tab-battle");

        // Verify mana +/- buttons are aligned flush to the right edge of the Magic card
        let surv_box = sink.bbox_of("battle-survival-card");
        let card_box = sink.bbox_of("battle-magic-card");
        assert!(
            (surv_box.height - card_box.height).abs() < 1.0,
            "ZDROWIE & OBRAŻENIA and MAGIA I EFEKTY must match height when side-by-side (surv={}, magic={})",
            surv_box.height,
            card_box.height
        );
        let inc_def = sink.bbox_of("battle-mana-inc-def");
        let inc_dr = sink.bbox_of("battle-mana-inc-dr");
        let inc_other = sink.bbox_of("battle-mana-inc-other");
        let right_def = inc_def.x + inc_def.width;
        let right_dr = inc_dr.x + inc_dr.width;
        let right_other = inc_other.x + inc_other.width;
        let card_right = card_box.x + card_box.width;
        assert!((right_def - right_dr).abs() < 1.0);
        assert!((right_def - right_other).abs() < 1.0);
        assert!(
            (card_right - right_def) < 40.0,
            "mana + buttons should be flush right (card_right={card_right}, btn_right={right_def})"
        );

        // Stage +1 Defense and +1 Damage Reduction, then Activate
        click_test_id(&mut app, &mut sink, "battle-mana-inc-def");
        click_test_id(&mut app, &mut sink, "battle-mana-inc-dr");
        click_test_id(&mut app, &mut sink, "battle-mana-activate-btn");

        assert_eq!(app.engine.stat_total(&StatKey::Defense), def_before + 1);
        assert_eq!(app.engine.combat_snapshot().total_mitigation, 1);
        assert_eq!(app.engine.combat_snapshot().current_mana, mana_max - 2);

        // Cancel drops active buffs without refunding mana
        click_test_id(&mut app, &mut sink, "battle-mana-cancel-btn");
        assert_eq!(app.engine.stat_total(&StatKey::Defense), def_before);
        assert_eq!(app.engine.combat_snapshot().total_mitigation, 0);
        assert_eq!(app.engine.combat_snapshot().current_mana, mana_max - 2);
    }

    #[test]
    fn battle_tab_weapon_action_slots_unravel_execute_undo_cheatsheet_and_quiver() {
        use game_core::{CoreStat, DomainEvent, GameCommand, ItemLocation, Payment};

        let (mut app, mut sink) = new_test_app();
        app.engine.apply(GameCommand::SetLevel { level: 5 }).unwrap();
        for stat in [CoreStat::Str, CoreStat::Dex, CoreStat::Wis] {
            app.engine
                .apply(GameCommand::ModifyBaseStat { stat, delta: 3 })
                .unwrap();
        }
        // Buy & equip Sword + Short Bow into Equipped, and 5 Arrows into Quiver
        let buy_and_place = |engine: &mut game_core::GameEngine, tpl: &str, qty: u32, loc: ItemLocation| {
            let ev = engine
                .apply(GameCommand::BuyCatalogItem {
                    template_id: tpl.into(),
                    quantity: qty,
                    payment: Payment::default(),
                    with_pockets: false,
                    repair_budget_silver: None,
                })
                .unwrap();
            let id = ev
                .iter()
                .find_map(|e| match e {
                    DomainEvent::ItemAdded { item, .. } => Some(item.id),
                    _ => None,
                })
                .unwrap();
            engine
                .apply(GameCommand::MoveItem {
                    id,
                    destination: loc,
                })
                .unwrap();
            id
        };
        let sword_id = buy_and_place(&mut app.engine, "melee-miecz", 1, ItemLocation::Equipped);
        let _bow_id = buy_and_place(&mut app.engine, "ranged-luk-krotki", 1, ItemLocation::Equipped);
        let arrow_id = buy_and_place(&mut app.engine, "ammo-strzala", 5, ItemLocation::Quiver);

        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "nav-tab-battle");

        // Scroll page down to the Weapons & Action Card Slots section and confirm left sidebar stays sticky
        let sidebar_y_before = sink.bbox_of("battle-sidebar-card").y;
        app.on_wheel(0.0, 500.0);
        app.update(TEST_W, TEST_H, 640.0, 500.0, false, TEST_DT, &mut sink);
        let sidebar_y_after = sink.bbox_of("battle-sidebar-card").y;
        assert!(
            app.widgets.page_scroll.offset_y > 100.0,
            "page should have scrolled down"
        );
        assert!(
            sidebar_y_after > sidebar_y_before - app.widgets.page_scroll.offset_y + 50.0,
            "STATYSTYKI POSTACI sidebar must stay sticky while scrolling (before={sidebar_y_before}, after={sidebar_y_after}, scroll={})",
            app.widgets.page_scroll.offset_y
        );

        // Open cheatsheet table on weapon 0 (Miecz)
        click_test_id(&mut app, &mut sink, "battle-cheatsheet-toggle-0");
        assert!(app.battle_ui.open_cheatsheets.contains(&sword_id));
        assert!(sink.has_test_id("battle-cheatsheet-table-0"));
        // Collapse cheatsheet so slot 0 sits cleanly in viewport
        click_test_id(&mut app, &mut sink, "battle-cheatsheet-toggle-0");

        // Clicking anywhere on slot 0 card focuses its card-value input overlay
        click_test_id(&mut app, &mut sink, "battle-slot-card-0");
        assert_eq!(
            sink.active_overlay().map(|o| o.field_id),
            Some("battle-slot-in-0")
        );

        // Enter card "7" into slot 0 -> unlocks Pchnięcie (card 7+) as the single displayed best variant
        app.on_text_input("battle-slot-in-0", "7");
        app.update(TEST_W, TEST_H, 640.0, 500.0, false, TEST_DT, &mut sink);
        assert!(sink.has_text("Pchnięcie"));
        assert!(!sink.has_text("NIŻSZE ODBLOKOWANE WARIANTY:"));

        // Equal row heights: populated slot 0 and empty slot 1 in the same row must match heights
        if sink.has_test_id("battle-slot-card-1") {
            let h0 = sink.bbox_of("battle-slot-card-0").height;
            let h1 = sink.bbox_of("battle-slot-card-1").height;
            assert!(
                (h0 - h1).abs() < 1.0,
                "adjacent slot cards in the same row must match height (h0={h0}, h1={h1})"
            );
        }

        // Swap down through lower unlocked variants using the bottom ◀ arrow to Cięcie (0+, 1 PA),
        // then verify ▶ can step back up and ◀ steps back down.
        app.on_wheel(0.0, 250.0);
        app.update(TEST_W, TEST_H, 640.0, 500.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "battle-slot-prev-0"); // 7+ -> 5+
        click_test_id(&mut app, &mut sink, "battle-slot-prev-0"); // 5+ -> 2+
        click_test_id(&mut app, &mut sink, "battle-slot-prev-0"); // 2+ -> 0+ (Cięcie)
        assert_eq!(
            app.engine.combat.slot(sword_id, 0).unwrap().override_action_index,
            Some(0)
        );
        click_test_id(&mut app, &mut sink, "battle-slot-next-0"); // 0+ -> 2+
        assert_ne!(
            app.engine.combat.slot(sword_id, 0).unwrap().override_action_index,
            Some(0)
        );
        click_test_id(&mut app, &mut sink, "battle-slot-prev-0"); // 2+ -> 0+
        assert_eq!(
            app.engine.combat.slot(sword_id, 0).unwrap().override_action_index,
            Some(0)
        );

        // Execute attack (1 PA) -> AP drops by 1.0, slot marked used
        let ap_before = app.engine.combat_snapshot().current_ap;
        click_test_id(&mut app, &mut sink, "battle-slot-use-0");
        assert!(app.engine.combat.slot(sword_id, 0).unwrap().used);
        assert!((app.engine.combat_snapshot().current_ap - (ap_before - 1.0)).abs() < 1e-6);

        // Undo attack -> refunds 1.0 PA and unlocks slot
        app.on_wheel(0.0, -200.0);
        app.update(TEST_W, TEST_H, 640.0, 500.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "battle-slot-undo-0");
        assert!(!app.engine.combat.slot(sword_id, 0).unwrap().used);
        assert!((app.engine.combat_snapshot().current_ap - ap_before).abs() < 1e-6);

        // Scroll down to Short Bow's Quiver Ammo section (collapsed by default), expand, and decrement arrows (5 -> 4)
        app.on_wheel(0.0, 500.0);
        app.update(TEST_W, TEST_H, 640.0, 500.0, false, TEST_DT, &mut sink);
        assert!(!sink.has_test_id("battle-ammo-dec-0"));
        click_test_id(&mut app, &mut sink, "battle-quiver-toggle-1");
        app.on_wheel(0.0, 200.0);
        app.update(TEST_W, TEST_H, 640.0, 500.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "battle-ammo-dec-0");
        let arrows = app.engine.inventory.iter().find(|i| i.id == arrow_id).unwrap();
        assert_eq!(arrows.quantity, 4);

        // Sticky Next Round button is STILL clickable even while scrolled deep down!
        click_test_id(&mut app, &mut sink, "battle-next-round");
        assert!(app.engine.combat.weapon_slots.is_empty());
        assert!(app.battle_ui.slot_drafts.is_empty());
    }

    #[test]
    fn online_ws_sync_and_shared_wagon_operations_in_inventory_tab() {
        use game_core::{
            ClientWsMessage, GameCommand, ItemCategory, ItemDraft, ItemLocation, Payment,
            ServerWsMessage, WagonCommand, WagonState,
        };

        let (mut app, mut sink) = new_test_app();
        app.on_ws_status(true);

        // Simulate WelcomePlayer from Rust server with a saved character + shared Wagon item
        let mut remote_engine = GameEngine::new("Khorak");
        remote_engine
            .apply(GameCommand::AddCustomItem {
                draft: ItemDraft {
                    name: "Bochnek chleba".to_string(),
                    category: ItemCategory::Supply,
                    description: String::new(),
                    space_taken: 1.0,
                    quantity: 3,
                    modifiers: Vec::new(),
                    actions: Vec::new(),
                    armor_tier: None,
                    armor_override: None,
                    has_pockets: false,
                    container: None,
                    consumable: None,
                    repair_kit_silver: None,
                    magic_capacity: None,
                },
                location: ItemLocation::Backpack,
                payment: Payment::ZERO,
            })
            .unwrap();
        let mut remote_wagon = WagonState::default();
        remote_wagon
            .apply(WagonCommand::AddCustomItem {
                draft: ItemDraft {
                    name: "Lina".to_string(),
                    category: ItemCategory::Supply,
                    description: String::new(),
                    space_taken: 2.0,
                    quantity: 4,
                    modifiers: Vec::new(),
                    actions: Vec::new(),
                    armor_tier: None,
                    armor_override: None,
                    has_pockets: false,
                    container: None,
                    consumable: None,
                    repair_kit_silver: None,
                    magic_capacity: None,
                },
            })
            .unwrap();

        let welcome_json = serde_json::to_string(&ServerWsMessage::WelcomePlayer {
            username: "khorak".to_string(),
            rev: 7,
            state: Box::new(remote_engine),
            wagon: remote_wagon.clone(),
        })
        .unwrap();
        app.on_ws_message(&welcome_json);
        assert_eq!(app.engine.character.name, "Khorak");
        assert_eq!(app.wagon.items.len(), 1);
        assert_eq!(app.snapshot_rev, 7);

        // Toolbar shows Logout button in online mode
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(sink.has_test_id("tb-logout"));

        // Switch to Przedmioty and verify Wóz section renders with Limit button (no Merge All / Add to Wagon)
        click_test_id(&mut app, &mut sink, "nav-tab-inventory");
        app.on_wheel(0.0, 600.0);
        app.update(TEST_W, TEST_H, 640.0, 400.0, false, TEST_DT, &mut sink);
        assert!(sink.has_test_id("inv-sec-wagon"));
        assert!(sink.has_test_id("inv-wagon-limit-btn"));
        assert!(!sink.has_test_id("inv-wagon-add-btn"));
        assert!(!sink.has_test_id("inv-mrg-all-wagon"));

        // Set Wagon space limit = 150 -> emits ClientWsMessage::WagonAction(SetSpaceLimit)
        click_test_id(&mut app, &mut sink, "inv-wagon-limit-btn");
        assert!(app.inv_ui.cat_modal.open);
        click_test_id(&mut app, &mut sink, "inv-cat-unlimited");
        app.on_text_input(inventory_screen::FIELD_CAT_LIMIT, "150");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "inv-cat-save");

        let outgoing = app.take_outgoing_ws();
        assert!(outgoing.iter().any(|m| matches!(
            m,
            ClientWsMessage::WagonAction {
                command: WagonCommand::SetSpaceLimit {
                    max_space: Some(v)
                },
                expected_rev: None,
            } if (*v - 150.0).abs() < 1e-6
        )));

        // "Do Wozu" button is removed; depositing twice rapidly sends ONLY ONE WagonDeposit (in-flight lock!)
        app.widgets.page_scroll.offset_y = 0.0;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        let bread_id = app.engine.inventory[0].id;
        click_test_id(&mut app, &mut sink, "inv-item-0");
        assert!(!sink.has_test_id("inv-wmv-0"));
        app.dispatch_wagon_deposit(bread_id, None, false);
        assert!(app.pending_deposit_ids.contains(&bread_id));
        // Second deposit while in flight must be ignored
        app.dispatch_wagon_deposit(bread_id, None, false);

        let deposit_msgs = app.take_outgoing_ws();
        let deposit_count = deposit_msgs
            .iter()
            .filter(|m| matches!(m, ClientWsMessage::WagonDeposit { .. }))
            .count();
        assert_eq!(deposit_count, 1);

        let req_id = deposit_msgs
            .iter()
            .find_map(|m| match m {
                ClientWsMessage::WagonDeposit {
                    request_id,
                    local_item_id,
                    player_state: Some(_),
                    ..
                } if *local_item_id == bread_id => Some(*request_id),
                _ => None,
            })
            .expect("expected WagonDeposit message with player_state");

        // Server commits both character removal & wagon insert atomically and replies with committed state
        let mut committed_engine = app.engine.clone();
        committed_engine
            .apply(GameCommand::RemoveItem { id: bread_id })
            .unwrap();
        let ack_json = serde_json::to_string(&ServerWsMessage::WagonDepositAck {
            request_id: req_id,
            local_item_id: bread_id,
            character_rev: 8,
            state: Box::new(committed_engine),
        })
        .unwrap();
        app.on_ws_message(&ack_json);
        assert!(app.engine.inventory.is_empty());
        assert_eq!(app.snapshot_rev, 8);
        assert!(!app.pending_deposit_ids.contains(&bread_id));

        // Editing a Wagon item sends expected_rev = Some(wagon.rev) for optimistic concurrency
        let wagon_rev_before_edit = app.wagon.rev;
        let wagon_item_id = app.wagon.items[0].id;
        app.inv_ui
            .item_modal
            .open_edit(&app.wagon.items[0], Some(wagon_rev_before_edit));
        app.inv_ui.item_modal.name = "Lina jedwabna".to_string();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "inv-item-save");
        let edit_msgs = app.take_outgoing_ws();
        assert!(edit_msgs.iter().any(|m| matches!(
            m,
            ClientWsMessage::WagonAction {
                command: WagonCommand::UpdateItem { id, .. },
                expected_rev: Some(r),
            } if *id == wagon_item_id && *r == wagon_rev_before_edit
        )));
    }

    #[test]
    fn economy_bar_renders_medallions_steps_and_edits_coins() {
        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        click_test_id(&mut app, &mut sink, "nav-tab-inventory");
        assert_eq!(app.view, AppView::Inventory);
        assert!(sink.has_test_id("economy-bar"));
        assert!(sink.has_icon(ui_kit::icons::IconId::Coins));
        assert!(sink.has_text("FINANSE"));
        assert!(sink.has_text("Au"));
        assert!(sink.has_text("Ag"));
        assert!(sink.has_text("Cu"));
        assert!(sink.has_text("ZŁOTO"));
        assert!(sink.has_text("SREBRO"));
        assert!(sink.has_text("BRĄZ"));

        // Decrement at 0 is a no-op; increment adds 1
        click_test_id(&mut app, &mut sink, "eco-gold-dec");
        assert_eq!(app.engine.wallet.gold, 0);
        click_test_id(&mut app, &mut sink, "eco-gold-inc");
        click_test_id(&mut app, &mut sink, "eco-gold-inc");
        assert_eq!(app.engine.wallet.gold, 2);
        click_test_id(&mut app, &mut sink, "eco-gold-dec");
        assert_eq!(app.engine.wallet.gold, 1);

        // Clicking value opens native overlay and typing sets amount directly
        click_test_id(&mut app, &mut sink, "eco-copper-val");
        let ov = sink
            .active_overlay()
            .expect("expected active text overlay on copper value");
        assert_eq!(ov.field_id, "eco-copper");
        app.on_text_input("eco-copper", "42");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert_eq!(app.engine.wallet.copper, 42);
        assert!(sink.has_text("42"));
    }

    #[test]
    fn roll_feed_dock_populates_battle_cards_left_to_right_top_to_bottom() {
        let (mut app, mut sink) = new_test_app();
        // Give character 2 stamina slots and equip 2 weapons (2 slots each = 4 total slots).
        let _ = app.engine.apply(game_core::GameCommand::SetLevel { level: 5 });
        let _ = app.engine.apply(game_core::GameCommand::ModifyBaseStat {
            stat: CoreStat::Str,
            delta: 4,
        });
        assert!(app.engine.combat_snapshot().stamina_slots >= 2);
        for _ in 0..2 {
            let _ = app.engine.apply(game_core::GameCommand::BuyCatalogItem {
                template_id: "melee-rece".to_string(),
                quantity: 1,
                payment: game_core::Payment::ZERO,
                with_pockets: false,
                repair_budget_silver: None,
            });
            let wid = app.engine.inventory.last().expect("bought weapon").id;
            let _ = app.engine.apply(game_core::GameCommand::MoveItem {
                id: wid,
                destination: ItemLocation::Equipped,
            });
        }
        let weapon_ids: Vec<u64> = app
            .engine
            .inventory
            .iter()
            .filter(|i| i.location == ItemLocation::Equipped)
            .map(|i| i.id)
            .collect();
        assert_eq!(weapon_ids.len(), 2);
        app.view = AppView::Battle;

        let feed_json = serde_json::to_string(&ServerWsMessage::RollFeed {
            rolls: vec![
                game_core::RollEntry {
                    id: "r1".to_string(),
                    who: "Khorak".to_string(),
                    formula: "1d4".to_string(),
                    total: 1.0,
                    dice: vec![game_core::RollDie {
                        sides: 4,
                        value: 1,
                        crit_success: false,
                        crit_fail: true,
                    }],
                    received_at: 100,
                },
                game_core::RollEntry {
                    id: "r2".to_string(),
                    who: "Khorak".to_string(),
                    formula: "4d20".to_string(),
                    total: 12.0,
                    dice: vec![
                        game_core::RollDie {
                            sides: 20,
                            value: 1,
                            crit_success: false,
                            crit_fail: true,
                        },
                        game_core::RollDie {
                            sides: 20,
                            value: 3,
                            crit_success: false,
                            crit_fail: false,
                        },
                        game_core::RollDie {
                            sides: 20,
                            value: 3,
                            crit_success: false,
                            crit_fail: false,
                        },
                        game_core::RollDie {
                            sides: 20,
                            value: 5,
                            crit_success: false,
                            crit_fail: false,
                        },
                    ],
                    received_at: 101,
                },
            ],
        })
        .expect("serialize roll feed");
        app.on_ws_message(&feed_json);
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        assert!(sink.has_test_id("roll-feed-item-0"));
        assert!(sink.has_test_id("roll-feed-item-1"));
        assert!(sink.has_icon(ui_kit::icons::IconId::DieD4));
        assert!(sink.has_icon(ui_kit::icons::IconId::DieD20));
        assert!(
            sink.bbox_of("roll-feed-item-1").y > sink.bbox_of("roll-feed-item-0").y,
            "newest roll must appear at the bottom"
        );
        // Scrolling page down brings the bottom of the taller Roll20 panel cleanly into view (never permanently clipped).
        app.on_wheel(0.0, 500.0);
        app.update(TEST_W, TEST_H, 640.0, 500.0, false, TEST_DT, &mut sink);
        app.update(TEST_W, TEST_H, 640.0, 500.0, false, TEST_DT, &mut sink);
        let page_box = sink.bbox_of("page-scroll");
        let list_box = sink.bbox_of("roll-feed-list");
        assert!(
            list_box.y + list_box.height <= page_box.y + page_box.height,
            "roll-feed-list bottom ({}) must scroll cleanly inside page-scroll bottom ({})",
            list_box.y + list_box.height,
            page_box.y + page_box.height
        );

        // Weapon slot cards in the 3-column grid must have identical widths.
        let card0_w = sink.bbox_of("battle-slot-card-0").width;
        let card1_w = sink.bbox_of("battle-slot-card-1").width;
        assert!(
            (card0_w - card1_w).abs() < 1.0,
            "adjacent slot cards must have identical width ({card0_w} vs {card1_w})"
        );

        // Scroll roll-feed to top so roll-feed-item-0 is visible, then click it twice -> fills slot 0 then slot 1.
        app.roll_feed.scroll.offset_y = 0.0;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "roll-feed-item-0");
        click_test_id(&mut app, &mut sink, "roll-feed-item-0");
        // Scroll roll-feed to bottom and click 4d20 (`[1, 3, 3, 5]`) -> fills Weapon B slot 0=1, slot 1=3.
        app.roll_feed.scroll.offset_y = app.roll_feed.scroll.max_scroll();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "roll-feed-item-1");

        let slots = app.engine.combat_snapshot().stamina_slots;
        let expected = [1, 1, 1, 3];
        let mut flat_idx = 0usize;
        for &wid in &weapon_ids {
            for slot_idx in 0..slots {
                if flat_idx >= expected.len() {
                    break;
                }
                let val = expected[flat_idx];
                assert_eq!(
                    app.engine
                        .combat
                        .weapon_slots
                        .get(&(wid, slot_idx))
                        .and_then(|s| s.card_input),
                    Some(val),
                    "weapon {wid} slot {slot_idx} should receive die value {val}"
                );
                assert_eq!(
                    app.battle_ui.slot_drafts.get(&(wid, slot_idx)).map(String::as_str),
                    Some(val.to_string().as_str())
                );
                flat_idx += 1;
            }
        }
        assert_eq!(flat_idx, expected.len().min(slots * weapon_ids.len()));

        // Verify wheel scrolling works on a tall list (10 rolls -> auto-scrolled to bottom, then scrolls up).
        let many_rolls: Vec<game_core::RollEntry> = (0..10)
            .map(|i| game_core::RollEntry {
                id: format!("scroll-{i}"),
                who: "Khorak".to_string(),
                formula: "1d20".to_string(),
                total: (i + 1) as f64,
                dice: vec![game_core::RollDie {
                    sides: 20,
                    value: i + 1,
                    crit_success: false,
                    crit_fail: false,
                }],
                received_at: 200 + i,
            })
            .collect();
        let many_json = serde_json::to_string(&ServerWsMessage::RollFeed { rolls: many_rolls })
            .expect("serialize many rolls");
        app.on_ws_message(&many_json);
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(
            app.roll_feed.scroll.max_scroll() > 50.0,
            "10 rolls should overflow the dock viewport (max_scroll={})",
            app.roll_feed.scroll.max_scroll()
        );
        let bottom_offset = app.roll_feed.scroll.offset_y;
        assert!(
            bottom_offset > 50.0,
            "new rolls should auto-scroll to bottom (offset_y={bottom_offset})"
        );

        let list_box = sink.bbox_of("roll-feed-list");
        let mx = list_box.x + list_box.width * 0.5;
        let my = list_box.y + list_box.height * 0.5;
        // Hover over list, then scroll up
        app.update(TEST_W, TEST_H, mx, my, false, TEST_DT, &mut sink);
        app.on_wheel(0.0, -120.0);
        app.update(TEST_W, TEST_H, mx, my, false, TEST_DT, &mut sink);
        assert!(
            app.roll_feed.scroll.offset_y < bottom_offset,
            "wheel up over dock must decrease offset_y (was {bottom_offset}, now {})",
            app.roll_feed.scroll.offset_y
        );
    }

    #[test]
    fn inventory_use_items_opatrunek_generic_and_repair_kit_modal() {
        let (mut app, mut sink) = new_test_app();
        // Buy Opatrunek (x2), Mała mikstura (x2), Leather armor (worn, damaged 4 HP), Repair Kit (10 Ag)
        let buy = |engine: &mut GameEngine, tid: &str, qty: u32, repair_silver: Option<u32>| {
            engine
                .apply(game_core::GameCommand::BuyCatalogItem {
                    template_id: tid.to_string(),
                    quantity: qty,
                    payment: game_core::Payment::ZERO,
                    with_pockets: false,
                    repair_budget_silver: repair_silver,
                })
                .expect("buy item");
            engine.inventory.last().expect("item").id
        };
        let opatrunek_id = buy(&mut app.engine, "cons-opatrunek", 2, None);
        let potion_id = buy(&mut app.engine, "cons-mikstura-mala", 2, None);
        let armor_id = buy(&mut app.engine, "armor-skorzana", 1, None);
        let kit_id = buy(&mut app.engine, "repair-kit", 1, Some(10));

        let _ = app
            .engine
            .apply(game_core::GameCommand::EquipItem { id: armor_id });
        // Damage base HP by 8 and armor by 4
        let _ = app.engine.apply(game_core::GameCommand::ApplyDamage {
            damage_type: game_core::DamageType::Magical,
            amount: 8,
        });
        let _ = app
            .engine
            .apply(game_core::GameCommand::AdjustArmorDamage { delta: 4 });

        app.view = AppView::Inventory;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        // Armor is slot 0 (Worn); Backpack has Opatrunek=slot 1, Potion=slot 2, Kit=slot 3
        // 1) Opatrunek: expand, enter "6" in inline heal input, click Użyj -> heals +6 HP + toast
        click_test_id(&mut app, &mut sink, "inv-item-1");
        assert!(!sink.has_test_id("inv-wmv-1"), "Do Wozu button must be removed");
        assert!(sink.has_test_id("inv-heal-in-1"));
        let hp_before = app.engine.combat_snapshot().base_current_hp;
        app.on_text_input("inv-heal-in-1", "6");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        click_test_id(&mut app, &mut sink, "inv-use-1");
        assert_eq!(app.engine.combat_snapshot().base_current_hp, hp_before + 6);
        assert_eq!(
            app.engine
                .inventory
                .iter()
                .find(|i| i.id == opatrunek_id)
                .expect("remaining opatrunek")
                .quantity,
            1
        );
        assert!(
            app.state
                .toasts
                .entries
                .iter()
                .any(|t| t.message.contains("Opatrunek") && t.message.contains("+6 HP"))
        );

        // 2) Ordinary consumable (Mała mikstura): expand & click Użyj -> decrements qty + toast
        click_test_id(&mut app, &mut sink, "inv-item-2");
        click_test_id(&mut app, &mut sink, "inv-use-2");
        assert_eq!(
            app.engine
                .inventory
                .iter()
                .find(|i| i.id == potion_id)
                .expect("remaining potion")
                .quantity,
            1
        );
        assert!(
            app.state
                .toasts
                .entries
                .iter()
                .any(|t| t.message.contains("Mała mikstura"))
        );

        // 3) Repair kit: expand & click Użyj -> opens modal with slider, step down 4 -> 3 HP, confirm
        click_test_id(&mut app, &mut sink, "inv-item-3");
        click_test_id(&mut app, &mut sink, "inv-use-3");
        assert!(app.inv_ui.repair_modal.open);
        assert!(sink.has_test_id("inv-repair-slider"));
        assert_eq!(app.inv_ui.repair_modal.repair_hp, 4);
        // Step 10 frames at pct=1.0 to ensure grow!() slider width never drifts or overflows modal.
        let modal_w = sink.bbox_of("inv-repair-dialog").width;
        let initial_slider_w = sink.bbox_of("inv-repair-slider").width;
        for frame in 0..10 {
            app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
            let w = sink.bbox_of("inv-repair-slider").width;
            assert!(
                (w - initial_slider_w).abs() <= 0.5 && w < modal_w,
                "frame={frame}: repair slider drifted to width={w} (initial={initial_slider_w}, modal={modal_w})"
            );
        }
        click_test_id(&mut app, &mut sink, "inv-repair-dec");
        assert_eq!(app.inv_ui.repair_modal.repair_hp, 3);
        // Verify slider display_value ticks smoothly toward the updated target value
        let disp_before = app.inv_ui.repair_modal.slider.display_value;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(
            app.inv_ui.repair_modal.slider.display_value < disp_before,
            "repair slider display_value must animate toward new value"
        );
        click_test_id(&mut app, &mut sink, "inv-repair-confirm");
        assert!(!app.inv_ui.repair_modal.open);
        // Armor had 4 dmg -> repaired 3 HP -> 1 dmg remaining; leather is 1 Ag/HP -> kit has 7 Ag left
        assert_eq!(app.engine.armor_snapshot().armor_damage_taken, 1);
        assert_eq!(
            app.engine
                .inventory
                .iter()
                .find(|i| i.id == kit_id)
                .and_then(|i| i.repair_kit_silver),
            Some(7)
        );
        assert!(
            app.state
                .toasts
                .entries
                .iter()
                .any(|t| t.message.contains("Naprawiono pancerz") && t.message.contains("+3 HP"))
        );
    }

    #[test]
    fn character_tab_magia_end_day_live_mana_bar_and_heal_remaining_mana() {
        let (mut app, mut sink) = new_test_app();
        // Give character enough mana pool, drain mana to 0, and apply 4 HP damage.
        let _ = app
            .engine
            .apply(game_core::GameCommand::SetLevel { level: 3 });
        let max_mana = app.engine.combat_snapshot().max_mana;
        assert!(max_mana > 0);
        let _ = app
            .engine
            .apply(game_core::GameCommand::SetCurrentMana { value: 0 });
        let _ = app.engine.apply(game_core::GameCommand::ApplyDamage {
            damage_type: game_core::DamageType::Magical,
            amount: 4,
        });

        app.view = AppView::Character;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(sink.has_text(&format!("0 / {max_mana}")));
        let combat = app.engine.combat_snapshot();
        assert!(sink.has_text(&format!(
            "{} / {}",
            combat.base_current_hp, combat.base_max_hp
        )));

        // Clicking "Zakończ dzień" restores mana to full and glides char_ui.mana_bar upward.
        app.char_ui.snap_bars(&app.engine);
        assert!(app.char_ui.mana_bar.current < 0.01);
        click_test_id(&mut app, &mut sink, "char-end-day-btn");
        assert_eq!(app.engine.combat_snapshot().current_mana, max_mana);
        assert!(sink.has_text(&format!("{max_mana} / {max_mana}")));
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, 0.05, &mut sink);
        assert!(
            app.char_ui.mana_bar.current > 0.05 && app.char_ui.mana_bar.current < 1.0,
            "mana bar should animate smoothly toward 1.0, got {}",
            app.char_ui.mana_bar.current
        );

        // Clicking "Ulecz za pozostałą manę" heals base HP and spends mana.
        let hp_before = app.engine.combat_snapshot().base_current_hp;
        click_test_id(&mut app, &mut sink, "char-heal-mana-btn");
        assert!(app.engine.combat_snapshot().base_current_hp > hp_before);
        assert!(app.engine.combat_snapshot().current_mana < max_mana);
    }

    #[test]
    fn notes_tab_mounts_editor_slot_and_tracks_local_vs_remote_revisions() {
        let (mut app, mut sink) = new_test_app();
        app.online_mode = true;
        app.ws_connected = true;
        app.snapshot_rev = 1;

        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(app.notes_editor_overlay().is_none());

        // Switch to the Notatki tab via the top toolbar.
        click_test_id(&mut app, &mut sink, "nav-tab-notes");
        assert_eq!(app.view, AppView::Notes);
        assert!(sink.has_text("Notatki"));

        let (bbox, content, rev_initial) = app
            .notes_editor_overlay()
            .expect("notes editor slot must be active on Notes tab");
        assert!(bbox.width > 200.0 && bbox.height > 200.0);
        assert_eq!(content, "");

        // Local edits update engine.notes and mark snapshot dirty WITHOUT bumping remote rev.
        let delta_json = r#"{"ops":[{"insert":"Spotkanie w karczmie\n"}]}"#;
        app.on_text_input(FIELD_NOTES_EDITOR, delta_json);
        assert_eq!(app.engine.notes, delta_json);
        assert!(app.snapshot_dirty);
        let (_, content_after_local, rev_after_local) = app
            .notes_editor_overlay()
            .expect("notes editor slot must remain active");
        assert_eq!(content_after_local, delta_json);
        assert_eq!(rev_after_local, rev_initial);

        // Remote CharacterSync bumps remote rev so Quill reloads external edits.
        let mut remote_engine = app.engine.clone();
        remote_engine
            .apply(game_core::GameCommand::SetNotes {
                content: r#"{"ops":[{"insert":"Zdalna edycja\n"}]}"#.to_string(),
            })
            .expect("SetNotes should succeed");
        let msg = serde_json::to_string(&ServerWsMessage::CharacterSync {
            rev: 2,
            state: Box::new(remote_engine),
        })
        .expect("serialize sync");
        app.on_ws_message(&msg);

        let (_, content_after_remote, rev_after_remote) = app
            .notes_editor_overlay()
            .expect("notes editor slot must stay active after sync");
        assert_eq!(
            content_after_remote,
            r#"{"ops":[{"insert":"Zdalna edycja\n"}]}"#
        );
        assert!(rev_after_remote > rev_initial);

        // Switching away hides the notes overlay and flushes any pending dirty debounce.
        app.on_text_input(FIELD_NOTES_EDITOR, r#"{"ops":[{"insert":"Ostatnia zmiana\n"}]}"#);
        click_test_id(&mut app, &mut sink, "nav-tab-character");
        assert_eq!(app.view, AppView::Character);
        assert!(app.notes_editor_overlay().is_none());
        let outgoing = app.take_outgoing_ws();
        assert!(
            outgoing
                .iter()
                .any(|m| matches!(m, ClientWsMessage::SaveSnapshot { .. })),
            "leaving Notes tab with dirty notes must flush SaveSnapshot immediately"
        );
    }
}
