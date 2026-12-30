#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod catalog;
pub mod character;
pub mod combat;
pub mod economy;
pub mod engine;
pub mod inventory;
pub mod items;
pub mod protocol;
pub mod rules;
pub mod stats;
pub mod status;
pub mod wagon;

pub use catalog::default_shop_catalog;
pub use character::{AttributeBonus, Character, CharacterError, CoreAttributes, CoreStat};
pub use combat::{
    CombatSnapshot, CombatState, DamageType, ManaBuffKind, ManaBuffProvider, RollEvaluation,
    SlotActionResolution, ULTIMATE_CARD_VALUE, WeaponSlotState, evaluate_roll_formula,
    resolve_slot_actions,
};
pub use economy::{CoinType, CoinWeights, Payment, Wallet};
pub use engine::{DomainEvent, GameCommand, GameEngine, GameError};
pub use inventory::{
    ArmorSnapshot, CustomCategory, CustomCategorySpaceSnapshot, EquipmentModifierProvider,
    InventorySpaceSnapshot, SlotSpaceSnapshot, WornArmorFragment,
};
pub use items::{
    ActionCard, ArmorTier, ArmorTierStats, CLOTHING_POCKETS_PRICE_MULT,
    CLOTHING_POCKETS_SPACE_BONUS, ConsumableEffect, ConsumableSpec, ContainerKind, ContainerSpec,
    InventoryItem, ItemCategory, ItemDraft, ItemLocation, ItemPrice, ItemTemplate,
    REPAIR_KIT_COST_MULT, REPAIR_KIT_SPACE_PER_SILVER, ShopTab, clothing_suggested_unit_cost,
    normalize_search_text, repair_kit_suggested_cost,
};
pub use protocol::{
    AccountRole, ClientWsMessage, GmCharacterSummary, GmWsMessage, RollDie, RollEntry,
    ServerWsMessage,
};
pub use rules::{ProgressionRules, Ruleset, ScalingSource, ScalingTerm, StatScalingRule};
pub use stats::{
    BaseScalingProvider, BonusScope, CharacterStatsSnapshot, Modifier, ModifierOp,
    ModifierProvider, StatBreakdown, StatCalculator, StatContribution, StatKey, StatQuery,
    round_stat,
};
pub use status::{StatusEffect, StatusEffectProvider};
pub use wagon::{WagonCommand, WagonState};

/// Workspace readiness marker used by `app-web` smoke wiring.
pub fn workspace_ready() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_core_workspace_ready() {
        assert!(workspace_ready());
    }
}
