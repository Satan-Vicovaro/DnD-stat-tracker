use clay_layout::{Declaration, fixed, grow, layout::LayoutDirection, text::TextConfig};

use crate::{
    context::{ElementMeta, InputState, OverlayKind},
    controls::{
        ButtonConfig, CheckboxConfig, ChoiceOption, SliderConfig, SliderState, ToggleConfig,
        ToggleState, ui_button, ui_checkbox, ui_radio_group, ui_segmented_control, ui_slider,
        ui_toggle,
    },
    display::{
        AlertConfig, BarSegment, EmptyStateConfig, ProgressBarConfig, TableCell, TableColumn,
        TableConfig, TableRow, ui_alert, ui_empty_state, ui_progress_bar, ui_segmented_bar,
        ui_table,
    },
    harness_click_at, harness_frame, harness_idle_at,
    inputs::{
        SelectConfig, SelectState, StepperAction, StepperConfig, StepperSize, TextAreaConfig,
        TextInputConfig, ui_select, ui_stepper, ui_text_area, ui_text_input,
    },
    layout::{ScrollAreaConfig, ScrollState, ui_scroll_area},
    overlays::{
        AccordionConfig, ModalConfig, ModalSize, RadialMenuConfig, RadialMenuState,
        RadialOption, TabItem, TabStyle, TabsConfig, ToastQueue, ToastView, TooltipBoxConfig,
        TooltipPlacement, TooltipRow, ui_accordion, ui_modal, ui_radial_menu, ui_tabs,
        ui_toast_viewport, ui_tooltip_box,
    },
    testing::HeadlessHarness,
    theme::Tone,
};

#[test]
fn button_click_disabled_and_readonly() {
    let mut h = HeadlessHarness::new(800.0, 600.0);
    let mut clicks = 0usize;
    let mut disabled = false;
    let mut read_only = false;

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            $x.read_only = read_only;
            let cfg = ButtonConfig {
                meta: Some(ElementMeta::new("btn-test", "button")),
                disabled,
                ..ButtonConfig::new("btn-id", "Kliknij")
            };
            if ui_button(&mut $c, &mut $x, &cfg) {
                clicks += 1;
            }
        }};
    }

    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    assert_eq!(h.sink.role_of("btn-test"), Some("button"));
    let (bx, by) = h.sink.center_of("btn-test");

    harness_click_at!(h, bx, by, |c, x| {
        scene!(c, x);
    });
    assert_eq!(clicks, 1);

    disabled = true;
    harness_click_at!(h, bx, by, |c, x| {
        scene!(c, x);
    });
    assert_eq!(clicks, 1);

    disabled = false;
    read_only = true;
    harness_click_at!(h, bx, by, |c, x| {
        scene!(c, x);
    });
    assert_eq!(clicks, 1);
}

#[test]
fn checkbox_and_toggle_update_state() {
    let mut h = HeadlessHarness::new(800.0, 600.0);
    let mut checked = false;
    let mut toggle = ToggleState::new(false);

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            let mut root = Declaration::new();
            root.layout()
                .width(grow!())
                .direction(LayoutDirection::TopToBottom)
                .child_gap(8)
                .end();
            $c.with(&root, |clay| {
                if ui_checkbox(
                    clay,
                    &mut $x,
                    &CheckboxConfig {
                        id: "cb",
                        label: "Opcja",
                        checked,
                        disabled: false,
                        tone: Tone::Emerald,
                        meta: Some(ElementMeta::new("cb-test", "checkbox")),
                    },
                ) {
                    checked = !checked;
                }
                ui_toggle(
                    clay,
                    &mut $x,
                    &ToggleConfig {
                        id: "tg",
                        label: Some("Przełącznik"),
                        disabled: false,
                        bypass_readonly: false,
                        tone: Tone::Primary,
                        meta: Some(ElementMeta::new("tg-test", "switch")),
                    },
                    &mut toggle,
                );
            });
        }};
    }

    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    let (cx, cy) = h.sink.center_of("cb-test");
    harness_click_at!(h, cx, cy, |c, x| {
        scene!(c, x);
    });
    assert!(checked);

    let (tx, ty) = h.sink.center_of("tg-test");
    harness_click_at!(h, tx, ty, |c, x| {
        scene!(c, x);
    });
    assert!(toggle.on);

    toggle.tick(0.5);
    assert!((toggle.anim - 1.0).abs() < 0.01);
}

#[test]
fn radio_and_segmented_controls_select_options() {
    let mut h = HeadlessHarness::new(800.0, 600.0);
    let mut radio_sel = 0usize;
    let mut seg_sel = 0usize;

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            let radio_opts = [
                ChoiceOption {
                    label: "Pierwsza",
                    meta: Some(ElementMeta::new("rad-0", "radio")),
                },
                ChoiceOption {
                    label: "Druga",
                    meta: Some(ElementMeta::new("rad-1", "radio")),
                },
            ];
            let seg_opts = [
                ChoiceOption {
                    label: "Fizyczne",
                    meta: Some(ElementMeta::new("seg-0", "radio")),
                },
                ChoiceOption {
                    label: "Magiczne",
                    meta: Some(ElementMeta::new("seg-1", "radio")),
                },
            ];
            let mut col = Declaration::new();
            col.layout()
                .width(fixed!(320.0))
                .direction(LayoutDirection::TopToBottom)
                .child_gap(12)
                .end();
            $c.with(&col, |clay| {
                if let Some(i) =
                    ui_radio_group(clay, &mut $x, "rg", &radio_opts, radio_sel, false)
                {
                    radio_sel = i;
                }
                if let Some(i) = ui_segmented_control(
                    clay,
                    &mut $x,
                    "sg",
                    &seg_opts,
                    seg_sel,
                    Tone::Amber,
                    false,
                ) {
                    seg_sel = i;
                }
            });
        }};
    }

    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    let (rx, ry) = h.sink.center_of("rad-1");
    harness_click_at!(h, rx, ry, |c, x| {
        scene!(c, x);
    });
    assert_eq!(radio_sel, 1);

    let (sx, sy) = h.sink.center_of("seg-1");
    harness_click_at!(h, sx, sy, |c, x| {
        scene!(c, x);
    });
    assert_eq!(seg_sel, 1);
}

#[test]
fn slider_drag_clamps_value() {
    let mut h = HeadlessHarness::new(800.0, 600.0);
    let mut slider = SliderState {
        value: 0.25,
        dragging: false,
    };
    let cfg = SliderConfig {
        track_id: "sl-track",
        fill_id: "sl-fill",
        width: 200.0,
        height: 20.0,
        tone: Tone::Emerald,
        disabled: false,
        meta: Some(ElementMeta::new("slider", "slider")),
    };

    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        ui_slider(&mut c, &mut x, &cfg, &mut slider);
    });
    let bbox = h.sink.bbox_of("slider");
    let y = bbox.y + bbox.height * 0.5;
    let x75 = bbox.x + bbox.width * 0.75;

    harness_frame!(
        h,
        InputState {
            mouse_x: x75,
            mouse_y: y,
            down: false,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            ui_slider(&mut c, &mut x, &cfg, &mut slider);
        }
    );
    harness_frame!(
        h,
        InputState {
            mouse_x: x75,
            mouse_y: y,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            ui_slider(&mut c, &mut x, &cfg, &mut slider);
        }
    );
    assert!((slider.value - 0.75).abs() < 0.02);
}

#[test]
fn text_input_and_textarea_emit_overlay_and_clear() {
    let mut h = HeadlessHarness::new(800.0, 600.0);
    let mut text = String::from("Żółty");
    let notes = String::from("Linia 1\nLinia 2");

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            let mut clear_hit = false;
            let mut col = Declaration::new();
            col.layout()
                .width(fixed!(320.0))
                .direction(LayoutDirection::TopToBottom)
                .child_gap(12)
                .end();
            $c.with(&col, |clay| {
                let res = ui_text_input(
                    clay,
                    &mut $x,
                    &TextInputConfig {
                        clear_btn: Some(("inp-clr", ElementMeta::new("inp-clr", "button"))),
                        meta: Some(ElementMeta::new("inp", "textbox")),
                        kind: OverlayKind::Search,
                        ..TextInputConfig::new("inp", text.as_str(), "Szukaj...")
                    },
                );
                if res.cleared {
                    clear_hit = true;
                }
                ui_text_area(
                    clay,
                    &mut $x,
                    &TextAreaConfig {
                        meta: Some(ElementMeta::new("ta", "textbox")),
                        ..TextAreaConfig::new("ta", notes.as_str(), "Opis...")
                    },
                );
            });
            clear_hit
        }};
    }

    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    let (ix, iy) = h.sink.center_of("inp");
    harness_click_at!(h, ix, iy, |c, x| {
        scene!(c, x);
    });

    let ov = h.sink.active_overlay();
    assert!(ov.is_some());
    if let Some(ov) = ov {
        assert_eq!(ov.kind, OverlayKind::Search);
        assert_eq!(ov.value, "Żółty");
    }

    let (cx, cy) = h.sink.center_of("inp-clr");
    let cleared_now;
    harness_idle_at!(h, cx, cy, |c, x| {
        let _ = scene!(c, x);
    });
    harness_frame!(
        h,
        InputState {
            mouse_x: cx,
            mouse_y: cy,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            cleared_now = scene!(c, x);
        }
    );
    assert!(cleared_now);
    text.clear();
    assert!(text.is_empty());

    let (tx, ty) = h.sink.center_of("ta");
    harness_click_at!(h, tx, ty, |c, x| {
        scene!(c, x);
    });
    let ta_ov = h.sink.active_overlay();
    assert!(ta_ov.is_some());
    if let Some(ov) = ta_ov {
        assert_eq!(ov.kind, OverlayKind::Multiline);
    }

    harness_frame!(
        h,
        InputState {
            key_escape: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    assert!(h.sink.active_overlay().is_none());
}

#[test]
fn stepper_and_select_dropdown_interact() {
    let mut h = HeadlessHarness::new(800.0, 600.0);
    let mut count = 5i32;
    let mut sel = SelectState::default();
    let mut selected = 0usize;

    macro_rules! scene {
        ($c:ident, $x:ident, $val_str:expr) => {{
            let opts = [
                ChoiceOption {
                    label: "Miecz",
                    meta: Some(ElementMeta::new("opt-0", "option")),
                },
                ChoiceOption {
                    label: "Łuk",
                    meta: Some(ElementMeta::new("opt-1", "option")),
                },
            ];
            let mut delta = 0i32;
            let mut col = Declaration::new();
            col.layout()
                .width(fixed!(260.0))
                .direction(LayoutDirection::TopToBottom)
                .child_gap(16)
                .end();
            $c.with(&col, |clay| {
                match ui_stepper(
                    clay,
                    &mut $x,
                    &StepperConfig {
                        id: "step",
                        value_text: $val_str,
                        can_decrement: count > 0,
                        can_increment: count < 10,
                        editable: true,
                        disabled: false,
                        size: StepperSize::Md,
                        tone: Tone::Amber,
                        dec_meta: Some(ElementMeta::new("step-dec", "button")),
                        val_meta: Some(ElementMeta::new("step-val", "spinbutton")),
                        inc_meta: Some(ElementMeta::new("step-inc", "button")),
                    },
                ) {
                    StepperAction::Decrement => delta = -1,
                    StepperAction::Increment => delta = 1,
                    StepperAction::None | StepperAction::FocusInput => {}
                }
                if let Some(i) = ui_select(
                    clay,
                    &mut $x,
                    &SelectConfig {
                        id: "sel",
                        options: &opts,
                        selected,
                        width: grow!(),
                        disabled: false,
                        meta: Some(ElementMeta::new("sel-trig", "combobox")),
                    },
                    &mut sel,
                ) {
                    selected = i;
                }
            });
            delta
        }};
    }

    let s5 = count.to_string();
    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x, s5.as_str());
    });
    let (inc_x, inc_y) = h.sink.center_of("step-inc");
    let d;
    harness_idle_at!(h, inc_x, inc_y, |c, x| {
        let _ = scene!(c, x, s5.as_str());
    });
    harness_frame!(
        h,
        InputState {
            mouse_x: inc_x,
            mouse_y: inc_y,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            d = scene!(c, x, s5.as_str());
        }
    );
    assert_eq!(d, 1);
    count += d;
    assert_eq!(count, 6);

    let s6 = count.to_string();
    let (sx, sy) = h.sink.center_of("sel-trig");
    harness_click_at!(h, sx, sy, |c, x| {
        scene!(c, x, s6.as_str());
    });
    assert!(sel.open);
    assert!(h.sink.has_test_id("opt-1"));

    let (ox, oy) = h.sink.center_of("opt-1");
    harness_click_at!(h, ox, oy, |c, x| {
        scene!(c, x, s6.as_str());
    });
    assert!(!sel.open);
    assert_eq!(selected, 1);
}

#[test]
fn tabs_accordion_table_scroll_and_display() {
    let mut h = HeadlessHarness::new(800.0, 600.0);
    let mut tab = 0usize;
    let mut acc_open = false;
    let mut scroll = ScrollState::default();
    let mut alert_dismissed = false;
    let mut empty_clicked = false;
    let mut clicked_row = None;

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            let tab_items = [
                TabItem::new("Karta", Tone::Amber, Some(ElementMeta::new("t-0", "tab"))),
                TabItem::new("Sklep", Tone::Emerald, Some(ElementMeta::new("t-1", "tab"))),
            ];
            let cols = [
                TableColumn {
                    header: "Karta",
                    width: fixed!(80.0),
                    align_right: false,
                },
                TableColumn {
                    header: "Akcja",
                    width: grow!(),
                    align_right: false,
                },
            ];
            let r0 = [
                TableCell::badge("10+", Tone::Amber),
                TableCell::text("Cios Krytyczny"),
            ];
            let r1 = [
                TableCell::badge("5+", Tone::Neutral),
                TableCell::text("Szybkie Cięcie"),
            ];
            let r2 = [
                TableCell::badge("2+", Tone::Neutral),
                TableCell::text("Pchnięcie"),
            ];
            let rows = [
                TableRow {
                    cells: &r0,
                    highlight_tone: Some(Tone::Amber),
                    meta: Some(ElementMeta::new("row-0", "row")),
                },
                TableRow {
                    cells: &r1,
                    highlight_tone: None,
                    meta: Some(ElementMeta::new("row-1", "row")),
                },
                TableRow {
                    cells: &r2,
                    highlight_tone: None,
                    meta: Some(ElementMeta::new("row-2", "row")),
                },
            ];
            let segs = [
                BarSegment {
                    ratio: 0.4,
                    tone: Tone::Emerald,
                },
                BarSegment {
                    ratio: 0.2,
                    tone: Tone::Rose,
                },
            ];

            let mut root = Declaration::new();
            root.layout()
                .width(fixed!(500.0))
                .height(fixed!(500.0))
                .direction(LayoutDirection::TopToBottom)
                .child_gap(8)
                .end();
            $c.with(&root, |clay| {
                if let Some(i) = ui_tabs(
                    clay,
                    &mut $x,
                    &TabsConfig {
                        id: "tabs",
                        items: &tab_items,
                        selected: tab,
                        style: TabStyle::Pills,
                        bypass_readonly: true,
                    },
                ) {
                    tab = i;
                }
                ui_accordion(
                    clay,
                    &mut $x,
                    &AccordionConfig {
                        id: "acc",
                        title: "Rozwiń",
                        subtitle: None,
                        badge: Some(("2", Tone::Sky)),
                        tone: Tone::Sky,
                        bypass_readonly: true,
                        header_meta: Some(ElementMeta::new("acc-hdr", "button")),
                    },
                    &mut acc_open,
                    |clay, x| {
                        ui_progress_bar(
                            clay,
                            x,
                            &ProgressBarConfig {
                                id: "pb",
                                label: Some("HP"),
                                value_text: Some("10/20"),
                                ratio: 0.5,
                                tone: Tone::Emerald,
                                height: 10.0,
                                meta: Some(ElementMeta::new("pb", "progressbar")),
                            },
                        );
                    },
                );
                ui_segmented_bar(clay, &mut $x, "sb", &segs, 10.0, None);
                if ui_alert(
                    clay,
                    &mut $x,
                    &AlertConfig {
                        id: "al",
                        title: "Uwaga",
                        message: Some("Test"),
                        tone: Tone::Rose,
                        dismissible: true,
                        dismiss_meta: Some(ElementMeta::new("al-x", "button")),
                        meta: Some(ElementMeta::new("al", "alert")),
                    },
                ) {
                    alert_dismissed = true;
                }
                if ui_empty_state(
                    clay,
                    &mut $x,
                    &EmptyStateConfig {
                        id: "em",
                        title: "Pusto",
                        description: "Brak wyników",
                        action_label: Some("Resetuj"),
                        action_tone: Tone::Amber,
                        action_meta: Some(ElementMeta::new("em-cta", "button")),
                        meta: None,
                    },
                ) {
                    empty_clicked = true;
                }
                ui_scroll_area(
                    clay,
                    &mut $x,
                    &ScrollAreaConfig::new("scr", fixed!(60.0)),
                    &mut scroll,
                    |clay, x| {
                        if let Some(r) = ui_table(
                            clay,
                            x,
                            &TableConfig {
                                id: "tbl",
                                columns: &cols,
                                rows: &rows,
                                selected_row: clicked_row,
                                clickable: true,
                                meta: Some(ElementMeta::new("tbl", "table")),
                            },
                        ) {
                            clicked_row = Some(r);
                        }
                    },
                );
            });
        }};
    }

    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    scroll.sync_metrics(&h.clay);
    assert!(scroll.content_h > scroll.viewport_h);

    let (tx, ty) = h.sink.center_of("t-1");
    harness_click_at!(h, tx, ty, |c, x| {
        scene!(c, x);
    });
    assert_eq!(tab, 1);

    let (ax, ay) = h.sink.center_of("acc-hdr");
    harness_click_at!(h, ax, ay, |c, x| {
        scene!(c, x);
    });
    assert!(acc_open);
    assert!(h.sink.has_text("10/20"));

    let (rx, ry) = h.sink.center_of("row-0");
    harness_click_at!(h, rx, ry, |c, x| {
        scene!(c, x);
    });
    assert_eq!(clicked_row, Some(0));

    let (dx, dy) = h.sink.center_of("al-x");
    harness_click_at!(h, dx, dy, |c, x| {
        scene!(c, x);
    });
    assert!(alert_dismissed);

    let (ex, ey) = h.sink.center_of("em-cta");
    harness_click_at!(h, ex, ey, |c, x| {
        scene!(c, x);
    });
    assert!(empty_clicked);

    let tbl_box = h.sink.bbox_of("tbl");
    harness_idle_at!(h, tbl_box.x + 10.0, tbl_box.y + 10.0, |c, x| {
        scene!(c, x);
    });
    assert!(scroll.apply_wheel(&h.clay, 20.0));
    assert!(scroll.offset_y > 0.0);
}

#[test]
fn tooltip_modal_toast_and_radial_menu() {
    let mut h = HeadlessHarness::new(800.0, 600.0);
    let mut modal_open = false;
    let mut bg_clicks = 0usize;
    let mut toasts = ToastQueue::default();
    toasts.push("Zapisano!", Tone::Emerald, 1.0);
    let mut radial = RadialMenuState::default();

    const RAD_OPTS: &[RadialOption] = &[
        RadialOption {
            label: "Atak",
            meta: ElementMeta::new("rad-atk", "menuitem"),
        },
        RadialOption {
            label: "Obrona",
            meta: ElementMeta::new("rad-def", "menuitem"),
        },
    ];
    let rad_cfg = RadialMenuConfig {
        trigger_id: "rad-trig",
        option_prefix: "rad-opt",
        default_label: "Akcja",
        options: RAD_OPTS,
        trigger_size: 64.0,
        option_size: 52.0,
        radius: 80.0,
        anim_speed: 6.0,
        z_index: 20,
        stage_padding: 12.0,
        trigger_meta: Some(ElementMeta::new("rad-trig", "button")),
    };

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            let tt_rows = [TooltipRow {
                label: "Baza",
                value: "10",
                tone: Tone::Emerald,
            }];
            $x.overlay_blocking = modal_open;
            let mut root = Declaration::new();
            root.layout()
                .width(grow!())
                .height(grow!())
                .direction(LayoutDirection::TopToBottom)
                .child_gap(12)
                .end();
            $c.with(&root, |clay| {
                if ui_button(
                    clay,
                    &mut $x,
                    &ButtonConfig {
                        meta: Some(ElementMeta::new("bg-btn", "button")),
                        ..ButtonConfig::new("bg-btn", "Tło")
                    },
                ) {
                    bg_clicks += 1;
                }
                ui_tooltip_box(
                    clay,
                    &mut $x,
                    &TooltipBoxConfig {
                        id: "tt",
                        tooltip_title: "Szczegóły",
                        rows: &tt_rows,
                        placement: TooltipPlacement::Below,
                        meta: Some(ElementMeta::new("tt-host", "region")),
                        popup_meta: Some(ElementMeta::new("tt-pop", "tooltip")),
                    },
                    |clay, _| {
                        clay.text("Najedź", TextConfig::new().font_size(14).end());
                    },
                );
                ui_radial_menu(clay, &mut $x, &rad_cfg, &mut radial);
            });

            if modal_open {
                let close = ui_modal(
                    &mut $c,
                    &mut $x,
                    &ModalConfig {
                        id: "mod",
                        title: "Modal",
                        subtitle: None,
                        size: ModalSize::Sm,
                        tone: Tone::Primary,
                        backdrop_meta: Some(ElementMeta::new("mod-bg", "dialog")),
                        dialog_meta: Some(ElementMeta::new("mod-card", "document")),
                        close_meta: Some(ElementMeta::new("mod-x", "button")),
                    },
                    |clay, _| {
                        clay.text("Treść", TextConfig::new().font_size(14).end());
                    },
                    |_, _| {},
                );
                if close {
                    modal_open = false;
                }
            }

            let tv: Vec<ToastView<'_>> = toasts
                .entries
                .iter()
                .map(|e| ToastView {
                    id: e.id,
                    message: e.message.as_str(),
                    tone: e.tone,
                    meta: Some(ElementMeta::new("toast-0", "status")),
                        dismiss_meta: Some(ElementMeta::new("toast-dismiss-0", "button")),
                })
                .collect();
            ui_toast_viewport(&mut $c, &mut $x, "toasts", &tv);
        }};
    }

    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    assert!(!h.sink.has_test_id("tt-pop"));
    assert!(h.sink.has_text("Zapisano!"));

    let (hx, hy) = h.sink.center_of("tt-host");
    harness_idle_at!(h, hx, hy, |c, x| {
        scene!(c, x);
    });
    assert!(h.sink.has_test_id("tt-pop"));
    assert!(!modal_open);

    modal_open = true;
    let (bx, by) = h.sink.center_of("bg-btn");
    harness_click_at!(h, bx, by, |c, x| {
        scene!(c, x);
    });
    assert_eq!(bg_clicks, 0);
    assert!(!modal_open);

    modal_open = true;
    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    assert!(modal_open);
    let (mx, my) = h.sink.center_of("mod-x");
    harness_click_at!(h, mx, my, |c, x| {
        scene!(c, x);
    });
    assert!(!modal_open);

    toasts.tick(1.5);
    assert!(toasts.entries.is_empty());

    let (rx, ry) = h.sink.center_of("rad-trig");
    harness_click_at!(h, rx, ry, |c, x| {
        scene!(c, x);
    });
    assert!(radial.open);
    for _ in 0..16 {
        harness_idle_at!(h, 0.0, 0.0, |c, x| {
            scene!(c, x);
        });
    }
    let (ox, oy) = h.sink.center_of("rad-def");
    harness_click_at!(h, ox, oy, |c, x| {
        scene!(c, x);
    });
    assert_eq!(radial.selected, Some(1));
    assert!(!radial.open);
    assert!(!modal_open);
}

#[test]
fn scroll_area_and_toast_dismiss_register_meta() {
    let mut h = HeadlessHarness::new(800.0, 600.0);
    let mut scroll = ScrollState::default();
    let mut toasts = ToastQueue::default();
    toasts.push("Powiadomienie", Tone::Sky, 5.0);
    let mut dismissed: Option<u32> = None;

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            ui_scroll_area(
                &mut $c,
                &mut $x,
                &ScrollAreaConfig {
                    meta: Some(ElementMeta::new("scroll-box", "region")),
                    ..ScrollAreaConfig::new("scroll-box", fixed!(120.0))
                },
                &mut scroll,
                |clay, ctx| {
                    clay.text("Wiersz", TextConfig::new().font_size(ctx.theme.font_sm).end());
                },
            );
            let tv: Vec<ToastView<'_>> = toasts
                .entries
                .iter()
                .map(|e| ToastView {
                    id: e.id,
                    message: e.message.as_str(),
                    tone: e.tone,
                    meta: Some(ElementMeta::new("toast-card-0", "status")),
                    dismiss_meta: Some(ElementMeta::new("toast-x-0", "button")),
                })
                .collect();
            if let Some(id) = ui_toast_viewport(&mut $c, &mut $x, "toasts", &tv) {
                dismissed = Some(id);
            }
        }};
    }

    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    assert!(h.sink.has_test_id("scroll-box"));
    assert!(h.sink.has_test_id("toast-card-0"));
    assert!(h.sink.has_test_id("toast-x-0"));

    let (dx, dy) = h.sink.center_of("toast-x-0");
    harness_click_at!(h, dx, dy, |c, x| {
        scene!(c, x);
    });
    assert_eq!(dismissed, Some(1));
}

#[test]
fn scrollbar_track_click_and_drag_updates_offset() {
    let mut h = HeadlessHarness::new(400.0, 300.0);
    let mut scroll = ScrollState::default();

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            ui_scroll_area(
                &mut $c,
                &mut $x,
                &ScrollAreaConfig {
                    meta: Some(ElementMeta::new("sb-vp", "region")),
                    scrollbar_meta: Some(ElementMeta::new("sb-track", "scrollbar")),
                    ..ScrollAreaConfig::new("sb-vp", fixed!(100.0))
                },
                &mut scroll,
                |clay, ctx| {
                    for _ in 0..20 {
                        clay.text("Wiersz listy", TextConfig::new().font_size(ctx.theme.font_sm).end());
                    }
                },
            );
        }};
    }

    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    scroll.sync_metrics(&h.clay);
    assert!(scroll.max_scroll() > 50.0);

    // Second frame renders the scrollbar track now that metrics are synced
    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    let track = h.sink.bbox_of("sb-track");
    let tx = track.x + track.width * 0.5;
    let bottom_y = track.y + track.height - 4.0;

    // Hover then press near the bottom of the scrollbar track
    harness_idle_at!(h, tx, bottom_y, |c, x| {
        scene!(c, x);
    });
    harness_frame!(
        h,
        InputState {
            mouse_x: tx,
            mouse_y: bottom_y,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    assert!(scroll.dragging);
    assert!(scroll.offset_y > scroll.max_scroll() * 0.8);

    // Drag upward toward the top of the track
    let top_y = track.y + 4.0;
    harness_frame!(
        h,
        InputState {
            mouse_x: tx,
            mouse_y: top_y,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    assert!(scroll.offset_y < scroll.max_scroll() * 0.2);

    // Release pointer stops dragging
    harness_idle_at!(h, tx, top_y, |c, x| {
        scene!(c, x);
    });
    assert!(!scroll.dragging);
}
