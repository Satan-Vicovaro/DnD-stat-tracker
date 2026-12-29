use serde::{Deserialize, Serialize};

use crate::stats::Modifier;

/// Top-level shop tabs (5 tabs total, with subcategories displayed inside each tab).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShopTab {
    All,
    Weapons,
    Protection,
    Gear,
    ConsumablesAndMagic,
}

impl ShopTab {
    pub const ALL: [ShopTab; 5] = [
        ShopTab::All,
        ShopTab::Weapons,
        ShopTab::Protection,
        ShopTab::Gear,
        ShopTab::ConsumablesAndMagic,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            ShopTab::All => "Wszystkie",
            ShopTab::Weapons => "Broń",
            ShopTab::Protection => "Ochrona",
            ShopTab::Gear => "Ekwipunek",
            ShopTab::ConsumablesAndMagic => "Zużywalne i Magia",
        }
    }

    pub fn subcategories(self) -> &'static [ItemCategory] {
        match self {
            ShopTab::All => ItemCategory::SHOP_ORDER,
            ShopTab::Weapons => &[
                ItemCategory::Melee,
                ItemCategory::Ranged,
                ItemCategory::Ammo,
            ],
            ShopTab::Protection => &[ItemCategory::Shield, ItemCategory::Armor],
            ShopTab::Gear => &[
                ItemCategory::Clothing,
                ItemCategory::Container,
                ItemCategory::RepairKit,
            ],
            ShopTab::ConsumablesAndMagic => &[
                ItemCategory::Consumable,
                ItemCategory::Supply,
                ItemCategory::MagicStone,
            ],
        }
    }
}

/// Typed item category replacing legacy string-matching heuristics (`"tarcza"`, `"ubrani"`, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemCategory {
    Melee,
    Ranged,
    Ammo,
    Shield,
    Armor,
    Clothing,
    Container,
    RepairKit,
    Consumable,
    Supply,
    MagicStone,
    Misc,
}

impl ItemCategory {
    pub const ALL: [ItemCategory; 12] = [
        ItemCategory::Melee,
        ItemCategory::Ranged,
        ItemCategory::Ammo,
        ItemCategory::Shield,
        ItemCategory::Armor,
        ItemCategory::Clothing,
        ItemCategory::Container,
        ItemCategory::RepairKit,
        ItemCategory::Consumable,
        ItemCategory::Supply,
        ItemCategory::MagicStone,
        ItemCategory::Misc,
    ];

    pub const SHOP_ORDER: &'static [ItemCategory] = &[
        ItemCategory::Melee,
        ItemCategory::Ranged,
        ItemCategory::Ammo,
        ItemCategory::Shield,
        ItemCategory::Armor,
        ItemCategory::Clothing,
        ItemCategory::Container,
        ItemCategory::RepairKit,
        ItemCategory::Consumable,
        ItemCategory::Supply,
        ItemCategory::MagicStone,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            ItemCategory::Melee => "Broń biała",
            ItemCategory::Ranged => "Broń zasięgowa",
            ItemCategory::Ammo => "Amunicja",
            ItemCategory::Shield => "Tarcze",
            ItemCategory::Armor => "Zbroje",
            ItemCategory::Clothing => "Ubrania",
            ItemCategory::Container => "Pojemniki i Paski",
            ItemCategory::RepairKit => "Naprawa",
            ItemCategory::Consumable => "Medykamenty i Mikstury",
            ItemCategory::Supply => "Zaopatrzenie",
            ItemCategory::MagicStone => "Kamienie magiczne",
            ItemCategory::Misc => "Inne",
        }
    }

    pub fn shop_tab(self) -> ShopTab {
        match self {
            ItemCategory::Melee | ItemCategory::Ranged | ItemCategory::Ammo => ShopTab::Weapons,
            ItemCategory::Shield | ItemCategory::Armor => ShopTab::Protection,
            ItemCategory::Clothing | ItemCategory::Container | ItemCategory::RepairKit => {
                ShopTab::Gear
            }
            ItemCategory::Consumable
            | ItemCategory::Supply
            | ItemCategory::MagicStone
            | ItemCategory::Misc => ShopTab::ConsumablesAndMagic,
        }
    }

    pub fn has_combat_actions(self) -> bool {
        matches!(
            self,
            ItemCategory::Melee | ItemCategory::Ranged | ItemCategory::Shield | ItemCategory::Ammo
        )
    }
}

/// Reworked armor tier (`ADR-007` & `GAME_RULES_REFERENCE §5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArmorTier {
    Leather,
    HalfPlate,
    Plate,
    Steel,
}

/// Flat per-fragment stats for an [`ArmorTier`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ArmorTierStats {
    pub hp_per_fragment: i32,
    pub reduction_per_fragment: i32,
    pub defense_penalty: f64,
    pub ap_penalty: f64,
    pub stamina_penalty: f64,
    pub movement_penalty: f64,
}

impl ArmorTier {
    pub const ALL: [ArmorTier; 4] = [
        ArmorTier::Leather,
        ArmorTier::HalfPlate,
        ArmorTier::Plate,
        ArmorTier::Steel,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            ArmorTier::Leather => "Skórzana",
            ArmorTier::HalfPlate => "Półpłytowa",
            ArmorTier::Plate => "Płytowa",
            ArmorTier::Steel => "Stalowa",
        }
    }

    /// Flat per-fragment stats from `ADR-007` (no level scaling; 1 slot per fragment).
    pub const fn stats(self) -> ArmorTierStats {
        match self {
            ArmorTier::Leather => ArmorTierStats {
                hp_per_fragment: 5,
                reduction_per_fragment: 0,
                defense_penalty: 0.0,
                ap_penalty: 0.0,
                stamina_penalty: 0.0,
                movement_penalty: 0.0,
            },
            ArmorTier::HalfPlate => ArmorTierStats {
                hp_per_fragment: 5,
                reduction_per_fragment: 1,
                defense_penalty: 0.5,
                ap_penalty: 0.25,
                stamina_penalty: 0.125,
                movement_penalty: 1.0,
            },
            ArmorTier::Plate => ArmorTierStats {
                hp_per_fragment: 5,
                reduction_per_fragment: 3,
                defense_penalty: 1.0,
                ap_penalty: 0.5,
                stamina_penalty: 0.25,
                movement_penalty: 1.5,
            },
            ArmorTier::Steel => ArmorTierStats {
                hp_per_fragment: 5,
                reduction_per_fragment: 5,
                defense_penalty: 2.0,
                ap_penalty: 1.0,
                stamina_penalty: 0.5,
                movement_penalty: 2.0,
            },
        }
    }
}

/// Exclusive container gear kinds worn in `Worn` (`Ubranie i Oporządzenie`).
/// Each kind allows at most **1** active item in `Worn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContainerKind {
    Backpack,
    Quiver,
    Belt,
}

impl ContainerKind {
    pub fn display_name(self) -> &'static str {
        match self {
            ContainerKind::Backpack => "Plecak",
            ContainerKind::Quiver => "Kołczan",
            ContainerKind::Belt => "Pasek",
        }
    }
}

/// Capacity bonus granted while a container item is worn in `ItemLocation::Worn`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ContainerSpec {
    pub kind: ContainerKind,
    pub bonus_space: f64,
}

/// Effect performed when consuming an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ConsumableEffect {
    /// Player rolls dice / enters heal amount at use time (e.g. `Opatrunek`, `Leki`).
    DynamicHeal,
    /// Fixed HP heal amount.
    FixedHeal { amount: i32 },
    /// Generic consumable use (e.g. potions with campaign-defined effects, daily supplies).
    GenericUse,
}

/// Specification for consumable items with charge counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsumableSpec {
    pub effect: ConsumableEffect,
    pub max_uses: u32,
}

/// Weapon / shield / ammo action card displayed in shop, inventory, and combat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionCard {
    #[serde(default)]
    pub card_value: i32,
    pub action_name: String,
    #[serde(default)]
    pub action_cost: f64,
    #[serde(default)]
    pub range: String,
    #[serde(default)]
    pub hit_roll: String,
    #[serde(default)]
    pub damage_roll: String,
    #[serde(default)]
    pub targets: String,
    #[serde(default)]
    pub turn_execution: String,
    #[serde(default)]
    pub description: String,
}

/// Suggested shop price metadata (manual payment override is always supported at purchase).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ItemPrice {
    Free,
    FixedSilver { silver: u32 },
    ApproxSilver { silver: u32 },
    Formula { label: String },
}

impl ItemPrice {
    /// Numeric silver unit price used for pre-filling the payment modal (if available).
    pub fn suggested_unit_silver(&self) -> Option<u32> {
        match self {
            ItemPrice::Free => Some(0),
            ItemPrice::FixedSilver { silver } | ItemPrice::ApproxSilver { silver } => Some(*silver),
            ItemPrice::Formula { .. } => None,
        }
    }

    /// Human-readable price badge shown in the shop list.
    pub fn display_badge(&self) -> String {
        match self {
            ItemPrice::Free => "0 Ag".to_string(),
            ItemPrice::FixedSilver { silver } => format!("{silver} Ag"),
            ItemPrice::ApproxSilver { silver } => format!("~{silver} Ag"),
            ItemPrice::Formula { label } => label.clone(),
        }
    }
}

/// Space bonus granted by pocketed clothing (`Ubranie z kieszeniami`, `+5` space).
pub const CLOTHING_POCKETS_SPACE_BONUS: f64 = 5.0;
/// Cost multiplier (+20%) applied when buying pocketed clothing.
pub const CLOTHING_POCKETS_PRICE_MULT: f64 = 1.2;
/// Cost multiplier (1.5× silver budget `X`) for buying a unified Repair Kit (`ADR-007`).
pub const REPAIR_KIT_COST_MULT: f64 = 1.5;
/// Dynamic carry space per remaining silver of a unified Repair Kit (`ADR-007`).
pub const REPAIR_KIT_SPACE_PER_SILVER: f64 = 0.05;

/// Compute the suggested silver cost for a unified Repair Kit with repair budget `silver_budget`.
pub fn repair_kit_suggested_cost(silver_budget: u32) -> u32 {
    let raw = f64::from(silver_budget) * REPAIR_KIT_COST_MULT;
    (raw + 0.5).floor().max(0.0) as u32
}

/// Compute the suggested silver cost for clothing with optional pockets (`+20%`).
pub fn clothing_suggested_unit_cost(base_silver: u32, with_pockets: bool) -> u32 {
    if !with_pockets {
        return base_silver;
    }
    let raw = f64::from(base_silver) * CLOTHING_POCKETS_PRICE_MULT;
    (raw + 0.5).floor().max(0.0) as u32
}

/// Mutable shop catalog entry (`ItemTemplate`) ready for future catalog editing UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemTemplate {
    pub id: String,
    pub name: String,
    pub category: ItemCategory,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub space_taken: f64,
    pub price: ItemPrice,
    #[serde(default)]
    pub action_cost_note: String,
    #[serde(default)]
    pub modifiers: Vec<Modifier>,
    #[serde(default)]
    pub actions: Vec<ActionCard>,
    #[serde(default)]
    pub armor_tier: Option<ArmorTier>,
    #[serde(default)]
    pub container: Option<ContainerSpec>,
    #[serde(default)]
    pub consumable: Option<ConsumableSpec>,
    #[serde(default)]
    pub magic_capacity: Option<u32>,
    #[serde(default)]
    pub supports_pockets: bool,
    #[serde(default)]
    pub is_repair_kit: bool,
}

/// Normalize Polish diacritics and ASCII case for accent-insensitive search.
pub fn normalize_search_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            'ą' | 'Ą' => 'a',
            'ć' | 'Ć' => 'c',
            'ę' | 'Ę' => 'e',
            'ł' | 'Ł' => 'l',
            'ń' | 'Ń' => 'n',
            'ó' | 'Ó' => 'o',
            'ś' | 'Ś' => 's',
            'ź' | 'Ź' | 'ż' | 'Ż' => 'z',
            other => other.to_ascii_lowercase(),
        };
        out.push(mapped);
    }
    out
}

impl ItemTemplate {
    /// Accent-insensitive search across name, category, description, actions, and modifiers.
    pub fn matches_query(&self, raw_query: &str) -> bool {
        let query = normalize_search_text(raw_query.trim());
        if query.is_empty() {
            return true;
        }
        let hit = |text: &str| normalize_search_text(text).contains(&query);
        if hit(&self.name)
            || hit(&self.description)
            || hit(self.category.display_name())
            || hit(self.category.shop_tab().display_name())
            || hit(&self.action_cost_note)
        {
            return true;
        }
        if let Some(tier) = self.armor_tier
            && hit(tier.display_name())
        {
            return true;
        }
        for act in &self.actions {
            if hit(&act.action_name)
                || hit(&act.description)
                || hit(&act.range)
                || hit(&act.hit_roll)
                || hit(&act.damage_roll)
            {
                return true;
            }
        }
        for m in &self.modifiers {
            if hit(&m.source) {
                return true;
            }
        }
        false
    }
}

/// Where an [`InventoryItem`] currently resides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "slot", rename_all = "snake_case")]
pub enum ItemLocation {
    /// Miejsce Podręczne (active weapons & stat modifiers).
    Equipped,
    /// Plecak (main carry space + coin weight).
    Backpack,
    /// Plecy (back carry space).
    Back,
    /// Kołczan (quiver ammo space).
    Quiver,
    /// Ubranie i Oporządzenie ("Na sobie": worn armor, outfit, backpack, quiver, belt; active modifiers, weight-exempt).
    Worn,
    /// Schowek (personal storage; unlimited by default, user-configurable optional limit).
    Stash,
    /// Shared party Wagon ("Wóz"; server-authoritative shared storage with optional space limit).
    Wagon,
    /// User-created custom category (unlimited by default, user-configurable optional limit).
    Custom { id: u64 },
}

impl ItemLocation {
    pub fn is_active_gear(self) -> bool {
        matches!(self, ItemLocation::Equipped | ItemLocation::Worn)
    }

    pub fn is_built_in(self) -> bool {
        !matches!(self, ItemLocation::Custom { .. })
    }
}

/// Editable fields used when creating a custom item or editing an existing [`InventoryItem`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemDraft {
    pub name: String,
    pub category: ItemCategory,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub space_taken: f64,
    #[serde(default = "default_one")]
    pub quantity: u32,
    #[serde(default)]
    pub modifiers: Vec<Modifier>,
    #[serde(default)]
    pub actions: Vec<ActionCard>,
    #[serde(default)]
    pub armor_tier: Option<ArmorTier>,
    /// Optional per-item override for armor stats (defaults to `armor_tier.stats()` when `None`).
    #[serde(default)]
    pub armor_override: Option<Box<ArmorTierStats>>,
    #[serde(default)]
    pub has_pockets: bool,
    #[serde(default)]
    pub container: Option<ContainerSpec>,
    #[serde(default)]
    pub consumable: Option<ConsumableSpec>,
    #[serde(default)]
    pub repair_kit_silver: Option<u32>,
    #[serde(default)]
    pub magic_capacity: Option<u32>,
}

fn default_one() -> u32 {
    1
}

/// Concrete item instance (or stack) owned by a character.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventoryItem {
    pub id: u64,
    #[serde(default)]
    pub template_id: Option<String>,
    pub name: String,
    pub category: ItemCategory,
    #[serde(default)]
    pub description: String,
    /// Static unit carry space (ignored for unified repair kits, which compute `0.05 * remaining_silver`).
    #[serde(default)]
    pub space_taken: f64,
    /// Stack size (`>= 1`; always `1` for repair kits and worn items in `ItemLocation::Worn`).
    pub quantity: u32,
    pub location: ItemLocation,
    #[serde(default)]
    pub modifiers: Vec<Modifier>,
    #[serde(default)]
    pub actions: Vec<ActionCard>,
    #[serde(default)]
    pub armor_tier: Option<ArmorTier>,
    /// Optional per-item override for armor stats (defaults to `armor_tier.stats()` when `None`).
    #[serde(default)]
    pub armor_override: Option<Box<ArmorTierStats>>,
    /// True when this clothing item has pockets (`+5` quick space without armor, `+5` backpack space with armor).
    #[serde(default)]
    pub has_pockets: bool,
    #[serde(default)]
    pub container: Option<ContainerSpec>,
    #[serde(default)]
    pub consumable: Option<ConsumableSpec>,
    /// Remaining uses on the top item of the stack (`1` when non-consumable).
    #[serde(default = "default_one")]
    pub current_uses: u32,
    /// Remaining repair budget (in silver) for a unified Repair Kit (`ADR-007`).
    #[serde(default)]
    pub repair_kit_silver: Option<u32>,
    #[serde(default)]
    pub magic_capacity: Option<u32>,
}

fn f64_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn modifiers_eq(a: &[Modifier], b: &[Modifier]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b.iter()).all(|(x, y)| {
            x.source == y.source
                && x.stat == y.stat
                && f64_eq(x.value, y.value)
                && x.op == y.op
                && x.scope == y.scope
        })
}

fn actions_eq(a: &[ActionCard], b: &[ActionCard]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b.iter()).all(|(x, y)| {
            x.card_value == y.card_value
                && x.action_name == y.action_name
                && f64_eq(x.action_cost, y.action_cost)
                && x.range == y.range
                && x.hit_roll == y.hit_roll
                && x.damage_roll == y.damage_roll
                && x.targets == y.targets
                && x.turn_execution == y.turn_execution
                && x.description == y.description
        })
}

fn container_eq(a: Option<ContainerSpec>, b: Option<ContainerSpec>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.kind == y.kind && f64_eq(x.bonus_space, y.bonus_space),
        _ => false,
    }
}

pub(crate) fn armor_stats_eq(a: ArmorTierStats, b: ArmorTierStats) -> bool {
    a.hp_per_fragment == b.hp_per_fragment
        && a.reduction_per_fragment == b.reduction_per_fragment
        && f64_eq(a.defense_penalty, b.defense_penalty)
        && f64_eq(a.ap_penalty, b.ap_penalty)
        && f64_eq(a.stamina_penalty, b.stamina_penalty)
        && f64_eq(a.movement_penalty, b.movement_penalty)
}

fn opt_armor_stats_eq(
    a: Option<&ArmorTierStats>,
    b: Option<&ArmorTierStats>,
) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => armor_stats_eq(*x, *y),
        _ => false,
    }
}

impl InventoryItem {
    /// Resolved per-fragment armor stats (`armor_override` if set, otherwise `armor_tier.stats()`).
    pub fn effective_armor_stats(&self) -> Option<ArmorTierStats> {
        let tier = self.armor_tier?;
        Some(self.armor_override.as_deref().copied().unwrap_or_else(|| tier.stats()))
    }
    /// Whether this item is a unified Repair Kit (`ADR-007`).
    pub fn is_repair_kit(&self) -> bool {
        self.repair_kit_silver.is_some()
    }

    /// Whether this item can be worn in `ItemLocation::Worn` (`Ubranie i Oporządzenie`).
    pub fn is_wearable(&self) -> bool {
        self.armor_tier.is_some()
            || self.category == ItemCategory::Clothing
            || self.container.is_some()
    }

    /// Space occupied by 1 unit of this item (`0.05 * remaining_silver` for repair kits).
    pub fn effective_unit_space(&self) -> f64 {
        if let Some(silver) = self.repair_kit_silver {
            f64::from(silver) * REPAIR_KIT_SPACE_PER_SILVER
        } else {
            self.space_taken.max(0.0)
        }
    }

    /// Total space consumed in its current slot (`0.0` when worn in `ItemLocation::Worn`).
    pub fn total_space(&self) -> f64 {
        if self.location == ItemLocation::Worn {
            return 0.0;
        }
        if self.is_repair_kit() {
            self.effective_unit_space()
        } else {
            self.effective_unit_space() * f64::from(self.quantity)
        }
    }

    /// Maximum split amount `split_amount` must satisfy `1 <= amount < max_splittable_units()`.
    pub fn splittable_amount(&self) -> u32 {
        if let Some(silver) = self.repair_kit_silver {
            silver
        } else {
            self.quantity
        }
    }

    /// True if this card can be split (either `quantity >= 2` or Repair Kit `remaining_silver >= 2`).
    pub fn can_split(&self) -> bool {
        self.location != ItemLocation::Worn && self.splittable_amount() >= 2
    }

    /// Structural + state compatibility check for lossless merging of two items.
    pub fn is_merge_compatible_with(&self, other: &InventoryItem) -> bool {
        if self.location == ItemLocation::Worn || other.location == ItemLocation::Worn {
            return false;
        }
        // Unified Repair Kits merge by summing remaining_silver when definitions match
        if self.is_repair_kit() || other.is_repair_kit() {
            return self.is_repair_kit()
                && other.is_repair_kit()
                && self.name == other.name
                && self.category == other.category
                && self.description == other.description
                && modifiers_eq(&self.modifiers, &other.modifiers);
        }

        if self.name != other.name
            || self.category != other.category
            || self.description != other.description
            || !f64_eq(self.space_taken, other.space_taken)
            || self.armor_tier != other.armor_tier
            || !opt_armor_stats_eq(
                self.armor_override.as_deref(),
                other.armor_override.as_deref(),
            )
            || self.has_pockets != other.has_pockets
            || !container_eq(self.container, other.container)
            || self.consumable != other.consumable
            || self.magic_capacity != other.magic_capacity
            || !modifiers_eq(&self.modifiers, &other.modifiers)
            || !actions_eq(&self.actions, &other.actions)
        {
            return false;
        }

        // Lossless multi-use check: cannot merge two stacks if BOTH are mid-use.
        if let Some(spec) = self.consumable {
            let max_uses = spec.max_uses.max(1);
            let self_partial = self.current_uses < max_uses;
            let other_partial = other.current_uses < max_uses;
            if self_partial && other_partial {
                return false;
            }
        }

        true
    }

    /// Validate `draft` and construct a new [`InventoryItem`] placed at `location`.
    pub(crate) fn from_draft(
        id: u64,
        location: ItemLocation,
        draft: ItemDraft,
    ) -> Result<Self, crate::engine::GameError> {
        let trimmed = validate_item_draft(&draft)?.to_string();
        let max_uses = draft.consumable.map_or(1, |c| c.max_uses.max(1));
        let is_repair_kit = draft.repair_kit_silver.is_some();
        Ok(Self {
            id,
            template_id: None,
            name: trimmed.clone(),
            category: draft.category,
            description: draft.description.trim().to_string(),
            space_taken: draft.space_taken,
            quantity: if is_repair_kit { 1 } else { draft.quantity },
            location,
            modifiers: crate::engine::normalize_status_modifiers(&trimmed, draft.modifiers),
            actions: draft.actions,
            armor_tier: draft.armor_tier,
            armor_override: crate::engine::normalize_armor_override(
                draft.armor_tier,
                draft.armor_override,
            ),
            has_pockets: draft.category == ItemCategory::Clothing && draft.has_pockets,
            container: draft.container,
            consumable: draft.consumable,
            current_uses: max_uses,
            repair_kit_silver: draft.repair_kit_silver,
            magic_capacity: draft.magic_capacity,
        })
    }

    /// Validate and apply edited fields from `draft` in place.
    pub(crate) fn apply_draft(
        &mut self,
        draft: ItemDraft,
        force_single_qty: bool,
    ) -> Result<(), crate::engine::GameError> {
        let trimmed = validate_item_draft(&draft)?.to_string();
        let is_repair_kit = draft.repair_kit_silver.is_some();
        let max_uses = draft.consumable.map_or(1, |c| c.max_uses.max(1));

        self.name = trimmed.clone();
        self.category = draft.category;
        self.description = draft.description.trim().to_string();
        self.space_taken = draft.space_taken;
        self.quantity = if is_repair_kit || force_single_qty {
            1
        } else {
            draft.quantity
        };
        self.modifiers = crate::engine::normalize_status_modifiers(&trimmed, draft.modifiers);
        self.actions = draft.actions;
        self.armor_tier = draft.armor_tier;
        self.armor_override =
            crate::engine::normalize_armor_override(draft.armor_tier, draft.armor_override);
        self.has_pockets = draft.category == ItemCategory::Clothing && draft.has_pockets;
        self.container = draft.container;
        self.consumable = draft.consumable;
        self.current_uses = self.current_uses.clamp(1, max_uses);
        self.repair_kit_silver = draft.repair_kit_silver;
        self.magic_capacity = draft.magic_capacity;
        Ok(())
    }

    /// Split `split_amount` units (or silver budget for repair kits) off `self` into a sibling item.
    /// Caller must ensure `0 < split_amount < self.splittable_amount()`.
    pub(crate) fn split_off(&mut self, new_id: u64, split_amount: u32) -> Self {
        let mut new_item = self.clone();
        new_item.id = new_id;
        if let Some(rem_silver) = self.repair_kit_silver {
            self.repair_kit_silver = Some(rem_silver - split_amount);
            new_item.repair_kit_silver = Some(split_amount);
            new_item.quantity = 1;
        } else {
            self.quantity -= split_amount;
            new_item.quantity = split_amount;
            if let Some(spec) = new_item.consumable {
                new_item.current_uses = spec.max_uses.max(1);
            }
        }
        new_item
    }

    /// Losslessly absorb a compatible `source` item into `self`.
    pub(crate) fn absorb_merge(&mut self, source: Self) {
        if let (Some(t_silver), Some(s_silver)) =
            (self.repair_kit_silver, source.repair_kit_silver)
        {
            self.repair_kit_silver = Some(t_silver.saturating_add(s_silver));
        } else {
            self.quantity = self.quantity.saturating_add(source.quantity);
            if let Some(spec) = self.consumable {
                let max_uses = spec.max_uses.max(1);
                if self.current_uses == max_uses && source.current_uses < max_uses {
                    self.current_uses = source.current_uses;
                }
            }
        }
    }
}

pub(crate) fn validate_item_draft(draft: &ItemDraft) -> Result<&str, crate::engine::GameError> {
    let trimmed = draft.name.trim();
    if trimmed.is_empty() {
        return Err(crate::engine::GameError::EmptyItemName);
    }
    if draft.quantity == 0 {
        return Err(crate::engine::GameError::InvalidQuantity);
    }
    if !draft.space_taken.is_finite() || draft.space_taken < 0.0 {
        return Err(crate::engine::GameError::InvalidSpaceValue);
    }
    if let Some(silver) = draft.repair_kit_silver
        && silver == 0
    {
        return Err(crate::engine::GameError::InvalidRepairBudget);
    }
    Ok(trimmed)
}
