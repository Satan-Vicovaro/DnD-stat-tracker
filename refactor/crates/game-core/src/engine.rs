use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::catalog::default_shop_catalog;
use crate::character::{Character, CharacterError, CoreStat};
use crate::combat::{
    CombatSnapshot, CombatState, DamageType, ManaBuffKind, ManaBuffProvider, SlotActionResolution,
    resolve_slot_actions,
};
use crate::economy::{CoinType, Payment, Wallet};
use crate::inventory::{
    ArmorSnapshot, CustomCategory, EquipmentModifierProvider, InventorySpaceSnapshot,
    compute_armor_snapshot, compute_inventory_spaces, count_worn_armor_fragments,
};
use crate::items::{
    InventoryItem, ItemCategory, ItemDraft, ItemLocation, ItemTemplate, ShopTab,
};
use crate::rules::Ruleset;
use crate::stats::{
    BonusScope, CharacterStatsSnapshot, Modifier, ModifierProvider, StatBreakdown, StatCalculator,
    StatKey, StatQuery,
};
use crate::status::{StatusEffect, StatusEffectProvider};

/// Commands accepted by [`GameEngine::apply`] from any frontend (headless CLI or GUI).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum GameCommand {
    Rename {
        name: String,
    },
    SetLevel {
        level: u32,
    },
    ModifyLevel {
        delta: i32,
    },
    ModifyBaseStat {
        stat: CoreStat,
        delta: i32,
    },
    SetBonusStat {
        stat: CoreStat,
        #[serde(default)]
        scope: BonusScope,
        value: i32,
    },
    ModifyBonusStat {
        stat: CoreStat,
        #[serde(default)]
        scope: BonusScope,
        delta: i32,
    },
    AddModifier {
        modifier: Modifier,
    },
    RemoveModifiersBySource {
        source: String,
    },
    ClearModifiers,
    AddStatusEffect {
        title: String,
        #[serde(default)]
        description: String,
        #[serde(default = "default_active")]
        active: bool,
        #[serde(default)]
        modifiers: Vec<Modifier>,
    },
    UpdateStatusEffect {
        id: u64,
        title: String,
        #[serde(default)]
        description: String,
        active: bool,
        #[serde(default)]
        modifiers: Vec<Modifier>,
    },
    ToggleStatusEffect {
        id: u64,
    },
    RemoveStatusEffect {
        id: u64,
    },
    // --- Economy ---
    SetCoin {
        coin: CoinType,
        amount: u32,
    },
    ModifyCoin {
        coin: CoinType,
        delta: i32,
    },
    // --- Shop & Inventory ---
    BuyCatalogItem {
        template_id: String,
        #[serde(default = "default_qty")]
        quantity: u32,
        #[serde(default)]
        payment: Payment,
        #[serde(default)]
        with_pockets: bool,
        #[serde(default)]
        repair_budget_silver: Option<u32>,
    },
    AddCustomItem {
        draft: ItemDraft,
        #[serde(default = "default_backpack")]
        location: ItemLocation,
        #[serde(default)]
        payment: Payment,
    },
    UpdateItem {
        id: u64,
        draft: ItemDraft,
    },
    RemoveItem {
        id: u64,
    },
    MoveItem {
        id: u64,
        destination: ItemLocation,
    },
    EquipItem {
        id: u64,
    },
    UnequipItem {
        id: u64,
    },
    SwapItems {
        first_id: u64,
        second_id: u64,
    },
    /// Move and position an item directly before (`after: false`) or after (`after: true`) `anchor_id`.
    MoveItemRelative {
        id: u64,
        anchor_id: u64,
        after: bool,
    },
    SplitItem {
        id: u64,
        split_amount: u32,
    },
    MergeItems {
        target_id: u64,
        source_id: u64,
    },
    MergeAllDuplicates {
        location: ItemLocation,
    },
    UseItem {
        id: u64,
        #[serde(default)]
        heal_override: Option<i32>,
    },
    // --- Armor damage & repair (ADR-007) ---
    AdjustArmorDamage {
        delta: i32,
    },
    RepairFullArmorWithCoins,
    RepairFullArmorWithKit {
        kit_id: u64,
    },
    // --- Custom inventory categories & Stash limit ---
    CreateCustomCategory {
        name: String,
        #[serde(default)]
        max_space: Option<f64>,
    },
    RenameCustomCategory {
        id: u64,
        name: String,
    },
    SetCategorySpaceLimit {
        location: ItemLocation,
        max_space: Option<f64>,
    },
    ReorderCustomCategory {
        id: u64,
        delta: i32,
    },
    DeleteCustomCategory {
        id: u64,
    },
    // --- Combat, HP, AP, Mana & Weapon Action Slots ---
    ApplyDamage {
        damage_type: DamageType,
        amount: i32,
    },
    AdjustBaseHealth {
        delta: i32,
    },
    SetActionPoints {
        value: f64,
    },
    ModifyActionPoints {
        delta: f64,
    },
    NextRound,
    SetCurrentMana {
        value: i32,
    },
    ActivateManaEffects {
        buffs: BTreeMap<ManaBuffKind, i32>,
    },
    CancelManaEffects,
    EndDay,
    HealRemainingMana,
    SetWeaponSlotCard {
        item_id: u64,
        slot_index: usize,
        card_value: Option<i32>,
    },
    SelectWeaponSlotAction {
        item_id: u64,
        slot_index: usize,
        action_index: usize,
    },
    UseWeaponSlotAction {
        item_id: u64,
        slot_index: usize,
    },
    UndoWeaponSlotAction {
        item_id: u64,
        slot_index: usize,
    },
    ModifyItemQuantity {
        id: u64,
        delta: i32,
    },
    Reset {
        #[serde(default)]
        name: Option<String>,
    },
}

fn default_active() -> bool {
    true
}

fn default_qty() -> u32 {
    1
}

fn default_backpack() -> ItemLocation {
    ItemLocation::Backpack
}

/// Structured domain events emitted whenever a [`GameCommand`] mutates state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum DomainEvent {
    CharacterRenamed {
        name: String,
    },
    LevelChanged {
        old_level: u32,
        new_level: u32,
    },
    BaseStatChanged {
        stat: CoreStat,
        old_value: i32,
        new_value: i32,
        unspent_stat_points: i32,
    },
    BonusStatChanged {
        stat: CoreStat,
        scope: BonusScope,
        old_value: i32,
        new_value: i32,
    },
    ModifierAdded {
        modifier: Modifier,
    },
    ModifiersRemoved {
        source: String,
        removed: usize,
    },
    ModifiersCleared {
        removed: usize,
    },
    StatusEffectAdded {
        effect: StatusEffect,
    },
    StatusEffectUpdated {
        effect: StatusEffect,
    },
    StatusEffectToggled {
        id: u64,
        active: bool,
    },
    StatusEffectRemoved {
        id: u64,
    },
    WalletChanged {
        wallet: Wallet,
    },
    ItemAdded {
        item: InventoryItem,
        stacked: bool,
    },
    ItemUpdated {
        item: InventoryItem,
    },
    ItemRemoved {
        id: u64,
    },
    ItemMoved {
        id: u64,
        from: ItemLocation,
        to: ItemLocation,
    },
    ItemEquipped {
        id: u64,
        displaced_id: Option<u64>,
    },
    ItemUnequipped {
        id: u64,
    },
    ItemsSwapped {
        first_id: u64,
        second_id: u64,
    },
    ItemReordered {
        id: u64,
        location: ItemLocation,
    },
    ItemSplit {
        original_id: u64,
        new_item: InventoryItem,
    },
    ItemsMerged {
        target_id: u64,
        removed_ids: Vec<u64>,
    },
    ItemUsed {
        id: u64,
        remaining_uses: u32,
        remaining_quantity: u32,
        removed: bool,
        heal_amount: Option<i32>,
    },
    ArmorDamageChanged {
        armor_current_hp: i32,
        armor_max_hp: i32,
    },
    ArmorRepaired {
        silver_cost: u32,
        kit_id: Option<u64>,
    },
    CustomCategoryCreated {
        category: CustomCategory,
    },
    CustomCategoryRenamed {
        id: u64,
        name: String,
    },
    CategorySpaceLimitChanged {
        location: ItemLocation,
        max_space: Option<f64>,
    },
    CustomCategoryReordered {
        id: u64,
        new_index: usize,
    },
    CustomCategoryDeleted {
        id: u64,
    },
    DamageApplied {
        damage_type: DamageType,
        raw_amount: i32,
        mitigation: i32,
        armor_absorbed: i32,
        base_hp_damage: i32,
    },
    BaseHealthAdjusted {
        delta: i32,
        current_hp: i32,
        max_hp: i32,
    },
    ActionPointsChanged {
        current_ap: f64,
        max_ap: f64,
    },
    RoundAdvanced {
        round_number: u32,
        current_ap: f64,
    },
    ManaChanged {
        current_mana: i32,
        max_mana: i32,
        mana_spent_this_turn: i32,
    },
    ManaEffectsActivated {
        total_cost: i32,
        healed_hp: i32,
    },
    ManaEffectsCancelled,
    DayEnded {
        current_mana: i32,
        max_mana: i32,
    },
    WeaponSlotUpdated {
        item_id: u64,
        slot_index: usize,
    },
    WeaponActionUsed {
        item_id: u64,
        slot_index: usize,
        action_name: String,
        ap_cost: f64,
    },
    WeaponActionUndone {
        item_id: u64,
        slot_index: usize,
        refunded_ap: f64,
    },
    ItemQuantityChanged {
        id: u64,
        quantity: u32,
        removed: bool,
    },
    EngineReset {
        name: String,
    },
}

/// Errors returned when a [`GameCommand`] fails domain validation.
#[derive(Debug, Clone, PartialEq)]
pub enum GameError {
    Character(CharacterError),
    EmptyName,
    EmptyStatusTitle,
    StatusNotFound { id: u64 },
    InsufficientFunds { wallet: Wallet, required: Payment },
    NegativeCoinBalance { coin: CoinType },
    CatalogItemNotFound { template_id: String },
    InvalidQuantity,
    InvalidRepairBudget,
    EmptyItemName,
    InvalidSpaceValue,
    ItemNotFound { id: u64 },
    ItemNotWearable { id: u64 },
    ItemNotWorn { id: u64 },
    ArmorSlotsFull { used: u32, max: u32 },
    CannotSplit { id: u64, amount: u32, available: u32 },
    CannotMerge { target_id: u64, source_id: u64 },
    SwapRequiresSameLocation,
    ItemNotConsumable { id: u64 },
    ArmorNotDamaged,
    NotARepairKit { id: u64 },
    InsufficientRepairKitSilver { available: u32, required: u32 },
    EmptyCategoryName,
    CategoryNotFound { id: u64 },
    CategoryNotEmpty { id: u64, item_count: usize },
    CategoryLimitNotEditable,
    NegativeDamageAmount,
    InvalidActionPoints,
    InsufficientActionPoints { required: f64, available: f64 },
    InsufficientMana {
        required: i32,
        available: i32,
        turn_available: i32,
    },
    EmptyManaActivation,
    WeaponSlotHasNoAction { item_id: u64, slot_index: usize },
    WeaponSlotAlreadyUsed { item_id: u64, slot_index: usize },
    WeaponActionNotUnlocked {
        item_id: u64,
        slot_index: usize,
        action_index: usize,
    },
}

impl From<CharacterError> for GameError {
    fn from(value: CharacterError) -> Self {
        Self::Character(value)
    }
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GameError::Character(err) => write!(f, "{err}"),
            GameError::EmptyName => write!(f, "character name cannot be empty"),
            GameError::EmptyStatusTitle => write!(f, "status title cannot be empty"),
            GameError::StatusNotFound { id } => write!(f, "status effect #{id} not found"),
            GameError::InsufficientFunds { wallet, required } => write!(
                f,
                "niewystarczające środki: masz {}Au {}Ag {}Cu, potrzeba {}Au {}Ag {}Cu",
                wallet.gold,
                wallet.silver,
                wallet.copper,
                required.gold,
                required.silver,
                required.copper
            ),
            GameError::NegativeCoinBalance { coin } => {
                write!(f, "saldo {} nie może być ujemne", coin.display_name())
            }
            GameError::CatalogItemNotFound { template_id } => {
                write!(f, "nie znaleziono przedmiotu w sklepie: '{template_id}'")
            }
            GameError::InvalidQuantity => write!(f, "ilość musi być większa od 0"),
            GameError::InvalidRepairBudget => {
                write!(f, "budżet zestawu naprawczego musi wynosić co najmniej 1 Ag")
            }
            GameError::EmptyItemName => write!(f, "nazwa przedmiotu nie może być pusta"),
            GameError::InvalidSpaceValue => write!(f, "wartość miejsca musi być nieujemna"),
            GameError::ItemNotFound { id } => write!(f, "przedmiot #{id} nie istnieje"),
            GameError::ItemNotWearable { id } => {
                write!(f, "przedmiotu #{id} nie można założyć w 'Na sobie'")
            }
            GameError::ItemNotWorn { id } => {
                write!(f, "przedmiot #{id} nie jest aktualnie założony")
            }
            GameError::ArmorSlotsFull { used, max } => {
                write!(f, "brak wolnych slotów zbroi ({used}/{max})")
            }
            GameError::CannotSplit {
                id,
                amount,
                available,
            } => write!(
                f,
                "nie można podzielić przedmiotu #{id} o {amount} (dostępne: {available})"
            ),
            GameError::CannotMerge {
                target_id,
                source_id,
            } => write!(
                f,
                "nie można połączyć przedmiotów #{target_id} i #{source_id} (różne właściwości, sekcje lub oba częściowo zużyte)"
            ),
            GameError::SwapRequiresSameLocation => {
                write!(f, "zamiana kolejności wymaga tej samej sekcji ekwipunku")
            }
            GameError::ItemNotConsumable { id } => {
                write!(f, "przedmiot #{id} nie jest przedmiotem zużywalnym")
            }
            GameError::ArmorNotDamaged => write!(f, "zbroja nie wymaga naprawy"),
            GameError::NotARepairKit { id } => {
                write!(f, "przedmiot #{id} nie jest zestawem naprawczym")
            }
            GameError::InsufficientRepairKitSilver {
                available,
                required,
            } => write!(
                f,
                "zestaw naprawczy ma za mało srebra ({available} Ag < {required} Ag)"
            ),
            GameError::EmptyCategoryName => write!(f, "nazwa kategorii nie może być pusta"),
            GameError::CategoryNotFound { id } => write!(f, "kategoria #{id} nie istnieje"),
            GameError::CategoryNotEmpty { id, item_count } => write!(
                f,
                "nie można usunąć kategorii #{id}: najpierw ją opróżnij ({item_count} przedm.)"
            ),
            GameError::CategoryLimitNotEditable => {
                write!(f, "limit tej kategorii jest wyliczany automatycznie ze statystyk")
            }
            GameError::NegativeDamageAmount => {
                write!(f, "wartość obrażeń nie może być ujemna")
            }
            GameError::InvalidActionPoints => {
                write!(f, "nieprawidłowa wartość Punktów Akcji (PA)")
            }
            GameError::InsufficientActionPoints {
                required,
                available,
            } => write!(
                f,
                "Za mało PA! Potrzebujesz {required} PA, masz {available}."
            ),
            GameError::InsufficientMana {
                required,
                available,
                turn_available,
            } => write!(
                f,
                "Za mało many! Koszt: {required}, pula: {available}, limit na turę: {turn_available}."
            ),
            GameError::EmptyManaActivation => {
                write!(f, "wybierz co najmniej 1 punkt many do aktywacji")
            }
            GameError::WeaponSlotHasNoAction {
                item_id,
                slot_index,
            } => write!(
                f,
                "slot #{} broni #{item_id} nie ma odblokowanej akcji",
                slot_index + 1
            ),
            GameError::WeaponSlotAlreadyUsed {
                item_id,
                slot_index,
            } => write!(
                f,
                "slot #{} broni #{item_id} został już wykorzystany w tej rundzie",
                slot_index + 1
            ),
            GameError::WeaponActionNotUnlocked {
                item_id,
                slot_index,
                action_index,
            } => write!(
                f,
                "akcja #{action_index} nie jest odblokowana w slocie #{} broni #{item_id}",
                slot_index + 1
            ),
        }
    }
}

impl std::error::Error for GameError {}

struct SliceModifierProvider<'a>(&'a [Modifier]);

impl ModifierProvider for SliceModifierProvider<'_> {
    fn collect_modifiers(
        &self,
        stat: &StatKey,
        _query: &mut StatQuery<'_, '_>,
        out: &mut Vec<Modifier>,
    ) {
        for modifier in self.0 {
            if &modifier.stat == stat {
                out.push(modifier.clone());
            }
        }
    }
}

fn validate_status_title(title: &str) -> Result<&str, GameError> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(GameError::EmptyStatusTitle);
    }
    Ok(trimmed)
}

fn normalize_status_modifiers(title: &str, modifiers: Vec<Modifier>) -> Vec<Modifier> {
    modifiers
        .into_iter()
        .map(|mut m| {
            if m.source.trim().is_empty() {
                m.source = title.to_string();
            }
            m
        })
        .collect()
}

fn validate_optional_space(max_space: Option<f64>) -> Result<Option<f64>, GameError> {
    match max_space {
        None => Ok(None),
        Some(v) if !v.is_finite() || v < 0.0 => Err(GameError::InvalidSpaceValue),
        Some(v) => Ok(Some(v)),
    }
}

/// Stateful, pure-Rust headless game engine shared by CLI and GUI frontends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameEngine {
    pub character: Character,
    pub rules: Ruleset,
    pub status_effects: Vec<StatusEffect>,
    pub custom_modifiers: Vec<Modifier>,
    #[serde(default)]
    pub wallet: Wallet,
    #[serde(default = "default_shop_catalog")]
    pub shop_catalog: Vec<ItemTemplate>,
    #[serde(default)]
    pub inventory: Vec<InventoryItem>,
    #[serde(default)]
    pub custom_categories: Vec<CustomCategory>,
    #[serde(default)]
    pub stash_max_space: Option<f64>,
    #[serde(default)]
    pub armor_damage_taken: i32,
    #[serde(default)]
    pub combat: CombatState,
    next_status_id: u64,
    next_item_id: u64,
    next_category_id: u64,
}

impl GameEngine {
    /// Start a new session with default [`Ruleset`], default shop catalog, and a fresh Level-1 character.
    pub fn new(name: impl Into<String>) -> Self {
        Self::with_rules(name, Ruleset::default())
    }

    /// Start a new session with a custom [`Ruleset`].
    pub fn with_rules(name: impl Into<String>, rules: Ruleset) -> Self {
        Self {
            character: Character::new(name),
            rules,
            status_effects: Vec::new(),
            custom_modifiers: Vec::new(),
            wallet: Wallet::default(),
            shop_catalog: default_shop_catalog(),
            inventory: Vec::new(),
            custom_categories: Vec::new(),
            stash_max_space: None,
            armor_damage_taken: 0,
            combat: CombatState::default(),
            next_status_id: 1,
            next_item_id: 1,
            next_category_id: 1,
        }
    }

    fn alloc_item_id(&mut self) -> u64 {
        let id = self.next_item_id;
        self.next_item_id = self.next_item_id.saturating_add(1);
        id
    }

    fn alloc_category_id(&mut self) -> u64 {
        let id = self.next_category_id;
        self.next_category_id = self.next_category_id.saturating_add(1);
        id
    }

    fn ensure_location_exists(&self, loc: ItemLocation) -> Result<(), GameError> {
        if let ItemLocation::Custom { id } = loc
            && !self.custom_categories.iter().any(|c| c.id == id)
        {
            return Err(GameError::CategoryNotFound { id });
        }
        Ok(())
    }

    fn clamp_armor_damage(&mut self) {
        let max_hp = self.armor_snapshot().armor_max_hp;
        self.armor_damage_taken = self.armor_damage_taken.clamp(0, max_hp);
    }

    /// Validate and apply a [`GameCommand`], returning emitted [`DomainEvent`]s.
    pub fn apply(&mut self, cmd: GameCommand) -> Result<Vec<DomainEvent>, GameError> {
        match cmd {
            GameCommand::Rename { name } => {
                let trimmed = name.trim();
                if trimmed.is_empty() {
                    return Err(GameError::EmptyName);
                }
                self.character.name = trimmed.to_string();
                Ok(vec![DomainEvent::CharacterRenamed {
                    name: self.character.name.clone(),
                }])
            }
            GameCommand::SetLevel { level } => {
                let old_level = self.character.level;
                self.character.set_level(level)?;
                Ok(vec![DomainEvent::LevelChanged {
                    old_level,
                    new_level: self.character.level,
                }])
            }
            GameCommand::ModifyLevel { delta } => {
                let old_level = self.character.level;
                self.character.modify_level(delta)?;
                Ok(vec![DomainEvent::LevelChanged {
                    old_level,
                    new_level: self.character.level,
                }])
            }
            GameCommand::ModifyBaseStat { stat, delta } => {
                let old_value = self.character.attributes.base(stat);
                self.character.modify_base_stat(stat, delta, &self.rules)?;
                let new_value = self.character.attributes.base(stat);
                Ok(vec![DomainEvent::BaseStatChanged {
                    stat,
                    old_value,
                    new_value,
                    unspent_stat_points: self.character.unspent_stat_points(&self.rules),
                }])
            }
            GameCommand::SetBonusStat { stat, scope, value } => {
                let old_value = self.character.attributes.bonus(stat, scope);
                self.character.set_bonus_stat(stat, scope, value);
                Ok(vec![DomainEvent::BonusStatChanged {
                    stat,
                    scope,
                    old_value,
                    new_value: value,
                }])
            }
            GameCommand::ModifyBonusStat { stat, scope, delta } => {
                let old_value = self.character.attributes.bonus(stat, scope);
                self.character.modify_bonus_stat(stat, scope, delta);
                let new_value = self.character.attributes.bonus(stat, scope);
                Ok(vec![DomainEvent::BonusStatChanged {
                    stat,
                    scope,
                    old_value,
                    new_value,
                }])
            }
            GameCommand::AddModifier { modifier } => {
                self.custom_modifiers.push(modifier.clone());
                Ok(vec![DomainEvent::ModifierAdded { modifier }])
            }
            GameCommand::RemoveModifiersBySource { source } => {
                let before = self.custom_modifiers.len();
                self.custom_modifiers
                    .retain(|m| !m.source.eq_ignore_ascii_case(&source));
                let removed = before.saturating_sub(self.custom_modifiers.len());
                Ok(vec![DomainEvent::ModifiersRemoved { source, removed }])
            }
            GameCommand::ClearModifiers => {
                let removed = self.custom_modifiers.len();
                self.custom_modifiers.clear();
                Ok(vec![DomainEvent::ModifiersCleared { removed }])
            }
            GameCommand::AddStatusEffect {
                title,
                description,
                active,
                modifiers,
            } => {
                let trimmed = validate_status_title(&title)?;
                let id = self.next_status_id;
                self.next_status_id = self.next_status_id.saturating_add(1);
                let effect = StatusEffect {
                    id,
                    title: trimmed.to_string(),
                    description: description.trim().to_string(),
                    active,
                    modifiers: normalize_status_modifiers(trimmed, modifiers),
                };
                self.status_effects.push(effect.clone());
                Ok(vec![DomainEvent::StatusEffectAdded { effect }])
            }
            GameCommand::UpdateStatusEffect {
                id,
                title,
                description,
                active,
                modifiers,
            } => {
                let trimmed = validate_status_title(&title)?;
                let existing = self.status_effect_mut(id)?;
                existing.title = trimmed.to_string();
                existing.description = description.trim().to_string();
                existing.active = active;
                existing.modifiers = normalize_status_modifiers(trimmed, modifiers);
                let updated = existing.clone();
                Ok(vec![DomainEvent::StatusEffectUpdated { effect: updated }])
            }
            GameCommand::ToggleStatusEffect { id } => {
                let existing = self.status_effect_mut(id)?;
                existing.active = !existing.active;
                let active = existing.active;
                Ok(vec![DomainEvent::StatusEffectToggled { id, active }])
            }
            GameCommand::RemoveStatusEffect { id } => {
                let Some(pos) = self.status_effects.iter().position(|s| s.id == id) else {
                    return Err(GameError::StatusNotFound { id });
                };
                self.status_effects.remove(pos);
                Ok(vec![DomainEvent::StatusEffectRemoved { id }])
            }
            // --- Economy ---
            GameCommand::SetCoin { coin, amount } => {
                self.wallet.set(coin, amount);
                Ok(vec![DomainEvent::WalletChanged {
                    wallet: self.wallet,
                }])
            }
            GameCommand::ModifyCoin { coin, delta } => {
                if !self.wallet.try_modify(coin, delta) {
                    return Err(GameError::NegativeCoinBalance { coin });
                }
                Ok(vec![DomainEvent::WalletChanged {
                    wallet: self.wallet,
                }])
            }
            // --- Shop & Inventory ---
            GameCommand::BuyCatalogItem {
                template_id,
                quantity,
                payment,
                with_pockets,
                repair_budget_silver,
            } => self.buy_catalog_item(
                &template_id,
                quantity,
                payment,
                with_pockets,
                repair_budget_silver,
            ),
            GameCommand::AddCustomItem {
                draft,
                location,
                payment,
            } => self.add_custom_item(draft, location, payment),
            GameCommand::UpdateItem { id, draft } => self.update_item(id, draft),
            GameCommand::RemoveItem { id } => {
                let Some(pos) = self.inventory.iter().position(|i| i.id == id) else {
                    return Err(GameError::ItemNotFound { id });
                };
                let was_worn_armor = self.inventory[pos].location == ItemLocation::Worn
                    && self.inventory[pos].armor_tier.is_some();
                self.inventory.remove(pos);
                self.combat.clear_weapon_slots_for_item(id);
                if was_worn_armor {
                    self.clamp_armor_damage();
                }
                Ok(vec![DomainEvent::ItemRemoved { id }])
            }
            GameCommand::MoveItem { id, destination } => self.move_item(id, destination),
            GameCommand::EquipItem { id } => self.equip_item(id),
            GameCommand::UnequipItem { id } => self.unequip_item(id),
            GameCommand::SwapItems { first_id, second_id } => self.swap_items(first_id, second_id),
            GameCommand::MoveItemRelative {
                id,
                anchor_id,
                after,
            } => self.move_item_relative(id, anchor_id, after),
            GameCommand::SplitItem { id, split_amount } => self.split_item(id, split_amount),
            GameCommand::MergeItems {
                target_id,
                source_id,
            } => self.merge_items(target_id, source_id),
            GameCommand::MergeAllDuplicates { location } => self.merge_all_duplicates(location),
            GameCommand::UseItem { id, heal_override } => self.use_item(id, heal_override),
            // --- Armor damage & repair ---
            GameCommand::AdjustArmorDamage { delta } => {
                let max_hp = self.armor_snapshot().armor_max_hp;
                self.armor_damage_taken = self
                    .armor_damage_taken
                    .saturating_add(delta)
                    .clamp(0, max_hp);
                let snap = self.armor_snapshot();
                Ok(vec![DomainEvent::ArmorDamageChanged {
                    armor_current_hp: snap.armor_current_hp,
                    armor_max_hp: snap.armor_max_hp,
                }])
            }
            GameCommand::RepairFullArmorWithCoins => {
                let snap = self.armor_snapshot();
                if snap.armor_damage_taken <= 0 || snap.armor_max_hp <= 0 {
                    return Err(GameError::ArmorNotDamaged);
                }
                let cost = snap.full_repair_cost_silver.max(0) as u32;
                let payment = Payment::silver(cost);
                if !self.wallet.try_pay(payment) {
                    return Err(GameError::InsufficientFunds {
                        wallet: self.wallet,
                        required: payment,
                    });
                }
                self.armor_damage_taken = 0;
                Ok(vec![
                    DomainEvent::WalletChanged {
                        wallet: self.wallet,
                    },
                    DomainEvent::ArmorRepaired {
                        silver_cost: cost,
                        kit_id: None,
                    },
                ])
            }
            GameCommand::RepairFullArmorWithKit { kit_id } => {
                let snap = self.armor_snapshot();
                if snap.armor_damage_taken <= 0 || snap.armor_max_hp <= 0 {
                    return Err(GameError::ArmorNotDamaged);
                }
                let cost = snap.full_repair_cost_silver.max(0) as u32;
                let Some(pos) = self.inventory.iter().position(|i| i.id == kit_id) else {
                    return Err(GameError::ItemNotFound { id: kit_id });
                };
                let Some(available) = self.inventory[pos].repair_kit_silver else {
                    return Err(GameError::NotARepairKit { id: kit_id });
                };
                if available < cost {
                    return Err(GameError::InsufficientRepairKitSilver {
                        available,
                        required: cost,
                    });
                }
                let remaining = available - cost;
                let mut events = Vec::new();
                if remaining == 0 {
                    self.inventory.remove(pos);
                    events.push(DomainEvent::ItemRemoved { id: kit_id });
                } else {
                    self.inventory[pos].repair_kit_silver = Some(remaining);
                    events.push(DomainEvent::ItemUpdated {
                        item: self.inventory[pos].clone(),
                    });
                }
                self.armor_damage_taken = 0;
                events.push(DomainEvent::ArmorRepaired {
                    silver_cost: cost,
                    kit_id: Some(kit_id),
                });
                Ok(events)
            }
            // --- Custom categories & Stash limit ---
            GameCommand::CreateCustomCategory { name, max_space } => {
                let trimmed = name.trim();
                if trimmed.is_empty() {
                    return Err(GameError::EmptyCategoryName);
                }
                let validated_limit = validate_optional_space(max_space)?;
                let id = self.alloc_category_id();
                let category = CustomCategory {
                    id,
                    name: trimmed.to_string(),
                    max_space: validated_limit,
                };
                self.custom_categories.push(category.clone());
                Ok(vec![DomainEvent::CustomCategoryCreated { category }])
            }
            GameCommand::RenameCustomCategory { id, name } => {
                let trimmed = name.trim();
                if trimmed.is_empty() {
                    return Err(GameError::EmptyCategoryName);
                }
                let Some(cat) = self.custom_categories.iter_mut().find(|c| c.id == id) else {
                    return Err(GameError::CategoryNotFound { id });
                };
                cat.name = trimmed.to_string();
                Ok(vec![DomainEvent::CustomCategoryRenamed {
                    id,
                    name: cat.name.clone(),
                }])
            }
            GameCommand::SetCategorySpaceLimit {
                location,
                max_space,
            } => {
                let validated = validate_optional_space(max_space)?;
                match location {
                    ItemLocation::Stash => {
                        self.stash_max_space = validated;
                        Ok(vec![DomainEvent::CategorySpaceLimitChanged {
                            location,
                            max_space: validated,
                        }])
                    }
                    ItemLocation::Custom { id } => {
                        let Some(cat) = self.custom_categories.iter_mut().find(|c| c.id == id)
                        else {
                            return Err(GameError::CategoryNotFound { id });
                        };
                        cat.max_space = validated;
                        Ok(vec![DomainEvent::CategorySpaceLimitChanged {
                            location,
                            max_space: validated,
                        }])
                    }
                    _ => Err(GameError::CategoryLimitNotEditable),
                }
            }
            GameCommand::ReorderCustomCategory { id, delta } => {
                let Some(pos) = self.custom_categories.iter().position(|c| c.id == id) else {
                    return Err(GameError::CategoryNotFound { id });
                };
                if self.custom_categories.len() <= 1 || delta == 0 {
                    return Ok(vec![DomainEvent::CustomCategoryReordered {
                        id,
                        new_index: pos,
                    }]);
                }
                let max_idx = (self.custom_categories.len() - 1) as isize;
                let new_idx = (pos as isize + delta as isize).clamp(0, max_idx) as usize;
                let cat = self.custom_categories.remove(pos);
                self.custom_categories.insert(new_idx, cat);
                Ok(vec![DomainEvent::CustomCategoryReordered {
                    id,
                    new_index: new_idx,
                }])
            }
            GameCommand::DeleteCustomCategory { id } => {
                let Some(pos) = self.custom_categories.iter().position(|c| c.id == id) else {
                    return Err(GameError::CategoryNotFound { id });
                };
                let count = self
                    .inventory
                    .iter()
                    .filter(|i| i.location == ItemLocation::Custom { id })
                    .count();
                if count > 0 {
                    return Err(GameError::CategoryNotEmpty {
                        id,
                        item_count: count,
                    });
                }
                self.custom_categories.remove(pos);
                Ok(vec![DomainEvent::CustomCategoryDeleted { id }])
            }
            // --- Combat, HP, AP, Mana & Weapon Action Slots ---
            GameCommand::ApplyDamage {
                damage_type,
                amount,
            } => self.apply_damage(damage_type, amount),
            GameCommand::AdjustBaseHealth { delta } => self.adjust_base_health(delta),
            GameCommand::SetActionPoints { value } => self.set_action_points(value),
            GameCommand::ModifyActionPoints { delta } => self.modify_action_points(delta),
            GameCommand::NextRound => self.next_round(),
            GameCommand::SetCurrentMana { value } => self.set_current_mana(value),
            GameCommand::ActivateManaEffects { buffs } => self.activate_mana_effects(buffs),
            GameCommand::CancelManaEffects => self.cancel_mana_effects(),
            GameCommand::EndDay => self.end_day(),
            GameCommand::HealRemainingMana => self.heal_remaining_mana(),
            GameCommand::SetWeaponSlotCard {
                item_id,
                slot_index,
                card_value,
            } => self.set_weapon_slot_card(item_id, slot_index, card_value),
            GameCommand::SelectWeaponSlotAction {
                item_id,
                slot_index,
                action_index,
            } => self.select_weapon_slot_action(item_id, slot_index, action_index),
            GameCommand::UseWeaponSlotAction {
                item_id,
                slot_index,
            } => self.use_weapon_slot_action(item_id, slot_index),
            GameCommand::UndoWeaponSlotAction {
                item_id,
                slot_index,
            } => self.undo_weapon_slot_action(item_id, slot_index),
            GameCommand::ModifyItemQuantity { id, delta } => self.modify_item_quantity(id, delta),
            GameCommand::Reset { name } => {
                let next_name = match name {
                    Some(n) => {
                        let trimmed = n.trim();
                        if trimmed.is_empty() {
                            return Err(GameError::EmptyName);
                        }
                        trimmed.to_string()
                    }
                    None => self.character.name.clone(),
                };
                self.character = Character::new(next_name.clone());
                self.status_effects.clear();
                self.custom_modifiers.clear();
                self.wallet = Wallet::default();
                self.inventory.clear();
                self.custom_categories.clear();
                self.stash_max_space = None;
                self.armor_damage_taken = 0;
                self.combat = CombatState::default();
                Ok(vec![DomainEvent::EngineReset { name: next_name }])
            }
        }
    }

    fn buy_catalog_item(
        &mut self,
        template_id: &str,
        quantity: u32,
        payment: Payment,
        with_pockets: bool,
        repair_budget_silver: Option<u32>,
    ) -> Result<Vec<DomainEvent>, GameError> {
        if quantity == 0 {
            return Err(GameError::InvalidQuantity);
        }
        let Some(template) = self
            .shop_catalog
            .iter()
            .find(|t| t.id == template_id)
            .cloned()
        else {
            return Err(GameError::CatalogItemNotFound {
                template_id: template_id.to_string(),
            });
        };

        let repair_silver = if template.is_repair_kit {
            let budget = repair_budget_silver.unwrap_or(0);
            if budget == 0 {
                return Err(GameError::InvalidRepairBudget);
            }
            Some(budget.saturating_mul(quantity))
        } else {
            None
        };

        if !self.wallet.can_afford(payment) {
            return Err(GameError::InsufficientFunds {
                wallet: self.wallet,
                required: payment,
            });
        }

        // Default destination: Quiver for ammo if character has an active quiver, else Backpack.
        let has_quiver = self.stat_total(&StatKey::QuiverSpace) > 0;
        let destination = if template.category == ItemCategory::Ammo && has_quiver {
            ItemLocation::Quiver
        } else {
            ItemLocation::Backpack
        };

        let has_pockets = template.supports_pockets && with_pockets;
        let item_name = if has_pockets {
            format!("{} (z kieszeniami)", template.name)
        } else {
            template.name.clone()
        };

        let max_uses = template.consumable.map_or(1, |c| c.max_uses.max(1));
        let candidate = InventoryItem {
            id: 0,
            template_id: Some(template.id.clone()),
            name: item_name,
            category: template.category,
            description: template.description.clone(),
            space_taken: template.space_taken,
            quantity: if repair_silver.is_some() { 1 } else { quantity },
            location: destination,
            modifiers: normalize_status_modifiers(&template.name, template.modifiers),
            actions: template.actions,
            armor_tier: template.armor_tier,
            armor_override: None,
            has_pockets,
            container: template.container,
            consumable: template.consumable,
            current_uses: max_uses,
            repair_kit_silver: repair_silver,
            magic_capacity: template.magic_capacity,
        };

        // Deduct exact payment now that validation succeeded.
        self.wallet.try_pay(payment);
        let mut events = Vec::new();
        if !payment.is_zero() {
            events.push(DomainEvent::WalletChanged {
                wallet: self.wallet,
            });
        }

        // Auto-stack ONLY into a compatible item already inside the same destination slot.
        if let Some(existing) = self
            .inventory
            .iter_mut()
            .find(|i| i.location == destination && i.is_merge_compatible_with(&candidate))
        {
            if let (Some(cur), Some(add)) = (existing.repair_kit_silver, candidate.repair_kit_silver)
            {
                existing.repair_kit_silver = Some(cur.saturating_add(add));
            } else {
                existing.quantity = existing.quantity.saturating_add(candidate.quantity);
            }
            events.push(DomainEvent::ItemAdded {
                item: existing.clone(),
                stacked: true,
            });
            return Ok(events);
        }

        let id = self.alloc_item_id();
        let mut created = candidate;
        created.id = id;
        self.inventory.push(created.clone());
        events.push(DomainEvent::ItemAdded {
            item: created,
            stacked: false,
        });
        Ok(events)
    }

    fn add_custom_item(
        &mut self,
        draft: ItemDraft,
        location: ItemLocation,
        payment: Payment,
    ) -> Result<Vec<DomainEvent>, GameError> {
        let trimmed = draft.name.trim();
        if trimmed.is_empty() {
            return Err(GameError::EmptyItemName);
        }
        if draft.quantity == 0 {
            return Err(GameError::InvalidQuantity);
        }
        if !draft.space_taken.is_finite() || draft.space_taken < 0.0 {
            return Err(GameError::InvalidSpaceValue);
        }
        self.ensure_location_exists(location)?;
        if let Some(silver) = draft.repair_kit_silver
            && silver == 0
        {
            return Err(GameError::InvalidRepairBudget);
        }
        if !self.wallet.can_afford(payment) {
            return Err(GameError::InsufficientFunds {
                wallet: self.wallet,
                required: payment,
            });
        }

        let max_uses = draft.consumable.map_or(1, |c| c.max_uses.max(1));
        let is_repair_kit = draft.repair_kit_silver.is_some();
        let initial_location = if location == ItemLocation::Worn {
            ItemLocation::Backpack
        } else {
            location
        };
        let id = self.alloc_item_id();
        let item = InventoryItem {
            id,
            template_id: None,
            name: trimmed.to_string(),
            category: draft.category,
            description: draft.description.trim().to_string(),
            space_taken: draft.space_taken,
            quantity: if is_repair_kit { 1 } else { draft.quantity },
            location: initial_location,
            modifiers: normalize_status_modifiers(trimmed, draft.modifiers),
            actions: draft.actions,
            armor_tier: draft.armor_tier,
            armor_override: normalize_armor_override(draft.armor_tier, draft.armor_override),
            has_pockets: draft.category == ItemCategory::Clothing && draft.has_pockets,
            container: draft.container,
            consumable: draft.consumable,
            current_uses: max_uses,
            repair_kit_silver: draft.repair_kit_silver,
            magic_capacity: draft.magic_capacity,
        };

        if location == ItemLocation::Worn && !item.is_wearable() {
            return Err(GameError::ItemNotWearable { id });
        }

        self.wallet.try_pay(payment);
        let mut events = Vec::new();
        if !payment.is_zero() {
            events.push(DomainEvent::WalletChanged {
                wallet: self.wallet,
            });
        }

        self.inventory.push(item.clone());
        events.push(DomainEvent::ItemAdded {
            item,
            stacked: false,
        });

        if location == ItemLocation::Worn {
            match self.equip_item(id) {
                Ok(equip_events) => events.extend(equip_events),
                Err(err) => {
                    // Roll back item + wallet if wearing directly failed (e.g. armor slots full)
                    self.inventory.retain(|i| i.id != id);
                    self.wallet.gold = self.wallet.gold.saturating_add(payment.gold);
                    self.wallet.silver = self.wallet.silver.saturating_add(payment.silver);
                    self.wallet.copper = self.wallet.copper.saturating_add(payment.copper);
                    return Err(err);
                }
            }
        }

        Ok(events)
    }

    fn update_item(&mut self, id: u64, draft: ItemDraft) -> Result<Vec<DomainEvent>, GameError> {
        let trimmed = draft.name.trim();
        if trimmed.is_empty() {
            return Err(GameError::EmptyItemName);
        }
        if draft.quantity == 0 {
            return Err(GameError::InvalidQuantity);
        }
        if !draft.space_taken.is_finite() || draft.space_taken < 0.0 {
            return Err(GameError::InvalidSpaceValue);
        }
        if let Some(silver) = draft.repair_kit_silver
            && silver == 0
        {
            return Err(GameError::InvalidRepairBudget);
        }

        let Some(pos) = self.inventory.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };

        let existing_loc = self.inventory[pos].location;
        let is_repair_kit = draft.repair_kit_silver.is_some();
        let max_uses = draft.consumable.map_or(1, |c| c.max_uses.max(1));

        let item = &mut self.inventory[pos];
        item.name = trimmed.to_string();
        item.category = draft.category;
        item.description = draft.description.trim().to_string();
        item.space_taken = draft.space_taken;
        item.quantity = if is_repair_kit || existing_loc == ItemLocation::Worn {
            1
        } else {
            draft.quantity
        };
        item.modifiers = normalize_status_modifiers(trimmed, draft.modifiers);
        item.actions = draft.actions;
        item.armor_tier = draft.armor_tier;
        item.armor_override = normalize_armor_override(draft.armor_tier, draft.armor_override);
        item.has_pockets = draft.category == ItemCategory::Clothing && draft.has_pockets;
        item.container = draft.container;
        item.consumable = draft.consumable;
        item.current_uses = item.current_uses.clamp(1, max_uses);
        item.repair_kit_silver = draft.repair_kit_silver;
        item.magic_capacity = draft.magic_capacity;

        // If a worn item is edited to no longer be wearable, return it to Backpack.
        if item.location == ItemLocation::Worn && !item.is_wearable() {
            item.location = ItemLocation::Backpack;
        }
        let updated = item.clone();
        self.clamp_armor_damage();

        Ok(vec![DomainEvent::ItemUpdated { item: updated }])
    }

    fn move_item(
        &mut self,
        id: u64,
        destination: ItemLocation,
    ) -> Result<Vec<DomainEvent>, GameError> {
        self.ensure_location_exists(destination)?;
        let Some(pos) = self.inventory.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        let from = self.inventory[pos].location;
        if from == destination {
            return Ok(Vec::new());
        }
        if destination == ItemLocation::Worn {
            return self.equip_item(id);
        }
        let was_worn_armor = from == ItemLocation::Worn && self.inventory[pos].armor_tier.is_some();
        self.inventory[pos].location = destination;
        if from == ItemLocation::Equipped && destination != ItemLocation::Equipped {
            self.combat.clear_weapon_slots_for_item(id);
        }
        if was_worn_armor {
            self.clamp_armor_damage();
        }
        Ok(vec![DomainEvent::ItemMoved {
            id,
            from,
            to: destination,
        }])
    }

    fn equip_item(&mut self, id: u64) -> Result<Vec<DomainEvent>, GameError> {
        let Some(pos) = self.inventory.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        if !self.inventory[pos].is_wearable() {
            return Err(GameError::ItemNotWearable { id });
        }
        if self.inventory[pos].location == ItemLocation::Worn {
            return Ok(Vec::new());
        }

        let armor_tier = self.inventory[pos].armor_tier;
        let category = self.inventory[pos].category;
        let container = self.inventory[pos].container;

        // Armor slot cap check (ADR-007)
        if armor_tier.is_some() {
            let used = count_worn_armor_fragments(&self.inventory);
            let max = self.stat_total(&StatKey::MaxArmorSlots).max(0) as u32;
            if used >= max {
                return Err(GameError::ArmorSlotsFull { used, max });
            }
        }

        let mut events = Vec::new();
        let mut displaced_id = None;

        // Exclusive worn slots: max 1 Clothing outfit, max 1 Backpack, max 1 Quiver, max 1 Belt.
        if category == ItemCategory::Clothing
            && let Some(prev) = self
                .inventory
                .iter_mut()
                .find(|i| i.location == ItemLocation::Worn && i.category == ItemCategory::Clothing)
        {
            prev.location = ItemLocation::Backpack;
            displaced_id = Some(prev.id);
            events.push(DomainEvent::ItemUnequipped { id: prev.id });
        }

        if let Some(c) = container
            && let Some(prev) = self.inventory.iter_mut().find(|i| {
                i.location == ItemLocation::Worn
                    && i.container.is_some_and(|other| other.kind == c.kind)
            })
        {
            prev.location = ItemLocation::Backpack;
            displaced_id = Some(prev.id);
            events.push(DomainEvent::ItemUnequipped { id: prev.id });
        }

        // If equipping from a stack (quantity > 1), auto-split 1 unit into `Worn`.
        if self.inventory[pos].quantity > 1 {
            self.inventory[pos].quantity -= 1;
            let mut single = self.inventory[pos].clone();
            let new_id = self.alloc_item_id();
            single.id = new_id;
            single.quantity = 1;
            single.location = ItemLocation::Worn;
            self.inventory.push(single.clone());
            events.push(DomainEvent::ItemSplit {
                original_id: id,
                new_item: single,
            });
            events.push(DomainEvent::ItemEquipped {
                id: new_id,
                displaced_id,
            });
        } else {
            self.inventory[pos].location = ItemLocation::Worn;
            events.push(DomainEvent::ItemEquipped { id, displaced_id });
        }

        Ok(events)
    }

    fn unequip_item(&mut self, id: u64) -> Result<Vec<DomainEvent>, GameError> {
        let Some(pos) = self.inventory.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        if self.inventory[pos].location != ItemLocation::Worn {
            return Err(GameError::ItemNotWorn { id });
        }
        let was_armor = self.inventory[pos].armor_tier.is_some();
        self.inventory[pos].location = ItemLocation::Backpack;
        if was_armor {
            self.clamp_armor_damage();
        }
        Ok(vec![DomainEvent::ItemUnequipped { id }])
    }

    fn swap_items(&mut self, first_id: u64, second_id: u64) -> Result<Vec<DomainEvent>, GameError> {
        let Some(idx1) = self.inventory.iter().position(|i| i.id == first_id) else {
            return Err(GameError::ItemNotFound { id: first_id });
        };
        let Some(idx2) = self.inventory.iter().position(|i| i.id == second_id) else {
            return Err(GameError::ItemNotFound { id: second_id });
        };
        if idx1 == idx2 {
            return Ok(Vec::new());
        }

        let loc1 = self.inventory[idx1].location;
        let loc2 = self.inventory[idx2].location;

        if loc1 == loc2 {
            self.inventory.swap(idx1, idx2);
            return Ok(vec![DomainEvent::ItemsSwapped {
                first_id,
                second_id,
            }]);
        }

        // Cross-section swap. If neither item is in `Worn`, simply swap locations & positions.
        if loc1 != ItemLocation::Worn && loc2 != ItemLocation::Worn {
            self.inventory[idx1].location = loc2;
            self.inventory[idx2].location = loc1;
            self.inventory.swap(idx1, idx2);
            return Ok(vec![DomainEvent::ItemsSwapped {
                first_id,
                second_id,
            }]);
        }

        // One item is currently `Worn` and the other is in `other_loc`.
        let (worn_idx, other_idx, other_loc) = if loc1 == ItemLocation::Worn {
            (idx1, idx2, loc2)
        } else {
            (idx2, idx1, loc1)
        };
        let worn_id = self.inventory[worn_idx].id;
        let other_id = self.inventory[other_idx].id;

        if !self.inventory[other_idx].is_wearable() {
            return Err(GameError::ItemNotWearable { id: other_id });
        }

        let worn_is_armor = self.inventory[worn_idx].armor_tier.is_some();
        let other_is_armor = self.inventory[other_idx].armor_tier.is_some();
        if other_is_armor && !worn_is_armor {
            let used = count_worn_armor_fragments(&self.inventory);
            let max = self.stat_total(&StatKey::MaxArmorSlots).max(0) as u32;
            if used >= max {
                return Err(GameError::ArmorSlotsFull { used, max });
            }
        }

        let other_cat = self.inventory[other_idx].category;
        let other_container = self.inventory[other_idx].container;
        let mut events = Vec::new();

        // Displace any *other* worn item occupying the same exclusive slot as `other`.
        if other_cat == ItemCategory::Clothing {
            for item in &mut self.inventory {
                if item.id != worn_id
                    && item.location == ItemLocation::Worn
                    && item.category == ItemCategory::Clothing
                {
                    item.location = ItemLocation::Backpack;
                    events.push(DomainEvent::ItemUnequipped { id: item.id });
                }
            }
        }
        if let Some(c) = other_container {
            for item in &mut self.inventory {
                if item.id != worn_id
                    && item.location == ItemLocation::Worn
                    && item.container.is_some_and(|w| w.kind == c.kind)
                {
                    item.location = ItemLocation::Backpack;
                    events.push(DomainEvent::ItemUnequipped { id: item.id });
                }
            }
        }

        // Move `worn` into `other_loc` and equip `other` (splitting 1 unit if stacked).
        if self.inventory[other_idx].quantity > 1 {
            self.inventory[other_idx].quantity -= 1;
            let mut single = self.inventory[other_idx].clone();
            let new_id = self.alloc_item_id();
            single.id = new_id;
            single.quantity = 1;
            single.location = ItemLocation::Worn;
            self.inventory[worn_idx].location = other_loc;
            self.inventory.push(single.clone());
            events.push(DomainEvent::ItemSplit {
                original_id: other_id,
                new_item: single,
            });
        } else {
            self.inventory[worn_idx].location = other_loc;
            self.inventory[other_idx].location = ItemLocation::Worn;
            self.inventory.swap(worn_idx, other_idx);
        }

        if worn_is_armor && !other_is_armor {
            self.clamp_armor_damage();
        }

        events.push(DomainEvent::ItemsSwapped {
            first_id,
            second_id,
        });
        Ok(events)
    }

    fn move_item_relative(
        &mut self,
        id: u64,
        anchor_id: u64,
        after: bool,
    ) -> Result<Vec<DomainEvent>, GameError> {
        let Some(src_pos) = self.inventory.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        let Some(anchor_pos) = self.inventory.iter().position(|i| i.id == anchor_id) else {
            return Err(GameError::ItemNotFound { id: anchor_id });
        };
        if id == anchor_id {
            return Ok(Vec::new());
        }

        let from = self.inventory[src_pos].location;
        let destination = self.inventory[anchor_pos].location;

        // If moving into `Worn` from another section, delegate equip validation/splitting first,
        // then reposition the newly worn item relative to `anchor_id`.
        if destination == ItemLocation::Worn && from != ItemLocation::Worn {
            let mut events = self.equip_item(id)?;
            let worn_id = events
                .iter()
                .rev()
                .find_map(|e| match e {
                    DomainEvent::ItemEquipped { id: eq_id, .. } => Some(*eq_id),
                    _ => None,
                })
                .unwrap_or(id);
            if let Some(cur_pos) = self.inventory.iter().position(|i| i.id == worn_id) {
                let item = self.inventory.remove(cur_pos);
                if let Some(new_anchor_pos) =
                    self.inventory.iter().position(|i| i.id == anchor_id)
                {
                    let insert_idx = if after {
                        new_anchor_pos + 1
                    } else {
                        new_anchor_pos
                    };
                    self.inventory.insert(insert_idx, item);
                } else {
                    self.inventory.push(item);
                }
            }
            events.push(DomainEvent::ItemReordered {
                id: worn_id,
                location: ItemLocation::Worn,
            });
            return Ok(events);
        }

        let mut item = self.inventory.remove(src_pos);
        let was_worn_armor = from == ItemLocation::Worn
            && destination != ItemLocation::Worn
            && item.armor_tier.is_some();
        item.location = destination;

        let new_anchor_pos = self
            .inventory
            .iter()
            .position(|i| i.id == anchor_id)
            .unwrap_or(self.inventory.len());
        let insert_idx = if after {
            (new_anchor_pos + 1).min(self.inventory.len())
        } else {
            new_anchor_pos
        };
        self.inventory.insert(insert_idx, item);

        if was_worn_armor {
            self.clamp_armor_damage();
        }

        let mut events = Vec::new();
        if from != destination {
            events.push(DomainEvent::ItemMoved {
                id,
                from,
                to: destination,
            });
        }
        events.push(DomainEvent::ItemReordered {
            id,
            location: destination,
        });
        Ok(events)
    }

    fn split_item(&mut self, id: u64, split_amount: u32) -> Result<Vec<DomainEvent>, GameError> {
        let Some(pos) = self.inventory.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        let available = self.inventory[pos].splittable_amount();
        if self.inventory[pos].location == ItemLocation::Worn
            || split_amount == 0
            || split_amount >= available
        {
            return Err(GameError::CannotSplit {
                id,
                amount: split_amount,
                available,
            });
        }

        let new_id = self.alloc_item_id();
        let mut new_item = self.inventory[pos].clone();
        new_item.id = new_id;

        if let Some(rem_silver) = self.inventory[pos].repair_kit_silver {
            // Unified Repair Kit splits by remaining_silver, staying in the same section.
            self.inventory[pos].repair_kit_silver = Some(rem_silver - split_amount);
            new_item.repair_kit_silver = Some(split_amount);
            new_item.quantity = 1;
        } else {
            self.inventory[pos].quantity -= split_amount;
            new_item.quantity = split_amount;
            // Any partial uses on an opened consumable stay on the original stack;
            // the split-off stack gets full uses.
            if let Some(spec) = new_item.consumable {
                new_item.current_uses = spec.max_uses.max(1);
            }
        }

        // Insert right after the original card so both stacks stay adjacent in the same section.
        self.inventory.insert(pos + 1, new_item.clone());
        Ok(vec![DomainEvent::ItemSplit {
            original_id: id,
            new_item,
        }])
    }

    fn merge_items(
        &mut self,
        target_id: u64,
        source_id: u64,
    ) -> Result<Vec<DomainEvent>, GameError> {
        if target_id == source_id {
            return Err(GameError::CannotMerge {
                target_id,
                source_id,
            });
        }
        let Some(target_pos) = self.inventory.iter().position(|i| i.id == target_id) else {
            return Err(GameError::ItemNotFound { id: target_id });
        };
        let Some(source_pos) = self.inventory.iter().position(|i| i.id == source_id) else {
            return Err(GameError::ItemNotFound { id: source_id });
        };

        let same_location = self.inventory[target_pos].location == self.inventory[source_pos].location;
        if !same_location
            || !self.inventory[target_pos].is_merge_compatible_with(&self.inventory[source_pos])
        {
            return Err(GameError::CannotMerge {
                target_id,
                source_id,
            });
        }

        let source = self.inventory.remove(source_pos);
        let adjusted_target = if source_pos < target_pos {
            target_pos - 1
        } else {
            target_pos
        };
        let target = &mut self.inventory[adjusted_target];

        if let (Some(t_silver), Some(s_silver)) =
            (target.repair_kit_silver, source.repair_kit_silver)
        {
            target.repair_kit_silver = Some(t_silver.saturating_add(s_silver));
        } else {
            target.quantity = target.quantity.saturating_add(source.quantity);
            if let Some(spec) = target.consumable {
                let max_uses = spec.max_uses.max(1);
                if target.current_uses == max_uses && source.current_uses < max_uses {
                    target.current_uses = source.current_uses;
                }
            }
        }

        Ok(vec![DomainEvent::ItemsMerged {
            target_id,
            removed_ids: vec![source_id],
        }])
    }

    fn merge_all_duplicates(&mut self, location: ItemLocation) -> Result<Vec<DomainEvent>, GameError> {
        self.ensure_location_exists(location)?;
        if location == ItemLocation::Worn {
            return Ok(Vec::new());
        }

        let mut events = Vec::new();
        let mut i = 0;
        while i < self.inventory.len() {
            if self.inventory[i].location != location {
                i += 1;
                continue;
            }
            let target_id = self.inventory[i].id;
            let mut removed_ids = Vec::new();
            let mut j = i + 1;
            while j < self.inventory.len() {
                if self.inventory[j].location == location
                    && self.inventory[i].is_merge_compatible_with(&self.inventory[j])
                {
                    let src = self.inventory.remove(j);
                    removed_ids.push(src.id);
                    if let (Some(t_silver), Some(s_silver)) =
                        (self.inventory[i].repair_kit_silver, src.repair_kit_silver)
                    {
                        self.inventory[i].repair_kit_silver =
                            Some(t_silver.saturating_add(s_silver));
                    } else {
                        self.inventory[i].quantity =
                            self.inventory[i].quantity.saturating_add(src.quantity);
                        if let Some(spec) = self.inventory[i].consumable {
                            let max_uses = spec.max_uses.max(1);
                            if self.inventory[i].current_uses == max_uses
                                && src.current_uses < max_uses
                            {
                                self.inventory[i].current_uses = src.current_uses;
                            }
                        }
                    }
                } else {
                    j += 1;
                }
            }
            if !removed_ids.is_empty() {
                events.push(DomainEvent::ItemsMerged {
                    target_id,
                    removed_ids,
                });
            }
            i += 1;
        }
        Ok(events)
    }

    fn use_item(
        &mut self,
        id: u64,
        heal_override: Option<i32>,
    ) -> Result<Vec<DomainEvent>, GameError> {
        let Some(pos) = self.inventory.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        let Some(spec) = self.inventory[pos].consumable else {
            return Err(GameError::ItemNotConsumable { id });
        };

        let heal_amount = match spec.effect {
            crate::items::ConsumableEffect::FixedHeal { amount } => Some(amount.max(0)),
            crate::items::ConsumableEffect::DynamicHeal => heal_override.map(|v| v.max(0)),
            crate::items::ConsumableEffect::GenericUse => None,
        };

        let max_uses = spec.max_uses.max(1);
        let item = &mut self.inventory[pos];
        let mut removed = false;
        if item.current_uses > 1 {
            item.current_uses -= 1;
        } else if item.quantity > 1 {
            item.quantity -= 1;
            item.current_uses = max_uses;
        } else {
            removed = true;
        }

        let (remaining_uses, remaining_quantity) = if removed {
            self.inventory.remove(pos);
            (0, 0)
        } else {
            (self.inventory[pos].current_uses, self.inventory[pos].quantity)
        };

        if let Some(h) = heal_amount {
            self.combat.heal_base_hp(h);
        }

        Ok(vec![DomainEvent::ItemUsed {
            id,
            remaining_uses,
            remaining_quantity,
            removed,
            heal_amount,
        }])
    }

    fn apply_damage(
        &mut self,
        damage_type: DamageType,
        amount: i32,
    ) -> Result<Vec<DomainEvent>, GameError> {
        if amount < 0 {
            return Err(GameError::NegativeDamageAmount);
        }
        let (mitigation, armor_absorbed, base_hp_damage) = match damage_type {
            DamageType::Physical => {
                let armor = self.armor_snapshot();
                let mana_dr = self.combat.active_buff(ManaBuffKind::DamageReduction);
                let mitigation = armor.total_reduction.saturating_add(mana_dr);
                let effective = (amount - mitigation).max(0);
                let armor_avail = armor.armor_current_hp.max(0);
                let absorbed = effective.min(armor_avail);
                self.armor_damage_taken = self
                    .armor_damage_taken
                    .saturating_add(absorbed)
                    .clamp(0, armor.armor_max_hp);
                let overflow = (effective - absorbed).max(0);
                if overflow > 0 {
                    self.combat.damage_taken_base =
                        self.combat.damage_taken_base.saturating_add(overflow);
                }
                (mitigation, absorbed, overflow)
            }
            DamageType::Magical => {
                self.combat.damage_taken_base =
                    self.combat.damage_taken_base.saturating_add(amount);
                (0, 0, amount)
            }
        };

        Ok(vec![DomainEvent::DamageApplied {
            damage_type,
            raw_amount: amount,
            mitigation,
            armor_absorbed,
            base_hp_damage,
        }])
    }

    fn adjust_base_health(&mut self, delta: i32) -> Result<Vec<DomainEvent>, GameError> {
        if delta > 0 {
            self.combat.heal_base_hp(delta);
        } else if delta < 0 {
            self.combat.damage_taken_base = self
                .combat
                .damage_taken_base
                .saturating_add(delta.saturating_abs());
        }
        let max_hp = self.stat_total(&StatKey::MaxHp).max(0);
        let current_hp = (max_hp - self.combat.damage_taken_base).max(0);
        Ok(vec![DomainEvent::BaseHealthAdjusted {
            delta,
            current_hp,
            max_hp,
        }])
    }

    fn set_action_points(&mut self, value: f64) -> Result<Vec<DomainEvent>, GameError> {
        if !value.is_finite() || value < 0.0 {
            return Err(GameError::InvalidActionPoints);
        }
        let max_ap = f64::from(self.stat_total(&StatKey::MaxAp).max(0));
        let clamped = ((value.clamp(0.0, max_ap)) * 100.0).round() / 100.0;
        self.combat.current_ap = Some(clamped);
        Ok(vec![DomainEvent::ActionPointsChanged {
            current_ap: clamped,
            max_ap,
        }])
    }

    fn modify_action_points(&mut self, delta: f64) -> Result<Vec<DomainEvent>, GameError> {
        if !delta.is_finite() {
            return Err(GameError::InvalidActionPoints);
        }
        let max_ap = f64::from(self.stat_total(&StatKey::MaxAp).max(0));
        let cur = self.combat.effective_current_ap(max_ap);
        let next = (((cur + delta).clamp(0.0, max_ap)) * 100.0).round() / 100.0;
        self.combat.current_ap = Some(next);
        Ok(vec![DomainEvent::ActionPointsChanged {
            current_ap: next,
            max_ap,
        }])
    }

    fn next_round(&mut self) -> Result<Vec<DomainEvent>, GameError> {
        self.combat.mana_buffs.clear();
        self.combat.mana_spent_this_turn = 0;
        self.combat.weapon_slots.clear();
        self.combat.round_number = self.combat.round_number.saturating_add(1);
        let max_ap = f64::from(self.stat_total(&StatKey::MaxAp).max(0));
        self.combat.current_ap = Some(max_ap);
        Ok(vec![DomainEvent::RoundAdvanced {
            round_number: self.combat.round_number,
            current_ap: max_ap,
        }])
    }

    fn set_current_mana(&mut self, value: i32) -> Result<Vec<DomainEvent>, GameError> {
        let max_mana = self.stat_total(&StatKey::MaxMana).max(0);
        let clamped = value.clamp(0, max_mana);
        self.combat.current_mana = Some(clamped);
        Ok(vec![DomainEvent::ManaChanged {
            current_mana: clamped,
            max_mana,
            mana_spent_this_turn: self.combat.mana_spent_this_turn,
        }])
    }

    fn activate_mana_effects(
        &mut self,
        buffs: BTreeMap<ManaBuffKind, i32>,
    ) -> Result<Vec<DomainEvent>, GameError> {
        let total_cost: i32 = buffs.values().copied().filter(|&v| v > 0).sum();
        if total_cost <= 0 {
            return Err(GameError::EmptyManaActivation);
        }
        let snap = self.combat_snapshot();
        if total_cost > snap.current_mana || total_cost > snap.turn_mana_available {
            return Err(GameError::InsufficientMana {
                required: total_cost,
                available: snap.current_mana,
                turn_available: snap.turn_mana_available,
            });
        }

        let new_mana = (snap.current_mana - total_cost).max(0);
        self.combat.current_mana = Some(new_mana);
        self.combat.mana_spent_this_turn =
            self.combat.mana_spent_this_turn.saturating_add(total_cost);

        let mut healed_hp = 0i32;
        let mut added_ap = 0i32;
        for (kind, val) in buffs {
            if val <= 0 {
                continue;
            }
            if kind == ManaBuffKind::Heal {
                healed_hp = healed_hp.saturating_add(self.combat.heal_base_hp(val));
            } else {
                if kind == ManaBuffKind::ActionPoints {
                    added_ap = added_ap.saturating_add(val);
                }
                let entry = self.combat.mana_buffs.entry(kind).or_insert(0);
                *entry = entry.saturating_add(val);
            }
        }

        // Extra AP from `Akcje` mana buff immediately grants usable AP this round.
        if added_ap > 0 {
            let new_max_ap = f64::from(self.stat_total(&StatKey::MaxAp).max(0));
            let next_ap = (snap.current_ap + f64::from(added_ap)).clamp(0.0, new_max_ap);
            self.combat.current_ap = Some((next_ap * 100.0).round() / 100.0);
        }

        Ok(vec![DomainEvent::ManaEffectsActivated {
            total_cost,
            healed_hp,
        }])
    }

    fn cancel_mana_effects(&mut self) -> Result<Vec<DomainEvent>, GameError> {
        self.combat.mana_buffs.clear();
        let new_max_ap = f64::from(self.stat_total(&StatKey::MaxAp).max(0));
        if let Some(cur) = self.combat.current_ap {
            self.combat.current_ap = Some(cur.clamp(0.0, new_max_ap));
        }
        Ok(vec![DomainEvent::ManaEffectsCancelled])
    }

    fn end_day(&mut self) -> Result<Vec<DomainEvent>, GameError> {
        self.combat.mana_buffs.clear();
        self.combat.mana_spent_this_turn = 0;
        let max_mana = self.stat_total(&StatKey::MaxMana).max(0);
        self.combat.current_mana = Some(max_mana);
        Ok(vec![DomainEvent::DayEnded {
            current_mana: max_mana,
            max_mana,
        }])
    }

    fn heal_remaining_mana(&mut self) -> Result<Vec<DomainEvent>, GameError> {
        let snap = self.combat_snapshot();
        if snap.current_mana <= 0 {
            return Err(GameError::EmptyManaActivation);
        }
        let spend = snap.current_mana;
        self.combat.current_mana = Some(0);
        let healed_hp = self.combat.heal_base_hp(spend);
        Ok(vec![DomainEvent::ManaEffectsActivated {
            total_cost: spend,
            healed_hp,
        }])
    }

    fn set_weapon_slot_card(
        &mut self,
        item_id: u64,
        slot_index: usize,
        card_value: Option<i32>,
    ) -> Result<Vec<DomainEvent>, GameError> {
        if !self.inventory.iter().any(|i| i.id == item_id) {
            return Err(GameError::ItemNotFound { id: item_id });
        }
        let entry = self
            .combat
            .weapon_slots
            .entry((item_id, slot_index))
            .or_default();
        entry.card_input = card_value;
        entry.override_action_index = None;
        Ok(vec![DomainEvent::WeaponSlotUpdated {
            item_id,
            slot_index,
        }])
    }

    fn select_weapon_slot_action(
        &mut self,
        item_id: u64,
        slot_index: usize,
        action_index: usize,
    ) -> Result<Vec<DomainEvent>, GameError> {
        let Some(item) = self.inventory.iter().find(|i| i.id == item_id) else {
            return Err(GameError::ItemNotFound { id: item_id });
        };
        let card_input = self
            .combat
            .weapon_slots
            .get(&(item_id, slot_index))
            .and_then(|s| s.card_input);
        let Some(card_val) = card_input else {
            return Err(GameError::WeaponSlotHasNoAction {
                item_id,
                slot_index,
            });
        };
        let Some(act) = item.actions.get(action_index) else {
            return Err(GameError::WeaponActionNotUnlocked {
                item_id,
                slot_index,
                action_index,
            });
        };
        if act.card_value > card_val {
            return Err(GameError::WeaponActionNotUnlocked {
                item_id,
                slot_index,
                action_index,
            });
        }
        let entry = self
            .combat
            .weapon_slots
            .entry((item_id, slot_index))
            .or_default();
        entry.override_action_index = Some(action_index);
        Ok(vec![DomainEvent::WeaponSlotUpdated {
            item_id,
            slot_index,
        }])
    }

    fn use_weapon_slot_action(
        &mut self,
        item_id: u64,
        slot_index: usize,
    ) -> Result<Vec<DomainEvent>, GameError> {
        let Some(item) = self.inventory.iter().find(|i| i.id == item_id) else {
            return Err(GameError::ItemNotFound { id: item_id });
        };
        let slot_state = self
            .combat
            .weapon_slots
            .get(&(item_id, slot_index))
            .cloned()
            .unwrap_or_default();
        if slot_state.used {
            return Err(GameError::WeaponSlotAlreadyUsed {
                item_id,
                slot_index,
            });
        }

        let (action_name, ap_cost) = match resolve_slot_actions(
            &item.actions,
            slot_state.card_input,
            slot_state.override_action_index,
        ) {
            SlotActionResolution::Unlocked { primary, .. } => {
                (primary.action_name.clone(), primary.action_cost.max(0.0))
            }
            _ => {
                return Err(GameError::WeaponSlotHasNoAction {
                    item_id,
                    slot_index,
                });
            }
        };

        let max_ap = f64::from(self.stat_total(&StatKey::MaxAp).max(0));
        let cur_ap = self.combat.effective_current_ap(max_ap);
        if ap_cost > 0.0 && cur_ap + 1e-6 < ap_cost {
            return Err(GameError::InsufficientActionPoints {
                required: ap_cost,
                available: cur_ap,
            });
        }

        let next_ap = (((cur_ap - ap_cost).max(0.0)) * 100.0).round() / 100.0;
        self.combat.current_ap = Some(next_ap);
        let entry = self
            .combat
            .weapon_slots
            .entry((item_id, slot_index))
            .or_default();
        entry.used = true;
        entry.paid_ap_cost = ap_cost;

        Ok(vec![DomainEvent::WeaponActionUsed {
            item_id,
            slot_index,
            action_name,
            ap_cost,
        }])
    }

    fn undo_weapon_slot_action(
        &mut self,
        item_id: u64,
        slot_index: usize,
    ) -> Result<Vec<DomainEvent>, GameError> {
        if !self.inventory.iter().any(|i| i.id == item_id) {
            return Err(GameError::ItemNotFound { id: item_id });
        }
        let paid = match self.combat.weapon_slots.get_mut(&(item_id, slot_index)) {
            Some(slot) if slot.used => {
                slot.used = false;
                let p = slot.paid_ap_cost;
                slot.paid_ap_cost = 0.0;
                p
            }
            _ => return Ok(Vec::new()),
        };

        if paid > 0.0 {
            let max_ap = f64::from(self.stat_total(&StatKey::MaxAp).max(0));
            let cur_ap = self.combat.effective_current_ap(max_ap);
            let next_ap = (((cur_ap + paid).min(max_ap)) * 100.0).round() / 100.0;
            self.combat.current_ap = Some(next_ap);
        }

        Ok(vec![DomainEvent::WeaponActionUndone {
            item_id,
            slot_index,
            refunded_ap: paid,
        }])
    }

    fn modify_item_quantity(
        &mut self,
        id: u64,
        delta: i32,
    ) -> Result<Vec<DomainEvent>, GameError> {
        let Some(pos) = self.inventory.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        if delta == 0 {
            return Ok(Vec::new());
        }
        let next_qty = i64::from(self.inventory[pos].quantity) + i64::from(delta);
        if next_qty <= 0 {
            let was_worn_armor = self.inventory[pos].location == ItemLocation::Worn
                && self.inventory[pos].armor_tier.is_some();
            self.inventory.remove(pos);
            self.combat.clear_weapon_slots_for_item(id);
            if was_worn_armor {
                self.clamp_armor_damage();
            }
            Ok(vec![DomainEvent::ItemQuantityChanged {
                id,
                quantity: 0,
                removed: true,
            }])
        } else {
            let clamped = next_qty.min(i64::from(u32::MAX)) as u32;
            self.inventory[pos].quantity = clamped;
            Ok(vec![DomainEvent::ItemQuantityChanged {
                id,
                quantity: clamped,
                removed: false,
            }])
        }
    }

    fn status_effect_mut(&mut self, id: u64) -> Result<&mut StatusEffect, GameError> {
        self.status_effects
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or(GameError::StatusNotFound { id })
    }

    fn with_calculator<T>(&self, f: impl FnOnce(&StatCalculator<'_>) -> T) -> T {
        let statuses = StatusEffectProvider(&self.status_effects);
        let equipment = EquipmentModifierProvider(&self.inventory);
        let mana = ManaBuffProvider(&self.combat.mana_buffs);
        let custom = SliceModifierProvider(&self.custom_modifiers);
        let mut calc = StatCalculator::with_base_scaling(&self.rules);
        calc.add_provider(&equipment);
        calc.add_provider(&statuses);
        calc.add_provider(&mana);
        calc.add_provider(&custom);
        f(&calc)
    }

    /// Compute the full live [`CombatSnapshot`] (HP, armor, mitigation, AP, mana, stamina slots).
    pub fn combat_snapshot(&self) -> CombatSnapshot {
        let stats = self.snapshot();
        let armor = self.armor_snapshot();

        let base_max_hp = stats.max_hp.total.max(0);
        let damage_taken_base = self.combat.damage_taken_base.max(0);
        let base_current_hp = (base_max_hp - damage_taken_base).max(0);

        let mana_damage_reduction = self.combat.active_buff(ManaBuffKind::DamageReduction);
        let total_mitigation = armor
            .total_reduction
            .saturating_add(mana_damage_reduction);

        let max_ap = f64::from(stats.max_ap.total.max(0));
        let current_ap = self.combat.effective_current_ap(max_ap);

        let max_mana = stats.max_mana.total.max(0);
        let current_mana = self.combat.effective_current_mana(max_mana);
        let mana_per_turn = stats.mana_per_turn.total.max(0);
        let mana_spent_this_turn = self.combat.mana_spent_this_turn.max(0);

        let turn_mana_max = mana_per_turn.min(current_mana.saturating_add(mana_spent_this_turn));
        let turn_mana_current = (turn_mana_max - mana_spent_this_turn).max(0);
        let turn_mana_available = current_mana.min((mana_per_turn - mana_spent_this_turn).max(0));

        let stamina_slots = stats.max_stamina.total.max(1) as usize;

        CombatSnapshot {
            round_number: self.combat.round_number.max(1),
            base_current_hp,
            base_max_hp,
            damage_taken_base,
            armor_current_hp: armor.armor_current_hp,
            armor_max_hp: armor.armor_max_hp,
            total_current_hp: base_current_hp.saturating_add(armor.armor_current_hp),
            total_max_hp: base_max_hp.saturating_add(armor.armor_max_hp),
            armor_reduction: armor.total_reduction,
            mana_damage_reduction,
            total_mitigation,
            current_ap,
            max_ap,
            current_mana,
            max_mana,
            mana_per_turn,
            mana_spent_this_turn,
            turn_mana_current,
            turn_mana_max,
            turn_mana_available,
            mana_buffs: self.combat.mana_buffs.clone(),
            stamina_slots,
        }
    }

    /// Compute the full [`CharacterStatsSnapshot`] for the current state.
    pub fn snapshot(&self) -> CharacterStatsSnapshot {
        self.with_calculator(|calc| calc.snapshot(&self.character))
    }

    /// Compute the full [`StatBreakdown`] for any [`StatKey`].
    pub fn stat_breakdown(&self, stat: &StatKey) -> StatBreakdown {
        self.with_calculator(|calc| calc.stat_breakdown(&self.character, stat))
    }

    /// Shorthand for `self.stat_breakdown(stat).total`.
    pub fn stat_total(&self, stat: &StatKey) -> i32 {
        self.stat_breakdown(stat).total
    }

    /// Compute the derivative-eligible [`StatBreakdown`] (excluding `AttributeOnly` bonuses).
    pub fn stat_breakdown_for_derivatives(&self, stat: &StatKey) -> StatBreakdown {
        self.with_calculator(|calc| calc.stat_breakdown_for_derivatives(&self.character, stat))
    }

    /// Shorthand for `self.stat_breakdown_for_derivatives(stat).total`.
    pub fn stat_total_for_derivatives(&self, stat: &StatKey) -> i32 {
        self.stat_breakdown_for_derivatives(stat).total
    }

    /// Reworked pooled armor snapshot (`ADR-007`).
    pub fn armor_snapshot(&self) -> ArmorSnapshot {
        let max_slots = self.stat_total(&StatKey::MaxArmorSlots);
        compute_armor_snapshot(&self.inventory, max_slots, self.armor_damage_taken)
    }

    /// Used vs. maximum space across all built-in and custom inventory sections.
    pub fn inventory_spaces(&self) -> InventorySpaceSnapshot {
        let max_quick = self.stat_breakdown(&StatKey::QuickSpace).raw_total;
        let max_backpack = self.stat_breakdown(&StatKey::BackpackSpace).raw_total;
        let max_back = self.stat_breakdown(&StatKey::BackSpace).raw_total;
        let max_quiver = self.stat_breakdown(&StatKey::QuiverSpace).raw_total;
        compute_inventory_spaces(
            &self.inventory,
            &self.custom_categories,
            self.wallet,
            self.rules.coin_weights,
            max_quick,
            max_backpack,
            max_back,
            max_quiver,
            self.stash_max_space,
        )
    }

    /// IDs of items in the same section that can be losslessly merged into `item_id`.
    pub fn mergeable_peer_ids(&self, item_id: u64) -> Vec<u64> {
        let Some(target) = self.inventory.iter().find(|i| i.id == item_id) else {
            return Vec::new();
        };
        if target.location == ItemLocation::Worn {
            return Vec::new();
        }
        self.inventory
            .iter()
            .filter(|other| {
                other.id != item_id
                    && other.location == target.location
                    && target.is_merge_compatible_with(other)
            })
            .map(|other| other.id)
            .collect()
    }

    /// True if `location` contains at least one pair of merge-compatible stacks.
    pub fn section_has_mergeable_duplicates(&self, location: ItemLocation) -> bool {
        if location == ItemLocation::Worn {
            return false;
        }
        let in_loc: Vec<&InventoryItem> = self
            .inventory
            .iter()
            .filter(|i| i.location == location)
            .collect();
        for (idx, a) in in_loc.iter().enumerate() {
            for b in in_loc.iter().skip(idx + 1) {
                if a.is_merge_compatible_with(b) {
                    return true;
                }
            }
        }
        false
    }

    /// Filter the mutable shop catalog by top-level [`ShopTab`] and accent-insensitive query.
    pub fn shop_items(&self, tab: ShopTab, query: &str) -> Vec<&ItemTemplate> {
        self.shop_catalog
            .iter()
            .filter(|item| {
                (tab == ShopTab::All || item.category.shop_tab() == tab)
                    && item.matches_query(query)
            })
            .collect()
    }
}

impl Default for GameEngine {
    fn default() -> Self {
        Self::new("Kajzer")
    }
}

fn normalize_armor_override(
    tier: Option<crate::items::ArmorTier>,
    override_stats: Option<Box<crate::items::ArmorTierStats>>,
) -> Option<Box<crate::items::ArmorTierStats>> {
    let tier = tier?;
    let raw = *override_stats?;
    let clean = crate::items::ArmorTierStats {
        hp_per_fragment: raw.hp_per_fragment.max(0),
        reduction_per_fragment: raw.reduction_per_fragment.max(0),
        defense_penalty: if raw.defense_penalty.is_finite() {
            raw.defense_penalty.max(0.0)
        } else {
            0.0
        },
        ap_penalty: if raw.ap_penalty.is_finite() {
            raw.ap_penalty.max(0.0)
        } else {
            0.0
        },
        stamina_penalty: if raw.stamina_penalty.is_finite() {
            raw.stamina_penalty.max(0.0)
        } else {
            0.0
        },
        movement_penalty: if raw.movement_penalty.is_finite() {
            raw.movement_penalty.max(0.0)
        } else {
            0.0
        },
    };
    if crate::items::armor_stats_eq(clean, tier.stats()) {
        None
    } else {
        Some(Box::new(clean))
    }
}
