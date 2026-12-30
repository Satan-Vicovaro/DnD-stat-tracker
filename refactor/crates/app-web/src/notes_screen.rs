use clay_layout::{
    ClayLayoutScope, Declaration, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding},
};
use ui_kit::{
    context::{ElementMeta, UiContext},
    icons::{IconId, ui_icon},
    layout::ui_text_nowrap,
    theme::{FONT_SANS_BOLD, Tone},
};

pub const FIELD_NOTES_EDITOR: &str = "notes-editor";
pub const NOTES_HOST_CLAY_ID: &str = "notes-editor-slot";
const NOTES_MAX_WIDTH: f32 = 1080.0;
const NOTES_HEADER_ICON_SIZE: f32 = 20.0;

pub fn render_notes_screen<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
) {
    let t = ctx.theme;
    let purple = t.palette(Tone::Purple);

    let mut outer = Declaration::new();
    outer
        .id(clay.id("notes-screen-outer"))
        .layout()
        .width(grow!())
        .height(grow!())
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Center,
            LayoutAlignmentY::Top,
        ))
        .direction(LayoutDirection::TopToBottom)
        .end();

    clay.with(&outer, |clay| {
        let mut panel = Declaration::new();
        panel
            .id(clay.id("notes-panel"))
            .layout()
            .width(grow!(0.0, NOTES_MAX_WIDTH))
            .height(grow!())
            .padding(Padding::all(t.space_lg))
            .child_gap(t.space_md)
            .direction(LayoutDirection::TopToBottom)
            .end()
            .background_color(t.bg_panel)
            .corner_radius()
            .all(t.radius_md)
            .end()
            .border()
            .all_directions(t.border_thin)
            .color(t.border_subtle)
            .end();

        clay.with(&panel, |clay| {
            let mut header = Declaration::new();
            header
                .id(clay.id("notes-header"))
                .layout()
                .width(grow!())
                .child_gap(t.space_sm)
                .child_alignment(Alignment::new(
                    LayoutAlignmentX::Left,
                    LayoutAlignmentY::Center,
                ))
                .direction(LayoutDirection::LeftToRight)
                .end();

            clay.with(&header, |clay| {
                ui_icon(
                    clay,
                    ctx,
                    "notes-header-icon",
                    1,
                    IconId::Edit,
                    NOTES_HEADER_ICON_SIZE,
                    purple.text_bright,
                );
                ui_text_nowrap(clay, "Notatki", FONT_SANS_BOLD, t.font_lg, t.text_primary);
            });

            let slot_id = clay.id(NOTES_HOST_CLAY_ID);
            ctx.register_meta(slot_id, Some(ElementMeta::new(NOTES_HOST_CLAY_ID, "region")));
            let mut slot = Declaration::new();
            slot.id(slot_id)
                .layout()
                .width(grow!())
                .height(grow!())
                .end()
                .background_color(t.bg_sunken)
                .corner_radius()
                .all(t.radius_sm)
                .end()
                .border()
                .all_directions(t.border_thin)
                .color(t.border_subtle)
                .end();
            clay.with(&slot, |_| {});
        });
    });
}
