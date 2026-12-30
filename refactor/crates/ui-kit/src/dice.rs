use clay_layout::{
    ClayLayoutScope, Declaration,
    elements::{FloatingAttachPointType, FloatingAttachToElement, PointerCaptureMode},
    fit, fixed, grow,
    layout::{LayoutDirection, Padding},
    math::Vector2,
};

use crate::{
    context::{ElementMeta, UiContext},
    display::{ChipStyle, ui_chip},
    icons::{IconId, ui_icon},
    layout::{ScrollAreaConfig, ScrollState, ui_col, ui_grow, ui_row_center, ui_scroll_area},
    primitives::{align_center, align_left_center, style_surface, text_nowrap},
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Theme, Tone},
};

const MAX_DICE_PER_ROW: usize = 5;
const DIE_ID_STRIDE: u32 = 128;
const DOCK_VIEWPORT_MARGIN_MULT: f32 = 0.55;
const DOCK_MIN_LIST_H: f32 = 140.0;

/// Visual polyhedron shape for [`ui_die_token`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DieShape {
    D4,
    D6,
    D8,
    D10,
    D12,
    D20,
    Other,
}

impl DieShape {
    pub const fn from_sides(sides: u32) -> Self {
        match sides {
            4 => Self::D4,
            6 => Self::D6,
            8 => Self::D8,
            10 => Self::D10,
            12 => Self::D12,
            20 => Self::D20,
            _ => Self::Other,
        }
    }

    pub const fn icon(self) -> IconId {
        match self {
            Self::D4 => IconId::DieD4,
            Self::D6 => IconId::DieD6,
            Self::D8 => IconId::DieD8,
            Self::D10 => IconId::DieD10,
            Self::D12 => IconId::DieD12,
            Self::D20 | Self::Other => IconId::DieD20,
        }
    }
}

/// Visual emphasis for a single die result inside [`ui_die_token`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DieTone {
    Normal,
    CritSuccess,
    CritFail,
}

/// Borrowed view of a single die token inside [`RollEntryView`].
#[derive(Debug, Clone, Copy)]
pub struct DieTokenView<'render> {
    pub shape: DieShape,
    pub value: &'render str,
    pub tone: DieTone,
}

/// Borrowed view of one dice roll entry rendered by [`ui_roll_entry_card`].
#[derive(Debug, Clone, Copy)]
pub struct RollEntryView<'cfg, 'render> {
    /// Sender label (e.g. `"Khorak:"`). Shown only when `show_sender` is `true`.
    pub sender: &'render str,
    /// When `false`, omits the sender label (consecutive roll by the same sender).
    pub show_sender: bool,
    /// Formula pill text (e.g. `"rolling 4d20"`).
    pub formula: &'render str,
    /// Individual die tokens rendered inside `( d1 + d2 + ... )`.
    pub dice: &'cfg [DieTokenView<'render>],
    /// Formatted total displayed after `=`.
    pub total: &'render str,
    /// Optional subtle hover hint shown on the right of the result row.
    pub action_hint: Option<&'render str>,
    /// Highlights the most recent / most significant entry (typically at the bottom).
    pub is_latest: bool,
    /// Optional metadata (`test_id`, `role`) for the clickable card.
    pub meta: Option<ElementMeta>,
}

/// Configuration for the floating bottom-right [`ui_roll_feed_dock`].
#[derive(Debug, Clone, Copy)]
pub struct RollFeedDockConfig<'cfg, 'render> {
    pub id: &'static str,
    pub scroll_id: &'static str,
    pub card_id_prefix: &'static str,
    pub title: &'render str,
    pub count_badge: &'render str,
    pub empty_text: &'render str,
    pub entries: &'cfg [RollEntryView<'cfg, 'render>],
    pub collapsed: bool,
    /// Optional total height budget for inline [`ui_roll_feed_panel`] so its bottom border never clips.
    pub max_height: Option<f32>,
    pub header_meta: Option<ElementMeta>,
    pub list_meta: Option<ElementMeta>,
}

/// Interaction result returned by [`ui_roll_feed_dock`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RollFeedDockOutcome {
    pub toggled: bool,
    pub clicked_index: Option<usize>,
}

/// Renders a single polyhedron die outline with its rolled value centered inside.
pub fn ui_die_token<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id_prefix: &'static str,
    index: u32,
    die: &DieTokenView<'render>,
) {
    let t = ctx.theme;
    let elem_id = clay.id_index(id_prefix, index);
    ctx.register_icon(elem_id, die.shape.icon());

    let wireframe_color = match die.tone {
        DieTone::Normal => t.palette(Tone::Sky).border,
        DieTone::CritSuccess => t.palette(Tone::Emerald).border,
        DieTone::CritFail => t.palette(Tone::Rose).border,
    };
    let value_color = match die.tone {
        DieTone::Normal => t.text_primary,
        DieTone::CritSuccess => t.palette(Tone::Emerald).text_bright,
        DieTone::CritFail => t.palette(Tone::Rose).text_bright,
    };

    let mut decl = Declaration::new();
    decl.id(elem_id)
        .layout()
        .width(fixed!(t.die_token_size))
        .height(fixed!(t.die_token_size))
        .child_alignment(align_center())
        .end()
        .background_color(wireframe_color);
    clay.with(&decl, |clay| {
        text_nowrap(clay, die.value, FONT_SANS_BOLD, t.font_md, value_color);
    });
}

fn render_roll_pill<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    t: &Theme,
    min_w: Option<f32>,
    accent: bool,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    let mut pill = Declaration::new();
    {
        let mut layout = pill.layout();
        if let Some(w) = min_w {
            layout.width(fit!(w));
        }
        layout
            .padding(Padding::new(t.space_sm, t.space_sm, t.space_2xs, t.space_2xs))
            .child_gap(t.space_2xs)
            .child_alignment(align_center())
            .direction(LayoutDirection::LeftToRight)
            .end();
    }
    let border_col = if accent {
        t.palette(Tone::Sky).border
    } else {
        t.border_subtle
    };
    style_surface(&mut pill, t.bg_sunken, Some((border_col, t.border_thin)), t.radius_xs);
    clay.with(&pill, body);
}

/// Renders one Roll20-style dice roll card (sender + formula pill, die shapes row, `= total` pill).
/// Returns `true` when clicked.
pub fn ui_roll_entry_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id_prefix: &'static str,
    entry_index: usize,
    entry: &RollEntryView<'_, 'render>,
) -> bool {
    let t = ctx.theme;
    let card_id = clay.id_index(id_prefix, entry_index as u32 + 1);
    ctx.register_meta(card_id, entry.meta);

    let interactive = ctx.can_interact(false);
    let hovered = interactive && clay.pointer_over(card_id);
    let clicked = hovered && ctx.input.pressed;

    let bg = if hovered {
        t.bg_elevated
    } else if entry.is_latest {
        t.bg_input
    } else {
        t.bg_panel
    };
    let border_col = if hovered {
        t.palette(Tone::Sky).text
    } else if entry.is_latest {
        t.palette(Tone::Sky).border
    } else {
        t.border_subtle
    };

    let mut card = Declaration::new();
    card.id(card_id)
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
        .child_gap(t.space_xs)
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(&mut card, bg, Some((border_col, t.border_thin)), t.radius_sm);

    clay.with(&card, |clay| {
        // Row 1: optional bold sender label + `rolling XdY` pill (no user avatar)
        ui_row_center(clay, t.space_sm, |clay| {
            if entry.show_sender && !entry.sender.is_empty() {
                text_nowrap(clay, entry.sender, FONT_SANS_BOLD, t.font_sm, t.text_primary);
            }
            render_roll_pill(clay, t, None, false, |clay| {
                text_nowrap(clay, entry.formula, FONT_SANS, t.font_sm, t.text_secondary);
            });
        });

        // Row 2: `( [die] + [die] + ... )` pill (wraps cleanly for > 5 dice)
        if !entry.dice.is_empty() {
            let die_base = (entry_index as u32 + 1) * DIE_ID_STRIDE;
            let total_chunks = entry.dice.len().div_ceil(MAX_DICE_PER_ROW);
            ui_col(clay, t.space_2xs, |clay| {
                for (chunk_idx, chunk) in entry.dice.chunks(MAX_DICE_PER_ROW).enumerate() {
                    let is_first_chunk = chunk_idx == 0;
                    let is_last_chunk = chunk_idx + 1 == total_chunks;
                    render_roll_pill(clay, t, None, false, |clay| {
                        if is_first_chunk {
                            text_nowrap(clay, "(", FONT_MONO, t.font_sm, t.text_muted);
                        }
                        for (j, die) in chunk.iter().enumerate() {
                            let global_idx = chunk_idx * MAX_DICE_PER_ROW + j;
                            if global_idx > 0 {
                                text_nowrap(clay, "+", FONT_MONO, t.font_sm, t.text_muted);
                            }
                            ui_die_token(
                                clay,
                                ctx,
                                id_prefix,
                                die_base + global_idx as u32 + 1,
                                die,
                            );
                        }
                        if is_last_chunk {
                            text_nowrap(clay, ")", FONT_MONO, t.font_sm, t.text_muted);
                        }
                    });
                }
            });
        }

        // Row 3: `= [total]` pill + optional hover hint
        ui_row_center(clay, t.space_sm, |clay| {
            text_nowrap(clay, "=", FONT_SANS_BOLD, t.font_md, t.text_muted);
            render_roll_pill(clay, t, Some(t.roll_total_min_w), entry.is_latest, |clay| {
                text_nowrap(clay, entry.total, FONT_SANS_BOLD, t.font_lg, t.text_primary);
            });
            ui_grow(clay, |_| {});
            if hovered && let Some(hint) = entry.action_hint {
                text_nowrap(
                    clay,
                    hint,
                    FONT_SANS_BOLD,
                    t.font_2xs,
                    t.palette(Tone::Sky).text,
                );
            }
        });
    });

    clicked
}

fn render_roll_feed_contents<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    scroll: &mut ScrollState,
    cfg: &RollFeedDockConfig<'_, 'render>,
    list_h: f32,
) -> RollFeedDockOutcome {
    let t = ctx.theme;
    let mut outcome = RollFeedDockOutcome::default();

    // Header bar (click to collapse / expand)
    let header_id = clay.id_index(cfg.id, 1);
    ctx.register_meta(header_id, cfg.header_meta);
    let can_toggle = ctx.can_interact(true);
    let hdr_hovered = can_toggle && clay.pointer_over(header_id);
    if hdr_hovered && ctx.input.pressed {
        outcome.toggled = true;
    }

    let mut hdr = Declaration::new();
    hdr.id(header_id)
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
        .child_gap(t.space_sm)
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    style_surface(
        &mut hdr,
        if hdr_hovered {
            t.bg_elevated
        } else {
            t.hit_target
        },
        None,
        t.radius_sm,
    );

    clay.with(&hdr, |clay| {
        ui_icon(
            clay,
            ctx,
            cfg.id,
            2,
            IconId::Dice,
            t.icon_sm,
            t.palette(Tone::Sky).text,
        );
        ui_grow(clay, |clay| {
            text_nowrap(clay, cfg.title, FONT_SANS_BOLD, t.font_sm, t.text_primary);
        });
        ui_chip(clay, ctx, cfg.count_badge, Tone::Sky, ChipStyle::Subtle);
        ui_icon(
            clay,
            ctx,
            cfg.id,
            3,
            if cfg.collapsed {
                IconId::ChevronRight
            } else {
                IconId::ChevronDown
            },
            t.icon_sm,
            t.text_muted,
        );
    });

    if !cfg.collapsed {
        let mut body_wrap = Declaration::new();
        body_wrap
            .layout()
            .width(grow!())
            .padding(Padding::new(t.space_sm, t.space_sm, t.space_2xs, t.space_sm))
            .end();
        clay.with(&body_wrap, |clay| {
            if cfg.entries.is_empty() {
                let mut empty_box = Declaration::new();
                empty_box
                    .layout()
                    .width(grow!())
                    .padding(Padding::all(t.space_md))
                    .child_alignment(align_center())
                    .end();
                style_surface(&mut empty_box, t.bg_sunken, None, t.radius_xs);
                clay.with(&empty_box, |clay| {
                    text_nowrap(clay, cfg.empty_text, FONT_SANS, t.font_xs, t.text_muted);
                });
            } else {
                let mut scroll_cfg = ScrollAreaConfig::new(cfg.scroll_id, fixed!(list_h));
                scroll_cfg.gap = t.space_xs;
                scroll_cfg.meta = cfg.list_meta;
                ui_scroll_area(clay, ctx, &scroll_cfg, scroll, |clay, ctx| {
                    for (idx, entry) in cfg.entries.iter().enumerate() {
                        if ui_roll_entry_card(clay, ctx, cfg.card_id_prefix, idx, entry) {
                            outcome.clicked_index = Some(idx);
                        }
                    }
                });
            }
        });
    }

    outcome
}

/// Inline collapsible Roll20-style dice feed panel (fills parent width, e.g. inside a sticky sidebar).
/// Renders entries oldest-to-newest so the most recent (most significant) roll sits at the bottom.
pub fn ui_roll_feed_panel<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    scroll: &mut ScrollState,
    cfg: &RollFeedDockConfig<'_, 'render>,
) -> RollFeedDockOutcome {
    let t = ctx.theme;
    let list_h = cfg
        .max_height
        .map(|avail_h| (avail_h - t.roll_panel_chrome_h).floor().max(DOCK_MIN_LIST_H))
        .unwrap_or(t.roll_dock_max_h)
        .min(t.roll_dock_max_h);

    let mut panel = Declaration::new();
    panel
        .id(clay.id(cfg.id))
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(
        &mut panel,
        t.bg_panel,
        Some((t.border_subtle, t.border_thin)),
        t.radius_md,
    );

    let mut outcome = RollFeedDockOutcome::default();
    clay.with(&panel, |clay| {
        outcome = render_roll_feed_contents(clay, ctx, scroll, cfg, list_h);
    });
    outcome
}

/// Floating bottom-right collapsible Roll20-style dice feed dock.
/// Renders entries oldest-to-newest so the most recent (most significant) roll sits at the bottom.
pub fn ui_roll_feed_dock<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    scroll: &mut ScrollState,
    cfg: &RollFeedDockConfig<'_, 'render>,
) -> RollFeedDockOutcome {
    let t = ctx.theme;
    let dock_w = t
        .roll_dock_w
        .min((ctx.input.width - f32::from(t.space_xl)).max(t.modal_min_w));
    let list_h = t
        .roll_dock_max_h
        .min((ctx.input.height * DOCK_VIEWPORT_MARGIN_MULT).max(DOCK_MIN_LIST_H));

    let mut outcome = RollFeedDockOutcome::default();

    let mut dock = Declaration::new();
    dock.id(clay.id(cfg.id))
        .layout()
        .width(fixed!(dock_w))
        .direction(LayoutDirection::TopToBottom)
        .end()
        .floating()
        .attach_to(FloatingAttachToElement::Root)
        .attach_points(
            FloatingAttachPointType::RightBottom,
            FloatingAttachPointType::RightBottom,
        )
        .offset(Vector2::new(-f32::from(t.space_md), -f32::from(t.space_md)))
        .z_index(t.dock_panel_z)
        .pointer_capture_mode(PointerCaptureMode::Capture)
        .end();
    style_surface(
        &mut dock,
        t.bg_panel,
        Some((t.border_strong, t.border_thin)),
        t.radius_md,
    );

    clay.with(&dock, |clay| {
        outcome = render_roll_feed_contents(clay, ctx, scroll, cfg, list_h);
    });

    outcome
}
