use clay_layout::{
    ClayLayoutScope, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
};

use crate::{
    context::{ElementMeta, UiContext},
    controls::{ButtonConfig, ButtonSize, ButtonStyle, ui_button},
    primitives::{
        BadgePillSpec, align_center, align_left_center, grow_box, render_badge_pill, style_surface,
        text, text_nowrap,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Theme, Tone},
};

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
        style_surface(&mut dot_decl, pal.fill_hover, None, t.status_dot_size * 0.5);
        clay.with(&dot_decl, |_| {});

        text_nowrap(clay, label, FONT_SANS_BOLD, t.font_xs, pal.text);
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
    let radius = cfg.height * 0.5;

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
    style_surface(&mut track_decl, t.bg_sunken, Some((t.border_subtle, t.border_thin)), height * 0.5);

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
