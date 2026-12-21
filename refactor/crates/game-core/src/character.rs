use std::fmt;

use serde::{Deserialize, Serialize};

use crate::rules::Ruleset;
use crate::stats::{BonusScope, StatKey};

/// The four primary character attributes that players spend stat points on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoreStat {
    Str,
    Dex,
    Wis,
    Cha,
}

impl CoreStat {
    pub const ALL: [CoreStat; 4] = [CoreStat::Str, CoreStat::Dex, CoreStat::Wis, CoreStat::Cha];

    pub fn to_stat_key(self) -> StatKey {
        match self {
            CoreStat::Str => StatKey::Str,
            CoreStat::Dex => StatKey::Dex,
            CoreStat::Wis => StatKey::Wis,
            CoreStat::Cha => StatKey::Cha,
        }
    }
}

/// Innate / GM bonus values on a single core attribute, split by whether they
/// cascade into derived stats (`with_derivatives`) or affect only the attribute (`attribute_only`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AttributeBonus {
    /// Option 1: adds to the attribute AND flows into derived stats (e.g. `DEX -> Defense`).
    pub with_derivatives: i32,
    /// Option 2: adds ONLY to the attribute itself without changing derived stats.
    pub attribute_only: i32,
}

impl AttributeBonus {
    pub fn get(&self, scope: BonusScope) -> i32 {
        match scope {
            BonusScope::WithDerivatives => self.with_derivatives,
            BonusScope::AttributeOnly => self.attribute_only,
        }
    }

    fn get_mut(&mut self, scope: BonusScope) -> &mut i32 {
        match scope {
            BonusScope::WithDerivatives => &mut self.with_derivatives,
            BonusScope::AttributeOnly => &mut self.attribute_only,
        }
    }
}

/// Allocated base points and direct innate/GM bonus modifiers for the four core attributes.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CoreAttributes {
    pub base_str: i32,
    pub base_dex: i32,
    pub base_wis: i32,
    pub base_cha: i32,
    pub bonus_str: AttributeBonus,
    pub bonus_dex: AttributeBonus,
    pub bonus_wis: AttributeBonus,
    pub bonus_cha: AttributeBonus,
}

impl CoreAttributes {
    /// Allocated (point-buy) value of a core attribute (`>= 0`).
    pub fn base(&self, stat: CoreStat) -> i32 {
        match stat {
            CoreStat::Str => self.base_str,
            CoreStat::Dex => self.base_dex,
            CoreStat::Wis => self.base_wis,
            CoreStat::Cha => self.base_cha,
        }
    }

    /// Direct innate/manual bonus (or penalty) on a core attribute for a specific [`BonusScope`].
    pub fn bonus(&self, stat: CoreStat, scope: BonusScope) -> i32 {
        self.bonus_pair(stat).get(scope)
    }

    /// Both bonus components (`with_derivatives` and `attribute_only`) for `stat`.
    pub fn bonus_pair(&self, stat: CoreStat) -> AttributeBonus {
        match stat {
            CoreStat::Str => self.bonus_str,
            CoreStat::Dex => self.bonus_dex,
            CoreStat::Wis => self.bonus_wis,
            CoreStat::Cha => self.bonus_cha,
        }
    }

    /// Total stat points allocated across all four base attributes.
    pub fn total_spent(&self) -> i32 {
        self.base_str
            .saturating_add(self.base_dex)
            .saturating_add(self.base_wis)
            .saturating_add(self.base_cha)
    }

    fn base_mut(&mut self, stat: CoreStat) -> &mut i32 {
        match stat {
            CoreStat::Str => &mut self.base_str,
            CoreStat::Dex => &mut self.base_dex,
            CoreStat::Wis => &mut self.base_wis,
            CoreStat::Cha => &mut self.base_cha,
        }
    }

    fn bonus_pair_mut(&mut self, stat: CoreStat) -> &mut AttributeBonus {
        match stat {
            CoreStat::Str => &mut self.bonus_str,
            CoreStat::Dex => &mut self.bonus_dex,
            CoreStat::Wis => &mut self.bonus_wis,
            CoreStat::Cha => &mut self.bonus_cha,
        }
    }
}

/// Validation errors returned by character stat/level mutations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CharacterError {
    /// Attempted to set or lower character level below `1`.
    LevelBelowMinimum,
    /// Attempted to decrease a base attribute below `0`.
    StatBelowZero { stat: CoreStat },
    /// Attempted to spend more stat points than currently available.
    InsufficientStatPoints { requested: i32, available: i32 },
}

impl fmt::Display for CharacterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CharacterError::LevelBelowMinimum => write!(f, "character level cannot be below 1"),
            CharacterError::StatBelowZero { stat } => {
                write!(f, "base attribute {:?} cannot be negative", stat)
            }
            CharacterError::InsufficientStatPoints {
                requested,
                available,
            } => write!(
                f,
                "not enough unspent stat points (requested {}, available {})",
                requested, available
            ),
        }
    }
}

impl std::error::Error for CharacterError {}

/// Core character state for Step 1 (identity, level, and core attributes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    pub level: u32,
    pub attributes: CoreAttributes,
}

impl Character {
    /// Create a fresh level-1 character with 0 allocated stats.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            level: 1,
            attributes: CoreAttributes::default(),
        }
    }

    /// Set character level directly (must be `>= 1`).
    pub fn set_level(&mut self, level: u32) -> Result<(), CharacterError> {
        if level < 1 {
            return Err(CharacterError::LevelBelowMinimum);
        }
        self.level = level;
        Ok(())
    }

    /// Adjust character level by `delta`, rejecting results below `1`.
    pub fn modify_level(&mut self, delta: i32) -> Result<(), CharacterError> {
        let current = i64::from(self.level);
        let next = current + i64::from(delta);
        if next < 1 || next > i64::from(u32::MAX) {
            return Err(CharacterError::LevelBelowMinimum);
        }
        self.level = next as u32;
        Ok(())
    }

    /// Total stat points earned at the character's current level.
    pub fn earned_stat_points(&self, rules: &Ruleset) -> i32 {
        let levels_above_one = i32::try_from(self.level.saturating_sub(1)).unwrap_or(i32::MAX);
        rules
            .progression
            .starting_stat_points
            .saturating_add(levels_above_one.saturating_mul(rules.progression.stat_points_per_level))
    }

    /// Total stat points currently allocated to base attributes.
    pub fn spent_stat_points(&self) -> i32 {
        self.attributes.total_spent()
    }

    /// Unspent stat points remaining (`earned - spent`).
    ///
    /// Can be negative if a character was leveled down after spending points.
    pub fn unspent_stat_points(&self, rules: &Ruleset) -> i32 {
        self.earned_stat_points(rules)
            .saturating_sub(self.spent_stat_points())
    }

    /// Spend or refund `delta` points on a base core attribute.
    ///
    /// - Rejects `delta < 0` if the attribute would drop below `0`.
    /// - Rejects `delta > 0` if `unspent_stat_points < delta`.
    pub fn modify_base_stat(
        &mut self,
        stat: CoreStat,
        delta: i32,
        rules: &Ruleset,
    ) -> Result<(), CharacterError> {
        if delta == 0 {
            return Ok(());
        }

        let current = self.attributes.base(stat);
        let next = current.saturating_add(delta);
        if next < 0 {
            return Err(CharacterError::StatBelowZero { stat });
        }

        if delta > 0 {
            let available = self.unspent_stat_points(rules);
            if available < delta {
                return Err(CharacterError::InsufficientStatPoints {
                    requested: delta,
                    available,
                });
            }
        }

        *self.attributes.base_mut(stat) = next;
        Ok(())
    }

    /// Set a direct innate/GM bonus (or negative penalty) on a core attribute with explicit [`BonusScope`].
    ///
    /// - [`BonusScope::WithDerivatives`]: adds to the attribute AND its derived stats (e.g. `+1 DEX` also boosts `Defense`).
    /// - [`BonusScope::AttributeOnly`]: adds ONLY to the attribute itself without changing derived stats.
    pub fn set_bonus_stat(&mut self, stat: CoreStat, scope: BonusScope, value: i32) {
        *self.attributes.bonus_pair_mut(stat).get_mut(scope) = value;
    }

    /// Adjust a direct innate/GM bonus on a core attribute by `delta` for the given [`BonusScope`].
    pub fn modify_bonus_stat(&mut self, stat: CoreStat, scope: BonusScope, delta: i32) {
        let slot = self.attributes.bonus_pair_mut(stat).get_mut(scope);
        *slot = slot.saturating_add(delta);
    }
}
