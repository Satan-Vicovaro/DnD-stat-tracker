#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod character;
pub mod engine;
pub mod rules;
pub mod stats;
pub mod status;

pub use character::{AttributeBonus, Character, CharacterError, CoreAttributes, CoreStat};
pub use engine::{DomainEvent, GameCommand, GameEngine, GameError};
pub use rules::{ProgressionRules, Ruleset, ScalingSource, ScalingTerm, StatScalingRule};
pub use stats::{
    BaseScalingProvider, BonusScope, CharacterStatsSnapshot, Modifier, ModifierOp,
    ModifierProvider, StatBreakdown, StatCalculator, StatContribution, StatKey, StatQuery,
    round_stat,
};
pub use status::{StatusEffect, StatusEffectProvider};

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
