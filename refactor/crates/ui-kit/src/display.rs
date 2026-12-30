use clay_layout::{
    ClayLayoutScope, Color, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
};

use crate::{
    context::{ElementMeta, UiContext},
    controls::{ButtonConfig, ButtonSize, ButtonStyle, ui_button},
    icons::{IconId, ui_icon},
    primitives::{
        BadgePillSpec, align_center, align_left_center, grow_box, render_badge_pill,
        step_critically_damped_spring, style_surface, text, text_nowrap,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Theme, Tone},
};

const BAR_SPRING_OMEGA: f32 = 13.0;
const BAR_TRAIL_SPRING_OMEGA: f32 = 7.5;
const BAR_TRAIL_HOLD_SECS: f32 = 0.18;
const BAR_VISIBLE_EPSILON: f32 = 0.0004;
const BAR_GHOST_FADE_SPAN: f32 = 0.025;

/// Compact pill badge with semantic tone styling.
pub fn ui_badge<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: &'static str,
    label: &'render str,
    tone: Tone,
    meta: Option<ElementMeta>,
) {
    let t = ctx.theme;
    let elem_id = clay.id(id);
    ctx.register_meta(elem_id, meta);

    render_badge_pill(
        clay,
        t,
        &BadgePillSpec {
            id: Some(elem_id),
            text: label,
            tone,
            font_id: FONT_SANS_BOLD,
            font_size: t.font_2xs,
            pad_x: t.badge_pad_x,
            pad_y: t.badge_pad_y,
            radius: t.radius_xs,
            bright_text: true,
            nowrap: true,
        },
    );
}

/// Status pill showing a colored indicator dot next to a label.
pub fn ui_status_dot<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: &'static str,
    label: &'render str,
    tone: Tone,
    meta: Option<ElementMeta>,
) {
    let t = ctx.theme;
    let elem_id = clay.id(id);
    ctx.register_meta(elem_id, meta);
    let pal = t.palette(tone);

    let mut decl = Declaration::new();
    decl.id(elem_id)
        .layout()
        .padding(Padding::new(t.space_sm, t.space_sm, t.space_2xs, t.space_2xs))
        .child_gap(t.space_xs)
        .child_alignment(align_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(
        &mut decl,
        t.bg_sunken,
        Some((t.border_subtle, t.border_thin)),
        t.radius_pill,
    );

    clay.with(&decl, |clay| {
        let mut dot_decl = Declaration::new();
        dot_decl
            .layout()
            .width(fixed!(t.status_dot_size))
            .height(fixed!(t.status_dot_size))
            .end();
        style_surface(&mut dot_decl, pal.fill_hover, None, t.radius_pill);
        clay.with(&dot_decl, |_| {});

        text_nowrap(clay, label, FONT_SANS_BOLD, t.font_xs, pal.text);
    });
}

/// Visual style for loop-safe [`ui_chip`] tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipStyle {
    /// Tinted background with crisp 1px tone border.
    Subtle,
    /// Solid semantic fill with white text.
    Solid,
    /// Quiet borderless tinted label.
    Ghost,
}

/// Loop-safe compact tag/chip (no static ID collision inside lists).
pub fn ui_chip<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    label: &'render str,
    tone: Tone,
    style: ChipStyle,
) {
    let t = ctx.theme;
    let pal = t.palette(tone);
    let (bg, border, fg) = match style {
        ChipStyle::Subtle => (pal.bg_subtle, Some((pal.border, t.border_thin)), pal.text_bright),
        ChipStyle::Solid => (pal.fill, Some((pal.border, t.border_thin)), t.white),
        ChipStyle::Ghost => (t.hit_target, None, pal.text),
    };

    let mut decl = Declaration::new();
    decl.layout()
        .padding(Padding::new(
            t.badge_pad_x,
            t.badge_pad_x,
            t.badge_pad_y,
            t.badge_pad_y,
        ))
        .child_alignment(align_center())
        .end();
    style_surface(&mut decl, bg, border, t.radius_xs);
    clay.with(&decl, |clay| {
        text_nowrap(clay, label, FONT_SANS_BOLD, t.font_2xs, fg);
    });
}

/// Two-tone split key-value telemetry chip (`[KEY | VALUE]`), e.g. `OBR | 1k8+2` or `RED | 3`.
/// Safe to call repeatedly inside loops.
pub fn ui_kv_chip<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    key: &'render str,
    value: &'render str,
    tone: Tone,
) {
    let t = ctx.theme;
    let pal = t.palette(tone);

    let mut outer = Declaration::new();
    outer
        .layout()
        .child_alignment(align_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(
        &mut outer,
        t.bg_sunken,
        Some((pal.border, t.border_thin)),
        t.radius_xs,
    );

    clay.with(&outer, |clay| {
        let mut key_box = Declaration::new();
        key_box
            .layout()
            .padding(Padding::new(t.space_xs, t.space_xs, t.badge_pad_y, t.badge_pad_y))
            .child_alignment(align_center())
            .end()
            .background_color(t.bg_sunken);
        clay.with(&key_box, |clay| {
            text_nowrap(clay, key, FONT_SANS_BOLD, t.font_2xs, t.text_muted);
        });

        let mut val_box = Declaration::new();
        val_box
            .layout()
            .padding(Padding::new(t.space_xs, t.space_xs, t.badge_pad_y, t.badge_pad_y))
            .child_alignment(align_center())
            .end()
            .background_color(pal.bg_subtle);
        clay.with(&val_box, |clay| {
            text_nowrap(clay, value, FONT_MONO, t.font_2xs, pal.text_bright);
        });
    });
}

/// Discrete segmented pip/charge bar (`■ ■ ■ □ □`) for charges, armor segments, or kit budgets.
pub fn ui_pip_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    filled: u32,
    total: u32,
    tone: Tone,
) {
    const MAX_PIPS: u32 = 8;
    let t = ctx.theme;
    let pal = t.palette(tone);
    let count = total.clamp(1, MAX_PIPS);
    let lit = if total > MAX_PIPS {
        ((u64::from(filled) * u64::from(count) + u64::from(total) / 2) / u64::from(total)) as u32
    } else {
        filled.min(count)
    };

    let mut row = Declaration::new();
    row.layout()
        .child_gap(t.pip_gap)
        .child_alignment(align_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    clay.with(&row, |clay| {
        for i in 0..count {
            let mut pip = Declaration::new();
            pip.layout()
                .width(fixed!(t.pip_w))
                .height(fixed!(t.pip_h))
                .end();
            if i < lit {
                style_surface(&mut pip, pal.fill_hover, Some((pal.border, t.border_thin)), t.radius_xs);
            } else {
                style_surface(&mut pip, t.bg_sunken, Some((t.border_subtle, t.border_thin)), t.radius_xs);
            }
            clay.with(&pip, |_| {});
        }
    });
}

/// Crisp category emblem tile (`size × size`) housing a real vector SVG [`IconId`].
#[allow(clippy::too_many_arguments)]
pub fn ui_emblem<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id_prefix: &'static str,
    index: u32,
    icon: IconId,
    tone: Tone,
    size: f32,
) {
    let t = ctx.theme;
    let pal = t.palette(tone);
    let icon_size = (size * 0.56).round().max(12.0);

    let mut tile = Declaration::new();
    tile.layout()
        .width(fixed!(size))
        .height(fixed!(size))
        .child_alignment(align_center())
        .end();
    style_surface(
        &mut tile,
        pal.bg_subtle,
        Some((pal.border, t.border_thin)),
        t.radius_sm,
    );

    clay.with(&tile, |clay| {
        ui_icon(clay, ctx, id_prefix, index, icon, icon_size, pal.text_bright);
    });
}

/// Configuration for [`ui_progress_bar`].
#[derive(Debug, Clone, Copy)]
pub struct ProgressBarConfig<'render> {
    pub id: &'static str,
    pub label: Option<&'render str>,
    pub value_text: Option<&'render str>,
    pub ratio: f32,
    pub tone: Tone,
    pub height: f32,
    pub meta: Option<ElementMeta>,
}

fn render_progress_header<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    cfg: &ProgressBarConfig<'render>,
) {
    if cfg.label.is_none() && cfg.value_text.is_none() {
        return;
    }
    let pal = t.palette(cfg.tone);
    let mut hdr_decl = Declaration::new();
    hdr_decl
        .layout()
        .width(grow!())
        .child_gap(t.space_sm)
        .direction(LayoutDirection::LeftToRight)
        .end();
    clay.with(&hdr_decl, |clay| {
        grow_box(clay, |clay| {
            if let Some(lbl) = cfg.label {
                text(clay, lbl, FONT_SANS_BOLD, t.font_xs, pal.text);
            }
        });
        if let Some(val) = cfg.value_text {
            text_nowrap(clay, val, FONT_MONO, t.font_xs, pal.text_bright);
        }
    });
}

fn render_progress_track<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    cfg: &ProgressBarConfig<'render>,
) {
    let pal = t.palette(cfg.tone);
    let clamped = cfg.ratio.clamp(0.0, 1.0);
    let radius = t.radius_pill;

    let mut track_decl = Declaration::new();
    track_decl.layout().width(grow!()).height(fixed!(cfg.height)).end();
    style_surface(&mut track_decl, t.bg_sunken, Some((t.border_subtle, t.border_thin)), radius);

    clay.with(&track_decl, |clay| {
        if clamped > 0.001 {
            let mut fill_decl = Declaration::new();
            fill_decl.layout().width(Sizing::Percent(clamped)).height(grow!()).end();
            style_surface(&mut fill_decl, pal.fill_hover, None, radius);
            clay.with(&fill_decl, |_| {});
        }
    });
}

/// Progress bar with optional header label + monospace value readout (`role="progressbar"`).
pub fn ui_progress_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &ProgressBarConfig<'render>,
) {
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);

    let mut wrap_decl = Declaration::new();
    wrap_decl
        .id(id)
        .layout()
        .width(grow!())
        .child_gap(t.space_2xs)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .background_color(t.hit_target);

    clay.with(&wrap_decl, |clay| {
        render_progress_header(clay, t, cfg);
        render_progress_track(clay, t, cfg);
    });
}

/// Critically-damped spring animated gauge state with an optional trailing ghost bar on drops.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimatedBarState {
    /// Smoothed primary fill ratio in `0.0..=1.0`.
    pub current: f32,
    /// Trailing ghost ratio in `0.0..=1.0` that lags behind decreases (e.g. HP/armor loss).
    pub trailing: f32,
    velocity: f32,
    trailing_velocity: f32,
    trail_hold: f32,
    initialized: bool,
}

impl Default for AnimatedBarState {
    fn default() -> Self {
        Self {
            current: 0.0,
            trailing: 0.0,
            velocity: 0.0,
            trailing_velocity: 0.0,
            trail_hold: 0.0,
            initialized: false,
        }
    }
}

impl AnimatedBarState {
    /// Creates an initialized bar snapped at `initial` (`0.0..=1.0`).
    pub fn new(initial: f32) -> Self {
        let clamped = initial.clamp(0.0, 1.0);
        Self {
            current: clamped,
            trailing: clamped,
            velocity: 0.0,
            trailing_velocity: 0.0,
            trail_hold: 0.0,
            initialized: true,
        }
    }

    /// Snaps both primary and trailing ratios immediately to `target`.
    pub fn snap(&mut self, target: f32) {
        let clamped = target.clamp(0.0, 1.0);
        self.current = clamped;
        self.trailing = clamped;
        self.velocity = 0.0;
        self.trailing_velocity = 0.0;
        self.trail_hold = 0.0;
        self.initialized = true;
    }

    /// Advances the bar smoothly toward `target` over `dt` seconds with critically-damped springs.
    /// First call on a `Default` bar snaps immediately so opening a screen never sweeps from 0.
    pub fn tick(&mut self, target: f32, dt: f32) {
        let target = target.clamp(0.0, 1.0);
        if !self.initialized {
            self.snap(target);
            return;
        }
        let dt = dt.max(0.0);
        if dt <= 0.0 {
            return;
        }

        // Detect a fresh drop to briefly hold the trailing ghost before draining.
        if target < self.current - 0.005
            && self.trail_hold <= 0.0
            && (self.trailing - self.current).abs() < 0.02
        {
            self.trail_hold = BAR_TRAIL_HOLD_SECS;
            self.trailing_velocity = 0.0;
        }

        step_critically_damped_spring(
            &mut self.current,
            &mut self.velocity,
            target,
            BAR_SPRING_OMEGA,
            dt,
        );
        self.current = self.current.clamp(0.0, 1.0);

        if self.trailing <= self.current {
            self.trailing = self.current;
            self.trailing_velocity = 0.0;
            self.trail_hold = 0.0;
        } else if self.trail_hold > 0.0 {
            self.trail_hold = (self.trail_hold - dt).max(0.0);
        } else {
            step_critically_damped_spring(
                &mut self.trailing,
                &mut self.trailing_velocity,
                self.current,
                BAR_TRAIL_SPRING_OMEGA,
                dt,
            );
            self.trailing = self.trailing.clamp(self.current, 1.0);
        }
    }
}

/// Configuration for [`ui_animated_bar`] (track-only smooth gauge with optional trailing ghost).
#[derive(Debug, Clone, Copy)]
pub struct AnimatedBarConfig {
    pub state: AnimatedBarState,
    pub tone: Tone,
    pub trail_tone: Option<Tone>,
    pub height: f32,
}

/// Sleek pill-rounded animated gauge track with optional trailing ghost delta segment.
pub fn ui_animated_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    cfg: &AnimatedBarConfig,
) {
    let t = ctx.theme;
    let cur = cfg.state.current.clamp(0.0, 1.0);
    let trail = cfg.state.trailing.clamp(cur, 1.0);
    let ghost_delta = if cfg.trail_tone.is_some() {
        (trail - cur).max(0.0)
    } else {
        0.0
    };
    let radius = cfg.height * 0.5;
    let main_fill = t.palette(cfg.tone).fill;

    // Smoothly blend right-side pill cap and ghost opacity so there is zero corner pop at end.
    let ghost_presence = (ghost_delta / BAR_GHOST_FADE_SPAN).clamp(0.0, 1.0);
    let right_cap_r = radius * (1.0 - ghost_presence);

    let mut track = Declaration::new();
    track
        .layout()
        .width(grow!())
        .height(fixed!(cfg.height))
        .direction(LayoutDirection::LeftToRight)
        .end()
        .corner_radius()
        .all(radius)
        .end()
        .background_color(t.bg_elevated);

    clay.with(&track, |clay| {
        if cur > BAR_VISIBLE_EPSILON {
            let mut fill = Declaration::new();
            fill.layout()
                .width(Sizing::Percent(cur))
                .height(grow!())
                .end()
                .corner_radius()
                .top_left(radius)
                .bottom_left(radius)
                .top_right(right_cap_r)
                .bottom_right(right_cap_r)
                .end()
                .background_color(main_fill);
            clay.with(&fill, |_| {});
        }

        if ghost_delta > BAR_VISIBLE_EPSILON
            && let Some(ghost_tone) = cfg.trail_tone
        {
            let base = t.palette(ghost_tone).fill_hover;
            let faded = Color::rgba(base.r, base.g, base.b, base.a * ghost_presence);
            let mut ghost = Declaration::new();
            ghost
                .layout()
                .width(Sizing::Percent(ghost_delta))
                .height(grow!())
                .end()
                .background_color(faded);
            if cur > BAR_VISIBLE_EPSILON {
                ghost
                    .corner_radius()
                    .top_right(radius)
                    .bottom_right(radius)
                    .end();
            } else {
                ghost.corner_radius().all(radius).end();
            }
            clay.with(&ghost, |_| {});
        }
    });
}

/// Configuration for [`ui_animated_progress_bar`].
#[derive(Debug, Clone, Copy)]
pub struct AnimatedProgressBarConfig<'render> {
    pub id: &'static str,
    pub label: Option<&'render str>,
    pub value_text: Option<&'render str>,
    pub state: AnimatedBarState,
    pub tone: Tone,
    pub trail_tone: Option<Tone>,
    pub height: f32,
    pub meta: Option<ElementMeta>,
}

/// Labeled progress bar driven by [`AnimatedBarState`] with optional trailing ghost segment.
pub fn ui_animated_progress_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &AnimatedProgressBarConfig<'render>,
) {
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);

    let header_cfg = ProgressBarConfig {
        id: cfg.id,
        label: cfg.label,
        value_text: cfg.value_text,
        ratio: cfg.state.current,
        tone: cfg.tone,
        height: cfg.height,
        meta: None,
    };

    let mut wrap_decl = Declaration::new();
    wrap_decl
        .id(id)
        .layout()
        .width(grow!())
        .child_gap(t.space_2xs)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .background_color(t.hit_target);

    clay.with(&wrap_decl, |clay| {
        render_progress_header(clay, t, &header_cfg);
        ui_animated_bar(
            clay,
            ctx,
            &AnimatedBarConfig {
                state: cfg.state,
                tone: cfg.tone,
                trail_tone: cfg.trail_tone,
                height: cfg.height,
            },
        );
    });
}

/// One independent animated chamber inside [`ui_dual_animated_bar`].
#[derive(Debug, Clone, Copy)]
pub struct DualBarChamber {
    pub state: AnimatedBarState,
    pub share: f32,
    pub tone: Tone,
    pub trail_tone: Option<Tone>,
    pub meta: Option<ElementMeta>,
}

/// Configuration for [`ui_dual_animated_bar`], a unified two-chamber tactical HUD gauge
/// (e.g. Health + Armor) where each chamber animates and trails damage independently.
#[derive(Debug, Clone, Copy)]
pub struct DualAnimatedBarConfig {
    pub id: &'static str,
    pub primary: DualBarChamber,
    pub secondary: Option<DualBarChamber>,
    pub height: f32,
    pub meta: Option<ElementMeta>,
}

fn render_dual_chamber<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: clay_layout::id::Id,
    chamber: &DualBarChamber,
    width: Sizing,
    left_r: f32,
    right_r: f32,
) {
    const TOP_SHEEN_H: f32 = 3.0;
    const LEADING_TIP_W: f32 = 2.0;
    const TOP_SHEEN_ALPHA: f32 = 52.0;

    let t = ctx.theme;
    let pal = t.palette(chamber.tone);
    ctx.register_meta(id, chamber.meta);

    let cur = chamber.state.current.clamp(0.0, 1.0);
    let trail = chamber.state.trailing.clamp(cur, 1.0);
    let ghost_delta = if chamber.trail_tone.is_some() {
        (trail - cur).max(0.0)
    } else {
        0.0
    };
    let ghost_presence = (ghost_delta / BAR_GHOST_FADE_SPAN).clamp(0.0, 1.0);
    let fill_right_r = if cur >= 0.99 && ghost_delta <= BAR_VISIBLE_EPSILON {
        right_r
    } else {
        0.0
    };

    let mut well = Declaration::new();
    well.id(id)
        .layout()
        .width(width)
        .height(grow!())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .corner_radius()
        .top_left(left_r)
        .bottom_left(left_r)
        .top_right(right_r)
        .bottom_right(right_r)
        .end()
        .background_color(pal.bg_subtle);

    clay.with(&well, |clay| {
        if cur > BAR_VISIBLE_EPSILON {
            let mut fill = Declaration::new();
            fill.layout()
                .width(Sizing::Percent(cur))
                .height(grow!())
                .direction(LayoutDirection::LeftToRight)
                .end()
                .corner_radius()
                .top_left(left_r)
                .bottom_left(left_r)
                .top_right(fill_right_r)
                .bottom_right(fill_right_r)
                .end()
                .background_color(pal.fill_hover);

            clay.with(&fill, |clay| {
                // Top specular sheen along the active energy bar
                let mut sheen_col = Declaration::new();
                sheen_col
                    .layout()
                    .width(grow!())
                    .height(grow!())
                    .direction(LayoutDirection::TopToBottom)
                    .end();
                clay.with(&sheen_col, |clay| {
                    let mut sheen = Declaration::new();
                    sheen
                        .layout()
                        .width(grow!())
                        .height(fixed!(TOP_SHEEN_H))
                        .end()
                        .corner_radius()
                        .top_left(left_r)
                        .top_right(fill_right_r)
                        .end()
                        .background_color(Color::rgba(255.0, 255.0, 255.0, TOP_SHEEN_ALPHA));
                    clay.with(&sheen, |_| {});
                });

                // Crisp bright leading edge when partially filled
                if cur > 0.03 && cur < 0.99 {
                    let mut tip = Declaration::new();
                    tip.layout()
                        .width(fixed!(LEADING_TIP_W))
                        .height(grow!())
                        .end()
                        .background_color(pal.text_bright);
                    clay.with(&tip, |_| {});
                }
            });
        }

        if ghost_delta > BAR_VISIBLE_EPSILON
            && let Some(ghost_tone) = chamber.trail_tone
        {
            let base = t.palette(ghost_tone).fill_hover;
            let faded = Color::rgba(base.r, base.g, base.b, base.a * ghost_presence);
            let ghost_left_r = if cur > BAR_VISIBLE_EPSILON { 0.0 } else { left_r };
            let ghost_right_r = if cur + ghost_delta >= 0.99 { right_r } else { 0.0 };
            let mut ghost = Declaration::new();
            ghost
                .layout()
                .width(Sizing::Percent(ghost_delta))
                .height(grow!())
                .end()
                .corner_radius()
                .top_left(ghost_left_r)
                .bottom_left(ghost_left_r)
                .top_right(ghost_right_r)
                .bottom_right(ghost_right_r)
                .end()
                .background_color(faded);
            clay.with(&ghost, |_| {});
        }
    });
}

/// Unified two-chamber animated HUD gauge (e.g. Health + Armor) inside a recessed metallic bezel.
pub fn ui_dual_animated_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &DualAnimatedBarConfig,
) {
    const SEAM_CORNER_R: f32 = 2.0;

    let t = ctx.theme;
    let outer_id = clay.id(cfg.id);
    ctx.register_meta(outer_id, cfg.meta);

    let pad = t.space_3xs;
    let outer_h = cfg.height + f32::from(pad) * 2.0 + f32::from(t.border_thin) * 2.0;
    let inner_r = (t.radius_sm - f32::from(pad)).max(2.0);
    let has_secondary = cfg.secondary.is_some();

    let mut frame = Declaration::new();
    frame
        .id(outer_id)
        .layout()
        .width(grow!())
        .height(fixed!(outer_h))
        .padding(Padding::all(pad))
        .child_gap(t.space_3xs)
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(
        &mut frame,
        t.bg_canvas,
        Some((t.border_input, t.border_thin)),
        t.radius_sm,
    );

    clay.with(&frame, |clay| {
        let primary_w = if has_secondary {
            Sizing::Percent(cfg.primary.share.clamp(0.05, 0.95))
        } else {
            grow!()
        };
        let primary_right_r = if has_secondary { SEAM_CORNER_R } else { inner_r };
        render_dual_chamber(
            clay,
            ctx,
            clay.id_index(cfg.id, 1),
            &cfg.primary,
            primary_w,
            inner_r,
            primary_right_r,
        );

        if let Some(sec) = &cfg.secondary {
            render_dual_chamber(
                clay,
                ctx,
                clay.id_index(cfg.id, 2),
                sec,
                grow!(),
                SEAM_CORNER_R,
                inner_r,
            );
        }
    });
}

/// Segment inside [`ui_segmented_bar`].
#[derive(Debug, Clone, Copy)]
pub struct BarSegment {
    pub ratio: f32,
    pub tone: Tone,
}

/// Multi-segment capacity bar displaying proportional tone slices.
pub fn ui_segmented_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: &'static str,
    segments: &[BarSegment],
    height: f32,
    meta: Option<ElementMeta>,
) {
    let t = ctx.theme;
    let elem_id = clay.id(id);
    ctx.register_meta(elem_id, meta);

    let mut track_decl = Declaration::new();
    track_decl
        .id(elem_id)
        .layout()
        .width(grow!())
        .height(fixed!(height))
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(&mut track_decl, t.bg_sunken, Some((t.border_subtle, t.border_thin)), t.radius_pill);

    clay.with(&track_decl, |clay| {
        let mut remaining = 1.0_f32;
        for (i, seg) in segments.iter().enumerate() {
            let pct = seg.ratio.clamp(0.0, remaining);
            remaining = (remaining - pct).max(0.0);
            if pct <= 0.001 {
                continue;
            }
            let mut seg_decl = Declaration::new();
            seg_decl
                .id(clay.id_index(id, i as u32 + 1))
                .layout()
                .width(Sizing::Percent(pct))
                .height(grow!())
                .end()
                .background_color(t.palette(seg.tone).fill_hover);
            clay.with(&seg_decl, |_| {});
        }
    });
}

/// Configuration for [`ui_alert`].
#[derive(Debug, Clone, Copy)]
pub struct AlertConfig<'render> {
    pub id: &'static str,
    pub title: &'render str,
    pub message: Option<&'render str>,
    pub tone: Tone,
    pub dismissible: bool,
    pub dismiss_meta: Option<ElementMeta>,
    pub meta: Option<ElementMeta>,
}

/// Semantic banner callout (`role="alert"`). Returns `true` if dismissed.
pub fn ui_alert<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &AlertConfig<'render>,
) -> bool {
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);
    let pal = t.palette(cfg.tone);
    let mut dismissed = false;

    let mut decl = Declaration::new();
    decl.id(id)
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
        .child_gap(t.space_sm)
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(&mut decl, pal.bg_subtle, Some((pal.border, t.border_thin)), t.radius_sm);

    clay.with(&decl, |clay| {
        let mut text_col = Declaration::new();
        text_col
            .layout()
            .width(grow!())
            .child_gap(t.space_2xs)
            .direction(LayoutDirection::TopToBottom)
            .end();

        clay.with(&text_col, |clay| {
            text(clay, cfg.title, FONT_SANS_BOLD, t.font_sm, pal.text_bright);
            if let Some(msg) = cfg.message {
                text(clay, msg, FONT_SANS, t.font_xs, pal.text);
            }
        });

        if cfg.dismissible {
            let btn_cfg = ButtonConfig::new(cfg.dismiss_meta.map_or("alert-dismiss", |m| m.test_id), "×")
                .with_style(ButtonStyle::Ghost)
                .with_size(ButtonSize::Sm)
                .with_meta(cfg.dismiss_meta);
            if ui_button(clay, ctx, &btn_cfg) {
                dismissed = true;
            }
        }
    });

    dismissed
}

/// Configuration for [`ui_empty_state`].
#[derive(Debug, Clone, Copy)]
pub struct EmptyStateConfig<'render> {
    pub id: &'static str,
    pub title: &'render str,
    pub description: &'render str,
    pub action_label: Option<&'render str>,
    pub action_tone: Tone,
    pub action_meta: Option<ElementMeta>,
    pub meta: Option<ElementMeta>,
}

/// Centered empty-state card with optional CTA button. Returns `true` if CTA clicked.
pub fn ui_empty_state<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &EmptyStateConfig<'render>,
) -> bool {
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);
    let mut clicked = false;

    let mut decl = Declaration::new();
    decl.id(id)
        .layout()
        .width(grow!())
        .padding(Padding::all(t.space_xl))
        .child_gap(t.space_sm)
        .child_alignment(align_center())
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(&mut decl, t.bg_sunken, Some((t.border_subtle, t.border_thin)), t.radius_md);

    clay.with(&decl, |clay| {
        text(clay, cfg.title, FONT_SANS_BOLD, t.font_md, t.text_secondary);
        text(clay, cfg.description, FONT_SANS, t.font_xs, t.text_muted);
        if let Some(action_lbl) = cfg.action_label {
            let btn_cfg = ButtonConfig::new(cfg.action_meta.map_or("empty-cta", |m| m.test_id), action_lbl)
                .with_style(ButtonStyle::Solid(cfg.action_tone))
                .with_size(ButtonSize::Sm)
                .with_meta(cfg.action_meta);
            if ui_button(clay, ctx, &btn_cfg) {
                clicked = true;
            }
        }
    });

    clicked
}

/// Column definition for [`ui_table`].
#[derive(Debug, Clone, Copy)]
pub struct TableColumn<'render> {
    pub header: &'render str,
    pub width: Sizing,
    pub align_right: bool,
}

/// Cell descriptor inside [`TableRow`].
#[derive(Debug, Clone, Copy)]
pub struct TableCell<'render> {
    pub text: &'render str,
    pub tone: Option<Tone>,
    pub badge: bool,
    pub mono: bool,
}

impl<'render> TableCell<'render> {
    pub const fn text(text: &'render str) -> Self {
        Self {
            text,
            tone: None,
            badge: false,
            mono: false,
        }
    }

    pub const fn mono(text: &'render str, tone: Option<Tone>) -> Self {
        Self {
            text,
            tone,
            badge: false,
            mono: true,
        }
    }

    pub const fn badge(text: &'render str, tone: Tone) -> Self {
        Self {
            text,
            tone: Some(tone),
            badge: true,
            mono: true,
        }
    }
}

/// Data row inside [`ui_table`].
#[derive(Debug, Clone, Copy)]
pub struct TableRow<'cfg, 'render> {
    pub cells: &'cfg [TableCell<'render>],
    pub highlight_tone: Option<Tone>,
    pub meta: Option<ElementMeta>,
}

/// Configuration for [`ui_table`].
#[derive(Debug, Clone, Copy)]
pub struct TableConfig<'cfg, 'render> {
    pub id: &'static str,
    pub columns: &'cfg [TableColumn<'render>],
    pub rows: &'cfg [TableRow<'cfg, 'render>],
    pub selected_row: Option<usize>,
    pub clickable: bool,
    pub meta: Option<ElementMeta>,
}

fn table_cell_decl(col: &TableColumn<'_>) -> Declaration<'static, (), ()> {
    let align_x = if col.align_right {
        LayoutAlignmentX::Right
    } else {
        LayoutAlignmentX::Left
    };
    let mut cell_decl = Declaration::new();
    cell_decl
        .layout()
        .width(col.width)
        .child_alignment(Alignment::new(align_x, LayoutAlignmentY::Center))
        .end();
    cell_decl
}

fn render_table_header<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    columns: &[TableColumn<'render>],
) {
    let mut hdr_decl = Declaration::new();
    hdr_decl
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_sm, t.space_sm, t.space_xs, t.space_xs))
        .child_gap(t.space_sm)
        .direction(LayoutDirection::LeftToRight)
        .end()
        .border()
        .color(t.border_strong)
        .bottom(t.border_thin)
        .end()
        .background_color(t.bg_panel);

    clay.with(&hdr_decl, |clay| {
        for col in columns {
            let cell_decl = table_cell_decl(col);
            clay.with(&cell_decl, |clay| {
                text(clay, col.header, FONT_SANS_BOLD, t.font_2xs, t.text_muted);
            });
        }
    });
}

fn render_table_cell<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    cell: &TableCell<'render>,
) {
    if cell.badge {
        render_badge_pill(
            clay,
            t,
            &BadgePillSpec {
                id: None,
                text: cell.text,
                tone: cell.tone.unwrap_or(Tone::Neutral),
                font_id: if cell.mono { FONT_MONO } else { FONT_SANS_BOLD },
                font_size: t.font_2xs,
                pad_x: t.space_xs,
                pad_y: t.space_3xs,
                radius: t.radius_xs,
                bright_text: true,
                nowrap: true,
            },
        );
    } else {
        let color = cell.tone.map_or(t.text_primary, |tn| t.palette(tn).text);
        text(
            clay,
            cell.text,
            if cell.mono { FONT_MONO } else { FONT_SANS },
            t.font_xs,
            color,
        );
    }
}

fn render_table_row<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &TableConfig<'_, 'render>,
    row_idx: usize,
    row: &TableRow<'_, 'render>,
    interactive: bool,
) -> bool {
    let t = ctx.theme;
    let row_id = clay.id_index(cfg.id, row_idx as u32 + 1);
    ctx.register_meta(row_id, row.meta);
    let is_selected = cfg.selected_row == Some(row_idx);
    let hovered = interactive && clay.pointer_over(row_id);

    let row_bg = if is_selected {
        t.palette(Tone::Primary).bg_subtle
    } else if hovered {
        t.row_hover
    } else if let Some(ht) = row.highlight_tone {
        t.palette(ht).bg_subtle
    } else if row_idx % 2 == 1 {
        t.row_stripe
    } else {
        t.hit_target
    };

    let mut row_decl = Declaration::new();
    row_decl
        .id(row_id)
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_sm, t.space_sm, t.space_xs, t.space_xs))
        .child_gap(t.space_sm)
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .border()
        .color(t.border_subtle)
        .bottom(t.border_thin)
        .end()
        .background_color(row_bg);

    let mut clicked = false;
    clay.with(&row_decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        for (col_idx, col) in cfg.columns.iter().enumerate() {
            let cell_decl = table_cell_decl(col);
            clay.with(&cell_decl, |clay| {
                if let Some(cell) = row.cells.get(col_idx) {
                    render_table_cell(clay, t, cell);
                }
            });
        }
    });
    clicked
}

/// Data table with header row, optional tone highlights, and row selection.
/// Returns `Some(row_index)` when a row is clicked.
pub fn ui_table<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &TableConfig<'_, 'render>,
) -> Option<usize> {
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);
    let interactive = cfg.clickable && ctx.can_interact(false);
    let mut clicked_row = None;

    let mut table_decl = Declaration::new();
    table_decl
        .id(id)
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(&mut table_decl, t.bg_sunken, Some((t.border_subtle, t.border_thin)), t.radius_sm);

    clay.with(&table_decl, |clay| {
        render_table_header(clay, t, cfg.columns);
        for (row_idx, row) in cfg.rows.iter().enumerate() {
            if render_table_row(clay, ctx, cfg, row_idx, row, interactive) {
                clicked_row = Some(row_idx);
            }
        }
    });

    clicked_row
}
