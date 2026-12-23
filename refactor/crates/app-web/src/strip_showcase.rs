use std::collections::BTreeSet;

use clay_layout::{
    ClayLayoutScope, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
};
use ui_kit::{
    context::{ElementMeta, UiContext},
    controls::{
        ButtonStyle, ChoiceOption, InlineActionConfig, ui_inline_action, ui_segmented_control,
    },
    display::{ChipStyle, ui_chip, ui_kv_chip, ui_pip_bar},
    icons::{IconId, ui_icon},
    layout::{
        ui_col, ui_divider, ui_fixed_box, ui_grow, ui_row, ui_row_center, ui_text, ui_text_nowrap,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, ItemTone, Tone},
};

const WIDE_LAYOUT_THRESHOLD: f32 = 1220.0;
const CENTERED_CONTENT_FRAC: f32 = 0.86;
const ROW_MIN_H_A: f32 = 44.0;
const ICON_SIZE_SM: f32 = 14.0;
const ICON_SIZE_MD: f32 = 16.0;
const COL_WEIGHT_W: f32 = 64.0;
const CARD_BADGE_W: f32 = 34.0;
const ACTION_COST_W: f32 = 52.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShowcaseFilter {
    #[default]
    All,
    VariantA,
    VariantB,
    VariantC,
}

const FILTER_OPTIONS: [ChoiceOption<'static>; 4] = [
    ChoiceOption {
        label: "Wszystkie",
        meta: Some(ElementMeta::new("var-filter-all", "radio")),
    },
    ChoiceOption {
        label: "Karty 1 · Paski akcji",
        meta: Some(ElementMeta::new("var-filter-a", "radio")),
    },
    ChoiceOption {
        label: "Karty 2 · Siatka kart",
        meta: Some(ElementMeta::new("var-filter-b", "radio")),
    },
    ChoiceOption {
        label: "Karty 3 · Zwijane",
        meta: Some(ElementMeta::new("var-filter-c", "radio")),
    },
];

/// Interactive UI state for the `Warianty UI` showcase tab.
#[derive(Debug, Clone)]
pub struct StripShowcaseState {
    pub filter: ShowcaseFilter,
    pub expanded_keys: BTreeSet<u32>,
    pub actions: Vec<StripShowcaseAction>,
}

impl Default for StripShowcaseState {
    fn default() -> Self {
        let mut expanded_keys = BTreeSet::new();
        // Pre-expand the first weapon in each showcase section so weapon cards are visible immediately
        expanded_keys.insert(101); // Topór dwuręczny in Karty 1
        expanded_keys.insert(202); // Miecz in Karty 2
        expanded_keys.insert(203); // Łuk długi in Karty 2
        expanded_keys.insert(302); // Miecz in Karty 3
        expanded_keys.insert(4001); // First accordion card in Karty 3
        Self {
            filter: ShowcaseFilter::All,
            expanded_keys,
            actions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum StripShowcaseAction {
    SetFilter(ShowcaseFilter),
    ToggleExpand(u32),
    DemoFeedback(String),
}

struct DemoActionCard {
    card_num: &'static str,
    name: &'static str,
    cost: &'static str,
    range: &'static str,
    hit: &'static str,
    dmg: &'static str,
    targets: &'static str,
    turn: &'static str,
    is_reaction: bool,
    bullets: &'static [&'static str],
}

const AXE_CARDS: [DemoActionCard; 3] = [
    DemoActionCard {
        card_num: "0",
        name: "Ścięcie",
        cost: "2 PA",
        range: "Mele",
        hit: "d20+dex",
        dmg: "d12+2xstr",
        targets: "1",
        turn: "Gracza",
        is_reaction: false,
        bullets: &[
            "Jeśli przeciwnikowi zostanie < 8 HP, zostaje zabity",
            "Niszczysz drewnianą tarczę wroga · dezaktywujesz inne tarcze do końca tury",
        ],
    },
    DemoActionCard {
        card_num: "5",
        name: "Siekacz",
        cost: "3 PA",
        range: "Mele",
        hit: "d12+2xdex",
        dmg: "d6+2xstr",
        targets: "sąsiedzi",
        turn: "Gracza/Wroga",
        is_reaction: false,
        bullets: &["Jeśli przeciwnikowi zostanie < 6 HP, zostaje zabity"],
    },
    DemoActionCard {
        card_num: "10",
        name: "Gilotyna",
        cost: "2 PA",
        range: "5ft",
        hit: "d20+dex",
        dmg: "d12+2xstr",
        targets: "1",
        turn: "Gracza",
        is_reaction: false,
        bullets: &[
            "Ataku nie można zablokować",
            "Jeśli przeciwnikowi zostanie < 20 HP, zostaje zabity",
        ],
    },
];

const SWORD_CARDS: [DemoActionCard; 5] = [
    DemoActionCard {
        card_num: "0",
        name: "Cięcie",
        cost: "1 PA",
        range: "Mele",
        hit: "d20+dex",
        dmg: "d6+1/2(dex+str)",
        targets: "1",
        turn: "Gracza/Sojusznika",
        is_reaction: false,
        bullets: &["Zwykły atak"],
    },
    DemoActionCard {
        card_num: "2",
        name: "Blok",
        cost: "0.5 PA",
        range: "Mele",
        hit: "—",
        dmg: "—",
        targets: "1",
        turn: "Wroga",
        is_reaction: true,
        bullets: &["Zniwecz jedną akcję przeciwnika"],
    },
    DemoActionCard {
        card_num: "5",
        name: "Cios w plecy",
        cost: "0 PA",
        range: "Mele",
        hit: "d20+dex",
        dmg: "d6+1/2(dex+str)",
        targets: "1",
        turn: "Sojusznika",
        is_reaction: true,
        bullets: &["Zaatakuj sąsiadującego przeciwnika po ataku sojusznika"],
    },
    DemoActionCard {
        card_num: "7",
        name: "Pchnięcie",
        cost: "1 PA",
        range: "5ft",
        hit: "d20+2xdex",
        dmg: "d8+1/2(dex+str)",
        targets: "1",
        turn: "Gracza/Sojusznika",
        is_reaction: false,
        bullets: &["Doskakujesz 5ft, a następnie wykonujesz atak"],
    },
    DemoActionCard {
        card_num: "10",
        name: "Rozbrojenie",
        cost: "1 PA",
        range: "Mele",
        hit: "—",
        dmg: "—",
        targets: "1",
        turn: "Sojusznika/Wroga",
        is_reaction: true,
        bullets: &[
            "Zniwecz jedną akcję przeciwnika",
            "Rozbrój wroga (save: d20+dex > d20+dex wroga)",
        ],
    },
];

const LONGBOW_CARDS: [DemoActionCard; 3] = [
    DemoActionCard {
        card_num: "0",
        name: "Strzał",
        cost: "2 PA",
        range: "60/400",
        hit: "d20+dex",
        dmg: "d8+str",
        targets: "1",
        turn: "Gracza",
        is_reaction: false,
        bullets: &["Twój dex wlicza się do wyrzuconej kostki na trafienie (np. 17+3dex = kryt) (1 strzała)"],
    },
    DemoActionCard {
        card_num: "5",
        name: "Celny strzał",
        cost: "2 PA",
        range: "80/400",
        hit: "d20+d4+2dex",
        dmg: "d8+1.5str",
        targets: "1",
        turn: "Gracza",
        is_reaction: false,
        bullets: &["Twój dex wlicza się do wyrzuconej kostki na trafienie (np. 17+3dex = kryt) (1 strzała)"],
    },
    DemoActionCard {
        card_num: "10",
        name: "Strzał w oko",
        cost: "2 PA",
        range: "120/400",
        hit: "2d20+2d8+2dex",
        dmg: "d8+2str",
        targets: "1",
        turn: "Gracza",
        is_reaction: false,
        bullets: &[
            "Twój dex wlicza się do wyrzuconej kostki na trafienie",
            "Jeżeli wynik na trafienie > 40, zadaj 4x obrażenia (1 strzała)",
        ],
    },
];

const CROSSBOW_CARDS: [DemoActionCard; 4] = [
    DemoActionCard {
        card_num: "0",
        name: "Strzał",
        cost: "3 PA",
        range: "80/400",
        hit: "d20+dex",
        dmg: "2d10+8",
        targets: "1",
        turn: "Gracza",
        is_reaction: false,
        bullets: &["Zwykły strzał (1 bełt)"],
    },
    DemoActionCard {
        card_num: "4",
        name: "Przyczajenie",
        cost: "2 PA",
        range: "80/400",
        hit: "d20+dex",
        dmg: "2d10+8",
        targets: "1",
        turn: "Wroga",
        is_reaction: true,
        bullets: &["Gdy wróg pojawi się w twoim polu widzenia, możesz wykonać \"Strzał\" (1 bełt)"],
    },
    DemoActionCard {
        card_num: "8",
        name: "Strzał przebijający",
        cost: "3 PA",
        range: "80/400",
        hit: "d20+1/2dex",
        dmg: "2d8+4",
        targets: "2 w rzędzie",
        turn: "Gracza",
        is_reaction: false,
        bullets: &["Strzał, ale nie tylko cel dostanie (1 bełt)"],
    },
    DemoActionCard {
        card_num: "10",
        name: "Strzał w głowę",
        cost: "3 PA",
        range: "80/400",
        hit: "d20+dex",
        dmg: "3d10+12",
        targets: "1",
        turn: "Gracza",
        is_reaction: false,
        bullets: &["Twój dex wlicza się do wyrzuconej kostki na trafienie (np. 17+3dex = kryt)"],
    },
];

struct DemoItem {
    id: u32,
    name: &'static str,
    category: &'static str,
    icon: IconId,
    tone: ItemTone,
    qty_text: &'static str,
    weight_text: &'static str,
    primary_action: Option<(&'static str, IconId)>,
    pips: Option<(u32, u32)>,
    can_split: bool,
    can_merge: bool,
    stat_key: &'static str,
    stat_val: &'static str,
    description: &'static str,
    cards: &'static [DemoActionCard],
}

const DEMO_ITEMS: [DemoItem; 9] = [
    DemoItem {
        id: 1,
        name: "Topór dwuręczny",
        category: "Broń ciężka",
        icon: IconId::Sword,
        tone: ItemTone::MeleeHeavy,
        qty_text: "",
        weight_text: "20",
        primary_action: None,
        pips: None,
        can_split: false,
        can_merge: false,
        stat_key: "KARTY",
        stat_val: "3",
        description: "Ciężka broń dwuręczna (ciemniejsza czerwień).",
        cards: &AXE_CARDS,
    },
    DemoItem {
        id: 2,
        name: "Miecz",
        category: "Broń biała",
        icon: IconId::Sword,
        tone: ItemTone::MeleeLight,
        qty_text: "",
        weight_text: "7.5",
        primary_action: None,
        pips: None,
        can_split: false,
        can_merge: false,
        stat_key: "KARTY",
        stat_val: "5",
        description: "Uniwersalny miecz jednoręczny z kartami bloku i reakcji.",
        cards: &SWORD_CARDS,
    },
    DemoItem {
        id: 3,
        name: "Łuk długi",
        category: "Broń zasięgowa",
        icon: IconId::Bow,
        tone: ItemTone::Ranged,
        qty_text: "",
        weight_text: "20",
        primary_action: None,
        pips: None,
        can_split: false,
        can_merge: false,
        stat_key: "KARTY",
        stat_val: "3",
        description: "Broń zasięgowa (jaśniejszy odcień czerwieni).",
        cards: &LONGBOW_CARDS,
    },
    DemoItem {
        id: 4,
        name: "Kusza ciężka",
        category: "Broń zasięgowa",
        icon: IconId::Bow,
        tone: ItemTone::Ranged,
        qty_text: "",
        weight_text: "20",
        primary_action: None,
        pips: None,
        can_split: false,
        can_merge: false,
        stat_key: "KARTY",
        stat_val: "4",
        description: "Ciężka kusza z kartą przyczajenia na turze wroga.",
        cards: &CROSSBOW_CARDS,
    },
    DemoItem {
        id: 5,
        name: "Strzała",
        category: "Amunicja",
        icon: IconId::Arrow,
        tone: ItemTone::Ammo,
        qty_text: "×20",
        weight_text: "10",
        primary_action: None,
        pips: None,
        can_split: true,
        can_merge: true,
        stat_key: "SLOT",
        stat_val: "Kołczan",
        description: "Standardowe strzały (pomarańczowy).",
        cards: &[],
    },
    DemoItem {
        id: 6,
        name: "Zbroja płytowa (napierśnik)",
        category: "Zbroje",
        icon: IconId::Armor,
        tone: ItemTone::Armor,
        qty_text: "",
        weight_text: "—",
        primary_action: Some(("Zdejmij", IconId::Shield)),
        pips: None,
        can_split: false,
        can_merge: false,
        stat_key: "RED",
        stat_val: "3",
        description: "Ciężki napierśnik płytowy (1 slot zbroi, +5 HP, redukcja 3).",
        cards: &[],
    },
    DemoItem {
        id: 7,
        name: "Tarcza ciężka",
        category: "Tarcze",
        icon: IconId::Shield,
        tone: ItemTone::Shield,
        qty_text: "",
        weight_text: "10",
        primary_action: None,
        pips: None,
        can_split: false,
        can_merge: false,
        stat_key: "OBR+",
        stat_val: "+2",
        description: "Tarcza (jaśniejszy błękit, odróżniający się od zbroi).",
        cards: &[],
    },
    DemoItem {
        id: 8,
        name: "Mała mikstura leczenia",
        category: "Medykamenty",
        icon: IconId::Flask,
        tone: ItemTone::Consumable,
        qty_text: "×5",
        weight_text: "2.5",
        primary_action: Some(("Użyj", IconId::Sparkles)),
        pips: Some((2, 3)),
        can_split: true,
        can_merge: true,
        stat_key: "LECZ",
        stat_val: "1k6+2",
        description: "Przywraca 1k6+2 HP. Pierwszy flakon ma 2/3 użyć.",
        cards: &[],
    },
    DemoItem {
        id: 9,
        name: "Zestaw naprawczy",
        category: "Naprawa",
        icon: IconId::Wrench,
        tone: ItemTone::RepairKit,
        qty_text: "75 Ag",
        weight_text: "3.75",
        primary_action: Some(("Napraw", IconId::Wrench)),
        pips: None,
        can_split: true,
        can_merge: false,
        stat_key: "BUDŻET",
        stat_val: "75 Ag",
        description: "Uniwersalny zestaw naprawczy (0.05 masy / Ag). Podzielny po srebrze.",
        cards: &[],
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CardLayoutStyle {
    Strips,
    Grid,
    Accordion,
}

pub fn render_strip_showcase<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render StripShowcaseState,
    actions_out: &mut Vec<StripShowcaseAction>,
) {
    let t = ctx.theme;
    let content_width = if ctx.input.width >= WIDE_LAYOUT_THRESHOLD {
        Sizing::Percent(CENTERED_CONTENT_FRAC)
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
        let mut col = Declaration::new();
        col.id(clay.id("strip-showcase-col"))
            .layout()
            .width(content_width)
            .child_gap(t.space_xl)
            .direction(LayoutDirection::TopToBottom)
            .end();

        clay.with(&col, |clay| {
            // Header + filter
            ui_col(clay, t.space_sm, |clay| {
                ui_col(clay, t.space_3xs, |clay| {
                    ui_text_nowrap(
                        clay,
                        "Wariant A (zaokrąglony) + 3 warianty kart broni",
                        FONT_SANS_BOLD,
                        t.font_lg,
                        t.text_primary,
                    );
                    ui_text(
                        clay,
                        "Wiersze z delikatnie zaokrąglonymi rogami i kolorami podkategorii na ikonach SVG. Rozwiń Topór dwuręczny lub Miecz, aby porównać 3 układy kart akcji broni.",
                        FONT_SANS,
                        t.font_xs,
                        t.text_muted,
                    );
                });

                let selected = match ui.filter {
                    ShowcaseFilter::All => 0,
                    ShowcaseFilter::VariantA => 1,
                    ShowcaseFilter::VariantB => 2,
                    ShowcaseFilter::VariantC => 3,
                };
                if let Some(picked) = ui_segmented_control(
                    clay,
                    ctx,
                    "var-filter-seg",
                    &FILTER_OPTIONS,
                    selected,
                    Tone::Primary,
                    false,
                ) {
                    let next = match picked {
                        0 => ShowcaseFilter::All,
                        1 => ShowcaseFilter::VariantA,
                        2 => ShowcaseFilter::VariantB,
                        _ => ShowcaseFilter::VariantC,
                    };
                    actions_out.push(StripShowcaseAction::SetFilter(next));
                }
            });

            if matches!(ui.filter, ShowcaseFilter::All | ShowcaseFilter::VariantA) {
                render_variant_section(
                    clay,
                    ctx,
                    "var-sec-a",
                    "var-div-a",
                    "Karty 1 — Paski akcji (Compact Action Strips)",
                    "Dopracowany Wariant A (wszystkie kategorie) + karty broni jako czytelne poziome paski: numer karty, nazwa, koszt PA, kości i efekt pod spodem.",
                    |clay, ctx| {
                        for item in &DEMO_ITEMS {
                            render_variant_a_strip(
                                clay,
                                ctx,
                                item,
                                100,
                                CardLayoutStyle::Strips,
                                ui,
                                actions_out,
                            );
                        }
                    },
                );
            }

            if matches!(ui.filter, ShowcaseFilter::All | ShowcaseFilter::VariantB) {
                render_variant_section(
                    clay,
                    ctx,
                    "var-sec-b",
                    "var-div-b",
                    "Karty 2 — Siatka kart taktycznych (2-Column RPG Cards)",
                    "Zaokrąglone karty 2 obok siebie z nagłówkiem (numer, nazwa, koszt PA, tura), czystym paskiem rzutów (Trafienie · Obrażenia · Zasięg · Cele) i efektami.",
                    |clay, ctx| {
                        for item in &DEMO_ITEMS[..4] {
                            render_variant_a_strip(
                                clay,
                                ctx,
                                item,
                                200,
                                CardLayoutStyle::Grid,
                                ui,
                                actions_out,
                            );
                        }
                    },
                );
            }

            if matches!(ui.filter, ShowcaseFilter::All | ShowcaseFilter::VariantC) {
                render_variant_section(
                    clay,
                    ctx,
                    "var-sec-c",
                    "var-div-c",
                    "Karty 3 — Zwijane mini-paski (Accordion Cards)",
                    "Każda karta broni to 1 zwięzła linia (numer, nazwa, PA, trafienie, obrażenia); pełne zasady rozwijają się po kliknięciu konkretnej karty.",
                    |clay, ctx| {
                        for item in &DEMO_ITEMS[..2] {
                            render_variant_a_strip(
                                clay,
                                ctx,
                                item,
                                300,
                                CardLayoutStyle::Accordion,
                                ui,
                                actions_out,
                            );
                        }
                    },
                );
            }
        });
    });
}

fn render_variant_section<'clay: 'render, 'render, F>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    test_id: &'static str,
    div_id: &'static str,
    title: &'render str,
    subtitle: &'render str,
    body: F,
) where
    F: FnOnce(&mut ClayLayoutScope<'clay, 'render, (), ()>, &mut UiContext<'render>),
{
    let t = ctx.theme;
    let sec_id = clay.id(test_id);
    ctx.register_meta(sec_id, Some(ElementMeta::new(test_id, "region")));

    let mut box_decl = Declaration::new();
    box_decl
        .id(sec_id)
        .layout()
        .width(grow!())
        .padding(Padding::all(t.space_lg))
        .child_gap(t.space_sm)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_sunken);

    clay.with(&box_decl, |clay| {
        ui_col(clay, t.space_3xs, |clay| {
            ui_text_nowrap(clay, title, FONT_SANS_BOLD, t.font_md, t.text_primary);
            ui_text(clay, subtitle, FONT_SANS, t.font_xs, t.text_muted);
        });
        ui_divider(clay, ctx, div_id);
        body(clay, ctx);
    });
}

// =========================================================================
// Polished Variant A Strip (with subtle rounded corners + category icon shade)
// =========================================================================

#[allow(clippy::too_many_arguments)]
fn render_variant_a_strip<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    item: &'static DemoItem,
    ns: u32,
    card_style: CardLayoutStyle,
    ui: &'render StripShowcaseState,
    actions_out: &mut Vec<StripShowcaseAction>,
) {
    let t = ctx.theme;
    let key = ns + item.id;
    let expanded = ui.expanded_keys.contains(&key);
    let shade = t.item_shade(item.tone);

    let outer_id = clay.id_index("var-a-card", key);
    let mut outer = Declaration::new();
    outer
        .id(outer_id)
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_sm)
        .end()
        .border()
        .color(if expanded {
            t.border_strong
        } else {
            t.border_subtle
        })
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_panel);

    clay.with(&outer, |clay| {
        let row_id = clay.id_index("var-a-row", key);
        let interactive = ctx.can_interact(true);
        let hovered = interactive && clay.pointer_over(row_id);

        let mut row = Declaration::new();
        row.id(row_id)
            .layout()
            .width(grow!())
            .height(fixed!(ROW_MIN_H_A))
            .padding(Padding::new(t.space_sm, t.space_md, 0, 0))
            .child_gap(t.space_sm)
            .child_alignment(Alignment::new(
                LayoutAlignmentX::Left,
                LayoutAlignmentY::Center,
            ))
            .direction(LayoutDirection::LeftToRight)
            .end()
            .corner_radius()
            .top_left(t.radius_sm)
            .top_right(t.radius_sm)
            .bottom_left(if expanded { 0.0 } else { t.radius_sm })
            .bottom_right(if expanded { 0.0 } else { t.radius_sm })
            .end()
            .background_color(if hovered { t.row_hover } else { t.bg_panel });

        let mut toggle = false;
        let mut action_clicked = false;
        clay.with(&row, |clay| {
            ui_icon(
                clay,
                ctx,
                "var-a-grip",
                key,
                IconId::Grip,
                ICON_SIZE_SM,
                t.text_disabled,
            );

            ui_icon(
                clay,
                ctx,
                "var-a-ico",
                key,
                item.icon,
                ICON_SIZE_MD,
                shade.icon_fg,
            );

            ui_grow(clay, |clay| {
                ui_row_center(clay, t.space_sm, |clay| {
                    ui_text_nowrap(
                        clay,
                        item.name,
                        FONT_SANS_BOLD,
                        t.font_sm,
                        t.text_primary,
                    );
                    if !item.qty_text.is_empty() {
                        ui_text_nowrap(
                            clay,
                            item.qty_text,
                            FONT_MONO,
                            t.font_xs,
                            t.text_secondary,
                        );
                    }
                    if !item.cards.is_empty() {
                        let cards_label = match item.cards.len() {
                            3 => "3 karty",
                            4 => "4 karty",
                            _ => "5 kart",
                        };
                        ui_text_nowrap(clay, cards_label, FONT_SANS, t.font_2xs, t.text_muted);
                    }
                });
            });

            if let Some((act_label, act_icon)) = item.primary_action
                && ui_inline_action(
                    clay,
                    ctx,
                    &InlineActionConfig {
                        id_prefix: "var-a-act",
                        index: key,
                        icon: Some(act_icon),
                        label: act_label,
                        style: ButtonStyle::Ghost,
                        disabled: false,
                        bypass_readonly: false,
                        meta: None,
                    },
                )
            {
                action_clicked = true;
                actions_out.push(StripShowcaseAction::DemoFeedback(format!(
                    "{} → {}",
                    item.name, act_label
                )));
            }

            ui_fixed_box(clay, COL_WEIGHT_W, LayoutAlignmentX::Right, |clay| {
                ui_text_nowrap(clay, item.weight_text, FONT_MONO, t.font_xs, t.text_muted);
            });

            ui_icon(
                clay,
                ctx,
                "var-a-chev",
                key,
                if expanded {
                    IconId::ChevronDown
                } else {
                    IconId::ChevronRight
                },
                ICON_SIZE_SM,
                t.text_muted,
            );

            if !action_clicked && interactive && clay.hovered() && ctx.input.pressed {
                toggle = true;
            }
        });

        if toggle {
            actions_out.push(StripShowcaseAction::ToggleExpand(key));
        }

        if expanded {
            render_expanded_drawer(clay, ctx, item, key, card_style, ui, actions_out);
        }
    });
}

fn render_expanded_drawer<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    item: &'static DemoItem,
    key: u32,
    card_style: CardLayoutStyle,
    ui: &'render StripShowcaseState,
    actions_out: &mut Vec<StripShowcaseAction>,
) {
    let t = ctx.theme;
    let mut drawer = Declaration::new();
    drawer
        .id(clay.id_index("var-drawer", key))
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

    clay.with(&drawer, |clay| {
        if item.cards.is_empty() {
            ui_text(clay, item.description, FONT_SANS, t.font_xs, t.text_secondary);
        } else {
            match card_style {
                CardLayoutStyle::Strips => {
                    for (ci, card) in item.cards.iter().enumerate() {
                        render_action_card_strip(clay, ctx, key * 16 + ci as u32, card);
                    }
                }
                CardLayoutStyle::Grid => {
                    for pair_idx in (0..item.cards.len()).step_by(2) {
                        ui_row(clay, t.space_sm, |clay| {
                            render_action_card_tile(
                                clay,
                                ctx,
                                key * 16 + pair_idx as u32,
                                &item.cards[pair_idx],
                            );
                            if pair_idx + 1 < item.cards.len() {
                                render_action_card_tile(
                                    clay,
                                    ctx,
                                    key * 16 + (pair_idx + 1) as u32,
                                    &item.cards[pair_idx + 1],
                                );
                            } else {
                                let mut empty_slot = Declaration::new();
                                empty_slot.layout().width(Sizing::Percent(0.5)).end();
                                clay.with(&empty_slot, |_| {});
                            }
                        });
                    }
                }
                CardLayoutStyle::Accordion => {
                    for (ci, card) in item.cards.iter().enumerate() {
                        let acc_key = 4000 + item.id * 16 + ci as u32;
                        render_action_card_accordion(clay, ctx, acc_key, card, ui, actions_out);
                    }
                }
            }
        }

        // Quiet bottom action bar inside expanded drawer
        ui_row_center(clay, t.space_xs, |clay| {
            ui_kv_chip(clay, ctx, item.stat_key, item.stat_val, Tone::Neutral);
            ui_kv_chip(clay, ctx, "TYP", item.category, Tone::Neutral);
            if let Some((filled, total)) = item.pips {
                ui_pip_bar(clay, ctx, filled, total, Tone::Neutral);
            }
            ui_grow(clay, |_| {});

            if item.can_split
                && ui_inline_action(
                    clay,
                    ctx,
                    &InlineActionConfig {
                        id_prefix: "var-drw-act",
                        index: key * 10 + 2,
                        icon: Some(IconId::Split),
                        label: "Podziel",
                        style: ButtonStyle::Outline(Tone::Neutral),
                        disabled: false,
                        bypass_readonly: false,
                        meta: None,
                    },
                )
            {
                actions_out.push(StripShowcaseAction::DemoFeedback(format!(
                    "Podziel: {}",
                    item.name
                )));
            }
            if item.can_merge
                && ui_inline_action(
                    clay,
                    ctx,
                    &InlineActionConfig {
                        id_prefix: "var-drw-act",
                        index: key * 10 + 3,
                        icon: Some(IconId::Merge),
                        label: "Połącz",
                        style: ButtonStyle::Outline(Tone::Neutral),
                        disabled: false,
                        bypass_readonly: false,
                        meta: None,
                    },
                )
            {
                actions_out.push(StripShowcaseAction::DemoFeedback(format!(
                    "Połącz: {}",
                    item.name
                )));
            }
        });
    });
}

// -------------------------------------------------------------------------
// Weapon Action Card Style 1: Compact Action Strips
// -------------------------------------------------------------------------

fn render_card_num_pill<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    card_num: &'render str,
) {
    let t = ctx.theme;
    let mut badge = Declaration::new();
    badge
        .layout()
        .width(fixed!(CARD_BADGE_W))
        .padding(Padding::new(t.space_2xs, t.space_2xs, t.space_3xs, t.space_3xs))
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Center,
            LayoutAlignmentY::Center,
        ))
        .end()
        .corner_radius()
        .all(t.radius_xs)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_elevated);
    clay.with(&badge, |clay| {
        ui_text_nowrap(clay, card_num, FONT_MONO, t.font_xs, t.text_primary);
    });
}

fn render_action_card_strip<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    idx: u32,
    card: &'static DemoActionCard,
) {
    let t = ctx.theme;
    let mut row = Declaration::new();
    row.id(clay.id_index("ac-strip", idx))
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_sm, t.space_md, t.space_xs, t.space_xs))
        .child_gap(t.space_xs)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_sm)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_panel);

    clay.with(&row, |clay| {
        ui_row_center(clay, t.space_sm, |clay| {
            render_card_num_pill(clay, ctx, card.card_num);
            ui_text_nowrap(clay, card.name, FONT_SANS_BOLD, t.font_sm, t.text_primary);
            ui_text_nowrap(
                clay,
                card.cost,
                FONT_MONO,
                t.font_xs,
                t.palette(Tone::Amber).text,
            );
            ui_grow(clay, |_| {});

            if card.hit != "—" {
                ui_text_nowrap(clay, "Traf:", FONT_SANS, t.font_2xs, t.text_muted);
                ui_text_nowrap(clay, card.hit, FONT_MONO, t.font_xs, t.text_secondary);
            }
            if card.dmg != "—" {
                ui_text_nowrap(clay, "Obr:", FONT_SANS, t.font_2xs, t.text_muted);
                ui_text_nowrap(clay, card.dmg, FONT_MONO, t.font_xs, t.text_primary);
            }
            ui_text_nowrap(clay, card.range, FONT_SANS, t.font_2xs, t.text_muted);
            ui_text_nowrap(
                clay,
                card.turn,
                FONT_SANS_BOLD,
                t.font_2xs,
                if card.is_reaction {
                    t.palette(Tone::Sky).text
                } else {
                    t.text_muted
                },
            );
        });

        for bullet in card.bullets {
            ui_text(clay, bullet, FONT_SANS, t.font_xs, t.text_secondary);
        }
    });
}

// -------------------------------------------------------------------------
// Weapon Action Card Style 2: 2-Column Tactical RPG Cards
// -------------------------------------------------------------------------

fn render_tiered_card_num_pill<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    card_num: &'render str,
) {
    let t = ctx.theme;
    let val = card_num.parse::<i32>().unwrap_or(0);
    let shade = t.card_value_shade(val);
    let mut badge = Declaration::new();
    badge
        .layout()
        .width(fixed!(CARD_BADGE_W))
        .padding(Padding::new(t.space_2xs, t.space_2xs, t.space_3xs, t.space_3xs))
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Center,
            LayoutAlignmentY::Center,
        ))
        .end()
        .corner_radius()
        .all(t.radius_xs)
        .end()
        .border()
        .color(shade.tile_border)
        .all_directions(t.border_thin)
        .end()
        .background_color(shade.tile_bg);
    clay.with(&badge, |clay| {
        ui_text_nowrap(clay, card_num, FONT_MONO, t.font_sm, shade.icon_fg);
    });
}

fn turn_owner_color(t: &ui_kit::theme::Theme, token: &str) -> clay_layout::Color {
    match token {
        "Gracza" => t.palette(Tone::Emerald).text,
        "Wroga" => t.palette(Tone::Rose).text,
        "Sojusznika" => t.palette(Tone::Sky).text,
        _ => t.text_muted,
    }
}

/// Borderless colored turn-execution statement (`Gracza` Emerald, `Wroga` Rose, `Sojusznika` Sky).
fn render_turn_statement<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    turn: &'render str,
) {
    let t = ctx.theme;
    let (first, second) = match turn.split_once('/') {
        Some((a, b)) => (a, Some(b)),
        None => (turn, None),
    };

    let mut text_row = Declaration::new();
    text_row
        .layout()
        .child_gap(t.space_3xs)
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Left,
            LayoutAlignmentY::Center,
        ))
        .direction(LayoutDirection::LeftToRight)
        .end();
    clay.with(&text_row, |clay| {
        ui_text_nowrap(
            clay,
            first,
            FONT_SANS_BOLD,
            t.font_xs,
            turn_owner_color(t, first),
        );
        if let Some(b) = second {
            ui_text_nowrap(clay, "/", FONT_SANS, t.font_xs, t.text_muted);
            ui_text_nowrap(clay, b, FONT_SANS_BOLD, t.font_xs, turn_owner_color(t, b));
        }
    });
}

fn render_action_card_tile<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    idx: u32,
    card: &'static DemoActionCard,
) {
    let t = ctx.theme;
    let mut tile = Declaration::new();
    tile.id(clay.id_index("ac-tile", idx))
        .layout()
        .width(Sizing::Percent(0.5))
        .height(grow!())
        .padding(Padding::all(t.space_md))
        .child_gap(t.space_sm)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(t.border_subtle)
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_panel);

    clay.with(&tile, |clay| {
        // Card header: tiered card # pill + bold title + subtle amber AP cost pill
        ui_row_center(clay, t.space_xs, |clay| {
            render_tiered_card_num_pill(clay, ctx, card.card_num);
            ui_grow(clay, |clay| {
                ui_text_nowrap(clay, card.name, FONT_SANS_BOLD, t.font_md, t.text_primary);
            });
            ui_chip(clay, ctx, card.cost, Tone::Amber, ChipStyle::Subtle);
        });

        // Telemetry rail with surgical color coding: Sky for Hit, Rose for Damage, Neutral for Range/Targets
        let mut stats = Declaration::new();
        stats
            .layout()
            .width(grow!())
            .padding(Padding::new(t.space_sm, t.space_sm, t.space_xs, t.space_xs))
            .child_gap(t.space_md)
            .direction(LayoutDirection::LeftToRight)
            .end()
            .corner_radius()
            .all(t.radius_xs)
            .end()
            .background_color(t.bg_elevated);
        clay.with(&stats, |clay| {
            ui_col(clay, t.space_3xs, |clay| {
                ui_text_nowrap(clay, "Trafienie", FONT_SANS, t.font_xs, t.text_muted);
                ui_text_nowrap(
                    clay,
                    card.hit,
                    FONT_MONO,
                    t.font_sm,
                    if card.hit == "—" {
                        t.text_muted
                    } else {
                        t.palette(Tone::Sky).text
                    },
                );
            });
            ui_col(clay, t.space_3xs, |clay| {
                ui_text_nowrap(clay, "Obrażenia", FONT_SANS, t.font_xs, t.text_muted);
                ui_text_nowrap(
                    clay,
                    card.dmg,
                    FONT_MONO,
                    t.font_sm,
                    if card.dmg == "—" {
                        t.text_muted
                    } else {
                        t.palette(Tone::Rose).text
                    },
                );
            });
            ui_col(clay, t.space_3xs, |clay| {
                ui_text_nowrap(clay, "Zasięg / Cele", FONT_SANS, t.font_xs, t.text_muted);
                ui_row_center(clay, t.space_2xs, |clay| {
                    ui_text_nowrap(clay, card.range, FONT_SANS, t.font_sm, t.text_secondary);
                    ui_text_nowrap(clay, "·", FONT_SANS, t.font_sm, t.text_muted);
                    ui_text_nowrap(clay, card.targets, FONT_MONO, t.font_sm, t.text_secondary);
                });
            });
        });

        // Rule bullets (crisp white for readability)
        ui_col(clay, t.space_2xs, |clay| {
            for bullet in card.bullets {
                ui_text(clay, bullet, FONT_SANS, t.font_sm, t.text_primary);
            }
        });

        // Push footer turn statement cleanly to bottom of equal-height cards
        let mut vspacer = Declaration::new();
        vspacer.layout().height(grow!()).end();
        clay.with(&vspacer, |_| {});

        // Borderless turn-execution statement (split color mark for multi-turn cards)
        ui_row_center(clay, t.space_xs, |clay| {
            ui_grow(clay, |_| {});
            render_turn_statement(clay, ctx, card.turn);
        });
    });
}

// -------------------------------------------------------------------------
// Weapon Action Card Style 3: Collapsible Accordion Mini-Strips
// -------------------------------------------------------------------------

fn render_action_card_accordion<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    acc_key: u32,
    card: &'static DemoActionCard,
    ui: &'render StripShowcaseState,
    actions_out: &mut Vec<StripShowcaseAction>,
) {
    let t = ctx.theme;
    let open = ui.expanded_keys.contains(&acc_key);

    let mut outer = Declaration::new();
    outer
        .id(clay.id_index("ac-acc", acc_key))
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_sm)
        .end()
        .border()
        .color(if open {
            t.border_strong
        } else {
            t.border_subtle
        })
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_panel);

    clay.with(&outer, |clay| {
        let hdr_id = clay.id_index("ac-acc-hdr", acc_key);
        let interactive = ctx.can_interact(true);
        let hovered = interactive && clay.pointer_over(hdr_id);

        let mut hdr = Declaration::new();
        hdr.id(hdr_id)
            .layout()
            .width(grow!())
            .padding(Padding::new(t.space_sm, t.space_sm, t.space_xs, t.space_xs))
            .child_gap(t.space_sm)
            .child_alignment(Alignment::new(
                LayoutAlignmentX::Left,
                LayoutAlignmentY::Center,
            ))
            .direction(LayoutDirection::LeftToRight)
            .end()
            .corner_radius()
            .top_left(t.radius_sm)
            .top_right(t.radius_sm)
            .bottom_left(if open { 0.0 } else { t.radius_sm })
            .bottom_right(if open { 0.0 } else { t.radius_sm })
            .end()
            .background_color(if hovered { t.row_hover } else { t.bg_panel });

        let mut toggle = false;
        clay.with(&hdr, |clay| {
            if interactive && clay.hovered() && ctx.input.pressed {
                toggle = true;
            }
            render_card_num_pill(clay, ctx, card.card_num);
            ui_grow(clay, |clay| {
                ui_text_nowrap(clay, card.name, FONT_SANS_BOLD, t.font_xs, t.text_primary);
            });
            ui_fixed_box(clay, ACTION_COST_W, LayoutAlignmentX::Right, |clay| {
                ui_text_nowrap(
                    clay,
                    card.cost,
                    FONT_MONO,
                    t.font_xs,
                    t.palette(Tone::Amber).text,
                );
            });
            if card.dmg != "—" {
                ui_text_nowrap(clay, card.dmg, FONT_MONO, t.font_xs, t.text_secondary);
            }
            ui_text_nowrap(
                clay,
                card.turn,
                FONT_SANS,
                t.font_2xs,
                if card.is_reaction {
                    t.palette(Tone::Sky).text
                } else {
                    t.text_muted
                },
            );
            ui_icon(
                clay,
                ctx,
                "ac-acc-chev",
                acc_key,
                if open {
                    IconId::ChevronDown
                } else {
                    IconId::ChevronRight
                },
                ICON_SIZE_SM,
                t.text_muted,
            );
        });
        if toggle {
            actions_out.push(StripShowcaseAction::ToggleExpand(acc_key));
        }

        if open {
            let mut body = Declaration::new();
            body.id(clay.id_index("ac-acc-body", acc_key))
                .layout()
                .width(grow!())
                .padding(Padding::new(t.space_md, t.space_md, t.space_xs, t.space_sm))
                .child_gap(t.space_2xs)
                .direction(LayoutDirection::TopToBottom)
                .end()
                .border()
                .color(t.border_subtle)
                .top(t.border_thin)
                .end();
            clay.with(&body, |clay| {
                ui_row_center(clay, t.space_md, |clay| {
                    ui_text_nowrap(clay, "Trafienie:", FONT_SANS, t.font_2xs, t.text_muted);
                    ui_text_nowrap(clay, card.hit, FONT_MONO, t.font_xs, t.text_primary);
                    ui_text_nowrap(clay, "Zasięg:", FONT_SANS, t.font_2xs, t.text_muted);
                    ui_text_nowrap(clay, card.range, FONT_SANS, t.font_xs, t.text_secondary);
                    ui_text_nowrap(clay, "Cele:", FONT_SANS, t.font_2xs, t.text_muted);
                    ui_text_nowrap(clay, card.targets, FONT_MONO, t.font_xs, t.text_secondary);
                });
                for bullet in card.bullets {
                    ui_text(clay, bullet, FONT_SANS, t.font_xs, t.text_secondary);
                }
            });
        }
    });
}
