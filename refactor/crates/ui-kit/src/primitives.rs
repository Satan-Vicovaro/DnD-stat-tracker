use clay_layout::{
    ClayLayoutScope, Color, Declaration, fixed, grow,
    id::Id,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding},
    text::{TextConfig, TextElementConfigWrapMode},
};

use crate::{
    context::{ElementMeta, UiContext},
    theme::{FONT_SANS, FONT_SANS_BOLD, Theme, Tone},
};

pub(crate) const ANIM_SNAP_EPSILON: f32 = 0.0002;
pub(crate) const ANIM_VEL_EPSILON: f32 = 0.001;

/// Exact analytical critically-damped spring step (`zeta = 1`, zero overshoot from rest,
/// unconditionally stable for any `dt >= 0`, sub-pixel settling with no end snap).
pub(crate) fn step_critically_damped_spring(
    value: &mut f32,
    velocity: &mut f32,
    target: f32,
    omega: f32,
    dt: f32,
) {
    if dt <= 0.0 {
        return;
    }
    let x0 = *value - target;
    let v0 = *velocity;
    if x0.abs() < ANIM_SNAP_EPSILON && v0.abs() < ANIM_VEL_EPSILON {
        *value = target;
        *velocity = 0.0;
        return;
    }
    let e = (-omega * dt).exp();
    let coeff = v0 + omega * x0;
    let x1 = e * (x0 + coeff * dt);
    let v1 = e * (v0 - coeff * omega * dt);
    if x1.abs() < ANIM_SNAP_EPSILON && v1.abs() < ANIM_VEL_EPSILON {
        *value = target;
        *velocity = 0.0;
    } else {
        *value = target + x1;
        *velocity = v1;
    }
}

pub(crate) fn align_center() -> Alignment {
    Alignment::new(LayoutAlignmentX::Center, LayoutAlignmentY::Center)
}

pub(crate) fn align_left_center() -> Alignment {
    Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center)
}

pub(crate) fn align_right_center() -> Alignment {
    Alignment::new(LayoutAlignmentX::Right, LayoutAlignmentY::Center)
}

/// Applies rounded corners, background color, and optional all-sides border to a Clay declaration.
pub(crate) fn style_surface<'a, I: 'a, C: 'a>(
    decl: &mut Declaration<'a, I, C>,
    bg: Color,
    border: Option<(Color, u16)>,
    radius: f32,
) {
    decl.corner_radius().all(radius).end().background_color(bg);
    if let Some((color, width)) = border {
        decl.border().color(color).all_directions(width).end();
    }
}

/// Emits a wrapped Clay text node.
pub(crate) fn text<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    content: &'render str,
    font_id: u16,
    font_size: u16,
    color: Color,
) {
    clay.text(
        content,
        TextConfig::new()
            .font_id(font_id)
            .font_size(font_size)
            .color(color)
            .end(),
    );
}

/// Emits a single-line non-wrapping Clay text node.
pub(crate) fn text_nowrap<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    content: &'render str,
    font_id: u16,
    font_size: u16,
    color: Color,
) {
    clay.text(
        content,
        TextConfig::new()
            .font_id(font_id)
            .font_size(font_size)
            .color(color)
            .wrap_mode(TextElementConfigWrapMode::None)
            .end(),
    );
}

/// Flex-growing container (`width: grow!()`).
pub(crate) fn grow_box<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    let mut decl = Declaration::new();
    decl.layout().width(grow!()).end();
    clay.with(&decl, body);
}

/// Renders an untagged 1px horizontal divider bar.
pub(crate) fn render_divider_bar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
) {
    let mut decl = Declaration::new();
    decl.layout()
        .width(grow!())
        .height(fixed!(t.divider_h))
        .end()
        .background_color(t.border_subtle);
    clay.with(&decl, |_| {});
}

/// Renders a growing vertical title + optional subtitle stack used in accordion & modal headers.
pub(crate) fn render_title_subtitle<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    title: &'render str,
    title_size: u16,
    title_color: Color,
    subtitle: Option<&'render str>,
    sub_size: u16,
) {
    let mut title_col = Declaration::new();
    title_col
        .layout()
        .width(grow!())
        .child_gap(t.space_3xs)
        .direction(LayoutDirection::TopToBottom)
        .end();
    clay.with(&title_col, |clay| {
        text(clay, title, FONT_SANS_BOLD, title_size, title_color);
        if let Some(sub) = subtitle {
            text(clay, sub, FONT_SANS, sub_size, t.text_muted);
        }
    });
}

/// Configuration for [`render_badge_pill`].
pub(crate) struct BadgePillSpec<'render> {
    pub id: Option<Id>,
    pub text: &'render str,
    pub tone: Tone,
    pub font_id: u16,
    pub font_size: u16,
    pub pad_x: u16,
    pub pad_y: u16,
    pub radius: f32,
    pub bright_text: bool,
    pub nowrap: bool,
}

/// Shared semantic badge pill used across `ui_badge`, section headers, tables, and accordions.
pub(crate) fn render_badge_pill<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    spec: &BadgePillSpec<'render>,
) {
    let pal = t.palette(spec.tone);
    let mut decl = Declaration::new();
    if let Some(id) = spec.id {
        decl.id(id);
    }
    decl.layout()
        .padding(Padding::new(spec.pad_x, spec.pad_x, spec.pad_y, spec.pad_y))
        .child_alignment(align_center())
        .end();
    style_surface(&mut decl, pal.bg_subtle, Some((pal.border, t.border_thin)), spec.radius);

    let fg = if spec.bright_text { pal.text_bright } else { pal.text };
    clay.with(&decl, |clay| {
        if spec.nowrap {
            text_nowrap(clay, spec.text, spec.font_id, spec.font_size, fg);
        } else {
            text(clay, spec.text, spec.font_id, spec.font_size, fg);
        }
    });
}

/// Compact square `×` icon button (used by `ui_text_input` clear and `ui_toast_viewport` dismiss).
/// Uses `t.hit_target` when idle so Clay always emits a `RECTANGLE` command with `ElementMeta`.
pub(crate) fn render_icon_dismiss_btn<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: Id,
    meta: Option<ElementMeta>,
    radius: f32,
) -> bool {
    let t = ctx.theme;
    ctx.register_meta(id, meta);
    let hovered = clay.pointer_over(id);

    let mut decl = Declaration::new();
    decl.id(id)
        .layout()
        .width(fixed!(t.icon_btn_sm))
        .height(fixed!(t.icon_btn_sm))
        .child_alignment(align_center())
        .end();
    style_surface(
        &mut decl,
        if hovered { t.bg_elevated } else { t.hit_target },
        None,
        radius,
    );

    let mut clicked = false;
    clay.with(&decl, |clay| {
        if clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        text(
            clay,
            "×",
            FONT_SANS_BOLD,
            t.font_sm,
            if hovered { t.text_primary } else { t.text_muted },
        );
    });
    clicked
}
