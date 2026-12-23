#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod character_screen;
mod economy_bar;
mod gallery;
mod inventory_screen;
mod item_components;
mod shop_screen;
mod strip_showcase;

#[cfg(target_arch = "wasm32")]
mod wasm_bridge;

use clay_layout::{
    Clay, ClayLayoutScope, Declaration, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding},
    math::{Dimensions, Vector2},
};
use game_core::GameEngine;
use ui_kit::{
    context::{
        ElementMeta, FocusState, InputState, MetaRegistry, RenderSink, UiContext,
        emit_render_commands, emit_text_overlay,
    },
    controls::{
        ButtonConfig, ButtonSize, ButtonStyle, SliderState, ToggleConfig, ui_button, ui_toggle,
    },
    layout::{ScrollAreaConfig, ui_grow, ui_scroll_area, ui_text},
    overlays::{TabItem, TabStyle, TabsConfig, ToastView, ui_tabs, ui_toast_viewport},
    theme::{FONT_SANS_BOLD, Theme, Tone},
};

use crate::{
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
        render_inventory_modals, render_inventory_screen,
    },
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
const TOAST_DURATION_SECS: f32 = 3.0;
const TOAST_IDS: [&str; 4] = ["toast-0", "toast-1", "toast-2", "toast-3"];
const TOAST_DISMISS_IDS: [&str; 4] = [
    "toast-dismiss-0",
    "toast-dismiss-1",
    "toast-dismiss-2",
    "toast-dismiss-3",
];

const APP_TABS: [TabItem<'static>; 4] = [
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
        "Warianty UI",
        Tone::Purple,
        Some(ElementMeta::new("nav-tab-variants", "tab")),
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppView {
    Character,
    Inventory,
    Shop,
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
    pub char_ui: CharacterScreenState,
    pub char_strings: CharacterScreenStrings,
    pub inv_ui: InventoryScreenState,
    pub inv_strings: InventoryScreenStrings,
    pub shop_ui: ShopScreenState,
    pub shop_strings: ShopScreenStrings,
    pub strip_ui: StripShowcaseState,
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
        let char_ui = CharacterScreenState::from_engine(&engine);
        let mut char_strings = CharacterScreenStrings::default();
        char_strings.rebuild(&engine, &char_ui);

        let inv_ui = InventoryScreenState::default();
        let mut inv_strings = InventoryScreenStrings::default();
        inv_strings.rebuild(&engine, &inv_ui);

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
            char_ui,
            char_strings,
            inv_ui,
            inv_strings,
            shop_ui,
            shop_strings,
            strip_ui: StripShowcaseState::default(),
            state,
            widgets,
            strings,
            pending_view: None,
        }
    }

    pub fn on_text_input(&mut self, field_id: &str, text: &str) {
        if handle_economy_text_input(&mut self.engine, field_id, text) {
            return;
        }
        if self
            .char_ui
            .handle_text_input(&mut self.engine, field_id, text)
        {
            return;
        }
        if self.inv_ui.handle_text_input(field_id, text) {
            return;
        }
        if self.shop_ui.handle_text_input(field_id, text) {
            return;
        }
        match field_id {
            "gal-text" => self.state.text_val = text.to_string(),
            "gal-search" => self.state.search_val = text.to_string(),
            "gal-pass" => self.state.pass_val = text.to_string(),
            "gal-ta" => self.state.area_val = text.to_string(),
            "gal-stepper" => {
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
        self.inv_ui.actions.clear();
        self.shop_ui.actions.clear();
        self.strip_ui.actions.clear();
        self.pending_view = None;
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
        self.char_ui.status_modal.controls.active_toggle.tick(dt);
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
            } else if !self.is_modal_open() {
                let consumed = self.view == AppView::Gallery
                    && self.widgets.table_scroll.apply_wheel(&self.clay, scroll_dy);
                if !consumed {
                    self.widgets.page_scroll.apply_wheel(&self.clay, scroll_dy);
                }
            }
        }

        self.render_pass(input, sink);

        let gallery_actions = std::mem::take(&mut self.widgets.actions);
        let char_actions = std::mem::take(&mut self.char_ui.actions);
        let inv_actions = std::mem::take(&mut self.inv_ui.actions);
        let shop_actions = std::mem::take(&mut self.shop_ui.actions);
        let strip_actions = std::mem::take(&mut self.strip_ui.actions);
        let next_view = self.pending_view.take();

        if !gallery_actions.is_empty()
            || !char_actions.is_empty()
            || !inv_actions.is_empty()
            || !shop_actions.is_empty()
            || !strip_actions.is_empty()
            || next_view.is_some()
        {
            if let Some(target_view) = next_view {
                self.view = target_view;
                self.widgets.page_scroll.offset_y = 0.0;
                self.inv_ui.drag = None;
                self.focus.blur();
            }
            self.apply_actions(gallery_actions);
            self.apply_character_actions(char_actions);
            self.apply_inventory_actions(inv_actions);
            self.apply_shop_actions(shop_actions);
            self.apply_strip_actions(strip_actions);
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
    }

    fn render_pass(&mut self, input: InputState, sink: &mut impl RenderSink) {
        self.meta.clear();
        self.focus.begin_frame(input.pressed, input.key_escape);
        self.clear_pending_actions();

        match self.view {
            AppView::Character => self.char_strings.rebuild(&self.engine, &self.char_ui),
            AppView::Inventory => self.inv_strings.rebuild(&self.engine, &self.inv_ui),
            AppView::Shop => self.shop_strings.rebuild(&self.engine, &self.shop_ui),
            AppView::StripVariants => {}
            AppView::Gallery => self.strings.rebuild(&self.state, &self.widgets),
        }

        let view = self.view;
        let overlay_blocking = self.is_modal_open();
        let mut status_controls = self.char_ui.status_modal.controls;
        let mut char_actions = Vec::new();
        let mut split_slider = self.inv_ui.split_modal.slider;
        let mut item_controls = self.inv_ui.item_modal.controls;
        let mut inv_actions = Vec::new();
        let mut shop_actions = Vec::new();
        let mut strip_actions = Vec::new();
        let mut next_view: Option<AppView> = None;

        let pending_ov = {
            let mut ctx = UiContext::new(input, &self.theme, &mut self.meta, &mut self.focus);
            ctx.hide_focused_text = self.hide_focused_text;
            ctx.read_only = self.state.read_only;
            ctx.overlay_blocking = overlay_blocking;

            let mut root = RootRenderCtx {
                view,
                engine: &self.engine,
                char_ui: &self.char_ui,
                status_controls: &mut status_controls,
                char_strings: &self.char_strings,
                char_actions: &mut char_actions,
                inv_ui: &self.inv_ui,
                inv_strings: &self.inv_strings,
                split_slider: &mut split_slider,
                item_controls: &mut item_controls,
                inv_actions: &mut inv_actions,
                shop_ui: &self.shop_ui,
                shop_strings: &self.shop_strings,
                shop_actions: &mut shop_actions,
                strip_ui: &self.strip_ui,
                strip_actions: &mut strip_actions,
                state: &self.state,
                strings: &self.strings,
                widgets: &mut self.widgets,
                next_view: &mut next_view,
            };

            let mut clay = self.clay.begin::<(), ()>();
            render_root(&mut clay, &mut ctx, &mut root);
            let ov = ctx.take_overlay_owned();
            let cmds = clay.end();
            emit_render_commands(cmds, ctx.meta, sink);
            ov
        };

        self.char_ui.status_modal.controls = status_controls;
        self.char_ui.actions = char_actions;
        self.inv_ui.split_modal.slider = split_slider;
        self.inv_ui.item_modal.controls = item_controls;
        self.inv_ui.actions = inv_actions;
        self.shop_ui.actions = shop_actions;
        self.strip_ui.actions = strip_actions;
        self.pending_view = next_view;

        emit_text_overlay(&self.clay, pending_ov.as_ref(), sink);
        self.focus.end_frame(input.pressed);
        self.widgets.page_scroll.sync_metrics(&self.clay);
        if self.view == AppView::Gallery {
            self.widgets.table_scroll.sync_metrics(&self.clay);
        } else if self.view == AppView::Character && self.char_ui.status_modal.open {
            self.char_ui
                .status_modal
                .controls
                .draft_scroll
                .sync_metrics(&self.clay);
        }
    }

    fn apply_character_actions(&mut self, actions: Vec<CharacterUiAction>) {
        for action in actions {
            match action {
                CharacterUiAction::Command(cmd) => {
                    if let Err(err) = self.engine.apply(cmd) {
                        self.state
                            .toasts
                            .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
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

    fn apply_inventory_actions(&mut self, actions: Vec<InventoryUiAction>) {
        for action in actions {
            match action {
                InventoryUiAction::Command(cmd) => {
                    if let Err(err) = self.engine.apply(cmd) {
                        self.state
                            .toasts
                            .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                    }
                }
                InventoryUiAction::ToggleExpand(id) => {
                    if !self.inv_ui.expanded_item_ids.remove(&id) {
                        self.inv_ui.expanded_item_ids.insert(id);
                    }
                }
                InventoryUiAction::StartDrag {
                    item_id,
                    from_location,
                    is_wearable,
                    start_x,
                    start_y,
                } => {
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
                InventoryUiAction::FinishClick(id) => {
                    self.inv_ui.drag = None;
                    if !self.inv_ui.expanded_item_ids.remove(&id) {
                        self.inv_ui.expanded_item_ids.insert(id);
                    }
                }
                InventoryUiAction::FinishDrop {
                    dragged_id,
                    from_location,
                    target_item,
                    target_section,
                } => {
                    self.inv_ui.drag = None;
                    let cmd = if let Some((other_id, zone)) = target_item {
                        match zone {
                            inventory_screen::ItemDropZone::Swap => {
                                Some(game_core::GameCommand::SwapItems {
                                    first_id: dragged_id,
                                    second_id: other_id,
                                })
                            }
                            inventory_screen::ItemDropZone::Before => {
                                Some(game_core::GameCommand::MoveItemRelative {
                                    id: dragged_id,
                                    anchor_id: other_id,
                                    after: false,
                                })
                            }
                            inventory_screen::ItemDropZone::After => {
                                Some(game_core::GameCommand::MoveItemRelative {
                                    id: dragged_id,
                                    anchor_id: other_id,
                                    after: true,
                                })
                            }
                        }
                    } else if let Some(dest) = target_section
                        && dest != from_location
                    {
                        Some(game_core::GameCommand::MoveItem {
                            id: dragged_id,
                            destination: dest,
                        })
                    } else {
                        None
                    };
                    if let Some(cmd) = cmd
                        && let Err(err) = self.engine.apply(cmd)
                    {
                        self.state
                            .toasts
                            .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                    }
                }
                InventoryUiAction::CancelDrag => {
                    self.inv_ui.drag = None;
                }
                InventoryUiAction::OpenSplitModal(id) => {
                    if let Some(item) = self.engine.inventory.iter().find(|i| i.id == id) {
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
                            self.state
                                .toasts
                                .push(err.to_string(), Tone::Rose, TOAST_DURATION_SECS);
                        }
                    }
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
                        game_core::ItemLocation::Stash => self.engine.stash_max_space,
                        game_core::ItemLocation::Custom { id } => self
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
                InventoryUiAction::OpenNewItemModal => {
                    self.focus.blur();
                    self.inv_ui.item_modal.open_new();
                }
                InventoryUiAction::OpenEditItemModal(id) => {
                    if let Some(item) = self.engine.inventory.iter().find(|i| i.id == id) {
                        self.focus.blur();
                        self.inv_ui.item_modal.open_edit(item);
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
                    self.inv_ui.item_modal.armor_tier_idx = idx;
                }
                InventoryUiAction::SetItemContainerKind(idx) => {
                    self.inv_ui.item_modal.container_kind_idx = idx;
                }
                InventoryUiAction::SetItemModStat(idx) => {
                    self.inv_ui.item_modal.mod_stat_idx = idx;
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
                InventoryUiAction::ConfirmItemModal => {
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
                    if !self.shop_ui.expanded_ids.remove(&id) {
                        self.shop_ui.expanded_ids.insert(id);
                    }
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
                StripShowcaseAction::ToggleExpand(key) => {
                    if !self.strip_ui.expanded_keys.remove(&key) {
                        self.strip_ui.expanded_keys.insert(key);
                    }
                }
                StripShowcaseAction::DemoFeedback(msg) => {
                    self.state.toasts.push(msg, Tone::Sky, TOAST_DURATION_SECS);
                }
            }
        }
    }
}

struct RootRenderCtx<'render, 'frame> {
    view: AppView,
    engine: &'render GameEngine,
    char_ui: &'render CharacterScreenState,
    status_controls: &'frame mut StatusModalControls,
    char_strings: &'render CharacterScreenStrings,
    char_actions: &'frame mut Vec<CharacterUiAction>,
    inv_ui: &'render InventoryScreenState,
    inv_strings: &'render InventoryScreenStrings,
    split_slider: &'frame mut SliderState,
    item_controls: &'frame mut ItemModalControls,
    inv_actions: &'frame mut Vec<InventoryUiAction>,
    shop_ui: &'render ShopScreenState,
    shop_strings: &'render ShopScreenStrings,
    shop_actions: &'frame mut Vec<ShopUiAction>,
    strip_ui: &'render StripShowcaseState,
    strip_actions: &'frame mut Vec<StripShowcaseAction>,
    state: &'render GalleryState,
    strings: &'render GalleryStrings,
    widgets: &'frame mut GalleryWidgets,
    next_view: &'frame mut Option<AppView>,
}

fn render_top_toolbar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    view: AppView,
    widgets: &mut GalleryWidgets,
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
            AppView::StripVariants => 3,
            AppView::Gallery => usize::MAX,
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
                    _ => AppView::StripVariants,
                };
                if target != view {
                    *next_view = Some(target);
                }
            }
        });

        ui_grow(clay, |_| {});

        if ui_toggle(
            clay,
            ctx,
            &ToggleConfig {
                id: "tb-readonly",
                label: Some("Tylko odczyt"),
                disabled: false,
                bypass_readonly: true,
                tone: Tone::Primary,
                meta: Some(ElementMeta::new("tb-readonly", "switch")),
            },
            &mut widgets.ro_toggle,
        ) {
            widgets
                .actions
                .push(GalleryAction::ToggleReadOnly(widgets.ro_toggle.on));
        }

        let gal_label = if view == AppView::Gallery {
            "Karta Postaci"
        } else {
            "Galeria UI"
        };
        if ui_button(
            clay,
            ctx,
            &ButtonConfig {
                style: ButtonStyle::Ghost,
                size: ButtonSize::Sm,
                bypass_readonly: true,
                meta: Some(ElementMeta::new("tb-toggle-gallery", "button")),
                ..ButtonConfig::new("tb-toggle-gallery", gal_label)
            },
        ) {
            *next_view = Some(if view == AppView::Gallery {
                AppView::Character
            } else {
                AppView::Gallery
            });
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
            ToastView {
                id: e.id,
                message: e.message.as_str(),
                tone: e.tone,
                meta: Some(ElementMeta::new(TOAST_IDS[slot], "status")),
                dismiss_meta: Some(ElementMeta::new(TOAST_DISMISS_IDS[slot], "button")),
            }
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
        render_top_toolbar(clay, ctx, root.view, root.widgets, root.next_view);

        let mut page_scroll = root.widgets.page_scroll;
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
        click_test_id(&mut app, &mut sink, "tb-toggle-gallery");
        assert_eq!(app.view, AppView::Gallery);
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        (app, sink)
    }

    fn click_test_id(app: &mut ShowcaseApp, sink: &mut HeadlessSink, test_id: &str) {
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

        app.update(TEST_W, COMPACT_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        let (gx, gy) = sink.center_of("tb-toggle-gallery");
        app.update(TEST_W, COMPACT_H, gx, gy, true, TEST_DT, &mut sink);
        app.update(TEST_W, COMPACT_H, gx, gy, false, TEST_DT, &mut sink);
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

        // Filter to Ekwipunek tab + search "mieszczan" -> expand & buy with pockets (+20%: 50 -> 60 Ag)
        click_test_id(&mut app, &mut sink, "shop-tab-gear");
        app.on_text_input("shop-search-input", "mieszczan");
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(sink.has_text("Ubrania mieszczańskie"));

        click_test_id(&mut app, &mut sink, "shop-item-0");
        click_test_id(&mut app, &mut sink, "shop-buy-0");
        assert!(app.shop_ui.payment_modal.open);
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

        // Search "zestaw naprawczy", open modal, bump budget +10 (100 -> 110 Ag -> cost 165 Ag), confirm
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
        assert!(sink.has_text("Kieszenie: +5 Podręczne"));

        // After equipping outfit, outfit is now slot 0 (in Worn), potions=slot 1, leather=slot 2
        click_test_id(&mut app, &mut sink, "inv-item-2");
        click_test_id(&mut app, &mut sink, "inv-equip-2");
        assert_eq!(app.engine.stat_total(&StatKey::QuickSpace), 20);
        assert_eq!(app.engine.stat_total(&StatKey::BackpackSpace), 19); // 14 + 5 fallback
        app.widgets.page_scroll.offset_y = 0.0;
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
        assert!(sink.has_text("Kieszenie: +5 Plecak (w zbroi)"));

        // Verify Postać -> ZBROJA panel reflects the worn Leather armor (1 / 6, HP: 5 / 5)
        click_test_id(&mut app, &mut sink, "nav-tab-character");
        assert!(sink.has_text("1 / 6"));
        assert!(sink.has_text("HP: 5 / 5"));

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
    fn strip_variants_tab_renders_all_three_variations_and_filters_cleanly() {
        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

        click_test_id(&mut app, &mut sink, "nav-tab-variants");
        assert_eq!(app.view, AppView::StripVariants);
        assert!(sink.has_test_id("var-sec-a"));
        assert!(sink.has_test_id("var-sec-b"));
        assert!(sink.has_test_id("var-sec-c"));
        assert!(sink.has_icon(ui_kit::icons::IconId::Sword));
        assert!(sink.has_icon(ui_kit::icons::IconId::Armor));
        assert!(sink.has_icon(ui_kit::icons::IconId::Flask));
        assert!(sink.has_icon(ui_kit::icons::IconId::Wrench));
        assert!(sink.has_icon(ui_kit::icons::IconId::Grip));
        assert!(sink.has_text("Karty 1 — Paski akcji (Compact Action Strips)"));
        assert!(sink.has_text("Ścięcie"));

        // Filter to Variant C only -> brings Karty 3 into viewport
        click_test_id(&mut app, &mut sink, "var-filter-c");
        assert!(!sink.has_test_id("var-sec-a"));
        assert!(!sink.has_test_id("var-sec-b"));
        assert!(sink.has_test_id("var-sec-c"));
        assert!(sink.has_text("Karty 3 — Zwijane mini-paski (Accordion Cards)"));

        // Filter to Variant B only -> brings Karty 2 into viewport
        click_test_id(&mut app, &mut sink, "var-filter-b");
        assert!(!sink.has_test_id("var-sec-a"));
        assert!(sink.has_test_id("var-sec-b"));
        assert!(!sink.has_test_id("var-sec-c"));
        assert!(sink.has_text("Karty 2 — Siatka kart taktycznych (2-Column RPG Cards)"));

        // Filter back to All
        click_test_id(&mut app, &mut sink, "var-filter-all");
        assert!(sink.has_test_id("var-sec-a"));
        assert!(sink.has_test_id("var-sec-b"));
        assert!(sink.has_test_id("var-sec-c"));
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
}
