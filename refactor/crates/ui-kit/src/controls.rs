use clay_layout::{
    ClayLayoutScope, Color, Declaration, fixed, grow,
    id::Id,
    layout::{LayoutDirection, Padding, Sizing},
};

use crate::{
    context::{ElementMeta, InputState, UiContext},
    icons::{IconId, ui_icon},
    primitives::{
        ANIM_SNAP_EPSILON, align_center, align_left_center, step_critically_damped_spring,
        style_surface, text, text_nowrap,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Theme, Tone},
};

const TOGGLE_ANIM_SPEED: f32 = 14.0;
const SLIDER_SPRING_OMEGA: f32 = 22.0;
const SLIDER_DRAG_OMEGA: f32 = 45.0;

/// Visual variant for [`ui_button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Solid(Tone),
    Subtle(Tone),
    Outline(Tone),
    Ghost,
}

/// Size preset for [`ui_button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    Md,
    Lg,
}

/// Configuration for [`ui_button`].
#[derive(Debug, Clone, Copy)]
pub struct ButtonConfig<'render> {
    pub id: &'static str,
    pub label: &'render str,
    pub style: ButtonStyle,
    pub size: ButtonSize,
    pub height: Option<f32>,
    pub disabled: bool,
    pub fill_width: bool,
    pub bypass_readonly: bool,
    pub meta: Option<ElementMeta>,
}

impl<'render> ButtonConfig<'render> {
    pub fn new(id: &'static str, label: &'render str) -> Self {
        Self {
            id,
            label,
            style: ButtonStyle::Solid(Tone::Primary),
            size: ButtonSize::Md,
            height: None,
            disabled: false,
            fill_width: false,
            bypass_readonly: false,
            meta: None,
        }
    }

    pub const fn with_style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    pub const fn with_size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub const fn with_height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn with_fill_width(mut self, fill_width: bool) -> Self {
        self.fill_width = fill_width;
        self
    }

    pub const fn with_bypass_readonly(mut self, bypass_readonly: bool) -> Self {
        self.bypass_readonly = bypass_readonly;
        self
    }

    pub const fn with_meta(mut self, meta: Option<ElementMeta>) -> Self {
        self.meta = meta;
        self
    }

    /// Attaches `ElementMeta::new(self.id, "button")`.
    pub const fn with_test_id(mut self) -> Self {
        self.meta = Some(ElementMeta::new(self.id, "button"));
        self
    }
}

fn resolve_button_colors(
    t: &Theme,
    style: ButtonStyle,
    interactive: bool,
    hovered: bool,
) -> (Color, Option<Color>, Color) {
    if !interactive {
        return (t.bg_sunken, Some(t.border_subtle), t.text_disabled);
    }
    match style {
        ButtonStyle::Solid(tone) => {
            let pal = t.palette(tone);
            (
                if hovered { pal.fill_hover } else { pal.fill },
                Some(pal.border),
                t.white,
            )
        }
        ButtonStyle::Subtle(tone) => {
            let pal = t.palette(tone);
            (
                if hovered { pal.fill } else { pal.bg_subtle },
                Some(pal.border),
                if hovered { t.white } else { pal.text },
            )
        }
        ButtonStyle::Outline(tone) => {
            let pal = t.palette(tone);
            (
                if hovered { pal.bg_subtle } else { t.bg_panel },
                Some(if hovered { pal.text } else { pal.border }),
                if hovered { pal.text_bright } else { pal.text },
            )
        }
        ButtonStyle::Ghost => (
            if hovered { t.bg_elevated } else { t.hit_target },
            None,
            if hovered { t.text_primary } else { t.text_secondary },
        ),
    }
}

/// Interactive button with hover, disabled, and read-only support. Returns `true` when clicked.
pub fn ui_button<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &ButtonConfig<'render>,
) -> bool {
    let id = clay.id(cfg.id);
    render_button_with_id(clay, ctx, id, cfg)
}

/// Loop-safe variant of [`ui_button`] using `clay.id_index(cfg.id, index)`.
pub fn ui_button_indexed<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    index: u32,
    cfg: &ButtonConfig<'render>,
) -> bool {
    let id = clay.id_index(cfg.id, index);
    render_button_with_id(clay, ctx, id, cfg)
}

fn render_button_with_id<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: Id,
    cfg: &ButtonConfig<'render>,
) -> bool {
    let t = ctx.theme;
    ctx.register_meta(id, cfg.meta);

    let interactive = ctx.is_interactive(cfg.disabled, cfg.bypass_readonly);
    let hovered = interactive && clay.pointer_over(id);

    let (pad_x, pad_y, font_size) = match cfg.size {
        ButtonSize::Sm => (t.btn_pad_sm_x, t.btn_pad_sm_y, t.font_xs),
        ButtonSize::Md => (t.btn_pad_md_x, t.btn_pad_md_y, t.font_sm),
        ButtonSize::Lg => (t.btn_pad_lg_x, t.btn_pad_lg_y, t.font_md),
    };
    let (bg, border_color, text_color) = resolve_button_colors(t, cfg.style, interactive, hovered);

    let mut decl = Declaration::new();
    let pad_y_eff = if cfg.height.is_some() { 0 } else { pad_y };
    decl.id(id)
        .layout()
        .width(if cfg.fill_width { grow!() } else { Sizing::Fit(0.0, f32::MAX) })
        .height(cfg.height.map_or(Sizing::Fit(0.0, f32::MAX), |h| fixed!(h)))
        .padding(Padding::new(pad_x, pad_x, pad_y_eff, pad_y_eff))
        .child_alignment(align_center())
        .end();
    style_surface(
        &mut decl,
        bg,
        border_color.map(|c| (c, t.border_thin)),
        t.radius_sm,
    );

    let mut clicked = false;
    clay.with(&decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        text(clay, cfg.label, FONT_SANS_BOLD, font_size, text_color);
    });
    clicked
}

/// Configuration for [`ui_inline_action`]: a compact, loop-safe inline action button for list rows.
#[derive(Debug, Clone, Copy)]
pub struct InlineActionConfig<'render> {
    pub id_prefix: &'static str,
    pub index: u32,
    pub icon: Option<IconId>,
    pub label: &'render str,
    pub style: ButtonStyle,
    pub disabled: bool,
    pub bypass_readonly: bool,
    pub meta: Option<ElementMeta>,
}

/// Compact, loop-safe (`clay.id_index`) inline action button designed for item strips & toolbars.
/// Returns `true` when clicked.
pub fn ui_inline_action<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &InlineActionConfig<'render>,
) -> bool {
    const INLINE_ICON_SIZE: f32 = 13.0;
    let t = ctx.theme;
    let id = clay.id_index(cfg.id_prefix, cfg.index);
    ctx.register_meta(id, cfg.meta);

    let interactive = ctx.can_interact(!cfg.disabled && (cfg.bypass_readonly || !ctx.read_only));
    let hovered = interactive && clay.pointer_over(id);
    let (bg, border, text_color) = resolve_button_colors(t, cfg.style, interactive, hovered);

    let mut decl = Declaration::new();
    decl.id(id)
        .layout()
        .height(fixed!(t.inline_action_h))
        .padding(Padding::new(
            t.inline_action_pad_x,
            t.inline_action_pad_x,
            0,
            0,
        ))
        .child_gap(t.space_2xs)
        .child_alignment(align_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(
        &mut decl,
        bg,
        border.map(|c| (c, t.border_thin)),
        t.radius_sm,
    );

    let mut clicked = false;
    clay.with(&decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        if let Some(icon) = cfg.icon {
            ui_icon(
                clay,
                ctx,
                cfg.id_prefix,
                cfg.index + 100_000,
                icon,
                INLINE_ICON_SIZE,
                text_color,
            );
        }
        if !cfg.label.is_empty() {
            crate::primitives::text_nowrap(clay, cfg.label, FONT_SANS_BOLD, t.font_2xs, text_color);
        }
    });
    clicked
}

/// Configuration for [`ui_checkbox`].
#[derive(Debug, Clone, Copy)]
pub struct CheckboxConfig<'render> {
    pub id: &'static str,
    pub label: &'render str,
    pub checked: bool,
    pub disabled: bool,
    pub tone: Tone,
    pub meta: Option<ElementMeta>,
}

fn checkbox_colors(
    t: &Theme,
    tone: Tone,
    interactive: bool,
    checked: bool,
    hovered: bool,
) -> (Color, Color) {
    let pal = t.palette(tone);
    let bg = if !interactive {
        t.bg_sunken
    } else if checked {
        if hovered { pal.fill_hover } else { pal.fill }
    } else if hovered {
        t.bg_elevated
    } else {
        t.bg_sunken
    };
    let border = if !interactive {
        t.border_subtle
    } else if checked || hovered {
        pal.border
    } else {
        t.border_strong
    };
    (bg, border)
}

fn render_checkbox_box<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    bg: Color,
    border: Color,
    checked: bool,
    interactive: bool,
) {
    let mut box_decl = Declaration::new();
    box_decl
        .layout()
        .width(fixed!(t.checkbox_size))
        .height(fixed!(t.checkbox_size))
        .padding(Padding::all(t.checkbox_inner_pad))
        .child_alignment(align_center())
        .end();
    style_surface(&mut box_decl, bg, Some((border, t.border_thin)), t.radius_xs);

    clay.with(&box_decl, |clay| {
        if checked {
            let mut inner_decl = Declaration::new();
            inner_decl.layout().width(grow!()).height(grow!()).end();
            style_surface(
                &mut inner_decl,
                if interactive { t.white } else { t.text_disabled },
                None,
                t.radius_xs * 0.5,
            );
            clay.with(&inner_decl, |_| {});
        }
    });
}

/// Checkbox row with custom box indicator and label. Returns `true` when clicked.
pub fn ui_checkbox<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &CheckboxConfig<'render>,
) -> bool {
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);

    let interactive = ctx.is_interactive(cfg.disabled, false);
    let hovered = interactive && clay.pointer_over(id);
    let (box_bg, box_border) = checkbox_colors(t, cfg.tone, interactive, cfg.checked, hovered);

    let mut row_decl = Declaration::new();
    row_decl
        .id(id)
        .layout()
        .child_gap(t.space_sm)
        .padding(Padding::new(0, t.space_xs, t.space_2xs, t.space_2xs))
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .background_color(t.hit_target);

    let mut toggled = false;
    clay.with(&row_decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            toggled = true;
        }
        render_checkbox_box(clay, t, box_bg, box_border, cfg.checked, interactive);
        text(
            clay,
            cfg.label,
            FONT_SANS,
            t.font_sm,
            if interactive { t.text_primary } else { t.text_disabled },
        );
    });

    toggled
}

/// Persistent switch state including animated knob progress (`0.0..=1.0`).
#[derive(Debug, Clone, Copy)]
pub struct ToggleState {
    pub on: bool,
    pub anim: f32,
}

impl ToggleState {
    pub const fn new(on: bool) -> Self {
        Self {
            on,
            anim: if on { 1.0 } else { 0.0 },
        }
    }

    pub fn tick(&mut self, dt: f32) {
        let target = if self.on { 1.0 } else { 0.0 };
        let step = (dt * TOGGLE_ANIM_SPEED).min(1.0);
        self.anim += (target - self.anim) * step;
        if (self.anim - target).abs() < ANIM_SNAP_EPSILON {
            self.anim = target;
        }
    }
}

/// Configuration for [`ui_toggle`].
#[derive(Debug, Clone, Copy)]
pub struct ToggleConfig<'render> {
    pub id: &'static str,
    pub label: Option<&'render str>,
    pub disabled: bool,
    pub bypass_readonly: bool,
    pub tone: Tone,
    pub meta: Option<ElementMeta>,
}

fn toggle_colors(
    t: &Theme,
    tone: Tone,
    interactive: bool,
    on: bool,
    hovered: bool,
) -> (Color, Color) {
    let pal = t.palette(tone);
    let bg = if !interactive {
        t.bg_sunken
    } else if on {
        if hovered { pal.fill_hover } else { pal.fill }
    } else if hovered {
        t.border_strong
    } else {
        t.bg_elevated
    };
    let border = if !interactive {
        t.border_subtle
    } else if on {
        pal.border
    } else {
        t.border_strong
    };
    (bg, border)
}

fn render_toggle_track<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    bg: Color,
    border: Color,
    anim: f32,
    interactive: bool,
) {
    let knob_travel = (t.toggle_w - t.toggle_knob - f32::from(t.toggle_pad) * 2.0).max(0.0);
    let left_spacer = knob_travel * anim.clamp(0.0, 1.0);

    let mut track_decl = Declaration::new();
    track_decl
        .layout()
        .width(fixed!(t.toggle_w))
        .height(fixed!(t.toggle_h))
        .padding(Padding::all(t.toggle_pad))
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(&mut track_decl, bg, Some((border, t.border_thin)), t.radius_pill);

    clay.with(&track_decl, |clay| {
        if left_spacer > 0.5 {
            let mut spacer = Declaration::new();
            spacer
                .layout()
                .width(fixed!(left_spacer))
                .height(fixed!(t.toggle_knob))
                .end();
            clay.with(&spacer, |_| {});
        }
        let mut knob_decl = Declaration::new();
        knob_decl
            .layout()
            .width(fixed!(t.toggle_knob))
            .height(fixed!(t.toggle_knob))
            .end();
        style_surface(
            &mut knob_decl,
            if interactive { t.white } else { t.text_disabled },
            None,
            t.radius_pill,
        );
        clay.with(&knob_decl, |_| {});
    });
}

/// Pill switch toggle (`role="switch"`). Returns `true` when clicked.
pub fn ui_toggle<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &ToggleConfig<'render>,
    state: &mut ToggleState,
) -> bool {
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);

    let interactive = ctx.is_interactive(cfg.disabled, cfg.bypass_readonly);
    let hovered = interactive && clay.pointer_over(id);
    let (track_bg, track_border) = toggle_colors(t, cfg.tone, interactive, state.on, hovered);

    let mut row_decl = Declaration::new();
    row_decl
        .id(id)
        .layout()
        .child_gap(t.space_sm)
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .background_color(t.hit_target);

    let mut toggled = false;
    clay.with(&row_decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            toggled = true;
        }
        render_toggle_track(clay, t, track_bg, track_border, state.anim, interactive);
        if let Some(label) = cfg.label {
            text(
                clay,
                label,
                FONT_SANS,
                t.font_sm,
                if interactive { t.text_primary } else { t.text_disabled },
            );
        }
    });

    if toggled {
        state.on = !state.on;
    }
    toggled
}

/// Option descriptor shared by [`ui_radio_group`], [`ui_segmented_control`], and dropdowns.
#[derive(Debug, Clone, Copy)]
pub struct ChoiceOption<'render> {
    pub label: &'render str,
    pub meta: Option<ElementMeta>,
}

fn render_radio_option<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    opt_id: Id,
    opt: &ChoiceOption<'render>,
    is_sel: bool,
    interactive: bool,
) -> bool {
    let t = ctx.theme;
    let pal = t.palette(Tone::Primary);
    ctx.register_meta(opt_id, opt.meta);
    let hovered = interactive && clay.pointer_over(opt_id);

    let ring_border = if !interactive {
        t.border_subtle
    } else if is_sel || hovered {
        pal.border
    } else {
        t.border_strong
    };

    let mut row_decl = Declaration::new();
    row_decl
        .id(opt_id)
        .layout()
        .child_gap(t.space_sm)
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .background_color(t.hit_target);

    let mut clicked = false;
    clay.with(&row_decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }

        let mut circle_decl = Declaration::new();
        circle_decl
            .layout()
            .width(fixed!(t.radio_size))
            .height(fixed!(t.radio_size))
            .child_alignment(align_center())
            .end();
        style_surface(
            &mut circle_decl,
            t.bg_sunken,
            Some((ring_border, t.border_thick)),
            t.radius_pill,
        );

        clay.with(&circle_decl, |clay| {
            if is_sel {
                let mut dot_decl = Declaration::new();
                dot_decl
                    .layout()
                    .width(fixed!(t.radio_dot_size))
                    .height(fixed!(t.radio_dot_size))
                    .end();
                style_surface(
                    &mut dot_decl,
                    if interactive { pal.fill_hover } else { t.text_disabled },
                    None,
                    t.radius_pill,
                );
                clay.with(&dot_decl, |_| {});
            }
        });

        let fg = if !interactive {
            t.text_disabled
        } else if is_sel {
            t.text_primary
        } else {
            t.text_secondary
        };
        text(
            clay,
            opt.label,
            if is_sel { FONT_SANS_BOLD } else { FONT_SANS },
            t.font_sm,
            fg,
        );
    });
    clicked
}

/// Vertical or horizontal radio group returning `Some(index)` when an option is selected.
pub fn ui_radio_group<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    group_id: &'static str,
    options: &[ChoiceOption<'render>],
    selected: usize,
    disabled: bool,
) -> Option<usize> {
    let t = ctx.theme;
    let interactive = ctx.is_interactive(disabled, false);
    let mut picked = None;

    let mut group_decl = Declaration::new();
    group_decl
        .id(clay.id(group_id))
        .layout()
        .width(grow!())
        .child_gap(t.space_sm)
        .direction(LayoutDirection::TopToBottom)
        .end();

    clay.with(&group_decl, |clay| {
        for (i, opt) in options.iter().enumerate() {
            let opt_id = clay.id_index(group_id, i as u32 + 1);
            if render_radio_option(clay, ctx, opt_id, opt, selected == i, interactive) {
                picked = Some(i);
            }
        }
    });

    picked
}

fn render_segment_option<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    opt_id: Id,
    opt: &ChoiceOption<'render>,
    is_sel: bool,
    tone: Tone,
    interactive: bool,
) -> bool {
    let t = ctx.theme;
    let pal = t.palette(tone);
    ctx.register_meta(opt_id, opt.meta);
    let hovered = interactive && clay.pointer_over(opt_id);

    let (bg, border, fg) = if !interactive {
        (t.bg_sunken, None, t.text_disabled)
    } else if is_sel {
        (pal.bg_subtle, Some(pal.border), pal.text_bright)
    } else if hovered {
        (t.bg_elevated, Some(t.border_strong), t.text_primary)
    } else {
        (t.bg_panel, Some(t.border_subtle), t.text_muted)
    };

    let mut seg_decl = Declaration::new();
    seg_decl
        .id(opt_id)
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_sm, t.space_sm, t.space_xs, t.space_xs))
        .child_alignment(align_center())
        .end();
    style_surface(&mut seg_decl, bg, border.map(|c| (c, t.border_thin)), t.radius_xs);

    let mut clicked = false;
    clay.with(&seg_decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        text(clay, opt.label, FONT_SANS_BOLD, t.font_xs, fg);
    });
    clicked
}

/// Horizontal segmented toggle group for mutually exclusive mode choices.
pub fn ui_segmented_control<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    group_id: &'static str,
    options: &[ChoiceOption<'render>],
    selected: usize,
    tone: Tone,
    disabled: bool,
) -> Option<usize> {
    let t = ctx.theme;
    let interactive = ctx.is_interactive(disabled, false);
    let mut picked = None;

    let mut row_decl = Declaration::new();
    row_decl
        .id(clay.id(group_id))
        .layout()
        .width(grow!())
        .child_gap(t.space_xs)
        .padding(Padding::all(t.space_2xs))
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(&mut row_decl, t.bg_sunken, Some((t.border_subtle, t.border_thin)), t.radius_sm);

    clay.with(&row_decl, |clay| {
        for (i, opt) in options.iter().enumerate() {
            let opt_id = clay.id_index(group_id, i as u32 + 1);
            if render_segment_option(clay, ctx, opt_id, opt, selected == i, tone, interactive) {
                picked = Some(i);
            }
        }
    });

    picked
}

/// Configuration for [`ui_slider`].
#[derive(Debug, Clone, Copy)]
pub struct SliderConfig {
    pub track_id: &'static str,
    pub fill_id: &'static str,
    pub width: f32,
    pub height: f32,
    pub tone: Tone,
    pub disabled: bool,
    pub meta: Option<ElementMeta>,
}

/// Persistent value, spring-smoothed display position, and active drag flag for [`ui_slider`].
#[derive(Debug, Clone, Copy)]
pub struct SliderState {
    pub value: f32,
    pub display_value: f32,
    velocity: f32,
    pub dragging: bool,
}

impl SliderState {
    pub fn new(value: f32) -> Self {
        let clamped = value.clamp(0.0, 1.0);
        Self {
            value: clamped,
            display_value: clamped,
            velocity: 0.0,
            dragging: false,
        }
    }

    /// Immediately synchronizes `display_value` to `value` and zeroes spring velocity.
    pub fn snap(&mut self) {
        self.display_value = self.value.clamp(0.0, 1.0);
        self.velocity = 0.0;
    }

    /// Smoothly advances `display_value` toward `value` with a critically-damped spring.
    pub fn tick(&mut self, dt: f32) {
        let target = self.value.clamp(0.0, 1.0);
        let omega = if self.dragging {
            SLIDER_DRAG_OMEGA
        } else {
            SLIDER_SPRING_OMEGA
        };
        step_critically_damped_spring(&mut self.display_value, &mut self.velocity, target, omega, dt);
        self.display_value = self.display_value.clamp(0.0, 1.0);
    }
}

impl Default for SliderState {
    fn default() -> Self {
        Self::new(0.5)
    }
}

fn update_slider_value_from_pointer(
    clay: &ClayLayoutScope<'_, '_, (), ()>,
    track_id: Id,
    mouse_x: f32,
    inset: f32,
    knob_w: f32,
    state: &mut SliderState,
) {
    if let Some(bbox) = clay.bounding_box(track_id)
        && bbox.width > 0.0
    {
        let usable = (bbox.width - inset * 2.0 - knob_w).max(1.0);
        let origin = bbox.x + inset + knob_w * 0.5;
        state.value = ((mouse_x - origin) / usable).clamp(0.0, 1.0);
    }
}

/// Updates slider value while dragging across frames. Call before declaring `ui_slider`.
pub fn update_slider_drag(
    clay: &ClayLayoutScope<'_, '_, (), ()>,
    track_id_name: &'static str,
    state: &mut SliderState,
    input: InputState,
) {
    if !input.down {
        state.dragging = false;
        return;
    }
    if state.dragging {
        update_slider_value_from_pointer(
            clay,
            clay.id(track_id_name),
            input.mouse_x,
            0.0,
            0.0,
            state,
        );
    }
}

/// Horizontal range slider inside a recessed track with a filled bar and integrated draggable knob.
pub fn ui_slider<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &SliderConfig,
    state: &mut SliderState,
) {
    let t = ctx.theme;
    let interactive = ctx.is_interactive(cfg.disabled, false);
    if !interactive || !ctx.input.down {
        state.dragging = false;
    }

    let track_id = clay.id(cfg.track_id);
    let fill_id = clay.id(cfg.fill_id);
    let knob_id = clay.id_index(cfg.track_id, 1);
    ctx.register_meta(track_id, cfg.meta);

    let pad_x = t.space_2xs;
    let pad_y = t.space_3xs;
    let inset = f32::from(pad_x);
    let inner_w = (cfg.width - inset * 2.0).max(0.0);
    let knob_w = t.slider_knob_w.min(inner_w);
    let fill_h = (cfg.height - inset * 2.0).max(f32::from(pad_y));

    let hovered = interactive && clay.pointer_over(track_id);
    if hovered && ctx.input.pressed {
        state.dragging = true;
    }
    if interactive && state.dragging && ctx.input.down {
        update_slider_value_from_pointer(clay, track_id, ctx.input.mouse_x, inset, knob_w, state);
    }

    let track_radius = t.radius_pill;
    let fill_radius = t.radius_pill;
    let pal = t.palette(cfg.tone);
    let fill_color = if interactive { pal.fill_hover } else { t.text_disabled };
    let track_border = if !interactive {
        t.border_subtle
    } else if state.dragging || hovered {
        pal.border
    } else {
        t.border_strong
    };
    let knob_color = if !interactive {
        t.text_disabled
    } else if state.dragging {
        pal.text_bright
    } else {
        t.white
    };

    let mut track_decl = Declaration::new();
    track_decl
        .id(track_id)
        .layout()
        .width(fixed!(cfg.width))
        .height(fixed!(cfg.height))
        .padding(Padding::new(pad_x, pad_x, pad_y, pad_y))
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(
        &mut track_decl,
        t.bg_sunken,
        Some((track_border, t.border_thin)),
        track_radius,
    );

    let pct = state.display_value.clamp(0.0, 1.0);
    let travel = (inner_w - knob_w).max(0.0);
    let fill_w = travel * pct;

    clay.with(&track_decl, |clay| {
        if fill_w > 0.25 {
            let mut fill_decl = Declaration::new();
            fill_decl
                .id(fill_id)
                .layout()
                .width(fixed!(fill_w))
                .height(fixed!(fill_h))
                .end();
            style_surface(&mut fill_decl, fill_color, None, fill_radius);
            clay.with(&fill_decl, |_| {});
        }

        let mut knob_decl = Declaration::new();
        knob_decl
            .id(knob_id)
            .layout()
            .width(fixed!(knob_w))
            .height(grow!())
            .end();
        style_surface(&mut knob_decl, knob_color, None, fill_radius);
        clay.with(&knob_decl, |_| {});
    });
}

const BUDGET_FULL_LABEL_MIN_W: f32 = 128.0;
const BUDGET_SHORT_LABEL_MIN_W: f32 = 52.0;

/// Configuration for [`ui_budget_slider`]: a tall dual-segment range slider with poured/spent
/// and remaining labels baked directly inside the two halves of the slider bar.
#[derive(Debug, Clone, Copy)]
pub struct BudgetSliderConfig<'render> {
    pub track_id: &'static str,
    pub fill_id: &'static str,
    pub width: Sizing,
    pub spend_label: &'render str,
    pub spend_short: &'render str,
    pub keep_label: &'render str,
    pub keep_short: &'render str,
    pub spend_tone: Tone,
    pub keep_tone: Tone,
    pub disabled: bool,
    pub meta: Option<ElementMeta>,
}

/// Fancy dual-segment slider with poured/spent vs. remaining labels baked directly inside the bar.
pub fn ui_budget_slider<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &BudgetSliderConfig<'render>,
    state: &mut SliderState,
) {
    let t = ctx.theme;
    let interactive = ctx.is_interactive(cfg.disabled, false);
    if !interactive || !ctx.input.down {
        state.dragging = false;
    }

    let track_id = clay.id(cfg.track_id);
    let fill_id = clay.id(cfg.fill_id);
    let knob_id = clay.id_index(cfg.track_id, 1);
    let keep_id = clay.id_index(cfg.track_id, 2);
    ctx.register_meta(track_id, cfg.meta);

    let pad_x = t.space_2xs;
    let pad_y = t.space_2xs;
    let inset = f32::from(pad_x);
    let track_h = t.toolbar_control_h;
    let fallback_w = match cfg.width {
        Sizing::Fixed(w) => w,
        _ => 0.0,
    };
    let track_w = clay
        .bounding_box(track_id)
        .map_or(fallback_w, |b| b.width)
        .max(0.0);
    let inner_w = (track_w - inset * 2.0).max(0.0);
    let knob_w = t.slider_knob_w.min(inner_w.max(t.slider_knob_w));
    let fill_h = (track_h - f32::from(pad_y) * 2.0).max(f32::from(pad_y));

    let hovered = interactive && clay.pointer_over(track_id);
    if hovered && ctx.input.pressed {
        state.dragging = true;
    }
    if interactive && state.dragging && ctx.input.down {
        update_slider_value_from_pointer(clay, track_id, ctx.input.mouse_x, inset, knob_w, state);
    }

    let spend_pal = t.palette(cfg.spend_tone);
    let keep_pal = t.palette(cfg.keep_tone);
    let track_border = if !interactive {
        t.border_subtle
    } else if state.dragging || hovered {
        spend_pal.border
    } else {
        t.border_strong
    };
    let spend_fill = if !interactive {
        t.text_disabled
    } else if state.dragging || hovered {
        spend_pal.fill_hover
    } else {
        spend_pal.fill
    };
    let knob_color = if !interactive {
        t.text_disabled
    } else if state.dragging {
        spend_pal.text_bright
    } else {
        t.white
    };

    let pct = state.display_value.clamp(0.0, 1.0);
    // Floor both segment widths and use zero child_gap inside the track so
    // `2*inset + fill_w + knob_w + keep_w <= track_w` strictly holds at every pct
    // (including 0.0 and 1.0) and can never trigger a grow!() width feedback loop.
    let travel = (inner_w - knob_w).max(0.0);
    let fill_w = (travel * pct).floor();
    let keep_w = (travel - fill_w).floor().max(0.0);

    let mut track_decl = Declaration::new();
    track_decl
        .id(track_id)
        .layout()
        .width(cfg.width)
        .height(fixed!(track_h))
        .padding(Padding::new(pad_x, pad_x, pad_y, pad_y))
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(
        &mut track_decl,
        t.bg_sunken,
        Some((track_border, t.border_thin)),
        t.radius_md,
    );

    clay.with(&track_decl, |clay| {
        if fill_w > 0.25 {
            let mut fill_decl = Declaration::new();
            fill_decl
                .id(fill_id)
                .layout()
                .width(fixed!(fill_w))
                .height(fixed!(fill_h))
                .child_alignment(align_center())
                .end();
            style_surface(&mut fill_decl, spend_fill, None, t.radius_sm);
            clay.with(&fill_decl, |clay| {
                let label = if fill_w >= BUDGET_FULL_LABEL_MIN_W {
                    Some(cfg.spend_label)
                } else if fill_w >= BUDGET_SHORT_LABEL_MIN_W {
                    Some(cfg.spend_short)
                } else {
                    None
                };
                if let Some(txt) = label {
                    text_nowrap(clay, txt, FONT_SANS_BOLD, t.font_xs, t.white);
                }
            });
        }

        let mut knob_decl = Declaration::new();
        knob_decl
            .id(knob_id)
            .layout()
            .width(fixed!(knob_w))
            .height(grow!())
            .end();
        style_surface(&mut knob_decl, knob_color, None, t.radius_xs);
        clay.with(&knob_decl, |_| {});

        if keep_w > 0.25 {
            let mut keep_decl = Declaration::new();
            keep_decl
                .id(keep_id)
                .layout()
                .width(fixed!(keep_w))
                .height(fixed!(fill_h))
                .child_alignment(align_center())
                .end();
            style_surface(&mut keep_decl, keep_pal.bg_subtle, None, t.radius_sm);
            clay.with(&keep_decl, |clay| {
                let label = if keep_w >= BUDGET_FULL_LABEL_MIN_W {
                    Some(cfg.keep_label)
                } else if keep_w >= BUDGET_SHORT_LABEL_MIN_W {
                    Some(cfg.keep_short)
                } else {
                    None
                };
                if let Some(txt) = label {
                    text_nowrap(clay, txt, FONT_MONO, t.font_xs, keep_pal.text_bright);
                }
            });
        }
    });
}
