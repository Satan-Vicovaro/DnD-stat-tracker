use clay_layout::{ClayLayoutScope, Color, Declaration, fixed};

use crate::context::UiContext;

/// First-class vector SVG icon identifiers rendered natively by the host (`js_draw_icon`).
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconId {
    Sword = 1,
    Bow = 2,
    Arrow = 3,
    Shield = 4,
    Armor = 5,
    Shirt = 6,
    Backpack = 7,
    Wrench = 8,
    Flask = 9,
    Gem = 10,
    Package = 11,
    Grip = 12,
    ChevronRight = 13,
    ChevronDown = 14,
    Split = 15,
    Merge = 16,
    Edit = 17,
    Trash = 18,
    Coins = 19,
    Sparkles = 20,
    Check = 21,
    Plus = 22,
    Swap = 23,
    BarChart = 24,
    Heart = 25,
    Zap = 26,
    Flame = 27,
    Footprints = 28,
    ShieldAlert = 29,
    Sliders = 30,
    Hourglass = 31,
    Dice = 32,
    DieD4 = 33,
    DieD6 = 34,
    DieD8 = 35,
    DieD10 = 36,
    DieD12 = 37,
    DieD20 = 38,
}

impl IconId {
    pub const fn as_u16(self) -> u16 {
        self as u16
    }
}

/// Renders a crisp, loop-safe (`clay.id_index`) vector SVG icon tinted with `color`.
pub fn ui_icon<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id_prefix: &'static str,
    index: u32,
    icon: IconId,
    size: f32,
    color: Color,
) {
    let elem_id = clay.id_index(id_prefix, index);
    ctx.register_icon(elem_id, icon);
    let mut decl = Declaration::new();
    decl.id(elem_id)
        .layout()
        .width(fixed!(size))
        .height(fixed!(size))
        .end()
        .background_color(color);
    clay.with(&decl, |_| {});
}
