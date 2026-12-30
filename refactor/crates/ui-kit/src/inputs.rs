use clay_layout::{
    ClayLayoutScope, Color, Declaration,
    elements::{FloatingAttachPointType, FloatingAttachToElement, PointerCaptureMode},
    fixed, grow,
    id::Id,
    layout::{LayoutDirection, Padding, Sizing},
    math::Vector2,
};

use crate::{
    context::{ElementMeta, OverlayKind, UiContext},
    controls::ChoiceOption,
    layout::{ScrollAreaConfig, ScrollRegionIds, ScrollState, render_scroll_region, ui_row_fit},
    primitives::{
        align_center, align_left_center, grow_box, render_icon_dismiss_btn, style_surface, text,
        text_nowrap,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, MetalTone, Theme, Tone},
};

const MAX_PASSWORD_MASK_CHARS: usize = 48;
const PASSWORD_MASK_BULLETS: &str = "••••••••••••••••••••••••••••••••••••••••••••••••";
const MIN_TEXTAREA_ROWS: u16 = 2;

const SELECT_MENU_ID_OFFSET: u32 = 1;
const SELECT_VP_ID_OFFSET: u32 = 2;
const SELECT_TRACK_ID_OFFSET: u32 = 3;
const SELECT_THUMB_ID_OFFSET: u32 = 4;
const SELECT_OPTION_ID_BASE: u32 = 100;
const SELECT_FOCUS_VIEWPORT_BIAS: f32 = 0.35;

fn bullet_slice(char_count: usize) -> &'static str {
    let clamped = char_count.min(MAX_PASSWORD_MASK_CHARS);
    let byte_end = PASSWORD_MASK_BULLETS
        .char_indices()
        .nth(clamped)
        .map_or(PASSWORD_MASK_BULLETS.len(), |(idx, _)| idx);
    &PASSWORD_MASK_BULLETS[..byte_end]
}

fn input_surface_style(
    t: &Theme,
    interactive: bool,
    error: bool,
    active: bool,
    hovered: bool,
) -> (Color, u16, Color) {
    let border_color = if !interactive {
        t.border_subtle
    } else if error {
        t.palette(Tone::Rose).border
    } else if active {
        t.border_focus
    } else if hovered {
        t.border_strong
    } else {
        t.border_input
    };
    let border_w = if active || error { t.border_thick } else { t.border_thin };
    let bg = if !interactive {
        t.bg_sunken
    } else if active {
        t.bg_elevated
    } else {
        t.bg_input
    };
    (border_color, border_w, bg)
}

/// Configuration for [`ui_text_input`].
#[derive(Debug, Clone, Copy)]
pub struct TextInputConfig<'render> {
    pub id: &'static str,
    pub value: &'render str,
    pub placeholder: &'render str,
    pub kind: OverlayKind,
    pub width: Sizing,
    pub height: Option<f32>,
    pub font_id: u16,
    pub error: bool,
    pub disabled: bool,
    pub clear_btn: Option<(&'static str, ElementMeta)>,
    pub meta: Option<ElementMeta>,
}

impl<'render> TextInputConfig<'render> {
    pub fn new(id: &'static str, value: &'render str, placeholder: &'render str) -> Self {
        Self {
            id,
            value,
            placeholder,
            kind: OverlayKind::Text,
            width: grow!(),
            height: None,
            font_id: FONT_SANS,
            error: false,
            disabled: false,
            clear_btn: None,
            meta: None,
        }
    }
}

/// Frame outcome for [`ui_text_input`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TextInputResult {
    pub focused: bool,
    pub cleared: bool,
}

fn render_text_input_slot<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    cfg: &TextInputConfig<'render>,
    slot_id: Id,
    interactive: bool,
    focused: bool,
) {
    let t = ctx.theme;
    let mut slot_decl = Declaration::new();
    slot_decl
        .id(slot_id)
        .layout()
        .width(grow!())
        .height(grow!())
        .child_alignment(align_left_center())
        .end();

    clay.with(&slot_decl, |clay| {
        if !focused || !ctx.hide_focused_text {
            let is_empty = cfg.value.is_empty();
            let display = if is_empty {
                cfg.placeholder
            } else if cfg.kind == OverlayKind::Password {
                bullet_slice(cfg.value.chars().count())
            } else {
                cfg.value
            };
            let color = if !interactive {
                t.text_disabled
            } else if is_empty {
                t.text_muted
            } else {
                t.text_primary
            };
            text_nowrap(clay, display, cfg.font_id, t.font_sm, color);
        }
    });
}

/// Single-line text/search/password input backed by a native HTML `<input>` overlay when focused.
pub fn ui_text_input<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &TextInputConfig<'render>,
) -> TextInputResult {
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    let slot_id = clay.id_index(cfg.id, 1);
    ctx.register_meta(id, cfg.meta);

    let interactive = ctx.is_interactive(cfg.disabled, false);
    let show_clear = cfg.clear_btn.is_some() && !cfg.value.is_empty() && interactive;
    let clear_id = cfg.clear_btn.map(|(cid, _)| clay.id(cid));
    let clear_hovered = show_clear && clear_id.is_some_and(|cid| clay.pointer_over(cid));

    let box_hovered = interactive && clay.pointer_over(id);
    let mut cleared = false;

    if clear_hovered && ctx.input.pressed {
        cleared = true;
    } else if box_hovered && ctx.input.pressed {
        ctx.focus.request_focus(cfg.id);
    }

    let focused = interactive && ctx.focus.is_focused(cfg.id);
    let (border_color, border_w, bg) =
        input_surface_style(t, interactive, cfg.error, focused, box_hovered);

    let mut outer_decl = Declaration::new();
    outer_decl
        .id(id)
        .layout()
        .width(cfg.width)
        .height(fixed!(cfg.height.unwrap_or(t.input_height)))
        .padding(Padding::new(t.input_pad_x, t.space_xs, 0, 0))
        .child_gap(t.space_xs)
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(&mut outer_decl, bg, Some((border_color, border_w)), t.radius_sm);

    clay.with(&outer_decl, |clay| {
        render_text_input_slot(clay, ctx, cfg, slot_id, interactive, focused);
        if show_clear && let Some((cid_str, cmeta)) = cfg.clear_btn {
            let cid = clay.id(cid_str);
            let _ = render_icon_dismiss_btn(clay, ctx, cid, Some(cmeta), t.radius_pill);
        }
    });

    if focused {
        ctx.register_text_overlay(
            slot_id,
            cfg.id,
            cfg.meta,
            cfg.kind,
            cfg.value,
            cfg.placeholder,
            cfg.font_id,
            t.font_sm,
            0,
            0,
        );
    }

    TextInputResult { focused, cleared }
}

/// Configuration for [`ui_text_area`].
#[derive(Debug, Clone, Copy)]
pub struct TextAreaConfig<'render> {
    pub id: &'static str,
    pub value: &'render str,
    pub placeholder: &'render str,
    pub width: Sizing,
    pub rows: u16,
    pub font_id: u16,
    pub error: bool,
    pub disabled: bool,
    pub meta: Option<ElementMeta>,
}

impl<'render> TextAreaConfig<'render> {
    pub fn new(id: &'static str, value: &'render str, placeholder: &'render str) -> Self {
        Self {
            id,
            value,
            placeholder,
            width: grow!(),
            rows: 4,
            font_id: FONT_SANS,
            error: false,
            disabled: false,
            meta: None,
        }
    }
}

/// Multi-line text input backed by a native HTML `<textarea>` overlay when focused.
pub fn ui_text_area<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &TextAreaConfig<'render>,
) -> bool {
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);

    let interactive = ctx.is_interactive(cfg.disabled, false);
    let hovered = interactive && clay.pointer_over(id);

    if hovered && ctx.input.pressed {
        ctx.focus.request_focus(cfg.id);
    }

    let focused = interactive && ctx.focus.is_focused(cfg.id);
    let line_h = f32::from(t.font_sm) * t.line_height_mult;
    let rows = cfg.rows.max(MIN_TEXTAREA_ROWS);
    let height = f32::from(rows) * line_h + f32::from(t.textarea_pad) * 2.0;
    let (border_color, border_w, bg) =
        input_surface_style(t, interactive, cfg.error, focused, hovered);

    // Note: Do NOT call `.clip(...)` on `ui_text_area` — nested Clay scissor clips inside
    // `ui_scroll_area` drop `ScissorStart` when scrolled off-screen while still emitting
    // `ScissorEnd`, prematurely popping the enclosing scroll viewport's clip!
    let mut decl = Declaration::new();
    decl.id(id)
        .layout()
        .width(cfg.width)
        .height(fixed!(height))
        .padding(Padding::all(t.textarea_pad))
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(&mut decl, bg, Some((border_color, border_w)), t.radius_sm);

    clay.with(&decl, |clay| {
        if !focused || !ctx.hide_focused_text {
            if cfg.value.is_empty() {
                let color = if interactive { t.text_muted } else { t.text_disabled };
                text(clay, cfg.placeholder, cfg.font_id, t.font_sm, color);
            } else {
                let color = if interactive { t.text_primary } else { t.text_disabled };
                for line in cfg.value.split('\n').take(usize::from(rows)) {
                    text(
                        clay,
                        if line.is_empty() { " " } else { line },
                        cfg.font_id,
                        t.font_sm,
                        color,
                    );
                }
            }
        }
    });

    if focused {
        ctx.register_text_overlay(
            id,
            cfg.id,
            cfg.meta,
            OverlayKind::Multiline,
            cfg.value,
            cfg.placeholder,
            cfg.font_id,
            t.font_sm,
            t.textarea_pad,
            t.textarea_pad,
        );
    }

    focused
}

/// Configuration for [`ui_auto_text_area`].
#[derive(Debug, Clone, Copy)]
pub struct AutoTextAreaConfig<'render> {
    pub id: &'static str,
    pub value: &'render str,
    pub placeholder: &'render str,
    pub width: Sizing,
    pub min_rows: u16,
    pub font_id: u16,
    pub error: bool,
    pub disabled: bool,
    pub meta: Option<ElementMeta>,
}

impl<'render> AutoTextAreaConfig<'render> {
    pub fn new(id: &'static str, value: &'render str, placeholder: &'render str) -> Self {
        Self {
            id,
            value,
            placeholder,
            width: grow!(),
            min_rows: 1,
            font_id: FONT_SANS,
            error: false,
            disabled: false,
            meta: None,
        }
    }
}

/// Auto-growing multiline text input that expands vertically to fit wrapped text (both
/// unfocused and while typing in the native `<textarea>` overlay).
pub fn ui_auto_text_area<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &AutoTextAreaConfig<'render>,
) -> bool {
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);

    let interactive = ctx.is_interactive(cfg.disabled, false);
    let hovered = interactive && clay.pointer_over(id);

    if hovered && ctx.input.pressed {
        ctx.focus.request_focus(cfg.id);
    }

    let focused = interactive && ctx.focus.is_focused(cfg.id);
    let line_h = f32::from(t.font_sm) * t.line_height_mult;
    let min_rows = cfg.min_rows.max(1);
    let min_height = f32::from(min_rows) * line_h + f32::from(t.textarea_pad) * 2.0;
    let (border_color, border_w, bg) =
        input_surface_style(t, interactive, cfg.error, focused, hovered);

    let mut decl = Declaration::new();
    decl.id(id)
        .layout()
        .width(cfg.width)
        .height(Sizing::Fit(min_height, f32::MAX))
        .padding(Padding::all(t.textarea_pad))
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(&mut decl, bg, Some((border_color, border_w)), t.radius_sm);

    // Keep text nodes in layout even when `hide_focused_text` is active (using transparent
    // ink) so Clay keeps auto-growing the container height live while typing.
    let transparent = Color::rgba(0.0, 0.0, 0.0, 0.0);
    let hide_ink = focused && ctx.hide_focused_text;

    clay.with(&decl, |clay| {
        if cfg.value.is_empty() {
            let color = if hide_ink {
                transparent
            } else if interactive {
                t.text_muted
            } else {
                t.text_disabled
            };
            text(clay, cfg.placeholder, cfg.font_id, t.font_sm, color);
        } else {
            let color = if hide_ink {
                transparent
            } else if interactive {
                t.text_primary
            } else {
                t.text_disabled
            };
            for line in cfg.value.split('\n') {
                text(
                    clay,
                    if line.is_empty() { " " } else { line },
                    cfg.font_id,
                    t.font_sm,
                    color,
                );
            }
        }
    });

    if focused {
        ctx.register_text_overlay(
            id,
            cfg.id,
            cfg.meta,
            OverlayKind::Multiline,
            cfg.value,
            cfg.placeholder,
            cfg.font_id,
            t.font_sm,
            t.textarea_pad,
            t.textarea_pad,
        );
    }

    focused
}

/// Size preset for [`ui_stepper`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepperSize {
    Sm,
    Md,
}

/// Action returned by [`ui_stepper`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepperAction {
    None,
    Decrement,
    Increment,
    FocusInput,
}

/// Configuration for [`ui_stepper`].
#[derive(Debug, Clone, Copy)]
pub struct StepperConfig<'render> {
    pub id: &'static str,
    pub value_text: &'render str,
    pub can_decrement: bool,
    pub can_increment: bool,
    pub editable: bool,
    pub disabled: bool,
    pub size: StepperSize,
    pub tone: Tone,
    pub dec_meta: Option<ElementMeta>,
    pub val_meta: Option<ElementMeta>,
    pub inc_meta: Option<ElementMeta>,
}

impl<'render> StepperConfig<'render> {
    pub const fn new(id: &'static str, value_text: &'render str) -> Self {
        Self {
            id,
            value_text,
            can_decrement: true,
            can_increment: true,
            editable: false,
            disabled: false,
            size: StepperSize::Sm,
            tone: Tone::Primary,
            dec_meta: None,
            val_meta: None,
            inc_meta: None,
        }
    }

    pub const fn with_bounds(mut self, can_decrement: bool, can_increment: bool) -> Self {
        self.can_decrement = can_decrement;
        self.can_increment = can_increment;
        self
    }

    pub const fn with_editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn with_size(mut self, size: StepperSize) -> Self {
        self.size = size;
        self
    }

    pub const fn with_tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub const fn with_test_ids(
        mut self,
        dec: &'static str,
        val: Option<&'static str>,
        inc: &'static str,
    ) -> Self {
        self.dec_meta = Some(ElementMeta::new(dec, "button"));
        self.val_meta = match val {
            Some(v) => Some(ElementMeta::new(v, "spinbutton")),
            None => None,
        };
        self.inc_meta = Some(ElementMeta::new(inc, "button"));
        self
    }
}

#[allow(clippy::too_many_arguments)]
fn render_stepper_button<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    id: Id,
    glyph: &'render str,
    btn_size: f32,
    font_size: u16,
    enabled: bool,
    hover_tone: Tone,
) -> bool {
    let t = ctx.theme;
    let hovered = enabled && clay.pointer_over(id);
    let bg = if !enabled {
        t.bg_sunken
    } else if hovered {
        t.palette(hover_tone).fill
    } else {
        t.bg_elevated
    };

    let mut decl = Declaration::new();
    decl.id(id)
        .layout()
        .width(fixed!(btn_size))
        .height(fixed!(btn_size))
        .child_alignment(align_center())
        .end();
    style_surface(
        &mut decl,
        bg,
        Some((if enabled { t.border_strong } else { t.border_subtle }, t.border_thin)),
        t.radius_sm,
    );

    let mut clicked = false;
    clay.with(&decl, |clay| {
        if enabled && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        text(
            clay,
            glyph,
            FONT_SANS_BOLD,
            font_size,
            if enabled { t.white } else { t.text_disabled },
        );
    });
    clicked
}

fn render_stepper_value<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &StepperConfig<'render>,
    val_id: Id,
    btn_size: f32,
    font_size: u16,
    interactive: bool,
) -> bool {
    let t = ctx.theme;
    let val_clickable = interactive && cfg.editable;
    let val_hov = val_clickable && clay.pointer_over(val_id);
    let mut focused_clicked = false;
    if val_clickable && val_hov && ctx.input.pressed {
        ctx.focus.request_focus(cfg.id);
        focused_clicked = true;
    }

    let val_focused = val_clickable && ctx.focus.is_focused(cfg.id);
    let pal = t.palette(cfg.tone);
    let border_color = if val_focused {
        t.border_focus
    } else if val_hov {
        t.border_strong
    } else {
        t.border_subtle
    };

    let mut val_decl = Declaration::new();
    val_decl
        .id(val_id)
        .layout()
        .width(Sizing::Fit(t.stepper_val_min_w, f32::MAX))
        .height(fixed!(btn_size))
        .padding(Padding::horizontal(t.space_xs))
        .child_alignment(align_center())
        .end();
    style_surface(
        &mut val_decl,
        t.bg_sunken,
        Some((border_color, if val_focused { t.border_thick } else { t.border_thin })),
        t.radius_sm,
    );

    clay.with(&val_decl, |clay| {
        if !val_focused || !ctx.hide_focused_text {
            text_nowrap(
                clay,
                cfg.value_text,
                FONT_MONO,
                font_size,
                if interactive { pal.text_bright } else { t.text_disabled },
            );
        }
    });

    if val_focused {
        ctx.register_text_overlay(
            val_id,
            cfg.id,
            cfg.val_meta,
            OverlayKind::Number,
            cfg.value_text,
            "",
            FONT_MONO,
            font_size,
            t.space_xs,
            0,
        );
    }

    focused_clicked
}

/// Numeric `- / value / +` stepper with optional direct-typing `<input>` overlay.
pub fn ui_stepper<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &StepperConfig<'render>,
) -> StepperAction {
    let t = ctx.theme;
    let interactive = ctx.is_interactive(cfg.disabled, false);
    let (btn_size, font_size) = match cfg.size {
        StepperSize::Sm => (t.stepper_btn_sm, t.font_xs),
        StepperSize::Md => (t.stepper_btn_md, t.font_sm),
    };

    let dec_id = clay.id_index(cfg.id, 1);
    let val_id = clay.id_index(cfg.id, 2);
    let inc_id = clay.id_index(cfg.id, 3);
    ctx.register_meta(dec_id, cfg.dec_meta);
    ctx.register_meta(val_id, cfg.val_meta);
    ctx.register_meta(inc_id, cfg.inc_meta);

    let mut action = StepperAction::None;

    let mut wrap_decl = Declaration::new();
    wrap_decl
        .id(clay.id(cfg.id))
        .layout()
        .child_gap(t.space_2xs)
        .child_alignment(align_center())
        .direction(LayoutDirection::LeftToRight)
        .end();

    clay.with(&wrap_decl, |clay| {
        if render_stepper_button(
            clay,
            ctx,
            dec_id,
            "-",
            btn_size,
            font_size,
            interactive && cfg.can_decrement,
            Tone::Rose,
        ) {
            action = StepperAction::Decrement;
        }
        if render_stepper_value(clay, ctx, cfg, val_id, btn_size, font_size, interactive) {
            action = StepperAction::FocusInput;
        }
        if render_stepper_button(
            clay,
            ctx,
            inc_id,
            "+",
            btn_size,
            font_size,
            interactive && cfg.can_increment,
            Tone::Emerald,
        ) {
            action = StepperAction::Increment;
        }
    });

    action
}

/// Configuration for [`ui_counter_tile`], a horizontal metallic-accented counter card with
/// a simple circular symbol badge, uppercase label + inline editable value, and `−` / `+` buttons.
#[derive(Debug, Clone, Copy)]
pub struct CounterTileConfig<'render> {
    pub card_id: &'static str,
    pub field_id: &'static str,
    pub symbol: &'render str,
    pub label: &'render str,
    pub value_text: &'render str,
    pub metal: MetalTone,
    pub can_decrement: bool,
    pub can_increment: bool,
    pub editable: bool,
    pub disabled: bool,
    pub dec_id: &'static str,
    pub val_id: &'static str,
    pub inc_id: &'static str,
    pub dec_meta: Option<ElementMeta>,
    pub val_meta: Option<ElementMeta>,
    pub inc_meta: Option<ElementMeta>,
}

fn render_counter_tile_btn<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: Id,
    meta: Option<ElementMeta>,
    glyph: &'render str,
    enabled: bool,
) -> bool {
    let t = ctx.theme;
    ctx.register_meta(id, meta);
    let hovered = enabled && clay.pointer_over(id);

    let bg = if !enabled {
        t.coin_card_bg
    } else if hovered {
        t.coin_btn_hover
    } else {
        t.coin_btn_bg
    };
    let border_color = if !enabled {
        t.coin_card_border
    } else if hovered {
        t.border_strong
    } else {
        t.coin_btn_border
    };
    let glyph_color = if !enabled {
        t.text_muted
    } else if hovered {
        t.white
    } else {
        t.text_primary
    };

    let mut decl = Declaration::new();
    decl.id(id)
        .layout()
        .width(fixed!(t.coin_btn_size))
        .height(fixed!(t.coin_btn_size))
        .child_alignment(align_center())
        .end();
    style_surface(&mut decl, bg, Some((border_color, t.border_thin)), t.radius_sm);

    let mut clicked = false;
    clay.with(&decl, |clay| {
        if enabled && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        text_nowrap(clay, glyph, FONT_SANS_BOLD, t.font_md, glyph_color);
    });
    clicked
}

/// Horizontal dark metallic-accented counter card with a 3px curved top accent trim,
/// left medallion icon, label + directly editable inline value, and right `−` / `+` buttons.
pub fn ui_counter_tile<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &CounterTileConfig<'render>,
) -> StepperAction {
    let t = ctx.theme;
    let shade = t.metal_shade(cfg.metal);
    let interactive = ctx.is_interactive(cfg.disabled, false);

    let card_id = clay.id(cfg.card_id);
    let dec_id = clay.id(cfg.dec_id);
    let val_id = clay.id(cfg.val_id);
    let inc_id = clay.id(cfg.inc_id);
    ctx.register_meta(val_id, cfg.val_meta);

    let mut action = StepperAction::None;

    let val_clickable = interactive && cfg.editable;
    let val_hovered = val_clickable && clay.pointer_over(val_id);
    if val_clickable && val_hovered && ctx.input.pressed {
        ctx.focus.request_focus(cfg.field_id);
        action = StepperAction::FocusInput;
    }
    let val_focused = val_clickable && ctx.focus.is_focused(cfg.field_id);

    // Outer card has 1px subtle borders on left/right/bottom so the inner 3px top accent
    // curves cleanly into the top-left and top-right rounded corners without overhang.
    let mut card = Declaration::new();
    card.id(card_id)
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(t.coin_card_border)
        .left(t.border_thin)
        .right(t.border_thin)
        .bottom(t.border_thin)
        .top(0)
        .end()
        .background_color(t.coin_card_bg);

    clay.with(&card, |clay| {
        let mut inner = Declaration::new();
        inner
            .layout()
            .width(grow!())
            .padding(Padding::new(
                t.space_md,
                t.space_md,
                t.space_md + t.space_3xs,
                t.space_md,
            ))
            .child_gap(t.space_md)
            .child_alignment(align_left_center())
            .direction(LayoutDirection::LeftToRight)
            .end()
            .corner_radius()
            .all(t.radius_md)
            .end()
            .border()
            .color(shade.accent)
            .top(t.coin_accent_w)
            .left(0)
            .right(0)
            .bottom(0)
            .end();

        clay.with(&inner, |clay| {
            let mut badge = Declaration::new();
            badge
                .layout()
                .width(fixed!(t.coin_medallion_size))
                .height(fixed!(t.coin_medallion_size))
                .child_alignment(align_center())
                .end();
            style_surface(
                &mut badge,
                shade.badge_bg,
                Some((shade.badge_border, t.border_thin)),
                t.radius_pill,
            );
            clay.with(&badge, |clay| {
                text_nowrap(clay, cfg.symbol, FONT_SANS_BOLD, t.font_sm, shade.accent);
            });

            let mut mid = Declaration::new();
            mid.layout()
                .width(grow!())
                .child_gap(t.space_2xs)
                .direction(LayoutDirection::TopToBottom)
                .end();

            clay.with(&mid, |clay| {
                text_nowrap(clay, cfg.label, FONT_SANS_BOLD, t.font_2xs, shade.label);

                let val_bg = if val_focused {
                    t.bg_sunken
                } else if val_hovered {
                    t.bg_input
                } else {
                    t.coin_input_bg
                };
                let (val_border, val_border_w) = if val_focused {
                    (t.border_focus, t.border_thick)
                } else if val_hovered {
                    (t.border_strong, t.border_thin)
                } else {
                    (t.coin_input_border, t.border_thin)
                };

                let mut val_decl = Declaration::new();
                val_decl
                    .id(val_id)
                    .layout()
                    .width(Sizing::Grow(0.0, t.coin_input_max_w))
                    .height(fixed!(t.coin_input_h))
                    .padding(Padding::horizontal(t.space_xs))
                    .child_alignment(align_left_center())
                    .end();
                style_surface(
                    &mut val_decl,
                    val_bg,
                    Some((val_border, val_border_w)),
                    t.radius_sm,
                );

                clay.with(&val_decl, |clay| {
                    if !val_focused || !ctx.hide_focused_text {
                        text_nowrap(
                            clay,
                            cfg.value_text,
                            FONT_SANS_BOLD,
                            t.font_md,
                            if interactive { t.text_primary } else { t.text_disabled },
                        );
                    }
                });

                if val_focused {
                    ctx.register_text_overlay(
                        val_id,
                        cfg.field_id,
                        cfg.val_meta,
                        OverlayKind::Text,
                        cfg.value_text,
                        "",
                        FONT_SANS_BOLD,
                        t.font_md,
                        t.space_xs,
                        0,
                    );
                }
            });

            ui_row_fit(clay, t.space_xs, |clay| {
                if render_counter_tile_btn(
                    clay,
                    ctx,
                    dec_id,
                    cfg.dec_meta,
                    "−",
                    interactive && cfg.can_decrement,
                ) {
                    action = StepperAction::Decrement;
                }
                if render_counter_tile_btn(
                    clay,
                    ctx,
                    inc_id,
                    cfg.inc_meta,
                    "+",
                    interactive && cfg.can_increment,
                ) {
                    action = StepperAction::Increment;
                }
            });
        });
    });

    action
}

/// Persistent open/closed and scroll state for [`ui_select`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SelectState {
    pub open: bool,
    pub scroll: ScrollState,
}

/// Configuration for [`ui_select`].
#[derive(Debug, Clone, Copy)]
pub struct SelectConfig<'cfg, 'render> {
    pub id: &'static str,
    pub options: &'cfg [ChoiceOption<'render>],
    pub selected: usize,
    pub width: Sizing,
    pub disabled: bool,
    pub meta: Option<ElementMeta>,
}

struct SelectMenuMetrics {
    row_stride: f32,
    content_h: f32,
    viewport_h: f32,
    menu_h: f32,
    needs_scroll: bool,
}

fn select_menu_metrics(t: &Theme, option_count: usize) -> SelectMenuMetrics {
    let row_h = (f32::from(t.font_sm) * t.line_height_mult).ceil() + f32::from(t.space_xs * 2);
    let gap_h = f32::from(t.space_2xs);
    let content_h = option_count as f32 * row_h + option_count.saturating_sub(1) as f32 * gap_h;
    let pad_v = f32::from(t.space_2xs * 2);
    let total_h = content_h + pad_v;
    let needs_scroll = total_h > t.select_max_h;
    let menu_h = total_h.min(t.select_max_h);
    let viewport_h = (menu_h - pad_v).max(1.0);
    SelectMenuMetrics {
        row_stride: row_h + gap_h,
        content_h,
        viewport_h,
        menu_h,
        needs_scroll,
    }
}

fn compute_select_menu_placement(
    clay: &ClayLayoutScope<'_, '_, (), ()>,
    t: &Theme,
    trigger_id: Id,
    menu_h: f32,
    viewport_h: f32,
) -> ((FloatingAttachPointType, FloatingAttachPointType), Vector2) {
    let open_upward = clay.bounding_box(trigger_id).is_some_and(|b| {
        viewport_h > 0.0 && b.y + b.height + menu_h > viewport_h && b.y > menu_h
    });
    if open_upward {
        (
            (FloatingAttachPointType::CenterBottom, FloatingAttachPointType::CenterTop),
            Vector2::new(0.0, -f32::from(t.space_2xs)),
        )
    } else {
        (
            (FloatingAttachPointType::CenterTop, FloatingAttachPointType::CenterBottom),
            Vector2::new(0.0, f32::from(t.space_2xs)),
        )
    }
}

fn render_select_option<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    opt_id: Id,
    opt: &ChoiceOption<'render>,
    is_sel: bool,
) -> bool {
    let t = ctx.theme;
    let pal = t.palette(Tone::Primary);
    ctx.register_meta(opt_id, opt.meta);
    let opt_hov = clay.pointer_over(opt_id);

    let opt_bg = if opt_hov {
        pal.fill
    } else if is_sel {
        pal.bg_subtle
    } else {
        t.hit_target
    };

    let mut opt_decl = Declaration::new();
    opt_decl
        .id(opt_id)
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_sm, t.space_sm, t.space_xs, t.space_xs))
        .end();
    style_surface(&mut opt_decl, opt_bg, None, t.radius_xs);

    let mut clicked = false;
    clay.with(&opt_decl, |clay| {
        if clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        let fg = if opt_hov {
            t.white
        } else if is_sel {
            pal.text_bright
        } else {
            t.text_primary
        };
        text_nowrap(
            clay,
            opt.label,
            if is_sel { FONT_SANS_BOLD } else { FONT_SANS },
            t.font_sm,
            fg,
        );
    });
    clicked
}

fn render_select_options<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &SelectConfig<'_, 'render>,
) -> Option<usize> {
    let mut picked = None;
    for (i, opt) in cfg.options.iter().enumerate() {
        let opt_id = clay.id_index(cfg.id, SELECT_OPTION_ID_BASE + i as u32);
        if render_select_option(clay, ctx, opt_id, opt, cfg.selected == i) {
            picked = Some(i);
        }
    }
    picked
}

fn sync_select_scroll(
    scroll: &mut ScrollState,
    metrics: &SelectMenuMetrics,
    selected: usize,
    just_opened: bool,
    menu_hovered: bool,
    scroll_dy: f32,
) {
    if !metrics.needs_scroll {
        if just_opened {
            scroll.offset_y = 0.0;
        }
        return;
    }

    scroll.viewport_h = metrics.viewport_h;
    scroll.content_h = metrics.content_h;
    let max_scroll = scroll.max_scroll();
    if just_opened {
        scroll.offset_y = (selected as f32 * metrics.row_stride
            - metrics.viewport_h * SELECT_FOCUS_VIEWPORT_BIAS)
            .clamp(0.0, max_scroll);
    } else if menu_hovered && scroll_dy.abs() > f32::EPSILON {
        scroll.offset_y = (scroll.offset_y + scroll_dy).clamp(0.0, max_scroll);
    } else {
        scroll.offset_y = scroll.offset_y.clamp(0.0, max_scroll);
    }
}

fn render_select_menu<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &SelectConfig<'_, 'render>,
    trigger_id: Id,
    menu_id: Id,
    metrics: &SelectMenuMetrics,
    scroll: &mut ScrollState,
) -> Option<usize> {
    let t = ctx.theme;
    let (attach_pts, menu_offset) =
        compute_select_menu_placement(clay, t, trigger_id, metrics.menu_h, ctx.input.height);
    let menu_z = if ctx.in_overlay_layer {
        t.modal_select_z
    } else {
        t.select_menu_z
    };

    let mut menu_decl = Declaration::new();
    menu_decl
        .id(menu_id)
        .layout()
        .width(grow!())
        .padding(Padding::all(t.space_2xs))
        .child_gap(t.space_2xs)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .floating()
        .attach_to(FloatingAttachToElement::Parent)
        .attach_points(attach_pts.0, attach_pts.1)
        .offset(menu_offset)
        .z_index(menu_z)
        .pointer_capture_mode(PointerCaptureMode::Capture)
        .end();
    style_surface(
        &mut menu_decl,
        t.bg_elevated,
        Some((t.border_strong, t.border_thin)),
        t.radius_sm,
    );

    let mut picked = None;
    clay.with(&menu_decl, |clay| {
        if metrics.needs_scroll {
            let ids = ScrollRegionIds {
                viewport: clay.id_index(cfg.id, SELECT_VP_ID_OFFSET),
                track: clay.id_index(cfg.id, SELECT_TRACK_ID_OFFSET),
                thumb: clay.id_index(cfg.id, SELECT_THUMB_ID_OFFSET),
            };
            let scroll_cfg = ScrollAreaConfig {
                gap: t.space_2xs,
                ..ScrollAreaConfig::new(cfg.id, fixed!(metrics.viewport_h))
            };
            render_scroll_region(clay, ctx, &scroll_cfg, ids, scroll, |clay, ctx| {
                picked = render_select_options(clay, ctx, cfg);
            });
        } else {
            picked = render_select_options(clay, ctx, cfg);
        }
    });
    picked
}

/// Floating select dropdown (`role="combobox"` + `role="option"` list).
/// Automatically layers above enclosing modals and scrolls when taller than `Theme::select_max_h`.
/// Returns `Some(index)` when the user selects a new option.
pub fn ui_select<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &SelectConfig<'_, 'render>,
    state: &mut SelectState,
) -> Option<usize> {
    let t = ctx.theme;
    let interactive = ctx.is_interactive(cfg.disabled, false);
    if !interactive {
        state.open = false;
        state.scroll.dragging = false;
    }

    let trigger_id = clay.id(cfg.id);
    let menu_id = clay.id_index(cfg.id, SELECT_MENU_ID_OFFSET);
    ctx.register_meta(trigger_id, cfg.meta);

    let metrics = select_menu_metrics(t, cfg.options.len());
    let was_open = state.open;
    let trigger_hovered = interactive && clay.pointer_over(trigger_id);
    let menu_hovered = state.open && clay.pointer_over(menu_id);

    if was_open && (ctx.input.pressed || ctx.input.key_escape || state.scroll.dragging) {
        ctx.overlay_child_consumed = true;
    }

    let mut just_opened = false;
    if interactive && trigger_hovered && ctx.input.pressed {
        state.open = !state.open;
        just_opened = state.open;
    } else if state.open
        && ((ctx.input.pressed && !menu_hovered && !state.scroll.dragging) || ctx.input.key_escape)
    {
        state.open = false;
    }

    if state.open {
        sync_select_scroll(
            &mut state.scroll,
            &metrics,
            cfg.selected,
            just_opened,
            menu_hovered,
            ctx.input.scroll_dy,
        );
    }

    let selected_label = cfg.options.get(cfg.selected).map_or("—", |o| o.label);
    let (border_color, border_w, bg) =
        input_surface_style(t, interactive, false, state.open, trigger_hovered);

    let mut picked = None;

    let mut trigger_decl = Declaration::new();
    trigger_decl
        .id(trigger_id)
        .layout()
        .width(cfg.width)
        .height(fixed!(t.input_height))
        .padding(Padding::new(t.input_pad_x, t.input_pad_x, 0, 0))
        .child_gap(t.space_sm)
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(&mut trigger_decl, bg, Some((border_color, border_w)), t.radius_sm);

    clay.with(&trigger_decl, |clay| {
        grow_box(clay, |clay| {
            text_nowrap(
                clay,
                selected_label,
                FONT_SANS,
                t.font_sm,
                if interactive { t.text_primary } else { t.text_disabled },
            );
        });
        text(clay, if state.open { "▲" } else { "▼" }, FONT_SANS_BOLD, t.font_2xs, t.text_muted);

        if state.open
            && let Some(idx) = render_select_menu(
                clay,
                ctx,
                cfg,
                trigger_id,
                menu_id,
                &metrics,
                &mut state.scroll,
            )
        {
            picked = Some(idx);
            state.open = false;
        }
    });

    picked
}
