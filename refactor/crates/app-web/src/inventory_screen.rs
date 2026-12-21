use std::collections::BTreeSet;

use clay_layout::{
    ClayLayoutScope, Declaration, fixed, grow,
    elements::{FloatingAttachPointType, FloatingAttachToElement, PointerCaptureMode},
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
    math::Vector2,
};
use game_core::{
    ArmorTier, BonusScope, ContainerKind, ContainerSpec, GameCommand, GameEngine, InventoryItem,
    ItemCategory, ItemDraft, ItemLocation, Modifier, ModifierOp, Payment,
    REPAIR_KIT_SPACE_PER_SILVER, StatKey,
};
use ui_kit::{
    context::{ElementMeta, UiContext},
    controls::{
        ButtonConfig, ButtonSize, ButtonStyle, CheckboxConfig, ChoiceOption, SliderConfig,
        SliderState, ui_button, ui_checkbox, ui_slider,
    },
    display::{ProgressBarConfig, ui_progress_bar},
    inputs::{
        SelectConfig, SelectState, StepperAction, StepperConfig, StepperSize, TextAreaConfig,
        TextInputConfig, ui_select, ui_stepper, ui_text_area, ui_text_input,
    },
    layout::{
        ScrollState, SectionHeaderConfig, ui_col, ui_divider, ui_grow, ui_row, ui_row_center,
        ui_section_header, ui_text, ui_text_nowrap,
    },
    overlays::{ModalConfig, ModalSize, ui_modal},
    theme::{FONT_MONO, FONT_SANS, FONT_SANS_BOLD, Tone},
};

use crate::economy_bar::{EconomyBarStrings, render_economy_bar, render_tag_pill};

const WIDE_LAYOUT_THRESHOLD: f32 = 1220.0;
const CENTERED_CONTENT_FRAC: f32 = 0.88;
const SMALL_INPUT_W: f32 = 110.0;
const SPLIT_SLIDER_W: f32 = 340.0;
const DESC_ROWS: u16 = 2;
const DRAG_THRESHOLD_PX: f32 = 6.0;
const DRAG_GHOST_Z: i16 = 160;
const DRAG_GHOST_OFFSET_X: f32 = 14.0;
const DRAG_GHOST_OFFSET_Y: f32 = 14.0;

pub const FIELD_CAT_NAME: &str = "inv-cat-name";
pub const FIELD_CAT_LIMIT: &str = "inv-cat-limit";
pub const FIELD_ITEM_NAME: &str = "inv-item-name";
pub const FIELD_ITEM_DESC: &str = "inv-item-desc";
pub const FIELD_ITEM_SPACE: &str = "inv-item-space";
pub const FIELD_ITEM_QTY: &str = "inv-item-qty";
pub const FIELD_ITEM_REPAIR_SILVER: &str = "inv-item-repair-silver";
pub const FIELD_ITEM_MOD_VAL: &str = "inv-item-mod-val";
pub const FIELD_ITEM_PAY_GOLD: &str = "inv-item-pay-g";
pub const FIELD_ITEM_PAY_SILVER: &str = "inv-item-pay-s";
pub const FIELD_ITEM_PAY_COPPER: &str = "inv-item-pay-c";

const MAX_INV_SLOTS: usize = 48;
const MAX_CUSTOM_CATS: usize = 12;

macro_rules! static_id_table {
    ($name:ident, $prefix:literal, $($n:literal),+) => {
        const $name: [&str; 48] = [$(concat!($prefix, $n)),+];
    };
}

static_id_table!(INV_ITEM_HDR_IDS, "inv-item-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_EQUIP_IDS, "inv-equip-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_SPLIT_IDS, "inv-split-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_MERGE_IDS, "inv-merge-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_USE_IDS, "inv-use-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_EDIT_IDS, "inv-edit-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_DEL_IDS, "inv-del-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_UP_IDS, "inv-up-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_DN_IDS, "inv-dn-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_MV_EQ_IDS, "inv-mveq-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_MV_BP_IDS, "inv-mvbp-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_MV_BK_IDS, "inv-mvbk-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_MV_QV_IDS, "inv-mvqv-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);
static_id_table!(INV_MV_ST_IDS, "inv-mvst-", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47);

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
    ChoiceOption { label: "Naprawa (Zestaw)", meta: Some(ElementMeta::new("ie-cat-repair", "option")) },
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

const ITEM_MOD_STAT_OPTS: [ChoiceOption<'static>; 11] = [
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
    ChoiceOption { label: "Sloty zbroi", meta: Some(ElementMeta::new("ie-stat-armor", "option")) },
];

fn item_mod_stat_from_idx(idx: usize) -> StatKey {
    match idx {
        0 => StatKey::Str,
        1 => StatKey::Dex,
        2 => StatKey::Wis,
        3 => StatKey::Cha,
        4 => StatKey::MaxHp,
        5 => StatKey::Defense,
        6 => StatKey::MaxAp,
        7 => StatKey::MaxStamina,
        8 => StatKey::Movement,
        9 => StatKey::MaxMana,
        _ => StatKey::MaxArmorSlots,
    }
}

/// Modal state for splitting a stack or Repair Kit in the same section.
#[derive(Debug, Clone, Default)]
pub struct SplitModalState {
    pub open: bool,
    pub item_id: u64,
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

    pub fn build_command(&self) -> Result<GameCommand, String> {
        let parsed_limit = if self.unlimited {
            None
        } else {
            let v = self
                .limit_input
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| "Wpisz poprawny limit miejsca (liczba ≥ 0).".to_string())?;
            if v < 0.0 || !v.is_finite() {
                return Err("Limit miejsca musi być nieujemny.".to_string());
            }
            Some(v)
        };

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
    pub scroll: ScrollState,
}

impl ItemModalControls {
    pub fn close_all_dropdowns(&mut self) {
        self.cat_select.open = false;
        self.tier_select.open = false;
        self.container_select.open = false;
        self.mod_stat_select.open = false;
    }
}

/// Modal state for creating a new custom item or editing an existing item.
#[derive(Debug, Clone)]
pub struct ItemEditorModalState {
    pub open: bool,
    pub editing_id: Option<u64>,
    pub name: String,
    pub category_idx: usize,
    pub description: String,
    pub space_input: String,
    pub quantity_input: String,
    pub has_pockets: bool,
    pub armor_tier_idx: usize,
    pub container_kind_idx: usize,
    pub repair_silver_input: String,
    pub modifiers: Vec<Modifier>,
    pub mod_stat_idx: usize,
    pub mod_val_input: String,
    pub will_pay: bool,
    pub pay_gold: String,
    pub pay_silver: String,
    pub pay_copper: String,
    pub controls: ItemModalControls,
}

impl Default for ItemEditorModalState {
    fn default() -> Self {
        Self {
            open: false,
            editing_id: None,
            name: String::new(),
            category_idx: 11, // Misc
            description: String::new(),
            space_input: "1".to_string(),
            quantity_input: "1".to_string(),
            has_pockets: false,
            armor_tier_idx: 0,
            container_kind_idx: 0,
            repair_silver_input: "50".to_string(),
            modifiers: Vec::new(),
            mod_stat_idx: 0,
            mod_val_input: "1".to_string(),
            will_pay: false,
            pay_gold: "0".to_string(),
            pay_silver: "0".to_string(),
            pay_copper: "0".to_string(),
            controls: ItemModalControls::default(),
        }
    }
}

impl ItemEditorModalState {
    pub fn open_new(&mut self) {
        *self = Self {
            open: true,
            ..Self::default()
        };
    }

    pub fn open_edit(&mut self, item: &InventoryItem) {
        let cat_idx = ItemCategory::ALL
            .iter()
            .position(|c| *c == item.category)
            .unwrap_or(11);
        let tier_idx = item
            .armor_tier
            .and_then(|t| ArmorTier::ALL.iter().position(|x| *x == t))
            .unwrap_or(0);
        let cont_idx = match item.container.map(|c| c.kind) {
            Some(ContainerKind::Backpack) => 0,
            Some(ContainerKind::Quiver) => 1,
            Some(ContainerKind::Belt) => 2,
            None => 0,
        };
        *self = Self {
            open: true,
            editing_id: Some(item.id),
            name: item.name.clone(),
            category_idx: cat_idx,
            description: item.description.clone(),
            space_input: format_compact_f64(item.space_taken),
            quantity_input: item.quantity.to_string(),
            has_pockets: item.has_pockets,
            armor_tier_idx: tier_idx,
            container_kind_idx: cont_idx,
            repair_silver_input: item.repair_kit_silver.unwrap_or(50).to_string(),
            modifiers: item.modifiers.clone(),
            mod_stat_idx: 0,
            mod_val_input: "1".to_string(),
            will_pay: false,
            pay_gold: "0".to_string(),
            pay_silver: "0".to_string(),
            pay_copper: "0".to_string(),
            controls: ItemModalControls::default(),
        };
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
        let val = self
            .mod_val_input
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .map_err(|_| "Wpisz poprawną wartość modyfikatora.".to_string())?;
        if !val.is_finite() || val == 0.0 {
            return Err("Wartość modyfikatora nie może wynosić 0.".to_string());
        }
        let stat = item_mod_stat_from_idx(self.mod_stat_idx);
        let source = if self.name.trim().is_empty() {
            "Przedmiot".to_string()
        } else {
            self.name.trim().to_string()
        };
        self.modifiers.push(Modifier {
            source,
            stat,
            value: val,
            op: ModifierOp::Add,
            scope: BonusScope::WithDerivatives,
        });
        Ok(())
    }

    pub fn build_command(&self) -> Result<GameCommand, String> {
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
        let container = if cat == ItemCategory::Container {
            Some(match self.container_kind_idx {
                0 => ContainerSpec {
                    kind: ContainerKind::Backpack,
                    bonus_space: 10.0,
                },
                1 => ContainerSpec {
                    kind: ContainerKind::Quiver,
                    bonus_space: 10.0,
                },
                _ => ContainerSpec {
                    kind: ContainerKind::Belt,
                    bonus_space: 5.0,
                },
            })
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

        let draft = ItemDraft {
            name: self.name.clone(),
            category: cat,
            description: self.description.clone(),
            space_taken,
            quantity,
            modifiers: self.modifiers.clone(),
            actions: Vec::new(),
            armor_tier,
            has_pockets: cat == ItemCategory::Clothing && self.has_pockets,
            container,
            consumable: None,
            repair_kit_silver,
            magic_capacity: None,
        };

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
    pub drag: Option<InventoryDragState>,
    pub split_modal: SplitModalState,
    pub cat_modal: CategoryModalState,
    pub item_modal: ItemEditorModalState,
    pub actions: Vec<InventoryUiAction>,
}

impl InventoryScreenState {
    pub fn any_modal_open(&self) -> bool {
        self.split_modal.open || self.cat_modal.open || self.item_modal.open
    }

    pub fn handle_text_input(&mut self, field_id: &str, text: &str) -> bool {
        match field_id {
            FIELD_CAT_NAME => self.cat_modal.name_input = text.to_string(),
            FIELD_CAT_LIMIT => self.cat_modal.limit_input = text.to_string(),
            FIELD_ITEM_NAME => self.item_modal.name = text.to_string(),
            FIELD_ITEM_DESC => self.item_modal.description = text.to_string(),
            FIELD_ITEM_SPACE => self.item_modal.space_input = text.to_string(),
            FIELD_ITEM_QTY => self.item_modal.quantity_input = text.to_string(),
            FIELD_ITEM_REPAIR_SILVER => self.item_modal.repair_silver_input = text.to_string(),
            FIELD_ITEM_MOD_VAL => self.item_modal.mod_val_input = text.to_string(),
            FIELD_ITEM_PAY_GOLD => self.item_modal.pay_gold = text.to_string(),
            FIELD_ITEM_PAY_SILVER => self.item_modal.pay_silver = text.to_string(),
            FIELD_ITEM_PAY_COPPER => self.item_modal.pay_copper = text.to_string(),
            _ => return false,
        }
        true
    }
}

/// Actions emitted by `Przedmioty` and applied in Phase 3.
#[derive(Debug, Clone)]
pub enum InventoryUiAction {
    Command(GameCommand),
    ToggleExpand(u64),
    StartDrag {
        item_id: u64,
        from_location: ItemLocation,
        is_wearable: bool,
        start_x: f32,
        start_y: f32,
    },
    ActivateDrag,
    FinishClick(u64),
    FinishDrop {
        dragged_id: u64,
        from_location: ItemLocation,
        target_item: Option<u64>,
        target_section: Option<ItemLocation>,
    },
    CancelDrag,
    OpenSplitModal(u64),
    CloseSplitModal,
    SetSplitAmount(u32),
    ConfirmSplit,
    OpenCreateCategoryModal,
    OpenRenameCategoryModal(u64),
    OpenLimitModal(ItemLocation),
    CloseCategoryModal,
    ToggleCategoryUnlimited,
    ConfirmCategoryModal,
    OpenNewItemModal,
    OpenEditItemModal(u64),
    CloseItemModal,
    SetItemCategory(usize),
    SetItemArmorTier(usize),
    SetItemContainerKind(usize),
    SetItemModStat(usize),
    ToggleItemPockets,
    ToggleItemWillPay,
    AddItemDraftModifier,
    RemoveItemDraftModifier(usize),
    ConfirmItemModal,
}

struct FormattedInvCard {
    slot_idx: usize,
    id: u64,
    name: String,
    qty_badge: String,
    category_label: &'static str,
    category_tone: Tone,
    space_label: String,
    description_bullets: Vec<String>,
    modifier_chips: Vec<String>,
    location: ItemLocation,
    is_wearable: bool,
    is_worn: bool,
    can_split: bool,
    merge_target_peer: Option<u64>,
    merge_label: String,
    is_consumable: bool,
    is_repair_kit: bool,
    prev_id: Option<u64>,
    next_id: Option<u64>,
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

/// Pre-formatted strings rebuilt in Phase 1 so Phase 2 borrows immutably (`ADR-005`).
#[derive(Default)]
pub struct InventoryScreenStrings {
    pub economy: EconomyBarStrings,
    armor_slots_badge: String,
    armor_hp_summary: String,
    armor_damaged: bool,
    armor_repair_btn_label: String,
    pockets_badge: Option<(String, Tone)>,
    worn_items: Vec<FormattedInvCard>,
    sections: Vec<FormattedSection>,
    custom_destinations: Vec<(u64, String, usize)>,
    quiver_visible: bool,
    split_keep_label: String,
    split_new_label: String,
    split_amount_text: String,
    item_draft_mods: Vec<String>,
    drag_ghost_label: String,
}

fn format_compact_f64(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn item_tone(cat: ItemCategory) -> Tone {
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

fn build_card(
    engine: &GameEngine,
    item: &InventoryItem,
    slot_idx: usize,
    prev_id: Option<u64>,
    next_id: Option<u64>,
) -> FormattedInvCard {
    let peers = engine.mergeable_peer_ids(item.id);
    let merge_target_peer = peers.first().copied();
    let merge_label = if item.is_repair_kit() {
        format!("Połącz (+{} zest.)", peers.len())
    } else {
        format!("Połącz (+{})", peers.len())
    };
    let qty_badge = if let Some(silver) = item.repair_kit_silver {
        format!("{silver} Ag")
    } else {
        format!("x{}", item.quantity)
    };
    let space_label = if item.location == ItemLocation::Worn {
        if item.armor_tier.is_some() {
            "1 slot zbroi".to_string()
        } else {
            "Założone (0 wagi)".to_string()
        }
    } else {
        format!("Masa: {}", format_compact_f64(item.total_space()))
    };
    let description_bullets = item
        .description
        .split("||")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let modifier_chips = item
        .modifiers
        .iter()
        .map(|m| {
            let sign = if m.value >= 0.0 { "+" } else { "" };
            format!("{:?}: {sign}{}", m.stat, format_compact_f64(m.value))
        })
        .collect();

    FormattedInvCard {
        slot_idx,
        id: item.id,
        name: item.name.clone(),
        qty_badge,
        category_label: item.category.display_name(),
        category_tone: item_tone(item.category),
        space_label,
        description_bullets,
        modifier_chips,
        location: item.location,
        is_wearable: item.is_wearable(),
        is_worn: item.location == ItemLocation::Worn,
        can_split: item.can_split(),
        merge_target_peer,
        merge_label,
        is_consumable: item.consumable.is_some(),
        is_repair_kit: item.is_repair_kit(),
        prev_id,
        next_id,
    }
}

impl InventoryScreenStrings {
    pub fn rebuild(&mut self, engine: &GameEngine, ui: &InventoryScreenState) {
        self.economy.rebuild(engine);
        let armor = engine.armor_snapshot();
        let spaces = engine.inventory_spaces();

        self.armor_slots_badge = format!("Zbroja: {} / {}", armor.worn_slots, armor.max_slots);
        self.armor_hp_summary = format!(
            "Pula HP: {} / {} · Redukcja: {} · Naprawa: {} Ag",
            armor.armor_current_hp,
            armor.armor_max_hp,
            armor.total_reduction,
            armor.full_repair_cost_silver
        );
        self.armor_damaged = armor.armor_damage_taken > 0;
        self.armor_repair_btn_label =
            format!("Napraw zbroję ({} Ag)", armor.full_repair_cost_silver);

        self.pockets_badge = if spaces.pockets_in_quick {
            Some(("Kieszenie: +5 Podręczne".to_string(), Tone::Teal))
        } else if spaces.pockets_in_backpack {
            Some(("Kieszenie: +5 Plecak (w zbroi)".to_string(), Tone::Amber))
        } else {
            None
        };

        self.quiver_visible = spaces.quiver.visible;
        self.custom_destinations = engine
            .custom_categories
            .iter()
            .enumerate()
            .take(MAX_CUSTOM_CATS)
            .map(|(idx, c)| (c.id, c.name.clone(), idx))
            .collect();

        let mut next_slot = 0usize;
        let mut collect_loc = |loc: ItemLocation| -> Vec<FormattedInvCard> {
            let ids: Vec<u64> = engine
                .inventory
                .iter()
                .filter(|i| i.location == loc)
                .map(|i| i.id)
                .collect();
            let mut out = Vec::new();
            for (pos, id) in ids.iter().enumerate() {
                if next_slot >= MAX_INV_SLOTS {
                    break;
                }
                if let Some(item) = engine.inventory.iter().find(|i| i.id == *id) {
                    let prev_id = if pos > 0 { Some(ids[pos - 1]) } else { None };
                    let next_id = ids.get(pos + 1).copied();
                    out.push(build_card(engine, item, next_slot, prev_id, next_id));
                    next_slot += 1;
                }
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
                has_duplicates: engine.section_has_mergeable_duplicates(loc),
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
                Some(c_idx),
                c_items,
            ));
        }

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

        self.item_draft_mods = ui
            .item_modal
            .modifiers
            .iter()
            .map(|m| {
                let sign = if m.value >= 0.0 { "+" } else { "" };
                format!("{:?} {sign}{}", m.stat, format_compact_f64(m.value))
            })
            .collect();

        self.drag_ghost_label = ui
            .drag
            .as_ref()
            .and_then(|d| engine.inventory.iter().find(|i| i.id == d.item_id))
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
    hovered_item: Option<(u64, &'render str)>,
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
    let content_width = if ctx.input.width >= WIDE_LAYOUT_THRESHOLD {
        Sizing::Percent(CENTERED_CONTENT_FRAC)
    } else {
        grow!()
    };

    let mut tracker = DragHoverTracker::default();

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
        col.id(clay.id("inv-screen-col"))
            .layout()
            .width(content_width)
            .child_gap(t.space_lg)
            .direction(LayoutDirection::TopToBottom)
            .end();

        clay.with(&col, |clay| {
            let mut eco_cmds = Vec::new();
            render_economy_bar(clay, ctx, engine, &strings.economy, &mut eco_cmds);
            for c in eco_cmds {
                actions_out.push(InventoryUiAction::Command(c));
            }

            // Header action bar
            ui_row_center(clay, t.space_sm, |clay| {
                ui_grow(clay, |clay| {
                    ui_row_center(clay, t.space_sm, |clay| {
                        ui_text_nowrap(
                            clay,
                            "EKWIPUNEK I WYPOSAŻENIE",
                            FONT_SANS_BOLD,
                            t.font_md,
                            t.palette(Tone::Sky).text,
                        );
                        ui_text_nowrap(
                            clay,
                            "(przeciągnij przedmiot, aby przenieść lub zamienić)",
                            FONT_SANS,
                            t.font_2xs,
                            t.text_muted,
                        );
                    });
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
                target_item: tracker.hovered_item.map(|(id, _)| id),
                target_section: tracker.hovered_section.map(|(loc, _)| loc),
            });
        } else {
            actions_out.push(InventoryUiAction::FinishClick(drag.item_id));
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
    let (hint_text, hint_tone): (&'render str, Tone) =
        if let Some((_, target_name)) = tracker.hovered_item {
            (target_name, Tone::Emerald)
        } else if let Some((loc, sec_title)) = tracker.hovered_section {
            if loc == drag.from_location {
                ("", Tone::Primary)
            } else if loc == ItemLocation::Worn {
                if drag.is_wearable {
                    ("Załóż na siebie", Tone::Sky)
                } else {
                    ("Nie można założyć", Tone::Rose)
                }
            } else {
                (sec_title, Tone::Amber)
            }
        } else {
            ("", Tone::Primary)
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
            let prefix = if tracker.hovered_item.is_some() {
                "⇄"
            } else {
                "→"
            };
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
        ui_row_center(clay, t.space_sm, |clay| {
            ui_grow(clay, |clay| {
                ui_section_header(
                    clay,
                    ctx,
                    &SectionHeaderConfig {
                        id: "inv-worn-hdr",
                        title: "NA SOBIE (UBRANIE I OPORZĄDZENIE)",
                        subtitle: Some(
                            "Założona zbroja, ubranie, plecak (max 1), kołczan (max 1) i pasek (max 1) — bez wagi",
                        ),
                        badge: Some((strings.armor_slots_badge.as_str(), Tone::Sky)),
                        tone: Some(Tone::Sky),
                    },
                );
            });
            if strings.armor_damaged
                && ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Solid(Tone::Emerald),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new("inv-repair-coins-btn", "button")),
                        ..ButtonConfig::new(
                            "inv-repair-coins-btn",
                            strings.armor_repair_btn_label.as_str(),
                        )
                    },
                )
            {
                actions_out.push(InventoryUiAction::Command(
                    GameCommand::RepairFullArmorWithCoins,
                ));
            }
        });

        ui_row_center(clay, t.space_sm, |clay| {
            ui_text_nowrap(
                clay,
                strings.armor_hp_summary.as_str(),
                FONT_MONO,
                t.font_xs,
                t.text_secondary,
            );
            if let Some((badge, tone)) = &strings.pockets_badge {
                render_tag_pill(clay, ctx, badge.as_str(), *tone);
            }
        });

        if strings.worn_items.is_empty() {
            ui_text(
                clay,
                "Nic nie jest założone. Przeciągnij tu zbroję/ubranie/pojemnik lub kliknij „Załóż”.",
                FONT_SANS,
                t.font_xs,
                t.text_muted,
            );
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
                    render_tag_pill(
                        clay,
                        ctx,
                        section.space_label.as_str(),
                        if section.over_capacity {
                            Tone::Rose
                        } else {
                            section.tone
                        },
                    );
                });
            });

            // Merge all duplicates button (only when compatible duplicates exist)
            if section.has_duplicates {
                let btn_id = match section.location {
                    ItemLocation::Equipped => "inv-mrg-all-eq",
                    ItemLocation::Backpack => "inv-mrg-all-bp",
                    ItemLocation::Back => "inv-mrg-all-bk",
                    ItemLocation::Quiver => "inv-mrg-all-qv",
                    ItemLocation::Stash => "inv-mrg-all-st",
                    ItemLocation::Custom { .. } => section
                        .custom_slot_idx
                        .map_or("inv-mrg-all-st", |ci| CUSTOM_CAT_MERGE_IDS[ci]),
                    ItemLocation::Worn => "inv-mrg-all-st",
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

fn render_item_card<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    card: &'render FormattedInvCard,
    ui: &'render InventoryScreenState,
    strings: &'render InventoryScreenStrings,
    tracker: &mut DragHoverTracker<'render>,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    let t = ctx.theme;
    let expanded = ui.expanded_item_ids.contains(&card.id);
    let hdr_str = INV_ITEM_HDR_IDS[card.slot_idx];
    let card_box_id = clay.id_index("inv-card", card.slot_idx as u32 + 1);

    let is_drag_source = ui
        .drag
        .as_ref()
        .is_some_and(|d| d.active && d.item_id == card.id);
    let is_other_drag_hover = ui
        .drag
        .as_ref()
        .is_some_and(|d| d.item_id != card.id && clay.pointer_over(card_box_id));
    if is_other_drag_hover {
        tracker.hovered_item = Some((card.id, card.name.as_str()));
    }
    let highlight_swap = ui.drag.as_ref().is_some_and(|d| d.active) && is_other_drag_hover;

    let mut box_decl = Declaration::new();
    box_decl
        .id(card_box_id)
        .layout()
        .width(grow!())
        .direction(LayoutDirection::TopToBottom)
        .end()
        .border()
        .color(if highlight_swap {
            t.palette(Tone::Emerald).border
        } else if is_drag_source {
            t.palette(Tone::Primary).border
        } else if card.is_worn {
            t.palette(Tone::Sky).border
        } else if expanded {
            t.palette(Tone::Amber).border
        } else {
            t.border_subtle
        })
        .all_directions(if highlight_swap || is_drag_source {
            t.border_thick
        } else {
            t.border_thin
        })
        .end()
        .background_color(t.bg_sunken);

    clay.with(&box_decl, |clay| {
        let hdr_id = clay.id(hdr_str);
        ctx.register_meta(hdr_id, Some(ElementMeta::new(hdr_str, "button")));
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
            .background_color(if highlight_swap {
                t.palette(Tone::Emerald).bg_subtle
            } else if is_drag_source {
                t.palette(Tone::Primary).bg_subtle
            } else if hovered {
                t.row_hover
            } else {
                t.bg_elevated
            });

        let mut start_drag = false;
        clay.with(&hdr, |clay| {
            if interactive && clay.hovered() && ctx.input.pressed && ui.drag.is_none() {
                start_drag = true;
            }
            ui_text_nowrap(clay, "⠿", FONT_MONO, t.font_xs, t.text_muted);
            ui_text_nowrap(
                clay,
                if expanded { "▼" } else { "▶" },
                FONT_MONO,
                t.font_2xs,
                t.palette(Tone::Amber).text,
            );
            ui_grow(clay, |clay| {
                ui_row_center(clay, t.space_xs, |clay| {
                    ui_text_nowrap(clay, card.name.as_str(), FONT_SANS_BOLD, t.font_sm, t.text_primary);
                    render_tag_pill(clay, ctx, card.qty_badge.as_str(), Tone::Amber);
                    render_tag_pill(clay, ctx, card.category_label, card.category_tone);
                });
            });
            ui_text_nowrap(
                clay,
                card.space_label.as_str(),
                FONT_MONO,
                t.font_2xs,
                t.text_secondary,
            );
        });
        if start_drag {
            actions_out.push(InventoryUiAction::StartDrag {
                item_id: card.id,
                from_location: card.location,
                is_wearable: card.is_wearable,
                start_x: ctx.input.mouse_x,
                start_y: ctx.input.mouse_y,
            });
        }

        if expanded {
            let mut body = Declaration::new();
            body.id(clay.id_index("inv-card-body", card.slot_idx as u32 + 1))
                .layout()
                .width(grow!())
                .padding(Padding::all(t.space_sm))
                .child_gap(t.space_xs)
                .direction(LayoutDirection::TopToBottom)
                .end()
                .border()
                .color(t.border_subtle)
                .top(t.border_thin)
                .end();

            clay.with(&body, |clay| {
                for b in &card.description_bullets {
                    ui_text(clay, b.as_str(), FONT_SANS, t.font_xs, t.text_secondary);
                }

                if !card.modifier_chips.is_empty() {
                    ui_row(clay, t.space_2xs, |clay| {
                        for chip in &card.modifier_chips {
                            render_tag_pill(clay, ctx, chip.as_str(), Tone::Amber);
                        }
                    });
                }

                // Primary action row: Equip/Unequip, Split, Merge, Use/Repair, Reorder, Edit, Drop
                ui_row_center(clay, t.space_xs, |clay| {
                    if card.is_worn {
                        if ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Subtle(Tone::Amber),
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new(INV_EQUIP_IDS[card.slot_idx], "button")),
                                ..ButtonConfig::new(INV_EQUIP_IDS[card.slot_idx], "Zdejmij")
                            },
                        ) {
                            actions_out.push(InventoryUiAction::Command(
                                GameCommand::UnequipItem { id: card.id },
                            ));
                        }
                    } else if card.is_wearable
                        && ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Solid(Tone::Sky),
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new(INV_EQUIP_IDS[card.slot_idx], "button")),
                                ..ButtonConfig::new(INV_EQUIP_IDS[card.slot_idx], "Załóż")
                            },
                        )
                    {
                        actions_out.push(InventoryUiAction::Command(GameCommand::EquipItem {
                            id: card.id,
                        }));
                    }

                    if card.can_split
                        && ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Subtle(Tone::Primary),
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new(INV_SPLIT_IDS[card.slot_idx], "button")),
                                ..ButtonConfig::new(INV_SPLIT_IDS[card.slot_idx], "Podziel")
                            },
                        )
                    {
                        actions_out.push(InventoryUiAction::OpenSplitModal(card.id));
                    }

                    if let Some(peer_id) = card.merge_target_peer
                        && ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Solid(Tone::Emerald),
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new(INV_MERGE_IDS[card.slot_idx], "button")),
                                ..ButtonConfig::new(
                                    INV_MERGE_IDS[card.slot_idx],
                                    card.merge_label.as_str(),
                                )
                            },
                        )
                    {
                        actions_out.push(InventoryUiAction::Command(GameCommand::MergeItems {
                            target_id: card.id,
                            source_id: peer_id,
                        }));
                    }

                    if card.is_repair_kit
                        && strings.armor_damaged
                        && ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Solid(Tone::Amber),
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new(INV_USE_IDS[card.slot_idx], "button")),
                                ..ButtonConfig::new(INV_USE_IDS[card.slot_idx], "Napraw zbroję")
                            },
                        )
                    {
                        actions_out.push(InventoryUiAction::Command(
                            GameCommand::RepairFullArmorWithKit { kit_id: card.id },
                        ));
                    } else if card.is_consumable
                        && ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Solid(Tone::Emerald),
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new(INV_USE_IDS[card.slot_idx], "button")),
                                ..ButtonConfig::new(INV_USE_IDS[card.slot_idx], "Użyj")
                            },
                        )
                    {
                        actions_out.push(InventoryUiAction::Command(GameCommand::UseItem {
                            id: card.id,
                            heal_override: None,
                        }));
                    }

                    if let Some(prev) = card.prev_id
                        && ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Ghost,
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new(INV_UP_IDS[card.slot_idx], "button")),
                                ..ButtonConfig::new(INV_UP_IDS[card.slot_idx], "▲")
                            },
                        )
                    {
                        actions_out.push(InventoryUiAction::Command(GameCommand::SwapItems {
                            first_id: card.id,
                            second_id: prev,
                        }));
                    }

                    if let Some(next) = card.next_id
                        && ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Ghost,
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new(INV_DN_IDS[card.slot_idx], "button")),
                                ..ButtonConfig::new(INV_DN_IDS[card.slot_idx], "▼")
                            },
                        )
                    {
                        actions_out.push(InventoryUiAction::Command(GameCommand::SwapItems {
                            first_id: card.id,
                            second_id: next,
                        }));
                    }

                    if ui_button(
                        clay,
                        ctx,
                        &ButtonConfig {
                            style: ButtonStyle::Outline(Tone::Sky),
                            size: ButtonSize::Sm,
                            meta: Some(ElementMeta::new(INV_EDIT_IDS[card.slot_idx], "button")),
                            ..ButtonConfig::new(INV_EDIT_IDS[card.slot_idx], "Edytuj")
                        },
                    ) {
                        actions_out.push(InventoryUiAction::OpenEditItemModal(card.id));
                    }

                    if ui_button(
                        clay,
                        ctx,
                        &ButtonConfig {
                            style: ButtonStyle::Subtle(Tone::Rose),
                            size: ButtonSize::Sm,
                            meta: Some(ElementMeta::new(INV_DEL_IDS[card.slot_idx], "button")),
                            ..ButtonConfig::new(INV_DEL_IDS[card.slot_idx], "Wyrzuć")
                        },
                    ) {
                        actions_out.push(InventoryUiAction::Command(GameCommand::RemoveItem {
                            id: card.id,
                        }));
                    }
                });

                // Move-to-section strip (0 AP!)
                ui_row_center(clay, t.space_2xs, |clay| {
                    ui_text_nowrap(clay, "Przenieś:", FONT_SANS, t.font_2xs, t.text_muted);
                    let built_in_moves: [(ItemLocation, &str, &'static str); 5] = [
                        (ItemLocation::Equipped, "Podręczne", INV_MV_EQ_IDS[card.slot_idx]),
                        (ItemLocation::Backpack, "Plecak", INV_MV_BP_IDS[card.slot_idx]),
                        (ItemLocation::Back, "Plecy", INV_MV_BK_IDS[card.slot_idx]),
                        (ItemLocation::Quiver, "Kołczan", INV_MV_QV_IDS[card.slot_idx]),
                        (ItemLocation::Stash, "Schowek", INV_MV_ST_IDS[card.slot_idx]),
                    ];
                    for (dest, label, btn_id) in built_in_moves {
                        if dest == card.location {
                            continue;
                        }
                        if dest == ItemLocation::Quiver && !strings.quiver_visible {
                            continue;
                        }
                        if ui_button(
                            clay,
                            ctx,
                            &ButtonConfig {
                                style: ButtonStyle::Outline(Tone::Neutral),
                                size: ButtonSize::Sm,
                                meta: Some(ElementMeta::new(btn_id, "button")),
                                ..ButtonConfig::new(btn_id, label)
                            },
                        ) {
                            actions_out.push(InventoryUiAction::Command(GameCommand::MoveItem {
                                id: card.id,
                                destination: dest,
                            }));
                        }
                    }
                    for (cid, cname, cidx) in &strings.custom_destinations {
                        let dest = ItemLocation::Custom { id: *cid };
                        if dest == card.location {
                            continue;
                        }
                        let btn_idx = (card.slot_idx as u32 + 1) * 32 + (*cidx as u32 + 1);
                        if render_indexed_move_btn(clay, ctx, btn_idx, cname.as_str()) {
                            actions_out.push(InventoryUiAction::Command(GameCommand::MoveItem {
                                id: card.id,
                                destination: dest,
                            }));
                        }
                    }
                });
            });
        }
    });
}

fn render_indexed_move_btn<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &UiContext<'render>,
    index: u32,
    label: &'render str,
) -> bool {
    let t = ctx.theme;
    let pal = t.palette(Tone::Purple);
    let id = clay.id_index("inv-mvcat", index);
    let interactive = ctx.can_interact(true);
    let hovered = interactive && clay.pointer_over(id);

    let mut decl = Declaration::new();
    decl.id(id)
        .layout()
        .padding(Padding::new(t.space_sm, t.space_sm, t.space_2xs, t.space_2xs))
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
        .background_color(if hovered { pal.bg_subtle } else { t.bg_elevated });

    let mut clicked = false;
    clay.with(&decl, |clay| {
        if interactive && clay.hovered() && ctx.input.pressed {
            clicked = true;
        }
        ui_text_nowrap(clay, label, FONT_SANS_BOLD, t.font_xs, pal.text_bright);
    });
    clicked
}

/// Renders active Inventory modals (Split, Custom Category/Limit, Item Editor) in the overlay pass.
#[allow(clippy::too_many_arguments)]
pub fn render_inventory_modals<'clay: 'render, 'render>(
    clay: &mut ClayLayoutScope<'clay, 'render, (), ()>,
    ctx: &mut UiContext<'render>,
    ui: &'render InventoryScreenState,
    strings: &'render InventoryScreenStrings,
    split_slider: &mut SliderState,
    item_controls: &mut ItemModalControls,
    actions_out: &mut Vec<InventoryUiAction>,
) {
    render_split_modal(clay, ctx, ui, strings, split_slider, actions_out);
    render_category_modal(clay, ctx, ui, actions_out);
    render_item_editor_modal(clay, ctx, ui, strings, item_controls, actions_out);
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
                "Podziel zestaw naprawczy (srebro)"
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
                    render_tag_pill(clay, ctx, strings.split_keep_label.as_str(), Tone::Neutral);
                });
                render_tag_pill(clay, ctx, strings.split_new_label.as_str(), Tone::Primary);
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
                        label: "Bez limitu miejsca (domyślnie)",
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
            size: ModalSize::Lg,
            tone: Tone::Amber,
            backdrop_meta: Some(ElementMeta::new("inv-item-backdrop", "presentation")),
            dialog_meta: Some(ElementMeta::new("inv-item-dialog", "dialog")),
            close_meta: Some(ElementMeta::new("inv-item-close", "button")),
        },
        |clay, ctx| {
            ui_row_center(clay, t.space_md, |clay| {
                ui_grow(clay, |clay| {
                    ui_col(clay, t.space_2xs, |clay| {
                        ui_text_nowrap(clay, "Nazwa", FONT_SANS_BOLD, t.font_xs, t.text_secondary);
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
                    ui_col(clay, t.space_2xs, |clay| {
                        ui_text_nowrap(clay, "Kategoria", FONT_SANS_BOLD, t.font_xs, t.text_secondary);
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

            ui_col(clay, t.space_2xs, |clay| {
                ui_text_nowrap(clay, "Opis", FONT_SANS_BOLD, t.font_xs, t.text_secondary);
                let _ = ui_text_area(
                    clay,
                    ctx,
                    &TextAreaConfig {
                        rows: DESC_ROWS,
                        meta: Some(ElementMeta::new(FIELD_ITEM_DESC, "textbox")),
                        ..TextAreaConfig::new(
                            FIELD_ITEM_DESC,
                            im.description.as_str(),
                            "Opis przedmiotu (opcjonalny)...",
                        )
                    },
                );
            });

            ui_row_center(clay, t.space_md, |clay| {
                if cat != ItemCategory::RepairKit {
                    ui_col(clay, t.space_2xs, |clay| {
                        ui_text_nowrap(clay, "Masa (1 szt.)", FONT_SANS_BOLD, t.font_xs, t.text_secondary);
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                width: fixed!(SMALL_INPUT_W),
                                font_id: FONT_MONO,
                                meta: Some(ElementMeta::new(FIELD_ITEM_SPACE, "textbox")),
                                ..TextInputConfig::new(
                                    FIELD_ITEM_SPACE,
                                    im.space_input.as_str(),
                                    "1",
                                )
                            },
                        );
                    });
                    ui_col(clay, t.space_2xs, |clay| {
                        ui_text_nowrap(clay, "Ilość", FONT_SANS_BOLD, t.font_xs, t.text_secondary);
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                width: fixed!(SMALL_INPUT_W),
                                font_id: FONT_MONO,
                                meta: Some(ElementMeta::new(FIELD_ITEM_QTY, "textbox")),
                                ..TextInputConfig::new(
                                    FIELD_ITEM_QTY,
                                    im.quantity_input.as_str(),
                                    "1",
                                )
                            },
                        );
                    });
                }

                if cat == ItemCategory::Armor {
                    ui_grow(clay, |clay| {
                        ui_col(clay, t.space_2xs, |clay| {
                            ui_text_nowrap(clay, "Typ zbroi", FONT_SANS_BOLD, t.font_xs, t.text_secondary);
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
                    });
                } else if cat == ItemCategory::Container {
                    ui_grow(clay, |clay| {
                        ui_col(clay, t.space_2xs, |clay| {
                            ui_text_nowrap(clay, "Rodzaj pojemnika", FONT_SANS_BOLD, t.font_xs, t.text_secondary);
                            if let Some(picked) = ui_select(
                                clay,
                                ctx,
                                &SelectConfig {
                                    id: "ie-cont-select",
                                    options: &CONTAINER_KIND_OPTS,
                                    selected: im.container_kind_idx,
                                    width: grow!(),
                                    disabled: false,
                                    meta: Some(ElementMeta::new("ie-cont-select", "combobox")),
                                },
                                &mut controls.container_select,
                            ) {
                                body_actions.push(InventoryUiAction::SetItemContainerKind(picked));
                            }
                        });
                    });
                } else if cat == ItemCategory::RepairKit {
                    ui_col(clay, t.space_2xs, |clay| {
                        ui_text_nowrap(
                            clay,
                            "Budżet napraw (Ag)",
                            FONT_SANS_BOLD,
                            t.font_xs,
                            t.palette(Tone::Amber).text,
                        );
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                width: fixed!(SMALL_INPUT_W),
                                font_id: FONT_MONO,
                                meta: Some(ElementMeta::new(FIELD_ITEM_REPAIR_SILVER, "textbox")),
                                ..TextInputConfig::new(
                                    FIELD_ITEM_REPAIR_SILVER,
                                    im.repair_silver_input.as_str(),
                                    "50",
                                )
                            },
                        );
                    });
                }
            });

            if cat == ItemCategory::Clothing
                && ui_checkbox(
                    clay,
                    ctx,
                    &CheckboxConfig {
                        id: "ie-pockets-chk",
                        label: "Z kieszeniami (+5 Podręczne lub +5 Plecak w zbroi)",
                        checked: im.has_pockets,
                        disabled: false,
                        tone: Tone::Teal,
                        meta: Some(ElementMeta::new("ie-pockets-chk", "checkbox")),
                    },
                )
            {
                body_actions.push(InventoryUiAction::ToggleItemPockets);
            }

            // Stat modifiers section
            ui_divider(clay, ctx, "ie-mod-div");
            ui_text_nowrap(
                clay,
                "Modyfikatory (aktywne w Podręcznych i Na sobie)",
                FONT_SANS_BOLD,
                t.font_xs,
                t.palette(Tone::Amber).text,
            );
            ui_row_center(clay, t.space_xs, |clay| {
                ui_grow(clay, |clay| {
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
                let _ = ui_text_input(
                    clay,
                    ctx,
                    &TextInputConfig {
                        width: fixed!(SMALL_INPUT_W),
                        font_id: FONT_MONO,
                        meta: Some(ElementMeta::new(FIELD_ITEM_MOD_VAL, "textbox")),
                        ..TextInputConfig::new(FIELD_ITEM_MOD_VAL, im.mod_val_input.as_str(), "1")
                    },
                );
                if ui_button(
                    clay,
                    ctx,
                    &ButtonConfig {
                        style: ButtonStyle::Subtle(Tone::Amber),
                        size: ButtonSize::Sm,
                        meta: Some(ElementMeta::new("ie-mod-add-btn", "button")),
                        ..ButtonConfig::new("ie-mod-add-btn", "+ Dodaj")
                    },
                ) {
                    body_actions.push(InventoryUiAction::AddItemDraftModifier);
                }
            });

            if !strings.item_draft_mods.is_empty() {
                ui_row_center(clay, t.space_xs, |clay| {
                    for (m_idx, label) in strings.item_draft_mods.iter().enumerate() {
                        render_tag_pill(clay, ctx, label.as_str(), Tone::Amber);
                        if m_idx == strings.item_draft_mods.len() - 1
                            && ui_button(
                                clay,
                                ctx,
                                &ButtonConfig {
                                    style: ButtonStyle::Ghost,
                                    size: ButtonSize::Sm,
                                    meta: Some(ElementMeta::new("ie-mod-rm-last", "button")),
                                    ..ButtonConfig::new("ie-mod-rm-last", "×")
                                },
                            )
                        {
                            body_actions.push(InventoryUiAction::RemoveItemDraftModifier(m_idx));
                        }
                    }
                });
            }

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
                    ui_row_center(clay, t.space_sm, |clay| {
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                width: fixed!(SMALL_INPUT_W),
                                font_id: FONT_MONO,
                                meta: Some(ElementMeta::new(FIELD_ITEM_PAY_GOLD, "textbox")),
                                ..TextInputConfig::new(FIELD_ITEM_PAY_GOLD, im.pay_gold.as_str(), "Au")
                            },
                        );
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                width: fixed!(SMALL_INPUT_W),
                                font_id: FONT_MONO,
                                meta: Some(ElementMeta::new(FIELD_ITEM_PAY_SILVER, "textbox")),
                                ..TextInputConfig::new(FIELD_ITEM_PAY_SILVER, im.pay_silver.as_str(), "Ag")
                            },
                        );
                        let _ = ui_text_input(
                            clay,
                            ctx,
                            &TextInputConfig {
                                width: fixed!(SMALL_INPUT_W),
                                font_id: FONT_MONO,
                                meta: Some(ElementMeta::new(FIELD_ITEM_PAY_COPPER, "textbox")),
                                ..TextInputConfig::new(FIELD_ITEM_PAY_COPPER, im.pay_copper.as_str(), "Cu")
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
