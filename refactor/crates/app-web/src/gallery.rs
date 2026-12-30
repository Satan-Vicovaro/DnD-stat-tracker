use clay_layout::{
    ClayLayoutScope, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, Padding},
};
use ui_kit::{
    context::{ElementMeta, OverlayKind, UiContext},
    controls::{
        BudgetSliderConfig, ButtonConfig, ButtonSize, ButtonStyle, CheckboxConfig, ChoiceOption,
        SliderConfig, SliderState, ToggleConfig, ToggleState, ui_budget_slider, ui_button,
        ui_checkbox, ui_radio_group, ui_segmented_control, ui_slider, ui_toggle,
    },
    dice::{DieShape, DieTokenView, DieTone, RollEntryView, ui_roll_entry_card},
    display::{
        AlertConfig, BarSegment, EmptyStateConfig, ProgressBarConfig, TableCell, TableColumn,
        TableConfig, TableRow, ui_alert, ui_badge, ui_empty_state, ui_progress_bar,
        ui_segmented_bar, ui_status_dot, ui_table,
    },
    inputs::{
        CounterTileConfig, SelectConfig, SelectState, StepperAction, StepperConfig, StepperSize,
        TextAreaConfig, TextInputConfig, ui_counter_tile, ui_select, ui_stepper, ui_text_area,
        ui_text_input,
    },
    layout::{
        CardConfig, RevealState, ScrollAreaConfig, ScrollState, SectionHeaderConfig, ui_card,
        ui_col, ui_divider, ui_grow, ui_row, ui_row_aligned, ui_row_center, ui_scroll_area,
        ui_section_header, ui_text,
    },
    overlays::{
        AccordionConfig, ModalConfig, ModalSize, RadialMenuConfig, RadialMenuState, RadialOption,
        TabItem, TabStyle, TabsConfig, ToastQueue, TooltipBoxConfig, TooltipPlacement, TooltipRow,
        ui_accordion, ui_modal, ui_radial_menu, ui_tabs, ui_tooltip_box,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, MetalTone, Tone},
};

const SLIDER_W: f32 = 280.0;
const TABLE_SCROLL_H: f32 = 165.0;
const MAX_STEPPER_VAL: i32 = 99;

const SELECT_OPTS: &[ChoiceOption<'static>] = &[
    ChoiceOption { label: "Wojownik", meta: Some(ElementMeta::new("gal-sel-0", "option")) },
    ChoiceOption { label: "Łucznik", meta: Some(ElementMeta::new("gal-sel-1", "option")) },
    ChoiceOption { label: "Mag", meta: Some(ElementMeta::new("gal-sel-2", "option")) },
    ChoiceOption { label: "Bard", meta: Some(ElementMeta::new("gal-sel-3", "option")) },
];

const RADIO_OPTS: &[ChoiceOption<'static>] = &[
    ChoiceOption { label: "Opcja A", meta: Some(ElementMeta::new("gal-rad-0", "radio")) },
    ChoiceOption { label: "Opcja B", meta: Some(ElementMeta::new("gal-rad-1", "radio")) },
    ChoiceOption { label: "Opcja C", meta: Some(ElementMeta::new("gal-rad-2", "radio")) },
];

const SEG_OPTS: &[ChoiceOption<'static>] = &[
    ChoiceOption { label: "Fizyczne", meta: Some(ElementMeta::new("gal-seg-0", "radio")) },
    ChoiceOption { label: "Magiczne", meta: Some(ElementMeta::new("gal-seg-1", "radio")) },
    ChoiceOption { label: "Prawdziwe", meta: Some(ElementMeta::new("gal-seg-2", "radio")) },
];

const RADIAL_OPTIONS: &[RadialOption] = &[
    RadialOption { label: "Atak", meta: ElementMeta::new("gal-rad-atk", "menuitem") },
    RadialOption { label: "Obrona", meta: ElementMeta::new("gal-rad-def", "menuitem") },
    RadialOption { label: "Magia", meta: ElementMeta::new("gal-rad-mag", "menuitem") },
    RadialOption { label: "Mikstura", meta: ElementMeta::new("gal-rad-item", "menuitem") },
];

const RADIAL_CFG: RadialMenuConfig = RadialMenuConfig {
    trigger_id: "gal-radial-trig",
    option_prefix: "gal-radial-opt",
    default_label: "Akcja",
    options: RADIAL_OPTIONS,
    trigger_size: 68.0,
    option_size: 56.0,
    radius: 78.0,
    anim_speed: 6.0,
    z_index: 30,
    stage_padding: 14.0,
    trigger_meta: Some(ElementMeta::new("gal-radial-trigger", "button")),
};

const TABLE_COLS: &[TableColumn<'static>] = &[
    TableColumn { header: "#", width: fixed!(44.0), align_right: false },
    TableColumn { header: "Element", width: grow!(), align_right: false },
    TableColumn { header: "Typ", width: fixed!(110.0), align_right: false },
    TableColumn { header: "Stan", width: fixed!(88.0), align_right: true },
];

const TABLE_DATA: [([TableCell<'static>; 4], Option<Tone>, ElementMeta); 6] = [
    ([TableCell::mono("01", None), TableCell::text("Miecz Półtoraręczny"), TableCell::text("Broń"), TableCell::badge("OK", Tone::Emerald)], None, ElementMeta::new("gal-row-0", "row")),
    ([TableCell::mono("02", None), TableCell::text("Łuk Długi Cisowy"), TableCell::text("Broń"), TableCell::badge("OK", Tone::Emerald)], None, ElementMeta::new("gal-row-1", "row")),
    ([TableCell::mono("03", None), TableCell::text("Napierśnik Płytowy"), TableCell::text("Zbroja"), TableCell::badge("8/10", Tone::Sky)], None, ElementMeta::new("gal-row-2", "row")),
    ([TableCell::mono("04", Some(Tone::Amber)), TableCell::text("Cios Egzekutora"), TableCell::text("Akcja"), TableCell::badge("10+", Tone::Amber)], Some(Tone::Amber), ElementMeta::new("gal-row-3", "row")),
    ([TableCell::mono("05", None), TableCell::text("Mikstura Leczenia"), TableCell::text("Użytkowy"), TableCell::badge("x2", Tone::Teal)], None, ElementMeta::new("gal-row-4", "row")),
    ([TableCell::mono("06", None), TableCell::text("Karwasze Skórzane"), TableCell::text("Zbroja"), TableCell::badge("0/4", Tone::Rose)], Some(Tone::Rose), ElementMeta::new("gal-row-5", "row")),
];

pub struct GalleryState {
    pub read_only: bool,
    pub modal_open: bool,
    pub text_val: String,
    pub search_val: String,
    pub pass_val: String,
    pub area_val: String,
    pub stepper_val: i32,
    pub checked: bool,
    pub radio_idx: usize,
    pub seg_idx: usize,
    pub select_idx: usize,
    pub tab_underline: usize,
    pub tab_pills: usize,
    pub alert_open: bool,
    pub selected_row: Option<usize>,
    pub clicks: u32,
    pub toasts: ToastQueue,
}

impl Default for GalleryState {
    fn default() -> Self {
        Self {
            read_only: false,
            modal_open: false,
            text_val: "Żółty łuk elficki".to_string(),
            search_val: String::new(),
            pass_val: "tajne-haslo".to_string(),
            area_val: "Notatka z polskimi znakami:\nZażółć gęślą jaźń.".to_string(),
            stepper_val: 5,
            checked: true,
            radio_idx: 0,
            seg_idx: 0,
            select_idx: 1,
            tab_underline: 0,
            tab_pills: 0,
            alert_open: true,
            selected_row: Some(0),
            clicks: 0,
            toasts: ToastQueue::default(),
        }
    }
}

pub struct GalleryWidgets {
    pub ro_toggle: ToggleState,
    pub demo_toggle: ToggleState,
    pub select: SelectState,
    pub slider: SliderState,
    pub accordion_open: RevealState,
    pub radial: RadialMenuState,
    pub page_scroll: ScrollState,
    pub table_scroll: ScrollState,
    pub actions: Vec<GalleryAction>,
}

impl Default for GalleryWidgets {
    fn default() -> Self {
        Self {
            ro_toggle: ToggleState::new(false),
            demo_toggle: ToggleState::new(true),
            select: SelectState::default(),
            slider: SliderState::new(0.65),
            accordion_open: RevealState::new(true),
            radial: RadialMenuState::default(),
            page_scroll: ScrollState::default(),
            table_scroll: ScrollState::default(),
            actions: Vec::new(),
        }
    }
}

#[derive(Default)]
pub struct GalleryStrings {
    pub stepper: String,
    pub slider_pct: String,
    pub click_badge: String,
}

impl GalleryStrings {
    pub fn rebuild(&mut self, state: &GalleryState, widgets: &GalleryWidgets) {
        self.stepper = state.stepper_val.to_string();
        self.slider_pct = format!("{}%", (widgets.slider.value * 100.0 + 0.5) as i32);
        self.click_badge = format!("Kliknięcia: {}", state.clicks);
    }
}

#[derive(Debug, Clone)]
pub enum GalleryAction {
    ToggleReadOnly(bool),
    OpenModal,
    CloseModal,
    PushToast(&'static str, Tone),
    DismissToast(u32),
    ClickButton(&'static str),
    ClearSearch,
    StepperDelta(i32),
    ToggleCheckbox,
    PickRadio(usize),
    PickSegment(usize),
    PickSelect(usize),
    PickUnderlineTab(usize),
    PickPillsTab(usize),
    DismissAlert,
    RestoreAlert,
    SelectRow(usize),
}

pub fn render_gallery<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    state: &'render GalleryState,
    strings: &'render GalleryStrings,
    widgets: &mut GalleryWidgets,
) {
    let t = ctx.theme;
    ui_col(clay, t.space_lg, |clay| {
        ui_row(clay, t.space_lg, |clay| {
            render_controls_card(clay, ctx, state, strings, widgets);
            render_inputs_card(clay, ctx, state, strings, widgets);
        });
        ui_row(clay, t.space_lg, |clay| {
            render_display_table_card(clay, ctx, state, widgets);
            render_overlays_card(clay, ctx, widgets);
        });
    });
}

fn render_controls_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    state: &'render GalleryState,
    strings: &'render GalleryStrings,
    widgets: &mut GalleryWidgets,
) {
    let t = ctx.theme;
    ui_card(clay, ctx, &CardConfig::new("gal-controls-card"), |clay, ctx| {
        ui_section_header(
            clay,
            ctx,
            &SectionHeaderConfig {
                id: "gal-controls-hdr",
                title: "Przyciski & Kontrolki",
                subtitle: Some("Button, Checkbox, Toggle, Radio, Segmented, Slider"),
                badge: Some((strings.click_badge.as_str(), Tone::Primary)),
                tone: Some(Tone::Primary),
            },
        );

        ui_row(clay, t.space_xs, |clay| {
            const BTNS: [(&str, &str, ButtonStyle, bool); 5] = [
                ("gal-btn-pri", "Primary", ButtonStyle::Solid(Tone::Primary), false),
                ("gal-btn-amb", "Amber", ButtonStyle::Subtle(Tone::Amber), false),
                ("gal-btn-out", "Outline", ButtonStyle::Outline(Tone::Emerald), false),
                ("gal-btn-gho", "Ghost", ButtonStyle::Ghost, false),
                ("gal-btn-dis", "Disabled", ButtonStyle::Solid(Tone::Neutral), true),
            ];
            for (id, label, style, disabled) in BTNS {
                let cfg = ButtonConfig::new(id, label)
                    .with_style(style)
                    .with_size(ButtonSize::Sm)
                    .with_disabled(disabled)
                    .with_test_id();
                if ui_button(clay, ctx, &cfg) {
                    widgets.actions.push(GalleryAction::ClickButton(label));
                }
            }
        });

        ui_row(clay, t.space_lg, |clay| {
            if ui_checkbox(
                clay,
                ctx,
                &CheckboxConfig {
                    id: "gal-cb",
                    label: "Checkbox",
                    checked: state.checked,
                    disabled: false,
                    tone: Tone::Emerald,
                    meta: Some(ElementMeta::new("gal-cb", "checkbox")),
                },
            ) {
                widgets.actions.push(GalleryAction::ToggleCheckbox);
            }

            ui_toggle(
                clay,
                ctx,
                &ToggleConfig {
                    id: "gal-tg",
                    label: Some("Przełącznik"),
                    disabled: false,
                    bypass_readonly: false,
                    tone: Tone::Purple,
                    meta: Some(ElementMeta::new("gal-tg", "switch")),
                },
                &mut widgets.demo_toggle,
            );
        });

        ui_divider(clay, ctx, "gal-ctrl-div");

        ui_row(clay, t.space_lg, |clay| {
            ui_col(clay, t.space_xs, |clay| {
                if let Some(i) = ui_radio_group(clay, ctx, "gal-radios", RADIO_OPTS, state.radio_idx, false) {
                    widgets.actions.push(GalleryAction::PickRadio(i));
                }
            });
            ui_col(clay, t.space_sm, |clay| {
                if let Some(i) = ui_segmented_control(
                    clay,
                    ctx,
                    "gal-seg",
                    SEG_OPTS,
                    state.seg_idx,
                    Tone::Amber,
                    false,
                ) {
                    widgets.actions.push(GalleryAction::PickSegment(i));
                }

                ui_row_center(clay, t.space_sm, |clay| {
                    ui_grow(clay, |clay| {
                        ui_text(clay, "Suwak", FONT_SANS_BOLD, t.font_xs, t.text_secondary);
                    });
                    ui_text(
                        clay,
                        strings.slider_pct.as_str(),
                        FONT_MONO,
                        t.font_xs,
                        t.palette(Tone::Emerald).text_bright,
                    );
                });
                ui_slider(
                    clay,
                    ctx,
                    &SliderConfig {
                        track_id: "gal-slider-track",
                        fill_id: "gal-slider-fill",
                        width: SLIDER_W,
                        height: t.slider_h,
                        tone: Tone::Emerald,
                        disabled: false,
                        meta: Some(ElementMeta::new("gal-slider", "slider")),
                    },
                    &mut widgets.slider,
                );
                ui_budget_slider(
                    clay,
                    ctx,
                    &BudgetSliderConfig {
                        track_id: "gal-budget-track",
                        fill_id: "gal-budget-fill",
                        width: fixed!(SLIDER_W),
                        spend_label: "Koszt: 50 Ag",
                        spend_short: "50 Ag",
                        keep_label: "Zostanie: 50 Ag",
                        keep_short: "50 Ag",
                        spend_tone: Tone::Amber,
                        keep_tone: Tone::Sky,
                        disabled: false,
                        meta: Some(ElementMeta::new("gal-budget-track", "slider")),
                    },
                    &mut widgets.slider,
                );
            });
        });
    });
}

fn render_inputs_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    state: &'render GalleryState,
    strings: &'render GalleryStrings,
    widgets: &mut GalleryWidgets,
) {
    let t = ctx.theme;
    ui_card(clay, ctx, &CardConfig::new("gal-inputs-card"), |clay, ctx| {
        ui_section_header(
            clay,
            ctx,
            &SectionHeaderConfig {
                id: "gal-inputs-hdr",
                title: "Pola Tekstowe, Liczbowe & Wybór",
                subtitle: Some("Natywne nakładki <input>/<textarea>, Stepper, Select"),
                badge: Some(("UTF-8 PL", Tone::Amber)),
                tone: Some(Tone::Amber),
            },
        );

        ui_text_input(
            clay,
            ctx,
            &TextInputConfig {
                meta: Some(ElementMeta::new("gal-text-input", "textbox")),
                ..TextInputConfig::new("gal-text", state.text_val.as_str(), "Wpisz tekst...")
            },
        );

        ui_row(clay, t.space_sm, |clay| {
            let sr = ui_text_input(
                clay,
                ctx,
                &TextInputConfig {
                    kind: OverlayKind::Search,
                    clear_btn: Some(("gal-search-clear", ElementMeta::new("gal-search-clear", "button"))),
                    meta: Some(ElementMeta::new("gal-search-input", "searchbox")),
                    ..TextInputConfig::new("gal-search", state.search_val.as_str(), "Szukaj...")
                },
            );
            if sr.cleared {
                widgets.actions.push(GalleryAction::ClearSearch);
            }

            ui_text_input(
                clay,
                ctx,
                &TextInputConfig {
                    kind: OverlayKind::Password,
                    font_id: FONT_MONO,
                    meta: Some(ElementMeta::new("gal-pass-input", "textbox")),
                    ..TextInputConfig::new("gal-pass", state.pass_val.as_str(), "Hasło...")
                },
            );
        });

        ui_text_area(
            clay,
            ctx,
            &TextAreaConfig {
                rows: 3,
                meta: Some(ElementMeta::new("gal-textarea", "textbox")),
                ..TextAreaConfig::new("gal-ta", state.area_val.as_str(), "Pole wieloliniowe...")
            },
        );

        ui_row_center(clay, t.space_md, |clay| {
            let step_cfg = StepperConfig::new("gal-stepper", strings.stepper.as_str())
                .with_bounds(state.stepper_val > 0, state.stepper_val < MAX_STEPPER_VAL)
                .with_editable(true)
                .with_size(StepperSize::Md)
                .with_tone(Tone::Amber)
                .with_test_ids("gal-step-dec", Some("gal-step-val"), "gal-step-inc");
            match ui_stepper(clay, ctx, &step_cfg) {
                StepperAction::Decrement => widgets.actions.push(GalleryAction::StepperDelta(-1)),
                StepperAction::Increment => widgets.actions.push(GalleryAction::StepperDelta(1)),
                StepperAction::None | StepperAction::FocusInput => {}
            }

            if let Some(i) = ui_select(
                clay,
                ctx,
                &SelectConfig {
                    id: "gal-select",
                    options: SELECT_OPTS,
                    selected: state.select_idx,
                    width: grow!(),
                    disabled: false,
                    meta: Some(ElementMeta::new("gal-select", "combobox")),
                },
                &mut widgets.select,
            ) {
                widgets.actions.push(GalleryAction::PickSelect(i));
            }
        });

        match ui_counter_tile(
            clay,
            ctx,
            &CounterTileConfig {
                card_id: "gal-counter-tile",
                field_id: "gal-counter",
                symbol: "Au",
                label: "ZŁOTO",
                value_text: strings.stepper.as_str(),
                metal: MetalTone::Gold,
                can_decrement: state.stepper_val > 0,
                can_increment: state.stepper_val < MAX_STEPPER_VAL,
                editable: true,
                disabled: false,
                dec_id: "gal-ct-dec",
                val_id: "gal-ct-val",
                inc_id: "gal-ct-inc",
                dec_meta: Some(ElementMeta::new("gal-ct-dec", "button")),
                val_meta: Some(ElementMeta::new("gal-ct-val", "spinbutton")),
                inc_meta: Some(ElementMeta::new("gal-ct-inc", "button")),
            },
        ) {
            StepperAction::Decrement => widgets.actions.push(GalleryAction::StepperDelta(-1)),
            StepperAction::Increment => widgets.actions.push(GalleryAction::StepperDelta(1)),
            StepperAction::None | StepperAction::FocusInput => {}
        }
    });
}

const U_TAB_PANELS: [(Tone, &str, &str); 3] = [
    (
        Tone::Amber,
        "Zakładka: Przegląd",
        "Podsumowanie aktywnych kontrolek, odznak i pasków postępu.",
    ),
    (
        Tone::Sky,
        "Zakładka: Szczegóły",
        "Konfiguracja komponentów ui-kit, tonów kolorystycznych i układu Clay.",
    ),
    (
        Tone::Purple,
        "Zakładka: Historia",
        "Rejestr ostatnich zdarzeń i zmian stanu w galerii widżetów.",
    ),
];

fn render_display_table_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    state: &'render GalleryState,
    widgets: &mut GalleryWidgets,
) {
    let t = ctx.theme;
    let armor_only = state.tab_pills == 1;
    let mut filtered_indices: [usize; 6] = [0; 6];
    let mut row_views: Vec<TableRow<'static, 'static>> = Vec::with_capacity(TABLE_DATA.len());
    for (i, (cells, hl, meta)) in TABLE_DATA.iter().enumerate() {
        if armor_only && cells[2].text != "Zbroja" {
            continue;
        }
        filtered_indices[row_views.len()] = i;
        row_views.push(TableRow { cells, highlight_tone: *hl, meta: Some(*meta) });
    }
    let selected_visible_row = state.selected_row.and_then(|sel| {
        filtered_indices[..row_views.len()]
            .iter()
            .position(|&orig| orig == sel)
    });

    ui_card(clay, ctx, &CardConfig::new("gal-display-card"), |clay, ctx| {
        ui_section_header(
            clay,
            ctx,
            &SectionHeaderConfig {
                id: "gal-display-hdr",
                title: "Odznaki, Paski, Zakładki & Tabela",
                subtitle: Some("Badge, StatusDot, ProgressBar, SegmentedBar, Tabs, Alert, Table"),
                badge: Some(("Display", Tone::Sky)),
                tone: Some(Tone::Sky),
            },
        );

        ui_row_center(clay, t.space_xs, |clay| {
            ui_badge(clay, ctx, "gal-b0", "Primary", Tone::Primary, None);
            ui_badge(clay, ctx, "gal-b1", "Emerald", Tone::Emerald, None);
            ui_badge(clay, ctx, "gal-b2", "Amber", Tone::Amber, None);
            ui_badge(clay, ctx, "gal-b3", "Rose", Tone::Rose, None);
            ui_status_dot(clay, ctx, "gal-dot-on", "Online", Tone::Emerald, None);
            ui_status_dot(clay, ctx, "gal-dot-off", "Offline", Tone::Rose, None);
        });

        ui_progress_bar(
            clay,
            ctx,
            &ProgressBarConfig {
                id: "gal-pb",
                label: Some("Pasek postępu"),
                value_text: Some("72%"),
                ratio: 0.72,
                tone: Tone::Emerald,
                height: t.progress_h_md,
                meta: Some(ElementMeta::new("gal-pb", "progressbar")),
            },
        );
        let segs = [
            BarSegment { ratio: 0.5, tone: Tone::Emerald },
            BarSegment { ratio: 0.25, tone: Tone::Rose },
        ];
        ui_segmented_bar(clay, ctx, "gal-seg-bar", &segs, t.progress_h_sm, None);

        const U_TABS: [TabItem<'static>; 3] = [
            TabItem::new("Przegląd", Tone::Amber, Some(ElementMeta::new("gal-utab-0", "tab"))),
            TabItem::new("Szczegóły", Tone::Sky, Some(ElementMeta::new("gal-utab-1", "tab"))),
            TabItem::new("Historia", Tone::Purple, Some(ElementMeta::new("gal-utab-2", "tab"))),
        ];
        if let Some(i) = ui_tabs(
            clay,
            ctx,
            &TabsConfig {
                id: "gal-u-tabs",
                items: &U_TABS,
                selected: state.tab_underline,
                style: TabStyle::Underline,
                bypass_readonly: false,
            },
        ) {
            widgets.actions.push(GalleryAction::PickUnderlineTab(i));
        }

        let (panel_tone, panel_title, panel_desc) =
            U_TAB_PANELS[state.tab_underline.min(U_TAB_PANELS.len() - 1)];
        let panel_pal = t.palette(panel_tone);
        ui_card(
            clay,
            ctx,
            &CardConfig {
                padding: Some(t.space_sm),
                gap: Some(t.space_2xs),
                tone: Some(panel_tone),
                radius: Some(t.radius_sm),
                meta: Some(ElementMeta::new("gal-utab-panel", "tabpanel")),
                ..CardConfig::new("gal-utab-panel")
            },
            |clay, ctx| {
                ui_text(clay, panel_title, FONT_SANS_BOLD, ctx.theme.font_xs, panel_pal.text_bright);
                ui_text(clay, panel_desc, FONT_SANS, ctx.theme.font_xs, panel_pal.text);
            },
        );

        const P_TABS: [TabItem<'static>; 2] = [
            TabItem { badge: Some("6"), ..TabItem::new("Wszystkie", Tone::Primary, Some(ElementMeta::new("gal-ptab-0", "tab"))) },
            TabItem { badge: Some("2"), ..TabItem::new("Zbroje", Tone::Sky, Some(ElementMeta::new("gal-ptab-1", "tab"))) },
        ];
        if let Some(i) = ui_tabs(
            clay,
            ctx,
            &TabsConfig {
                id: "gal-p-tabs",
                items: &P_TABS,
                selected: state.tab_pills,
                style: TabStyle::Pills,
                bypass_readonly: false,
            },
        ) {
            widgets.actions.push(GalleryAction::PickPillsTab(i));
        }

        if state.alert_open {
            if ui_alert(
                clay,
                ctx,
                &AlertConfig {
                    id: "gal-alert",
                    title: "Komunikat informacyjny",
                    message: Some("Kliknij ×, aby zamknąć alert."),
                    tone: Tone::Sky,
                    dismissible: true,
                    dismiss_meta: Some(ElementMeta::new("gal-alert-x", "button")),
                    meta: Some(ElementMeta::new("gal-alert", "alert")),
                },
            ) {
                widgets.actions.push(GalleryAction::DismissAlert);
            }
        } else if ui_empty_state(
            clay,
            ctx,
            &EmptyStateConfig {
                id: "gal-empty",
                title: "Brak aktywnych alertów",
                description: "Przykład komponentu EmptyState z przyciskiem CTA.",
                action_label: Some("Przywróć alert"),
                action_tone: Tone::Amber,
                action_meta: Some(ElementMeta::new("gal-empty-btn", "button")),
                meta: Some(ElementMeta::new("gal-empty", "region")),
            },
        ) {
            widgets.actions.push(GalleryAction::RestoreAlert);
        }

        let mut tbl_scroll = widgets.table_scroll;
        ui_scroll_area(
            clay,
            ctx,
            &ScrollAreaConfig {
                meta: Some(ElementMeta::new("gal-table-scroll", "region")),
                scrollbar_meta: Some(ElementMeta::new("gal-table-scrollbar", "scrollbar")),
                ..ScrollAreaConfig::new("gal-table-scroll", fixed!(TABLE_SCROLL_H))
            },
            &mut tbl_scroll,
            |clay, ctx| {
                if let Some(row) = ui_table(
                    clay,
                    ctx,
                    &TableConfig {
                        id: "gal-table",
                        columns: TABLE_COLS,
                        rows: &row_views,
                        selected_row: selected_visible_row,
                        clickable: true,
                        meta: Some(ElementMeta::new("gal-table", "table")),
                    },
                ) && let Some(&orig) = filtered_indices.get(row)
                {
                    widgets.actions.push(GalleryAction::SelectRow(orig));
                }
            },
        );
        widgets.table_scroll = tbl_scroll;
    });
}

fn render_overlays_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    widgets: &mut GalleryWidgets,
) {
    let t = ctx.theme;
    ui_card(clay, ctx, &CardConfig::new("gal-overlays-card"), |clay, ctx| {
        ui_section_header(
            clay,
            ctx,
            &SectionHeaderConfig {
                id: "gal-overlays-hdr",
                title: "Akordeon, Tooltip, Modal, Toast & Menu Kołowe",
                subtitle: Some("Komponenty pływające i warstwy nakładek"),
                badge: Some(("Overlays", Tone::Purple)),
                tone: Some(Tone::Purple),
            },
        );

        ui_accordion(
            clay,
            ctx,
            &AccordionConfig {
                id: "gal-acc",
                title: "Sekcja rozwijana (Accordion)",
                subtitle: Some("Kliknij nagłówek, aby zwinąć lub rozwinąć"),
                badge: Some(("INFO", Tone::Sky)),
                tone: Tone::Sky,
                bypass_readonly: false,
                header_meta: Some(ElementMeta::new("gal-acc-hdr", "button")),
            },
            &mut widgets.accordion_open,
            |clay, ctx| {
                ui_text(
                    clay,
                    "Treść wewnątrz akordeonu. Clay przelicza wysokość dynamicznie bez przebudowy DOM.",
                    FONT_SANS,
                    ctx.theme.font_xs,
                    ctx.theme.text_secondary,
                );
            },
        );

        const TT_ROWS: [TooltipRow<'static>; 2] = [
            TooltipRow { label: "Baza:", value: "+10", tone: Tone::Emerald },
            TooltipRow { label: "Bonus:", value: "+4", tone: Tone::Amber },
        ];
        ui_tooltip_box(
            clay,
            ctx,
            &TooltipBoxConfig {
                id: "gal-tt-host",
                tooltip_title: "Rozbicie (Tooltip)",
                rows: &TT_ROWS,
                placement: TooltipPlacement::Above,
                meta: Some(ElementMeta::new("gal-tt-host", "region")),
                popup_meta: Some(ElementMeta::new("gal-tt-pop", "tooltip")),
            },
            |clay, _| {
                let pal = t.palette(Tone::Teal);
                let mut pill = Declaration::new();
                pill.layout()
                    .width(grow!())
                    .padding(Padding::all(t.space_sm))
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Center,
                        LayoutAlignmentY::Center,
                    ))
                    .end()
                    .corner_radius()
                    .all(t.radius_sm)
                    .end()
                    .border()
                    .color(pal.border)
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(pal.bg_subtle);
                clay.with(&pill, |clay| {
                    ui_text(clay, "Najedź kursorem, aby zobaczyć Tooltip", FONT_SANS_BOLD, t.font_xs, pal.text_bright);
                });
            },
        );

        ui_row_aligned(
            clay,
            t.space_md,
            LayoutAlignmentX::Center,
            LayoutAlignmentY::Center,
            |clay| {
                let stage_size = RADIAL_CFG.stage_size();
                let mut stage = Declaration::new();
                stage
                    .layout()
                    .width(fixed!(stage_size))
                    .height(fixed!(stage_size))
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Center,
                        LayoutAlignmentY::Center,
                    ))
                    .end()
                    .corner_radius()
                    .all(t.radius_md)
                    .end()
                    .border()
                    .color(t.border_subtle)
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(t.bg_sunken);
                clay.with(&stage, |clay| {
                    ui_radial_menu(clay, ctx, &RADIAL_CFG, &mut widgets.radial);
                });

                ui_col(clay, t.space_xs, |clay| {
                    let modal_cfg = ButtonConfig::new("gal-open-modal", "Otwórz Modal")
                        .with_style(ButtonStyle::Solid(Tone::Purple))
                        .with_size(ButtonSize::Sm)
                        .with_fill_width(true)
                        .with_test_id();
                    if ui_button(clay, ctx, &modal_cfg) {
                        widgets.actions.push(GalleryAction::OpenModal);
                    }

                    let ok_toast = ButtonConfig::new("gal-toast-ok", "Toast: Sukces")
                        .with_style(ButtonStyle::Subtle(Tone::Emerald))
                        .with_size(ButtonSize::Sm)
                        .with_fill_width(true)
                        .with_test_id();
                    if ui_button(clay, ctx, &ok_toast) {
                        widgets
                            .actions
                            .push(GalleryAction::PushToast("Operacja zakończona sukcesem!", Tone::Emerald));
                    }

                    let warn_toast = ButtonConfig::new("gal-toast-warn", "Toast: Uwaga")
                        .with_style(ButtonStyle::Subtle(Tone::Amber))
                        .with_size(ButtonSize::Sm)
                        .with_fill_width(true)
                        .with_test_id();
                    if ui_button(clay, ctx, &warn_toast) {
                        widgets
                            .actions
                            .push(GalleryAction::PushToast("Przykładowe ostrzeżenie.", Tone::Amber));
                    }

                    let sample_dice = [
                        DieTokenView { shape: DieShape::D20, value: "1", tone: DieTone::CritFail },
                        DieTokenView { shape: DieShape::D20, value: "14", tone: DieTone::Normal },
                        DieTokenView { shape: DieShape::D20, value: "20", tone: DieTone::CritSuccess },
                    ];
                    let sample_roll = RollEntryView {
                        sender: "Khorak:",
                        show_sender: true,
                        formula: "rolling 3d20",
                        dice: &sample_dice,
                        total: "35",
                        action_hint: Some("Kliknij → karty"),
                        is_latest: true,
                        meta: Some(ElementMeta::new("gal-roll-card", "button")),
                    };
                    if ui_roll_entry_card(clay, ctx, "gal-roll", 0, &sample_roll) {
                        widgets
                            .actions
                            .push(GalleryAction::PushToast("Wybrano rzut: 1, 14, 20", Tone::Sky));
                    }
                });
            },
        );
    });
}

pub fn render_demo_modal<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    widgets: &mut GalleryWidgets,
) {
    let mut close_req = false;
    let modal_close = ui_modal(
        clay,
        ctx,
        &ModalConfig {
            id: "gal-modal",
            title: "Przykładowe Okno Modalne",
            subtitle: Some("Blokuje tło i zamyka się przyciskiem, kliknięciem tła lub Escape"),
            size: ModalSize::Sm,
            tone: Tone::Purple,
            backdrop_meta: Some(ElementMeta::new("modal-backdrop", "dialog")),
            dialog_meta: Some(ElementMeta::new("modal-dialog", "document")),
            close_meta: Some(ElementMeta::new("modal-close", "button")),
        },
        |clay, ctx| {
            ui_text(
                clay,
                "Ten komponent pochodzi bezpośrednio z crates/ui-kit i obsługuje warstwy nakładek.",
                FONT_SANS,
                ctx.theme.font_sm,
                ctx.theme.text_secondary,
            );
        },
        |clay, ctx| {
            let close_cfg = ButtonConfig::new("modal-ok", "Zamknij")
                .with_style(ButtonStyle::Solid(Tone::Purple))
                .with_size(ButtonSize::Sm)
                .with_bypass_readonly(true)
                .with_test_id();
            if ui_button(clay, ctx, &close_cfg) {
                close_req = true;
            }
        },
    );
    if modal_close || close_req {
        widgets.actions.push(GalleryAction::CloseModal);
    }
}
