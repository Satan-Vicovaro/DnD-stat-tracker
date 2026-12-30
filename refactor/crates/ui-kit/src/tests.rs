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
    let mut slider = SliderState::new(0.25);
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
    let inset = f32::from(h.theme.space_2xs);
    let knob_h = cfg.height - f32::from(h.theme.space_3xs) * 2.0;
    let find_knob = |sink: &crate::testing::HeadlessSink, theme: &crate::theme::Theme| {
        sink.rects
            .iter()
            .find(|r| {
                (r.bbox.width - theme.slider_knob_w).abs() < 0.01
                    && (r.bbox.height - knob_h).abs() < 0.01
            })
            .expect("missing slider knob rect")
            .bbox
    };
    let knob_25 = find_knob(&h.sink, &h.theme);
    let y = bbox.y + bbox.height * 0.5;
    let usable = bbox.width - inset * 2.0 - h.theme.slider_knob_w;
    let x75 = bbox.x + inset + h.theme.slider_knob_w * 0.5 + usable * 0.75;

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
    // Smooth glide: after one short tick, display_value is strictly between 0.25 and 0.75
    slider.tick(0.016);
    assert!(slider.display_value > 0.25 && slider.display_value < 0.75);
    // After settling, display_value snaps to target and knob visually reaches x75
    slider.tick(0.5);
    assert!((slider.display_value - slider.value).abs() < 0.002);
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
    let knob_75 = find_knob(&h.sink, &h.theme);
    assert!(knob_75.x > knob_25.x + 80.0);

    // Drag past left & right bounds -> clamps to 0.0 and 1.0 with knob staying inside padded track
    harness_frame!(
        h,
        InputState {
            mouse_x: bbox.x - 50.0,
            mouse_y: y,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            ui_slider(&mut c, &mut x, &cfg, &mut slider);
        }
    );
    assert!(slider.value.abs() < 0.001);
    slider.tick(0.5);
    harness_frame!(
        h,
        InputState {
            mouse_x: bbox.x - 50.0,
            mouse_y: y,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            ui_slider(&mut c, &mut x, &cfg, &mut slider);
        }
    );
    let knob_0 = find_knob(&h.sink, &h.theme);
    assert!((knob_0.x - (bbox.x + inset)).abs() < 0.5);

    harness_frame!(
        h,
        InputState {
            mouse_x: bbox.x + bbox.width + 50.0,
            mouse_y: y,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            ui_slider(&mut c, &mut x, &cfg, &mut slider);
        }
    );
    assert!((slider.value - 1.0).abs() < 0.001);
    slider.tick(0.5);
    harness_frame!(
        h,
        InputState {
            mouse_x: bbox.x + bbox.width + 50.0,
            mouse_y: y,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            ui_slider(&mut c, &mut x, &cfg, &mut slider);
        }
    );
    let knob_100 = find_knob(&h.sink, &h.theme);
    assert!(((knob_100.x + knob_100.width) - (bbox.x + bbox.width - inset)).abs() < 0.5);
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
    let mut acc_open = crate::layout::RevealState::new(false);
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
    assert!(acc_open.open);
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
                .map(|e| {
                    ToastView::from_entry(
                        e,
                        Some(ElementMeta::new("toast-0", "status")),
                        Some(ElementMeta::new("toast-dismiss-0", "button")),
                    )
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
    let toast_rect = h.sink.bbox_of("toast-0");
    let toast_cx = toast_rect.x + toast_rect.width * 0.5;
    assert!((toast_cx - 400.0).abs() < 2.0, "toast should be horizontally centered");
    assert!(toast_rect.y <= 24.0, "toast should be anchored near the top");
    assert!(toast_rect.width >= 440.0, "toast should be wide and prominent");

    toasts.tick(1.5);
    assert!(toasts.entries.is_empty());
    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });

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
                .map(|e| {
                    ToastView::from_entry(
                        e,
                        Some(ElementMeta::new("toast-card-0", "status")),
                        Some(ElementMeta::new("toast-x-0", "button")),
                    )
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

#[test]
fn underline_tabs_switch_unoccluded_indicator_badges_and_readonly() {
    let mut h = HeadlessHarness::new(800.0, 400.0);
    let mut selected = 0usize;
    let mut read_only = false;
    let mut bypass_readonly = false;

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            $x.read_only = read_only;
            let items = [
                TabItem::new("Przegląd", Tone::Amber, Some(ElementMeta::new("utab-0", "tab"))),
                TabItem {
                    badge: Some("3"),
                    ..TabItem::new("Szczegóły", Tone::Sky, Some(ElementMeta::new("utab-1", "tab")))
                },
                TabItem::new("Historia", Tone::Purple, Some(ElementMeta::new("utab-2", "tab"))),
            ];
            let mut root = Declaration::new();
            root.layout()
                .width(fixed!(500.0))
                .direction(LayoutDirection::TopToBottom)
                .end();
            $c.with(&root, |clay| {
                if let Some(i) = ui_tabs(
                    clay,
                    &mut $x,
                    &TabsConfig {
                        id: "u-tabs",
                        items: &items,
                        selected,
                        style: TabStyle::Underline,
                        bypass_readonly,
                    },
                ) {
                    selected = i;
                }
            });
        }};
    }

    harness_idle_at!(h, 700.0, 350.0, |c, x| {
        scene!(c, x);
    });

    assert_eq!(h.sink.role_of("utab-0"), Some("tab"));
    assert_eq!(h.sink.role_of("utab-1"), Some("tab"));
    assert_eq!(h.sink.role_of("utab-2"), Some("tab"));
    assert!(h.sink.has_text("Przegląd"));
    assert!(h.sink.has_text("Szczegóły"));
    assert!(h.sink.has_text("Historia"));
    assert!(h.sink.has_text("3"));

    // Active tab 0 has Amber subtle bg and an unoccluded 2px bottom border (no bar border over it)
    let r0 = h.sink.find_rect("utab-0").expect("utab-0 rect");
    let r1 = h.sink.find_rect("utab-1").expect("utab-1 rect");
    assert_eq!(r0.color, h.theme.palette(Tone::Amber).bg_subtle);
    assert_eq!(r1.color, h.theme.hit_target);
    assert_eq!(h.sink.borders.len(), 1);
    assert_eq!(h.sink.borders[0].bbox, r0.bbox);
    assert_eq!(h.sink.borders[0].border.bottom, h.theme.border_thick);
    assert_eq!(h.sink.borders[0].border.color, h.theme.palette(Tone::Amber).border);

    // Hover inactive tab 1 -> bg_elevated, then click -> switches to 1 with Sky active styling
    let (x1, y1) = h.sink.center_of("utab-1");
    harness_idle_at!(h, x1, y1, |c, x| {
        scene!(c, x);
    });
    assert_eq!(
        h.sink.find_rect("utab-1").expect("utab-1").color,
        h.theme.bg_elevated
    );

    harness_click_at!(h, x1, y1, |c, x| {
        scene!(c, x);
    });
    assert_eq!(selected, 1);

    harness_idle_at!(h, 700.0, 350.0, |c, x| {
        scene!(c, x);
    });
    let r0_after = h.sink.find_rect("utab-0").expect("utab-0");
    let r1_after = h.sink.find_rect("utab-1").expect("utab-1");
    assert_eq!(r0_after.color, h.theme.hit_target);
    assert_eq!(r1_after.color, h.theme.palette(Tone::Sky).bg_subtle);
    assert_eq!(h.sink.borders.len(), 1);
    assert_eq!(h.sink.borders[0].bbox, r1_after.bbox);
    assert_eq!(h.sink.borders[0].border.color, h.theme.palette(Tone::Sky).border);

    // Click tab 2 ("Historia") -> switches to 2 with Purple styling
    let (x2, y2) = h.sink.center_of("utab-2");
    harness_click_at!(h, x2, y2, |c, x| {
        scene!(c, x);
    });
    assert_eq!(selected, 2);
    harness_idle_at!(h, 700.0, 350.0, |c, x| {
        scene!(c, x);
    });
    let r2_after = h.sink.find_rect("utab-2").expect("utab-2");
    assert_eq!(r2_after.color, h.theme.palette(Tone::Purple).bg_subtle);
    assert_eq!(h.sink.borders.len(), 1);
    assert_eq!(h.sink.borders[0].bbox, r2_after.bbox);
    assert_eq!(h.sink.borders[0].border.color, h.theme.palette(Tone::Purple).border);

    // Read-only blocks switching when bypass_readonly is false
    read_only = true;
    let (x0, y0) = h.sink.center_of("utab-0");
    harness_click_at!(h, x0, y0, |c, x| {
        scene!(c, x);
    });
    assert_eq!(selected, 2);

    // Read-only allows switching when bypass_readonly is true
    bypass_readonly = true;
    harness_click_at!(h, x0, y0, |c, x| {
        scene!(c, x);
    });
    assert_eq!(selected, 0);
}

#[test]
fn scrollbar_manual_thumb_grab_off_axis_drag_and_clamp() {
    let mut h = HeadlessHarness::new(400.0, 300.0);
    let mut scroll = ScrollState::default();

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            ui_scroll_area(
                &mut $c,
                &mut $x,
                &ScrollAreaConfig {
                    meta: Some(ElementMeta::new("drag-vp", "region")),
                    scrollbar_meta: Some(ElementMeta::new("drag-track", "scrollbar")),
                    ..ScrollAreaConfig::new("drag-vp", fixed!(120.0))
                },
                &mut scroll,
                |clay, ctx| {
                    for _ in 0..24 {
                        clay.text("Pozycja", TextConfig::new().font_size(ctx.theme.font_sm).end());
                    }
                },
            );
        }};
    }

    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    scroll.sync_metrics(&h.clay);
    assert!(scroll.max_scroll() > 100.0);

    // Render scrollbar track & thumb
    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    let track = h.sink.bbox_of("drag-track");
    let tx = track.x + track.width * 0.5;
    // Grab inside the top thumb (at y = track.y + 8.0) -> offset_y must not jump on initial press
    let grab_y = track.y + 8.0;
    harness_idle_at!(h, tx, grab_y, |c, x| {
        scene!(c, x);
    });
    harness_frame!(
        h,
        InputState {
            mouse_x: tx,
            mouse_y: grab_y,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    assert!(scroll.dragging);
    assert!(scroll.offset_y.abs() < 0.01, "grabbing thumb should not jump offset");

    // Drag downward while moving 120px horizontally outside the track (drag lock)
    let off_x = (tx - 120.0).max(0.0);
    harness_frame!(
        h,
        InputState {
            mouse_x: off_x,
            mouse_y: grab_y + 30.0,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    let mid_offset = scroll.offset_y;
    assert!(mid_offset > 10.0 && mid_offset < scroll.max_scroll());

    // Continue dragging past bottom -> clamps at max_scroll()
    harness_frame!(
        h,
        InputState {
            mouse_x: off_x,
            mouse_y: track.y + track.height + 80.0,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    assert!((scroll.offset_y - scroll.max_scroll()).abs() < 0.01);

    // Drag above top -> clamps at 0.0
    harness_frame!(
        h,
        InputState {
            mouse_x: off_x,
            mouse_y: track.y - 60.0,
            down: true,
            dt: 0.016,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    assert!(scroll.offset_y.abs() < 0.01);

    // Release pointer -> stops dragging and ignores subsequent pointer movement
    harness_idle_at!(h, off_x, track.y + 40.0, |c, x| {
        scene!(c, x);
    });
    assert!(!scroll.dragging);
    harness_idle_at!(h, off_x, track.y + 100.0, |c, x| {
        scene!(c, x);
    });
    assert!(scroll.offset_y.abs() < 0.01);
}

#[test]
fn scrollbar_no_height_drift_when_scrolled_and_respects_modal_blocking() {
    let mut h = HeadlessHarness::new(400.0, 240.0);
    let mut scroll = ScrollState::default();
    let mut read_only = false;
    let mut overlay_blocking = false;

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            $x.read_only = read_only;
            $x.overlay_blocking = overlay_blocking;
            let mut root = Declaration::new();
            root.layout()
                .width(grow!())
                .height(grow!())
                .direction(LayoutDirection::TopToBottom)
                .end();
            $c.with(&root, |clay| {
                ui_scroll_area(
                    clay,
                    &mut $x,
                    &ScrollAreaConfig {
                        meta: Some(ElementMeta::new("grow-vp", "region")),
                        scrollbar_meta: Some(ElementMeta::new("grow-track", "scrollbar")),
                        ..ScrollAreaConfig::new("grow-vp", grow!())
                    },
                    &mut scroll,
                    |clay, ctx| {
                        for _ in 0..30 {
                            clay.text("Wiersz", TextConfig::new().font_size(ctx.theme.font_sm).end());
                        }
                    },
                );
            });
        }};
    }

    // Initial two frames to sync metrics and render track
    for _ in 0..2 {
        harness_idle_at!(h, 0.0, 0.0, |c, x| {
            scene!(c, x);
        });
        scroll.sync_metrics(&h.clay);
    }
    let initial_vp_h = scroll.viewport_h;
    let track = h.sink.bbox_of("grow-track");
    let tx = track.x + track.width * 0.5;
    let bottom_y = track.y + track.height - 4.0;

    // Click near bottom of track (even while read_only is enabled)
    read_only = true;
    harness_idle_at!(h, tx, bottom_y, |c, x| {
        scene!(c, x);
    });
    scroll.sync_metrics(&h.clay);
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
    scroll.sync_metrics(&h.clay);
    assert!(scroll.offset_y > scroll.max_scroll() * 0.85);

    // Release and run 30 consecutive frames: viewport_h, track height, and offset_y must not drift
    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    scroll.sync_metrics(&h.clay);
    let settled_offset = scroll.offset_y;
    let settled_track_h = h.sink.bbox_of("grow-track").height;

    for _ in 0..30 {
        harness_idle_at!(h, 0.0, 0.0, |c, x| {
            scene!(c, x);
        });
        scroll.sync_metrics(&h.clay);
    }
    assert!(
        (scroll.viewport_h - initial_vp_h).abs() < 0.01,
        "viewport_h drifted: {} -> {}",
        initial_vp_h,
        scroll.viewport_h
    );
    assert!(
        (h.sink.bbox_of("grow-track").height - settled_track_h).abs() < 0.01,
        "track height drifted: {} -> {}",
        settled_track_h,
        h.sink.bbox_of("grow-track").height
    );
    assert!(
        (scroll.offset_y - settled_offset).abs() < 0.01,
        "offset_y drifted: {} -> {}",
        settled_offset,
        scroll.offset_y
    );

    // Modal overlay blocks scrollbar interaction
    overlay_blocking = true;
    let top_y = track.y + 4.0;
    harness_idle_at!(h, tx, top_y, |c, x| {
        scene!(c, x);
    });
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
    assert!(!scroll.dragging);
    assert!((scroll.offset_y - settled_offset).abs() < 0.01);
}

#[test]
fn text_input_textarea_and_stepper_overlays_align_with_unfocused_text() {
    let mut h = HeadlessHarness::new(600.0, 400.0);
    let val = "Żółty łuk";
    let notes = "Linia 1\nLinia 2";
    let step_val = "42";

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            let mut col = Declaration::new();
            col.layout()
                .width(fixed!(320.0))
                .direction(LayoutDirection::TopToBottom)
                .child_gap(12)
                .end();
            $c.with(&col, |clay| {
                ui_text_input(
                    clay,
                    &mut $x,
                    &TextInputConfig {
                        meta: Some(ElementMeta::new("align-inp", "textbox")),
                        ..TextInputConfig::new("align-inp", val, "")
                    },
                );
                ui_text_area(
                    clay,
                    &mut $x,
                    &TextAreaConfig {
                        rows: 3,
                        meta: Some(ElementMeta::new("align-ta", "textbox")),
                        ..TextAreaConfig::new("align-ta", notes, "")
                    },
                );
                let step_cfg = StepperConfig::new("align-step", step_val)
                    .with_editable(true)
                    .with_size(StepperSize::Md)
                    .with_test_ids("align-dec", Some("align-step-val"), "align-inc");
                let _ = ui_stepper(clay, &mut $x, &step_cfg);
            });
        }};
    }

    // Measure unfocused Clay text geometry
    harness_idle_at!(h, 550.0, 350.0, |c, x| {
        scene!(c, x);
    });
    let find_text = |sink: &crate::testing::HeadlessSink, needle: &str| {
        sink.texts
            .iter()
            .find(|t| t.text == needle)
            .expect("missing expected text node")
            .bbox
    };
    let inp_text = find_text(&h.sink, val);
    let ta_line1 = find_text(&h.sink, "Linia 1");
    let ta_line2 = find_text(&h.sink, "Linia 2");
    let step_text = find_text(&h.sink, step_val);

    // Textarea unfocused line pitch must equal font_sm * line_height_mult (no extra child_gap)
    let expected_line_h = f32::from(h.theme.font_sm) * h.theme.line_height_mult;
    assert!(
        ((ta_line2.y - ta_line1.y) - expected_line_h).abs() < 0.01,
        "textarea line pitch {} != {}",
        ta_line2.y - ta_line1.y,
        expected_line_h
    );

    // Focus single-line input -> overlay left edge and vertical center match unfocused text
    let (ix, iy) = h.sink.center_of("align-inp");
    harness_click_at!(h, ix, iy, |c, x| {
        scene!(c, x);
    });
    let inp_ov = h.sink.active_overlay().expect("input overlay").clone();
    assert!((inp_ov.bbox.x + f32::from(inp_ov.pad_x) - inp_text.x).abs() < 0.01);
    let inp_ov_cy = inp_ov.bbox.y + inp_ov.bbox.height * 0.5;
    let inp_txt_cy = inp_text.y + inp_text.height * 0.5;
    assert!((inp_ov_cy - inp_txt_cy).abs() < 0.01);

    // Focus textarea -> overlay content origin matches Line 1 origin
    let (tx, ty) = h.sink.center_of("align-ta");
    harness_click_at!(h, tx, ty, |c, x| {
        scene!(c, x);
    });
    let ta_ov = h.sink.active_overlay().expect("textarea overlay").clone();
    assert!((ta_ov.bbox.x + f32::from(ta_ov.pad_x) - ta_line1.x).abs() < 0.01);
    assert!((ta_ov.bbox.y + f32::from(ta_ov.pad_y) - ta_line1.y).abs() < 0.01);

    // Focus editable stepper -> overlay padding matches val_decl and centers match
    let (sx, sy) = h.sink.center_of("align-step-val");
    harness_click_at!(h, sx, sy, |c, x| {
        scene!(c, x);
    });
    let step_ov = h.sink.active_overlay().expect("stepper overlay").clone();
    assert_eq!(step_ov.pad_x, h.theme.space_xs);
    let step_ov_cx = step_ov.bbox.x + step_ov.bbox.width * 0.5;
    let step_txt_cx = step_text.x + step_text.width * 0.5;
    let step_ov_cy = step_ov.bbox.y + step_ov.bbox.height * 0.5;
    let step_txt_cy = step_text.y + step_text.height * 0.5;
    assert!((step_ov_cx - step_txt_cx).abs() < 0.01);
    assert!((step_ov_cy - step_txt_cy).abs() < 0.01);
}

#[test]
fn select_inside_modal_layers_above_scrolls_and_does_not_dismiss_modal() {
    let mut h = HeadlessHarness::new(800.0, 640.0);
    let mut modal_open = true;
    let mut sel_state = SelectState::default();
    let mut selected = 0usize;

    const OPTS: [ChoiceOption<'static>; 12] = [
        ChoiceOption { label: "Opcja 0", meta: Some(ElementMeta::new("msel-0", "option")) },
        ChoiceOption { label: "Opcja 1", meta: Some(ElementMeta::new("msel-1", "option")) },
        ChoiceOption { label: "Opcja 2", meta: Some(ElementMeta::new("msel-2", "option")) },
        ChoiceOption { label: "Opcja 3", meta: Some(ElementMeta::new("msel-3", "option")) },
        ChoiceOption { label: "Opcja 4", meta: Some(ElementMeta::new("msel-4", "option")) },
        ChoiceOption { label: "Opcja 5", meta: Some(ElementMeta::new("msel-5", "option")) },
        ChoiceOption { label: "Opcja 6", meta: Some(ElementMeta::new("msel-6", "option")) },
        ChoiceOption { label: "Opcja 7", meta: Some(ElementMeta::new("msel-7", "option")) },
        ChoiceOption { label: "Opcja 8", meta: Some(ElementMeta::new("msel-8", "option")) },
        ChoiceOption { label: "Opcja 9", meta: Some(ElementMeta::new("msel-9", "option")) },
        ChoiceOption { label: "Opcja 10", meta: Some(ElementMeta::new("msel-10", "option")) },
        ChoiceOption { label: "Opcja 11", meta: Some(ElementMeta::new("msel-11", "option")) },
    ];

    macro_rules! scene {
        ($c:ident, $x:ident) => {{
            $x.overlay_blocking = modal_open;
            if modal_open {
                let close = ui_modal(
                    &mut $c,
                    &mut $x,
                    &ModalConfig {
                        id: "msel-mod",
                        title: "Modal Select",
                        subtitle: None,
                        size: ModalSize::Sm,
                        tone: Tone::Amber,
                        backdrop_meta: Some(ElementMeta::new("msel-bg", "presentation")),
                        dialog_meta: Some(ElementMeta::new("msel-dlg", "dialog")),
                        close_meta: Some(ElementMeta::new("msel-x", "button")),
                    },
                    |clay, ctx| {
                        if let Some(idx) = ui_select(
                            clay,
                            ctx,
                            &SelectConfig {
                                id: "msel-trig",
                                options: &OPTS,
                                selected,
                                width: grow!(),
                                disabled: false,
                                meta: Some(ElementMeta::new("msel-trig", "combobox")),
                            },
                            &mut sel_state,
                        ) {
                            selected = idx;
                        }
                    },
                    |_, _| {},
                );
                if close {
                    modal_open = false;
                }
            }
        }};
    }

    // Initial render
    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        scene!(c, x);
    });
    assert!(modal_open);
    assert!(!sel_state.open);

    // Open dropdown inside modal
    let (tx, ty) = h.sink.center_of("msel-trig");
    harness_click_at!(h, tx, ty, |c, x| {
        scene!(c, x);
    });
    assert!(modal_open, "modal must stay open when opening dropdown");
    assert!(sel_state.open);
    assert!(sel_state.scroll.max_scroll() > 20.0, "long select menu should scroll");

    // Verify Escape closes dropdown first, leaving modal open
    harness_frame!(
        h,
        InputState {
            width: 800.0,
            height: 640.0,
            key_escape: true,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    assert!(!sel_state.open, "Escape should close the open dropdown");
    assert!(modal_open, "Escape on an open dropdown must not dismiss the enclosing modal");

    // Re-open dropdown, wheel-scroll to the bottom, and pick Opcja 11 (which extends below dialog)
    let (tx, ty) = h.sink.center_of("msel-trig");
    harness_click_at!(h, tx, ty, |c, x| {
        scene!(c, x);
    });
    assert!(sel_state.open);

    let trig = h.sink.bbox_of("msel-trig");
    let menu_x = trig.x + trig.width * 0.5;
    let menu_y = trig.y + trig.height + 50.0;
    harness_frame!(
        h,
        InputState {
            width: 800.0,
            height: 640.0,
            mouse_x: menu_x,
            mouse_y: menu_y,
            scroll_dy: 400.0,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    assert!(sel_state.scroll.offset_y > 100.0);

    let (ox, oy) = h.sink.center_of("msel-11");
    harness_click_at!(h, ox, oy, |c, x| {
        scene!(c, x);
    });
    assert_eq!(selected, 11);
    assert!(!sel_state.open);
    assert!(modal_open, "clicking an option extending outside dialog_id must not dismiss the modal");
}

#[test]
fn page_container_and_strip_card_expand_and_register_meta() {
    use crate::layout::{
        PageContainerConfig, StripCardConfig, ui_field_group, ui_hairline, ui_page_container,
        ui_strip_card, ui_text_nowrap, ui_vspacer,
    };
    use crate::theme::FONT_SANS;

    let mut h = HeadlessHarness::new(1400.0, 800.0);
    let mut expanded = false;

    macro_rules! scene {
        ($c:expr, $x:expr) => {
            let page_cfg = PageContainerConfig {
                id: Some("test-page"),
                ..PageContainerConfig::column($x.theme.space_md)
            };
            ui_page_container(&mut $c, &mut $x, &page_cfg, |c, x| {
                let outer_id = c.id("strip-outer");
                let hdr_id = c.id("strip-hdr");
                let body_id = c.id("strip-body");
                let cfg = StripCardConfig {
                    header_meta: Some(ElementMeta::new("strip-hdr", "button")),
                    ..StripCardConfig::new(outer_id, hdr_id, body_id, expanded, x.theme)
                };
                if ui_strip_card(
                    c,
                    x,
                    &cfg,
                    |c, x| {
                        ui_text_nowrap(c, "Header", FONT_SANS, x.theme.font_sm, x.theme.text_primary);
                    },
                    |c, x| {
                        ui_field_group(c, x, "Label", Some(Tone::Amber), |c, x| {
                            ui_text_nowrap(c, "DrawerBody", FONT_SANS, x.theme.font_sm, x.theme.text_primary);
                        });
                        ui_hairline(c, x);
                        ui_vspacer(c);
                    },
                ) {
                    expanded = !expanded;
                }
            });
        };
    }

    // Initial collapsed frame
    harness_frame!(
        h,
        InputState {
            width: 1400.0,
            height: 800.0,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    assert!(h.sink.has_test_id("strip-hdr"));
    assert!(!h.sink.has_text("DrawerBody"));

    // Click header to expand
    let (hx, hy) = h.sink.center_of("strip-hdr");
    harness_click_at!(h, hx, hy, |c, x| {
        scene!(c, x);
    });
    assert!(expanded, "clicking strip card header must toggle expanded");

    // Settle frame shows drawer body
    harness_frame!(
        h,
        InputState {
            width: 1400.0,
            height: 800.0,
            ..InputState::default()
        },
        |c, x| {
            scene!(c, x);
        }
    );
    assert!(h.sink.has_text("DrawerBody"));
}

#[test]
#[allow(unused_assignments)]
fn data_table_supports_sorting_checkboxes_cell_actions_and_expandable_details() {
    use crate::controls::ButtonStyle;
    use crate::layout::ui_text_nowrap;
    use crate::table::{
        ColumnAlign, DataCell, DataColumn, DataRow, DataTableAction, DataTableConfig,
        SortDirection, TableDensity, TableSort, TableStyle, ui_data_table_with_details,
    };
    use crate::theme::FONT_SANS;
    use clay_layout::{fixed, grow};

    let mut h = HeadlessHarness::new(1000.0, 600.0);
    let mut sort: Option<TableSort> = None;
    let mut checked = [false, false];
    let mut expanded = [false, false];
    let mut last_cell_act: Option<(usize, usize)> = None;

    let cols = [
        DataColumn::new("Nazwa", grow!())
            .sortable(Some(ElementMeta::new("dt-hdr-name", "columnheader"))),
        DataColumn::new("Wartość", fixed!(120.0)).align(ColumnAlign::Right),
        DataColumn::new("Akcja", fixed!(100.0)).align(ColumnAlign::Right),
    ];

    macro_rules! scene {
        ($c:expr, $x:expr) => {{
            let r0 = [
                DataCell::bold("Miecz", None),
                DataCell::mono("12 Ag", Some(Tone::Amber)),
                DataCell::Action {
                    label: "Kup",
                    icon: None,
                    style: ButtonStyle::Solid(Tone::Emerald),
                    meta: Some(ElementMeta::new("dt-act-0", "button")),
                },
            ];
            let r1 = [
                DataCell::bold("Tarcza", None),
                DataCell::mono("8 Ag", Some(Tone::Amber)),
                DataCell::Action {
                    label: "Kup",
                    icon: None,
                    style: ButtonStyle::Solid(Tone::Emerald),
                    meta: Some(ElementMeta::new("dt-act-1", "button")),
                },
            ];
            let rows = [
                DataRow {
                    checked: checked[0],
                    expanded: expanded[0],
                    meta: Some(ElementMeta::new("dt-row-0", "row")),
                    check_meta: Some(ElementMeta::new("dt-chk-0", "checkbox")),
                    ..DataRow::new(&r0)
                },
                DataRow {
                    checked: checked[1],
                    expanded: expanded[1],
                    meta: Some(ElementMeta::new("dt-row-1", "row")),
                    check_meta: Some(ElementMeta::new("dt-chk-1", "checkbox")),
                    ..DataRow::new(&r1)
                },
            ];
            let footer = [
                DataCell::bold("SUMA", Some(Tone::Sky)),
                DataCell::mono("20 Ag", Some(Tone::Amber)),
                DataCell::text(""),
            ];
            let cfg = DataTableConfig {
                footer_cells: Some(&footer),
                sort,
                style: TableStyle::Grid,
                density: TableDensity::Normal,
                clickable_rows: true,
                show_checkboxes: true,
                all_checked: checked.iter().all(|&b| b),
                check_all_meta: Some(ElementMeta::new("dt-chk-all", "checkbox")),
                meta: Some(ElementMeta::new("dt-table", "table")),
                ..DataTableConfig::new("dt-test", &cols, &rows)
            };
            match ui_data_table_with_details(&mut $c, &mut $x, &cfg, None, |c, x, idx| {
                let msg = if idx == 0 { "DetailRow0" } else { "DetailRow1" };
                ui_text_nowrap(c, msg, FONT_SANS, x.theme.font_sm, x.theme.text_primary);
            }) {
                DataTableAction::ToggleSort(col) => {
                    sort = Some(TableSort::toggled(sort, col));
                }
                DataTableAction::ClickRow(idx) => {
                    expanded[idx] = !expanded[idx];
                }
                DataTableAction::ToggleCheck(idx) => {
                    checked[idx] = !checked[idx];
                }
                DataTableAction::ToggleCheckAll => {
                    let target = !checked.iter().all(|&b| b);
                    checked = [target, target];
                }
                DataTableAction::ClickCellAction { row, col } => {
                    last_cell_act = Some((row, col));
                }
                DataTableAction::None => {}
            }
        }};
    }

    harness_frame!(h, InputState { width: 1000.0, height: 600.0, ..InputState::default() }, |c, x| { scene!(c, x); });
    assert!(h.sink.has_test_id("dt-table"));
    assert!(h.sink.has_text("SUMA"));
    assert!(!h.sink.has_text("DetailRow0"));

    // 1. Sort header toggles Asc -> Desc
    let (hx, hy) = h.sink.center_of("dt-hdr-name");
    harness_click_at!(h, hx, hy, |c, x| { scene!(c, x); });
    assert_eq!(sort, Some(TableSort { col: 0, dir: SortDirection::Asc }));
    harness_click_at!(h, hx, hy, |c, x| { scene!(c, x); });
    assert_eq!(sort, Some(TableSort { col: 0, dir: SortDirection::Desc }));

    // 2. Checkbox toggles row 0 without expanding row 0
    let (cx, cy) = h.sink.center_of("dt-chk-0");
    harness_click_at!(h, cx, cy, |c, x| { scene!(c, x); });
    assert_eq!(checked, [true, false]);
    assert!(!expanded[0]);

    // 3. Select all checks both rows
    let (ax, ay) = h.sink.center_of("dt-chk-all");
    harness_click_at!(h, ax, ay, |c, x| { scene!(c, x); });
    assert_eq!(checked, [true, true]);

    // 4. Inline cell action fires without toggling row expansion
    let (bx, by) = h.sink.center_of("dt-act-1");
    harness_click_at!(h, bx, by, |c, x| { scene!(c, x); });
    assert_eq!(last_cell_act, Some((1, 2)));
    assert!(!expanded[1]);

    // 5. Clicking row 0 body expands its detail drawer
    let (rx, ry) = h.sink.center_of("dt-row-0");
    harness_click_at!(h, rx, ry, |c, x| { scene!(c, x); });
    assert!(expanded[0]);
    harness_frame!(h, InputState { width: 1000.0, height: 600.0, ..InputState::default() }, |c, x| { scene!(c, x); });
    assert!(h.sink.has_text("DetailRow0"));
}

#[test]
fn form_table_renders_grid_headers_and_cells() {
    use crate::layout::ui_text_nowrap;
    use crate::table::{FormTableCol, ui_form_table};
    use crate::theme::FONT_MONO;
    use clay_layout::grow;

    let mut h = HeadlessHarness::new(800.0, 400.0);
    let cols = [
        FormTableCol::new("MASA", grow!()),
        FormTableCol::new("ILOŚĆ", grow!()).tone(Tone::Amber),
    ];

    harness_frame!(
        h,
        InputState {
            width: 800.0,
            height: 400.0,
            ..InputState::default()
        },
        |c, x| {
            ui_form_table(
                &mut c,
                &mut x,
                "ft-demo",
                &cols,
                Some(ElementMeta::new("ft-demo", "table")),
                |c, x, idx| {
                    let val = if idx == 0 { "2.5" } else { "3" };
                    ui_text_nowrap(c, val, FONT_MONO, x.theme.font_sm, x.theme.text_primary);
                },
            );
        }
    );
    assert!(h.sink.has_test_id("ft-demo"));
    assert!(h.sink.has_text("MASA"));
    assert!(h.sink.has_text("ILOŚĆ"));
    assert!(h.sink.has_text("2.5"));
    assert!(h.sink.has_text("3"));
}

#[test]
fn textarea_scrolled_out_of_scroll_area_preserves_parent_clip() {
    use crate::layout::ui_text_nowrap;
    use crate::theme::FONT_SANS;

    let mut h = HeadlessHarness::new(800.0, 500.0);
    let mut scroll = ScrollState {
        offset_y: 200.0,
        ..ScrollState::default()
    };

    harness_frame!(
        h,
        InputState {
            width: 800.0,
            height: 500.0,
            ..InputState::default()
        },
        |c, x| {
            ui_scroll_area(
                &mut c,
                &mut x,
                &ScrollAreaConfig::new("ta-clip-scroll", fixed!(240.0)),
                &mut scroll,
                |c, x| {
                    let ta_cfg = TextAreaConfig::new("ta-in-scroll", "Line1\nLine2", "Placeholder");
                    ui_text_area(c, x, &ta_cfg);
                    for _ in 0..12 {
                        ui_text_nowrap(c, "RowAfterTextArea", FONT_SANS, x.theme.font_sm, x.theme.text_primary);
                    }
                },
            );
        }
    );
    assert_eq!(
        h.sink.clip_depth, 0,
        "clip stack must remain balanced (0) when ui_text_area is scrolled above viewport"
    );
    assert_eq!(
        h.sink.clip_pushes.len(),
        1,
        "only the enclosing scroll viewport should push a scissor clip"
    );
}

#[test]
fn auto_text_area_grows_height_when_text_wraps() {
    use crate::inputs::{AutoTextAreaConfig, ui_auto_text_area};

    let mut h = HeadlessHarness::new(400.0, 600.0);
    let short_val = "Krótki opis";
    let long_val = "W trakcie swojej tury możesz wykonać tylko jeden atak || Możesz wykonać tylko jeden atak na przeciwnika pozostającego w zasięgu broni w tej samej turze";

    // 1. Short text -> stays near 1-row min height
    harness_frame!(
        h,
        InputState {
            width: 400.0,
            height: 600.0,
            ..InputState::default()
        },
        |c, x| {
            let mut cfg = AutoTextAreaConfig::new("auto-ta", short_val, "Opis...");
            cfg.width = fixed!(320.0);
            cfg.meta = Some(ElementMeta::new("auto-ta", "textbox"));
            ui_auto_text_area(&mut c, &mut x, &cfg);
        }
    );
    let short_h = h.sink.bbox_of("auto-ta").height;

    // 2. Long text -> wraps and grows significantly taller
    harness_frame!(
        h,
        InputState {
            width: 400.0,
            height: 600.0,
            ..InputState::default()
        },
        |c, x| {
            let mut cfg = AutoTextAreaConfig::new("auto-ta", long_val, "Opis...");
            cfg.width = fixed!(320.0);
            cfg.meta = Some(ElementMeta::new("auto-ta", "textbox"));
            ui_auto_text_area(&mut c, &mut x, &cfg);
        }
    );
    let long_h = h.sink.bbox_of("auto-ta").height;
    assert!(
        long_h > short_h + 30.0,
        "auto text area must grow vertically for wrapping text: short={short_h}, long={long_h}"
    );

    // 3. Focused with hide_focused_text=true -> must KEEP the grown height while typing!
    let (tx, ty) = h.sink.center_of("auto-ta");
    harness_click_at!(h, tx, ty, |c, x| {
        x.hide_focused_text = true;
        let mut cfg = AutoTextAreaConfig::new("auto-ta", long_val, "Opis...");
        cfg.width = fixed!(320.0);
        cfg.meta = Some(ElementMeta::new("auto-ta", "textbox"));
        ui_auto_text_area(&mut c, &mut x, &cfg);
    });
    let focused_h = h.sink.bbox_of("auto-ta").height;
    assert!(
        (focused_h - long_h).abs() < 1.0,
        "focused auto text area must keep grown height: focused={focused_h}, unfocused={long_h}"
    );
}

#[test]
fn animated_bar_glides_and_trails_damage_ghost() {
    use crate::display::{
        AnimatedBarConfig, AnimatedBarState, AnimatedProgressBarConfig, ui_animated_bar,
        ui_animated_progress_bar,
    };

    // 1. Default bar snaps immediately on first tick (no sweep from 0 on initial mount)
    let mut bar = AnimatedBarState::default();
    bar.tick(1.0, 0.016);
    assert!((bar.current - 1.0).abs() < 1e-4);
    assert!((bar.trailing - 1.0).abs() < 1e-4);

    // 2. Sudden drop to 0.4: primary glides down, trailing holds at 1.0 during hold window
    bar.tick(0.4, 0.05);
    assert!(bar.current < 1.0 && bar.current > 0.4);
    assert!((bar.trailing - 1.0).abs() < 1e-4);

    // Render with both main fill and trailing ghost visible inside the track
    let mut h = HeadlessHarness::new(400.0, 200.0);
    harness_idle_at!(h, 0.0, 0.0, |c, x| {
        ui_animated_bar(
            &mut c,
            &x,
            &AnimatedBarConfig {
                state: bar,
                tone: Tone::Emerald,
                trail_tone: Some(Tone::Rose),
                height: 10.0,
            },
        );
        ui_animated_progress_bar(
            &mut c,
            &mut x,
            &AnimatedProgressBarConfig {
                id: "anim-prog",
                label: Some("AP"),
                value_text: Some("2 / 5"),
                state: bar,
                tone: Tone::Amber,
                trail_tone: Some(Tone::Rose),
                height: 10.0,
                meta: Some(ElementMeta::new("anim-prog", "progressbar")),
            },
        );
    });
    assert!(h.sink.has_test_id("anim-prog"));
    // Both Rose ghost fill and Emerald main fill are drawn
    let rose_fill = h.theme.palette(Tone::Rose).fill_hover;
    assert!(
        h.sink.rects.iter().any(|r| r.color == rose_fill),
        "expected trailing damage ghost rect to be rendered"
    );

    // 3. After hold expires & time advances, trailing drains smoothly down to match current == 0.4
    //    with NO final jump/snap (once within 2% of target, no single 16ms frame jumps > 0.004)
    let mut prev_cur = bar.current;
    let mut prev_trail = bar.trailing;
    for _ in 0..160 {
        bar.tick(0.4, 0.016);
        if (prev_cur - 0.4).abs() < 0.02 {
            assert!(
                (bar.current - prev_cur).abs() < 0.004,
                "primary bar snapped near end: prev={prev_cur}, cur={}",
                bar.current
            );
        }
        if (prev_trail - 0.4).abs() < 0.02 {
            assert!(
                (bar.trailing - prev_trail).abs() < 0.004,
                "trailing bar snapped near end: prev={prev_trail}, cur={}",
                bar.trailing
            );
        }
        prev_cur = bar.current;
        prev_trail = bar.trailing;
    }
    assert!((bar.current - 0.4).abs() < 1e-3);
    assert!((bar.trailing - 0.4).abs() < 1e-3);

    // 4. Healing upward (0.4 -> 0.9): trailing tracks upward without lagging behind current
    bar.tick(0.9, 0.05);
    assert!(bar.current > 0.4 && bar.current < 0.9);
    assert!((bar.trailing - bar.current).abs() < 1e-4);
}

#[test]
fn counter_tile_steps_and_focuses_editable_overlay() {
    use crate::inputs::{CounterTileConfig, StepperAction, ui_counter_tile};
    use crate::theme::MetalTone;

    let mut h = HeadlessHarness::new(480.0, 200.0);
    let mut val = 1u32;

    macro_rules! scene {
        ($c:expr, $x:expr, $v:expr, $s:expr) => {{
            ui_counter_tile(
                &mut $c,
                &mut $x,
                &CounterTileConfig {
                    card_id: "ct-card",
                    field_id: "ct-field",
                    symbol: "Au",
                    label: "GOLD",
                    value_text: $s,
                    metal: MetalTone::Gold,
                    can_decrement: $v > 0,
                    can_increment: $v < 99,
                    editable: true,
                    disabled: false,
                    dec_id: "ct-dec",
                    val_id: "ct-val",
                    inc_id: "ct-inc",
                    dec_meta: Some(ElementMeta::new("ct-dec", "button")),
                    val_meta: Some(ElementMeta::new("ct-val", "spinbutton")),
                    inc_meta: Some(ElementMeta::new("ct-inc", "button")),
                },
            )
        }};
    }

    let s1 = val.to_string();
    harness_frame!(h, InputState::default(), |c, x| {
        let _ = scene!(c, x, val, s1.as_str());
    });
    assert!(h.sink.has_text("Au"));
    assert!(h.sink.has_test_id("ct-dec"));
    assert!(h.sink.has_test_id("ct-val"));
    assert!(h.sink.has_test_id("ct-inc"));

    let (ix, iy) = h.sink.center_of("ct-inc");
    let mut act = StepperAction::None;
    let s2 = val.to_string();
    harness_click_at!(h, ix, iy, |c, x| {
        let a = scene!(c, x, val, s2.as_str());
        if a != StepperAction::None {
            act = a;
        }
    });
    assert_eq!(act, StepperAction::Increment);
    val += 1;

    let (dx, dy) = h.sink.center_of("ct-dec");
    act = StepperAction::None;
    let s3 = val.to_string();
    harness_click_at!(h, dx, dy, |c, x| {
        let a = scene!(c, x, val, s3.as_str());
        if a != StepperAction::None {
            act = a;
        }
    });
    assert_eq!(act, StepperAction::Decrement);
    val -= 1;

    let (vx, vy) = h.sink.center_of("ct-val");
    act = StepperAction::None;
    let s4 = val.to_string();
    harness_click_at!(h, vx, vy, |c, x| {
        let a = scene!(c, x, val, s4.as_str());
        if a != StepperAction::None {
            act = a;
        }
    });
    assert_eq!(act, StepperAction::FocusInput);
    let ov = h
        .sink
        .active_overlay()
        .expect("clicking counter tile value must open overlay");
    assert_eq!(ov.field_id, "ct-field");
    assert_eq!(ov.kind, OverlayKind::Text);
}

#[test]
fn modal_borders_inherit_floating_z_index() {
    use crate::inputs::{TextInputConfig, ui_text_input};
    use crate::overlays::{ModalConfig, ModalSize, ui_modal};

    let mut h = HeadlessHarness::new(800.0, 600.0);
    let modal_z = h.theme.modal_z;
    harness_frame!(h, InputState::default(), |c, x| {
        let _ = ui_modal(
            &mut c,
            &mut x,
            &ModalConfig {
                id: "z-modal",
                title: "Test",
                subtitle: None,
                size: ModalSize::Sm,
                tone: Tone::Amber,
                backdrop_meta: Some(ElementMeta::new("z-backdrop", "presentation")),
                dialog_meta: Some(ElementMeta::new("z-dialog", "dialog")),
                close_meta: Some(ElementMeta::new("z-close", "button")),
            },
            |c, x| {
                let _ = ui_text_input(
                    c,
                    x,
                    &TextInputConfig {
                        meta: Some(ElementMeta::new("z-input", "textbox")),
                        ..TextInputConfig::new("z-input-f", "abc", "")
                    },
                );
            },
            |_, _| {},
        );
    });

    assert!(
        !h.sink.borders.is_empty(),
        "modal dialog and child input must emit borders"
    );
    assert!(
        h.sink.borders.iter().all(|b| b.z_index == modal_z),
        "all borders inside modal must inherit modal z_index ({modal_z}), got: {:?}",
        h.sink.borders.iter().map(|b| b.z_index).collect::<Vec<_>>()
    );
}

#[test]
fn dual_animated_bar_renders_independent_chambers_and_ghosts() {
    use crate::display::{
        AnimatedBarState, DualAnimatedBarConfig, DualBarChamber, ui_dual_animated_bar,
    };

    let mut h = HeadlessHarness::new(600.0, 120.0);
    let mut hp = AnimatedBarState::new(1.0);
    hp.tick(0.6, 0.05); // dropping -> Rose ghost visible
    let mut armor = AnimatedBarState::new(1.0);
    armor.tick(0.4, 0.05); // dropping -> Amber ghost visible

    harness_frame!(h, InputState::default(), |c, x| {
        ui_dual_animated_bar(
            &mut c,
            &mut x,
            &DualAnimatedBarConfig {
                id: "dual-bar",
                primary: DualBarChamber {
                    state: hp,
                    share: 0.6,
                    tone: Tone::Emerald,
                    trail_tone: Some(Tone::Rose),
                    meta: Some(ElementMeta::new("dual-hp", "progressbar")),
                },
                secondary: Some(DualBarChamber {
                    state: armor,
                    share: 0.4,
                    tone: Tone::Sky,
                    trail_tone: Some(Tone::Amber),
                    meta: Some(ElementMeta::new("dual-armor", "progressbar")),
                }),
                height: 18.0,
                meta: Some(ElementMeta::new("dual-bar", "progressbar")),
            },
        );
    });

    assert!(h.sink.has_test_id("dual-bar"));
    assert!(h.sink.has_test_id("dual-hp"));
    assert!(h.sink.has_test_id("dual-armor"));
    let hp_box = h.sink.bbox_of("dual-hp");
    let armor_box = h.sink.bbox_of("dual-armor");
    assert!(hp_box.width > armor_box.width, "60/40 share must make primary wider");
    assert!(armor_box.x >= hp_box.x + hp_box.width, "chambers must sit side by side");
}

#[test]
fn roll_feed_dock_renders_latest_at_bottom_and_handles_clicks() {
    use crate::dice::{
        DieShape, DieTokenView, DieTone, RollEntryView, RollFeedDockConfig, RollFeedDockOutcome,
        ui_roll_feed_dock,
    };

    let mut h = HeadlessHarness::new(1000.0, 700.0);
    let mut scroll = ScrollState::default();
    let d4 = [DieTokenView {
        shape: DieShape::D4,
        value: "1",
        tone: DieTone::CritFail,
    }];
    let d20s = [
        DieTokenView {
            shape: DieShape::D20,
            value: "1",
            tone: DieTone::CritFail,
        },
        DieTokenView {
            shape: DieShape::D20,
            value: "14",
            tone: DieTone::Normal,
        },
        DieTokenView {
            shape: DieShape::D20,
            value: "20",
            tone: DieTone::CritSuccess,
        },
    ];
    let entries = [
        RollEntryView {
            sender: "Khorak:",
            show_sender: true,
            formula: "rolling 1d4",
            dice: &d4,
            total: "1",
            action_hint: Some("Kliknij → karty"),
            is_latest: false,
            meta: Some(ElementMeta::new("roll-item-0", "button")),
        },
        RollEntryView {
            sender: "Khorak:",
            show_sender: false,
            formula: "rolling 3d20",
            dice: &d20s,
            total: "35",
            action_hint: Some("Kliknij → karty"),
            is_latest: true,
            meta: Some(ElementMeta::new("roll-item-1", "button")),
        },
    ];

    let base_input = InputState {
        width: 1000.0,
        height: 700.0,
        ..InputState::default()
    };
    let mut outcome;
    harness_frame!(h, base_input, |c, x| {
        let cfg = RollFeedDockConfig {
            id: "test-roll-dock",
            scroll_id: "test-roll-scroll",
            card_id_prefix: "test-roll-card",
            title: "Rzuty (Roll20)",
            count_badge: "2",
            empty_text: "Brak rzutów",
            entries: &entries,
            collapsed: false,
            max_height: None,
            header_meta: Some(ElementMeta::new("roll-dock-hdr", "button")),
            list_meta: Some(ElementMeta::new("roll-dock-list", "region")),
        };
        outcome = ui_roll_feed_dock(&mut c, &mut x, &mut scroll, &cfg);
    });
    assert!(h.sink.has_test_id("roll-dock-hdr"));
    assert!(h.sink.has_test_id("roll-item-0"));
    assert!(h.sink.has_test_id("roll-item-1"));
    assert_eq!(outcome, RollFeedDockOutcome::default());

    let top_box = h.sink.bbox_of("roll-item-0");
    let latest_box = h.sink.bbox_of("roll-item-1");
    assert!(
        latest_box.y > top_box.y,
        "latest roll must sit below older rolls (top.y={}, latest.y={})",
        top_box.y,
        latest_box.y
    );

    // Click the latest roll entry
    let click_x = latest_box.x + latest_box.width * 0.5;
    let click_y = latest_box.y + latest_box.height * 0.5;
    harness_frame!(
        h,
        InputState {
            mouse_x: click_x,
            mouse_y: click_y,
            down: true,
            pressed: true,
            ..base_input
        },
        |c, x| {
            let cfg = RollFeedDockConfig {
                id: "test-roll-dock",
                scroll_id: "test-roll-scroll",
                card_id_prefix: "test-roll-card",
                title: "Rzuty (Roll20)",
                count_badge: "2",
                empty_text: "Brak rzutów",
                entries: &entries,
                collapsed: false,
                max_height: None,
                header_meta: Some(ElementMeta::new("roll-dock-hdr", "button")),
                list_meta: Some(ElementMeta::new("roll-dock-list", "region")),
            };
            outcome = ui_roll_feed_dock(&mut c, &mut x, &mut scroll, &cfg);
        }
    );
    assert_eq!(outcome.clicked_index, Some(1));
    assert!(!outcome.toggled);

    // Release mouse button before next click
    harness_frame!(h, base_input, |c, x| {
        let cfg = RollFeedDockConfig {
            id: "test-roll-dock",
            scroll_id: "test-roll-scroll",
            card_id_prefix: "test-roll-card",
            title: "Rzuty (Roll20)",
            count_badge: "2",
            empty_text: "Brak rzutów",
            entries: &entries,
            collapsed: false,
            max_height: None,
            header_meta: Some(ElementMeta::new("roll-dock-hdr", "button")),
            list_meta: Some(ElementMeta::new("roll-dock-list", "region")),
        };
        let _ = ui_roll_feed_dock(&mut c, &mut x, &mut scroll, &cfg);
    });

    // Click the header to toggle collapse
    let hdr_box = h.sink.bbox_of("roll-dock-hdr");
    harness_frame!(
        h,
        InputState {
            mouse_x: hdr_box.x + hdr_box.width * 0.5,
            mouse_y: hdr_box.y + hdr_box.height * 0.5,
            down: true,
            pressed: true,
            ..base_input
        },
        |c, x| {
            let cfg = RollFeedDockConfig {
                id: "test-roll-dock",
                scroll_id: "test-roll-scroll",
                card_id_prefix: "test-roll-card",
                title: "Rzuty (Roll20)",
                count_badge: "2",
                empty_text: "Brak rzutów",
                entries: &entries,
                collapsed: false,
                max_height: None,
                header_meta: Some(ElementMeta::new("roll-dock-hdr", "button")),
                list_meta: Some(ElementMeta::new("roll-dock-list", "region")),
            };
            outcome = ui_roll_feed_dock(&mut c, &mut x, &mut scroll, &cfg);
        }
    );
    assert!(outcome.toggled);
}

#[test]
fn budget_slider_renders_split_labels_and_drags() {
    use crate::controls::{BudgetSliderConfig, SliderState, ui_budget_slider};

    let mut h = HeadlessHarness::new(800.0, 500.0);
    let mut slider = SliderState::new(0.5);
    let base = InputState {
        width: 800.0,
        height: 500.0,
        ..InputState::default()
    };

    harness_frame!(h, base, |c, x| {
        ui_budget_slider(
            &mut c,
            &mut x,
            &BudgetSliderConfig {
                track_id: "bs-track",
                fill_id: "bs-fill",
                width: fixed!(420.0),
                spend_label: "Koszt: 100 Ag",
                spend_short: "100 Ag",
                keep_label: "Zostanie: 100 Ag",
                keep_short: "100 Ag",
                spend_tone: Tone::Amber,
                keep_tone: Tone::Sky,
                disabled: false,
                meta: Some(ElementMeta::new("bs-track", "slider")),
            },
            &mut slider,
        );
    });
    assert!(h.sink.has_test_id("bs-track"));
    assert!(h.sink.has_text("Koszt: 100 Ag"));
    assert!(h.sink.has_text("Zostanie: 100 Ag"));

    let tr = h.sink.bbox_of("bs-track");
    harness_frame!(
        h,
        InputState {
            mouse_x: tr.x + tr.width * 0.25,
            mouse_y: tr.y + tr.height * 0.5,
            down: true,
            ..base
        },
        |c, x| {
            ui_budget_slider(
                &mut c,
                &mut x,
                &BudgetSliderConfig {
                    track_id: "bs-track",
                    fill_id: "bs-fill",
                    width: fixed!(420.0),
                    spend_label: "Koszt: 50 Ag",
                    spend_short: "50 Ag",
                    keep_label: "Zostanie: 150 Ag",
                    keep_short: "150 Ag",
                    spend_tone: Tone::Amber,
                    keep_tone: Tone::Sky,
                    disabled: false,
                    meta: Some(ElementMeta::new("bs-track", "slider")),
                },
                &mut slider,
            );
        }
    );
    assert!(slider.dragging);
    assert!(slider.value < 0.35, "slider should move near 0.25, got {}", slider.value);
}

#[test]
fn budget_slider_grow_width_does_not_drift_over_frames() {
    use crate::controls::{BudgetSliderConfig, SliderState, ui_budget_slider};

    let mut h = HeadlessHarness::new(800.0, 500.0);
    let base = InputState {
        width: 800.0,
        height: 500.0,
        ..InputState::default()
    };

    for &pct in &[1.0_f32, 0.5, 0.0] {
        let mut slider = SliderState::new(pct);
        for frame in 0..10 {
            harness_frame!(h, base, |c, x| {
                let mut parent = Declaration::new();
                parent
                    .layout()
                    .width(fixed!(500.0))
                    .direction(LayoutDirection::TopToBottom)
                    .end();
                c.with(&parent, |c| {
                    ui_budget_slider(
                        c,
                        &mut x,
                        &BudgetSliderConfig {
                            track_id: "bs-grow-track",
                            fill_id: "bs-grow-fill",
                            width: grow!(),
                            spend_label: "Koszt: 200 Ag",
                            spend_short: "200 Ag",
                            keep_label: "Zostanie: 0 Ag",
                            keep_short: "0 Ag",
                            spend_tone: Tone::Amber,
                            keep_tone: Tone::Sky,
                            disabled: false,
                            meta: Some(ElementMeta::new("bs-grow-track", "slider")),
                        },
                        &mut slider,
                    );
                });
            });
            let tr = h.sink.bbox_of("bs-grow-track");
            assert!(
                (tr.width - 500.0).abs() <= 0.5,
                "pct={pct} frame={frame}: grow!() budget slider drifted to width={} (expected 500.0)",
                tr.width
            );
        }
    }
}

#[test]
fn toast_animates_slide_alpha_and_countdown_progress() {
    let mut h = HeadlessHarness::new(800.0, 500.0);
    let mut toasts = ToastQueue::default();
    toasts.push("Użyto: Opatrunek (+6 HP)", Tone::Emerald, 2.0);

    // Frame 0 (elapsed = 0.0): still renders with test_id, starts slid up & faded.
    let render_once = |h: &mut HeadlessHarness, toasts: &ToastQueue| {
        harness_idle_at!(*h, 0.0, 0.0, |c, x| {
            let tv: Vec<ToastView<'_>> = toasts
                .entries
                .iter()
                .map(|e| {
                    ToastView::from_entry(
                        e,
                        Some(ElementMeta::new("toast-anim-0", "status")),
                        Some(ElementMeta::new("toast-anim-x-0", "button")),
                    )
                })
                .collect();
            ui_toast_viewport(&mut c, &mut x, "toasts-anim", &tv);
        });
    };

    render_once(&mut h, &toasts);
    assert!(h.sink.has_test_id("toast-anim-0"));
    let y_start = h.sink.bbox_of("toast-anim-0").y;
    let alpha_start = toasts.entries[0].anim_alpha();
    assert!(alpha_start < 0.1);

    // After 0.2s: entrance finished -> slid down into resting y, full alpha, progress < 1.0
    toasts.tick(0.2);
    render_once(&mut h, &toasts);
    let y_settled = h.sink.bbox_of("toast-anim-0").y;
    assert!(
        y_settled > y_start + 10.0,
        "toast should slide down during entrance (start={y_start}, settled={y_settled})"
    );
    assert!((toasts.entries[0].anim_alpha() - 1.0).abs() < 1e-4);
    assert!(toasts.entries[0].progress() < 0.95 && toasts.entries[0].progress() > 0.85);

    // Near expiry (remaining = 0.05s): alpha fades out smoothly before removal
    toasts.tick(1.75);
    assert!(toasts.entries[0].anim_alpha() < 0.5);
    toasts.tick(0.1);
    assert!(toasts.entries.is_empty());
}

#[test]
fn reveal_animates_fast_and_is_interruptible() {
    use crate::layout::{RevealMap, StripCardConfig, ui_strip_card, ui_text_nowrap};
    use crate::theme::FONT_SANS;

    let mut h = HeadlessHarness::new(600.0, 500.0);
    let mut reveals: RevealMap<u32> = RevealMap::new();
    let base = InputState {
        width: 600.0,
        height: 500.0,
        dt: 1.0 / 60.0,
        ..InputState::default()
    };

    let render_card = |h: &mut HeadlessHarness, reveals: &RevealMap<u32>| {
        harness_frame!(*h, base, |c, x| {
            let mut root = Declaration::new();
            root.layout()
                .width(fixed!(420.0))
                .direction(LayoutDirection::TopToBottom)
                .end();
            c.with(&root, |c| {
                let st = reveals.state(&1);
                let cfg = StripCardConfig {
                    header_meta: Some(ElementMeta::new("rev-hdr", "button")),
                    reveal: Some(st),
                    ..StripCardConfig::new(
                        c.id("rev-outer"),
                        c.id("rev-hdr"),
                        c.id("rev-body"),
                        st.open,
                        x.theme,
                    )
                };
                ui_strip_card(
                    c,
                    &mut x,
                    &cfg,
                    |c, x| {
                        ui_text_nowrap(c, "Item", FONT_SANS, x.theme.font_sm, x.theme.text_primary);
                    },
                    |c, x| {
                        let mut box_decl = Declaration::new();
                        box_decl.layout().width(grow!()).height(fixed!(100.0)).end();
                        c.with(&box_decl, |c| {
                            ui_text_nowrap(c, "DrawerBody", FONT_SANS, x.theme.font_sm, x.theme.text_primary);
                        });
                    },
                );
            });
        });
    };

    // Initially closed
    render_card(&mut h, &reveals);
    assert!(!h.sink.has_text("DrawerBody"));

    // Toggle open -> frame 0 clips to 1px while measuring natural height, then springs open fast
    reveals.toggle(1);
    render_card(&mut h, &reveals);
    assert!(reveals.contains(&1));
    assert!(reveals.is_animating());

    // After ~3 frames (~50ms): midway through reveal
    for _ in 0..3 {
        reveals.tick(1.0 / 60.0);
        render_card(&mut h, &reveals);
    }
    let mid_p = reveals.state(&1).progress;
    assert!(mid_p > 0.3 && mid_p < 0.99, "expected mid-flight progress, got {mid_p}");

    // Interrupt mid-flight: toggle closed -> reverses smoothly back to 0 and auto-prunes
    reveals.toggle(1);
    assert!(!reveals.contains(&1));
    for _ in 0..16 {
        reveals.tick(1.0 / 60.0);
        render_card(&mut h, &reveals);
    }
    assert!(!reveals.is_animating());
    assert!(!h.sink.has_text("DrawerBody"));
}

#[test]
fn tooltip_fade_and_slide_on_hover() {
    let mut h = HeadlessHarness::new(600.0, 400.0);
    let rows = [TooltipRow {
        label: "Baza",
        value: "+10",
        tone: Tone::Emerald,
    }];

    let render = |h: &mut HeadlessHarness, mx: f32, my: f32, dt: f32| {
        harness_frame!(
            *h,
            InputState {
                width: 600.0,
                height: 400.0,
                mouse_x: mx,
                mouse_y: my,
                dt,
                ..InputState::default()
            },
            |c, x| {
                let mut root = Declaration::new();
                root.layout().width(fixed!(160.0)).height(fixed!(40.0)).end();
                c.with(&root, |c| {
                    ui_tooltip_box(
                        c,
                        &mut x,
                        &TooltipBoxConfig {
                            id: "stat-tip",
                            tooltip_title: "Szczegóły HP",
                            rows: &rows,
                            placement: TooltipPlacement::Below,
                            meta: Some(ElementMeta::new("stat-host", "status")),
                            popup_meta: Some(ElementMeta::new("stat-pop", "tooltip")),
                        },
                        |c, x| {
                            crate::layout::ui_text_nowrap(
                                c,
                                "ZDROWIE",
                                crate::theme::FONT_SANS,
                                x.theme.font_sm,
                                x.theme.text_primary,
                            );
                        },
                    );
                });
            }
        );
    };

    // Frame 0: establish host bbox, pointer outside
    render(&mut h, 500.0, 300.0, 0.016);
    assert!(!h.sink.has_test_id("stat-pop"));
    let (hx, hy) = h.sink.center_of("stat-host");

    // Frame 1: first hover frame -> popup appears slightly shifted up (minimal 4px slide)
    render(&mut h, hx, hy, 0.016);
    assert!(h.sink.has_test_id("stat-pop"));
    let y_start = h.sink.bbox_of("stat-pop").y;

    // After 100ms of hovering: settled ~4px lower
    render(&mut h, hx, hy, 0.1);
    let y_settled = h.sink.bbox_of("stat-pop").y;
    assert!(
        (y_settled - y_start - 4.0).abs() < 0.5,
        "tooltip should glide ~4px down into place (start={y_start}, settled={y_settled})"
    );

    // Move away -> instant hide and timer reset
    render(&mut h, 500.0, 300.0, 0.016);
    assert!(!h.sink.has_test_id("stat-pop"));
}
