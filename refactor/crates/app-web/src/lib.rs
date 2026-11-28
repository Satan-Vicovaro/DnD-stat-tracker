#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod gallery;

#[cfg(target_arch = "wasm32")]
mod wasm_bridge;

use clay_layout::{
    Clay, ClayLayoutScope, Declaration, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding},
    math::{Dimensions, Vector2},
};
use ui_kit::{
    context::{
        ElementMeta, FocusState, InputState, MetaRegistry, RenderSink, UiContext,
        emit_render_commands, emit_text_overlay,
    },
    controls::{ToggleConfig, ui_toggle},
    layout::{ScrollAreaConfig, ui_grow, ui_scroll_area, ui_text},
    overlays::{ToastView, ui_toast_viewport},
    theme::{FONT_SANS_BOLD, Theme, Tone},
};

use crate::gallery::{
    GalleryAction, GalleryState, GalleryStrings, GalleryWidgets, render_demo_modal, render_gallery,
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

    pub state: GalleryState,
    pub widgets: GalleryWidgets,
    pub strings: GalleryStrings,
}

impl ShowcaseApp {
    pub fn new<F>(width: f32, height: f32, hide_focused_text: bool, measure_width: F) -> Self
    where
        F: Fn(&str, u16, u16) -> f32 + 'static,
    {
        let _ = game_core::workspace_ready();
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
            state,
            widgets,
            strings,
        }
    }

    pub fn on_text_input(&mut self, field_id: &str, text: &str) {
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
            pressed: down && !self.prev_down,
            scroll_dx,
            scroll_dy,
            key_escape,
            key_enter,
            dt,
        };
        self.prev_down = down;

        self.widgets.ro_toggle.tick(dt);
        self.widgets.demo_toggle.tick(dt);
        self.state.toasts.tick(dt);

        self.clay
            .set_layout_dimensions(Dimensions::new(clamped_w, clamped_h));
        self.clay
            .pointer_state(Vector2::new(mouse_x, mouse_y), down);

        if scroll_dy.abs() > f32::EPSILON && !self.state.modal_open {
            let consumed = self.widgets.table_scroll.apply_wheel(&self.clay, scroll_dy);
            if !consumed {
                self.widgets.page_scroll.apply_wheel(&self.clay, scroll_dy);
            }
        }

        self.meta.clear();
        self.focus.begin_frame(input.pressed, input.key_escape);
        self.widgets.actions.clear();
        self.strings.rebuild(&self.state, &self.widgets);

        let pending_ov = {
            let mut ctx = UiContext::new(input, &self.theme, &mut self.meta, &mut self.focus);
            ctx.hide_focused_text = self.hide_focused_text;
            ctx.read_only = self.state.read_only;
            ctx.overlay_blocking = self.state.modal_open;

            let mut clay = self.clay.begin::<(), ()>();
            render_root(&mut clay, &mut ctx, &self.state, &self.strings, &mut self.widgets);
            let ov = ctx.take_overlay_owned();
            let cmds = clay.end();
            emit_render_commands(cmds, ctx.meta, sink);
            ov
        };

        emit_text_overlay(&self.clay, pending_ov.as_ref(), sink);
        self.focus.end_frame(input.pressed);
        self.widgets.page_scroll.sync_metrics(&self.clay);
        self.widgets.table_scroll.sync_metrics(&self.clay);

        let actions = std::mem::take(&mut self.widgets.actions);
        self.apply_actions(actions);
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
                GalleryAction::PickPillsTab(i) => self.state.tab_pills = i,
                GalleryAction::DismissAlert => self.state.alert_open = false,
                GalleryAction::RestoreAlert => self.state.alert_open = true,
                GalleryAction::SelectRow(r) => self.state.selected_row = Some(r),
            }
        }
    }
}

fn render_root<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    state: &'render GalleryState,
    strings: &'render GalleryStrings,
    widgets: &mut GalleryWidgets,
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
        let mut header = Declaration::new();
        header
            .id(clay.id("TopToolbar"))
            .layout()
            .width(grow!())
            .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
            .child_gap(t.space_md)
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
                "ui-kit • Widget Gallery (Rust + Clay Wasm)",
                FONT_SANS_BOLD,
                t.font_md,
                t.palette(Tone::Amber).text_bright,
            );
            ui_grow(clay, |_| {});
            if ui_toggle(
                clay,
                ctx,
                &ToggleConfig {
                    id: "tb-readonly",
                    label: Some("Tylko odczyt"),
                    disabled: false,
                    bypass_readonly: true,
                    tone: Tone::Sky,
                    meta: Some(ElementMeta::new("tb-readonly", "switch")),
                },
                &mut widgets.ro_toggle,
            ) {
                widgets
                    .actions
                    .push(GalleryAction::ToggleReadOnly(widgets.ro_toggle.on));
            }
        });

        let mut page_scroll = widgets.page_scroll;
        ui_scroll_area(
            clay,
            ctx,
            &ScrollAreaConfig {
                padding: t.space_2xs,
                gap: t.space_md,
                ..ScrollAreaConfig::new("page-scroll", grow!())
            },
            &mut page_scroll,
            |clay, ctx| render_gallery(clay, ctx, state, strings, widgets),
        );
        widgets.page_scroll = page_scroll;
    });

    if state.modal_open {
        render_demo_modal(clay, ctx, widgets);
    }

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

#[cfg(test)]
mod tests {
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

    fn click_test_id(app: &mut ShowcaseApp, sink: &mut HeadlessSink, test_id: &str) {
        if !app.state.modal_open && !test_id.starts_with("gal-sel-") {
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

    #[test]
    fn gallery_renders_and_handles_inputs_select_and_controls() {
        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);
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
        let (mut app, mut sink) = new_test_app();
        app.update(TEST_W, TEST_H, 0.0, 0.0, false, TEST_DT, &mut sink);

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
}
