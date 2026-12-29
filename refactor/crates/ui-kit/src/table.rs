use clay_layout::{
    ClayLayoutScope, Color, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
};

use crate::{
    context::{ElementMeta, UiContext},
    controls::{ButtonStyle, InlineActionConfig, ui_inline_action},
    display::{ChipStyle, ui_chip, ui_kv_chip},
    icons::{IconId, ui_icon},
    layout::{
        ScrollAreaConfig, ScrollState, ui_col, ui_grow, ui_row_center, ui_scroll_area,
    },
    primitives::{align_center, align_left_center, style_surface, text, text_nowrap},
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Theme, Tone},
};

const CHECKBOX_COL_W: f32 = 34.0;
const METER_BAR_W: f32 = 72.0;
const METER_BAR_H: f32 = 7.0;
const HEADER_ID_BASE: u32 = 10_000;
const CHECK_ID_BASE: u32 = 20_000;
const DETAIL_ID_BASE: u32 = 30_000;
const ACTION_ID_STRIDE: u32 = 32;

/// Horizontal text/content alignment for a table column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColumnAlign {
    #[default]
    Left,
    Center,
    Right,
}

impl ColumnAlign {
    fn to_clay(self) -> LayoutAlignmentX {
        match self {
            ColumnAlign::Left => LayoutAlignmentX::Left,
            ColumnAlign::Center => LayoutAlignmentX::Center,
            ColumnAlign::Right => LayoutAlignmentX::Right,
        }
    }
}

/// Sort direction for a sortable table column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Active sort column and direction for [`ui_data_table`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableSort {
    pub col: usize,
    pub dir: SortDirection,
}

impl TableSort {
    /// Toggles sort on `col`: unsorted -> `Asc` -> `Desc` -> `Asc` (or switches to `Asc` on a new column).
    pub fn toggled(current: Option<Self>, col: usize) -> Self {
        match current {
            Some(s) if s.col == col && s.dir == SortDirection::Asc => Self {
                col,
                dir: SortDirection::Desc,
            },
            _ => Self {
                col,
                dir: SortDirection::Asc,
            },
        }
    }
}

/// Visual framing style for [`ui_data_table`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableStyle {
    /// Clean horizontal hairlines and subtle hover.
    #[default]
    Clean,
    /// Alternating zebra row backgrounds.
    Striped,
    /// Full horizontal + vertical column gridlines.
    Grid,
    /// Minimal borderless container with subtle row dividers.
    Borderless,
}

/// Vertical density preset for [`ui_data_table`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableDensity {
    Compact,
    #[default]
    Normal,
    Spacious,
}

impl TableDensity {
    fn row_pad_y(self, t: &Theme) -> u16 {
        match self {
            TableDensity::Compact => t.space_2xs,
            TableDensity::Normal => t.space_xs,
            TableDensity::Spacious => t.space_sm,
        }
    }

    fn font_size(self, t: &Theme) -> u16 {
        match self {
            TableDensity::Compact => t.font_xs,
            TableDensity::Normal | TableDensity::Spacious => t.font_sm,
        }
    }
}

/// Column schema for [`ui_data_table`].
#[derive(Debug, Clone, Copy)]
pub struct DataColumn<'render> {
    pub header: &'render str,
    pub width: Sizing,
    pub align: ColumnAlign,
    pub sortable: bool,
    pub header_meta: Option<ElementMeta>,
}

impl<'render> DataColumn<'render> {
    pub const fn new(header: &'render str, width: Sizing) -> Self {
        Self {
            header,
            width,
            align: ColumnAlign::Left,
            sortable: false,
            header_meta: None,
        }
    }

    pub const fn align(mut self, align: ColumnAlign) -> Self {
        self.align = align;
        self
    }

    pub const fn sortable(mut self, meta: Option<ElementMeta>) -> Self {
        self.sortable = true;
        self.header_meta = meta;
        self
    }
}

/// Rich cell content variants for [`ui_data_table`].
#[derive(Debug, Clone, Copy)]
pub enum DataCell<'render> {
    Text {
        text: &'render str,
        tone: Option<Tone>,
        bold: bool,
    },
    Mono {
        text: &'render str,
        tone: Option<Tone>,
    },
    Badge {
        text: &'render str,
        tone: Tone,
        style: ChipStyle,
    },
    IconText {
        icon: IconId,
        icon_color: Color,
        text: &'render str,
        subtext: Option<&'render str>,
    },
    TwoLine {
        primary: &'render str,
        secondary: &'render str,
        tone: Option<Tone>,
    },
    Meter {
        ratio: f32,
        label: &'render str,
        tone: Tone,
    },
    Kv {
        key: &'render str,
        value: &'render str,
        tone: Tone,
    },
    Action {
        label: &'render str,
        icon: Option<IconId>,
        style: ButtonStyle,
        meta: Option<ElementMeta>,
    },
}

impl<'render> DataCell<'render> {
    pub const fn text(text: &'render str) -> Self {
        Self::Text {
            text,
            tone: None,
            bold: false,
        }
    }

    pub const fn bold(text: &'render str, tone: Option<Tone>) -> Self {
        Self::Text {
            text,
            tone,
            bold: true,
        }
    }

    pub const fn mono(text: &'render str, tone: Option<Tone>) -> Self {
        Self::Mono { text, tone }
    }

    pub const fn badge(text: &'render str, tone: Tone) -> Self {
        Self::Badge {
            text,
            tone,
            style: ChipStyle::Subtle,
        }
    }
}

/// Data row inside [`ui_data_table`].
#[derive(Debug, Clone, Copy)]
pub struct DataRow<'cfg, 'render> {
    pub cells: &'cfg [DataCell<'render>],
    pub highlight_tone: Option<Tone>,
    pub selected: bool,
    pub checked: bool,
    pub expanded: bool,
    pub meta: Option<ElementMeta>,
    pub check_meta: Option<ElementMeta>,
}

impl<'cfg, 'render> DataRow<'cfg, 'render> {
    pub const fn new(cells: &'cfg [DataCell<'render>]) -> Self {
        Self {
            cells,
            highlight_tone: None,
            selected: false,
            checked: false,
            expanded: false,
            meta: None,
            check_meta: None,
        }
    }
}

/// Interactive event emitted by [`ui_data_table`] in a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataTableAction {
    None,
    ToggleSort(usize),
    ClickRow(usize),
    ToggleCheck(usize),
    ToggleCheckAll,
    ClickCellAction { row: usize, col: usize },
}

/// Configuration for [`ui_data_table`] and [`ui_data_table_with_details`].
#[derive(Debug, Clone, Copy)]
pub struct DataTableConfig<'cfg, 'render> {
    pub id: &'static str,
    pub columns: &'cfg [DataColumn<'render>],
    pub rows: &'cfg [DataRow<'cfg, 'render>],
    pub footer_cells: Option<&'cfg [DataCell<'render>]>,
    pub sort: Option<TableSort>,
    pub style: TableStyle,
    pub density: TableDensity,
    pub clickable_rows: bool,
    pub show_checkboxes: bool,
    pub all_checked: bool,
    pub check_all_meta: Option<ElementMeta>,
    pub max_body_height: Option<f32>,
    pub scroll_id: &'static str,
    pub empty_message: &'render str,
    pub meta: Option<ElementMeta>,
}

impl<'cfg, 'render> DataTableConfig<'cfg, 'render> {
    pub const fn new(
        id: &'static str,
        columns: &'cfg [DataColumn<'render>],
        rows: &'cfg [DataRow<'cfg, 'render>],
    ) -> Self {
        Self {
            id,
            columns,
            rows,
            footer_cells: None,
            sort: None,
            style: TableStyle::Clean,
            density: TableDensity::Normal,
            clickable_rows: false,
            show_checkboxes: false,
            all_checked: false,
            check_all_meta: None,
            max_body_height: None,
            scroll_id: "data-table-scroll",
            empty_message: "Brak danych do wyświetlenia.",
            meta: None,
        }
    }
}

fn render_mini_checkbox<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: clay_layout::id::Id,
    checked: bool,
    interactive: bool,
    meta: Option<ElementMeta>,
) -> bool {
    let t = ctx.theme;
    ctx.register_meta(id, meta);
    let hovered = interactive && clay.pointer_over(id);
    let pal = t.palette(Tone::Primary);

    let mut hit = Declaration::new();
    hit.id(id)
        .layout()
        .width(fixed!(CHECKBOX_COL_W))
        .child_alignment(align_center())
        .end()
        .background_color(t.hit_target);

    let mut toggled = false;
    clay.with(&hit, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            toggled = true;
        }
        let mut box_decl = Declaration::new();
        box_decl
            .layout()
            .width(fixed!(t.checkbox_size - 2.0))
            .height(fixed!(t.checkbox_size - 2.0))
            .child_alignment(align_center())
            .end();
        let (bg, border) = if checked {
            (pal.fill, pal.border)
        } else if hovered {
            (t.bg_elevated, t.border_strong)
        } else {
            (t.bg_sunken, t.border_subtle)
        };
        style_surface(&mut box_decl, bg, Some((border, t.border_thin)), t.radius_xs);
        clay.with(&box_decl, |clay| {
            if checked {
                text_nowrap(clay, "✓", FONT_SANS_BOLD, t.font_2xs, t.white);
            }
        });
    });
    toggled
}

fn cell_container_decl(
    col: &DataColumn<'_>,
    t: &Theme,
    show_grid: bool,
    is_last: bool,
) -> Declaration<'static, (), ()> {
    let mut decl = Declaration::new();
    decl.layout()
        .width(col.width)
        .padding(if show_grid {
            Padding::new(t.space_xs, t.space_xs, 0, 0)
        } else {
            Padding::all(0)
        })
        .child_alignment(Alignment::new(col.align.to_clay(), LayoutAlignmentY::Center))
        .direction(LayoutDirection::LeftToRight)
        .end();
    if show_grid && !is_last {
        decl.border()
            .color(t.border_subtle)
            .right(t.border_thin)
            .end();
    }
    decl
}

fn render_data_header<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &DataTableConfig<'_, 'render>,
    interactive: bool,
) -> DataTableAction {
    let t = ctx.theme;
    let show_grid = cfg.style == TableStyle::Grid;
    let pad_y = cfg.density.row_pad_y(t);
    let mut action = DataTableAction::None;

    let mut hdr_decl = Declaration::new();
    hdr_decl
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_sm, t.space_sm, pad_y, pad_y))
        .child_gap(if show_grid { 0 } else { t.space_sm })
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .border()
        .color(t.border_strong)
        .bottom(t.border_thin)
        .end()
        .background_color(t.bg_panel);

    clay.with(&hdr_decl, |clay| {
        if cfg.show_checkboxes {
            let chk_id = clay.id_index(cfg.id, CHECK_ID_BASE);
            if render_mini_checkbox(
                clay,
                ctx,
                chk_id,
                cfg.all_checked,
                interactive,
                cfg.check_all_meta,
            ) {
                action = DataTableAction::ToggleCheckAll;
            }
        }

        for (col_idx, col) in cfg.columns.iter().enumerate() {
            let is_last = col_idx + 1 == cfg.columns.len();
            let hdr_id = clay.id_index(cfg.id, HEADER_ID_BASE + col_idx as u32 + 1);
            if col.sortable {
                ctx.register_meta(hdr_id, col.header_meta);
            }
            let hovered = interactive && col.sortable && clay.pointer_over(hdr_id);
            let is_sorted = cfg.sort.is_some_and(|s| s.col == col_idx);

            let mut cell_decl = cell_container_decl(col, t, show_grid, is_last);
            if col.sortable {
                cell_decl
                    .id(hdr_id)
                    .background_color(if hovered { t.row_hover } else { t.hit_target });
            }

            clay.with(&cell_decl, |clay| {
                if interactive && col.sortable && clay.hovered() && ctx.input.pressed {
                    action = DataTableAction::ToggleSort(col_idx);
                }
                let fg = if is_sorted {
                    t.palette(Tone::Primary).text
                } else if hovered {
                    t.text_primary
                } else {
                    t.text_muted
                };
                ui_row_center(clay, t.space_2xs, |clay| {
                    if col.align == ColumnAlign::Right {
                        ui_grow(clay, |_| {});
                    }
                    text_nowrap(clay, col.header, FONT_SANS_BOLD, t.font_2xs, fg);
                    if let Some(s) = cfg.sort
                        && s.col == col_idx
                    {
                        let arrow = match s.dir {
                            SortDirection::Asc => "▲",
                            SortDirection::Desc => "▼",
                        };
                        text_nowrap(
                            clay,
                            arrow,
                            FONT_SANS_BOLD,
                            t.font_2xs,
                            t.palette(Tone::Primary).text,
                        );
                    }
                });
            });
        }
    });

    action
}

fn render_data_cell<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    table_id: &'static str,
    row_idx: usize,
    col_idx: usize,
    cell: &DataCell<'render>,
    density: TableDensity,
) -> bool {
    let t = ctx.theme;
    let fs = density.font_size(t);
    let mut action_clicked = false;

    match *cell {
        DataCell::Text { text: content, tone, bold } => {
            let color = tone.map_or(t.text_primary, |tn| t.palette(tn).text);
            text(
                clay,
                content,
                if bold { FONT_SANS_BOLD } else { FONT_SANS },
                fs,
                color,
            );
        }
        DataCell::Mono { text: content, tone } => {
            let color = tone.map_or(t.text_secondary, |tn| t.palette(tn).text);
            text_nowrap(clay, content, FONT_MONO, fs, color);
        }
        DataCell::Badge { text: content, tone, style } => {
            ui_chip(clay, ctx, content, tone, style);
        }
        DataCell::IconText {
            icon,
            icon_color,
            text: primary,
            subtext,
        } => {
            let icon_idx = (row_idx as u32 + 1) * ACTION_ID_STRIDE + (col_idx as u32 + 1);
            ui_row_center(clay, t.space_xs, |clay| {
                ui_icon(clay, ctx, table_id, icon_idx, icon, t.icon_md, icon_color);
                ui_col(clay, 0, |clay| {
                    text_nowrap(clay, primary, FONT_SANS_BOLD, fs, t.text_primary);
                    if let Some(sub) = subtext {
                        text_nowrap(clay, sub, FONT_SANS, t.font_2xs, t.text_muted);
                    }
                });
            });
        }
        DataCell::TwoLine {
            primary,
            secondary,
            tone,
        } => {
            let color = tone.map_or(t.text_primary, |tn| t.palette(tn).text);
            ui_col(clay, 0, |clay| {
                text_nowrap(clay, primary, FONT_SANS_BOLD, fs, color);
                text_nowrap(clay, secondary, FONT_SANS, t.font_2xs, t.text_muted);
            });
        }
        DataCell::Meter { ratio, label, tone } => {
            let pal = t.palette(tone);
            let clamped = ratio.clamp(0.0, 1.0);
            ui_row_center(clay, t.space_xs, |clay| {
                let mut track = Declaration::new();
                track
                    .layout()
                    .width(fixed!(METER_BAR_W))
                    .height(fixed!(METER_BAR_H))
                    .direction(LayoutDirection::LeftToRight)
                    .end();
                style_surface(
                    &mut track,
                    t.bg_sunken,
                    Some((t.border_subtle, t.border_thin)),
                    t.radius_pill,
                );
                clay.with(&track, |clay| {
                    if clamped > 0.001 {
                        let mut fill = Declaration::new();
                        fill.layout()
                            .width(Sizing::Percent(clamped))
                            .height(grow!())
                            .end();
                        style_surface(&mut fill, pal.fill_hover, None, t.radius_pill);
                        clay.with(&fill, |_| {});
                    }
                });
                text_nowrap(clay, label, FONT_MONO, t.font_2xs, pal.text);
            });
        }
        DataCell::Kv { key, value, tone } => {
            ui_kv_chip(clay, ctx, key, value, tone);
        }
        DataCell::Action {
            label,
            icon,
            style,
            meta,
        } => {
            let act_idx = (row_idx as u32 + 1) * ACTION_ID_STRIDE + (col_idx as u32 + 1);
            if ui_inline_action(
                clay,
                ctx,
                &InlineActionConfig {
                    id_prefix: table_id,
                    index: act_idx,
                    icon,
                    label,
                    style,
                    disabled: false,
                    bypass_readonly: false,
                    meta,
                },
            ) {
                action_clicked = true;
            }
        }
    }

    action_clicked
}

fn render_data_row<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &DataTableConfig<'_, 'render>,
    row_idx: usize,
    row: &DataRow<'_, 'render>,
    interactive: bool,
    render_detail: &mut F,
) -> DataTableAction
where
    F: FnMut(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>, usize),
{
    let t = ctx.theme;
    let show_grid = cfg.style == TableStyle::Grid;
    let pad_y = cfg.density.row_pad_y(t);
    let row_id = clay.id_index(cfg.id, row_idx as u32 + 1);
    ctx.register_meta(row_id, row.meta);
    let hovered = interactive && cfg.clickable_rows && clay.pointer_over(row_id);

    let row_bg = if row.selected || row.checked {
        t.palette(Tone::Primary).bg_subtle
    } else if hovered {
        t.row_hover
    } else if let Some(ht) = row.highlight_tone {
        t.palette(ht).bg_subtle
    } else if matches!(cfg.style, TableStyle::Striped | TableStyle::Grid) && row_idx % 2 == 1 {
        t.row_stripe
    } else {
        t.hit_target
    };

    let mut row_decl = Declaration::new();
    row_decl
        .id(row_id)
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_sm, t.space_sm, pad_y, pad_y))
        .child_gap(if show_grid { 0 } else { t.space_sm })
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .border()
        .color(t.border_subtle)
        .bottom(t.border_thin)
        .end()
        .background_color(row_bg);

    let mut action = DataTableAction::None;
    let mut row_pressed = false;
    let mut child_consumed = false;

    clay.with(&row_decl, |clay| {
        if interactive && cfg.clickable_rows && clay.hovered() && ctx.input.pressed {
            row_pressed = true;
        }
        if cfg.show_checkboxes {
            let chk_id = clay.id_index(cfg.id, CHECK_ID_BASE + row_idx as u32 + 1);
            if render_mini_checkbox(clay, ctx, chk_id, row.checked, interactive, row.check_meta) {
                action = DataTableAction::ToggleCheck(row_idx);
                child_consumed = true;
            }
        }
        for (col_idx, col) in cfg.columns.iter().enumerate() {
            let is_last = col_idx + 1 == cfg.columns.len();
            let cell_decl = cell_container_decl(col, t, show_grid, is_last);
            clay.with(&cell_decl, |clay| {
                if let Some(cell) = row.cells.get(col_idx)
                    && render_data_cell(clay, ctx, cfg.id, row_idx, col_idx, cell, cfg.density)
                {
                    action = DataTableAction::ClickCellAction {
                        row: row_idx,
                        col: col_idx,
                    };
                    child_consumed = true;
                }
            });
        }
    });

    if !child_consumed && row_pressed {
        action = DataTableAction::ClickRow(row_idx);
    }

    if row.expanded {
        let mut detail_decl = Declaration::new();
        detail_decl
            .id(clay.id_index(cfg.id, DETAIL_ID_BASE + row_idx as u32 + 1))
            .layout()
            .width(grow!())
            .padding(Padding::all(t.space_md))
            .child_gap(t.space_sm)
            .direction(LayoutDirection::TopToBottom)
            .end()
            .border()
            .color(t.border_subtle)
            .bottom(t.border_thin)
            .end()
            .background_color(t.bg_panel);

        clay.with(&detail_decl, |clay| {
            render_detail(clay, ctx, row_idx);
        });
    }

    action
}

fn render_data_footer<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &DataTableConfig<'_, 'render>,
    cells: &[DataCell<'render>],
) {
    let t = ctx.theme;
    let show_grid = cfg.style == TableStyle::Grid;
    let pad_y = cfg.density.row_pad_y(t);

    let mut ftr_decl = Declaration::new();
    ftr_decl
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_sm, t.space_sm, pad_y, pad_y))
        .child_gap(if show_grid { 0 } else { t.space_sm })
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end()
        .border()
        .color(t.border_strong)
        .top(t.border_thin)
        .end()
        .background_color(t.bg_panel);

    clay.with(&ftr_decl, |clay| {
        if cfg.show_checkboxes {
            let mut pad = Declaration::new();
            pad.layout().width(fixed!(CHECKBOX_COL_W)).end();
            clay.with(&pad, |_| {});
        }
        for (col_idx, col) in cfg.columns.iter().enumerate() {
            let is_last = col_idx + 1 == cfg.columns.len();
            let cell_decl = cell_container_decl(col, t, show_grid, is_last);
            clay.with(&cell_decl, |clay| {
                if let Some(cell) = cells.get(col_idx) {
                    let _ = render_data_cell(
                        clay,
                        ctx,
                        cfg.id,
                        cfg.rows.len() + 1,
                        col_idx,
                        cell,
                        cfg.density,
                    );
                }
            });
        }
    });
}

/// Full-featured data table supporting sortable headers, visual styles, density presets,
/// rich cells, multi-select checkboxes, sticky-header scrolling, and summary footer.
pub fn ui_data_table<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &DataTableConfig<'_, 'render>,
    scroll: Option<&mut ScrollState>,
) -> DataTableAction {
    ui_data_table_with_details(clay, ctx, cfg, scroll, |_, _, _| {})
}

/// Like [`ui_data_table`], with an expandable detail drawer rendered beneath any row
/// where `row.expanded == true`.
pub fn ui_data_table_with_details<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &DataTableConfig<'_, 'render>,
    scroll: Option<&mut ScrollState>,
    mut render_detail: F,
) -> DataTableAction
where
    F: FnMut(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>, usize),
{
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);
    let interactive = ctx.can_interact(false);
    let mut action = DataTableAction::None;

    let mut table_decl = Declaration::new();
    table_decl
        .id(id)
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end();
    if cfg.style == TableStyle::Borderless {
        style_surface(&mut table_decl, t.bg_sunken, None, t.radius_sm);
    } else {
        style_surface(
            &mut table_decl,
            t.bg_sunken,
            Some((t.border_subtle, t.border_thin)),
            t.radius_sm,
        );
    }

    clay.with(&table_decl, |clay| {
        let hdr_act = render_data_header(clay, ctx, cfg, interactive);
        if hdr_act != DataTableAction::None {
            action = hdr_act;
        }

        let mut render_rows = |clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
                               ctx: &mut UiContext<'render>| {
            if cfg.rows.is_empty() {
                let mut empty_decl = Declaration::new();
                empty_decl
                    .layout()
                    .width(grow!())
                    .padding(Padding::all(t.space_lg))
                    .child_alignment(align_center())
                    .end();
                clay.with(&empty_decl, |clay| {
                    text(clay, cfg.empty_message, FONT_SANS, t.font_sm, t.text_muted);
                });
                return;
            }
            for (row_idx, row) in cfg.rows.iter().enumerate() {
                let row_act = render_data_row(
                    clay,
                    ctx,
                    cfg,
                    row_idx,
                    row,
                    interactive,
                    &mut render_detail,
                );
                if row_act != DataTableAction::None {
                    action = row_act;
                }
            }
        };

        if let (Some(max_h), Some(scroll_state)) = (cfg.max_body_height, scroll) {
            let mut s = *scroll_state;
            ui_scroll_area(
                clay,
                ctx,
                &ScrollAreaConfig::new(cfg.scroll_id, fixed!(max_h)),
                &mut s,
                |clay, ctx| {
                    render_rows(clay, ctx);
                },
            );
            *scroll_state = s;
        } else {
            render_rows(clay, ctx);
        }

        if let Some(footer) = cfg.footer_cells {
            render_data_footer(clay, ctx, cfg, footer);
        }
    });

    action
}

/// Column definition for [`ui_form_table`] (Variant B Grid-style editable property table).
#[derive(Debug, Clone, Copy)]
pub struct FormTableCol<'render> {
    pub label: &'render str,
    pub tone: Option<Tone>,
    pub width: Sizing,
}

impl<'render> FormTableCol<'render> {
    pub const fn new(label: &'render str, width: Sizing) -> Self {
        Self {
            label,
            tone: None,
            width,
        }
    }

    pub const fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }
}

/// Reusable Variant B (`Grid`) editable property table: bordered header row with vertical
/// column dividers above a single value row whose cells render live controls via `render_cell`.
pub fn ui_form_table<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: &'static str,
    columns: &[FormTableCol<'render>],
    meta: Option<ElementMeta>,
    mut render_cell: F,
) where
    F: FnMut(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>, usize),
{
    let t = ctx.theme;
    let elem_id = clay.id(id);
    ctx.register_meta(elem_id, meta);

    let mut outer = Declaration::new();
    outer
        .id(elem_id)
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(
        &mut outer,
        t.bg_sunken,
        Some((t.border_subtle, t.border_thin)),
        t.radius_sm,
    );

    clay.with(&outer, |clay| {
        // Header row (Variant B Grid)
        let mut hdr = Declaration::new();
        hdr.layout()
            .width(grow!())
            .direction(LayoutDirection::LeftToRight)
            .end()
            .border()
            .color(t.border_strong)
            .bottom(t.border_thin)
            .end()
            .background_color(t.bg_panel);

        clay.with(&hdr, |clay| {
            for (i, col) in columns.iter().enumerate() {
                let is_last = i + 1 == columns.len();
                let mut cell = Declaration::new();
                cell.layout()
                    .width(col.width)
                    .padding(Padding::new(t.space_sm, t.space_sm, t.space_xs, t.space_xs))
                    .child_alignment(align_left_center())
                    .end();
                if !is_last {
                    cell.border()
                        .color(t.border_subtle)
                        .right(t.border_thin)
                        .end();
                }
                let fg = col.tone.map_or(t.text_muted, |tn| t.palette(tn).text);
                clay.with(&cell, |clay| {
                    text_nowrap(clay, col.label, FONT_SANS_BOLD, t.font_2xs, fg);
                });
            }
        });

        // Control row (Variant B Grid)
        let mut body = Declaration::new();
        body.layout()
            .width(grow!())
            .direction(LayoutDirection::LeftToRight)
            .end();

        clay.with(&body, |clay| {
            for (i, col) in columns.iter().enumerate() {
                let is_last = i + 1 == columns.len();
                let mut cell = Declaration::new();
                cell.layout()
                    .width(col.width)
                    .padding(Padding::all(t.space_xs))
                    .child_alignment(align_left_center())
                    .end();
                if !is_last {
                    cell.border()
                        .color(t.border_subtle)
                        .right(t.border_thin)
                        .end();
                }
                clay.with(&cell, |clay| {
                    render_cell(clay, ctx, i);
                });
            }
        });
    });
}
