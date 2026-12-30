use std::collections::BTreeSet;

use clay_layout::{
    ClayLayoutScope, Declaration, fixed, grow,
    elements::{FloatingAttachPointType, FloatingAttachToElement, PointerCaptureMode},
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding},
    math::Vector2,
};
use game_core::{
    ActionCard, ArmorTier, ArmorTierStats, BonusScope, ConsumableSpec, ContainerKind,
    ContainerSpec, GameCommand, GameEngine, InventoryItem, ItemCategory, ItemDraft, ItemLocation,
    Modifier, ModifierOp, Payment, REPAIR_KIT_SPACE_PER_SILVER, StatKey, WagonCommand, WagonState,
};
use ui_kit::{
    context::{ElementMeta, UiContext},
    controls::{
        BudgetSliderConfig, ButtonConfig, ButtonSize, ButtonStyle, CheckboxConfig, ChoiceOption,
        SliderConfig, SliderState, ui_budget_slider, ui_button, ui_checkbox, ui_slider,
    },
    display::{ChipStyle, ProgressBarConfig, ui_chip, ui_progress_bar},
    icons::{IconId, ui_icon},
    inputs::{
        AutoTextAreaConfig, SelectConfig, SelectState, StepperAction, StepperConfig, StepperSize,
        TextInputConfig, ui_auto_text_area, ui_select, ui_stepper, ui_text_input,
    },
    layout::{
        PageContainerConfig, ScrollAreaConfig, ScrollState, SectionHeaderConfig, StripCardConfig,
        ui_col, ui_divider, ui_field_group, ui_field_group_fit, ui_grow, ui_hairline,
        ui_page_container, ui_row, ui_row_center, ui_scroll_area, ui_section_header,
        ui_strip_card_with_overlay, ui_text, ui_text_nowrap,
    },
    overlays::{ModalConfig, ModalSize, ui_modal},
    table::{
        ColumnAlign, DataCell, DataColumn, DataRow, DataTableAction, DataTableConfig,
        FormTableCol, TableDensity, TableStyle, ui_data_table, ui_form_table,
    },
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, ItemTone, Tone},
};

use crate::{
    economy_bar::{EconomyBarStrings, render_economy_bar},
    item_components::{
        FormattedActionCard, FormattedArmorStats, ItemStripHeaderSpec, format_cards_count,
        format_compact_f64, item_category_visual, render_action_card_grid,
        render_armor_stats_table, render_item_strip_header,
    },
};

const SMALL_INPUT_W: f32 = 110.0;
const ITEM_OPTIONS_COL_W: f32 = 140.0;
const ITEM_MODAL_BODY_MAX_H: f32 = 700.0;
const SPLIT_SLIDER_W: f32 = 340.0;
const DESC_ROWS: u16 = 2;
const DRAG_THRESHOLD_PX: f32 = 6.0;
const DRAG_GHOST_Z: i16 = 160;
const DRAG_GHOST_OFFSET_X: f32 = 14.0;
const DRAG_GHOST_OFFSET_Y: f32 = 14.0;
const DROP_EDGE_FRAC: f32 = 0.28;
const DROP_LINE_H: f32 = 3.0;
const DROP_LINE_OFFSET_Y: f32 = 2.0;
const DROP_LINE_Z: i16 = 150;

pub const FIELD_CAT_NAME: &str = "inv-cat-name";
pub const FIELD_CAT_LIMIT: &str = "inv-cat-limit";
pub const FIELD_ITEM_NAME: &str = "inv-item-name";
pub const FIELD_ITEM_DESC: &str = "inv-item-desc";
pub const FIELD_ITEM_SPACE: &str = "inv-item-space";
pub const FIELD_ITEM_QTY: &str = "inv-item-qty";
pub const FIELD_ITEM_CONT_BONUS: &str = "inv-item-cont-bonus";
pub const FIELD_ITEM_REPAIR_SILVER: &str = "inv-item-repair-silver";
pub const FIELD_ARMOR_HP: &str = "ie-armor-hp";
pub const FIELD_ARMOR_RED: &str = "ie-armor-red";
pub const FIELD_ARMOR_DEF_PEN: &str = "ie-armor-def-pen";
pub const FIELD_ARMOR_AP_PEN: &str = "ie-armor-ap-pen";
pub const FIELD_ARMOR_STAM_PEN: &str = "ie-armor-stam-pen";
pub const FIELD_ARMOR_MOVE_PEN: &str = "ie-armor-move-pen";
pub const FIELD_ITEM_MOD_VAL: &str = "inv-item-mod-val";
pub const FIELD_ITEM_MOD_CUSTOM: &str = "inv-item-mod-custom";
pub const FIELD_ACT_NAME: &str = "ie-act-name";
pub const FIELD_ACT_COST: &str = "ie-act-cost";
pub const FIELD_ACT_VAL: &str = "ie-act-val";
pub const FIELD_ACT_HIT: &str = "ie-act-hit";
pub const FIELD_ACT_DMG: &str = "ie-act-dmg";
pub const FIELD_ACT_RANGE: &str = "ie-act-range";
pub const FIELD_ACT_TARGETS: &str = "ie-act-targets";
pub const FIELD_ACT_TURN: &str = "ie-act-turn";
pub const FIELD_ACT_DESC: &str = "ie-act-desc";
pub const FIELD_ITEM_PAY_GOLD: &str = "inv-item-pay-g";
pub const FIELD_ITEM_PAY_SILVER: &str = "inv-item-pay-s";
pub const FIELD_ITEM_PAY_COPPER: &str = "inv-item-pay-c";

const MAX_INV_SLOTS: usize = 64;
const MAX_CUSTOM_CATS: usize = 12;
const MAX_MODAL_MODS: usize = 16;
const MAX_MODAL_ACTIONS: usize = 12;

const ITEM_MOD_RM_IDS: [&str; MAX_MODAL_MODS] = [
    "ie-mod-rm-0", "ie-mod-rm-1", "ie-mod-rm-2", "ie-mod-rm-3", "ie-mod-rm-4", "ie-mod-rm-5",
    "ie-mod-rm-6", "ie-mod-rm-7", "ie-mod-rm-8", "ie-mod-rm-9", "ie-mod-rm-10", "ie-mod-rm-11",
    "ie-mod-rm-12", "ie-mod-rm-13", "ie-mod-rm-14", "ie-mod-rm-15",
];
const ITEM_ACT_EDIT_IDS: [&str; MAX_MODAL_ACTIONS] = [
    "ie-act-edit-0", "ie-act-edit-1", "ie-act-edit-2", "ie-act-edit-3", "ie-act-edit-4",
    "ie-act-edit-5", "ie-act-edit-6", "ie-act-edit-7", "ie-act-edit-8", "ie-act-edit-9",
    "ie-act-edit-10", "ie-act-edit-11",
];
const ITEM_ACT_DEL_IDS: [&str; MAX_MODAL_ACTIONS] = [
    "ie-act-del-0", "ie-act-del-1", "ie-act-del-2", "ie-act-del-3", "ie-act-del-4",
    "ie-act-del-5", "ie-act-del-6", "ie-act-del-7", "ie-act-del-8", "ie-act-del-9",
    "ie-act-del-10", "ie-act-del-11",
];

macro_rules! static_id_table {
    ($name:ident, $prefix:literal, $($n:literal),+) => {
        const $name: [&str; 64] = [$(concat!($prefix, $n)),+];
    };
}

static_id_table!(INV_ITEM_HDR_IDS, "inv-item-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63);
static_id_table!(INV_EQUIP_IDS, "inv-equip-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63);
static_id_table!(INV_WAGON_MV_IDS, "inv-wmv-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63);
static_id_table!(INV_SPLIT_IDS, "inv-split-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63);
static_id_table!(INV_MERGE_IDS, "inv-merge-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63);
static_id_table!(INV_USE_IDS, "inv-use-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63);
static_id_table!(INV_HEAL_IN_IDS, "inv-heal-in-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63);

pub fn parse_heal_input_field(field_id: &str) -> Option<usize> {
    INV_HEAL_IN_IDS.iter().position(|&id| id == field_id)
}
static_id_table!(INV_EDIT_IDS, "inv-edit-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63);
static_id_table!(INV_DEL_IDS, "inv-del-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63);
static_id_table!(INV_ARMOR_TBL_IDS, "inv-atbl-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63);

const CUSTOM_CAT_LIMIT_IDS: [&str; MAX_CUSTOM_CATS] = [
    "inv-cat-lim-0", "inv-cat-lim-1", "inv-cat-lim-2", "inv-cat-lim-3", "inv-cat-lim-4",
    "inv-cat-lim-5", "inv-cat-lim-6", "inv-cat-lim-7", "inv-cat-lim-8", "inv-cat-lim-9",
    "inv-cat-lim-10", "inv-cat-lim-11",
];
const CUSTOM_CAT_RENAME_IDS: [&str; MAX_CUSTOM_CATS] = [
    "inv-cat-ren-0", "inv-cat-ren-1", "inv-cat-ren-2", "inv-cat-ren-3", "inv-cat-ren-4",
    "inv-cat-ren-5", "inv-cat-ren-6", "inv-cat-ren-7", "inv-cat-ren-8", "inv-cat-ren-9",
    "inv-cat-ren-10", "inv-cat-ren-11",
];
const CUSTOM_CAT_DEL_IDS: [&str; MAX_CUSTOM_CATS] = [
    "inv-cat-del-0", "inv-cat-del-1", "inv-cat-del-2", "inv-cat-del-3", "inv-cat-del-4",
    "inv-cat-del-5", "inv-cat-del-6", "inv-cat-del-7", "inv-cat-del-8", "inv-cat-del-9",
    "inv-cat-del-10", "inv-cat-del-11",
];
const CUSTOM_CAT_MERGE_IDS: [&str; MAX_CUSTOM_CATS] = [
    "inv-cat-mrg-0", "inv-cat-mrg-1", "inv-cat-mrg-2", "inv-cat-mrg-3", "inv-cat-mrg-4",
    "inv-cat-mrg-5", "inv-cat-mrg-6", "inv-cat-mrg-7", "inv-cat-mrg-8", "inv-cat-mrg-9",
    "inv-cat-mrg-10", "inv-cat-mrg-11",
];
const CUSTOM_CAT_BAR_IDS: [&str; MAX_CUSTOM_CATS] = [
    "inv-bar-cat-0", "inv-bar-cat-1", "inv-bar-cat-2", "inv-bar-cat-3", "inv-bar-cat-4",
    "inv-bar-cat-5", "inv-bar-cat-6", "inv-bar-cat-7", "inv-bar-cat-8", "inv-bar-cat-9",
    "inv-bar-cat-10", "inv-bar-cat-11",
];
const CUSTOM_CAT_SEC_IDS: [&str; MAX_CUSTOM_CATS] = [
    "inv-sec-cat-0", "inv-sec-cat-1", "inv-sec-cat-2", "inv-sec-cat-3", "inv-sec-cat-4",
    "inv-sec-cat-5", "inv-sec-cat-6", "inv-sec-cat-7", "inv-sec-cat-8", "inv-sec-cat-9",
    "inv-sec-cat-10", "inv-sec-cat-11",
];

const ITEM_CATEGORY_OPTS: [ChoiceOption<'static>; 12] = [
    ChoiceOption { label: "Broń biała", meta: Some(ElementMeta::new("ie-cat-melee", "option")) },
    ChoiceOption { label: "Broń zasięgowa", meta: Some(ElementMeta::new("ie-cat-ranged", "option")) },
    ChoiceOption { label: "Amunicja", meta: Some(ElementMeta::new("ie-cat-ammo", "option")) },
    ChoiceOption { label: "Tarcze", meta: Some(ElementMeta::new("ie-cat-shield", "option")) },
    ChoiceOption { label: "Zbroje", meta: Some(ElementMeta::new("ie-cat-armor", "option")) },
    ChoiceOption { label: "Ubrania", meta: Some(ElementMeta::new("ie-cat-clothing", "option")) },
    ChoiceOption { label: "Pojemniki i Paski", meta: Some(ElementMeta::new("ie-cat-container", "option")) },
    ChoiceOption { label: "Zestaw naprawczy", meta: Some(ElementMeta::new("ie-cat-repair", "option")) },
    ChoiceOption { label: "Medykamenty / Mikstury", meta: Some(ElementMeta::new("ie-cat-cons", "option")) },
    ChoiceOption { label: "Zaopatrzenie", meta: Some(ElementMeta::new("ie-cat-supply", "option")) },
    ChoiceOption { label: "Kamienie magiczne", meta: Some(ElementMeta::new("ie-cat-magic", "option")) },
    ChoiceOption { label: "Inne", meta: Some(ElementMeta::new("ie-cat-misc", "option")) },
];

const ARMOR_TIER_OPTS: [ChoiceOption<'static>; 4] = [
    ChoiceOption { label: "Skórzana (0 red.)", meta: Some(ElementMeta::new("ie-tier-0", "option")) },
    ChoiceOption { label: "Półpłytowa (1 red.)", meta: Some(ElementMeta::new("ie-tier-1", "option")) },
    ChoiceOption { label: "Płytowa (3 red.)", meta: Some(ElementMeta::new("ie-tier-2", "option")) },
    ChoiceOption { label: "Stalowa (5 red.)", meta: Some(ElementMeta::new("ie-tier-3", "option")) },
];

const CONTAINER_KIND_OPTS: [ChoiceOption<'static>; 3] = [
    ChoiceOption { label: "Plecak (+10)", meta: Some(ElementMeta::new("ie-cont-0", "option")) },
    ChoiceOption { label: "Kołczan (+10)", meta: Some(ElementMeta::new("ie-cont-1", "option")) },
    ChoiceOption { label: "Pasek (+5)", meta: Some(ElementMeta::new("ie-cont-2", "option")) },
];

const ITEM_MOD_CORE_COUNT: usize = 4;
const ITEM_MOD_CUSTOM_IDX: usize = ITEM_MOD_STAT_OPTS.len() - 1;

const ITEM_MOD_STAT_OPTS: [ChoiceOption<'static>; 17] = [
    ChoiceOption { label: "Siła (SIŁ)", meta: Some(ElementMeta::new("ie-stat-str", "option")) },
    ChoiceOption { label: "Zwinność (ZWI)", meta: Some(ElementMeta::new("ie-stat-dex", "option")) },
    ChoiceOption { label: "Wiedza (WIE)", meta: Some(ElementMeta::new("ie-stat-wis", "option")) },
    ChoiceOption { label: "Charyzma (CHA)", meta: Some(ElementMeta::new("ie-stat-cha", "option")) },
    ChoiceOption { label: "Max HP", meta: Some(ElementMeta::new("ie-stat-hp", "option")) },
    ChoiceOption { label: "Obrona", meta: Some(ElementMeta::new("ie-stat-def", "option")) },
    ChoiceOption { label: "Punkty Akcji", meta: Some(ElementMeta::new("ie-stat-ap", "option")) },
    ChoiceOption { label: "Wytrwałość", meta: Some(ElementMeta::new("ie-stat-stam", "option")) },
    ChoiceOption { label: "Ruch (ft)", meta: Some(ElementMeta::new("ie-stat-move", "option")) },
    ChoiceOption { label: "Max Mana", meta: Some(ElementMeta::new("ie-stat-mana", "option")) },
    ChoiceOption { label: "Mana na turę", meta: Some(ElementMeta::new("ie-stat-mana-turn", "option")) },
    ChoiceOption { label: "Sloty zbroi", meta: Some(ElementMeta::new("ie-stat-armor", "option")) },
    ChoiceOption { label: "Poj. Plecaka", meta: Some(ElementMeta::new("ie-stat-bp", "option")) },
    ChoiceOption { label: "Poj. Podręcznych", meta: Some(ElementMeta::new("ie-stat-quick", "option")) },
    ChoiceOption { label: "Poj. Kołczanu", meta: Some(ElementMeta::new("ie-stat-quiver", "option")) },
    ChoiceOption { label: "Poj. Paska", meta: Some(ElementMeta::new("ie-stat-belt", "option")) },
    ChoiceOption { label: "Własna statystyka…", meta: Some(ElementMeta::new("ie-stat-custom", "option")) },
];

const ITEM_MOD_OP_OPTS: [ChoiceOption<'static>; 2] = [
    ChoiceOption { label: "+ Dodaj", meta: Some(ElementMeta::new("ie-mod-op-add", "option")) },
    ChoiceOption { label: "× Mnożnik", meta: Some(ElementMeta::new("ie-mod-op-mult", "option")) },
];

const ITEM_MOD_SCOPE_OPTS: [ChoiceOption<'static>; 2] = [
    ChoiceOption { label: "+ Pochodne", meta: Some(ElementMeta::new("ie-mod-scope-deriv", "option")) },
    ChoiceOption { label: "Tylko atrybut", meta: Some(ElementMeta::new("ie-mod-scope-only", "option")) },
];

fn item_mod_stat_from_idx(idx: usize, custom_name: &str) -> Option<StatKey> {
    match idx {
        0 => Some(StatKey::Str),
        1 => Some(StatKey::Dex),
        2 => Some(StatKey::Wis),
        3 => Some(StatKey::Cha),
        4 => Some(StatKey::MaxHp),
        5 => Some(StatKey::Defense),
        6 => Some(StatKey::MaxAp),
        7 => Some(StatKey::MaxStamina),
        8 => Some(StatKey::Movement),
        9 => Some(StatKey::MaxMana),
        10 => Some(StatKey::ManaPerTurn),
        11 => Some(StatKey::MaxArmorSlots),
        12 => Some(StatKey::BackpackSpace),
        13 => Some(StatKey::QuickSpace),
        14 => Some(StatKey::QuiverSpace),
        15 => Some(StatKey::BackSpace),
        _ => {
            let trimmed = custom_name.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(StatKey::Custom(trimmed.to_string()))
            }
        }
    }
}

fn modifier_stat_label(stat: &StatKey) -> &str {
    match stat {
        StatKey::Str => "Siła (SIŁ)",
        StatKey::Dex => "Zwinność (ZWI)",
        StatKey::Wis => "Wiedza (WIE)",
        StatKey::Cha => "Charyzma (CHA)",
        StatKey::MaxHp => "Max HP",
        StatKey::Defense => "Obrona",
        StatKey::MaxAp => "Punkty Akcji",
        StatKey::MaxStamina => "Wytrwałość",
        StatKey::Movement => "Ruch (ft)",
        StatKey::MaxMana => "Max Mana",
        StatKey::ManaPerTurn => "Mana na turę",
        StatKey::MaxArmorSlots => "Sloty zbroi",
        StatKey::BackpackSpace => "Poj. Plecaka",
        StatKey::QuickSpace => "Poj. Podręcznych",
        StatKey::QuiverSpace => "Poj. Kołczanu",
        StatKey::BackSpace => "Poj. Paska",
        StatKey::Custom(name) => name.as_str(),
    }
}

fn modifier_value_label(m: &Modifier) -> String {
    match m.op {
        ModifierOp::Add => {
            let sign = if m.value >= 0.0 { "+" } else { "" };
            format!("{sign}{}", format_compact_f64(m.value))
        }
        ModifierOp::Mult => format!("×{}", format_compact_f64(m.value)),
    }
}

/// How an inventory item's `Użyj` control behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UseItemKind {
    None,
    RepairKit,
    /// Dynamic heal with an inline numeric HP input next to `Użyj` (e.g. `Opatrunek`).
    HealWithInput,
    /// Restores half of max HP automatically (e.g. `Leki`).
    HealHalfMaxHp,
    /// Ordinary consumable / supply (decrements use/quantity and shows confirmation toast).
    GenericConsumable,
}

/// Interactive state for the Repair Kit modal (`Zestaw naprawczy` with slider).
#[derive(Debug, Clone, Default)]
pub struct RepairModalState {
    pub open: bool,
    pub kit_id: u64,
    pub kit_name: String,
    pub kit_silver: u32,
    pub armor_current_hp: i32,
    pub armor_max_hp: i32,
    pub armor_damage_taken: i32,
    pub cost_per_hp: u32,
    pub max_repairable_hp: i32,
    pub repair_hp: i32,
    pub slider: SliderState,
}

impl RepairModalState {
    pub fn open_for(&mut self, item: &InventoryItem, armor: &game_core::ArmorSnapshot) {
        let kit_silver = item.repair_kit_silver.unwrap_or(0);
        let cost_per_hp = (1 + armor.total_reduction).max(1) as u32;
        let max_by_silver = (kit_silver / cost_per_hp) as i32;
        let max_repairable_hp = armor.armor_damage_taken.min(max_by_silver).max(0);
        self.open = true;
        self.kit_id = item.id;
        self.kit_name = item.name.clone();
        self.kit_silver = kit_silver;
        self.armor_current_hp = armor.armor_current_hp;
        self.armor_max_hp = armor.armor_max_hp;
        self.armor_damage_taken = armor.armor_damage_taken;
        self.cost_per_hp = cost_per_hp;
        self.max_repairable_hp = max_repairable_hp;
        self.repair_hp = max_repairable_hp;
        self.slider = SliderState::new(1.0);
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn silver_cost(&self) -> u32 {
        (self.repair_hp.max(0) as u32).saturating_mul(self.cost_per_hp)
    }
}

/// Modal state for splitting a stack or Repair Kit in the same section.
#[derive(Debug, Clone, Default)]
pub struct SplitModalState {
    pub open: bool,
    pub item_id: u64,
    pub is_wagon: bool,
    pub item_name: String,
    pub is_repair_kit: bool,
    pub total_available: u32,
    pub split_amount: u32,
    pub slider: SliderState,
}

impl SplitModalState {
    pub fn open_for(&mut self, item: &InventoryItem) {
        let total = item.splittable_amount();
        if total < 2 {
            return;
        }
        self.open = true;
        self.item_id = item.id;
        self.is_wagon = item.location == ItemLocation::Wagon;
        self.item_name = item.name.clone();
        self.is_repair_kit = item.is_repair_kit();
        self.total_available = total;
        self.split_amount = (total / 2).max(1);
        self.slider = SliderState::default();
    }

    pub fn set_amount(&mut self, amount: u32) {
        if self.total_available >= 2 {
            self.split_amount = amount.clamp(1, self.total_available - 1);
        }
    }

    pub fn close(&mut self) {
        self.open = false;
    }
}

/// Mode for the Category / Space Limit modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryModalMode {
    Create,
    Rename(u64),
    SetLimit(ItemLocation),
}

#[derive(Debug, Clone)]
pub struct CategoryModalState {
    pub open: bool,
    pub mode: CategoryModalMode,
    pub name_input: String,
    pub unlimited: bool,
    pub limit_input: String,
}

impl Default for CategoryModalState {
    fn default() -> Self {
        Self {
            open: false,
            mode: CategoryModalMode::Create,
            name_input: String::new(),
            unlimited: true,
            limit_input: "50".to_string(),
        }
    }
}

impl CategoryModalState {
    pub fn open_create(&mut self) {
        self.open = true;
        self.mode = CategoryModalMode::Create;
        self.name_input.clear();
        self.unlimited = true;
        self.limit_input = "50".to_string();
    }

    pub fn open_rename(&mut self, id: u64, current_name: &str) {
        self.open = true;
        self.mode = CategoryModalMode::Rename(id);
        self.name_input = current_name.to_string();
    }

    pub fn open_limit(&mut self, location: ItemLocation, current_limit: Option<f64>) {
        self.open = true;
        self.mode = CategoryModalMode::SetLimit(location);
        self.unlimited = current_limit.is_none();
        self.limit_input = current_limit
            .map(format_compact_f64)
            .unwrap_or_else(|| "50".to_string());
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn parse_limit(&self) -> Result<Option<f64>, String> {
        if self.unlimited {
            return Ok(None);
        }
        let v = self
            .limit_input
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .map_err(|_| "Wpisz poprawny limit miejsca (liczba ≥ 0).".to_string())?;
        if v < 0.0 || !v.is_finite() {
            return Err("Limit miejsca musi być nieujemny.".to_string());
        }
        Ok(Some(v))
    }

    pub fn build_command(&self) -> Result<GameCommand, String> {
        let parsed_limit = self.parse_limit()?;

        match self.mode {
            CategoryModalMode::Create => Ok(GameCommand::CreateCustomCategory {
                name: self.name_input.clone(),
                max_space: parsed_limit,
            }),
            CategoryModalMode::Rename(id) => Ok(GameCommand::RenameCustomCategory {
                id,
                name: self.name_input.clone(),
            }),
            CategoryModalMode::SetLimit(location) => Ok(GameCommand::SetCategorySpaceLimit {
                location,
                max_space: parsed_limit,
            }),
        }
    }
}

/// `Copy` widget controls for the Item Editor modal so Phase 2 can borrow state immutably.
#[derive(Debug, Clone, Copy, Default)]
pub struct ItemModalControls {
    pub cat_select: SelectState,
    pub tier_select: SelectState,
    pub container_select: SelectState,
    pub mod_stat_select: SelectState,
    pub mod_op_select: SelectState,
    pub mod_scope_select: SelectState,
    pub scroll: ScrollState,
}

impl ItemModalControls {
    pub fn any_dropdown_open(&self) -> bool {
        self.cat_select.open
            || self.tier_select.open
            || self.container_select.open
            || self.mod_stat_select.open
            || self.mod_op_select.open
            || self.mod_scope_select.open
    }

    pub fn close_all_dropdowns(&mut self) {
        self.cat_select.open = false;
        self.tier_select.open = false;
        self.container_select.open = false;
        self.mod_stat_select.open = false;
        self.mod_op_select.open = false;
        self.mod_scope_select.open = false;
    }
}

/// Modal state for creating a new custom item or editing an existing item.
#[derive(Debug, Clone)]
pub struct ItemEditorModalState {
    pub open: bool,
    pub editing_id: Option<u64>,
    pub is_wagon: bool,
    pub wagon_edit_rev: Option<u64>,
    pub name: String,
    pub category_idx: usize,
    pub description: String,
    pub space_input: String,
    pub quantity_input: String,
    pub has_pockets: bool,
    pub armor_tier_idx: usize,
    pub armor_hp_input: String,
    pub armor_red_input: String,
    pub armor_def_pen_input: String,
    pub armor_ap_pen_input: String,
    pub armor_stam_pen_input: String,
    pub armor_move_pen_input: String,
    pub container_kind_idx: usize,
    pub container_bonus_input: String,
    pub repair_silver_input: String,
    pub preserved_consumable: Option<ConsumableSpec>,
    pub preserved_magic_capacity: Option<u32>,
    pub actions: Vec<ActionCard>,
    pub selected_action_idx: Option<usize>,
    pub act_cost_input: String,
    pub act_val_input: String,
    pub modifiers: Vec<Modifier>,
    pub mod_stat_idx: usize,
    pub mod_op_idx: usize,
    pub mod_scope_idx: usize,
    pub mod_custom_name: String,
    pub mod_val_input: String,
    pub will_pay: bool,
    pub pay_gold: String,
    pub pay_silver: String,
    pub pay_copper: String,
    pub controls: ItemModalControls,
}

fn default_container_bonus(kind_idx: usize) -> f64 {
    match kind_idx {
        0 => 10.0,
        1 => 10.0,
        _ => 5.0,
    }
}

impl Default for ItemEditorModalState {
    fn default() -> Self {
        let mut s = Self {
            open: false,
            editing_id: None,
            is_wagon: false,
            wagon_edit_rev: None,
            name: String::new(),
            category_idx: 11, // Misc
            description: String::new(),
            space_input: "1".to_string(),
            quantity_input: "1".to_string(),
            has_pockets: false,
            armor_tier_idx: 0,
            armor_hp_input: String::new(),
            armor_red_input: String::new(),
            armor_def_pen_input: String::new(),
            armor_ap_pen_input: String::new(),
            armor_stam_pen_input: String::new(),
            armor_move_pen_input: String::new(),
            container_kind_idx: 0,
            container_bonus_input: "10".to_string(),
            repair_silver_input: "50".to_string(),
            preserved_consumable: None,
            preserved_magic_capacity: None,
            actions: Vec::new(),
            selected_action_idx: None,
            act_cost_input: "1".to_string(),
            act_val_input: "1".to_string(),
            modifiers: Vec::new(),
            mod_stat_idx: 0,
            mod_op_idx: 0,
            mod_scope_idx: 0,
            mod_custom_name: String::new(),
            mod_val_input: "1".to_string(),
            will_pay: false,
            pay_gold: "0".to_string(),
            pay_silver: "0".to_string(),
            pay_copper: "0".to_string(),
            controls: ItemModalControls::default(),
        };
        s.apply_armor_tier_preset(0);
        s
    }
}

impl ItemEditorModalState {
    pub fn open_new(&mut self) {
        *self = Self {
            open: true,
            is_wagon: false,
            ..Self::default()
        };
    }

    pub fn set_armor_stats_inputs(&mut self, stats: ArmorTierStats) {
        self.armor_hp_input = stats.hp_per_fragment.to_string();
        self.armor_red_input = stats.reduction_per_fragment.to_string();
        self.armor_def_pen_input = format_compact_f64(stats.defense_penalty);
        self.armor_ap_pen_input = format_compact_f64(stats.ap_penalty);
        self.armor_stam_pen_input = format_compact_f64(stats.stamina_penalty);
        self.armor_move_pen_input = format_compact_f64(stats.movement_penalty);
    }

    pub fn apply_armor_tier_preset(&mut self, tier_idx: usize) {
        let clamped = tier_idx.min(ArmorTier::ALL.len().saturating_sub(1));
        self.armor_tier_idx = clamped;
        let tier = ArmorTier::ALL[clamped];
        self.set_armor_stats_inputs(tier.stats());
    }

    pub fn apply_container_kind_preset(&mut self, kind_idx: usize) {
        self.container_kind_idx = kind_idx.min(2);
        self.container_bonus_input = format_compact_f64(default_container_bonus(self.container_kind_idx));
    }

    pub fn select_action(&mut self, idx: Option<usize>) {
        self.selected_action_idx = idx.filter(|&i| i < self.actions.len());
        if let Some(i) = self.selected_action_idx {
            self.act_cost_input = format_compact_f64(self.actions[i].action_cost);
            self.act_val_input = self.actions[i].card_value.to_string();
        }
    }

    pub fn add_action(&mut self) {
        if self.actions.len() >= MAX_MODAL_ACTIONS {
            return;
        }
        let next_idx = self.actions.len();
        self.actions.push(ActionCard {
            card_value: 1,
            action_name: "Nowa akcja".to_string(),
            action_cost: 1.0,
            range: "Wręcz".to_string(),
            hit_roll: "d20".to_string(),
            damage_roll: "d6".to_string(),
            targets: "1".to_string(),
            turn_execution: "Gracza".to_string(),
            description: String::new(),
        });
        self.select_action(Some(next_idx));
    }

    pub fn remove_action(&mut self, idx: usize) {
        if idx >= self.actions.len() {
            return;
        }
        self.actions.remove(idx);
        let next_sel = if self.actions.is_empty() {
            None
        } else {
            match self.selected_action_idx {
                Some(sel) if sel == idx => Some(idx.min(self.actions.len() - 1)),
                Some(sel) if sel > idx => Some(sel - 1),
                other => other,
            }
        };
        self.select_action(next_sel);
    }

    pub fn open_edit(&mut self, item: &InventoryItem, wagon_rev: Option<u64>) {
        let cat_idx = ItemCategory::ALL
            .iter()
            .position(|c| *c == item.category)
            .unwrap_or(11);
        let tier_idx = item
            .armor_tier
            .and_then(|t| ArmorTier::ALL.iter().position(|x| *x == t))
            .unwrap_or(0);
        let (cont_idx, cont_bonus) = match item.container {
            Some(c) => {
                let idx = match c.kind {
                    ContainerKind::Backpack => 0,
                    ContainerKind::Quiver => 1,
                    ContainerKind::Belt => 2,
                };
                (idx, c.bonus_space)
            }
            None => (0, default_container_bonus(0)),
        };
        let mut next = Self {
            open: true,
            editing_id: Some(item.id),
            is_wagon: item.location == ItemLocation::Wagon,
            wagon_edit_rev: if item.location == ItemLocation::Wagon {
                wagon_rev
            } else {
                None
            },
            name: item.name.clone(),
            category_idx: cat_idx,
            description: item.description.clone(),
            space_input: format_compact_f64(item.space_taken),
            quantity_input: item.quantity.to_string(),
            has_pockets: item.has_pockets,
            armor_tier_idx: tier_idx,
            container_kind_idx: cont_idx,
            container_bonus_input: format_compact_f64(cont_bonus),
            repair_silver_input: item.repair_kit_silver.unwrap_or(50).to_string(),
            preserved_consumable: item.consumable,
            preserved_magic_capacity: item.magic_capacity,
            actions: item.actions.clone(),
            selected_action_idx: None,
            modifiers: item.modifiers.clone(),
            ..Self::default()
        };
        if let Some(stats) = item.effective_armor_stats() {
            next.set_armor_stats_inputs(stats);
        } else {
            next.apply_armor_tier_preset(tier_idx);
        }
        if !next.actions.is_empty() {
            next.select_action(Some(0));
        }
        *self = next;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.controls.close_all_dropdowns();
    }

    pub fn selected_category(&self) -> ItemCategory {
        ItemCategory::ALL
            .get(self.category_idx)
            .copied()
            .unwrap_or(ItemCategory::Misc)
    }

    pub fn try_add_modifier(&mut self) -> Result<(), String> {
        if self.modifiers.len() >= MAX_MODAL_MODS {
            return Err("Osiągnięto maksymalną liczbę modyfikatorów.".to_string());
        }
        let val = self
            .mod_val_input
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .map_err(|_| "Wpisz poprawną wartość modyfikatora.".to_string())?;
        let op = if self.mod_op_idx == 1 {
            ModifierOp::Mult
        } else {
            ModifierOp::Add
        };
        if !val.is_finite() || (op == ModifierOp::Add && val == 0.0) {
            return Err("Wartość modyfikatora nie może wynosić 0.".to_string());
        }
        let Some(stat) = item_mod_stat_from_idx(self.mod_stat_idx, &self.mod_custom_name) else {
            return Err("Wpisz nazwę własnej statystyki.".to_string());
        };
        let scope = if self.mod_stat_idx < ITEM_MOD_CORE_COUNT && self.mod_scope_idx == 1 {
            BonusScope::AttributeOnly
        } else {
            BonusScope::WithDerivatives
        };
        let source = if self.name.trim().is_empty() {
            "Przedmiot".to_string()
        } else {
            self.name.trim().to_string()
        };
        self.modifiers.push(Modifier {
            source,
            stat,
            value: val,
            op,
            scope,
        });
        Ok(())
    }

    fn parse_armor_override(&self, tier: ArmorTier) -> ArmorTierStats {
        let base = tier.stats();
        let parse_i32 = |raw: &str, fallback: i32| {
            raw.trim().parse::<i32>().unwrap_or(fallback).max(0)
        };
        let parse_f64 = |raw: &str, fallback: f64| {
            raw.trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .unwrap_or(fallback)
                .max(0.0)
        };
        ArmorTierStats {
            hp_per_fragment: parse_i32(&self.armor_hp_input, base.hp_per_fragment),
            reduction_per_fragment: parse_i32(&self.armor_red_input, base.reduction_per_fragment),
            defense_penalty: parse_f64(&self.armor_def_pen_input, base.defense_penalty),
            ap_penalty: parse_f64(&self.armor_ap_pen_input, base.ap_penalty),
            stamina_penalty: parse_f64(&self.armor_stam_pen_input, base.stamina_penalty),
            movement_penalty: parse_f64(&self.armor_move_pen_input, base.movement_penalty),
        }
    }

    pub fn build_draft(&self) -> Result<ItemDraft, String> {
        let cat = self.selected_category();
        let space_taken = self
            .space_input
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .unwrap_or(0.0);
        let quantity = self.quantity_input.trim().parse::<u32>().unwrap_or(1).max(1);
        let armor_tier = if cat == ItemCategory::Armor {
            ArmorTier::ALL.get(self.armor_tier_idx).copied()
        } else {
            None
        };
        let armor_override = armor_tier.map(|tier| Box::new(self.parse_armor_override(tier)));
        let container = if cat == ItemCategory::Container {
            let kind = match self.container_kind_idx {
                0 => ContainerKind::Backpack,
                1 => ContainerKind::Quiver,
                _ => ContainerKind::Belt,
            };
            let bonus_space = self
                .container_bonus_input
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && *v >= 0.0)
                .unwrap_or_else(|| default_container_bonus(self.container_kind_idx));
            Some(ContainerSpec { kind, bonus_space })
        } else {
            None
        };
        let repair_kit_silver = if cat == ItemCategory::RepairKit {
            let s = self
                .repair_silver_input
                .trim()
                .parse::<u32>()
                .map_err(|_| "Wpisz poprawny budżet napraw (≥ 1 Ag).".to_string())?;
            Some(s)
        } else {
            None
        };

        Ok(ItemDraft {
            name: self.name.clone(),
            category: cat,
            description: self.description.clone(),
            space_taken,
            quantity,
            modifiers: self.modifiers.clone(),
            actions: if cat.has_combat_actions() {
                self.actions.clone()
            } else {
                Vec::new()
            },
            armor_tier,
            armor_override,
            has_pockets: cat == ItemCategory::Clothing && self.has_pockets,
            container,
            consumable: if cat == ItemCategory::Consumable {
                self.preserved_consumable
            } else {
                None
            },
            repair_kit_silver,
            magic_capacity: if cat == ItemCategory::MagicStone {
                self.preserved_magic_capacity
            } else {
                None
            },
        })
    }

    pub fn build_command(&self) -> Result<GameCommand, String> {
        let draft = self.build_draft()?;
        match self.editing_id {
            Some(id) => Ok(GameCommand::UpdateItem { id, draft }),
            None => {
                let payment = if self.will_pay {
                    let g = self.pay_gold.trim().parse::<u32>().unwrap_or(0);
                    let s = self.pay_silver.trim().parse::<u32>().unwrap_or(0);
                    let c = self.pay_copper.trim().parse::<u32>().unwrap_or(0);
                    Payment::new(g, s, c)
                } else {
                    Payment::ZERO
                };
                Ok(GameCommand::AddCustomItem {
                    draft,
                    location: ItemLocation::Backpack,
                    payment,
                })
            }
        }
    }

    pub fn build_wagon_command(&self) -> Result<WagonCommand, String> {
        let draft = self.build_draft()?;
        match self.editing_id {
            Some(id) => Ok(WagonCommand::UpdateItem { id, draft }),
            None => Ok(WagonCommand::AddCustomItem { draft }),
        }
    }
}

/// Drop zone relative to a hovered item card during drag-and-drop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemDropZone {
    /// Top edge / gap above the card: insert directly before this item.
    Before,
    /// Middle of the card: swap places (and sections if different).
    Swap,
    /// Bottom edge / gap below the card: insert directly after this item.
    After,
}

/// Active pointer drag state for moving items between sections or swapping two items.
#[derive(Debug, Clone, PartialEq)]
pub struct InventoryDragState {
    pub item_id: u64,
    pub from_location: ItemLocation,
    pub is_wearable: bool,
    pub start_x: f32,
    pub start_y: f32,
    pub active: bool,
}

/// UI-only state for the `Przedmioty` (Inventory & Equipment) screen.
#[derive(Debug, Clone, Default)]
pub struct InventoryScreenState {
    pub expanded_item_ids: BTreeSet<u64>,
    pub expanded_wagon_ids: BTreeSet<u64>,
    pub heal_drafts: std::collections::BTreeMap<u64, String>,
    pub drag: Option<InventoryDragState>,
    pub split_modal: SplitModalState,
    pub repair_modal: RepairModalState,
    pub cat_modal: CategoryModalState,
    pub item_modal: ItemEditorModalState,
    pub actions: Vec<InventoryUiAction>,
}

impl InventoryScreenState {
    pub fn any_modal_open(&self) -> bool {
        self.split_modal.open
            || self.repair_modal.open
            || self.cat_modal.open
            || self.item_modal.open
    }

    pub fn handle_text_input(&mut self, field_id: &str, text: &str) -> bool {
        match field_id {
            FIELD_CAT_NAME => self.cat_modal.name_input = text.to_string(),
            FIELD_CAT_LIMIT => self.cat_modal.limit_input = text.to_string(),
            FIELD_ITEM_NAME => self.item_modal.name = text.to_string(),
            FIELD_ITEM_DESC => self.item_modal.description = text.to_string(),
            FIELD_ITEM_SPACE => self.item_modal.space_input = text.to_string(),
            FIELD_ITEM_QTY => self.item_modal.quantity_input = text.to_string(),
            FIELD_ITEM_CONT_BONUS => self.item_modal.container_bonus_input = text.to_string(),
            FIELD_ITEM_REPAIR_SILVER => self.item_modal.repair_silver_input = text.to_string(),
            FIELD_ARMOR_HP => self.item_modal.armor_hp_input = text.to_string(),
            FIELD_ARMOR_RED => self.item_modal.armor_red_input = text.to_string(),
            FIELD_ARMOR_DEF_PEN => self.item_modal.armor_def_pen_input = text.to_string(),
            FIELD_ARMOR_AP_PEN => self.item_modal.armor_ap_pen_input = text.to_string(),
            FIELD_ARMOR_STAM_PEN => self.item_modal.armor_stam_pen_input = text.to_string(),
            FIELD_ARMOR_MOVE_PEN => self.item_modal.armor_move_pen_input = text.to_string(),
            FIELD_ITEM_MOD_VAL => self.item_modal.mod_val_input = text.to_string(),
            FIELD_ITEM_MOD_CUSTOM => self.item_modal.mod_custom_name = text.to_string(),
            FIELD_ITEM_PAY_GOLD => self.item_modal.pay_gold = text.to_string(),
            FIELD_ITEM_PAY_SILVER => self.item_modal.pay_silver = text.to_string(),
            FIELD_ITEM_PAY_COPPER => self.item_modal.pay_copper = text.to_string(),
            FIELD_ACT_NAME
            | FIELD_ACT_COST
            | FIELD_ACT_VAL
            | FIELD_ACT_HIT
            | FIELD_ACT_DMG
            | FIELD_ACT_RANGE
            | FIELD_ACT_TARGETS
            | FIELD_ACT_TURN
            | FIELD_ACT_DESC => {
                if let Some(sel) = self.item_modal.selected_action_idx
                    && let Some(act) = self.item_modal.actions.get_mut(sel)
                {
                    match field_id {
                        FIELD_ACT_NAME => act.action_name = text.to_string(),
                        FIELD_ACT_COST => {
                            self.item_modal.act_cost_input = text.to_string();
                            if let Ok(v) = text.trim().replace(',', ".").parse::<f64>()
                                && v.is_finite()
                                && v >= 0.0
                            {
                                act.action_cost = v;
                            }
                        }
                        FIELD_ACT_VAL => {
                            self.item_modal.act_val_input = text.to_string();
                            if let Ok(v) = text.trim().parse::<i32>() {
                                act.card_value = v;
                            }
                        }
                        FIELD_ACT_HIT => act.hit_roll = text.to_string(),
                        FIELD_ACT_DMG => act.damage_roll = text.to_string(),
                        FIELD_ACT_RANGE => act.range = text.to_string(),
                        FIELD_ACT_TARGETS => act.targets = text.to_string(),
                        FIELD_ACT_TURN => act.turn_execution = text.to_string(),
                        FIELD_ACT_DESC => act.description = text.to_string(),
                        _ => {}
                    }
                }
            }
            _ => return false,
        }
        true
    }
}

/// Actions emitted by `Przedmioty` and applied in Phase 3.
#[derive(Debug, Clone)]
pub enum InventoryUiAction {
    Command(GameCommand),
    WagonCommand(WagonCommand),
    DepositToWagon(u64),
    WithdrawFromWagon {
        id: u64,
        destination: ItemLocation,
    },
    ToggleExpand {
        id: u64,
        is_wagon: bool,
    },
    StartDrag {
        item_id: u64,
        from_location: ItemLocation,
        is_wearable: bool,
        start_x: f32,
        start_y: f32,
    },
    ActivateDrag,
    FinishClick {
        id: u64,
        is_wagon: bool,
    },
    FinishDrop {
        dragged_id: u64,
        from_location: ItemLocation,
        target_item: Option<(u64, ItemLocation, ItemDropZone)>,
        target_section: Option<ItemLocation>,
    },
    CancelDrag,
    OpenSplitModal {
        id: u64,
        is_wagon: bool,
    },
    CloseSplitModal,
    SetSplitAmount(u32),
    ConfirmSplit,
    UseConsumable {
        id: u64,
        is_wagon: bool,
        kind: UseItemKind,
    },
    OpenRepairModal(u64),
    CloseRepairModal,
    SetRepairHp(i32),
    ConfirmRepairModal,
    OpenCreateCategoryModal,
    OpenRenameCategoryModal(u64),
    OpenLimitModal(ItemLocation),
    CloseCategoryModal,
    ToggleCategoryUnlimited,
    ConfirmCategoryModal,
    OpenNewItemModal,
    OpenEditItemModal {
        id: u64,
        is_wagon: bool,
    },
    CloseItemModal,
    SetItemCategory(usize),
    SetItemArmorTier(usize),
    ResetItemArmorPreset,
    SetItemContainerKind(usize),
    SetItemModStat(usize),
    SetItemModOp(usize),
    SetItemModScope(usize),
    ToggleItemPockets,
    ToggleItemWillPay,
    AddItemDraftModifier,
    RemoveItemDraftModifier(usize),
    AddItemDraftAction,
    SelectItemDraftAction(usize),
    RemoveItemDraftAction(usize),
    ConfirmItemModal,
}

struct FormattedInvCard {
    slot_idx: usize,
    id: u64,
    name: String,
    qty_badge: String,
    icon: IconId,
    item_tone: ItemTone,
    cards_count_label: String,
    space_label: String,
    description_bullets: Vec<String>,
    armor_stats: Option<FormattedArmorStats>,
    modifier_chips: Vec<String>,
    actions: Vec<FormattedActionCard>,
    location: ItemLocation,
    is_wearable: bool,
    is_worn: bool,
    can_split: bool,
    merge_target_peer: Option<u64>,
    use_kind: UseItemKind,
    heal_draft: String,
}

struct FormattedSection {
    title: String,
    location: ItemLocation,
    tone: Tone,
    space_label: String,
    ratio: f32,
    over_capacity: bool,
    has_limit: bool,
    has_duplicates: bool,
    custom_slot_idx: Option<usize>,
    items: Vec<FormattedInvCard>,
}

struct FormattedDraftMod {
    stat_label: String,
    value_label: String,
    scope_label: &'static str,
    tone: Tone,
}

/// Pre-formatted strings rebuilt in Phase 1 so Phase 2 borrows immutably (`ADR-005`).
#[derive(Default)]
pub struct InventoryScreenStrings {
    pub economy: EconomyBarStrings,
    pub heal_input_map: Vec<Option<u64>>,
    worn_items: Vec<FormattedInvCard>,
    sections: Vec<FormattedSection>,
    split_keep_label: String,
    split_new_label: String,
    split_amount_text: String,
    repair_subtitle: String,
    repair_hero_hp: String,
    repair_spend_label: String,
    repair_spend_short: String,
    repair_keep_label: String,
    repair_keep_short: String,
    repair_amount_text: String,
    repair_too_low_msg: String,
    item_draft_mods: Vec<FormattedDraftMod>,
    item_draft_actions: Vec<String>,
    drag_ghost_label: String,
}

fn classify_use_kind(item: &InventoryItem) -> UseItemKind {
    if item.is_repair_kit() {
        return UseItemKind::RepairKit;
    }
    let Some(spec) = item.consumable else {
        return UseItemKind::None;
    };
    match spec.effect {
        game_core::ConsumableEffect::DynamicHeal => {
            if item.template_id.as_deref() == Some("cons-leki") {
                UseItemKind::HealHalfMaxHp
            } else {
                UseItemKind::HealWithInput
            }
        }
        game_core::ConsumableEffect::FixedHeal { .. }
        | game_core::ConsumableEffect::GenericUse => UseItemKind::GenericConsumable,
    }
}

fn build_card(
    item: &InventoryItem,
    merge_target_peer: Option<u64>,
    slot_idx: usize,
    ui: &InventoryScreenState,
) -> FormattedInvCard {
    let qty_badge = if let Some(silver) = item.repair_kit_silver {
        format!("{silver} Ag")
    } else if item.quantity > 1 {
        format!("×{}", item.quantity)
    } else {
        String::new()
    };
    let space_label = if item.location == ItemLocation::Worn {
        if item.armor_tier.is_some() {
            "1 slot".to_string()
        } else {
            "—".to_string()
        }
    } else {
        format_compact_f64(item.total_space())
    };
    let armor_stats = item.armor_tier.and_then(|tier| {
        item.effective_armor_stats()
            .map(|s| FormattedArmorStats::from_tier_and_stats(tier, s))
    });
    let description_bullets = item
        .description
        .split("||")
        .map(|s| s.trim().to_string())
        .filter(|s| {
            !s.is_empty() && !(armor_stats.is_some() && s.starts_with("1 slot zbroi"))
        })
        .collect();
    let modifier_chips = item
        .modifiers
        .iter()
        .map(|m| {
            let sign = if m.value >= 0.0 { "+" } else { "" };
            format!("{:?}: {sign}{}", m.stat, format_compact_f64(m.value))
        })
        .collect();
    let (icon, item_tone) = item_category_visual(item.category, item.space_taken);
    let actions: Vec<FormattedActionCard> = item
        .actions
        .iter()
        .map(FormattedActionCard::from_action)
        .collect();
    let cards_count_label = format_cards_count(actions.len());

    FormattedInvCard {
        slot_idx,
        id: item.id,
        name: item.name.clone(),
        qty_badge,
        icon,
        item_tone,
        cards_count_label,
        space_label,
        description_bullets,
        armor_stats,
        modifier_chips,
        actions,
        location: item.location,
        is_wearable: item.is_wearable(),
        is_worn: item.location == ItemLocation::Worn,
        can_split: item.can_split(),
        merge_target_peer,
        use_kind: classify_use_kind(item),
        heal_draft: ui.heal_drafts.get(&item.id).cloned().unwrap_or_default(),
    }
}

impl InventoryScreenStrings {
    pub fn rebuild(&mut self, engine: &GameEngine, wagon: &WagonState, ui: &InventoryScreenState) {
        self.economy.rebuild(engine);
        let spaces = engine.inventory_spaces();
        self.heal_input_map.clear();

        let mut next_slot = 0usize;
        let heal_map = &mut self.heal_input_map;
        let mut collect_loc = |loc: ItemLocation| -> Vec<FormattedInvCard> {
            let mut out = Vec::new();
            for item in engine.inventory.iter().filter(|i| i.location == loc) {
                if next_slot >= MAX_INV_SLOTS {
                    break;
                }
                let peer = engine.mergeable_peer_ids(item.id).first().copied();
                heal_map.push(Some(item.id));
                out.push(build_card(item, peer, next_slot, ui));
                next_slot += 1;
            }
            out
        };

        self.worn_items = collect_loc(ItemLocation::Worn);

        self.sections.clear();
        let make_section = |title: String,
                            loc: ItemLocation,
                            tone: Tone,
                            used: f64,
                            max: Option<f64>,
                            has_duplicates: bool,
                            custom_slot_idx: Option<usize>,
                            items: Vec<FormattedInvCard>|
         -> FormattedSection {
            let (space_label, ratio, over) = match max {
                Some(m) => {
                    let r = if m > 0.0 {
                        (used / m).clamp(0.0, 1.0) as f32
                    } else if used > 0.0 {
                        1.0
                    } else {
                        0.0
                    };
                    (
                        format!("{} / {}", format_compact_f64(used), format_compact_f64(m)),
                        r,
                        used > m + 1e-6,
                    )
                }
                None => (format!("{} / ∞", format_compact_f64(used)), 0.0, false),
            };
            FormattedSection {
                title,
                location: loc,
                tone,
                space_label,
                ratio,
                over_capacity: over,
                has_limit: max.is_some(),
                has_duplicates,
                custom_slot_idx,
                items,
            }
        };

        let eq_items = collect_loc(ItemLocation::Equipped);
        self.sections.push(make_section(
            "Miejsce Podręczne".to_string(),
            ItemLocation::Equipped,
            Tone::Emerald,
            spaces.equipped.used,
            spaces.equipped.max,
            engine.section_has_mergeable_duplicates(ItemLocation::Equipped),
            None,
            eq_items,
        ));

        let bp_items = collect_loc(ItemLocation::Backpack);
        self.sections.push(make_section(
            "Plecak".to_string(),
            ItemLocation::Backpack,
            Tone::Amber,
            spaces.backpack.used,
            spaces.backpack.max,
            engine.section_has_mergeable_duplicates(ItemLocation::Backpack),
            None,
            bp_items,
        ));

        let bk_items = collect_loc(ItemLocation::Back);
        self.sections.push(make_section(
            "Plecy".to_string(),
            ItemLocation::Back,
            Tone::Sky,
            spaces.back.used,
            spaces.back.max,
            engine.section_has_mergeable_duplicates(ItemLocation::Back),
            None,
            bk_items,
        ));

        if spaces.quiver.visible {
            let qv_items = collect_loc(ItemLocation::Quiver);
            self.sections.push(make_section(
                "Kołczan".to_string(),
                ItemLocation::Quiver,
                Tone::Rose,
                spaces.quiver.used,
                spaces.quiver.max,
                engine.section_has_mergeable_duplicates(ItemLocation::Quiver),
                None,
                qv_items,
            ));
        }

        let st_items = collect_loc(ItemLocation::Stash);
        self.sections.push(make_section(
            "Schowek".to_string(),
            ItemLocation::Stash,
            Tone::Neutral,
            spaces.stash.used,
            spaces.stash.max,
            engine.section_has_mergeable_duplicates(ItemLocation::Stash),
            None,
            st_items,
        ));

        for (c_idx, cat) in spaces.custom.iter().enumerate().take(MAX_CUSTOM_CATS) {
            let loc = ItemLocation::Custom { id: cat.id };
            let c_items = collect_loc(loc);
            self.sections.push(make_section(
                cat.name.clone(),
                loc,
                Tone::Purple,
                cat.space.used,
                cat.space.max,
                engine.section_has_mergeable_duplicates(loc),
                Some(c_idx),
                c_items,
            ));
        }

        // Shared Party Wagon ("Wóz") — behaves identically to an inventory section, synced via WS
        let wagon_space = wagon.space_snapshot();
        let mut wagon_cards = Vec::new();
        for item in &wagon.items {
            if next_slot >= MAX_INV_SLOTS {
                break;
            }
            let peer = wagon.first_merge_target(item.id);
            self.heal_input_map.push(None);
            wagon_cards.push(build_card(item, peer, next_slot, ui));
            next_slot += 1;
        }
        self.sections.push(make_section(
            "Wóz".to_string(),
            ItemLocation::Wagon,
            Tone::Amber,
            wagon_space.used,
            wagon_space.max,
            false,
            None,
            wagon_cards,
        ));

        // Split modal labels
        let sm = &ui.split_modal;
        let keep = sm.total_available.saturating_sub(sm.split_amount);
        self.split_amount_text = sm.split_amount.to_string();
        if sm.is_repair_kit {
            self.split_keep_label = format!(
                "Zostaje: {} Ag ({:.2} masy)",
                keep,
                f64::from(keep) * REPAIR_KIT_SPACE_PER_SILVER
            );
            self.split_new_label = format!(
                "Nowy zestaw: {} Ag ({:.2} masy)",
                sm.split_amount,
                f64::from(sm.split_amount) * REPAIR_KIT_SPACE_PER_SILVER
            );
        } else {
            self.split_keep_label = format!("Zostaje: {keep} szt.");
            self.split_new_label = format!("Nowy stos: {} szt.", sm.split_amount);
        }

        // Repair Kit modal labels (concise, zero repeated numbers)
        let rm = &ui.repair_modal;
        let cost = rm.silver_cost();
        let remaining_silver = rm.kit_silver.saturating_sub(cost);
        let after_hp = (rm.armor_current_hp + rm.repair_hp).min(rm.armor_max_hp);
        self.repair_subtitle = format!("Stawka: {} Ag / HP", rm.cost_per_hp);
        self.repair_hero_hp = format!("{} → {after_hp} / {} HP", rm.armor_current_hp, rm.armor_max_hp);
        self.repair_spend_label = format!("Koszt: {cost} Ag");
        self.repair_spend_short = format!("{cost} Ag");
        self.repair_keep_label = format!("Zostanie: {remaining_silver} Ag");
        self.repair_keep_short = format!("{remaining_silver} Ag");
        self.repair_amount_text = format!("+{} HP", rm.repair_hp);
        self.repair_too_low_msg = format!(
            "Za mało srebra w zestawie (wymagane min. {} Ag).",
            rm.cost_per_hp
        );

        self.item_draft_mods = ui
            .item_modal
            .modifiers
            .iter()
            .map(|m| {
                let is_core = matches!(
                    m.stat,
                    StatKey::Str | StatKey::Dex | StatKey::Wis | StatKey::Cha
                );
                let scope_label = if !is_core {
                    "—"
                } else if m.scope == BonusScope::AttributeOnly {
                    "Tylko atrybut"
                } else {
                    "+ Pochodne"
                };
                let tone = match m.op {
                    ModifierOp::Add if m.value < 0.0 => Tone::Rose,
                    ModifierOp::Add => Tone::Emerald,
                    ModifierOp::Mult if m.value < 1.0 => Tone::Rose,
                    ModifierOp::Mult => Tone::Amber,
                };
                FormattedDraftMod {
                    stat_label: modifier_stat_label(&m.stat).to_string(),
                    value_label: modifier_value_label(m),
                    scope_label,
                    tone,
                }
            })
            .collect();

        self.item_draft_actions = ui
            .item_modal
            .actions
            .iter()
            .map(|a| {
                let dmg = if a.damage_roll.trim().is_empty() {
                    "—"
                } else {
                    a.damage_roll.trim()
                };
                format!(
                    "#{} {} · {} PA · {}",
                    a.card_value,
                    a.action_name,
                    format_compact_f64(a.action_cost),
                    dmg
                )
            })
            .collect();

        self.drag_ghost_label = ui
            .drag
            .as_ref()
            .and_then(|d| {
                if d.from_location == ItemLocation::Wagon {
                    wagon.items.iter().find(|i| i.id == d.item_id)
                } else {
                    engine.inventory.iter().find(|i| i.id == d.item_id)
                }
            })
            .map(|item| {
                if let Some(s) = item.repair_kit_silver {
                    format!("⠿ {} ({s} Ag)", item.name)
                } else if item.quantity > 1 {
                    format!("⠿ {} ×{}", item.name, item.quantity)
                } else {
                    format!("⠿ {}", item.name)
                }
            })
            .unwrap_or_default();
    }
}

#[derive(Default)]
struct DragHoverTracker<'render> {
    hovered_item: Option<(u64, ItemLocation, &'render str, ItemDropZone)>,
    hovered_section: Option<(ItemLocation, &'render str)>,
}

fn section_test_id(location: ItemLocation, custom_slot_idx: Option<usize>) -> &'static str {
    match location {
        ItemLocation::Worn => "inv-sec-worn",
        ItemLocation::Equipped => "inv-sec-eq",
        ItemLocation::Backpack => "inv-sec-bp",
        ItemLocation::Back => "inv-sec-bk",
        ItemLocation::Quiver => "inv-sec-qv",
        ItemLocation::Stash => "inv-sec-st",
        ItemLocation::Wagon => "inv-sec-wagon",
        ItemLocation::Custom { .. } => custom_slot_idx
            .filter(|&i| i < MAX_CUSTOM_CATS)
            .map_or("inv-sec-cat-0", |i| CUSTOM_CAT_SEC_IDS[i]),
    }
}

pub fn render_inventory_screen<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    engine: &'render GameEngine,
    ui: &'render InventoryScreenState,
    strings: &'render InventoryScreenStrings,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    let t = ctx.theme;
    let mut tracker = DragHoverTracker::default();
    let page_cfg = PageContainerConfig {
        id: Some("inv-screen-col"),
        ..PageContainerConfig::column(t.space_lg)
    };

    ui_page_container(clay, ctx, &page_cfg, |clay, ctx| {
        let t = ctx.theme;
        let mut eco_cmds = Vec::new();
        render_economy_bar(clay, ctx, engine, &strings.economy, &mut eco_cmds);
        for c in eco_cmds {
            actions_out.push(InventoryUiAction::Command(c));
        }

        // Header action bar
            ui_row_center(clay, t.space_sm, |clay| {
                ui_grow(clay, |clay| {
                    ui_text_nowrap(
                        clay,
                        "EKWIPUNEK",
                        FONT_SANS_BOLD,
                        t.font_md,
                        t.palette(Tone::Sky).text,
                    );
                });
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Subtle(Tone::Purple),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new("inv-add-cat-btn", "button")),
                        ..ButtonConfig::new("inv-add-cat-btn", "+ Nowa kategoria")
                    },
                ) {
                    actions_out.push(InventoryUiAction::OpenCreateCategoryModal);
                }
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Solid(Tone::Amber),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new("inv-add-item-btn", "button")),
                        ..ButtonConfig::new("inv-add-item-btn", "+ Dodaj przedmiot")
                    },
                ) {
                    actions_out.push(InventoryUiAction::OpenNewItemModal);
                }
            });

            // 1. Worn Gear ("Na sobie": Armor + Clothing + Backpack + Quiver + Belt)
            render_worn_section(clay, ctx, ui, strings, &mut tracker, actions_out);

            // 2. Carry, Stash & Custom sections
            for (s_idx, section) in strings.sections.iter().enumerate() {
                render_inventory_section(
                    clay,
                    ctx,
                    s_idx,
                    section,
                    ui,
                    strings,
                    &mut tracker,
                    actions_out,
                );
            }
    });

    // Drag lifecycle + floating cursor ghost pill
    if let Some(drag) = &ui.drag {
        let dx = ctx.input.mouse_x - drag.start_x;
        let dy = ctx.input.mouse_y - drag.start_y;
        let moved_past_threshold = dx * dx + dy * dy >= DRAG_THRESHOLD_PX * DRAG_THRESHOLD_PX;

        if ctx.input.key_escape {
            actions_out.push(InventoryUiAction::CancelDrag);
        } else if ctx.input.down {
            if !drag.active && moved_past_threshold {
                actions_out.push(InventoryUiAction::ActivateDrag);
            }
            if drag.active && !strings.drag_ghost_label.is_empty() {
                render_drag_ghost(clay, ctx, drag, strings, &tracker);
            }
        } else if drag.active || moved_past_threshold {
            actions_out.push(InventoryUiAction::FinishDrop {
                dragged_id: drag.item_id,
                from_location: drag.from_location,
                target_item: tracker
                    .hovered_item
                    .map(|(id, loc, _, zone)| (id, loc, zone)),
                target_section: tracker.hovered_section.map(|(loc, _)| loc),
            });
        } else {
            actions_out.push(InventoryUiAction::FinishClick {
                id: drag.item_id,
                is_wagon: drag.from_location == ItemLocation::Wagon,
            });
        }
    }
}

fn render_drag_ghost<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    drag: &InventoryDragState,
    strings: &'render InventoryScreenStrings,
    tracker: &DragHoverTracker<'render>,
) {
    let t = ctx.theme;
    let (prefix, hint_text, hint_tone): (&'static str, &'render str, Tone) =
        if let Some((_, _, target_name, zone)) = tracker.hovered_item {
            match zone {
                ItemDropZone::Swap => ("⇄", target_name, Tone::Emerald),
                ItemDropZone::Before => ("↳ Przed:", target_name, Tone::Amber),
                ItemDropZone::After => ("↳ Po:", target_name, Tone::Amber),
            }
        } else if let Some((loc, sec_title)) = tracker.hovered_section {
            if loc == drag.from_location {
                ("", "", Tone::Primary)
            } else if loc == ItemLocation::Worn {
                if drag.is_wearable {
                    ("→", "Załóż na siebie", Tone::Sky)
                } else {
                    ("×", "Nie można założyć", Tone::Rose)
                }
            } else {
                ("→", sec_title, Tone::Amber)
            }
        } else {
            ("", "", Tone::Primary)
        };

    let pal = t.palette(hint_tone);
    let ghost_id = clay.id("inv-drag-ghost");
    ctx.register_meta(ghost_id, Some(ElementMeta::new("inv-drag-ghost", "status")));

    let mut ghost = Declaration::new();
    ghost
        .id(ghost_id)
        .layout()
        .padding(Padding::new(t.space_md, t.space_md, t.space_xs, t.space_xs))
        .child_gap(t.space_xs)
        .child_alignment(Alignment::new(
            LayoutAlignmentX::Left,
            LayoutAlignmentY::Center,
        ))
        .direction(LayoutDirection::LeftToRight)
        .end()
        .corner_radius()
        .all(t.radius_sm)
        .end()
        .border()
        .color(pal.border)
        .all_directions(t.border_thick)
        .end()
        .background_color(t.bg_elevated)
        .floating()
        .attach_to(FloatingAttachToElement::Root)
        .attach_points(
            FloatingAttachPointType::LeftTop,
            FloatingAttachPointType::LeftTop,
        )
        .offset(Vector2::new(
            ctx.input.mouse_x + DRAG_GHOST_OFFSET_X,
            ctx.input.mouse_y + DRAG_GHOST_OFFSET_Y,
        ))
        .z_index(DRAG_GHOST_Z)
        .pointer_capture_mode(PointerCaptureMode::Passthrough)
        .end();

    clay.with(&ghost, |clay| {
        ui_text_nowrap(
            clay,
            strings.drag_ghost_label.as_str(),
            FONT_SANS_BOLD,
            t.font_xs,
            t.text_primary,
        );
        if !hint_text.is_empty() {
            ui_text_nowrap(clay, prefix, FONT_MONO, t.font_xs, pal.text_bright);
            ui_text_nowrap(clay, hint_text, FONT_SANS_BOLD, t.font_xs, pal.text_bright);
        }
    });
}

fn render_worn_section<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render InventoryScreenState,
    strings: &'render InventoryScreenStrings,
    tracker: &mut DragHoverTracker<'render>,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    let t = ctx.theme;
    let worn_id = clay.id("inv-sec-worn-el");
    ctx.register_meta(worn_id, Some(ElementMeta::new("inv-sec-worn", "region")));
    let drag_hover = ui.drag.is_some() && clay.pointer_over(worn_id);
    if drag_hover {
        tracker.hovered_section = Some((ItemLocation::Worn, "Na sobie"));
    }
    let active_drag_target = ui
        .drag
        .as_ref()
        .filter(|d| d.active && d.from_location != ItemLocation::Worn && drag_hover);
    let border_color = match active_drag_target {
        Some(d) if d.is_wearable => t.palette(Tone::Sky).border,
        Some(_) => t.palette(Tone::Rose).border,
        None => t.border_subtle,
    };
    let border_w = if active_drag_target.is_some() {
        t.border_thick
    } else {
        t.border_thin
    };

    let mut card = Declaration::new();
    card.id(worn_id)
        .layout()
        .width(grow!())
        .padding(Padding::all(t.space_md))
        .child_gap(t.space_sm)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(border_color)
        .all_directions(border_w)
        .end()
        .background_color(t.bg_panel);

    clay.with(&card, |clay| {
        ui_section_header(
            clay,
            ctx,
            &SectionHeaderConfig {
                id: "inv-worn-hdr",
                title: "NA SOBIE",
                subtitle: None,
                badge: None,
                tone: Some(Tone::Sky),
            },
        );

        if strings.worn_items.is_empty() {
            ui_text(clay, "Pusto", FONT_SANS, t.font_xs, t.text_muted);
        } else {
            for item_card in &strings.worn_items {
                render_item_card(clay, ctx, item_card, ui, strings, tracker, actions_out);
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn render_inventory_section<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    s_idx: usize,
    section: &'render FormattedSection,
    ui: &'render InventoryScreenState,
    strings: &'render InventoryScreenStrings,
    tracker: &mut DragHoverTracker<'render>,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    let t = ctx.theme;
    let pal = t.palette(section.tone);
    let sec_id = clay.id_index("inv-sec-card", s_idx as u32 + 1);
    let sec_test_id = section_test_id(section.location, section.custom_slot_idx);
    ctx.register_meta(sec_id, Some(ElementMeta::new(sec_test_id, "region")));

    let drag_hover = ui.drag.is_some() && clay.pointer_over(sec_id);
    if drag_hover {
        tracker.hovered_section = Some((section.location, section.title.as_str()));
    }
    let highlight_drop = ui
        .drag
        .as_ref()
        .is_some_and(|d| d.active && d.from_location != section.location && drag_hover);

    let mut card = Declaration::new();
    card.id(sec_id)
        .layout()
        .width(grow!())
        .padding(Padding::all(t.space_md))
        .child_gap(t.space_sm)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .corner_radius()
        .all(t.radius_md)
        .end()
        .border()
        .color(if highlight_drop {
            t.palette(Tone::Amber).border
        } else if section.over_capacity {
            t.palette(Tone::Rose).border
        } else {
            t.border_subtle
        })
        .all_directions(if highlight_drop {
            t.border_thick
        } else {
            t.border_thin
        })
        .end()
        .background_color(t.bg_panel);

    clay.with(&card, |clay| {
        ui_row_center(clay, t.space_sm, |clay| {
            ui_grow(clay, |clay| {
                ui_row_center(clay, t.space_sm, |clay| {
                    ui_text_nowrap(clay, section.title.as_str(), FONT_SANS_BOLD, t.font_sm, pal.text);
                    ui_chip(
                        clay,
                        ctx,
                        section.space_label.as_str(),
                        if section.over_capacity {
                            Tone::Rose
                        } else {
                            section.tone
                        },
                        ChipStyle::Subtle,
                    );
                });
            });

            // Merge all duplicates button (only when compatible duplicates exist; omitted on Wagon)
            if section.has_duplicates && section.location != ItemLocation::Wagon {
                let btn_id = match section.location {
                    ItemLocation::Equipped => "inv-mrg-all-eq",
                    ItemLocation::Backpack => "inv-mrg-all-bp",
                    ItemLocation::Back => "inv-mrg-all-bk",
                    ItemLocation::Quiver => "inv-mrg-all-qv",
                    ItemLocation::Stash => "inv-mrg-all-st",
                    ItemLocation::Custom { .. } => section
                        .custom_slot_idx
                        .map_or("inv-mrg-all-st", |ci| CUSTOM_CAT_MERGE_IDS[ci]),
                    ItemLocation::Worn | ItemLocation::Wagon => "inv-mrg-all-st",
                };
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Subtle(Tone::Emerald),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new(btn_id, "button")),
                        ..ButtonConfig::new(btn_id, "Połącz duplikaty")
                    },
                ) {
                    actions_out.push(InventoryUiAction::Command(
                        GameCommand::MergeAllDuplicates {
                            location: section.location,
                        },
                    ));
                }
            }

            // Shared Wagon space limit button
            if section.location == ItemLocation::Wagon
                && ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Outline(Tone::Amber),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new("inv-wagon-limit-btn", "button")),
                        ..ButtonConfig::new("inv-wagon-limit-btn", "Limit")
                    },
                )
            {
                actions_out.push(InventoryUiAction::OpenLimitModal(ItemLocation::Wagon));
            }

            // Stash limit button
            if section.location == ItemLocation::Stash
                && ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Outline(Tone::Neutral),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new("inv-stash-limit-btn", "button")),
                        ..ButtonConfig::new("inv-stash-limit-btn", "Limit")
                    },
                )
            {
                actions_out.push(InventoryUiAction::OpenLimitModal(ItemLocation::Stash));
            }

            // Custom category controls (Limit, Rename, Delete)
            if let (ItemLocation::Custom { id }, Some(ci)) =
                (section.location, section.custom_slot_idx)
            {
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Outline(Tone::Purple),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new(CUSTOM_CAT_LIMIT_IDS[ci], "button")),
                        ..ButtonConfig::new(CUSTOM_CAT_LIMIT_IDS[ci], "Limit")
                    },
                ) {
                    actions_out.push(InventoryUiAction::OpenLimitModal(section.location));
                }
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Outline(Tone::Neutral),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new(CUSTOM_CAT_RENAME_IDS[ci], "button")),
                        ..ButtonConfig::new(CUSTOM_CAT_RENAME_IDS[ci], "Nazwa")
                    },
                ) {
                    actions_out.push(InventoryUiAction::OpenRenameCategoryModal(id));
                }
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Subtle(Tone::Rose),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new(CUSTOM_CAT_DEL_IDS[ci], "button")),
                        ..ButtonConfig::new(CUSTOM_CAT_DEL_IDS[ci], "Usuń")
                    },
                ) {
                    actions_out.push(InventoryUiAction::Command(
                        GameCommand::DeleteCustomCategory { id },
                    ));
                }
            }
        });

        if section.has_limit {
            ui_progress_bar(
                clay,
                ctx,
                &ProgressBarConfig {
                    id: match section.location {
                        ItemLocation::Equipped => "inv-bar-eq",
                        ItemLocation::Backpack => "inv-bar-bp",
                        ItemLocation::Back => "inv-bar-bk",
                        ItemLocation::Quiver => "inv-bar-qv",
                        ItemLocation::Stash => "inv-bar-st",
                        ItemLocation::Wagon => "inv-bar-wagon",
                        ItemLocation::Custom { .. } => section
                            .custom_slot_idx
                            .map_or("inv-bar-custom", |ci| CUSTOM_CAT_BAR_IDS[ci]),
                        ItemLocation::Worn => "inv-bar-worn",
                    },
                    label: None,
                    value_text: None,
                    ratio: section.ratio,
                    tone: if section.over_capacity {
                        Tone::Rose
                    } else {
                        section.tone
                    },
                    height: t.progress_h_sm,
                    meta: None,
                },
            );
        }

        if section.items.is_empty() {
            ui_text(clay, "Pusto", FONT_SANS, t.font_xs, t.text_muted);
        } else {
            for item_card in &section.items {
                render_item_card(clay, ctx, item_card, ui, strings, tracker, actions_out);
            }
        }
    });
}

fn detect_item_drop_zone<'clay: 'render, 'render>(
    clay: &ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    card: &FormattedInvCard,
    card_box_id: clay_layout::id::Id,
    ui: &InventoryScreenState,
    tracker: &DragHoverTracker<'render>,
) -> Option<ItemDropZone> {
    if tracker.hovered_item.is_some()
        || !ui
            .drag
            .as_ref()
            .is_some_and(|d| !(d.item_id == card.id && d.from_location == card.location))
    {
        return None;
    }
    let bbox = clay.bounding_box(card_box_id)?;
    let gap_half = f32::from(ctx.theme.space_sm) * 0.5;
    let mx = ctx.input.mouse_x;
    let my = ctx.input.mouse_y;
    if mx < bbox.x || mx > bbox.x + bbox.width || bbox.height <= 0.0 {
        return None;
    }
    let top_split = bbox.y + bbox.height * DROP_EDGE_FRAC;
    let bot_split = bbox.y + bbox.height * (1.0 - DROP_EDGE_FRAC);
    if my >= bbox.y - gap_half && my < top_split {
        Some(ItemDropZone::Before)
    } else if my > bot_split && my <= bbox.y + bbox.height + gap_half {
        Some(ItemDropZone::After)
    } else if my >= bbox.y && my <= bbox.y + bbox.height {
        Some(ItemDropZone::Swap)
    } else {
        None
    }
}

fn render_drop_insert_line<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    after: bool,
    is_worn: bool,
) {
    let t = ctx.theme;
    let line_id = clay.id("inv-drop-line");
    ctx.register_meta(line_id, Some(ElementMeta::new("inv-drop-line", "presentation")));
    let (attach_pt, offset_y) = if after {
        (FloatingAttachPointType::LeftBottom, DROP_LINE_OFFSET_Y)
    } else {
        (FloatingAttachPointType::LeftTop, -DROP_LINE_OFFSET_Y)
    };
    let line_tone = if is_worn { Tone::Sky } else { Tone::Amber };
    let mut line = Declaration::new();
    line.id(line_id)
        .layout()
        .width(grow!())
        .height(fixed!(DROP_LINE_H))
        .end()
        .corner_radius()
        .all(t.radius_xs)
        .end()
        .background_color(t.palette(line_tone).border)
        .floating()
        .attach_to(FloatingAttachToElement::Parent)
        .attach_points(attach_pt, attach_pt)
        .offset(Vector2::new(0.0, offset_y))
        .z_index(DROP_LINE_Z)
        .pointer_capture_mode(PointerCaptureMode::Passthrough)
        .end();
    clay.with(&line, |_| {});
}

fn render_item_option_btn<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    id: &'static str,
    label: &'render str,
    style: ButtonStyle,
) -> bool {
    ui_button(
        clay,
        ctx,
        &ButtonConfig {
            style,
            size: ButtonSize::Sm,
            fill_width: true,
            meta: Some(ElementMeta::new(id, "button")),
            ..ButtonConfig::new(id, label)
        },
    )
}

fn render_item_options_column<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    card: &'render FormattedInvCard,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    let t = ctx.theme;
    let mut options_col = Declaration::new();
    options_col
        .layout()
        .width(fixed!(ITEM_OPTIONS_COL_W))
        .child_gap(t.space_2xs)
        .direction(LayoutDirection::TopToBottom)
        .end();

    clay.with(&options_col, |clay| {
        let mut has_gameplay_actions = false;
        let is_wagon = card.location == ItemLocation::Wagon;

        if is_wagon {
            has_gameplay_actions = true;
            if render_item_option_btn(
                clay,
                ctx,
                INV_WAGON_MV_IDS[card.slot_idx],
                "Do Plecaka",
                ButtonStyle::Solid(Tone::Amber),
            ) {
                actions_out.push(InventoryUiAction::WithdrawFromWagon {
                    id: card.id,
                    destination: ItemLocation::Backpack,
                });
            }
            if card.is_wearable
                && render_item_option_btn(
                    clay,
                    ctx,
                    INV_EQUIP_IDS[card.slot_idx],
                    "Zabierz i załóż",
                    ButtonStyle::Subtle(Tone::Sky),
                )
            {
                actions_out.push(InventoryUiAction::WithdrawFromWagon {
                    id: card.id,
                    destination: ItemLocation::Worn,
                });
            }
        } else {
            if card.is_worn {
                has_gameplay_actions = true;
                if render_item_option_btn(
                    clay,
                    ctx,
                    INV_EQUIP_IDS[card.slot_idx],
                    "Zdejmij",
                    ButtonStyle::Subtle(Tone::Amber),
                ) {
                    actions_out.push(InventoryUiAction::Command(GameCommand::UnequipItem {
                        id: card.id,
                    }));
                }
            } else if card.is_wearable {
                has_gameplay_actions = true;
                if render_item_option_btn(
                    clay,
                    ctx,
                    INV_EQUIP_IDS[card.slot_idx],
                    "Załóż",
                    ButtonStyle::Solid(Tone::Sky),
                ) {
                    actions_out.push(InventoryUiAction::Command(GameCommand::EquipItem {
                        id: card.id,
                    }));
                }
            }
        }

        match card.use_kind {
            UseItemKind::RepairKit if !is_wagon => {
                has_gameplay_actions = true;
                if render_item_option_btn(
                    clay,
                    ctx,
                    INV_USE_IDS[card.slot_idx],
                    "Użyj",
                    ButtonStyle::Solid(Tone::Emerald),
                ) {
                    actions_out.push(InventoryUiAction::OpenRepairModal(card.id));
                }
            }
            UseItemKind::HealWithInput if !is_wagon => {
                has_gameplay_actions = true;
                ui_row_center(clay, t.space_2xs, |clay| {
                    ui_grow(clay, |clay| {
                        if render_item_option_btn(
                            clay,
                            ctx,
                            INV_USE_IDS[card.slot_idx],
                            "Użyj",
                            ButtonStyle::Solid(Tone::Emerald),
                        ) {
                            actions_out.push(InventoryUiAction::UseConsumable {
                                id: card.id,
                                is_wagon: false,
                                kind: UseItemKind::HealWithInput,
                            });
                        }
                    });
                    let mut in_cfg = TextInputConfig::new(
                        INV_HEAL_IN_IDS[card.slot_idx],
                        card.heal_draft.as_str(),
                        "HP",
                    );
                    in_cfg.width = fixed!(54.0);
                    in_cfg.height = Some(t.toolbar_control_h.min(30.0));
                    in_cfg.kind = ui_kit::context::OverlayKind::Number;
                    in_cfg.meta = Some(ElementMeta::new(INV_HEAL_IN_IDS[card.slot_idx], "textbox"));
                    ui_text_input(clay, ctx, &in_cfg);
                });
            }
            UseItemKind::HealHalfMaxHp | UseItemKind::GenericConsumable | UseItemKind::HealWithInput => {
                has_gameplay_actions = true;
                if render_item_option_btn(
                    clay,
                    ctx,
                    INV_USE_IDS[card.slot_idx],
                    "Użyj",
                    ButtonStyle::Solid(Tone::Emerald),
                ) {
                    actions_out.push(InventoryUiAction::UseConsumable {
                        id: card.id,
                        is_wagon,
                        kind: card.use_kind,
                    });
                }
            }
            UseItemKind::None | UseItemKind::RepairKit => {}
        }

        if card.can_split {
            has_gameplay_actions = true;
            if render_item_option_btn(
                clay,
                ctx,
                INV_SPLIT_IDS[card.slot_idx],
                "Podziel",
                ButtonStyle::Subtle(Tone::Primary),
            ) {
                actions_out.push(InventoryUiAction::OpenSplitModal {
                    id: card.id,
                    is_wagon,
                });
            }
        }

        if let Some(peer_id) = card.merge_target_peer {
            has_gameplay_actions = true;
            if render_item_option_btn(
                clay,
                ctx,
                INV_MERGE_IDS[card.slot_idx],
                "Połącz",
                ButtonStyle::Subtle(Tone::Purple),
            ) {
                if is_wagon {
                    actions_out.push(InventoryUiAction::WagonCommand(WagonCommand::MergeItems {
                        target_id: card.id,
                        source_id: peer_id,
                    }));
                } else {
                    actions_out.push(InventoryUiAction::Command(GameCommand::MergeItems {
                        target_id: card.id,
                        source_id: peer_id,
                    }));
                }
            }
        }

        if has_gameplay_actions {
            ui_hairline(clay, ctx);
        }

        if render_item_option_btn(
            clay,
            ctx,
            INV_EDIT_IDS[card.slot_idx],
            "Edytuj",
            ButtonStyle::Outline(Tone::Neutral),
        ) {
            actions_out.push(InventoryUiAction::OpenEditItemModal {
                id: card.id,
                is_wagon,
            });
        }

        if render_item_option_btn(
            clay,
            ctx,
            INV_DEL_IDS[card.slot_idx],
            "Wyrzuć",
            ButtonStyle::Subtle(Tone::Rose),
        ) {
            if is_wagon {
                actions_out.push(InventoryUiAction::WagonCommand(WagonCommand::RemoveItem {
                    id: card.id,
                }));
            } else {
                actions_out.push(InventoryUiAction::Command(GameCommand::RemoveItem {
                    id: card.id,
                }));
            }
        }
    });
}

fn render_item_details_column<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    card: &'render FormattedInvCard,
) {
    let has_right_content = card.armor_stats.is_some()
        || !card.actions.is_empty()
        || !card.description_bullets.is_empty()
        || !card.modifier_chips.is_empty();
    if !has_right_content {
        return;
    }

    let t = ctx.theme;
    let mut desc_col = Declaration::new();
    desc_col
        .layout()
        .width(grow!())
        .padding(Padding::new(t.space_md, 0, t.space_2xs, t.space_2xs))
        .child_gap(t.space_sm)
        .direction(LayoutDirection::TopToBottom)
        .end()
        .border()
        .color(t.border_subtle)
        .left(t.border_thin)
        .end();

    clay.with(&desc_col, |clay| {
        if let Some(armor) = &card.armor_stats {
            render_armor_stats_table(clay, ctx, INV_ARMOR_TBL_IDS[card.slot_idx], armor);
        }

        if !card.actions.is_empty() {
            render_action_card_grid(
                clay,
                ctx,
                "inv-act",
                (card.slot_idx as u32 + 1) * 32,
                &card.actions,
            );
        }

        for b in &card.description_bullets {
            ui_text(clay, b.as_str(), FONT_SANS, t.font_sm, t.text_primary);
        }

        if !card.modifier_chips.is_empty() {
            ui_row(clay, t.space_2xs, |clay| {
                for chip in &card.modifier_chips {
                    ui_chip(clay, ctx, chip.as_str(), Tone::Amber, ChipStyle::Subtle);
                }
            });
        }
    });
}

fn render_item_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    card: &'render FormattedInvCard,
    ui: &'render InventoryScreenState,
    _strings: &'render InventoryScreenStrings,
    tracker: &mut DragHoverTracker<'render>,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    let t = ctx.theme;
    let is_wagon = card.location == ItemLocation::Wagon;
    let expanded = if is_wagon {
        ui.expanded_wagon_ids.contains(&card.id)
    } else {
        ui.expanded_item_ids.contains(&card.id)
    };
    let hdr_str = INV_ITEM_HDR_IDS[card.slot_idx];
    let idx = card.slot_idx as u32 + 1;
    let card_box_id = clay.id_index("inv-card", idx);

    let is_drag_source = ui
        .drag
        .as_ref()
        .is_some_and(|d| d.active && d.item_id == card.id && d.from_location == card.location);
    let drop_zone = detect_item_drop_zone(clay, ctx, card, card_box_id, ui, tracker);
    if let Some(zone) = drop_zone {
        tracker.hovered_item = Some((card.id, card.location, card.name.as_str(), zone));
    }

    let active_drag = ui.drag.as_ref().is_some_and(|d| d.active);
    let highlight_swap = active_drag && drop_zone == Some(ItemDropZone::Swap);
    let show_insert_line = if active_drag {
        match drop_zone {
            Some(ItemDropZone::Before) => Some(false),
            Some(ItemDropZone::After) => Some(true),
            _ => None,
        }
    } else {
        None
    };

    let border_color = if highlight_swap {
        Some(t.palette(Tone::Emerald).border)
    } else if is_drag_source {
        Some(t.palette(Tone::Primary).border)
    } else {
        None
    };
    let border_width = if highlight_swap || is_drag_source {
        Some(t.border_thick)
    } else {
        None
    };
    let header_bg = if highlight_swap {
        Some(t.palette(Tone::Emerald).bg_subtle)
    } else if is_drag_source {
        Some(t.palette(Tone::Primary).bg_subtle)
    } else {
        None
    };

    let strip_cfg = StripCardConfig {
        header_meta: Some(ElementMeta::new(hdr_str, "button")),
        header_pad_left: t.space_sm,
        border_color,
        border_width,
        header_bg,
        ..StripCardConfig::new(
            card_box_id,
            clay.id(hdr_str),
            clay.id_index("inv-card-body", idx),
            expanded,
            t,
        )
    };

    let header_pressed = ui_strip_card_with_overlay(
        clay,
        ctx,
        &strip_cfg,
        |clay, ctx| {
            if let Some(after) = show_insert_line {
                render_drop_insert_line(clay, ctx, after, card.is_worn);
            }
        },
        |clay, ctx| {
            render_item_strip_header(
                clay,
                ctx,
                &ItemStripHeaderSpec {
                    grip_id_prefix: Some("inv-grip"),
                    icon_id_prefix: "inv-ico",
                    chev_id_prefix: "inv-chev",
                    index: idx,
                    icon: card.icon,
                    item_tone: card.item_tone,
                    name: card.name.as_str(),
                    qty_badge: Some(card.qty_badge.as_str()),
                    cards_count_label: Some(card.cards_count_label.as_str()),
                    metric_text: card.space_label.as_str(),
                    metric_color: ctx.theme.text_muted,
                    metric_fixed_w: None,
                    expanded,
                },
            );
        },
        |clay, ctx| {
            let t = ctx.theme;
            // Split layout: all options on the left, weapon cards + description & modifiers on the right
            ui_row(clay, t.space_md, |clay| {
                render_item_options_column(clay, ctx, card, actions_out);
                render_item_details_column(clay, ctx, card);
            });
        },
    );

    if header_pressed && ui.drag.is_none() {
        actions_out.push(InventoryUiAction::StartDrag {
            item_id: card.id,
            from_location: card.location,
            is_wearable: card.is_wearable,
            start_x: ctx.input.mouse_x,
            start_y: ctx.input.mouse_y,
        });
    }
}

/// Renders active Inventory modals (Split, Custom Category/Limit, Item Editor) in the overlay pass.
#[allow(clippy::too_many_arguments)]
pub fn render_inventory_modals<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render InventoryScreenState,
    strings: &'render InventoryScreenStrings,
    split_slider: &mut SliderState,
    repair_slider: &mut SliderState,
    item_controls: &mut ItemModalControls,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    render_split_modal(clay, ctx, ui, strings, split_slider, actions_out);
    render_repair_modal(clay, ctx, ui, strings, repair_slider, actions_out);
    render_category_modal(clay, ctx, ui, actions_out);
    render_item_editor_modal(clay, ctx, ui, strings, item_controls, actions_out);
}

fn render_repair_modal<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render InventoryScreenState,
    strings: &'render InventoryScreenStrings,
    repair_slider: &mut SliderState,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    let rm = &ui.repair_modal;
    if !rm.open {
        return;
    }
    let t = ctx.theme;
    let max_hp = rm.max_repairable_hp;

    let mut body_actions = Vec::new();
    let mut footer_actions = Vec::new();
    let dismissed = ui_modal(
        clay,
        ctx,
        &ModalConfig {
            id: "inv-repair-modal",
            title: "Napraw pancerz",
            subtitle: Some(strings.repair_subtitle.as_str()),
            size: ModalSize::Md,
            tone: Tone::Emerald,
            backdrop_meta: Some(ElementMeta::new("inv-repair-backdrop", "presentation")),
            dialog_meta: Some(ElementMeta::new("inv-repair-dialog", "dialog")),
            close_meta: Some(ElementMeta::new("inv-repair-close", "button")),
        },
        |clay, ctx| {
            if max_hp <= 0 {
                ui_text(
                    clay,
                    strings.repair_too_low_msg.as_str(),
                    FONT_SANS,
                    t.font_sm,
                    t.palette(Tone::Amber).text,
                );
            } else {
                // Hero armor healing banner (large, distinct visual + integrated stepper)
                let em = t.palette(Tone::Emerald);
                let mut hero = Declaration::new();
                hero.layout()
                    .width(grow!())
                    .padding(Padding::new(t.space_lg, t.space_lg, t.space_md, t.space_md))
                    .child_gap(t.space_md)
                    .child_alignment(Alignment::new(
                        LayoutAlignmentX::Left,
                        LayoutAlignmentY::Center,
                    ))
                    .direction(LayoutDirection::LeftToRight)
                    .end()
                    .corner_radius()
                    .all(t.radius_md)
                    .end()
                    .border()
                    .color(em.border)
                    .all_directions(t.border_thin)
                    .end()
                    .background_color(em.bg_subtle);
                clay.with(&hero, |clay| {
                    ui_icon(clay, ctx, "inv-repair-ico", 1, IconId::Shield, t.emblem_md, em.text_bright);
                    ui_grow(clay, |clay| {
                        ui_col(clay, t.space_3xs, |clay| {
                            ui_text_nowrap(
                                clay,
                                "PANCERZ PO NAPRAWIE",
                                FONT_SANS_BOLD,
                                t.font_2xs,
                                em.text,
                            );
                            ui_text_nowrap(
                                clay,
                                strings.repair_hero_hp.as_str(),
                                FONT_SANS_BOLD,
                                t.font_xl,
                                t.text_primary,
                            );
                        });
                    });

                    let st_act = ui_stepper(
                        clay,
                        ctx,
                        &StepperConfig {
                            id: "inv-repair-stepper",
                            value_text: strings.repair_amount_text.as_str(),
                            editable: false,
                            can_decrement: rm.repair_hp > 1,
                            can_increment: rm.repair_hp < max_hp,
                            disabled: false,
                            size: StepperSize::Md,
                            tone: Tone::Emerald,
                            dec_meta: Some(ElementMeta::new("inv-repair-dec", "button")),
                            val_meta: Some(ElementMeta::new("inv-repair-val", "status")),
                            inc_meta: Some(ElementMeta::new("inv-repair-inc", "button")),
                        },
                    );
                    match st_act {
                        StepperAction::Decrement => {
                            body_actions.push(InventoryUiAction::SetRepairHp(
                                (rm.repair_hp - 1).max(1),
                            ));
                        }
                        StepperAction::Increment => {
                            body_actions.push(InventoryUiAction::SetRepairHp(
                                (rm.repair_hp + 1).min(max_hp),
                            ));
                        }
                        StepperAction::None | StepperAction::FocusInput => {}
                    }
                });

                if max_hp > 1 {
                    if !repair_slider.dragging {
                        repair_slider.value =
                            ((rm.repair_hp - 1) as f32 / (max_hp - 1) as f32).clamp(0.0, 1.0);
                    }
                    let before_val = repair_slider.value;
                    ui_budget_slider(
                        clay,
                        ctx,
                        &BudgetSliderConfig {
                            track_id: "inv-repair-slider",
                            fill_id: "inv-repair-slider-fill",
                            width: grow!(),
                            spend_label: strings.repair_spend_label.as_str(),
                            spend_short: strings.repair_spend_short.as_str(),
                            keep_label: strings.repair_keep_label.as_str(),
                            keep_short: strings.repair_keep_short.as_str(),
                            spend_tone: Tone::Amber,
                            keep_tone: Tone::Sky,
                            disabled: false,
                            meta: Some(ElementMeta::new("inv-repair-slider", "slider")),
                        },
                        repair_slider,
                    );
                    if (repair_slider.value - before_val).abs() > 1e-4 {
                        let mapped =
                            1 + (repair_slider.value * (max_hp - 1) as f32).round() as i32;
                        body_actions.push(InventoryUiAction::SetRepairHp(mapped.clamp(1, max_hp)));
                    }
                }
            }
        },
        |clay, ctx| {
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Subtle(Tone::Neutral),
                    size: ButtonSize::Md,
                    meta: Some(ElementMeta::new("inv-repair-cancel", "button")),
                    ..ButtonConfig::new("inv-repair-cancel", "Anuluj")
                },
            ) {
                footer_actions.push(InventoryUiAction::CloseRepairModal);
            }
            if max_hp > 0
                && ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Solid(Tone::Emerald),
                        size: ButtonSize::Md,
                        meta: Some(ElementMeta::new("inv-repair-confirm", "button")),
                        ..ButtonConfig::new("inv-repair-confirm", "Napraw")
                    },
                )
            {
                footer_actions.push(InventoryUiAction::ConfirmRepairModal);
            }
        },
    );
    actions_out.extend(body_actions);
    actions_out.extend(footer_actions);

    if dismissed {
        actions_out.push(InventoryUiAction::CloseRepairModal);
    }
}

fn render_split_modal<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render InventoryScreenState,
    strings: &'render InventoryScreenStrings,
    split_slider: &mut SliderState,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    let sm = &ui.split_modal;
    if !sm.open || sm.total_available < 2 {
        return;
    }
    let t = ctx.theme;
    let max_split = sm.total_available - 1;

    let mut body_actions = Vec::new();
    let mut footer_actions = Vec::new();
    let dismissed = ui_modal(
        clay,
        ctx,
        &ModalConfig {
            id: "inv-split-modal",
            title: if sm.is_repair_kit {
                "Podziel zestaw naprawczy"
            } else {
                "Podziel stos"
            },
            subtitle: Some(sm.item_name.as_str()),
            size: ModalSize::Sm,
            tone: Tone::Primary,
            backdrop_meta: Some(ElementMeta::new("inv-split-backdrop", "presentation")),
            dialog_meta: Some(ElementMeta::new("inv-split-dialog", "dialog")),
            close_meta: Some(ElementMeta::new("inv-split-close", "button")),
        },
        |clay, ctx| {
            ui_row_center(clay, t.space_sm, |clay| {
                ui_grow(clay, |clay| {
                    ui_chip(
                        clay,
                        ctx,
                        strings.split_keep_label.as_str(),
                        Tone::Neutral,
                        ChipStyle::Subtle,
                    );
                });
                ui_chip(
                    clay,
                    ctx,
                    strings.split_new_label.as_str(),
                    Tone::Primary,
                    ChipStyle::Subtle,
                );
            });

            if max_split > 1 {
                let prev_norm = split_slider.value;
                if !split_slider.dragging {
                    split_slider.value =
                        ((sm.split_amount - 1) as f32 / (max_split - 1) as f32).clamp(0.0, 1.0);
                }
                ui_slider(
                    clay,
                    ctx,
                    &SliderConfig {
                        track_id: "inv-split-slider",
                        fill_id: "inv-split-slider-fill",
                        width: SPLIT_SLIDER_W,
                        height: t.slider_h,
                        tone: Tone::Primary,
                        disabled: false,
                        meta: Some(ElementMeta::new("inv-split-slider", "slider")),
                    },
                    split_slider,
                );
                if (split_slider.value - prev_norm).abs() > 1e-4 && split_slider.dragging {
                    let mapped =
                        1 + (split_slider.value * (max_split - 1) as f32).round() as u32;
                    body_actions.push(InventoryUiAction::SetSplitAmount(mapped.clamp(1, max_split)));
                }
            }

            ui_row_center(clay, t.space_sm, |clay| {
                let st_act = ui_stepper(
                    clay,
                    ctx,
                    &StepperConfig {
                        id: "inv-split-stepper",
                        value_text: strings.split_amount_text.as_str(),
                        editable: false,
                        can_decrement: sm.split_amount > 1,
                        can_increment: sm.split_amount < max_split,
                        disabled: false,
                        size: StepperSize::Sm,
                        tone: Tone::Primary,
                        dec_meta: Some(ElementMeta::new("inv-split-dec", "button")),
                        val_meta: Some(ElementMeta::new("inv-split-val", "status")),
                        inc_meta: Some(ElementMeta::new("inv-split-inc", "button")),
                    },
                );
                match st_act {
                    StepperAction::Decrement => {
                        body_actions.push(InventoryUiAction::SetSplitAmount(
                            sm.split_amount.saturating_sub(1).max(1),
                        ));
                    }
                    StepperAction::Increment => {
                        body_actions.push(InventoryUiAction::SetSplitAmount(
                            (sm.split_amount + 1).min(max_split),
                        ));
                    }
                    StepperAction::None | StepperAction::FocusInput => {}
                }

                ui_grow(clay, |_| {});

                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Outline(Tone::Neutral),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new("inv-split-preset-1", "button")),
                        ..ButtonConfig::new("inv-split-preset-1", "1")
                    },
                ) {
                    body_actions.push(InventoryUiAction::SetSplitAmount(1));
                }
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Outline(Tone::Neutral),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new("inv-split-preset-half", "button")),
                        ..ButtonConfig::new("inv-split-preset-half", "Połowa")
                    },
                ) {
                    body_actions.push(InventoryUiAction::SetSplitAmount(
                        (sm.total_available / 2).max(1),
                    ));
                }
            });

            ui_text(
                clay,
                "Nowy stos pozostanie w tej samej sekcji ekwipunku.",
                FONT_SANS,
                t.font_2xs,
                t.text_muted,
            );
        },
        |clay, ctx| {
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Subtle(Tone::Neutral),
                    size: ButtonSize::Md,
                    meta: Some(ElementMeta::new("inv-split-cancel", "button")),
                    ..ButtonConfig::new("inv-split-cancel", "Anuluj")
                },
            ) {
                footer_actions.push(InventoryUiAction::CloseSplitModal);
            }
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Solid(Tone::Primary),
                    size: ButtonSize::Md,
                    meta: Some(ElementMeta::new("inv-split-confirm", "button")),
                    ..ButtonConfig::new("inv-split-confirm", "Podziel")
                },
            ) {
                footer_actions.push(InventoryUiAction::ConfirmSplit);
            }
        },
    );
    actions_out.extend(body_actions);
    actions_out.extend(footer_actions);

    if dismissed {
        actions_out.push(InventoryUiAction::CloseSplitModal);
    }
}

fn render_category_modal<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render InventoryScreenState,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    let cm = &ui.cat_modal;
    if !cm.open {
        return;
    }
    let t = ctx.theme;
    let title = match cm.mode {
        CategoryModalMode::Create => "Nowa kategoria ekwipunku",
        CategoryModalMode::Rename(_) => "Zmień nazwę kategorii",
        CategoryModalMode::SetLimit(ItemLocation::Stash) => "Limit miejsca: Schowek",
        CategoryModalMode::SetLimit(ItemLocation::Wagon) => "Limit miejsca: Wóz",
        CategoryModalMode::SetLimit(_) => "Limit miejsca kategorii",
    };

    let mut body_actions = Vec::new();
    let mut footer_actions = Vec::new();
    let dismissed = ui_modal(
        clay,
        ctx,
        &ModalConfig {
            id: "inv-cat-modal",
            title,
            subtitle: None,
            size: ModalSize::Sm,
            tone: Tone::Purple,
            backdrop_meta: Some(ElementMeta::new("inv-cat-backdrop", "presentation")),
            dialog_meta: Some(ElementMeta::new("inv-cat-dialog", "dialog")),
            close_meta: Some(ElementMeta::new("inv-cat-close", "button")),
        },
        |clay, ctx| {
            if matches!(cm.mode, CategoryModalMode::Create | CategoryModalMode::Rename(_)) {
                ui_col(clay, t.space_2xs, |clay| {
                    ui_text_nowrap(clay, "Nazwa kategorii", FONT_SANS_BOLD, t.font_xs, t.text_secondary);
                    let _ = ui_text_input(
                        clay,
                        ctx,
                        &TextInputConfig {
                            meta: Some(ElementMeta::new(FIELD_CAT_NAME, "textbox")),
                            ..TextInputConfig::new(
                                FIELD_CAT_NAME,
                                cm.name_input.as_str(),
                                "np. Juki konia",
                            )
                        },
                    );
                });
            }

            if matches!(cm.mode, CategoryModalMode::Create | CategoryModalMode::SetLimit(_)) {
                if ui_checkbox(
                    clay,
                    ctx,
                    &CheckboxConfig {
                        id: "inv-cat-unlimited",
                        label: "Bez limitu miejsca",
                        checked: cm.unlimited,
                        disabled: false,
                        tone: Tone::Purple,
                        meta: Some(ElementMeta::new("inv-cat-unlimited", "checkbox")),
                    },
                ) {
                    body_actions.push(InventoryUiAction::ToggleCategoryUnlimited);
                }

                if !cm.unlimited {
                    ui_row_center(clay, t.space_sm, |clay| {
                        ui_grow(clay, |clay| {
                            ui_text_nowrap(
                                clay,
                                "Maksymalne miejsce",
                                FONT_SANS_BOLD,
                                t.font_xs,
                                t.text_secondary,
                            );
                        });
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                width: fixed!(SMALL_INPUT_W),
                                font_id: FONT_MONO,
                                meta: Some(ElementMeta::new(FIELD_CAT_LIMIT, "textbox")),
                                ..TextInputConfig::new(
                                    FIELD_CAT_LIMIT,
                                    cm.limit_input.as_str(),
                                    "50",
                                )
                            },
                        );
                    });
                }
            }
        },
        |clay, ctx| {
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Subtle(Tone::Neutral),
                    size: ButtonSize::Md,
                    meta: Some(ElementMeta::new("inv-cat-cancel", "button")),
                    ..ButtonConfig::new("inv-cat-cancel", "Anuluj")
                },
            ) {
                footer_actions.push(InventoryUiAction::CloseCategoryModal);
            }
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Solid(Tone::Purple),
                    size: ButtonSize::Md,
                    meta: Some(ElementMeta::new("inv-cat-save", "button")),
                    ..ButtonConfig::new("inv-cat-save", "Zapisz")
                },
            ) {
                footer_actions.push(InventoryUiAction::ConfirmCategoryModal);
            }
        },
    );
    actions_out.extend(body_actions);
    actions_out.extend(footer_actions);

    if dismissed {
        actions_out.push(InventoryUiAction::CloseCategoryModal);
    }
}

fn render_table_num_input<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    field_id: &'static str,
    value: &'render str,
    placeholder: &'render str,
) {
    let _ = ui_text_input(
        clay,
        ctx,
        &TextInputConfig {
            width: grow!(),
            font_id: FONT_MONO,
            meta: Some(ElementMeta::new(field_id, "textbox")),
            ..TextInputConfig::new(field_id, value, placeholder)
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn render_compact_num_field<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    label: &'render str,
    tone: Option<Tone>,
    field_id: &'static str,
    value: &'render str,
    placeholder: &'render str,
    width: f32,
) {
    ui_field_group_fit(clay, ctx, label, tone, |clay, ctx| {
        let _ = ui_text_input(
            clay,
            ctx,
            &TextInputConfig {
                width: fixed!(width),
                font_id: FONT_MONO,
                meta: Some(ElementMeta::new(field_id, "textbox")),
                ..TextInputConfig::new(field_id, value, placeholder)
            },
        );
    });
}

fn render_item_editor_armor_section<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    im: &'render ItemEditorModalState,
    controls: &mut ItemModalControls,
    body_actions: &mut Vec<InventoryUiAction>,
) {
    let t = ctx.theme;
    ui_divider(clay, ctx, "ie-armor-div");
    ui_row_center(clay, t.space_sm, |clay| {
        ui_grow(clay, |clay| {
            ui_text_nowrap(
                clay,
                "Właściwości zbroi",
                FONT_SANS_BOLD,
                t.font_xs,
                t.palette(Tone::Sky).text,
            );
        });
        if ui_button(
            clay,
            ctx,
            &ButtonConfig {
                style: ButtonStyle::Ghost,
                size: ButtonSize::Sm,
                meta: Some(ElementMeta::new("ie-armor-reset-btn", "button")),
                ..ButtonConfig::new("ie-armor-reset-btn", "Przywróć preset")
            },
        ) {
            body_actions.push(InventoryUiAction::ResetItemArmorPreset);
        }
    });

    ui_field_group(clay, ctx, "Typ zbroi", None, |clay, ctx| {
        if let Some(picked) = ui_select(
            clay,
            ctx,
            &SelectConfig {
                id: "ie-tier-select",
                options: &ARMOR_TIER_OPTS,
                selected: im.armor_tier_idx,
                width: grow!(),
                disabled: false,
                meta: Some(ElementMeta::new("ie-tier-select", "combobox")),
            },
            &mut controls.tier_select,
        ) {
            body_actions.push(InventoryUiAction::SetItemArmorTier(picked));
        }
    });

    let armor_cols_1 = [
        FormTableCol::new("HP FRAGMENTU", grow!()).tone(Tone::Sky),
        FormTableCol::new("REDUKCJA", grow!()).tone(Tone::Emerald),
        FormTableCol::new("KARA OBRONY", grow!()).tone(Tone::Rose),
    ];
    ui_form_table(
        clay,
        ctx,
        "ie-armor-tbl-1",
        &armor_cols_1,
        Some(ElementMeta::new("ie-armor-tbl-1", "table")),
        |clay, ctx, idx| match idx {
            0 => render_table_num_input(clay, ctx, FIELD_ARMOR_HP, im.armor_hp_input.as_str(), "5"),
            1 => {
                render_table_num_input(clay, ctx, FIELD_ARMOR_RED, im.armor_red_input.as_str(), "0")
            }
            _ => render_table_num_input(
                clay,
                ctx,
                FIELD_ARMOR_DEF_PEN,
                im.armor_def_pen_input.as_str(),
                "0",
            ),
        },
    );

    let armor_cols_2 = [
        FormTableCol::new("KARA PA", grow!()).tone(Tone::Rose),
        FormTableCol::new("KARA WYTRW.", grow!()).tone(Tone::Rose),
        FormTableCol::new("KARA RUCHU", grow!()).tone(Tone::Rose),
    ];
    ui_form_table(
        clay,
        ctx,
        "ie-armor-tbl-2",
        &armor_cols_2,
        Some(ElementMeta::new("ie-armor-tbl-2", "table")),
        |clay, ctx, idx| match idx {
            0 => render_table_num_input(
                clay,
                ctx,
                FIELD_ARMOR_AP_PEN,
                im.armor_ap_pen_input.as_str(),
                "0",
            ),
            1 => render_table_num_input(
                clay,
                ctx,
                FIELD_ARMOR_STAM_PEN,
                im.armor_stam_pen_input.as_str(),
                "0",
            ),
            _ => render_table_num_input(
                clay,
                ctx,
                FIELD_ARMOR_MOVE_PEN,
                im.armor_move_pen_input.as_str(),
                "0",
            ),
        },
    );
}

fn render_item_editor_actions_section<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    im: &'render ItemEditorModalState,
    strings: &'render InventoryScreenStrings,
    body_actions: &mut Vec<InventoryUiAction>,
) {
    let t = ctx.theme;
    ui_divider(clay, ctx, "ie-act-div");
    ui_row_center(clay, t.space_sm, |clay| {
        ui_grow(clay, |clay| {
            ui_text_nowrap(
                clay,
                "Karty akcji",
                FONT_SANS_BOLD,
                t.font_xs,
                t.palette(Tone::Rose).text,
            );
        });
        if ui_button(
            clay,
            ctx,
            &ButtonConfig {
                style: ButtonStyle::Subtle(Tone::Rose),
                size: ButtonSize::Sm,
                disabled: im.actions.len() >= MAX_MODAL_ACTIONS,
                meta: Some(ElementMeta::new("ie-act-add-btn", "button")),
                ..ButtonConfig::new("ie-act-add-btn", "+ Dodaj kartę")
            },
        ) {
            body_actions.push(InventoryUiAction::AddItemDraftAction);
        }
    });

    if strings.item_draft_actions.is_empty() {
        ui_text(
            clay,
            "Brak kart akcji. Kliknij „+ Dodaj kartę”, aby dodać atak lub umiejętność przedmiotu.",
            FONT_SANS,
            t.font_2xs,
            t.text_muted,
        );
        return;
    }

    ui_col(clay, t.space_2xs, |clay| {
        for (idx, summary) in strings.item_draft_actions.iter().enumerate().take(MAX_MODAL_ACTIONS) {
            let is_selected = im.selected_action_idx == Some(idx);
            let mut row_box = Declaration::new();
            row_box
                .layout()
                .width(grow!())
                .padding(Padding::new(t.space_sm, t.space_xs, t.space_2xs, t.space_2xs))
                .child_gap(t.space_xs)
                .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
                .direction(LayoutDirection::LeftToRight)
                .end()
                .corner_radius()
                .all(t.radius_xs)
                .end()
                .border()
                .color(if is_selected {
                    t.palette(Tone::Rose).border
                } else {
                    t.border_subtle
                })
                .all_directions(t.border_thin)
                .end()
                .background_color(if is_selected {
                    t.palette(Tone::Rose).bg_subtle
                } else {
                    t.bg_sunken
                });

            clay.with(&row_box, |clay| {
                ui_grow(clay, |clay| {
                    ui_text_nowrap(clay, summary.as_str(), FONT_MONO, t.font_xs, t.text_primary);
                });
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: if is_selected {
                            ButtonStyle::Solid(Tone::Rose)
                        } else {
                            ButtonStyle::Outline(Tone::Neutral)
                        },
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new(ITEM_ACT_EDIT_IDS[idx], "button")),
                        ..ButtonConfig::new(ITEM_ACT_EDIT_IDS[idx], "Edytuj")
                    },
                ) {
                    body_actions.push(InventoryUiAction::SelectItemDraftAction(idx));
                }
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Ghost,
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new(ITEM_ACT_DEL_IDS[idx], "button")),
                        ..ButtonConfig::new(ITEM_ACT_DEL_IDS[idx], "×")
                    },
                ) {
                    body_actions.push(InventoryUiAction::RemoveItemDraftAction(idx));
                }
            });
        }
    });

    if let Some(sel) = im.selected_action_idx
        && let Some(act) = im.actions.get(sel)
    {
        let mut editor_box = Declaration::new();
        editor_box
            .layout()
            .width(grow!())
            .padding(Padding::all(t.space_sm))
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
            .background_color(t.bg_sunken);

        clay.with(&editor_box, |clay| {
            // Row 1: Name, Cost (PA), Card Value (#)
            let act_cols_1 = [
                FormTableCol::new("NAZWA KARTY", grow!()),
                FormTableCol::new("KOSZT PA", fixed!(110.0)).tone(Tone::Amber),
                FormTableCol::new("KARTA (#)", fixed!(100.0)),
            ];
            ui_form_table(
                clay,
                ctx,
                "ie-act-tbl-1",
                &act_cols_1,
                None,
                |clay, ctx, idx| match idx {
                    0 => {
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                meta: Some(ElementMeta::new(FIELD_ACT_NAME, "textbox")),
                                ..TextInputConfig::new(
                                    FIELD_ACT_NAME,
                                    act.action_name.as_str(),
                                    "Np. Cięcie...",
                                )
                            },
                        );
                    }
                    1 => render_table_num_input(
                        clay,
                        ctx,
                        FIELD_ACT_COST,
                        im.act_cost_input.as_str(),
                        "1",
                    ),
                    _ => render_table_num_input(
                        clay,
                        ctx,
                        FIELD_ACT_VAL,
                        im.act_val_input.as_str(),
                        "1",
                    ),
                },
            );

            // Row 2: Hit, Damage, Range
            let act_cols_2 = [
                FormTableCol::new("TRAFIENIE", grow!()).tone(Tone::Sky),
                FormTableCol::new("OBRAŻENIA", grow!()).tone(Tone::Rose),
                FormTableCol::new("ZASIĘG", grow!()),
            ];
            ui_form_table(
                clay,
                ctx,
                "ie-act-tbl-2",
                &act_cols_2,
                None,
                |clay, ctx, idx| match idx {
                    0 => render_table_num_input(
                        clay,
                        ctx,
                        FIELD_ACT_HIT,
                        act.hit_roll.as_str(),
                        "d20",
                    ),
                    1 => render_table_num_input(
                        clay,
                        ctx,
                        FIELD_ACT_DMG,
                        act.damage_roll.as_str(),
                        "d8",
                    ),
                    _ => {
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                meta: Some(ElementMeta::new(FIELD_ACT_RANGE, "textbox")),
                                ..TextInputConfig::new(
                                    FIELD_ACT_RANGE,
                                    act.range.as_str(),
                                    "Wręcz",
                                )
                            },
                        );
                    }
                },
            );

            // Row 3: Targets, Turn execution
            let act_cols_3 = [
                FormTableCol::new("CELE", fixed!(140.0)),
                FormTableCol::new("TURA", grow!()),
            ];
            ui_form_table(
                clay,
                ctx,
                "ie-act-tbl-3",
                &act_cols_3,
                None,
                |clay, ctx, idx| match idx {
                    0 => {
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                meta: Some(ElementMeta::new(FIELD_ACT_TARGETS, "textbox")),
                                ..TextInputConfig::new(
                                    FIELD_ACT_TARGETS,
                                    act.targets.as_str(),
                                    "1",
                                )
                            },
                        );
                    }
                    _ => {
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                meta: Some(ElementMeta::new(FIELD_ACT_TURN, "textbox")),
                                ..TextInputConfig::new(
                                    FIELD_ACT_TURN,
                                    act.turn_execution.as_str(),
                                    "Gracza",
                                )
                            },
                        );
                    }
                },
            );

            // Row 4: Description (auto-growing vertically for long descriptions)
            let act_cols_4 = [FormTableCol::new("OPIS EFEKTU", grow!())];
            ui_form_table(clay, ctx, "ie-act-tbl-4", &act_cols_4, None, |clay, ctx, _| {
                let _ = ui_auto_text_area(
                    clay,
                    ctx,
                    &AutoTextAreaConfig {
                        min_rows: 1,
                        meta: Some(ElementMeta::new(FIELD_ACT_DESC, "textbox")),
                        ..AutoTextAreaConfig::new(
                            FIELD_ACT_DESC,
                            act.description.as_str(),
                            "Dodatkowy efekt karty...",
                        )
                    },
                );
            });
        });
    }
}

fn render_item_editor_modifiers_section<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    im: &'render ItemEditorModalState,
    strings: &'render InventoryScreenStrings,
    controls: &mut ItemModalControls,
    body_actions: &mut Vec<InventoryUiAction>,
) {
    let t = ctx.theme;
    let is_core = im.mod_stat_idx < ITEM_MOD_CORE_COUNT;
    let is_custom = im.mod_stat_idx == ITEM_MOD_CUSTOM_IDX;

    ui_divider(clay, ctx, "ie-mod-div");
    ui_col(clay, t.space_2xs, |clay| {
        ui_text_nowrap(
            clay,
            "Modyfikatory statystyk",
            FONT_SANS_BOLD,
            t.font_sm,
            t.palette(Tone::Amber).text,
        );
        ui_text(
            clay,
            "Aktywne, gdy przedmiot znajduje się w Podręcznych lub Na sobie.",
            FONT_SANS,
            t.font_2xs,
            t.text_muted,
        );
    });

    // 1. Configured / active modifiers table (clearly separated from the add form)
    let mod_cols = [
        DataColumn::new("STATYSTYKA", grow!()),
        DataColumn::new("WARTOŚĆ", fixed!(100.0)).align(ColumnAlign::Right),
        DataColumn::new("ZAKRES", fixed!(130.0)).align(ColumnAlign::Center),
        DataColumn::new("USUŃ", fixed!(60.0)).align(ColumnAlign::Right),
    ];
    let cell_rows: Vec<[DataCell<'render>; 4]> = strings
        .item_draft_mods
        .iter()
        .enumerate()
        .take(MAX_MODAL_MODS)
        .map(|(m_idx, m)| {
            [
                DataCell::bold(m.stat_label.as_str(), None),
                DataCell::badge(m.value_label.as_str(), m.tone),
                DataCell::text(m.scope_label),
                DataCell::Action {
                    label: "×",
                    icon: None,
                    style: ButtonStyle::Ghost,
                    meta: Some(ElementMeta::new(ITEM_MOD_RM_IDS[m_idx], "button")),
                },
            ]
        })
        .collect();
    let data_rows: Vec<DataRow<'_, 'render>> = cell_rows
        .iter()
        .map(|cells| DataRow::new(cells.as_slice()))
        .collect();
    let table_cfg = DataTableConfig {
        style: TableStyle::Striped,
        density: TableDensity::Compact,
        empty_message: "Brak przypisanych modyfikatorów — dodaj poniżej.",
        meta: Some(ElementMeta::new("ie-mod-table", "table")),
        ..DataTableConfig::new("ie-mod-tbl", &mod_cols, &data_rows)
    };
    if let DataTableAction::ClickCellAction { row, .. } = ui_data_table(clay, ctx, &table_cfg, None)
    {
        body_actions.push(InventoryUiAction::RemoveItemDraftModifier(row));
    }

    // 2. Visually distinct "Add new modifier" builder box
    let mut add_box = Declaration::new();
    add_box
        .layout()
        .width(grow!())
        .padding(Padding::all(t.space_sm))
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

    clay.with(&add_box, |clay| {
        ui_text_nowrap(
            clay,
            "Dodaj nowy modyfikator",
            FONT_SANS_BOLD,
            t.font_xs,
            t.text_secondary,
        );

        ui_row_center(clay, t.space_xs, |clay| {
            ui_grow(clay, |clay| {
                ui_field_group(clay, ctx, "Statystyka", None, |clay, ctx| {
                    if let Some(picked) = ui_select(
                        clay,
                        ctx,
                        &SelectConfig {
                            id: "ie-mod-stat-select",
                            options: &ITEM_MOD_STAT_OPTS,
                            selected: im.mod_stat_idx,
                            width: grow!(),
                            disabled: false,
                            meta: Some(ElementMeta::new("ie-mod-stat-select", "combobox")),
                        },
                        &mut controls.mod_stat_select,
                    ) {
                        body_actions.push(InventoryUiAction::SetItemModStat(picked));
                    }
                });
            });
            ui_grow(clay, |clay| {
                ui_field_group(clay, ctx, "Operacja", None, |clay, ctx| {
                    if let Some(picked) = ui_select(
                        clay,
                        ctx,
                        &SelectConfig {
                            id: "ie-mod-op-select",
                            options: &ITEM_MOD_OP_OPTS,
                            selected: im.mod_op_idx,
                            width: grow!(),
                            disabled: false,
                            meta: Some(ElementMeta::new("ie-mod-op-select", "combobox")),
                        },
                        &mut controls.mod_op_select,
                    ) {
                        body_actions.push(InventoryUiAction::SetItemModOp(picked));
                    }
                });
            });
            if is_core {
                ui_grow(clay, |clay| {
                    ui_field_group(clay, ctx, "Zakres", None, |clay, ctx| {
                        if let Some(picked) = ui_select(
                            clay,
                            ctx,
                            &SelectConfig {
                                id: "ie-mod-scope-select",
                                options: &ITEM_MOD_SCOPE_OPTS,
                                selected: im.mod_scope_idx,
                                width: grow!(),
                                disabled: false,
                                meta: Some(ElementMeta::new("ie-mod-scope-select", "combobox")),
                            },
                            &mut controls.mod_scope_select,
                        ) {
                            body_actions.push(InventoryUiAction::SetItemModScope(picked));
                        }
                    });
                });
            }
        });

        if is_custom {
            ui_field_group(clay, ctx, "Nazwa własnej statystyki", None, |clay, ctx| {
                let _ = ui_text_input(
                    clay,
                    ctx,
                    &TextInputConfig {
                        meta: Some(ElementMeta::new(FIELD_ITEM_MOD_CUSTOM, "textbox")),
                        ..TextInputConfig::new(
                            FIELD_ITEM_MOD_CUSTOM,
                            im.mod_custom_name.as_str(),
                            "Np. Szczęście, Inicjatywa...",
                        )
                    },
                );
            });
        }

        ui_row_center(clay, t.space_sm, |clay| {
            render_compact_num_field(
                clay,
                ctx,
                "Wartość",
                Some(Tone::Amber),
                FIELD_ITEM_MOD_VAL,
                im.mod_val_input.as_str(),
                "1",
                SMALL_INPUT_W,
            );
            ui_grow(clay, |_| {});
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Solid(Tone::Amber),
                    size: ButtonSize::Md,
                    disabled: im.modifiers.len() >= MAX_MODAL_MODS,
                    meta: Some(ElementMeta::new("ie-mod-add-btn", "button")),
                    ..ButtonConfig::new("ie-mod-add-btn", "+ Dodaj modyfikator")
                },
            ) {
                body_actions.push(InventoryUiAction::AddItemDraftModifier);
            }
        });
    });
}

fn render_item_editor_modal<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render InventoryScreenState,
    strings: &'render InventoryScreenStrings,
    controls: &mut ItemModalControls,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    let im = &ui.item_modal;
    if !im.open {
        return;
    }
    let t = ctx.theme;
    let cat = im.selected_category();
    let body_h = (ctx.input.height - 190.0).clamp(260.0, ITEM_MODAL_BODY_MAX_H);

    let mut body_actions = Vec::new();
    let mut footer_actions = Vec::new();
    let dismissed = ui_modal(
        clay,
        ctx,
        &ModalConfig {
            id: "inv-item-modal",
            title: if im.editing_id.is_some() {
                "Edytuj przedmiot"
            } else {
                "Nowy własny przedmiot"
            },
            subtitle: None,
            size: ModalSize::Xl,
            tone: Tone::Amber,
            backdrop_meta: Some(ElementMeta::new("inv-item-backdrop", "presentation")),
            dialog_meta: Some(ElementMeta::new("inv-item-dialog", "dialog")),
            close_meta: Some(ElementMeta::new("inv-item-close", "button")),
        },
        |clay, ctx| {
            let mut body_scroll = controls.scroll;
            ui_scroll_area(
                clay,
                ctx,
                &ScrollAreaConfig {
                    gap: t.space_sm,
                    meta: Some(ElementMeta::new("inv-item-scroll", "region")),
                    ..ScrollAreaConfig::new("inv-item-scroll-el", fixed!(body_h))
                },
                &mut body_scroll,
                |clay, ctx| {
                    let t = ctx.theme;
                    // Basic identity row
                    ui_row_center(clay, t.space_md, |clay| {
                        ui_grow(clay, |clay| {
                            ui_field_group(clay, ctx, "Nazwa", None, |clay, ctx| {
                                let _ = ui_text_input(
                                    clay,
                                    ctx,
                                    &TextInputConfig {
                                        meta: Some(ElementMeta::new(FIELD_ITEM_NAME, "textbox")),
                                        ..TextInputConfig::new(
                                            FIELD_ITEM_NAME,
                                            im.name.as_str(),
                                            "Nazwa przedmiotu...",
                                        )
                                    },
                                );
                            });
                        });
                        ui_grow(clay, |clay| {
                            ui_field_group(clay, ctx, "Kategoria", None, |clay, ctx| {
                                if let Some(picked) = ui_select(
                                    clay,
                                    ctx,
                                    &SelectConfig {
                                        id: "ie-cat-select",
                                        options: &ITEM_CATEGORY_OPTS,
                                        selected: im.category_idx,
                                        width: grow!(),
                                        disabled: false,
                                        meta: Some(ElementMeta::new("ie-cat-select", "combobox")),
                                    },
                                    &mut controls.cat_select,
                                ) {
                                    body_actions.push(InventoryUiAction::SetItemCategory(picked));
                                }
                            });
                        });
                    });

                    ui_field_group(clay, ctx, "Opis", None, |clay, ctx| {
                        let _ = ui_auto_text_area(
                            clay,
                            ctx,
                            &AutoTextAreaConfig {
                                min_rows: DESC_ROWS,
                                meta: Some(ElementMeta::new(FIELD_ITEM_DESC, "textbox")),
                                ..AutoTextAreaConfig::new(
                                    FIELD_ITEM_DESC,
                                    im.description.as_str(),
                                    "Opis przedmiotu (opcjonalny)...",
                                )
                            },
                        );
                    });

                    // Weight, Quantity, and Category-specific inline controls (Variant B Grid table)
                    if cat == ItemCategory::Container {
                        let cols = [
                            FormTableCol::new("MASA (1 SZT.)", fixed!(120.0)),
                            FormTableCol::new("ILOŚĆ", fixed!(100.0)),
                            FormTableCol::new("RODZAJ POJEMNIKA", grow!()),
                            FormTableCol::new("BONUS MIEJSCA", fixed!(130.0)).tone(Tone::Teal),
                        ];
                        ui_form_table(
                            clay,
                            ctx,
                            "ie-props-table",
                            &cols,
                            Some(ElementMeta::new("ie-props-table", "table")),
                            |clay, ctx, idx| match idx {
                                0 => render_table_num_input(
                                    clay,
                                    ctx,
                                    FIELD_ITEM_SPACE,
                                    im.space_input.as_str(),
                                    "1",
                                ),
                                1 => render_table_num_input(
                                    clay,
                                    ctx,
                                    FIELD_ITEM_QTY,
                                    im.quantity_input.as_str(),
                                    "1",
                                ),
                                2 => {
                                    if let Some(picked) = ui_select(
                                        clay,
                                        ctx,
                                        &SelectConfig {
                                            id: "ie-cont-select",
                                            options: &CONTAINER_KIND_OPTS,
                                            selected: im.container_kind_idx,
                                            width: grow!(),
                                            disabled: false,
                                            meta: Some(ElementMeta::new(
                                                "ie-cont-select",
                                                "combobox",
                                            )),
                                        },
                                        &mut controls.container_select,
                                    ) {
                                        body_actions
                                            .push(InventoryUiAction::SetItemContainerKind(picked));
                                    }
                                }
                                _ => render_table_num_input(
                                    clay,
                                    ctx,
                                    FIELD_ITEM_CONT_BONUS,
                                    im.container_bonus_input.as_str(),
                                    "10",
                                ),
                            },
                        );
                    } else if cat == ItemCategory::RepairKit {
                        let cols = [
                            FormTableCol::new("BUDŻET NAPRAW (AG)", grow!()).tone(Tone::Amber),
                        ];
                        ui_form_table(
                            clay,
                            ctx,
                            "ie-props-table",
                            &cols,
                            Some(ElementMeta::new("ie-props-table", "table")),
                            |clay, ctx, _| {
                                render_table_num_input(
                                    clay,
                                    ctx,
                                    FIELD_ITEM_REPAIR_SILVER,
                                    im.repair_silver_input.as_str(),
                                    "50",
                                );
                            },
                        );
                    } else {
                        let cols = [
                            FormTableCol::new("MASA (1 SZT.)", grow!()),
                            FormTableCol::new("ILOŚĆ", grow!()),
                        ];
                        ui_form_table(
                            clay,
                            ctx,
                            "ie-props-table",
                            &cols,
                            Some(ElementMeta::new("ie-props-table", "table")),
                            |clay, ctx, idx| match idx {
                                0 => render_table_num_input(
                                    clay,
                                    ctx,
                                    FIELD_ITEM_SPACE,
                                    im.space_input.as_str(),
                                    "1",
                                ),
                                _ => render_table_num_input(
                                    clay,
                                    ctx,
                                    FIELD_ITEM_QTY,
                                    im.quantity_input.as_str(),
                                    "1",
                                ),
                            },
                        );
                    }

                    if cat == ItemCategory::Clothing
                        && ui_checkbox(
                            clay,
                            ctx,
                            &CheckboxConfig {
                                id: "ie-pockets-chk",
                                label: "Z kieszeniami (+5)",
                                checked: im.has_pockets,
                                disabled: false,
                                tone: Tone::Teal,
                                meta: Some(ElementMeta::new("ie-pockets-chk", "checkbox")),
                            },
                        )
                    {
                        body_actions.push(InventoryUiAction::ToggleItemPockets);
                    }

                    // Armor preset + editable overrides
                    if cat == ItemCategory::Armor {
                        render_item_editor_armor_section(clay, ctx, im, controls, &mut body_actions);
                    }

                    // Action cards section (only for weapons, shields, and ammo)
                    if cat.has_combat_actions() {
                        render_item_editor_actions_section(clay, ctx, im, strings, &mut body_actions);
                    }

                    // Stat modifiers section
                    render_item_editor_modifiers_section(
                        clay,
                        ctx,
                        im,
                        strings,
                        controls,
                        &mut body_actions,
                    );

                    // Optional inline payment when creating new custom item
                    if im.editing_id.is_none() {
                        ui_divider(clay, ctx, "ie-pay-div");
                        if ui_checkbox(
                            clay,
                            ctx,
                            &CheckboxConfig {
                                id: "ie-will-pay",
                                label: "Zapłać z sakiewki przy dodaniu",
                                checked: im.will_pay,
                                disabled: false,
                                tone: Tone::Amber,
                                meta: Some(ElementMeta::new("ie-will-pay", "checkbox")),
                            },
                        ) {
                            body_actions.push(InventoryUiAction::ToggleItemWillPay);
                        }
                        if im.will_pay {
                            let pay_cols = [
                                FormTableCol::new("ZŁOTO (AU)", grow!()).tone(Tone::Amber),
                                FormTableCol::new("SREBRO (AG)", grow!()).tone(Tone::Sky),
                                FormTableCol::new("BRĄZ (CU)", grow!()).tone(Tone::Orange),
                            ];
                            ui_form_table(
                                clay,
                                ctx,
                                "ie-pay-table",
                                &pay_cols,
                                Some(ElementMeta::new("ie-pay-table", "table")),
                                |clay, ctx, idx| match idx {
                                    0 => render_table_num_input(
                                        clay,
                                        ctx,
                                        FIELD_ITEM_PAY_GOLD,
                                        im.pay_gold.as_str(),
                                        "0",
                                    ),
                                    1 => render_table_num_input(
                                        clay,
                                        ctx,
                                        FIELD_ITEM_PAY_SILVER,
                                        im.pay_silver.as_str(),
                                        "0",
                                    ),
                                    _ => render_table_num_input(
                                        clay,
                                        ctx,
                                        FIELD_ITEM_PAY_COPPER,
                                        im.pay_copper.as_str(),
                                        "0",
                                    ),
                                },
                            );
                        }
                    }
                },
            );
            controls.scroll = body_scroll;
        },
        |clay, ctx| {
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Subtle(Tone::Neutral),
                    size: ButtonSize::Md,
                    meta: Some(ElementMeta::new("inv-item-cancel", "button")),
                    ..ButtonConfig::new("inv-item-cancel", "Anuluj")
                },
            ) {
                footer_actions.push(InventoryUiAction::CloseItemModal);
            }
            if ui_button(
                clay,
                ctx,
                &ButtonConfig {
                    style: ButtonStyle::Solid(Tone::Amber),
                    size: ButtonSize::Md,
                    meta: Some(ElementMeta::new("inv-item-save", "button")),
                    ..ButtonConfig::new("inv-item-save", "Zapisz")
                },
            ) {
                footer_actions.push(InventoryUiAction::ConfirmItemModal);
            }
        },
    );
    actions_out.extend(body_actions);
    actions_out.extend(footer_actions);

    if dismissed {
        actions_out.push(InventoryUiAction::CloseItemModal);
    }
}
