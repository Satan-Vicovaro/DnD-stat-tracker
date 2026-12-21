#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod character_screen;
mod gallery;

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
    controls::{ButtonConfig, ButtonSize, ButtonStyle, ToggleConfig, ui_button, ui_toggle},
    layout::{ScrollAreaConfig, ui_grow, ui_scroll_area, ui_text},
    overlays::{TabItem, TabStyle, TabsConfig, ToastView, ui_tabs, ui_toast_viewport},
    theme::{FONT_SANS_BOLD, Theme, Tone},
};

use crate::{
    character_screen::{
        CharacterScreenState, CharacterScreenStrings, CharacterUiAction, StatusModalControls,
        render_character_screen, render_status_modal,
    },
    gallery::{
        GalleryAction, GalleryState, GalleryStrings, GalleryWidgets, render_demo_modal,
        render_gallery,
    },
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

const APP_TABS: [TabItem<'static>; 1] = [TabItem::new(
    "Postać",
    Tone::Amber,
    Some(ElementMeta::new("nav-tab-character", "tab")),
)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppView {
    Character,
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
    pub state: GalleryState,
    pub widgets: GalleryWidgets,
    pub strings: GalleryStrings,
    pending_view_toggle: bool,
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
            state,
            widgets,
            strings,
            pending_view_toggle: false,
        }
    }

    pub fn on_text_input(&mut self, field_id: &str, text: &str) {
        if self
            .char_ui
            .handle_text_input(&mut self.engine, field_id, text)
        {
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
        self.pending_view_toggle = false;
    }

    fn is_modal_open(&self) -> bool {
        (self.view == AppView::Gallery && self.state.modal_open)
            || (self.view == AppView::Character && self.char_ui.status_modal.open)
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
        let view_toggled = std::mem::take(&mut self.pending_view_toggle);

        if !gallery_actions.is_empty() || !char_actions.is_empty() || view_toggled {
            if view_toggled {
                self.view = match self.view {
                    AppView::Character => AppView::Gallery,
                    AppView::Gallery => AppView::Character,
                };
                self.widgets.page_scroll.offset_y = 0.0;
                self.focus.blur();
            }
            self.apply_actions(gallery_actions);
            self.apply_character_actions(char_actions);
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
            AppView::Gallery => self.strings.rebuild(&self.state, &self.widgets),
        }

        let view = self.view;
        let overlay_blocking = self.is_modal_open();
        let mut status_controls = self.char_ui.status_modal.controls;
        let mut char_actions = Vec::new();
        let mut toggle_view = false;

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
                state: &self.state,
                strings: &self.strings,
                widgets: &mut self.widgets,
                toggle_view: &mut toggle_view,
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
        self.pending_view_toggle = toggle_view;

        emit_text_overlay(&self.clay, pending_ov.as_ref(), sink);
        self.focus.end_frame(input.pressed);
        self.widgets.page_scroll.sync_metrics(&self.clay);
        if self.view == AppView::Gallery {
            self.widgets.table_scroll.sync_metrics(&self.clay);
        } else if self.char_ui.status_modal.open {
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
}

struct RootRenderCtx<'render, 'frame> {
    view: AppView,
    engine: &'render GameEngine,
    char_ui: &'render CharacterScreenState,
    status_controls: &'frame mut StatusModalControls,
    char_strings: &'render CharacterScreenStrings,
    char_actions: &'frame mut Vec<CharacterUiAction>,
    state: &'render GalleryState,
    strings: &'render GalleryStrings,
    widgets: &'frame mut GalleryWidgets,
    toggle_view: &'frame mut bool,
}

fn render_top_toolbar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    view: AppView,
    widgets: &mut GalleryWidgets,
    toggle_view: &mut bool,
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

        let mut tab_slot = Declaration::new();
        tab_slot.layout().end();
        clay.with(&tab_slot, |clay| {
            if ui_tabs(
                clay,
                ctx,
                &TabsConfig {
                    id: "app-nav-tabs",
                    items: &APP_TABS,
                    selected: if view == AppView::Character {
                        0
                    } else {
                        usize::MAX
                    },
                    style: TabStyle::Underline,
                    bypass_readonly: true,
                },
            )
            .is_some()
                && view != AppView::Character
            {
                *toggle_view = true;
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

        let gal_label = match view {
            AppView::Character => "Galeria UI",
            AppView::Gallery => "Karta Postaci",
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
            *toggle_view = true;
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
        render_top_toolbar(clay, ctx, root.view, root.widgets, root.toggle_view);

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
}
