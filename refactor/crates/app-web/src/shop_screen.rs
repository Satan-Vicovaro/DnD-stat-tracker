use std::collections::BTreeSet;

use clay_layout::{
    ClayLayoutScope, Declaration, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
};
use game_core::{
    ActionCard, GameCommand, GameEngine, ItemCategory, ItemTemplate, Payment, ShopTab,
    clothing_suggested_unit_cost, repair_kit_suggested_cost,
};
use ui_kit::{
    context::{ElementMeta, OverlayKind, UiContext},
    controls::{
        ButtonConfig, ButtonSize, ButtonStyle, CheckboxConfig, ui_button, ui_checkbox,
    },
    inputs::{StepperAction, StepperConfig, StepperSize, TextInputConfig, ui_stepper, ui_text_input},
    layout::{
        CardConfig, SectionHeaderConfig, ui_card, ui_col, ui_divider, ui_grow, ui_row,
        ui_row_center, ui_section_header, ui_text, ui_text_nowrap,
    },
    overlays::{ModalConfig, ModalSize, TabItem, TabStyle, TabsConfig, ui_modal, ui_tabs},
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Tone},
};

use crate::economy_bar::{EconomyBarStrings, render_economy_bar, render_tag_pill};

const WIDE_LAYOUT_THRESHOLD: f32 = 1220.0;
const CENTERED_CONTENT_FRAC: f32 = 0.88;
const SEARCH_INPUT_W: f32 = 280.0;
const COIN_INPUT_W: f32 = 110.0;
const DEFAULT_REPAIR_BUDGET: u32 = 100;

pub const FIELD_SHOP_SEARCH: &str = "shop-search-input";
pub const FIELD_PAY_GOLD: &str = "shop-pay-gold";
pub const FIELD_PAY_SILVER: &str = "shop-pay-silver";
pub const FIELD_PAY_COPPER: &str = "shop-pay-copper";
pub const FIELD_PAY_BUDGET: &str = "shop-pay-budget";

const MAX_SHOP_SLOTS: usize = 64;
const SHOP_ITEM_HDR_IDS: [&str; MAX_SHOP_SLOTS] = [
    "shop-item-0", "shop-item-1", "shop-item-2", "shop-item-3", "shop-item-4", "shop-item-5",
    "shop-item-6", "shop-item-7", "shop-item-8", "shop-item-9", "shop-item-10", "shop-item-11",
    "shop-item-12", "shop-item-13", "shop-item-14", "shop-item-15", "shop-item-16", "shop-item-17",
    "shop-item-18", "shop-item-19", "shop-item-20", "shop-item-21", "shop-item-22", "shop-item-23",
    "shop-item-24", "shop-item-25", "shop-item-26", "shop-item-27", "shop-item-28", "shop-item-29",
    "shop-item-30", "shop-item-31", "shop-item-32", "shop-item-33", "shop-item-34", "shop-item-35",
    "shop-item-36", "shop-item-37", "shop-item-38", "shop-item-39", "shop-item-40", "shop-item-41",
    "shop-item-42", "shop-item-43", "shop-item-44", "shop-item-45", "shop-item-46", "shop-item-47",
    "shop-item-48", "shop-item-49", "shop-item-50", "shop-item-51", "shop-item-52", "shop-item-53",
    "shop-item-54", "shop-item-55", "shop-item-56", "shop-item-57", "shop-item-58", "shop-item-59",
    "shop-item-60", "shop-item-61", "shop-item-62", "shop-item-63",
];
const SHOP_BUY_BTN_IDS: [&str; MAX_SHOP_SLOTS] = [
    "shop-buy-0", "shop-buy-1", "shop-buy-2", "shop-buy-3", "shop-buy-4", "shop-buy-5",
    "shop-buy-6", "shop-buy-7", "shop-buy-8", "shop-buy-9", "shop-buy-10", "shop-buy-11",
    "shop-buy-12", "shop-buy-13", "shop-buy-14", "shop-buy-15", "shop-buy-16", "shop-buy-17",
    "shop-buy-18", "shop-buy-19", "shop-buy-20", "shop-buy-21", "shop-buy-22", "shop-buy-23",
    "shop-buy-24", "shop-buy-25", "shop-buy-26", "shop-buy-27", "shop-buy-28", "shop-buy-29",
    "shop-buy-30", "shop-buy-31", "shop-buy-32", "shop-buy-33", "shop-buy-34", "shop-buy-35",
    "shop-buy-36", "shop-buy-37", "shop-buy-38", "shop-buy-39", "shop-buy-40", "shop-buy-41",
    "shop-buy-42", "shop-buy-43", "shop-buy-44", "shop-buy-45", "shop-buy-46", "shop-buy-47",
    "shop-buy-48", "shop-buy-49", "shop-buy-50", "shop-buy-51", "shop-buy-52", "shop-buy-53",
    "shop-buy-54", "shop-buy-55", "shop-buy-56", "shop-buy-57", "shop-buy-58", "shop-buy-59",
    "shop-buy-60", "shop-buy-61", "shop-buy-62", "shop-buy-63",
];

const SHOP_TAB_META: [(ShopTab, Tone, &str); 5] = [
    (ShopTab::All, Tone::Amber, "shop-tab-all"),
    (ShopTab::Weapons, Tone::Rose, "shop-tab-weapons"),
    (ShopTab::Protection, Tone::Sky, "shop-tab-protection"),
    (ShopTab::Gear, Tone::Teal, "shop-tab-gear"),
    (
        ShopTab::ConsumablesAndMagic,
        Tone::Purple,
        "shop-tab-consumables",
    ),
];

/// Payment modal state when buying an item from the Shop.
#[derive(Debug, Clone, Default)]
pub struct PaymentModalState {
    pub open: bool,
    pub template_id: String,
    pub item_name: String,
    pub suggested_price_label: String,
    pub base_unit_silver: Option<u32>,
    pub supports_pockets: bool,
    pub is_repair_kit: bool,
    pub quantity: u32,
    pub with_pockets: bool,
    pub repair_budget: u32,
    pub repair_budget_input: String,
    pub gold_input: String,
    pub silver_input: String,
    pub copper_input: String,
}

impl PaymentModalState {
    pub fn open_for(&mut self, tpl: &ItemTemplate) {
        self.open = true;
        self.template_id = tpl.id.clone();
        self.item_name = tpl.name.clone();
        self.suggested_price_label = tpl.price.display_badge();
        self.base_unit_silver = tpl.price.suggested_unit_silver();
        self.supports_pockets = tpl.supports_pockets;
        self.is_repair_kit = tpl.is_repair_kit;
        self.quantity = 1;
        self.with_pockets = false;
        self.repair_budget = DEFAULT_REPAIR_BUDGET;
        self.repair_budget_input = DEFAULT_REPAIR_BUDGET.to_string();
        self.gold_input = "0".to_string();
        self.copper_input = "0".to_string();
        self.recalculate_suggested_silver();
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn recalculate_suggested_silver(&mut self) {
        let suggested = if self.is_repair_kit {
            repair_kit_suggested_cost(self.repair_budget).saturating_mul(self.quantity)
        } else if let Some(base) = self.base_unit_silver {
            let unit = if self.supports_pockets {
                clothing_suggested_unit_cost(base, self.with_pockets)
            } else {
                base
            };
            unit.saturating_mul(self.quantity)
        } else {
            0
        };
        self.silver_input = suggested.to_string();
    }

    pub fn parsed_payment(&self) -> Option<Payment> {
        let g = parse_u32_or_zero(&self.gold_input)?;
        let s = parse_u32_or_zero(&self.silver_input)?;
        let c = parse_u32_or_zero(&self.copper_input)?;
        Some(Payment::new(g, s, c))
    }

    pub fn build_command(&self) -> Option<GameCommand> {
        let payment = self.parsed_payment()?;
        Some(GameCommand::BuyCatalogItem {
            template_id: self.template_id.clone(),
            quantity: self.quantity.max(1),
            payment,
            with_pockets: self.supports_pockets && self.with_pockets,
            repair_budget_silver: if self.is_repair_kit {
                Some(self.repair_budget)
            } else {
                None
            },
        })
    }
}

fn parse_u32_or_zero(raw: &str) -> Option<u32> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Some(0);
    }
    trimmed.parse::<u32>().ok()
}

/// UI-only state for the `Sklep` screen.
#[derive(Debug, Clone)]
pub struct ShopScreenState {
    pub active_tab: ShopTab,
    pub search_query: String,
    pub expanded_ids: BTreeSet<String>,
    pub payment_modal: PaymentModalState,
    pub actions: Vec<ShopUiAction>,
}

impl Default for ShopScreenState {
    fn default() -> Self {
        Self {
            active_tab: ShopTab::All,
            search_query: String::new(),
            expanded_ids: BTreeSet::new(),
            payment_modal: PaymentModalState::default(),
            actions: Vec::new(),
        }
    }
}

impl ShopScreenState {
    pub fn handle_text_input(&mut self, field_id: &str, text: &str) -> bool {
        match field_id {
            FIELD_SHOP_SEARCH => {
                self.search_query = text.to_string();
            }
            FIELD_PAY_GOLD => {
                self.payment_modal.gold_input = text.to_string();
            }
            FIELD_PAY_SILVER => {
                self.payment_modal.silver_input = text.to_string();
            }
            FIELD_PAY_COPPER => {
                self.payment_modal.copper_input = text.to_string();
            }
            FIELD_PAY_BUDGET => {
                self.payment_modal.repair_budget_input = text.to_string();
                if let Ok(budget) = text.trim().parse::<u32>()
                    && budget >= 1
                {
                    self.payment_modal.repair_budget = budget;
                    self.payment_modal.recalculate_suggested_silver();
                }
            }
            _ => return false,
        }
        true
    }
}

/// Actions emitted by `Sklep` and applied in Phase 3.
#[derive(Debug, Clone)]
pub enum ShopUiAction {
    Command(GameCommand),
    SelectTab(ShopTab),
    ClearSearch,
    ToggleExpand(String),
    OpenBuyModal(String),
    CloseBuyModal,
    PaymentQtyDelta(i32),
    PaymentTogglePockets,
    PaymentBudgetDelta(i32),
    ConfirmBuy,
}

struct FormattedShopItem {
    slot_idx: usize,
    id: String,
    name: String,
    category_label: &'static str,
    price_badge: String,
    space_label: String,
    description_bullets: Vec<String>,
    action_cost_note: String,
    actions: Vec<FormattedActionCard>,
}

struct FormattedActionCard {
    name: String,
    cost_badge: String,
    card_val: String,
    range: String,
    hit: String,
    dmg: String,
    targets: String,
    turn: String,
    desc: String,
}

struct FormattedSubgroup {
    category: ItemCategory,
    title: String,
    items: Vec<FormattedShopItem>,
}

/// Pre-formatted strings rebuilt in Phase 1 so Phase 2 borrows immutably (`ADR-005`).
#[derive(Default)]
pub struct ShopScreenStrings {
    pub economy: EconomyBarStrings,
    tab_badges: [Option<String>; 5],
    subgroups: Vec<FormattedSubgroup>,
    total_matches: usize,
    empty_message: String,
    pay_qty_text: String,
    pay_budget_preview: String,
    pay_wallet_gold: String,
    pay_wallet_silver: String,
    pay_wallet_copper: String,
    pay_can_confirm: bool,
    pay_error: Option<String>,
}

fn format_action(a: &ActionCard) -> FormattedActionCard {
    FormattedActionCard {
        name: a.action_name.clone(),
        cost_badge: format!("PA: {}", format_compact_f64(a.action_cost)),
        card_val: format!("Odp: {}", a.card_value),
        range: if a.range.is_empty() {
            String::new()
        } else {
            format!("Zas: {}", a.range)
        },
        hit: if a.hit_roll.is_empty() {
            String::new()
        } else {
            format!("Traf: {}", a.hit_roll)
        },
        dmg: if a.damage_roll.is_empty() {
            String::new()
        } else {
            format!("Obr: {}", a.damage_roll)
        },
        targets: if a.targets.is_empty() {
            String::new()
        } else {
            format!("Cel: {}", a.targets)
        },
        turn: if a.turn_execution.is_empty() {
            String::new()
        } else {
            format!("Tura: {}", a.turn_execution)
        },
        desc: a.description.replace("||", " · "),
    }
}

fn format_compact_f64(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

impl ShopScreenStrings {
    pub fn rebuild(&mut self, engine: &GameEngine, ui: &ShopScreenState) {
        self.economy.rebuild(engine);
        let searching = !ui.search_query.trim().is_empty();

        for (i, (tab, _, _)) in SHOP_TAB_META.iter().enumerate() {
            let count = engine.shop_items(*tab, &ui.search_query).len();
            self.tab_badges[i] = if searching {
                Some(count.to_string())
            } else {
                None
            };
        }

        let matched = engine.shop_items(ui.active_tab, &ui.search_query);
        self.total_matches = matched.len();
        self.empty_message = format!(
            "Nie znaleziono przedmiotów dla \"{}\" w zakładce \"{}\".",
            ui.search_query.trim(),
            ui.active_tab.display_name()
        );

        self.subgroups.clear();
        let mut slot_idx = 0usize;
        for &subcat in ui.active_tab.subcategories() {
            let mut items = Vec::new();
            for tpl in matched.iter().filter(|t| t.category == subcat) {
                if slot_idx >= MAX_SHOP_SLOTS {
                    break;
                }
                let space_label = if tpl.is_repair_kit {
                    "Masa: 0.05·X".to_string()
                } else if tpl.armor_tier.is_some() {
                    format!(
                        "1 slot zbroi (w plecaku: {})",
                        format_compact_f64(tpl.space_taken)
                    )
                } else {
                    format!("Masa: {}", format_compact_f64(tpl.space_taken))
                };
                let description_bullets = tpl
                    .description
                    .split("||")
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                items.push(FormattedShopItem {
                    slot_idx,
                    id: tpl.id.clone(),
                    name: tpl.name.clone(),
                    category_label: tpl.category.display_name(),
                    price_badge: tpl.price.display_badge(),
                    space_label,
                    description_bullets,
                    action_cost_note: tpl.action_cost_note.clone(),
                    actions: tpl.actions.iter().map(format_action).collect(),
                });
                slot_idx += 1;
            }
            if !items.is_empty() {
                self.subgroups.push(FormattedSubgroup {
                    category: subcat,
                    title: format!("{} ({})", subcat.display_name(), items.len()),
                    items,
                });
            }
        }

        // Payment modal strings
        let pm = &ui.payment_modal;
        self.pay_qty_text = pm.quantity.to_string();
        let est_space = f64::from(pm.repair_budget) * game_core::REPAIR_KIT_SPACE_PER_SILVER;
        self.pay_budget_preview = format!(
            "Budżet napraw: {} Ag · sugerowana cena: {} Ag · waga: {:.2}",
            pm.repair_budget,
            repair_kit_suggested_cost(pm.repair_budget),
            est_space
        );
        self.pay_wallet_gold = format!("Posiadasz: {} Au", engine.wallet.gold);
        self.pay_wallet_silver = format!("Posiadasz: {} Ag", engine.wallet.silver);
        self.pay_wallet_copper = format!("Posiadasz: {} Cu", engine.wallet.copper);

        if pm.is_repair_kit && pm.repair_budget == 0 {
            self.pay_can_confirm = false;
            self.pay_error = Some("Budżet napraw musi wynosić co najmniej 1 Ag.".to_string());
        } else if let Some(payment) = pm.parsed_payment() {
            if engine.wallet.can_afford(payment) {
                self.pay_can_confirm = true;
                self.pay_error = None;
            } else {
                self.pay_can_confirm = false;
                self.pay_error = Some("Niewystarczające środki w wybranym nominale!".to_string());
            }
        } else {
            self.pay_can_confirm = false;
            self.pay_error = Some("Wpisz poprawne liczby całkowite (≥ 0).".to_string());
        }
    }
}

fn category_tone(cat: ItemCategory) -> Tone {
    match cat {
        ItemCategory::Melee | ItemCategory::Ranged => Tone::Rose,
        ItemCategory::Ammo => Tone::Orange,
        ItemCategory::Shield | ItemCategory::Armor => Tone::Sky,
        ItemCategory::Clothing | ItemCategory::Container => Tone::Teal,
        ItemCategory::RepairKit => Tone::Amber,
        ItemCategory::Consumable | ItemCategory::Supply => Tone::Emerald,
        ItemCategory::MagicStone => Tone::Purple,
        ItemCategory::Misc => Tone::Neutral,
    }
}

pub fn render_shop_screen<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    engine: &'render GameEngine,
    ui: &'render ShopScreenState,
    strings: &'render ShopScreenStrings,
    actions_out: &mut Vec<ShopUiAction>,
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
        col.id(clay.id("shop-screen-col"))
            .layout()
            .width(content_width)
            .child_gap(t.space_lg)
            .direction(LayoutDirection::TopToBottom)
            .end();

        clay.with(&col, |clay| {
            let mut eco_cmds = Vec::new();
            render_economy_bar(clay, ctx, engine, &strings.economy, &mut eco_cmds);
            for c in eco_cmds {
                actions_out.push(ShopUiAction::Command(c));
            }

            ui_card(
                clay,
                ctx,
                &CardConfig {
                    meta: Some(ElementMeta::new("shop-catalog-card", "region")),
                    ..CardConfig::new("shop-catalog-card-el")
                },
                |clay, ctx| {
                    ui_row_center(clay, t.space_md, |clay| {
                        ui_grow(clay, |clay| {
                            ui_section_header(
                                clay,
                                ctx,
                                &SectionHeaderConfig {
                                    id: "shop-hdr",
                                    title: "SKLEP",
                                    subtitle: Some(
                                        "5 głównych zakładek z podkategoriami i płatnością w dokładnych monetach",
                                    ),
                                    badge: None,
                                    tone: Some(Tone::Emerald),
                                },
                            );
                        });

                        let search_res = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                width: fixed!(SEARCH_INPUT_W),
                                kind: OverlayKind::Search,
                                clear_btn: Some((
                                    "shop-search-clear",
                                    ElementMeta::new("shop-search-clear", "button"),
                                )),
                                meta: Some(ElementMeta::new(FIELD_SHOP_SEARCH, "searchbox")),
                                ..TextInputConfig::new(
                                    FIELD_SHOP_SEARCH,
                                    ui.search_query.as_str(),
                                    "Szukaj w sklepie...",
                                )
                            },
                        );
                        if search_res.cleared {
                            actions_out.push(ShopUiAction::ClearSearch);
                        }
                    });

                    // 5 top-level shop tabs with optional match-count badges
                    let tab_items: Vec<TabItem<'render>> = SHOP_TAB_META
                        .iter()
                        .enumerate()
                        .map(|(i, (tab, tone, tid))| TabItem {
                            label: tab.display_name(),
                            badge: strings.tab_badges[i].as_deref(),
                            tone: *tone,
                            meta: Some(ElementMeta::new(tid, "tab")),
                        })
                        .collect();
                    let active_idx = SHOP_TAB_META
                        .iter()
                        .position(|(tab, _, _)| *tab == ui.active_tab)
                        .unwrap_or(0);

                    if let Some(picked) = ui_tabs(
                        clay,
                        ctx,
                        &TabsConfig {
                            id: "shop-cat-tabs",
                            items: &tab_items,
                            selected: active_idx,
                            style: TabStyle::Pills,
                            bypass_readonly: true,
                        },
                    ) && let Some((tab, _, _)) = SHOP_TAB_META.get(picked)
                    {
                        actions_out.push(ShopUiAction::SelectTab(*tab));
                    }

                    ui_divider(clay, ctx, "shop-tabs-div");

                    if strings.total_matches == 0 {
                        ui_col(clay, t.space_sm, |clay| {
                            ui_text(
                                clay,
                                strings.empty_message.as_str(),
                                FONT_SANS,
                                t.font_sm,
                                t.text_muted,
                            );
                            if !ui.search_query.is_empty()
                                && ui_button(
                                    clay,
                                    ctx,
                                    &ButtonConfig {
                                        style: ButtonStyle::Subtle(Tone::Amber),
                                        size: ButtonSize::Sm,
                                        meta: Some(ElementMeta::new(
                                            "shop-empty-clear-btn",
                                            "button",
                                        )),
                                        ..ButtonConfig::new(
                                            "shop-empty-clear-btn",
                                            "Wyczyść wyszukiwanie",
                                        )
                                    },
                                )
                            {
                                actions_out.push(ShopUiAction::ClearSearch);
                            }
                        });
                    } else {
                        for (g_idx, group) in strings.subgroups.iter().enumerate() {
                            render_shop_subgroup(
                                clay,
                                ctx,
                                g_idx,
                                group,
                                ui,
                                actions_out,
                            );
                        }
                    }
                },
            );
        });
    });
}

fn render_shop_subgroup<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    g_idx: usize,
    group: &'render FormattedSubgroup,
    ui: &'render ShopScreenState,
    actions_out: &mut Vec<ShopUiAction>,
) {
    let t = ctx.theme;
    let tone = category_tone(group.category);
    let pal = t.palette(tone);

    let mut sub_wrap = Declaration::new();
    sub_wrap
        .id(clay.id_index("shop-subgrp", g_idx as u32 + 1))
        .layout()
        .width(grow!())
        .child_gap(t.space_xs)
        .direction(LayoutDirection::TopToBottom)
        .end();

    clay.with(&sub_wrap, |clay| {
        ui_row_center(clay, t.space_sm, |clay| {
            ui_text_nowrap(clay, group.title.as_str(), FONT_SANS_BOLD, t.font_xs, pal.text);
        });

        for item in &group.items {
            let expanded = ui.expanded_ids.contains(&item.id);
            render_shop_item_card(clay, ctx, item, tone, expanded, actions_out);
        }
    });
}

fn render_shop_item_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    item: &'render FormattedShopItem,
    tone: Tone,
    expanded: bool,
    actions_out: &mut Vec<ShopUiAction>,
) {
    let t = ctx.theme;
    let hdr_str = SHOP_ITEM_HDR_IDS[item.slot_idx];
    let buy_str = SHOP_BUY_BTN_IDS[item.slot_idx];

    let mut card = Declaration::new();
    card.id(clay.id_index("shop-card", item.slot_idx as u32 + 1))
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end()
        .border()
        .color(if expanded {
            t.palette(Tone::Amber).border
        } else {
            t.border_subtle
        })
        .all_directions(t.border_thin)
        .end()
        .background_color(t.bg_sunken);

    clay.with(&card, |clay| {
        // Clickable header row
        let hdr_id = clay.id(hdr_str);
        ctx.register_meta(hdr_id, Some(ElementMeta::new(hdr_str, "button")));
        let interactive = ctx.can_interact(true);
        let hovered = interactive && clay.pointer_over(hdr_id);

        let mut hdr = Declaration::new();
        hdr.id(hdr_id)
            .layout()
            .width(grow!())
            .padding(Padding::new(t.space_md, t.space_md, t.space_sm, t.space_sm))
            .child_gap(t.space_sm)
            .child_alignment(Alignment::new(
                LayoutAlignmentX::Left,
                LayoutAlignmentY::Center,
            ))
            .direction(LayoutDirection::LeftToRight)
            .end()
            .background_color(if hovered { t.row_hover } else { t.bg_panel });

        let mut toggle_clicked = false;
        clay.with(&hdr, |clay| {
            if interactive && clay.hovered() && ctx.input.pressed {
                toggle_clicked = true;
            }
            ui_text_nowrap(
                clay,
                if expanded { "▼" } else { "▶" },
                FONT_MONO,
                t.font_xs,
                t.palette(Tone::Amber).text,
            );
            ui_grow(clay, |clay| {
                ui_row_center(clay, t.space_sm, |clay| {
                    ui_text_nowrap(clay, item.name.as_str(), FONT_SANS_BOLD, t.font_sm, t.text_primary);
                    render_tag_pill(clay, ctx, item.category_label, tone);
                });
            });
            render_tag_pill(clay, ctx, item.price_badge.as_str(), Tone::Amber);
        });

        if toggle_clicked {
            actions_out.push(ShopUiAction::ToggleExpand(item.id.clone()));
        }

        if expanded {
            let mut body = Declaration::new();
            body.id(clay.id_index("shop-body", item.slot_idx as u32 + 1))
                .layout()
                .width(grow!())
                .padding(Padding::all(t.space_md))
                .child_gap(t.space_sm)
                .direction(LayoutDirection::TopToBottom)
                .end()
                .border()
                .color(t.border_subtle)
                .top(t.border_thin)
                .end()
                .background_color(t.bg_sunken);

            clay.with(&body, |clay| {
                ui_row_center(clay, t.space_md, |clay| {
                    ui_grow(clay, |clay| {
                        ui_row_center(clay, t.space_sm, |clay| {
                            ui_text_nowrap(
                                clay,
                                item.space_label.as_str(),
                                FONT_MONO,
                                t.font_xs,
                                t.text_secondary,
                            );
                            if !item.action_cost_note.is_empty() {
                                render_tag_pill(clay, ctx, item.action_cost_note.as_str(), Tone::Neutral);
                            }
                        });
                    });

                    if ui_button(
                        clay,
                        ctx,
                        &ButtonConfig {
                            style: ButtonStyle::Solid(Tone::Emerald),
                            size: ButtonSize::Sm,
                            meta: Some(ElementMeta::new(buy_str, "button")),
                            ..ButtonConfig::new(buy_str, "Kup")
                        },
                    ) {
                        actions_out.push(ShopUiAction::OpenBuyModal(item.id.clone()));
                    }
                });

                for bullet in &item.description_bullets {
                    ui_text(clay, bullet.as_str(), FONT_SANS, t.font_xs, t.text_secondary);
                }

                if !item.actions.is_empty() {
                    ui_col(clay, t.space_xs, |clay| {
                        for (a_idx, act) in item.actions.iter().enumerate() {
                            let mut act_box = Declaration::new();
                            act_box
                                .id(clay.id_index(
                                    "shop-act",
                                    (item.slot_idx as u32 + 1) * 16 + a_idx as u32 + 1,
                                ))
                                .layout()
                                .width(grow!())
                                .padding(Padding::all(t.space_sm))
                                .child_gap(t.space_2xs)
                                .direction(LayoutDirection::TopToBottom)
                                .end()
                                .border()
                                .color(t.border_subtle)
                                .all_directions(t.border_thin)
                                .end()
                                .background_color(t.bg_panel);

                            clay.with(&act_box, |clay| {
                                ui_row_center(clay, t.space_sm, |clay| {
                                    ui_grow(clay, |clay| {
                                        ui_text_nowrap(
                                            clay,
                                            act.name.as_str(),
                                            FONT_SANS_BOLD,
                                            t.font_xs,
                                            t.palette(Tone::Amber).text_bright,
                                        );
                                    });
                                    render_tag_pill(clay, ctx, act.cost_badge.as_str(), Tone::Emerald);
                                    render_tag_pill(clay, ctx, act.card_val.as_str(), Tone::Primary);
                                });
                                ui_row(clay, t.space_xs, |clay| {
                                    if !act.range.is_empty() {
                                        render_tag_pill(clay, ctx, act.range.as_str(), Tone::Purple);
                                    }
                                    if !act.hit.is_empty() {
                                        render_tag_pill(clay, ctx, act.hit.as_str(), Tone::Amber);
                                    }
                                    if !act.dmg.is_empty() {
                                        render_tag_pill(clay, ctx, act.dmg.as_str(), Tone::Rose);
                                    }
                                    if !act.targets.is_empty() {
                                        render_tag_pill(clay, ctx, act.targets.as_str(), Tone::Sky);
                                    }
                                    if !act.turn.is_empty() {
                                        render_tag_pill(clay, ctx, act.turn.as_str(), Tone::Teal);
                                    }
                                });
                                if !act.desc.is_empty() {
                                    ui_text(
                                        clay,
                                        act.desc.as_str(),
                                        FONT_SANS,
                                        t.font_2xs,
                                        t.text_secondary,
                                    );
                                }
                            });
                        }
                    });
                }
            });
        }
    });
}

/// Renders the Shop Payment Modal when open (in the overlay pass).
pub fn render_shop_payment_modal<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render ShopScreenState,
    strings: &'render ShopScreenStrings,
    actions_out: &mut Vec<ShopUiAction>,
) {
    let pm = &ui.payment_modal;
    if !pm.open {
        return;
    }
    let t = ctx.theme;

    let mut body_actions = Vec::new();
    let mut footer_actions = Vec::new();
    let dismissed = ui_modal(
        clay,
        ctx,
        &ModalConfig {
            id: "shop-pay-modal",
            title: "Płatność w Sklepie",
            subtitle: Some(pm.item_name.as_str()),
            size: ModalSize::Md,
            tone: Tone::Emerald,
            backdrop_meta: Some(ElementMeta::new("shop-pay-backdrop", "presentation")),
            dialog_meta: Some(ElementMeta::new("shop-pay-dialog", "dialog")),
            close_meta: Some(ElementMeta::new("shop-pay-close", "button")),
        },
        |clay, ctx| {
            ui_row_center(clay, t.space_sm, |clay| {
                ui_text_nowrap(clay, "Sugerowana cena:", FONT_SANS, t.font_xs, t.text_muted);
                render_tag_pill(clay, ctx, pm.suggested_price_label.as_str(), Tone::Amber);
            });

            // Quantity stepper
            ui_row_center(clay, t.space_md, |clay| {
                ui_grow(clay, |clay| {
                    ui_text_nowrap(clay, "Ilość sztuk", FONT_SANS_BOLD, t.font_sm, t.text_primary);
                });
                let qty_act = ui_stepper(
                    clay,
                    ctx,
                    &StepperConfig {
                        id: "shop-pay-qty",
                        value_text: strings.pay_qty_text.as_str(),
                        editable: false,
                        can_decrement: pm.quantity > 1,
                        can_increment: pm.quantity < 999,
                        disabled: false,
                        size: StepperSize::Sm,
                        tone: Tone::Primary,
                        dec_meta: Some(ElementMeta::new("shop-pay-qty-dec", "button")),
                        val_meta: Some(ElementMeta::new("shop-pay-qty-val", "status")),
                        inc_meta: Some(ElementMeta::new("shop-pay-qty-inc", "button")),
                    },
                );
                match qty_act {
                    StepperAction::Decrement => body_actions.push(ShopUiAction::PaymentQtyDelta(-1)),
                    StepperAction::Increment => body_actions.push(ShopUiAction::PaymentQtyDelta(1)),
                    StepperAction::None | StepperAction::FocusInput => {}
                }
            });

            // Optional pocketed clothing toggle (+20% price, +5 quick / +5 backpack in armor)
            if pm.supports_pockets
                && ui_checkbox(
                    clay,
                    ctx,
                    &CheckboxConfig {
                        id: "shop-pay-pockets",
                        label: "Z kieszeniami (+20% ceny · +5 Podręczne / +5 Plecak w zbroi)",
                        checked: pm.with_pockets,
                        disabled: false,
                        tone: Tone::Teal,
                        meta: Some(ElementMeta::new("shop-pay-pockets", "checkbox")),
                    },
                )
            {
                body_actions.push(ShopUiAction::PaymentTogglePockets);
            }

            // Unified Repair Kit budget X (ADR-007)
            if pm.is_repair_kit {
                ui_col(clay, t.space_xs, |clay| {
                    ui_row_center(clay, t.space_sm, |clay| {
                        ui_grow(clay, |clay| {
                            ui_text_nowrap(
                                clay,
                                "Budżet napraw X (Ag)",
                                FONT_SANS_BOLD,
                                t.font_sm,
                                t.palette(Tone::Amber).text,
                            );
                        });
                        if ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Subtle(Tone::Neutral),
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new("shop-pay-budget-dec", "button")),
                                ..ButtonConfig::new("shop-pay-budget-dec", "-10")
                            },
                        ) {
                            body_actions.push(ShopUiAction::PaymentBudgetDelta(-10));
                        }
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                width: fixed!(COIN_INPUT_W),
                                font_id: FONT_MONO,
                                meta: Some(ElementMeta::new(FIELD_PAY_BUDGET, "textbox")),
                                ..TextInputConfig::new(
                                    FIELD_PAY_BUDGET,
                                    pm.repair_budget_input.as_str(),
                                    "100",
                                )
                            },
                        );
                        if ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Subtle(Tone::Neutral),
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new("shop-pay-budget-inc", "button")),
                                ..ButtonConfig::new("shop-pay-budget-inc", "+10")
                            },
                        ) {
                            body_actions.push(ShopUiAction::PaymentBudgetDelta(10));
                        }
                    });
                    ui_text(
                        clay,
                        strings.pay_budget_preview.as_str(),
                        FONT_MONO,
                        t.font_2xs,
                        t.text_secondary,
                    );
                });
            }

            ui_divider(clay, ctx, "shop-pay-div");

            // Exact coin payment fields
            render_payment_coin_row(
                clay,
                ctx,
                "Złoto (Au)",
                strings.pay_wallet_gold.as_str(),
                FIELD_PAY_GOLD,
                pm.gold_input.as_str(),
                Tone::Amber,
            );
            render_payment_coin_row(
                clay,
                ctx,
                "Srebro (Ag)",
                strings.pay_wallet_silver.as_str(),
                FIELD_PAY_SILVER,
                pm.silver_input.as_str(),
                Tone::Sky,
            );
            render_payment_coin_row(
                clay,
                ctx,
                "Brąz (Cu)",
                strings.pay_wallet_copper.as_str(),
                FIELD_PAY_COPPER,
                pm.copper_input.as_str(),
                Tone::Orange,
            );

            if let Some(err) = &strings.pay_error {
                ui_text(
                    clay,
                    err.as_str(),
                    FONT_SANS_BOLD,
                    t.font_xs,
                    t.palette(Tone::Rose).text,
                );
            }
        },
        |clay, ctx| {
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Subtle(Tone::Neutral),
                    size: ButtonSize::Md,
                    meta: Some(ElementMeta::new("shop-pay-cancel", "button")),
                    ..ButtonConfig::new("shop-pay-cancel", "Anuluj")
                },
            ) {
                footer_actions.push(ShopUiAction::CloseBuyModal);
            }
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Solid(Tone::Emerald),
                    size: ButtonSize::Md,
                    disabled: !strings.pay_can_confirm,
                    meta: Some(ElementMeta::new("shop-pay-confirm", "button")),
                    ..ButtonConfig::new("shop-pay-confirm", "Zapłać i Dodaj")
                },
            ) {
                footer_actions.push(ShopUiAction::ConfirmBuy);
            }
        },
    );
    actions_out.extend(body_actions);
    actions_out.extend(footer_actions);

    if dismissed {
        actions_out.push(ShopUiAction::CloseBuyModal);
    }
}

fn render_payment_coin_row<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    label: &'static str,
    balance: &'render str,
    field_id: &'static str,
    value: &'render str,
    tone: Tone,
) {
    let t = ctx.theme;
    let pal = t.palette(tone);
    ui_row_center(clay, t.space_sm, |clay| {
        ui_grow(clay, |clay| {
            ui_col(clay, t.space_3xs, |clay| {
                ui_text_nowrap(clay, label, FONT_SANS_BOLD, t.font_xs, pal.text);
                ui_text_nowrap(clay, balance, FONT_MONO, t.font_2xs, t.text_muted);
            });
        });
        let _ = ui_text_input(
            clay,
            ctx,
            &TextInputConfig {
                width: fixed!(COIN_INPUT_W),
                font_id: FONT_MONO,
                meta: Some(ElementMeta::new(field_id, "textbox")),
                ..TextInputConfig::new(field_id, value, "0")
            },
        );
    });
}
