use std::f32::consts::PI;

use clay_layout::{
    ClayLayoutScope, Color, Declaration,
    elements::{FloatingAttachPointType, FloatingAttachToElement, PointerCaptureMode},
    fixed, grow,
    id::Id,
    layout::{LayoutDirection, Padding, Sizing},
    math::Vector2,
};

use crate::{
    context::{ElementMeta, UiContext},
    controls::{ButtonConfig, ButtonSize, ButtonStyle, ui_button},
    layout::{RevealState, ui_collapsible},
    primitives::{
        ANIM_SNAP_EPSILON, BadgePillSpec, align_center, align_left_center, align_right_center,
        grow_box, render_badge_pill, render_divider_bar, render_icon_dismiss_btn,
        render_title_subtitle, style_surface, text, text_nowrap,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Theme, Tone},
};

const TOAST_MIN_DURATION_SEC: f32 = 0.2;
const TOAST_MAX_ENTRIES: usize = 5;
const TOAST_ENTER_SEC: f32 = 0.15;
const TOAST_EXIT_SEC: f32 = 0.15;
const TOAST_SLIDE_OFFSET_PX: f32 = 14.0;
const TOAST_PROGRESS_H: f32 = 3.0;
const TOAST_MIN_ALPHA: f32 = 0.02;
const TOOLTIP_ENTER_SEC: f32 = 0.09;
const TOOLTIP_SLIDE_PX: f32 = 4.0;

/// Visual tab variant for [`ui_tabs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabStyle {
    Underline,
    Pills,
}

/// Single tab entry inside [`TabsConfig`].
#[derive(Debug, Clone, Copy)]
pub struct TabItem<'render> {
    pub label: &'render str,
    pub badge: Option<&'render str>,
    pub tone: Tone,
    pub meta: Option<ElementMeta>,
}

impl<'render> TabItem<'render> {
    pub const fn new(label: &'render str, tone: Tone, meta: Option<ElementMeta>) -> Self {
        Self {
            label,
            badge: None,
            tone,
            meta,
        }
    }
}

/// Configuration for [`ui_tabs`].
#[derive(Debug, Clone, Copy)]
pub struct TabsConfig<'cfg, 'render> {
    pub id: &'static str,
    pub items: &'cfg [TabItem<'render>],
    pub selected: usize,
    pub style: TabStyle,
    pub bypass_readonly: bool,
}

fn render_tab_badge<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    badge: &'render str,
    tone: Tone,
    active: bool,
) {
    let pal = t.palette(tone);
    let mut b_decl = Declaration::new();
    b_decl
        .layout()
        .padding(Padding::new(t.space_xs, t.space_xs, t.border_thin, t.border_thin))
        .end();
    style_surface(
        &mut b_decl,
        if active { t.bg_sunken } else { pal.bg_subtle },
        None,
        t.radius_pill,
    );
    clay.with(&b_decl, |clay| {
        text_nowrap(
            clay,
            badge,
            FONT_MONO,
            t.font_2xs,
            if active { pal.text_bright } else { pal.text },
        );
    });
}

fn render_underline_tab<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    tab_id: Id,
    item: &TabItem<'render>,
    active: bool,
    interactive: bool,
) -> bool {
    let t = ctx.theme;
    let pal = t.palette(item.tone);
    let hovered = interactive && clay.pointer_over(tab_id);
    let bg = if active {
        pal.bg_subtle
    } else if hovered {
        t.bg_elevated
    } else {
        t.hit_target
    };
    let fg = if active {
        pal.text_bright
    } else if hovered {
        t.text_primary
    } else {
        t.text_muted
    };

    let mut tab_decl = Declaration::new();
    tab_decl
        .id(tab_id)
        .layout()
        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
        .child_gap(t.space_xs)
        .child_alignment(align_center())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .corner_radius()
        .top_left(t.radius_sm)
        .top_right(t.radius_sm)
        .end()
        .background_color(bg);

    if active {
        tab_decl
            .border()
            .color(pal.border)
            .bottom(t.border_thick)
            .end();
    }

    let mut clicked = false;
    clay.with(&tab_decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        text_nowrap(clay, item.label, FONT_SANS_BOLD, t.font_sm, fg);
        if let Some(badge) = item.badge {
            render_tab_badge(clay, t, badge, item.tone, active);
        }
    });
    clicked
}

fn render_pill_tab<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    tab_id: Id,
    item: &TabItem<'render>,
    active: bool,
    interactive: bool,
) -> bool {
    let t = ctx.theme;
    let pal = t.palette(item.tone);
    let hovered = interactive && clay.pointer_over(tab_id);
    let (bg, border, fg) = if active {
        (pal.fill, pal.border, t.white)
    } else if hovered {
        (t.bg_elevated, t.border_strong, t.text_primary)
    } else {
        (t.bg_panel, t.border_subtle, t.text_secondary)
    };

    let mut tab_decl = Declaration::new();
    tab_decl
        .id(tab_id)
        .layout()
        .padding(Padding::new(t.space_md, t.space_md, t.space_xs, t.space_xs))
        .child_gap(t.space_xs)
        .child_alignment(align_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(&mut tab_decl, bg, Some((border, t.border_thin)), t.radius_sm);

    let mut clicked = false;
    clay.with(&tab_decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        text_nowrap(clay, item.label, FONT_SANS_BOLD, t.font_xs, fg);
        if let Some(badge) = item.badge {
            render_tab_badge(clay, t, badge, item.tone, active);
        }
    });
    clicked
}

/// Horizontal tab bar supporting underline and pill-badge styles.
/// Returns `Some(index)` when a tab is clicked.
pub fn ui_tabs<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &TabsConfig<'_, 'render>,
) -> Option<usize> {
    let t = ctx.theme;
    let interactive = ctx.can_interact(cfg.bypass_readonly);
    let mut picked = None;

    match cfg.style {
        TabStyle::Underline => {
            let mut wrap_decl = Declaration::new();
            wrap_decl
                .id(clay.id(cfg.id))
                .layout()
                .width(grow!())
                .direction(LayoutDirection::TopToBottom)
                .end();

            clay.with(&wrap_decl, |clay| {
                let mut row_decl = Declaration::new();
                row_decl
                    .layout()
                    .width(grow!())
                    .child_gap(t.space_xs)
                    .direction(LayoutDirection::LeftToRight)
                    .end();

                clay.with(&row_decl, |clay| {
                    for (i, item) in cfg.items.iter().enumerate() {
                        let tab_id = clay.id_index(cfg.id, i as u32 + 1);
                        ctx.register_meta(tab_id, item.meta);
                        let active = cfg.selected == i;
                        if render_underline_tab(clay, ctx, tab_id, item, active, interactive) {
                            picked = Some(i);
                        }
                    }
                });
                render_divider_bar(clay, t);
            });
        }
        TabStyle::Pills => {
            let mut bar_decl = Declaration::new();
            bar_decl
                .id(clay.id(cfg.id))
                .layout()
                .width(grow!())
                .child_gap(t.space_xs)
                .direction(LayoutDirection::LeftToRight)
                .end();

            clay.with(&bar_decl, |clay| {
                for (i, item) in cfg.items.iter().enumerate() {
                    let tab_id = clay.id_index(cfg.id, i as u32 + 1);
                    ctx.register_meta(tab_id, item.meta);
                    let active = cfg.selected == i;
                    if render_pill_tab(clay, ctx, tab_id, item, active, interactive) {
                        picked = Some(i);
                    }
                }
            });
        }
    }

    picked
}

/// Configuration for [`ui_accordion`].
#[derive(Debug, Clone, Copy)]
pub struct AccordionConfig<'render> {
    pub id: &'static str,
    pub title: &'render str,
    pub subtitle: Option<&'render str>,
    pub badge: Option<(&'render str, Tone)>,
    pub tone: Tone,
    pub bypass_readonly: bool,
    pub header_meta: Option<ElementMeta>,
}

fn render_accordion_header<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    cfg: &AccordionConfig<'render>,
    header_id: Id,
    open: bool,
    interactive: bool,
) -> bool {
    let t = ctx.theme;
    let pal = t.palette(cfg.tone);
    let hovered = interactive && clay.pointer_over(header_id);

    let mut hdr_decl = Declaration::new();
    hdr_decl
        .id(header_id)
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
        .child_gap(t.space_sm)
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .background_color(if hovered { t.bg_elevated } else { t.hit_target });

    let mut toggled = false;
    clay.with(&hdr_decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            toggled = true;
        }
        text(clay, if open { "▼" } else { "▶" }, FONT_SANS_BOLD, t.font_2xs, pal.text);
        render_title_subtitle(
            clay,
            t,
            cfg.title,
            t.font_sm,
            t.text_primary,
            cfg.subtitle,
            t.font_2xs,
        );
        if let Some((b_text, b_tone)) = cfg.badge {
            render_badge_pill(
                clay,
                t,
                &BadgePillSpec {
                    id: None,
                    text: b_text,
                    tone: b_tone,
                    font_id: FONT_SANS_BOLD,
                    font_size: t.font_2xs,
                    pad_x: t.space_xs,
                    pad_y: t.space_3xs,
                    radius: t.radius_xs,
                    bright_text: true,
                    nowrap: true,
                },
            );
        }
    });
    toggled
}

/// Collapsible section with clickable header and fast spring-animated body reveal.
pub fn ui_accordion<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &AccordionConfig<'render>,
    state: &mut RevealState,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    let interactive = ctx.can_interact(cfg.bypass_readonly);
    let header_id = clay.id_index(cfg.id, 1);
    let clip_id = clay.id_index(cfg.id, 2);
    let inner_id = clay.id_index(cfg.id, 3);
    ctx.register_meta(header_id, cfg.header_meta);
    let pal = t.palette(cfg.tone);

    let mut card_decl = Declaration::new();
    card_decl
        .id(clay.id(cfg.id))
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(
        &mut card_decl,
        t.bg_panel,
        Some((if state.open { pal.border } else { t.border_subtle }, t.border_thin)),
        t.radius_sm,
    );

    clay.with(&card_decl, |clay| {
        if render_accordion_header(clay, ctx, cfg, header_id, state.open, interactive) {
            state.toggle();
        }
        state.tick(ctx.input.dt);
        if state.is_visible() {
            ui_collapsible(clay, ctx, clip_id, inner_id, *state, |clay, ctx| {
                render_divider_bar(clay, t);
                let mut body_decl = Declaration::new();
                body_decl
                    .layout()
                    .width(grow!())
                    .padding(Padding::all(t.space_md))
                    .child_gap(t.space_sm)
                    .direction(LayoutDirection::TopToBottom)
                    .end()
                    .background_color(t.bg_sunken);
                clay.with(&body_decl, |clay| body(clay, ctx));
            });
        }
    });
}

/// Placement of a floating tooltip card relative to its host container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TooltipPlacement {
    Below,
    Above,
    /// Below host, aligned to the host's left edge (prevents left-viewport clipping).
    BelowStart,
    /// Above host, aligned to the host's left edge (prevents left-viewport clipping).
    AboveStart,
}

/// Key/value entry inside [`TooltipBoxConfig`].
#[derive(Debug, Clone, Copy)]
pub struct TooltipRow<'render> {
    pub label: &'render str,
    pub value: &'render str,
    pub tone: Tone,
}

/// Configuration for [`ui_tooltip_box`].
#[derive(Debug, Clone, Copy)]
pub struct TooltipBoxConfig<'cfg, 'render> {
    pub id: &'static str,
    pub tooltip_title: &'render str,
    pub rows: &'cfg [TooltipRow<'render>],
    pub placement: TooltipPlacement,
    pub meta: Option<ElementMeta>,
    pub popup_meta: Option<ElementMeta>,
}

fn render_tooltip_popup<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &TooltipBoxConfig<'_, 'render>,
) {
    let t = ctx.theme;
    let popup_id = clay.id_index(cfg.id, 1);
    ctx.register_meta(popup_id, cfg.popup_meta);

    let elapsed = ctx.focus.track_tooltip_hover(cfg.id, ctx.input.dt);
    let progress = (elapsed / TOOLTIP_ENTER_SEC).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - progress).powi(3);
    let alpha = eased.clamp(TOAST_MIN_ALPHA, 1.0);
    let slide = (1.0 - eased) * TOOLTIP_SLIDE_PX;

    let (el_pt, parent_pt, dy) = match cfg.placement {
        TooltipPlacement::Below => (
            FloatingAttachPointType::CenterTop,
            FloatingAttachPointType::CenterBottom,
            f32::from(t.space_xs) - slide,
        ),
        TooltipPlacement::Above => (
            FloatingAttachPointType::CenterBottom,
            FloatingAttachPointType::CenterTop,
            -f32::from(t.space_xs) + slide,
        ),
        TooltipPlacement::BelowStart => (
            FloatingAttachPointType::LeftTop,
            FloatingAttachPointType::LeftBottom,
            f32::from(t.space_xs) - slide,
        ),
        TooltipPlacement::AboveStart => (
            FloatingAttachPointType::LeftBottom,
            FloatingAttachPointType::LeftTop,
            -f32::from(t.space_xs) + slide,
        ),
    };

    let mut pop_decl = Declaration::new();
    pop_decl
        .id(popup_id)
        .layout()
        .width(fixed!(t.tooltip_width))
        .padding(Padding::all(t.space_md))
        .child_gap(t.space_xs)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .floating()
        .attach_to(FloatingAttachToElement::Parent)
        .attach_points(el_pt, parent_pt)
        .offset(Vector2::new(0.0, dy))
        .z_index(t.tooltip_z)
        .pointer_capture_mode(PointerCaptureMode::Passthrough)
        .end();
    style_surface(
        &mut pop_decl,
        scale_alpha(t.bg_sunken, alpha),
        Some((scale_alpha(t.border_strong, alpha), t.border_thin)),
        t.radius_sm,
    );

    clay.with(&pop_decl, |clay| {
        let mut title_decl = Declaration::new();
        title_decl
            .layout()
            .width(grow!())
            .padding(Padding::new(0, 0, 0, t.space_2xs))
            .end()
            .border()
            .color(scale_alpha(t.border_subtle, alpha))
            .bottom(t.border_thin)
            .end();
        clay.with(&title_decl, |clay| {
            text(
                clay,
                cfg.tooltip_title,
                FONT_SANS_BOLD,
                t.font_xs,
                scale_alpha(t.text_primary, alpha),
            );
        });

        for row in cfg.rows {
            let pal = t.palette(row.tone);
            let mut row_decl = Declaration::new();
            row_decl
                .layout()
                .width(grow!())
                .child_gap(t.space_sm)
                .direction(LayoutDirection::LeftToRight)
                .end();
            clay.with(&row_decl, |clay| {
                grow_box(clay, |clay| {
                    text(
                        clay,
                        row.label,
                        FONT_SANS,
                        t.font_xs,
                        scale_alpha(t.text_secondary, alpha),
                    );
                });
                text_nowrap(
                    clay,
                    row.value,
                    FONT_MONO,
                    t.font_xs,
                    scale_alpha(pal.text_bright, alpha),
                );
            });
        }
    });
}

/// Wraps a host element and displays a floating key/value breakdown popover on hover.
pub fn ui_tooltip_box<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &TooltipBoxConfig<'_, 'render>,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);
    let can_show = ctx.can_interact(true);

    let mut host_decl = Declaration::new();
    host_decl
        .id(id)
        .layout()
        .width(grow!())
        .end()
        .background_color(t.hit_target);

    clay.with(&host_decl, |clay| {
        let is_hovered = can_show && clay.hovered();
        body(clay, ctx);
        if is_hovered && !cfg.rows.is_empty() {
            render_tooltip_popup(clay, ctx, cfg);
        }
    });
}

/// Modal dialog width preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalSize {
    Sm,
    Md,
    Lg,
    Xl,
}

/// Configuration for [`ui_modal`].
#[derive(Debug, Clone, Copy)]
pub struct ModalConfig<'render> {
    pub id: &'static str,
    pub title: &'render str,
    pub subtitle: Option<&'render str>,
    pub size: ModalSize,
    pub tone: Tone,
    pub backdrop_meta: Option<ElementMeta>,
    pub dialog_meta: Option<ElementMeta>,
    pub close_meta: Option<ElementMeta>,
}

fn render_modal_header<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &ModalConfig<'render>,
) -> bool {
    let t = ctx.theme;
    let pal = t.palette(cfg.tone);
    let mut hdr_decl = Declaration::new();
    hdr_decl
        .layout()
        .width(grow!())
        .child_gap(t.space_sm)
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end();

    let mut closed = false;
    clay.with(&hdr_decl, |clay| {
        render_title_subtitle(
            clay,
            t,
            cfg.title,
            t.font_lg,
            pal.text_bright,
            cfg.subtitle,
            t.font_xs,
        );
        let close_cfg = ButtonConfig::new(cfg.close_meta.map_or("modal-close-btn", |m| m.test_id), "×")
            .with_style(ButtonStyle::Subtle(Tone::Neutral))
            .with_size(ButtonSize::Sm)
            .with_bypass_readonly(true)
            .with_meta(cfg.close_meta);
        if ui_button(clay, ctx, &close_cfg) {
            closed = true;
        }
    });
    closed
}

/// Full-viewport modal dialog (`role="dialog"`). Returns `true` when dismissal is requested
/// (close button, backdrop click outside dialog, or Escape key).
pub fn ui_modal<'clay: 'render, 'render, B, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &ModalConfig<'render>,
    body: B,
    footer: F,
) -> bool
where
    B: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    let backdrop_id = clay.id(cfg.id);
    let dialog_id = clay.id_index(cfg.id, 1);
    ctx.register_meta(backdrop_id, cfg.backdrop_meta);
    ctx.register_meta(dialog_id, cfg.dialog_meta);

    let pal = t.palette(cfg.tone);
    let width = match cfg.size {
        ModalSize::Sm => t.modal_sm_w,
        ModalSize::Md => t.modal_md_w,
        ModalSize::Lg => t.modal_lg_w,
        ModalSize::Xl => t.modal_xl_w,
    }
    .min((ctx.input.width - f32::from(t.space_xl)).max(t.modal_min_w));

    let mut close_requested = false;
    let outside_dialog_pressed = ctx.input.pressed && !clay.pointer_over(dialog_id);

    ctx.with_overlay_layer(|ctx| {
        ctx.overlay_child_consumed = false;
        let mut backdrop_decl = Declaration::new();
        backdrop_decl
            .id(backdrop_id)
            .layout()
            .width(grow!())
            .height(grow!())
            .padding(Padding::all(t.space_lg))
            .child_alignment(align_center())
            .end()
            .background_color(t.bg_backdrop)
            .floating()
            .attach_to(FloatingAttachToElement::Root)
            .attach_points(
                FloatingAttachPointType::LeftTop,
                FloatingAttachPointType::LeftTop,
            )
            .z_index(t.modal_z)
            .pointer_capture_mode(PointerCaptureMode::Capture)
            .end();

        clay.with(&backdrop_decl, |clay| {
            let mut dialog_decl = Declaration::new();
            dialog_decl
                .id(dialog_id)
                .layout()
                .width(fixed!(width))
                .padding(Padding::all(t.space_lg))
                .child_gap(t.space_md)
                .direction(LayoutDirection::TopToBottom)
                .end();
            style_surface(&mut dialog_decl, t.bg_panel, Some((pal.border, t.border_thin)), t.radius_lg);

            clay.with(&dialog_decl, |clay| {
                if render_modal_header(clay, ctx, cfg) {
                    close_requested = true;
                }
                render_divider_bar(clay, t);

                let mut body_decl = Declaration::new();
                body_decl
                    .layout()
                    .width(grow!())
                    .child_gap(t.space_sm)
                    .direction(LayoutDirection::TopToBottom)
                    .end();
                clay.with(&body_decl, |clay| body(clay, ctx));

                render_divider_bar(clay, t);

                let mut footer_decl = Declaration::new();
                footer_decl
                    .layout()
                    .width(grow!())
                    .child_gap(t.space_sm)
                    .child_alignment(align_right_center())
                    .direction(LayoutDirection::LeftToRight)
                    .end();
                clay.with(&footer_decl, |clay| footer(clay, ctx));
            });
        });

        if !ctx.overlay_child_consumed && (ctx.input.key_escape || outside_dialog_pressed) {
            close_requested = true;
        }
    });

    close_requested
}

/// Stored toast notification entry.
#[derive(Debug, Clone)]
pub struct ToastEntry {
    pub id: u32,
    pub message: String,
    pub tone: Tone,
    pub remaining_sec: f32,
    pub duration_sec: f32,
    pub elapsed_sec: f32,
}

impl ToastEntry {
    /// Fraction of lifetime remaining (`1.0` when newly pushed → `0.0` at expiry).
    pub fn progress(&self) -> f32 {
        (self.remaining_sec / self.duration_sec.max(f32::EPSILON)).clamp(0.0, 1.0)
    }

    /// Cubic ease-out entrance progress (`0.0` → `1.0` over [`TOAST_ENTER_SEC`]).
    pub fn enter_progress(&self) -> f32 {
        let t = (self.elapsed_sec / TOAST_ENTER_SEC).clamp(0.0, 1.0);
        1.0 - (1.0 - t).powi(3)
    }

    /// Combined entrance/exit opacity multiplier (clamped above `0.0` so Clay keeps hit-boxes).
    pub fn anim_alpha(&self) -> f32 {
        let enter = self.enter_progress();
        let exit = (self.remaining_sec / TOAST_EXIT_SEC).clamp(0.0, 1.0);
        enter.min(exit).clamp(TOAST_MIN_ALPHA, 1.0)
    }
}

/// Queue managing active auto-expiring toast notifications.
#[derive(Debug, Default)]
pub struct ToastQueue {
    next_id: u32,
    pub entries: Vec<ToastEntry>,
}

impl ToastQueue {
    pub fn push(&mut self, message: impl Into<String>, tone: Tone, duration_sec: f32) {
        self.next_id = self.next_id.wrapping_add(1);
        let dur = duration_sec.max(TOAST_MIN_DURATION_SEC);
        self.entries.push(ToastEntry {
            id: self.next_id,
            message: message.into(),
            tone,
            remaining_sec: dur,
            duration_sec: dur,
            elapsed_sec: 0.0,
        });
        if self.entries.len() > TOAST_MAX_ENTRIES {
            self.entries.remove(0);
        }
    }

    pub fn tick(&mut self, dt: f32) {
        let step = dt.max(0.0);
        for entry in &mut self.entries {
            entry.elapsed_sec += step;
            entry.remaining_sec -= step;
        }
        self.entries.retain(|e| e.remaining_sec > 0.0);
    }

    pub fn dismiss(&mut self, id: u32) {
        self.entries.retain(|e| e.id != id);
    }
}

/// Borrowed slice view for [`ui_toast_viewport`].
#[derive(Debug, Clone, Copy)]
pub struct ToastView<'render> {
    pub id: u32,
    pub message: &'render str,
    pub tone: Tone,
    pub progress: f32,
    pub enter_progress: f32,
    pub alpha: f32,
    pub meta: Option<ElementMeta>,
    pub dismiss_meta: Option<ElementMeta>,
}

impl<'render> ToastView<'render> {
    /// Builds a [`ToastView`] directly from a [`ToastEntry`] with live animation curves.
    pub fn from_entry(
        entry: &'render ToastEntry,
        meta: Option<ElementMeta>,
        dismiss_meta: Option<ElementMeta>,
    ) -> Self {
        Self {
            id: entry.id,
            message: entry.message.as_str(),
            tone: entry.tone,
            progress: entry.progress(),
            enter_progress: entry.enter_progress(),
            alpha: entry.anim_alpha(),
            meta,
            dismiss_meta,
        }
    }
}

fn scale_alpha(color: Color, alpha: f32) -> Color {
    Color::rgba(color.r, color.g, color.b, (color.a * alpha).max(TOAST_MIN_ALPHA))
}

fn render_toast_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id_prefix: &'static str,
    idx: usize,
    entry: &ToastView<'render>,
) -> bool {
    let t = ctx.theme;
    let pal = t.palette(entry.tone);
    let alpha = entry.alpha.clamp(TOAST_MIN_ALPHA, 1.0);
    let card_id = clay.id_index(id_prefix, idx as u32 + 1);
    ctx.register_meta(card_id, entry.meta);

    let mut card_decl = Declaration::new();
    card_decl
        .id(card_id)
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(
        &mut card_decl,
        scale_alpha(pal.bg_subtle, alpha),
        Some((scale_alpha(pal.border, alpha), t.border_thick)),
        t.radius_md,
    );

    let font_size = if entry.tone == Tone::Rose {
        t.font_md
    } else {
        t.font_sm
    };

    let mut dismissed = false;
    clay.with(&card_decl, |clay| {
        let mut row_decl = Declaration::new();
        row_decl
            .layout()
            .width(grow!())
            .padding(Padding::new(t.space_lg, t.space_md, t.space_md, t.space_sm))
            .child_gap(t.space_md)
            .child_alignment(align_left_center())
            .direction(LayoutDirection::LeftToRight)
            .end();
        clay.with(&row_decl, |clay| {
            grow_box(clay, |clay| {
                text(
                    clay,
                    entry.message,
                    FONT_SANS_BOLD,
                    font_size,
                    scale_alpha(pal.text_bright, alpha),
                );
            });
            let x_id = clay.id_index(id_prefix, 100 + idx as u32);
            if render_icon_dismiss_btn(clay, ctx, x_id, entry.dismiss_meta, t.radius_xs) {
                dismissed = true;
            }
        });

        let mut bar_wrap = Declaration::new();
        bar_wrap
            .layout()
            .width(grow!())
            .padding(Padding::new(t.space_sm, t.space_sm, 0, t.space_2xs))
            .direction(LayoutDirection::LeftToRight)
            .end();
        clay.with(&bar_wrap, |clay| {
            let mut track_decl = Declaration::new();
            track_decl
                .layout()
                .width(grow!())
                .height(fixed!(TOAST_PROGRESS_H))
                .direction(LayoutDirection::LeftToRight)
                .end();
            style_surface(
                &mut track_decl,
                scale_alpha(t.bg_sunken, alpha),
                None,
                t.radius_pill,
            );
            let frac = entry.progress.clamp(0.0, 1.0);
            clay.with(&track_decl, |clay| {
                if frac > 0.005 {
                    let mut fill_decl = Declaration::new();
                    fill_decl
                        .layout()
                        .width(Sizing::Percent(frac))
                        .height(fixed!(TOAST_PROGRESS_H))
                        .end();
                    style_surface(
                        &mut fill_decl,
                        scale_alpha(pal.fill, alpha),
                        None,
                        t.radius_pill,
                    );
                    clay.with(&fill_decl, |_| {});
                }
            });
        });
    });
    dismissed
}

/// Top-center floating toast notification stack. Returns `Some(id)` when a toast is dismissed.
pub fn ui_toast_viewport<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id_prefix: &'static str,
    entries: &[ToastView<'render>],
) -> Option<u32> {
    if entries.is_empty() {
        return None;
    }
    let t = ctx.theme;
    let stack_w = t
        .toast_w
        .min((ctx.input.width - f32::from(t.space_xl)).max(t.modal_min_w));
    // Gently slide the stack down into place when a new toast enters.
    let min_enter = entries
        .iter()
        .map(|e| e.enter_progress.clamp(0.0, 1.0))
        .fold(1.0_f32, f32::min);
    let slide_y = (1.0 - min_enter) * TOAST_SLIDE_OFFSET_PX;
    let mut dismissed_id = None;

    ctx.with_overlay_layer(|ctx| {
        let mut stack_decl = Declaration::new();
        stack_decl
            .id(clay.id(id_prefix))
            .layout()
            .width(fixed!(stack_w))
            .child_gap(t.toast_gap)
            .direction(LayoutDirection::TopToBottom)
            .end()
            .floating()
            .attach_to(FloatingAttachToElement::Root)
            .attach_points(
                FloatingAttachPointType::CenterTop,
                FloatingAttachPointType::CenterTop,
            )
            .offset(Vector2::new(0.0, f32::from(t.space_lg) - slide_y))
            .z_index(t.toast_z)
            .pointer_capture_mode(PointerCaptureMode::Capture)
            .end();

        clay.with(&stack_decl, |clay| {
            for (i, entry) in entries.iter().enumerate() {
                if render_toast_card(clay, ctx, id_prefix, i, entry) {
                    dismissed_id = Some(entry.id);
                }
            }
        });
    });

    dismissed_id
}

/// Option inside [`RadialMenuConfig`].
#[derive(Debug, Clone, Copy)]
pub struct RadialOption {
    pub label: &'static str,
    pub meta: ElementMeta,
}

/// Configuration for [`ui_radial_menu`].
#[derive(Debug, Clone, Copy)]
pub struct RadialMenuConfig {
    pub trigger_id: &'static str,
    pub option_prefix: &'static str,
    pub default_label: &'static str,
    pub options: &'static [RadialOption],
    pub trigger_size: f32,
    pub option_size: f32,
    pub radius: f32,
    pub anim_speed: f32,
    pub z_index: i16,
    pub stage_padding: f32,
    pub trigger_meta: Option<ElementMeta>,
}

impl RadialMenuConfig {
    pub const fn stage_size(&self) -> f32 {
        (self.radius + self.option_size * 0.5 + self.stage_padding) * 2.0
    }
}

/// Persistent open/animation/selection state for [`ui_radial_menu`].
#[derive(Debug, Clone, Copy, Default)]
pub struct RadialMenuState {
    pub open: bool,
    pub anim: f32,
    pub selected: Option<usize>,
}

impl RadialMenuState {
    pub fn tick(&mut self, dt: f32, speed: f32) {
        let target = if self.open { 1.0 } else { 0.0 };
        let step = (dt * speed).min(1.0);
        self.anim += (target - self.anim) * step;
        if self.anim < ANIM_SNAP_EPSILON && !self.open {
            self.anim = 0.0;
        }
    }
}

fn render_radial_options<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    t: &Theme,
    cfg: &RadialMenuConfig,
    state: &mut RadialMenuState,
    interactive: bool,
) {
    if state.anim <= ANIM_SNAP_EPSILON || cfg.options.is_empty() {
        return;
    }
    let sky_pal = t.palette(Tone::Sky);
    let em_pal = t.palette(Tone::Emerald);
    let radius = cfg.radius * state.anim;
    let count = cfg.options.len() as f32;

    for (i, opt) in cfg.options.iter().enumerate() {
        let angle = -PI * 0.5 + (2.0 * PI * i as f32) / count;
        let dx = angle.cos() * radius;
        let dy = angle.sin() * radius;

        let opt_id = clay.id_index(cfg.option_prefix, i as u32 + 1);
        ctx.register_meta(opt_id, Some(opt.meta));

        let hovered = interactive && clay.pointer_over(opt_id);
        let base_color = if state.selected == Some(i) {
            em_pal.fill
        } else {
            t.bg_elevated
        };

        let mut opt_decl = Declaration::new();
        opt_decl
            .id(opt_id)
            .layout()
            .width(fixed!(cfg.option_size))
            .height(fixed!(cfg.option_size))
            .child_alignment(align_center())
            .end()
            .floating()
            .attach_to(FloatingAttachToElement::Parent)
            .attach_points(
                FloatingAttachPointType::CenterCenter,
                FloatingAttachPointType::CenterCenter,
            )
            .offset(Vector2::new(dx, dy))
            .z_index(cfg.z_index)
            .end();
        style_surface(
            &mut opt_decl,
            if hovered { sky_pal.fill_hover } else { base_color },
            Some((if hovered { sky_pal.border } else { t.border_strong }, t.border_thin)),
            t.radius_pill,
        );

        clay.with(&opt_decl, |clay| {
            if interactive && clay.hovered() && ctx.input.pressed {
                state.selected = Some(i);
                state.open = false;
            }
            text(clay, opt.label, FONT_SANS_BOLD, t.font_xs, t.white);
        });
    }
}

/// Animated floating radial action wheel (`role="menuitem"`).
pub fn ui_radial_menu<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &RadialMenuConfig,
    state: &mut RadialMenuState,
) {
    let t = ctx.theme;
    let interactive = ctx.can_interact(false);
    state.tick(ctx.input.dt, cfg.anim_speed);

    let center_label = state
        .selected
        .and_then(|i| cfg.options.get(i))
        .map_or(cfg.default_label, |o| o.label);

    let trigger_id = clay.id(cfg.trigger_id);
    ctx.register_meta(trigger_id, cfg.trigger_meta);

    let trigger_hovered = interactive && clay.pointer_over(trigger_id);
    let rose_pal = t.palette(Tone::Rose);

    let mut trigger_decl = Declaration::new();
    trigger_decl
        .id(trigger_id)
        .layout()
        .width(fixed!(cfg.trigger_size))
        .height(fixed!(cfg.trigger_size))
        .child_alignment(align_center())
        .end();
    style_surface(
        &mut trigger_decl,
        if !interactive {
            t.bg_sunken
        } else if trigger_hovered {
            rose_pal.fill_hover
        } else {
            rose_pal.fill
        },
        Some((rose_pal.border, t.border_thin)),
        t.radius_pill,
    );

    clay.with(&trigger_decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            state.open = !state.open;
        }
        text(
            clay,
            center_label,
            FONT_SANS_BOLD,
            t.font_sm,
            if interactive { t.white } else { t.text_disabled },
        );
        render_radial_options(clay, ctx, t, cfg, state, interactive);
    });
}
