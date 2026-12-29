use std::collections::BTreeSet;

use clay_layout::{ClayLayoutScope, fixed, grow};
use ui_kit::{
    context::{ElementMeta, UiContext},
    controls::{
        ButtonConfig, ButtonSize, ButtonStyle, ChoiceOption, ui_button, ui_segmented_control,
    },
    display::{ChipStyle, ui_chip},
    icons::IconId,
    layout::{
        PageContainerConfig, ui_col, ui_divider, ui_grow, ui_page_container, ui_row_center,
        ui_text, ui_text_nowrap,
    },
    table::{
        ColumnAlign, DataCell, DataColumn, DataRow, DataTableAction, DataTableConfig,
        SortDirection, TableDensity, TableSort, TableStyle, ui_data_table,
        ui_data_table_with_details,
    },
    theme::{FONT_SANS, FONT_SANS_BOLD, ItemTone, Tone},
};

const CENTERED_CONTENT_FRAC: f32 = 0.88;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShowcaseFilter {
    #[default]
    All,
    VariantA,
    VariantB,
    VariantC,
    VariantD,
}

const FILTER_OPTIONS: [ChoiceOption<'static>; 5] = [
    ChoiceOption {
        label: "Wszystkie",
        meta: Some(ElementMeta::new("var-filter-all", "radio")),
    },
    ChoiceOption {
        label: "A: Katalog",
        meta: Some(ElementMeta::new("var-filter-a", "radio")),
    },
    ChoiceOption {
        label: "B: Siatka",
        meta: Some(ElementMeta::new("var-filter-b", "radio")),
    },
    ChoiceOption {
        label: "C: Rozwijana",
        meta: Some(ElementMeta::new("var-filter-c", "radio")),
    },
    ChoiceOption {
        label: "D: Kompaktowa",
        meta: Some(ElementMeta::new("var-filter-d", "radio")),
    },
];

/// Actions emitted by the `Warianty UI` (Table Variants) tab.
#[derive(Debug, Clone)]
pub enum StripShowcaseAction {
    SetFilter(ShowcaseFilter),
    ToggleSortA(usize),
    ToggleCheckB(usize),
    ToggleCheckAllB,
    ToggleExpandC(usize),
    DemoFeedback(String),
}

/// Persistent UI state for the `Warianty UI` Table Showcase tab.
#[derive(Debug, Clone)]
pub struct StripShowcaseState {
    pub filter: ShowcaseFilter,
    pub sort_a: Option<TableSort>,
    pub checked_b: BTreeSet<usize>,
    pub expanded_c: BTreeSet<usize>,
    pub actions: Vec<StripShowcaseAction>,
}

impl Default for StripShowcaseState {
    fn default() -> Self {
        let mut checked_b = BTreeSet::new();
        checked_b.insert(0);
        let mut expanded_c = BTreeSet::new();
        expanded_c.insert(0);
        Self {
            filter: ShowcaseFilter::All,
            sort_a: Some(TableSort {
                col: 4,
                dir: SortDirection::Desc,
            }),
            checked_b,
            expanded_c,
            actions: Vec::new(),
        }
    }
}

impl StripShowcaseState {
    pub fn filter_idx(&self) -> usize {
        match self.filter {
            ShowcaseFilter::All => 0,
            ShowcaseFilter::VariantA => 1,
            ShowcaseFilter::VariantB => 2,
            ShowcaseFilter::VariantC => 3,
            ShowcaseFilter::VariantD => 4,
        }
    }

    pub fn toggle_check_all_b(&mut self) {
        if self.checked_b.len() == PARTY_ROWS.len() {
            self.checked_b.clear();
        } else {
            self.checked_b = (0..PARTY_ROWS.len()).collect();
        }
    }
}

// =========================================================================
// Static Demo Datasets for the 4 Table Variants
// =========================================================================

struct CatalogRowData {
    name: &'static str,
    category: &'static str,
    icon: IconId,
    tone: ItemTone,
    dmg: &'static str,
    ap_cost: &'static str,
    weight: f32,
    weight_str: &'static str,
    price_ag: u32,
    price_str: &'static str,
}

const CATALOG_ROWS: [CatalogRowData; 6] = [
    CatalogRowData {
        name: "Topór dwuręczny",
        category: "Broń biała · Ciężka",
        icon: IconId::Sword,
        tone: ItemTone::MeleeHeavy,
        dmg: "2k8+2",
        ap_cost: "2 PA",
        weight: 18.0,
        weight_str: "18.0",
        price_ag: 45,
        price_str: "45 Ag",
    },
    CatalogRowData {
        name: "Miecz długi",
        category: "Broń biała · Lekka",
        icon: IconId::Sword,
        tone: ItemTone::MeleeLight,
        dmg: "1k8+1",
        ap_cost: "1.5 PA",
        weight: 10.0,
        weight_str: "10.0",
        price_ag: 30,
        price_str: "30 Ag",
    },
    CatalogRowData {
        name: "Łuk refleksyjny",
        category: "Broń zasięgowa",
        icon: IconId::Bow,
        tone: ItemTone::Ranged,
        dmg: "1k10",
        ap_cost: "2 PA",
        weight: 7.0,
        weight_str: "7.0",
        price_ag: 38,
        price_str: "38 Ag",
    },
    CatalogRowData {
        name: "Tarcza puklerz",
        category: "Tarcza · Obrona",
        icon: IconId::Shield,
        tone: ItemTone::Shield,
        dmg: "1k4",
        ap_cost: "1 PA",
        weight: 6.0,
        weight_str: "6.0",
        price_ag: 22,
        price_str: "22 Ag",
    },
    CatalogRowData {
        name: "Kirys płytowy",
        category: "Zbroja · Płytowa",
        icon: IconId::Armor,
        tone: ItemTone::Armor,
        dmg: "—",
        ap_cost: "Red. 3",
        weight: 12.0,
        weight_str: "12.0",
        price_ag: 80,
        price_str: "80 Ag",
    },
    CatalogRowData {
        name: "Mikstura zdrowia",
        category: "Medykamenty",
        icon: IconId::Flask,
        tone: ItemTone::Consumable,
        dmg: "+10 HP",
        ap_cost: "1 PA",
        weight: 1.0,
        weight_str: "1.0",
        price_ag: 15,
        price_str: "15 Ag",
    },
];

const CAT_ACT_IDS: [&str; 6] = [
    "tbl-a-buy-0",
    "tbl-a-buy-1",
    "tbl-a-buy-2",
    "tbl-a-buy-3",
    "tbl-a-buy-4",
    "tbl-a-buy-5",
];

struct PartyRowData {
    name: &'static str,
    role: &'static str,
    hp_ratio: f32,
    hp_label: &'static str,
    hp_tone: Tone,
    def_val: &'static str,
    status: &'static str,
    status_tone: Tone,
    init: &'static str,
    row_id: &'static str,
    chk_id: &'static str,
}

const PARTY_ROWS: [PartyRowData; 4] = [
    PartyRowData {
        name: "Kajzer",
        role: "Wojownik · Poz. 5",
        hp_ratio: 0.86,
        hp_label: "43/50",
        hp_tone: Tone::Emerald,
        def_val: "16",
        status: "Gotowy",
        status_tone: Tone::Emerald,
        init: "+4",
        row_id: "tbl-b-row-0",
        chk_id: "tbl-b-chk-0",
    },
    PartyRowData {
        name: "Vaelen",
        role: "Łowca · Poz. 5",
        hp_ratio: 0.55,
        hp_label: "22/40",
        hp_tone: Tone::Amber,
        def_val: "15",
        status: "Krwawi",
        status_tone: Tone::Rose,
        init: "+7",
        row_id: "tbl-b-row-1",
        chk_id: "tbl-b-chk-1",
    },
    PartyRowData {
        name: "Serafina",
        role: "Arcymag · Poz. 4",
        hp_ratio: 1.0,
        hp_label: "28/28",
        hp_tone: Tone::Emerald,
        def_val: "12",
        status: "Skupienie",
        status_tone: Tone::Sky,
        init: "+3",
        row_id: "tbl-b-row-2",
        chk_id: "tbl-b-chk-2",
    },
    PartyRowData {
        name: "Bram",
        role: "Paladyn · Poz. 5",
        hp_ratio: 0.24,
        hp_label: "14/58",
        hp_tone: Tone::Rose,
        def_val: "19",
        status: "Oszołomiony",
        status_tone: Tone::Amber,
        init: "+1",
        row_id: "tbl-b-row-3",
        chk_id: "tbl-b-chk-3",
    },
];

struct SpellRowData {
    name: &'static str,
    school: &'static str,
    school_tone: Tone,
    cost: &'static str,
    range: &'static str,
    summary: &'static str,
    detail: &'static str,
    tag_a: &'static str,
    tag_b: &'static str,
    row_id: &'static str,
}

const SPELL_ROWS: [SpellRowData; 4] = [
    SpellRowData {
        name: "Kula Ognia",
        school: "Ogień",
        school_tone: Tone::Rose,
        cost: "6 Many · 2 PA",
        range: "60 ft",
        summary: "3k6 obrażeń obszarowych",
        detail: "Eksploduje w promieniu 15 ft od wskazanego punktu. Wszystkie cele wykonują test Zwinności — przy porażce otrzymują pełne obrażenia i podpalenie na 2 tury.",
        tag_a: "Obszarowe 15 ft",
        tag_b: "Podpalenie (2t)",
        row_id: "tbl-c-row-0",
    },
    SpellRowData {
        name: "Bariera Lodu",
        school: "Lód",
        school_tone: Tone::Sky,
        cost: "4 Many · 1 PA",
        range: "Własny",
        summary: "+8 tymcz. HP pancerza",
        detail: "Otacza rzucającego krystaliczną tarczą absorbującą obrażenia fizyczne i od ognia. Gdy bariera pęknie, atakujący wręcz otrzymuje 1k4 obrażeń od mrozu.",
        tag_a: "Reakcja / Tura Gracza",
        tag_b: "Kontra: 1k4 mróz",
        row_id: "tbl-c-row-1",
    },
    SpellRowData {
        name: "Krok Cienia",
        school: "Cień",
        school_tone: Tone::Purple,
        cost: "3 Many · 1 PA",
        range: "30 ft",
        summary: "Teleportacja bez ataku okazyjnego",
        detail: "Natychmiastowe przemieszczenie w dowolne nieosłonięte pole w cieniu. Następny atak wręcz w tej turze zyskuje +2 do trafienia.",
        tag_a: "Ruch natychmiastowy",
        tag_b: "+2 Trafienie",
        row_id: "tbl-c-row-2",
    },
    SpellRowData {
        name: "Słowo Odnowy",
        school: "Światło",
        school_tone: Tone::Emerald,
        cost: "5 Many · 1.5 PA",
        range: "30 ft",
        summary: "Leczy 2k6+3 HP sojusznikowi",
        detail: "Przywraca punkty zdrowia jednemu sojusznikowi w zasięgu wzroku i natychmiast usuwa efekt Krwawienia lub Zatrucia.",
        tag_a: "Leczenie",
        tag_b: "Usuwa Krwawienie",
        row_id: "tbl-c-row-3",
    },
];

struct LedgerRowData {
    label: &'static str,
    kind: &'static str,
    tone: Tone,
    gold: &'static str,
    silver: &'static str,
    copper: &'static str,
    weight: &'static str,
}

const LEDGER_ROWS: [LedgerRowData; 5] = [
    LedgerRowData {
        label: "Zlecenie: Wilki z Północy",
        kind: "Nagroda",
        tone: Tone::Emerald,
        gold: "+2 Au",
        silver: "+5 Ag",
        copper: "0 Cu",
        weight: "+0.03",
    },
    LedgerRowData {
        label: "Zakup: Kirys płytowy",
        kind: "Sklep",
        tone: Tone::Rose,
        gold: "-8 Au",
        silver: "0 Ag",
        copper: "0 Cu",
        weight: "-0.04",
    },
    LedgerRowData {
        label: "Naprawa pancerza (Kowal)",
        kind: "Usługa",
        tone: Tone::Amber,
        gold: "0 Au",
        silver: "-12 Ag",
        copper: "0 Cu",
        weight: "-0.05",
    },
    LedgerRowData {
        label: "Sprzedaż: Stare strzały ×15",
        kind: "Handel",
        tone: Tone::Sky,
        gold: "0 Au",
        silver: "+6 Ag",
        copper: "+40 Cu",
        weight: "+0.42",
    },
    LedgerRowData {
        label: "Nocleg i prowiant w karczmie",
        kind: "Utrzymanie",
        tone: Tone::Neutral,
        gold: "0 Au",
        silver: "-2 Ag",
        copper: "-15 Cu",
        weight: "-0.16",
    },
];

// =========================================================================
// Main Entry Point
// =========================================================================

pub fn render_strip_showcase<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render StripShowcaseState,
    actions_out: &mut Vec<StripShowcaseAction>,
) {
    let t = ctx.theme;
    let page_cfg = PageContainerConfig {
        id: Some("strip-showcase-col"),
        centered_frac: Some(CENTERED_CONTENT_FRAC),
        ..PageContainerConfig::column(t.space_xl)
    };

    ui_page_container(clay, ctx, &page_cfg, |clay, ctx| {
        let t = ctx.theme;
        // Header + filter
        ui_col(clay, t.space_sm, |clay| {
            ui_col(clay, t.space_3xs, |clay| {
                ui_text_nowrap(
                    clay,
                    "Warianty Tabel (`ui_data_table`)",
                    FONT_SANS_BOLD,
                    t.font_lg,
                    t.text_primary,
                );
                ui_text(
                    clay,
                    "4 interaktywne warianty nowego komponentu tabel: sortowanie kolumn, zaznaczanie wierszy, paski postępu, rozwijane szczegóły i wiersze podsumowania.",
                    FONT_SANS,
                    t.font_xs,
                    t.text_muted,
                );
            });

            if let Some(picked) = ui_segmented_control(
                clay,
                ctx,
                "var-filter",
                &FILTER_OPTIONS,
                ui.filter_idx(),
                Tone::Primary,
                false,
            ) {
                let next = match picked {
                    1 => ShowcaseFilter::VariantA,
                    2 => ShowcaseFilter::VariantB,
                    3 => ShowcaseFilter::VariantC,
                    4 => ShowcaseFilter::VariantD,
                    _ => ShowcaseFilter::All,
                };
                actions_out.push(StripShowcaseAction::SetFilter(next));
            }
        });

        let show_a = matches!(ui.filter, ShowcaseFilter::All | ShowcaseFilter::VariantA);
        let show_b = matches!(ui.filter, ShowcaseFilter::All | ShowcaseFilter::VariantB);
        let show_c = matches!(ui.filter, ShowcaseFilter::All | ShowcaseFilter::VariantC);
        let show_d = matches!(ui.filter, ShowcaseFilter::All | ShowcaseFilter::VariantD);

        if show_a {
            render_variant_section(
                clay,
                ctx,
                "var-sec-a",
                "var-div-a",
                "Wariant A — Tabela Katalogowa (Sortowanie + Ikony + Akcje + Suma)",
                "Styl Clean · kliknij nagłówki Nazwa / Masa / Cena aby posortować, lub kliknij Kup w wybranym wierszu.",
                Tone::Amber,
                |clay, ctx| render_variant_a_table(clay, ctx, ui, actions_out),
            );
        }

        if show_b {
            render_variant_section(
                clay,
                ctx,
                "var-sec-b",
                "var-div-b",
                "Wariant B — Tabela Taktyczna z Siatką (Grid + Checkboxy + Paski HP)",
                "Styl Grid · zaznaczaj pojedyncze wiersze lub wszystkie naraz w nagłówku, z paskami HP i chipami KV.",
                Tone::Sky,
                |clay, ctx| render_variant_b_table(clay, ctx, ui, actions_out),
            );
        }

        if show_c {
            render_variant_section(
                clay,
                ctx,
                "var-sec-c",
                "var-div-c",
                "Wariant C — Tabela Rozwijana (Spacious + Szuflady Szczegółów)",
                "Kliknij dowolny wiersz, aby rozwinąć lub zwinąć pełny opis i tagi pod spodem.",
                Tone::Purple,
                |clay, ctx| render_variant_c_table(clay, ctx, ui, actions_out),
            );
        }

        if show_d {
            render_variant_section(
                clay,
                ctx,
                "var-sec-d",
                "var-div-d",
                "Wariant D — Kompaktowy Rejestr (Compact + Striped + Podsumowanie)",
                "Gęsty układ finansowo-liczbowy wyrównany do prawej z wyraźnym wierszem podsumowania.",
                Tone::Emerald,
                render_variant_d_table,
            );
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn render_variant_section<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    test_id: &'static str,
    div_id: &'static str,
    title: &'render str,
    subtitle: &'render str,
    tone: Tone,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    let sec_id = clay.id(test_id);
    ctx.register_meta(sec_id, Some(ElementMeta::new(test_id, "region")));

    let mut sec = clay_layout::Declaration::new();
    sec.id(sec_id)
        .layout()
        .width(grow!())
        .child_gap(t.space_sm)
        .direction(clay_layout::layout::LayoutDirection::TopToBottom)
        .end()
        .background_color(t.hit_target);

    clay.with(&sec, |clay| {
        ui_col(clay, t.space_3xs, |clay| {
            ui_text_nowrap(clay, title, FONT_SANS_BOLD, t.font_md, t.palette(tone).text);
            ui_text(clay, subtitle, FONT_SANS, t.font_xs, t.text_muted);
        });
        ui_divider(clay, ctx, div_id);
        body(clay, ctx);
    });
}

// =========================================================================
// Variant A: Sortable Catalog Table with Icons, Badges, Actions & Footer
// =========================================================================

fn render_variant_a_table<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render StripShowcaseState,
    actions_out: &mut Vec<StripShowcaseAction>,
) {
    let t = ctx.theme;
    let mut order: [usize; 6] = [0, 1, 2, 3, 4, 5];
    if let Some(sort) = ui.sort_a {
        order.sort_by(|&a, &b| {
            let cmp = match sort.col {
                0 => CATALOG_ROWS[a].name.cmp(CATALOG_ROWS[b].name),
                3 => CATALOG_ROWS[a]
                    .weight
                    .total_cmp(&CATALOG_ROWS[b].weight),
                4 => CATALOG_ROWS[a].price_ag.cmp(&CATALOG_ROWS[b].price_ag),
                _ => a.cmp(&b),
            };
            match sort.dir {
                SortDirection::Asc => cmp,
                SortDirection::Desc => cmp.reverse(),
            }
        });
    }

    let columns = [
        DataColumn::new("PRZEDMIOT", grow!())
            .sortable(Some(ElementMeta::new("tbl-a-sort-name", "columnheader"))),
        DataColumn::new("EFEKT / OBR.", fixed!(120.0)).align(ColumnAlign::Center),
        DataColumn::new("KOSZT / RED.", fixed!(110.0)).align(ColumnAlign::Center),
        DataColumn::new("MASA", fixed!(84.0))
            .align(ColumnAlign::Right)
            .sortable(Some(ElementMeta::new("tbl-a-sort-weight", "columnheader"))),
        DataColumn::new("CENA", fixed!(94.0))
            .align(ColumnAlign::Right)
            .sortable(Some(ElementMeta::new("tbl-a-sort-price", "columnheader"))),
        DataColumn::new("AKCJA", fixed!(92.0)).align(ColumnAlign::Right),
    ];

    let cell_rows: Vec<[DataCell<'static>; 6]> = order
        .iter()
        .map(|&idx| {
            let item = &CATALOG_ROWS[idx];
            let shade = t.item_shade(item.tone);
            [
                DataCell::IconText {
                    icon: item.icon,
                    icon_color: shade.icon_fg,
                    text: item.name,
                    subtext: Some(item.category),
                },
                DataCell::mono(
                    item.dmg,
                    if item.dmg == "—" {
                        None
                    } else if item.dmg.starts_with('+') {
                        Some(Tone::Emerald)
                    } else {
                        Some(Tone::Rose)
                    },
                ),
                DataCell::badge(item.ap_cost, Tone::Amber),
                DataCell::mono(item.weight_str, None),
                DataCell::mono(item.price_str, Some(Tone::Amber)),
                DataCell::Action {
                    label: "Kup",
                    icon: Some(IconId::Coins),
                    style: ButtonStyle::Subtle(Tone::Emerald),
                    meta: Some(ElementMeta::new(CAT_ACT_IDS[idx], "button")),
                },
            ]
        })
        .collect();

    let rows: Vec<DataRow<'_, 'static>> = cell_rows
        .iter()
        .map(|cells| DataRow::new(cells.as_slice()))
        .collect();

    let footer = [
        DataCell::bold("Łącznie: 6 pozycji w katalogu", Some(Tone::Neutral)),
        DataCell::text(""),
        DataCell::text(""),
        DataCell::mono("54.0", Some(Tone::Sky)),
        DataCell::mono("230 Ag", Some(Tone::Amber)),
        DataCell::text(""),
    ];

    let cfg = DataTableConfig {
        footer_cells: Some(&footer),
        sort: ui.sort_a,
        style: TableStyle::Clean,
        density: TableDensity::Normal,
        meta: Some(ElementMeta::new("tbl-variant-a", "table")),
        ..DataTableConfig::new("tbl-a", &columns, &rows)
    };

    match ui_data_table(clay, ctx, &cfg, None) {
        DataTableAction::ToggleSort(col) => {
            actions_out.push(StripShowcaseAction::ToggleSortA(col));
        }
        DataTableAction::ClickCellAction { row, .. } => {
            if let Some(&orig_idx) = order.get(row) {
                let item = &CATALOG_ROWS[orig_idx];
                actions_out.push(StripShowcaseAction::DemoFeedback(format!(
                    "Kupiono: {} ({})",
                    item.name, item.price_str
                )));
            }
        }
        _ => {}
    }
}

// =========================================================================
// Variant B: Tactical Grid Table with Multi-Select Checkboxes & HP Meters
// =========================================================================

fn render_variant_b_table<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render StripShowcaseState,
    actions_out: &mut Vec<StripShowcaseAction>,
) {
    let t = ctx.theme;
    let checked_count = ui.checked_b.len();
    let count_badge = match checked_count {
        0 => "Zaznaczono: 0",
        1 => "Zaznaczono: 1",
        2 => "Zaznaczono: 2",
        3 => "Zaznaczono: 3",
        _ => "Zaznaczono: 4",
    };

    ui_row_center(clay, t.space_sm, |clay| {
        ui_chip(
            clay,
            ctx,
            count_badge,
            if checked_count > 0 {
                Tone::Primary
            } else {
                Tone::Neutral
            },
            ChipStyle::Subtle,
        );
        ui_grow(clay, |_| {});
        if ui_button(
            clay,
            ctx,
            &ButtonConfig {
                style: ButtonStyle::Subtle(Tone::Emerald),
                size: ButtonSize::Sm,
                disabled: checked_count == 0,
                meta: Some(ElementMeta::new("tbl-b-batch-heal", "button")),
                ..ButtonConfig::new("tbl-b-batch-heal", "Ulecz zaznaczonych")
            },
        ) {
            actions_out.push(StripShowcaseAction::DemoFeedback(format!(
                "Uleczono {checked_count} zaznaczonych członków drużyny"
            )));
        }
    });

    let columns = [
        DataColumn::new("POSTAĆ", grow!()),
        DataColumn::new("ZDROWIE (HP)", fixed!(160.0)),
        DataColumn::new("OBRONA", fixed!(110.0)).align(ColumnAlign::Center),
        DataColumn::new("STATUS", fixed!(130.0)).align(ColumnAlign::Center),
        DataColumn::new("INIC.", fixed!(70.0)).align(ColumnAlign::Right),
    ];

    let cell_rows: Vec<[DataCell<'static>; 5]> = PARTY_ROWS
        .iter()
        .map(|p| {
            [
                DataCell::TwoLine {
                    primary: p.name,
                    secondary: p.role,
                    tone: None,
                },
                DataCell::Meter {
                    ratio: p.hp_ratio,
                    label: p.hp_label,
                    tone: p.hp_tone,
                },
                DataCell::Kv {
                    key: "OBR",
                    value: p.def_val,
                    tone: Tone::Sky,
                },
                DataCell::badge(p.status, p.status_tone),
                DataCell::mono(p.init, Some(Tone::Amber)),
            ]
        })
        .collect();

    let rows: Vec<DataRow<'_, 'static>> = cell_rows
        .iter()
        .enumerate()
        .map(|(i, cells)| DataRow {
            checked: ui.checked_b.contains(&i),
            meta: Some(ElementMeta::new(PARTY_ROWS[i].row_id, "row")),
            check_meta: Some(ElementMeta::new(PARTY_ROWS[i].chk_id, "checkbox")),
            ..DataRow::new(cells.as_slice())
        })
        .collect();

    let cfg = DataTableConfig {
        style: TableStyle::Grid,
        density: TableDensity::Normal,
        clickable_rows: true,
        show_checkboxes: true,
        all_checked: checked_count == PARTY_ROWS.len(),
        check_all_meta: Some(ElementMeta::new("tbl-b-chk-all", "checkbox")),
        meta: Some(ElementMeta::new("tbl-variant-b", "table")),
        ..DataTableConfig::new("tbl-b", &columns, &rows)
    };

    match ui_data_table(clay, ctx, &cfg, None) {
        DataTableAction::ToggleCheck(idx) | DataTableAction::ClickRow(idx) => {
            actions_out.push(StripShowcaseAction::ToggleCheckB(idx));
        }
        DataTableAction::ToggleCheckAll => {
            actions_out.push(StripShowcaseAction::ToggleCheckAllB);
        }
        _ => {}
    }
}

// =========================================================================
// Variant C: Expandable Detail-Drawer Table (Spacious)
// =========================================================================

fn render_variant_c_table<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render StripShowcaseState,
    actions_out: &mut Vec<StripShowcaseAction>,
) {
    let columns = [
        DataColumn::new("ZAKLĘCIE", fixed!(180.0)),
        DataColumn::new("SZKOŁA", fixed!(100.0)).align(ColumnAlign::Center),
        DataColumn::new("KOSZT", fixed!(130.0)),
        DataColumn::new("ZASIĘG", fixed!(86.0)).align(ColumnAlign::Center),
        DataColumn::new("SKRÓT EFEKTU", grow!()),
    ];

    let cell_rows: Vec<[DataCell<'static>; 5]> = SPELL_ROWS
        .iter()
        .map(|s| {
            [
                DataCell::bold(s.name, None),
                DataCell::badge(s.school, s.school_tone),
                DataCell::mono(s.cost, Some(Tone::Amber)),
                DataCell::mono(s.range, None),
                DataCell::text(s.summary),
            ]
        })
        .collect();

    let rows: Vec<DataRow<'_, 'static>> = cell_rows
        .iter()
        .enumerate()
        .map(|(i, cells)| {
            let expanded = ui.expanded_c.contains(&i);
            DataRow {
                selected: expanded,
                expanded,
                meta: Some(ElementMeta::new(SPELL_ROWS[i].row_id, "row")),
                ..DataRow::new(cells.as_slice())
            }
        })
        .collect();

    let cfg = DataTableConfig {
        style: TableStyle::Clean,
        density: TableDensity::Spacious,
        clickable_rows: true,
        meta: Some(ElementMeta::new("tbl-variant-c", "table")),
        ..DataTableConfig::new("tbl-c", &columns, &rows)
    };

    if let DataTableAction::ClickRow(idx) =
        ui_data_table_with_details(clay, ctx, &cfg, None, |clay, ctx, idx| {
            let t = ctx.theme;
            let spell = &SPELL_ROWS[idx];
            ui_text(clay, spell.detail, FONT_SANS, t.font_sm, t.text_primary);
            ui_row_center(clay, t.space_xs, |clay| {
                ui_chip(clay, ctx, spell.tag_a, spell.school_tone, ChipStyle::Subtle);
                ui_chip(clay, ctx, spell.tag_b, Tone::Neutral, ChipStyle::Subtle);
            });
        })
    {
        actions_out.push(StripShowcaseAction::ToggleExpandC(idx));
    }
}

// =========================================================================
// Variant D: Compact Striped Numeric Ledger with Totals Footer
// =========================================================================

fn render_variant_d_table<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
) {
    let columns = [
        DataColumn::new("OPERACJA", grow!()),
        DataColumn::new("TYP", fixed!(110.0)).align(ColumnAlign::Center),
        DataColumn::new("ZŁOTO", fixed!(84.0)).align(ColumnAlign::Right),
        DataColumn::new("SREBRO", fixed!(84.0)).align(ColumnAlign::Right),
        DataColumn::new("BRĄZ", fixed!(84.0)).align(ColumnAlign::Right),
        DataColumn::new("WAGA", fixed!(84.0)).align(ColumnAlign::Right),
    ];

    let cell_rows: Vec<[DataCell<'static>; 6]> = LEDGER_ROWS
        .iter()
        .map(|r| {
            [
                DataCell::text(r.label),
                DataCell::badge(r.kind, r.tone),
                DataCell::mono(r.gold, Some(Tone::Amber)),
                DataCell::mono(r.silver, Some(Tone::Sky)),
                DataCell::mono(r.copper, Some(Tone::Orange)),
                DataCell::mono(r.weight, None),
            ]
        })
        .collect();

    let rows: Vec<DataRow<'_, 'static>> = cell_rows
        .iter()
        .map(|cells| DataRow::new(cells.as_slice()))
        .collect();

    let footer = [
        DataCell::bold("BILANS SESJI", Some(Tone::Emerald)),
        DataCell::text("5 wpisów"),
        DataCell::mono("-6 Au", Some(Tone::Rose)),
        DataCell::mono("-3 Ag", Some(Tone::Rose)),
        DataCell::mono("+25 Cu", Some(Tone::Emerald)),
        DataCell::mono("+0.20", Some(Tone::Sky)),
    ];

    let cfg = DataTableConfig {
        footer_cells: Some(&footer),
        style: TableStyle::Striped,
        density: TableDensity::Compact,
        meta: Some(ElementMeta::new("tbl-variant-d", "table")),
        ..DataTableConfig::new("tbl-d", &columns, &rows)
    };

    let _ = ui_data_table(clay, ctx, &cfg, None);
}
