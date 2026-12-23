use clay_layout::{
    Clay, Color,
    math::{BoundingBox, Dimensions, Vector2},
};

use crate::{
    context::{
        BorderSpec, CornerRadiiSpec, ElementMeta, FocusState, InputState, MetaRegistry,
        OverlayKind, PendingOverlayOwned, RenderSink, TextOverlaySpec, emit_text_overlay,
    },
    icons::IconId,
    theme::Theme,
};

#[derive(Debug, Clone)]
pub struct RecordedRect {
    pub id: u32,
    pub z_index: i16,
    pub bbox: BoundingBox,
    pub color: Color,
    pub radii: CornerRadiiSpec,
    pub meta: Option<ElementMeta>,
}

#[derive(Debug, Clone)]
pub struct RecordedBorder {
    pub id: u32,
    pub z_index: i16,
    pub bbox: BoundingBox,
    pub border: BorderSpec,
}

#[derive(Debug, Clone)]
pub struct RecordedText {
    pub id: u32,
    pub z_index: i16,
    pub bbox: BoundingBox,
    pub text: String,
    pub font_id: u16,
    pub font_size: u16,
    pub color: Color,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordedOverlay {
    pub field_id: &'static str,
    pub test_id: &'static str,
    pub kind: OverlayKind,
    pub bbox: BoundingBox,
    pub value: String,
    pub placeholder: String,
    pub font_id: u16,
    pub font_size: u16,
    pub pad_x: u16,
    pub pad_y: u16,
    pub just_focused: bool,
}

#[derive(Debug, Clone)]
pub struct RecordedIcon {
    pub id: u32,
    pub z_index: i16,
    pub bbox: BoundingBox,
    pub icon: IconId,
    pub color: Color,
}

/// In-memory [`RenderSink`] for deterministic Rust unit tests of Clay UI trees.
#[derive(Debug, Default)]
pub struct HeadlessSink {
    pub rects: Vec<RecordedRect>,
    pub borders: Vec<RecordedBorder>,
    pub texts: Vec<RecordedText>,
    pub icons: Vec<RecordedIcon>,
    pub clip_pushes: Vec<BoundingBox>,
    pub clip_depth: i32,
    pub overlay: Option<RecordedOverlay>,
}

impl HeadlessSink {
    pub fn has_icon(&self, icon: IconId) -> bool {
        self.icons.iter().any(|i| i.icon == icon)
    }
    pub fn find_rect(&self, test_id: &str) -> Option<&RecordedRect> {
        self.rects
            .iter()
            .find(|r| r.meta.is_some_and(|m| m.test_id == test_id))
    }

    pub fn has_test_id(&self, test_id: &str) -> bool {
        self.find_rect(test_id).is_some()
    }

    pub fn bbox_of(&self, test_id: &str) -> BoundingBox {
        let Some(rect) = self.find_rect(test_id) else {
            panic!("missing element with test_id='{test_id}'");
        };
        rect.bbox
    }

    pub fn center_of(&self, test_id: &str) -> (f32, f32) {
        let b = self.bbox_of(test_id);
        (b.x + b.width * 0.5, b.y + b.height * 0.5)
    }

    pub fn role_of(&self, test_id: &str) -> Option<&'static str> {
        self.find_rect(test_id).and_then(|r| r.meta.map(|m| m.role))
    }

    pub fn has_text(&self, needle: &str) -> bool {
        self.texts.iter().any(|t| t.text == needle)
    }

    pub fn has_text_containing(&self, needle: &str) -> bool {
        self.texts.iter().any(|t| t.text.contains(needle))
    }

    pub fn active_overlay(&self) -> Option<&RecordedOverlay> {
        self.overlay.as_ref()
    }
}

impl RenderSink for HeadlessSink {
    fn clear(&mut self) {
        self.rects.clear();
        self.borders.clear();
        self.texts.clear();
        self.icons.clear();
        self.clip_pushes.clear();
        self.clip_depth = 0;
        self.overlay = None;
    }

    fn draw_rect(
        &mut self,
        id: u32,
        z_index: i16,
        bbox: BoundingBox,
        color: Color,
        radii: CornerRadiiSpec,
        meta: Option<ElementMeta>,
    ) {
        self.rects.push(RecordedRect {
            id,
            z_index,
            bbox,
            color,
            radii,
            meta,
        });
    }

    fn draw_border(&mut self, id: u32, z_index: i16, bbox: BoundingBox, border: BorderSpec) {
        self.borders.push(RecordedBorder {
            id,
            z_index,
            bbox,
            border,
        });
    }

    fn draw_text(
        &mut self,
        id: u32,
        z_index: i16,
        bbox: BoundingBox,
        text: &str,
        font_id: u16,
        font_size: u16,
        color: Color,
    ) {
        self.texts.push(RecordedText {
            id,
            z_index,
            bbox,
            text: text.to_string(),
            font_id,
            font_size,
            color,
        });
    }

    fn draw_icon(
        &mut self,
        id: u32,
        z_index: i16,
        bbox: BoundingBox,
        icon: IconId,
        color: Color,
    ) {
        self.icons.push(RecordedIcon {
            id,
            z_index,
            bbox,
            icon,
            color,
        });
    }

    fn push_clip(&mut self, bbox: BoundingBox) {
        self.clip_pushes.push(bbox);
        self.clip_depth += 1;
    }

    fn pop_clip(&mut self) {
        self.clip_depth -= 1;
    }

    fn sync_text_overlay(&mut self, overlay: Option<TextOverlaySpec<'_>>) {
        self.overlay = overlay.map(|ov| RecordedOverlay {
            field_id: ov.field_id,
            test_id: ov.test_id,
            kind: ov.kind,
            bbox: ov.bbox,
            value: ov.value.to_string(),
            placeholder: ov.placeholder.to_string(),
            font_id: ov.font_id,
            font_size: ov.font_size,
            pad_x: ov.pad_x,
            pad_y: ov.pad_y,
            just_focused: ov.just_focused,
        });
    }
}

const MONO_CHAR_WIDTH_FACTOR: f32 = 0.62;
const SANS_CHAR_WIDTH_FACTOR: f32 = 0.56;

/// Deterministic character-count text measurement shared by headless Rust test harnesses.
pub fn measure_text_approx(
    text: &str,
    font_id: u16,
    font_size: u16,
    line_height_mult: f32,
) -> Dimensions {
    let char_factor = if font_id == crate::theme::FONT_MONO {
        MONO_CHAR_WIDTH_FACTOR
    } else {
        SANS_CHAR_WIDTH_FACTOR
    };
    Dimensions::new(
        text.chars().count() as f32 * f32::from(font_size) * char_factor,
        f32::from(font_size) * line_height_mult,
    )
}

/// Deterministic test harness that drives Clay frames against [`HeadlessSink`].
pub struct HeadlessHarness {
    pub clay: Clay,
    pub theme: Theme,
    pub meta: MetaRegistry,
    pub focus: FocusState,
    pub sink: HeadlessSink,
    pub width: f32,
    pub height: f32,
    prev_down: bool,
}

impl HeadlessHarness {
    pub fn new(width: f32, height: f32) -> Self {
        let theme = Theme::default();
        let line_height_mult = theme.line_height_mult;
        let mut clay = Clay::new(Dimensions::new(width, height));
        clay.set_measure_text_function(move |text, cfg| {
            measure_text_approx(text, cfg.font_id, cfg.font_size, line_height_mult)
        });
        Self {
            clay,
            theme,
            meta: MetaRegistry::default(),
            focus: FocusState::default(),
            sink: HeadlessSink::default(),
            width,
            height,
            prev_down: false,
        }
    }

    pub fn prepare_frame(&mut self, mut input: InputState) -> InputState {
        input.width = self.width;
        input.height = self.height;
        input.pressed = input.down && !self.prev_down;
        self.prev_down = input.down;

        self.clay
            .set_layout_dimensions(Dimensions::new(self.width, self.height));
        self.clay
            .pointer_state(Vector2::new(input.mouse_x, input.mouse_y), input.down);

        self.meta.clear();
        self.focus.begin_frame(input.pressed, input.key_escape);
        input
    }

    pub fn finish_frame(&mut self, pressed: bool, pending: Option<PendingOverlayOwned>) {
        emit_text_overlay(&self.clay, pending.as_ref(), &mut self.sink);
        self.focus.end_frame(pressed);
    }
}

/// Executes one headless Clay frame inline in the caller's stack scope.
#[macro_export]
macro_rules! harness_frame {
    ($h:expr, $input:expr, |$clay:ident, $ctx:ident| $body:block) => {{
        let _prepared_input = $h.prepare_frame($input);
        let _pending_ov = {
            let mut $ctx = $crate::context::UiContext::new(
                _prepared_input,
                &$h.theme,
                &mut $h.meta,
                &mut $h.focus,
            );
            let mut $clay = $h.clay.begin::<(), ()>();
            $body
            let _ov = $ctx.take_overlay_owned();
            let _cmds = $clay.end();
            $crate::context::emit_render_commands(_cmds, $ctx.meta, &mut $h.sink);
            _ov
        };
        $h.finish_frame(_prepared_input.pressed, _pending_ov);
    }};
}

/// Runs a single non-pressed frame at `(x, y)`.
#[macro_export]
macro_rules! harness_idle_at {
    ($h:expr, $x:expr, $y:expr, |$clay:ident, $ctx:ident| $body:block) => {
        $crate::harness_frame!(
            $h,
            $crate::context::InputState {
                mouse_x: $x,
                mouse_y: $y,
                down: false,
                dt: 0.016,
                ..$crate::context::InputState::default()
            },
            |$clay, $ctx| $body
        )
    };
}

/// Simulates hover -> press -> release at `(x, y)`.
#[macro_export]
macro_rules! harness_click_at {
    ($h:expr, $x:expr, $y:expr, |$clay:ident, $ctx:ident| $body:block) => {{
        $crate::harness_frame!(
            $h,
            $crate::context::InputState {
                mouse_x: $x,
                mouse_y: $y,
                down: false,
                dt: 0.016,
                ..$crate::context::InputState::default()
            },
            |$clay, $ctx| $body
        );
        $crate::harness_frame!(
            $h,
            $crate::context::InputState {
                mouse_x: $x,
                mouse_y: $y,
                down: true,
                dt: 0.016,
                ..$crate::context::InputState::default()
            },
            |$clay, $ctx| $body
        );
        $crate::harness_frame!(
            $h,
            $crate::context::InputState {
                mouse_x: $x,
                mouse_y: $y,
                down: false,
                dt: 0.016,
                ..$crate::context::InputState::default()
            },
            |$clay, $ctx| $body
        );
    }};
}
