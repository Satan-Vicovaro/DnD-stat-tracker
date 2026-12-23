use clay_layout::{
    Clay, ClayLayoutScope, Color, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
    math::Vector2,
};

use crate::{
    context::{ElementMeta, UiContext},
    primitives::{
        BadgePillSpec, align_left_center, grow_box, render_badge_pill, style_surface, text,
        text_nowrap,
    },
    theme::{FONT_SANS, FONT_SANS_BOLD, Theme, Tone},
};

/// Emits a wrapped text node using the specified font, size, and color.
pub fn ui_text<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    content: &'render str,
    font_id: u16,
    font_size: u16,
    color: Color,
) {
    text(clay, content, font_id, font_size, color);
}

/// Emits a single-line non-wrapping text node using the specified font, size, and color.
pub fn ui_text_nowrap<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    content: &'render str,
    font_id: u16,
    font_size: u16,
    color: Color,
) {
    text_nowrap(clay, content, font_id, font_size, color);
}

/// Full-width horizontal row (`LeftToRight`) with top-aligned children.
pub fn ui_row<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    gap: u16,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    let mut decl = Declaration::new();
    decl.layout()
        .width(grow!())
        .child_gap(gap)
        .direction(LayoutDirection::LeftToRight)
        .end();
    clay.with(&decl, body);
}

/// Full-width horizontal row (`LeftToRight`) with vertically centered children.
pub fn ui_row_center<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    gap: u16,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    let mut decl = Declaration::new();
    decl.layout()
        .width(grow!())
        .child_gap(gap)
        .child_alignment(align_left_center())
        .direction(LayoutDirection::LeftToRight)
        .end();
    clay.with(&decl, body);
}

/// Full-width horizontal row with explicit cross-axis and main-axis alignment.
pub fn ui_row_aligned<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    gap: u16,
    align_x: LayoutAlignmentX,
    align_y: LayoutAlignmentY,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    let mut decl = Declaration::new();
    decl.layout()
        .width(grow!())
        .child_gap(gap)
        .child_alignment(Alignment::new(align_x, align_y))
        .direction(LayoutDirection::LeftToRight)
        .end();
    clay.with(&decl, body);
}

/// Full-width vertical stack (`TopToBottom`).
pub fn ui_col<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    gap: u16,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    let mut decl = Declaration::new();
    decl.layout()
        .width(grow!())
        .child_gap(gap)
        .direction(LayoutDirection::TopToBottom)
        .end();
    clay.with(&decl, body);
}

/// Fit-content vertical stack (`TopToBottom`).
pub fn ui_col_fit<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    gap: u16,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    let mut decl = Declaration::new();
    decl.layout()
        .child_gap(gap)
        .direction(LayoutDirection::TopToBottom)
        .end();
    clay.with(&decl, body);
}

/// Crisp 1px vertical hairline divider for structured multi-column rows and ledgers.
pub fn ui_vdivider<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    height: f32,
) {
    let t = ctx.theme;
    let mut decl = Declaration::new();
    decl.layout()
        .width(fixed!(t.divider_h))
        .height(fixed!(height))
        .end()
        .background_color(t.border_subtle);
    clay.with(&decl, |_| {});
}

/// Fixed-width horizontal container with explicit X alignment (ideal for tabular/ledger columns).
pub fn ui_fixed_box<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    width: f32,
    align_x: LayoutAlignmentX,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    let mut decl = Declaration::new();
    decl.layout()
        .width(fixed!(width))
        .child_alignment(Alignment::new(align_x, LayoutAlignmentY::Center))
        .direction(LayoutDirection::LeftToRight)
        .end();
    clay.with(&decl, body);
}

/// Flex-growing wrapper (`width: grow!()`), useful for pushing trailing items right in a row.
pub fn ui_grow<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    grow_box(clay, body);
}

/// Fixed-width vertical stack (`width: fixed!(width)`, `TopToBottom`).
pub fn ui_fixed_col<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    width: f32,
    gap: u16,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    let mut decl = Declaration::new();
    decl.layout()
        .width(fixed!(width))
        .child_gap(gap)
        .direction(LayoutDirection::TopToBottom)
        .end();
    clay.with(&decl, body);
}

/// Configuration for [`ui_card`].
#[derive(Debug, Clone, Copy)]
pub struct CardConfig {
    pub id: &'static str,
    pub width: Sizing,
    pub height: Sizing,
    pub padding: Option<u16>,
    pub gap: Option<u16>,
    pub tone: Option<Tone>,
    pub elevated: bool,
    pub radius: Option<f32>,
    pub meta: Option<ElementMeta>,
}

impl CardConfig {
    pub fn new(id: &'static str) -> Self {
        Self {
            id,
            width: grow!(),
            height: Sizing::Fit(0.0, f32::MAX),
            padding: None,
            gap: None,
            tone: None,
            elevated: false,
            radius: None,
            meta: None,
        }
    }
}

/// Surface panel with rounded corners and subtle or semantic-tone border.
pub fn ui_card<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &CardConfig,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    let id = clay.id(cfg.id);
    ctx.register_meta(id, cfg.meta);

    let (bg, border_color) = match cfg.tone {
        Some(tone) => {
            let pal = t.palette(tone);
            (pal.bg_subtle, pal.border)
        }
        None => (
            if cfg.elevated { t.bg_elevated } else { t.bg_panel },
            if cfg.elevated { t.border_strong } else { t.border_subtle },
        ),
    };

    let mut decl = Declaration::new();
    decl.id(id)
        .layout()
        .width(cfg.width)
        .height(cfg.height)
        .padding(Padding::all(cfg.padding.unwrap_or(t.space_lg)))
        .child_gap(cfg.gap.unwrap_or(t.space_md))
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(
        &mut decl,
        bg,
        Some((border_color, t.border_thin)),
        cfg.radius.unwrap_or(t.radius_md),
    );

    clay.with(&decl, |clay| body(clay, ctx));
}

/// Configuration for [`ui_section_header`].
#[derive(Debug, Clone, Copy)]
pub struct SectionHeaderConfig<'render> {
    pub id: &'static str,
    pub title: &'render str,
    pub subtitle: Option<&'render str>,
    pub badge: Option<(&'render str, Tone)>,
    pub tone: Option<Tone>,
}

/// Section header with title, optional subtitle, optional right badge, and bottom divider rule.
pub fn ui_section_header<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    cfg: &SectionHeaderConfig<'render>,
) {
    let t = ctx.theme;
    let title_color = cfg.tone.map_or(t.text_primary, |tone| t.palette(tone).text);

    let mut wrap_decl = Declaration::new();
    wrap_decl
        .id(clay.id(cfg.id))
        .layout()
        .width(grow!())
        .padding(Padding::new(0, 0, 0, t.space_sm))
        .child_gap(t.space_2xs)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .border()
        .color(t.border_subtle)
        .bottom(t.border_thin)
        .end();

    clay.with(&wrap_decl, |clay| {
        ui_row_center(clay, t.space_sm, |clay| {
            grow_box(clay, |clay| {
                text(clay, cfg.title, FONT_SANS_BOLD, t.font_md, title_color);
            });
            if let Some((badge_text, badge_tone)) = cfg.badge {
                render_badge_pill(
                    clay,
                    t,
                    &BadgePillSpec {
                        id: None,
                        text: badge_text,
                        tone: badge_tone,
                        font_id: FONT_SANS_BOLD,
                        font_size: t.font_xs,
                        pad_x: t.badge_pad_x,
                        pad_y: t.badge_pad_y,
                        radius: t.radius_xs,
                        bright_text: false,
                        nowrap: false,
                    },
                );
            }
        });

        if let Some(sub) = cfg.subtitle {
            text(clay, sub, FONT_SANS, t.font_xs, t.text_muted);
        }
    });
}

/// Horizontal 1px separator line.
pub fn ui_divider<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    id: &'static str,
) {
    let t = ctx.theme;
    let mut decl = Declaration::new();
    decl.id(clay.id(id))
        .layout()
        .width(grow!())
        .height(fixed!(t.divider_h))
        .end()
        .background_color(t.border_subtle);
    clay.with(&decl, |_| {});
}

/// Persistent vertical scroll offset and measured viewport/content heights.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScrollState {
    pub offset_y: f32,
    pub content_h: f32,
    pub viewport_h: f32,
    pub clay_id: Option<clay_layout::id::Id>,
    pub dragging: bool,
    pub drag_grab_offset_y: f32,
}

impl ScrollState {
    pub fn max_scroll(&self) -> f32 {
        (self.content_h - self.viewport_h).max(0.0)
    }

    /// Reads Clay's computed viewport & content heights after `scope.end()` and clamps offset.
    pub fn sync_metrics(&mut self, clay: &Clay) {
        if let Some(id) = self.clay_id
            && let Some(data) = clay.scroll_container_data(id)
        {
            self.viewport_h = data.scrollContainerDimensions.height;
            self.content_h = data.contentDimensions.height;
            self.offset_y = self.offset_y.clamp(0.0, self.max_scroll());
        }
    }

    /// Applies mouse wheel delta if the pointer is currently over this scroll container.
    /// Returns `true` if the wheel event was consumed by this container.
    pub fn apply_wheel(&mut self, clay: &Clay, scroll_dy: f32) -> bool {
        if scroll_dy.abs() <= f32::EPSILON {
            return false;
        }
        let Some(id) = self.clay_id else {
            return false;
        };
        let max_scroll = self.max_scroll();
        if max_scroll <= 0.0 || !clay.pointer_over(id) {
            return false;
        }
        self.offset_y = (self.offset_y + scroll_dy).clamp(0.0, max_scroll);
        true
    }
}

/// Configuration for [`ui_scroll_area`].
#[derive(Debug, Clone, Copy)]
pub struct ScrollAreaConfig {
    pub id: &'static str,
    pub width: Sizing,
    pub height: Sizing,
    pub padding: u16,
    pub gap: u16,
    pub bg: Option<Color>,
    pub meta: Option<ElementMeta>,
    pub scrollbar_meta: Option<ElementMeta>,
}

impl ScrollAreaConfig {
    pub fn new(id: &'static str, height: Sizing) -> Self {
        Self {
            id,
            width: grow!(),
            height,
            padding: 0,
            gap: 0,
            bg: None,
            meta: None,
            scrollbar_meta: None,
        }
    }
}

fn scrollbar_metrics(t: &Theme, state: &ScrollState) -> Option<(f32, f32, f32)> {
    if !(state.content_h > state.viewport_h + 1.0 && state.viewport_h > 0.0) {
        return None;
    }
    let track_h = state.viewport_h.floor();
    let max_scroll = (state.content_h - state.viewport_h).max(1.0);
    let min_thumb = t.scrollbar_min_thumb.min(track_h);
    let thumb_h = ((state.viewport_h / state.content_h) * track_h)
        .floor()
        .clamp(min_thumb, track_h);
    let travel = (track_h - thumb_h).max(0.0);
    Some((max_scroll, thumb_h, travel))
}

fn update_scrollbar_drag(
    clay: &ClayLayoutScope<'_, '_, (), ()>,
    ctx: &UiContext<'_>,
    track_id: clay_layout::id::Id,
    thumb_id: clay_layout::id::Id,
    state: &mut ScrollState,
) {
    let Some((max_scroll, thumb_h, travel)) = scrollbar_metrics(ctx.theme, state) else {
        state.dragging = false;
        return;
    };
    let interactive = ctx.can_interact(true);
    if !interactive || !ctx.input.down {
        state.dragging = false;
        return;
    }

    if ctx.input.pressed && (clay.pointer_over(track_id) || clay.pointer_over(thumb_id)) {
        state.dragging = true;
        if clay.pointer_over(thumb_id)
            && let Some(tb) = clay.bounding_box(thumb_id)
        {
            state.drag_grab_offset_y = (ctx.input.mouse_y - tb.y).clamp(0.0, thumb_h);
        } else {
            state.drag_grab_offset_y = thumb_h * 0.5;
        }
    }

    if state.dragging
        && travel > 0.0
        && let Some(track_box) = clay.bounding_box(track_id)
    {
        let thumb_top = (ctx.input.mouse_y - track_box.y - state.drag_grab_offset_y).clamp(0.0, travel);
        state.offset_y = (thumb_top / travel) * max_scroll;
    }
}

/// Pre-computed Clay IDs for a scroll viewport and its accompanying scrollbar track/thumb.
pub(crate) struct ScrollRegionIds {
    pub viewport: clay_layout::id::Id,
    pub track: clay_layout::id::Id,
    pub thumb: clay_layout::id::Id,
}

/// Vertically scrollable, scissor-clipped container with draggable & clickable scrollbar.
pub fn ui_scroll_area<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &ScrollAreaConfig,
    state: &mut ScrollState,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let ids = ScrollRegionIds {
        viewport: clay.id(cfg.id),
        track: clay.id_index(cfg.id, 1),
        thumb: clay.id_index(cfg.id, 2),
    };
    render_scroll_region(clay, ctx, cfg, ids, state, body);
}

pub(crate) fn render_scroll_region<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &ScrollAreaConfig,
    ids: ScrollRegionIds,
    state: &mut ScrollState,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    state.clay_id = Some(ids.viewport);
    ctx.register_meta(ids.viewport, cfg.meta);

    update_scrollbar_drag(clay, ctx, ids.track, ids.thumb, state);

    let mut outer_decl = Declaration::new();
    outer_decl
        .layout()
        .width(cfg.width)
        .height(cfg.height)
        .child_gap(t.space_2xs)
        .direction(LayoutDirection::LeftToRight)
        .end();
    if let Some(bg) = cfg.bg {
        outer_decl.background_color(bg);
    }

    clay.with(&outer_decl, |clay| {
        let mut vp_decl = Declaration::new();
        vp_decl
            .id(ids.viewport)
            .layout()
            .width(grow!())
            .height(grow!())
            .padding(Padding::all(cfg.padding))
            .child_gap(cfg.gap)
            .direction(LayoutDirection::TopToBottom)
            .end()
            .clip(false, true, Vector2::new(0.0, -state.offset_y));
        if cfg.meta.is_some() {
            vp_decl.background_color(t.hit_target);
        }

        clay.with(&vp_decl, |clay| body(clay, ctx));
        render_scrollbar(clay, ctx, ids.track, ids.thumb, cfg.scrollbar_meta, state);
    });
}

fn render_scrollbar<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    track_id: clay_layout::id::Id,
    thumb_id: clay_layout::id::Id,
    scrollbar_meta: Option<ElementMeta>,
    state: &ScrollState,
) {
    let t = ctx.theme;
    let Some((max_scroll, thumb_h, travel)) = scrollbar_metrics(t, state) else {
        return;
    };
    let thumb_y = ((state.offset_y / max_scroll).clamp(0.0, 1.0) * travel).floor();
    let bar_radius = t.radius_pill;

    ctx.register_meta(
        track_id,
        Some(scrollbar_meta.unwrap_or(ElementMeta::new("", "scrollbar"))),
    );
    let interactive = ctx.can_interact(true);
    let hovered = interactive && (clay.pointer_over(track_id) || clay.pointer_over(thumb_id));
    let thumb_color = if state.dragging {
        t.palette(Tone::Primary).fill
    } else if hovered {
        t.border_strong
    } else {
        t.scrollbar_thumb
    };

    let mut track_decl = Declaration::new();
    track_decl
        .id(track_id)
        .layout()
        .width(fixed!(t.scrollbar_width))
        .height(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end()
        .clip(false, true, Vector2::default());
    style_surface(
        &mut track_decl,
        t.scrollbar_track,
        Some((t.border_subtle, t.border_thin)),
        bar_radius,
    );

    clay.with(&track_decl, |clay| {
        if thumb_y > 0.5 {
            let mut spacer_decl = Declaration::new();
            spacer_decl
                .layout()
                .width(grow!())
                .height(fixed!(thumb_y))
                .end();
            clay.with(&spacer_decl, |_| {});
        }
        let mut thumb_decl = Declaration::new();
        thumb_decl
            .id(thumb_id)
            .layout()
            .width(grow!())
            .height(fixed!(thumb_h))
            .end();
        style_surface(&mut thumb_decl, thumb_color, None, bar_radius);
        clay.with(&thumb_decl, |_| {});
    });
}
