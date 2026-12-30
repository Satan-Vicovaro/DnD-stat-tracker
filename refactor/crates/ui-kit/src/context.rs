use clay_layout::{
    Clay, Color,
    id::Id,
    math::BoundingBox,
    render_commands::{CornerRadii, RenderCommand, RenderCommandConfig},
};

use crate::{icons::IconId, theme::Theme};

/// Metadata attached to Clay layout rectangles for DOM accessibility and Playwright selectors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementMeta {
    pub test_id: &'static str,
    pub role: &'static str,
}

impl ElementMeta {
    pub const fn new(test_id: &'static str, role: &'static str) -> Self {
        Self { test_id, role }
    }
}

/// Per-frame mapping from Clay element IDs to [`ElementMeta`] and [`IconId`].
#[derive(Debug, Default)]
pub struct MetaRegistry {
    entries: Vec<(u32, ElementMeta)>,
    icons: Vec<(u32, IconId)>,
}

impl MetaRegistry {
    pub fn clear(&mut self) {
        self.entries.clear();
        self.icons.clear();
    }

    pub fn register(&mut self, id: u32, meta: ElementMeta) {
        self.entries.push((id, meta));
    }

    pub fn get(&self, id: u32) -> Option<ElementMeta> {
        self.entries.iter().find(|(k, _)| *k == id).map(|(_, v)| *v)
    }

    pub fn register_icon(&mut self, id: u32, icon: IconId) {
        self.icons.push((id, icon));
    }

    pub fn get_icon(&self, id: u32) -> Option<IconId> {
        self.icons.iter().find(|(k, _)| *k == id).map(|(_, v)| *v)
    }
}

/// Per-frame pointer, wheel, and keyboard state fed into Clay and widgets.
#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    pub width: f32,
    pub height: f32,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub down: bool,
    pub pressed: bool,
    pub scroll_dx: f32,
    pub scroll_dy: f32,
    pub key_escape: bool,
    pub key_enter: bool,
    pub dt: f32,
}

/// HTML native overlay input kind corresponding to Clay text-entry widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayKind {
    Text,
    Password,
    Search,
    Number,
    Multiline,
}

/// Resolved native `<input>` / `<textarea>` overlay specification passed to [`RenderSink`].
#[derive(Debug, Clone, PartialEq)]
pub struct TextOverlaySpec<'a> {
    pub field_id: &'static str,
    pub test_id: &'static str,
    pub kind: OverlayKind,
    pub bbox: BoundingBox,
    pub value: &'a str,
    pub placeholder: &'a str,
    pub font_id: u16,
    pub font_size: u16,
    pub pad_x: u16,
    pub pad_y: u16,
    pub just_focused: bool,
}

/// Unresolved overlay recorded during Clay layout before final bounding boxes are calculated.
#[derive(Debug, Clone, Copy)]
pub struct PendingOverlay<'a> {
    pub clay_id: Id,
    pub field_id: &'static str,
    pub test_id: &'static str,
    pub kind: OverlayKind,
    pub value: &'a str,
    pub placeholder: &'a str,
    pub font_id: u16,
    pub font_size: u16,
    pub pad_x: u16,
    pub pad_y: u16,
    pub just_focused: bool,
}

/// Corner radii passed to [`RenderSink::draw_rect`] and [`BorderSpec`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CornerRadiiSpec {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_left: f32,
    pub bottom_right: f32,
}

impl From<CornerRadii> for CornerRadiiSpec {
    fn from(value: CornerRadii) -> Self {
        Self {
            top_left: value.top_left,
            top_right: value.top_right,
            bottom_left: value.bottom_left,
            bottom_right: value.bottom_right,
        }
    }
}

/// Border command specification emitted to [`RenderSink::draw_border`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BorderSpec {
    pub color: Color,
    pub radii: CornerRadiiSpec,
    pub left: u16,
    pub right: u16,
    pub top: u16,
    pub bottom: u16,
}

/// Renderer-agnostic sink receiving Clay draw, clip, and native overlay commands.
pub trait RenderSink {
    fn clear(&mut self);

    fn draw_rect(
        &mut self,
        id: u32,
        z_index: i16,
        bbox: BoundingBox,
        color: Color,
        radii: CornerRadiiSpec,
        meta: Option<ElementMeta>,
    );

    fn draw_border(&mut self, id: u32, z_index: i16, bbox: BoundingBox, border: BorderSpec);

    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        &mut self,
        id: u32,
        z_index: i16,
        bbox: BoundingBox,
        text: &str,
        font_id: u16,
        font_size: u16,
        color: Color,
    );

    fn draw_icon(
        &mut self,
        id: u32,
        z_index: i16,
        bbox: BoundingBox,
        icon: IconId,
        color: Color,
    );

    fn push_clip(&mut self, bbox: BoundingBox);

    fn pop_clip(&mut self);

    fn sync_text_overlay(&mut self, overlay: Option<TextOverlaySpec<'_>>);
}

/// Tracks which text input currently owns focus across frames (plus active hover tooltip timer).
#[derive(Debug, Clone, Default)]
pub struct FocusState {
    pub active_id: Option<&'static str>,
    pub just_focused: bool,
    pub focused_kept_alive: bool,
    tooltip_id: Option<&'static str>,
    tooltip_elapsed: f32,
    tooltip_seen_this_frame: bool,
}

impl FocusState {
    /// Prepares focus and tooltip-hover flags at the start of a layout frame.
    pub fn begin_frame(&mut self, pressed: bool, key_escape: bool) {
        self.just_focused = false;
        self.tooltip_seen_this_frame = false;
        if key_escape {
            self.active_id = None;
        }
        self.focused_kept_alive = !pressed;
    }

    /// Advances and returns the hover duration (in seconds) for tooltip `id`.
    pub fn track_tooltip_hover(&mut self, id: &'static str, dt: f32) -> f32 {
        self.tooltip_seen_this_frame = true;
        if self.tooltip_id == Some(id) {
            self.tooltip_elapsed += dt.max(0.0);
        } else {
            self.tooltip_id = Some(id);
            self.tooltip_elapsed = 0.0;
        }
        self.tooltip_elapsed
    }

    /// Requests focus for `id` (for example on click inside a text field).
    pub fn request_focus(&mut self, id: &'static str) {
        self.just_focused = self.active_id != Some(id);
        self.active_id = Some(id);
        self.focused_kept_alive = true;
    }

    /// Marks the currently focused input as still interacted with on this click.
    pub fn keep_alive(&mut self) {
        self.focused_kept_alive = true;
    }

    /// Clears focus manually.
    pub fn blur(&mut self) {
        self.active_id = None;
        self.just_focused = false;
    }

    /// Finalizes focus and tooltip-hover state after layout.
    pub fn end_frame(&mut self, pressed: bool) {
        if pressed && !self.focused_kept_alive {
            self.active_id = None;
        }
        if !self.tooltip_seen_this_frame {
            self.tooltip_id = None;
            self.tooltip_elapsed = 0.0;
        }
    }

    pub fn is_focused(&self, id: &str) -> bool {
        self.active_id == Some(id)
    }
}

/// Owned snapshot of a pending overlay so `UiContext` and `ClayLayoutScope` can drop before querying `Clay`.
#[derive(Debug, Clone)]
pub struct PendingOverlayOwned {
    pub clay_id: Id,
    pub field_id: &'static str,
    pub test_id: &'static str,
    pub kind: OverlayKind,
    pub value: String,
    pub placeholder: String,
    pub font_id: u16,
    pub font_size: u16,
    pub pad_x: u16,
    pub pad_y: u16,
    pub just_focused: bool,
}

/// Shared per-frame context passed to all `ui-kit` widget builders.
pub struct UiContext<'a> {
    pub input: InputState,
    pub theme: &'a Theme,
    pub meta: &'a mut MetaRegistry,
    pub focus: &'a mut FocusState,
    pub hide_focused_text: bool,
    pub read_only: bool,
    pub overlay_blocking: bool,
    pub in_overlay_layer: bool,
    pub overlay_child_consumed: bool,
    pub pending_overlay: Option<PendingOverlay<'a>>,
}

impl<'a> UiContext<'a> {
    pub fn new(
        input: InputState,
        theme: &'a Theme,
        meta: &'a mut MetaRegistry,
        focus: &'a mut FocusState,
    ) -> Self {
        Self {
            input,
            theme,
            meta,
            focus,
            hide_focused_text: true,
            read_only: false,
            overlay_blocking: false,
            in_overlay_layer: false,
            overlay_child_consumed: false,
            pending_overlay: None,
        }
    }

    /// Returns true if widgets in the current layer may respond to pointer interaction.
    pub fn can_interact(&self, bypass_readonly: bool) -> bool {
        (!self.read_only || bypass_readonly) && (self.in_overlay_layer || !self.overlay_blocking)
    }

    /// Returns true if an individual widget is enabled and allowed to interact in the current layer.
    pub(crate) fn is_interactive(&self, disabled: bool, bypass_readonly: bool) -> bool {
        !disabled && self.can_interact(bypass_readonly)
    }

    /// Runs `f` with `in_overlay_layer` temporarily enabled, restoring the prior flag afterward.
    pub(crate) fn with_overlay_layer<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let prev = self.in_overlay_layer;
        self.in_overlay_layer = true;
        let out = f(self);
        self.in_overlay_layer = prev;
        out
    }

    /// Registers metadata for a Clay element when provided.
    pub fn register_meta(&mut self, id: Id, meta: Option<ElementMeta>) {
        if let Some(m) = meta {
            self.meta.register(id.id.id, m);
        }
    }

    /// Registers a vector SVG icon to be rendered in place of a Clay element's rectangle.
    pub fn register_icon(&mut self, id: Id, icon: IconId) {
        self.meta.register_icon(id.id.id, icon);
    }

    /// Stores a pending native HTML input overlay to be resolved after Clay layout ends.
    pub fn set_pending_overlay(&mut self, overlay: PendingOverlay<'a>) {
        self.pending_overlay = Some(overlay);
    }

    /// Builds and records a [`PendingOverlay`] for a focused text-entry widget.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn register_text_overlay(
        &mut self,
        clay_id: Id,
        field_id: &'static str,
        meta: Option<ElementMeta>,
        kind: OverlayKind,
        value: &'a str,
        placeholder: &'a str,
        font_id: u16,
        font_size: u16,
        pad_x: u16,
        pad_y: u16,
    ) {
        let test_id = meta.map_or(field_id, |m| m.test_id);
        self.set_pending_overlay(PendingOverlay {
            clay_id,
            field_id,
            test_id,
            kind,
            value,
            placeholder,
            font_id,
            font_size,
            pad_x,
            pad_y,
            just_focused: self.focus.just_focused,
        });
    }

    /// Extracts an owned copy of any pending overlay so `UiContext` can drop before querying `Clay`.
    pub fn take_overlay_owned(&mut self) -> Option<PendingOverlayOwned> {
        self.pending_overlay.take().map(|ov| PendingOverlayOwned {
            clay_id: ov.clay_id,
            field_id: ov.field_id,
            test_id: ov.test_id,
            kind: ov.kind,
            value: ov.value.to_string(),
            placeholder: ov.placeholder.to_string(),
            font_id: ov.font_id,
            font_size: ov.font_size,
            pad_x: ov.pad_x,
            pad_y: ov.pad_y,
            just_focused: ov.just_focused,
        })
    }
}

/// Translates Clay's computed render commands into [`RenderSink`] calls.
pub fn emit_render_commands<'a>(
    commands: impl Iterator<Item = RenderCommand<'a, (), ()>>,
    meta: &MetaRegistry,
    sink: &mut impl RenderSink,
) {
    sink.clear();
    // Workaround for upstream `clay-layout 0.4.0` (`clay.h`): Clay sorts floating roots in
    // ascending `zIndex` order before emitting commands, but omits `.zIndex = root->zIndex` on
    // `CLAY_RENDER_COMMAND_TYPE_BORDER` (and `betweenChildren` border rects), leaving them at `0`.
    // Carry the active root's `z_index` forward so borders inside modals/dropdowns/toasts stay on
    // their floating layer instead of sinking behind the backdrop.
    let mut current_z: i16 = 0;
    for cmd in commands {
        let z = if cmd.z_index != 0 {
            current_z = cmd.z_index;
            cmd.z_index
        } else {
            current_z
        };
        match cmd.config {
            RenderCommandConfig::Rectangle(r) => {
                if let Some(icon) = meta.get_icon(cmd.id) {
                    sink.draw_icon(cmd.id, z, cmd.bounding_box, icon, r.color);
                } else {
                    sink.draw_rect(
                        cmd.id,
                        z,
                        cmd.bounding_box,
                        r.color,
                        r.corner_radii.into(),
                        meta.get(cmd.id),
                    );
                }
            }
            RenderCommandConfig::Border(b) => {
                sink.draw_border(
                    cmd.id,
                    z,
                    cmd.bounding_box,
                    BorderSpec {
                        color: b.color,
                        radii: b.corner_radii.into(),
                        left: b.width.left,
                        right: b.width.right,
                        top: b.width.top,
                        bottom: b.width.bottom,
                    },
                );
            }
            RenderCommandConfig::Text(t) => {
                sink.draw_text(
                    cmd.id,
                    z,
                    cmd.bounding_box,
                    t.text,
                    t.font_id,
                    t.font_size,
                    t.color,
                );
            }
            RenderCommandConfig::ScissorStart() => {
                sink.push_clip(cmd.bounding_box);
            }
            RenderCommandConfig::ScissorEnd() => {
                sink.pop_clip();
            }
            RenderCommandConfig::None()
            | RenderCommandConfig::Image(_)
            | RenderCommandConfig::Custom(_) => {}
        }
    }
}

/// Resolves any pending focused text overlay bounding box after `scope.end()` and notifies `sink`.
pub fn emit_text_overlay(
    clay: &Clay,
    pending_overlay: Option<&PendingOverlayOwned>,
    sink: &mut impl RenderSink,
) {
    let resolved_overlay = pending_overlay.and_then(|ov| {
        clay.bounding_box(ov.clay_id).map(|bbox| TextOverlaySpec {
            field_id: ov.field_id,
            test_id: ov.test_id,
            kind: ov.kind,
            bbox,
            value: ov.value.as_str(),
            placeholder: ov.placeholder.as_str(),
            font_id: ov.font_id,
            font_size: ov.font_size,
            pad_x: ov.pad_x,
            pad_y: ov.pad_y,
            just_focused: ov.just_focused,
        })
    });
    sink.sync_text_overlay(resolved_overlay);
}
