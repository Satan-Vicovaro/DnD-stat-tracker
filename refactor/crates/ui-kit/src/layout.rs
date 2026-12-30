use std::collections::BTreeMap;

use clay_layout::{
    Clay, ClayLayoutScope, Color, Declaration, fixed, grow,
    id::Id,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
    math::Vector2,
};

use crate::{
    context::{ElementMeta, UiContext},
    primitives::{
        BadgePillSpec, align_left_center, grow_box, render_badge_pill, render_divider_bar,
        step_critically_damped_spring, style_surface, text, text_nowrap,
    },
    theme::{FONT_SANS, FONT_SANS_BOLD, Theme, Tone},
};

const REVEAL_SPRING_OMEGA: f32 = 45.0;
const REVEAL_SNAP_EPSILON: f32 = 0.005;
const REVEAL_VEL_SNAP_EPSILON: f32 = 0.05;

/// Critically-damped spring state for fast (~110 ms), interruptible vertical reveal animations.
#[derive(Debug, Clone, Copy)]
pub struct RevealState {
    pub open: bool,
    pub progress: f32,
    velocity: f32,
}

impl Default for RevealState {
    fn default() -> Self {
        Self::new(false)
    }
}

impl RevealState {
    pub const fn new(open: bool) -> Self {
        Self {
            open,
            progress: if open { 1.0 } else { 0.0 },
            velocity: 0.0,
        }
    }

    /// Sets the target open/closed state without resetting progress or velocity (interruptible).
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Toggles the target open/closed state and returns the new target value.
    pub fn toggle(&mut self) -> bool {
        self.open = !self.open;
        self.open
    }

    /// Advances the reveal spring toward `open` (`1.0`) or closed (`0.0`).
    pub fn tick(&mut self, dt: f32) {
        let target = if self.open { 1.0 } else { 0.0 };
        step_critically_damped_spring(
            &mut self.progress,
            &mut self.velocity,
            target,
            REVEAL_SPRING_OMEGA,
            dt,
        );
        self.progress = self.progress.clamp(0.0, 1.0);
        if (self.progress - target).abs() < REVEAL_SNAP_EPSILON
            && self.velocity.abs() < REVEAL_VEL_SNAP_EPSILON
        {
            self.progress = target;
            self.velocity = 0.0;
        }
    }

    /// Returns `true` while open or still animating shut.
    pub fn is_visible(&self) -> bool {
        self.open || self.progress > REVEAL_SNAP_EPSILON
    }

    /// Returns `true` only while actively transitioning between closed and open.
    pub fn is_animating(&self) -> bool {
        (self.open && self.progress < 1.0 - REVEAL_SNAP_EPSILON)
            || (!self.open && self.progress > REVEAL_SNAP_EPSILON)
    }
}

/// Keyed map of [`RevealState`]s for lists of collapsible cards/drawers.
/// Auto-prunes closed entries once their collapse animation finishes.
#[derive(Debug, Clone)]
pub struct RevealMap<K: Ord> {
    entries: BTreeMap<K, RevealState>,
}

impl<K: Ord> Default for RevealMap<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord> RevealMap<K> {
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    /// Returns the semantic open state for `key` (equivalent to `BTreeSet::contains`).
    pub fn contains(&self, key: &K) -> bool {
        self.entries.get(key).is_some_and(|s| s.open)
    }

    /// Returns `true` if no entries are currently open.
    pub fn is_empty(&self) -> bool {
        !self.entries.values().any(|s| s.open)
    }

    /// Returns the current [`RevealState`] for `key` (closed if absent).
    pub fn state(&self, key: &K) -> RevealState {
        self.entries.get(key).copied().unwrap_or_default()
    }

    /// Toggles `key` open/closed (preserving in-flight progress if reversing) and returns new `open`.
    pub fn toggle(&mut self, key: K) -> bool {
        let entry = self.entries.entry(key).or_default();
        entry.toggle()
    }

    /// Inserts `key` already settled open (`progress = 1.0`, no opening animation).
    pub fn insert_open_snapped(&mut self, key: K) {
        self.entries.insert(key, RevealState::new(true));
    }

    /// Immediately removes `key` (e.g. when the underlying item is deleted).
    pub fn remove(&mut self, key: &K) -> bool {
        self.entries.remove(key).is_some()
    }

    /// Advances all active reveal animations and prunes entries that have finished collapsing.
    pub fn tick(&mut self, dt: f32) {
        for state in self.entries.values_mut() {
            state.tick(dt);
        }
        self.entries
            .retain(|_, s| s.open || s.progress > REVEAL_SNAP_EPSILON);
    }

    /// Returns `true` if any entry is currently mid-transition.
    pub fn is_animating(&self) -> bool {
        self.entries.values().any(RevealState::is_animating)
    }
}

/// Renders a vertically collapsing/expanding drawer driven by [`RevealState`].
///
/// While settled open (`progress == 1.0`), renders **unclipped** so it never triggers Clay's
/// nested-scissor scroll bug inside `ui_scroll_area`. Only applies a vertical clip during the
/// brief (~110 ms) reveal/collapse transition.
pub fn ui_collapsible<'clay: 'render, 'render, B>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    clip_id: Id,
    inner_id: Id,
    state: RevealState,
    body: B,
) where
    B: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    if !state.is_visible() {
        return;
    }

    if !state.is_animating() {
        let mut inner = Declaration::new();
        inner
            .id(inner_id)
            .layout()
            .width(grow!())
            .direction(LayoutDirection::TopToBottom)
            .end();
        clay.with(&inner, |clay| body(clay, ctx));
        return;
    }

    let natural_h = clay
        .bounding_box(inner_id)
        .map_or(0.0, |b| b.height)
        .max(0.0);
    let cur_h = if natural_h > 1.0 {
        (natural_h * state.progress).floor().max(1.0)
    } else {
        // First frame before natural height is measured: clip to 1px so there is no full-height flash.
        1.0
    };

    let mut clip_decl = Declaration::new();
    clip_decl
        .id(clip_id)
        .layout()
        .width(grow!())
        .height(fixed!(cur_h))
        .direction(LayoutDirection::TopToBottom)
        .end()
        .clip(false, true, Vector2::default());

    clay.with(&clip_decl, |clay| {
        let mut inner = Declaration::new();
        inner
            .id(inner_id)
            .layout()
            .width(grow!())
            .direction(LayoutDirection::TopToBottom)
            .end();
        clay.with(&inner, |clay| body(clay, ctx));
    });
}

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

/// Content-sized horizontal row (`LeftToRight`, `Sizing::Fit`) with vertically centered children.
/// Use this for right-aligned action clusters placed alongside a `ui_grow` sibling.
pub fn ui_row_fit<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    gap: u16,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>),
{
    let mut decl = Declaration::new();
    decl.layout()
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

/// Flex-growing vertical spacer (`height: grow!()`), useful for pushing footers to the bottom.
pub fn ui_vspacer<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
) {
    let mut decl = Declaration::new();
    decl.layout().height(grow!()).end();
    clay.with(&decl, |_| {});
}

/// Loop-safe 1px horizontal divider bar (no static ID collision inside lists).
pub fn ui_hairline<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
) {
    render_divider_bar(clay, ctx.theme);
}

/// Labeled vertical form field stack (`label` + `space_2xs` gap + control, `width: grow!()`).
pub fn ui_field_group<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    label: &'render str,
    tone: Option<Tone>,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    let color = tone.map_or(t.text_muted, |tn| t.palette(tn).text);
    ui_col(clay, t.space_2xs, |clay| {
        text_nowrap(clay, label, FONT_SANS_BOLD, t.font_xs, color);
        body(clay, ctx);
    });
}

/// Fit-content labeled vertical form field stack (`label` + `space_2xs` gap + fixed-width control).
/// Use inside horizontal rows so compact inputs sit snugly next to each other instead of stretching.
pub fn ui_field_group_fit<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    label: &'render str,
    tone: Option<Tone>,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    let color = tone.map_or(t.text_muted, |tn| t.palette(tn).text);
    ui_col_fit(clay, t.space_2xs, |clay| {
        text_nowrap(clay, label, FONT_SANS_BOLD, t.font_xs, color);
        body(clay, ctx);
    });
}

/// Configuration for [`ui_page_container`].
#[derive(Debug, Clone, Copy)]
pub struct PageContainerConfig {
    pub id: Option<&'static str>,
    pub direction: LayoutDirection,
    pub gap: u16,
    pub pad_x: u16,
    pub pad_y: u16,
    pub wide_threshold: Option<f32>,
    pub centered_frac: Option<f32>,
    pub max_width: Option<f32>,
}

impl PageContainerConfig {
    pub fn column(gap: u16) -> Self {
        Self {
            id: None,
            direction: LayoutDirection::TopToBottom,
            gap,
            pad_x: 0,
            pad_y: 0,
            wide_threshold: None,
            centered_frac: None,
            max_width: None,
        }
    }

    pub fn row(gap: u16) -> Self {
        Self {
            direction: LayoutDirection::LeftToRight,
            ..Self::column(gap)
        }
    }
}

/// Centered responsive page container that constrains width to a viewport fraction on wide screens.
pub fn ui_page_container<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &PageContainerConfig,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    let threshold = cfg.wide_threshold.unwrap_or(t.wide_layout_threshold);
    let frac = cfg.centered_frac.unwrap_or(t.centered_content_frac);
    let content_width = if let Some(max_w) = cfg.max_width {
        Sizing::Grow(0.0, max_w)
    } else if ctx.input.width >= threshold {
        Sizing::Percent(frac)
    } else {
        grow!()
    };

    let mut center_wrap = Declaration::new();
    center_wrap
        .layout()
        .width(grow!())
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Center,
            LayoutAlignmentY::Top,
        ))
        .direction(LayoutDirection::TopToBottom)
        .end();

    clay.with(&center_wrap, |clay| {
        let mut inner = Declaration::new();
        if let Some(id_str) = cfg.id {
            inner.id(clay.id(id_str));
        }
        inner
            .layout()
            .width(content_width)
            .padding(Padding::new(cfg.pad_x, cfg.pad_x, cfg.pad_y, cfg.pad_y))
            .child_gap(cfg.gap)
            .direction(cfg.direction)
            .end();

        clay.with(&inner, |clay| body(clay, ctx));
    });
}

/// Configuration for [`ui_strip_card`] and [`ui_strip_card_with_overlay`].
#[derive(Debug, Clone, Copy)]
pub struct StripCardConfig {
    pub outer_id: Id,
    pub header_id: Id,
    pub body_id: Id,
    pub header_meta: Option<ElementMeta>,
    pub expanded: bool,
    /// Optional spring reveal state for fast animated drawer unraveling.
    /// When `None`, falls back to instant `expanded` boolean toggle.
    pub reveal: Option<RevealState>,
    pub row_height: Option<f32>,
    pub header_pad_left: u16,
    pub header_pad_right: u16,
    pub border_color: Option<Color>,
    pub border_width: Option<u16>,
    pub header_bg: Option<Color>,
}

impl StripCardConfig {
    pub fn new(outer_id: Id, header_id: Id, body_id: Id, expanded: bool, t: &Theme) -> Self {
        Self {
            outer_id,
            header_id,
            body_id,
            header_meta: None,
            expanded,
            reveal: None,
            row_height: None,
            header_pad_left: t.space_md,
            header_pad_right: t.space_md,
            border_color: None,
            border_width: None,
            header_bg: None,
        }
    }
}

/// Collapsible strip card with a hoverable header row and sunken expanded drawer.
/// Returns `true` when the header row was pressed this frame.
pub fn ui_strip_card<'clay: 'render, 'render, H, B>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &StripCardConfig,
    header_body: H,
    expanded_body: B,
) -> bool
where
    H: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
    B: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    ui_strip_card_with_overlay(clay, ctx, cfg, |_, _| {}, header_body, expanded_body)
}

/// Like [`ui_strip_card`], with an optional `overlay` closure rendered inside the outer card
/// before the header (useful for parent-attached floating drop indicators).
pub fn ui_strip_card_with_overlay<'clay: 'render, 'render, O, H, B>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    cfg: &StripCardConfig,
    overlay: O,
    header_body: H,
    expanded_body: B,
) -> bool
where
    O: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
    H: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
    B: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let reveal = cfg.reveal.unwrap_or_else(|| RevealState::new(cfg.expanded));
    let drawer_visible = reveal.is_visible();
    let t = ctx.theme;
    let border_color = cfg.border_color.unwrap_or(if drawer_visible {
        t.border_strong
    } else {
        t.border_subtle
    });
    let border_width = cfg.border_width.unwrap_or(t.border_thin);
    let row_h = cfg.row_height.unwrap_or(t.strip_row_h);

    let mut outer = Declaration::new();
    outer
        .id(cfg.outer_id)
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end();
    style_surface(&mut outer, t.bg_panel, Some((border_color, border_width)), t.radius_sm);

    let mut header_pressed = false;
    clay.with(&outer, |clay| {
        overlay(clay, ctx);

        ctx.register_meta(cfg.header_id, cfg.header_meta);
        let interactive = ctx.can_interact(true);
        let hovered = interactive && clay.pointer_over(cfg.header_id);
        let header_bg = cfg.header_bg.unwrap_or(if hovered {
            t.row_hover
        } else {
            t.bg_panel
        });

        let bottom_r = if drawer_visible { 0.0 } else { t.radius_sm };
        let mut hdr = Declaration::new();
        hdr.id(cfg.header_id)
            .layout()
            .width(grow!())
            .height(fixed!(row_h))
            .padding(Padding::new(cfg.header_pad_left, cfg.header_pad_right, 0, 0))
            .child_gap(t.space_sm)
            .child_alignment(align_left_center())
            .direction(LayoutDirection::LeftToRight)
            .end()
            .corner_radius()
            .top_left(t.radius_sm)
            .top_right(t.radius_sm)
            .bottom_left(bottom_r)
            .bottom_right(bottom_r)
            .end()
            .background_color(header_bg);

        clay.with(&hdr, |clay| {
            if interactive && clay.hovered() && ctx.input.pressed {
                header_pressed = true;
            }
            header_body(clay, ctx);
        });

        if drawer_visible {
            let clip_id = clay.id_index("strip-clip", cfg.body_id.id.id);
            let inner_id = clay.id_index("strip-inner", cfg.body_id.id.id);
            ui_collapsible(clay, ctx, clip_id, inner_id, reveal, |clay, ctx| {
                let mut body = Declaration::new();
                body.id(cfg.body_id)
                    .layout()
                    .width(grow!())
                    .padding(Padding::all(t.space_md))
                    .child_gap(t.space_sm)
                    .direction(LayoutDirection::TopToBottom)
                    .end()
                    .corner_radius()
                    .bottom_left(t.radius_sm)
                    .bottom_right(t.radius_sm)
                    .end()
                    .border()
                    .color(t.border_subtle)
                    .top(t.border_thin)
                    .end()
                    .background_color(t.bg_sunken);

                clay.with(&body, |clay| expanded_body(clay, ctx));
            });
        }
    });

    header_pressed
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
