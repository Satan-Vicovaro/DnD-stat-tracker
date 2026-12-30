use std::cell::{Cell, RefCell};

use clay_layout::{Color, math::BoundingBox};
use ui_kit::{
    context::{
        BorderSpec, CornerRadiiSpec, ElementMeta, OverlayKind, RenderSink, TextOverlaySpec,
    },
    icons::IconId,
};

use crate::ShowcaseApp;

const OVERLAY_KIND_TEXT: i32 = 0;
const OVERLAY_KIND_PASSWORD: i32 = 1;
const OVERLAY_KIND_SEARCH: i32 = 2;
const OVERLAY_KIND_NUMBER: i32 = 3;
const OVERLAY_KIND_MULTILINE: i32 = 4;

fn str_ffi(s: &str) -> (*const u8, i32) {
    (s.as_ptr(), s.len() as i32)
}

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn js_clear();
    fn js_measure_text_width(ptr: *const u8, len: i32, font_id: u16, font_size: u16) -> f32;
    #[allow(clippy::too_many_arguments)]
    fn js_draw_rect(
        id: u32,
        z_index: i16,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
        tl: f32,
        tr: f32,
        bl: f32,
        br: f32,
        test_id_ptr: *const u8,
        test_id_len: i32,
        role_ptr: *const u8,
        role_len: i32,
    );
    #[allow(clippy::too_many_arguments)]
    fn js_draw_border(
        id: u32,
        z_index: i16,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
        tl: f32,
        tr: f32,
        bl: f32,
        br: f32,
        left: u16,
        right: u16,
        top: u16,
        bottom: u16,
    );
    #[allow(clippy::too_many_arguments)]
    fn js_draw_text(
        id: u32,
        z_index: i16,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        ptr: *const u8,
        len: i32,
        font_id: u16,
        font_size: u16,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
    );
    #[allow(clippy::too_many_arguments)]
    fn js_draw_icon(
        id: u32,
        z_index: i16,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        icon_id: u16,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
    );
    fn js_push_clip(x: f32, y: f32, w: f32, h: f32);
    fn js_pop_clip();
    fn js_ws_send(ptr: *const u8, len: i32);
    fn js_logout();
    #[allow(clippy::too_many_arguments)]
    fn js_sync_notes_editor(
        active: i32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        content_ptr: *const u8,
        content_len: i32,
        remote_rev: u32,
    );
    #[allow(clippy::too_many_arguments)]
    fn js_sync_text_overlay(
        active: i32,
        kind: i32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        field_ptr: *const u8,
        field_len: i32,
        test_ptr: *const u8,
        test_len: i32,
        val_ptr: *const u8,
        val_len: i32,
        ph_ptr: *const u8,
        ph_len: i32,
        font_id: u16,
        font_size: u16,
        pad_x: u16,
        pad_y: u16,
        just_focused: i32,
    );
}

struct JsSink;

impl RenderSink for JsSink {
    fn clear(&mut self) {
        // SAFETY: `js_clear` is a synchronous JS host import with no pointer arguments.
        unsafe { js_clear() };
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
        let ((tid_ptr, tid_len), (role_ptr, role_len)) = match meta {
            Some(m) => (str_ffi(m.test_id), str_ffi(m.role)),
            None => ((core::ptr::null(), 0), (core::ptr::null(), 0)),
        };
        // SAFETY: Borrowed `&str` slices remain valid for the duration of the synchronous JS call,
        // and the host decodes UTF-8 immediately without retaining pointers.
        unsafe {
            js_draw_rect(
                id,
                z_index,
                bbox.x,
                bbox.y,
                bbox.width,
                bbox.height,
                color.r,
                color.g,
                color.b,
                color.a,
                radii.top_left,
                radii.top_right,
                radii.bottom_left,
                radii.bottom_right,
                tid_ptr,
                tid_len,
                role_ptr,
                role_len,
            );
        }
    }

    fn draw_border(&mut self, id: u32, z_index: i16, bbox: BoundingBox, border: BorderSpec) {
        // SAFETY: `js_draw_border` takes only scalar coordinates and colors.
        unsafe {
            js_draw_border(
                id,
                z_index,
                bbox.x,
                bbox.y,
                bbox.width,
                bbox.height,
                border.color.r,
                border.color.g,
                border.color.b,
                border.color.a,
                border.radii.top_left,
                border.radii.top_right,
                border.radii.bottom_left,
                border.radii.bottom_right,
                border.left,
                border.right,
                border.top,
                border.bottom,
            );
        }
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
        let (ptr, len) = str_ffi(text);
        // SAFETY: `text` is valid UTF-8 for the synchronous duration of `js_draw_text`.
        unsafe {
            js_draw_text(
                id,
                z_index,
                bbox.x,
                bbox.y,
                bbox.width,
                bbox.height,
                ptr,
                len,
                font_id,
                font_size,
                color.r,
                color.g,
                color.b,
                color.a,
            );
        }
    }

    fn draw_icon(
        &mut self,
        id: u32,
        z_index: i16,
        bbox: BoundingBox,
        icon: IconId,
        color: Color,
    ) {
        // SAFETY: `js_draw_icon` takes only scalar coordinates, icon ID, and RGBA channels.
        unsafe {
            js_draw_icon(
                id,
                z_index,
                bbox.x,
                bbox.y,
                bbox.width,
                bbox.height,
                icon.as_u16(),
                color.r,
                color.g,
                color.b,
                color.a,
            );
        }
    }

    fn push_clip(&mut self, bbox: BoundingBox) {
        // SAFETY: `js_push_clip` takes only scalar coordinates.
        unsafe { js_push_clip(bbox.x, bbox.y, bbox.width, bbox.height) };
    }

    fn pop_clip(&mut self) {
        // SAFETY: `js_pop_clip` takes no arguments.
        unsafe { js_pop_clip() };
    }

    fn sync_text_overlay(&mut self, overlay: Option<TextOverlaySpec<'_>>) {
        match overlay {
            Some(ov) => {
                let kind_code = match ov.kind {
                    OverlayKind::Text => OVERLAY_KIND_TEXT,
                    OverlayKind::Password => OVERLAY_KIND_PASSWORD,
                    OverlayKind::Search => OVERLAY_KIND_SEARCH,
                    OverlayKind::Number => OVERLAY_KIND_NUMBER,
                    OverlayKind::Multiline => OVERLAY_KIND_MULTILINE,
                };
                let (field_ptr, field_len) = str_ffi(ov.field_id);
                let (test_ptr, test_len) = str_ffi(ov.test_id);
                let (val_ptr, val_len) = str_ffi(ov.value);
                let (ph_ptr, ph_len) = str_ffi(ov.placeholder);
                // SAFETY: All borrowed UTF-8 slices remain valid during the synchronous host call.
                // Note: `js_sync_text_overlay` may call `.focus()` on the overlay element; the host
                // must never synchronously re-enter `wasm_on_*` or `update` while `APP` is borrowed.
                unsafe {
                    js_sync_text_overlay(
                        1,
                        kind_code,
                        ov.bbox.x,
                        ov.bbox.y,
                        ov.bbox.width,
                        ov.bbox.height,
                        field_ptr,
                        field_len,
                        test_ptr,
                        test_len,
                        val_ptr,
                        val_len,
                        ph_ptr,
                        ph_len,
                        ov.font_id,
                        ov.font_size,
                        ov.pad_x,
                        ov.pad_y,
                        i32::from(ov.just_focused),
                    );
                }
            }
            // SAFETY: Inactive overlay passes `active = 0` and null/zero slice pairs, which the
            // host checks before reading memory.
            None => unsafe {
                js_sync_text_overlay(
                    0,
                    0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    core::ptr::null(),
                    0,
                    core::ptr::null(),
                    0,
                    core::ptr::null(),
                    0,
                    core::ptr::null(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                );
            },
        }
    }
}

thread_local! {
    // INVARIANT: Single-threaded Wasm host never synchronously re-enters exported functions
    // while `update()` holds `APP.borrow_mut()`.
    static APP: RefCell<Option<ShowcaseApp>> = const { RefCell::new(None) };
    static LAST_NOTES_REMOTE_REV: Cell<u64> = const { Cell::new(0) };
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm_alloc(len: i32) -> *mut u8 {
    if len <= 0 {
        return core::ptr::null_mut();
    }
    let buf = vec![0u8; len as usize].into_boxed_slice();
    Box::into_raw(buf) as *mut u8
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm_free(ptr: *mut u8, len: i32) {
    if ptr.is_null() || len <= 0 {
        return;
    }
    // SAFETY: Caller must pass a `(ptr, len)` pair previously returned by `wasm_alloc`
    // and free each allocation at most once.
    unsafe {
        let slice_ptr = core::ptr::slice_from_raw_parts_mut(ptr, len as usize);
        drop(Box::from_raw(slice_ptr));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm_on_text_input(
    field_ptr: *const u8,
    field_len: i32,
    text_ptr: *const u8,
    text_len: i32,
) {
    if field_ptr.is_null() || field_len <= 0 {
        return;
    }
    // SAFETY: Host allocates and populates valid Wasm linear memory ranges for `field_len`
    // and `text_len` bytes before invoking this export, with no concurrent mutation.
    let field_bytes = unsafe { core::slice::from_raw_parts(field_ptr, field_len as usize) };
    let text_bytes = if text_ptr.is_null() || text_len <= 0 {
        &[]
    } else {
        // SAFETY: Checked non-null and positive length; memory is valid per host ABI contract.
        unsafe { core::slice::from_raw_parts(text_ptr, text_len as usize) }
    };
    let Ok(field_id) = core::str::from_utf8(field_bytes) else {
        return;
    };
    let Ok(text) = core::str::from_utf8(text_bytes) else {
        return;
    };

    APP.with(|cell| {
        if let Some(app) = cell.borrow_mut().as_mut() {
            app.on_text_input(field_id, text);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm_on_key(code: i32) {
    APP.with(|cell| {
        if let Some(app) = cell.borrow_mut().as_mut() {
            app.on_key_code(code);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm_on_wheel(dx: f32, dy: f32) {
    APP.with(|cell| {
        if let Some(app) = cell.borrow_mut().as_mut() {
            app.on_wheel(dx, dy);
        }
    });
}

fn flush_host_side_effects() {
    let (outgoing, should_logout) = APP.with(|cell| {
        if let Some(app) = cell.borrow_mut().as_mut() {
            (app.take_outgoing_ws(), app.take_pending_logout())
        } else {
            (Vec::new(), false)
        }
    });

    for msg in outgoing {
        if let Ok(json) = serde_json::to_string(&msg) {
            let (ptr, len) = str_ffi(&json);
            // SAFETY: `json` is valid UTF-8 for the synchronous duration of `js_ws_send`,
            // and `APP` is not borrowed during the host call.
            unsafe { js_ws_send(ptr, len) };
        }
    }

    if should_logout {
        // SAFETY: `js_logout` takes no pointers and `APP` is not borrowed.
        unsafe { js_logout() };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm_on_ws_status(connected: i32) {
    APP.with(|cell| {
        if let Some(app) = cell.borrow_mut().as_mut() {
            app.on_ws_status(connected != 0);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm_on_ws_message(ptr: *const u8, len: i32) {
    if ptr.is_null() || len <= 0 {
        return;
    }
    // SAFETY: Host allocates and populates valid Wasm linear memory for `len` bytes
    // before invoking this export, with no concurrent mutation.
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len as usize) };
    let Ok(text) = core::str::from_utf8(bytes) else {
        return;
    };
    APP.with(|cell| {
        if let Some(app) = cell.borrow_mut().as_mut() {
            app.on_ws_message(text);
        }
    });
    flush_host_side_effects();
}

#[unsafe(no_mangle)]
pub extern "C" fn update(
    width: f32,
    height: f32,
    mouse_x: f32,
    mouse_y: f32,
    is_down: i32,
    delta_time: f32,
) {
    let notes_sync: Option<(BoundingBox, Option<String>, u64)> = APP.with(|cell| {
        let mut slot = cell.borrow_mut();
        let app = slot.get_or_insert_with(|| {
            ShowcaseApp::new(width, height, true, |text, font_id, font_size| {
                let (ptr, len) = str_ffi(text);
                // SAFETY: `text` is valid UTF-8 for the synchronous duration of the host call.
                unsafe { js_measure_text_width(ptr, len, font_id, font_size) }
            })
        });
        let mut sink = JsSink;
        let down = (is_down & 1) != 0;
        let explicit_press = (is_down & 2) != 0;
        app.update_frame(
            width,
            height,
            mouse_x,
            mouse_y,
            down,
            explicit_press,
            delta_time,
            &mut sink,
        );
        app.notes_editor_overlay().map(|(bbox, content, rev)| {
            let last_rev = LAST_NOTES_REMOTE_REV.with(Cell::get);
            let payload = if rev != last_rev {
                LAST_NOTES_REMOTE_REV.with(|c| c.set(rev));
                Some(content.to_string())
            } else {
                None
            };
            (bbox, payload, rev)
        })
    });
    match notes_sync {
        Some((bbox, Some(content), rev)) => {
            let (ptr, len) = str_ffi(&content);
            // SAFETY: `content` is valid UTF-8 for the synchronous duration of
            // `js_sync_notes_editor`, and `APP` is not borrowed.
            unsafe {
                js_sync_notes_editor(
                    1,
                    bbox.x,
                    bbox.y,
                    bbox.width,
                    bbox.height,
                    ptr,
                    len,
                    rev as u32,
                );
            }
        }
        Some((bbox, None, rev)) => {
            // SAFETY: `content_ptr` is null with `content_len = 0` when `remote_rev` is unchanged;
            // the JS host only reads memory when `remote_rev` differs from its last applied rev.
            unsafe {
                js_sync_notes_editor(
                    1,
                    bbox.x,
                    bbox.y,
                    bbox.width,
                    bbox.height,
                    core::ptr::null(),
                    0,
                    rev as u32,
                );
            }
        }
        None => {
            // SAFETY: Inactive overlay passes `active = 0` and null/zero slice pairs.
            unsafe {
                js_sync_notes_editor(0, 0.0, 0.0, 0.0, 0.0, core::ptr::null(), 0, 0);
            }
        }
    }
    flush_host_side_effects();
}
