use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::economy::CoinWeights;
use crate::stats::StatKey;

/// Character level & stat-point progression rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressionRules {
    /// Stat points available at level 1.
    pub starting_stat_points: i32,
    /// Additional stat points granted for each level above 1.
    pub stat_points_per_level: i32,
}

impl Default for ProgressionRules {
    fn default() -> Self {
        Self {
            starting_stat_points: 3,
            stat_points_per_level: 2,
        }
    }
}

/// Dynamic input referenced by a [`ScalingTerm`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScalingSource {
    /// Character level (`>= 1`).
    Level,
    /// Final resolved integer value of any stat (core attribute or derived stat).
    Stat(StatKey),
}

/// Single linear scaling term: `((source + offset) * multiplier) / divisor`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScalingTerm {
    /// Human-readable source label shown in stat breakdowns (e.g. `"Poziom"`, `"Siła"`).
    pub label: String,
    pub source: ScalingSource,
    pub offset: f64,
    pub multiplier: f64,
    pub divisor: f64,
}

impl ScalingTerm {
    /// Create a term `((source + offset) * multiplier) / divisor`.
    pub fn new(
        label: impl Into<String>,
        source: ScalingSource,
        offset: f64,
        multiplier: f64,
        divisor: f64,
    ) -> Self {
        Self {
            label: label.into(),
            source,
            offset,
            multiplier,
            divisor,
        }
    }

    /// Shorthand for `(level - 1) * per_level`.
    pub fn per_level_above_one(per_level: f64) -> Self {
        Self::new("Poziom", ScalingSource::Level, -1.0, per_level, 1.0)
    }

    /// Shorthand for `level * per_level`.
    pub fn per_level(per_level: f64) -> Self {
        Self::new("Poziom", ScalingSource::Level, 0.0, per_level, 1.0)
    }

    /// Shorthand for `stat * multiplier`.
    pub fn from_stat(label: impl Into<String>, stat: StatKey, multiplier: f64) -> Self {
        Self::new(label, ScalingSource::Stat(stat), 0.0, multiplier, 1.0)
    }

    /// Shorthand for `(stat * multiplier) / divisor`.
    pub fn from_stat_ratio(
        label: impl Into<String>,
        stat: StatKey,
        multiplier: f64,
        divisor: f64,
    ) -> Self {
        Self::new(label, ScalingSource::Stat(stat), 0.0, multiplier, divisor)
    }

    /// Evaluate this term for a concrete `source_value`. Returns `0.0` if `divisor == 0.0`.
    pub fn evaluate(&self, source_value: f64) -> f64 {
        if self.divisor == 0.0 {
            return 0.0;
        }
        ((source_value + self.offset) * self.multiplier) / self.divisor
    }
}

/// Base value and scaling terms that define a derived stat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatScalingRule {
    pub base: f64,
    pub terms: Vec<ScalingTerm>,
}

impl StatScalingRule {
    pub fn new(base: f64, terms: Vec<ScalingTerm>) -> Self {
        Self { base, terms }
    }

    pub fn flat(base: f64) -> Self {
        Self {
            base,
            terms: Vec::new(),
        }
    }
}

/// Data-driven rules configuration passed into game-core calculations.
///
/// Keeping all formulas inside `Ruleset` (instead of hardcoding or using globals)
/// makes balance changes, custom campaigns, and unit tests trivial to configure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ruleset {
    pub progression: ProgressionRules,
    pub stat_scaling: BTreeMap<StatKey, StatScalingRule>,
    #[serde(default)]
    pub coin_weights: CoinWeights,
}

impl Ruleset {
    /// Insert or replace the scaling rule for a stat (including [`StatKey::Custom`]).
    pub fn set_stat_rule(&mut self, stat: StatKey, rule: StatScalingRule) {
        self.stat_scaling.insert(stat, rule);
    }

    /// Look up the scaling rule for a stat, if defined.
    pub fn stat_rule(&self, stat: &StatKey) -> Option<&StatScalingRule> {
        self.stat_scaling.get(stat)
    }
}

impl Default for Ruleset {
    fn default() -> Self {
        let mut stat_scaling = BTreeMap::new();

        // Max Base HP = 10 + 2 * (level - 1) + 3 * STR
        stat_scaling.insert(
            StatKey::MaxHp,
            StatScalingRule::new(
                10.0,
                vec![
                    ScalingTerm::per_level_above_one(2.0),
                    ScalingTerm::from_stat("Siła", StatKey::Str, 3.0),
                ],
            ),
        );

        // Defense = 10 + 0.8 * (level - 1) + 1.0 * DEX
        stat_scaling.insert(
            StatKey::Defense,
            StatScalingRule::new(
                10.0,
                vec![
                    ScalingTerm::per_level_above_one(0.8),
                    ScalingTerm::from_stat("Zwinność", StatKey::Dex, 1.0),
                ],
            ),
        );

        // Max AP = 1 + 0.5 * (level - 1) + 0.5 * WIS
        stat_scaling.insert(
            StatKey::MaxAp,
            StatScalingRule::new(
                1.0,
                vec![
                    ScalingTerm::per_level_above_one(0.5),
                    ScalingTerm::from_stat("Wiedza", StatKey::Wis, 0.5),
                ],
            ),
        );

        // Max Stamina = 1 + 0.25 * (level - 1) + 0.25 * CHA
        stat_scaling.insert(
            StatKey::MaxStamina,
            StatScalingRule::new(
                1.0,
                vec![
                    ScalingTerm::per_level_above_one(0.25),
                    ScalingTerm::from_stat("Charyzma", StatKey::Cha, 0.25),
                ],
            ),
        );

        // Movement = 30 (flat base)
        stat_scaling.insert(StatKey::Movement, StatScalingRule::flat(30.0));

        // Max Mana = (2/3) * WIS + (1/3) * CHA + level
        stat_scaling.insert(
            StatKey::MaxMana,
            StatScalingRule::new(
                0.0,
                vec![
                    ScalingTerm::from_stat_ratio("Wiedza", StatKey::Wis, 2.0, 3.0),
                    ScalingTerm::from_stat_ratio("Charyzma", StatKey::Cha, 1.0, 3.0),
                    ScalingTerm::per_level(1.0),
                ],
            ),
        );

        // Mana / Turn = (1/3) * STR + (2/3) * DEX
        stat_scaling.insert(
            StatKey::ManaPerTurn,
            StatScalingRule::new(
                0.0,
                vec![
                    ScalingTerm::from_stat_ratio("Siła", StatKey::Str, 1.0, 3.0),
                    ScalingTerm::from_stat_ratio("Zwinność", StatKey::Dex, 2.0, 3.0),
                ],
            ),
        );

        // Armor Slots = 6 (modifiable via modifiers or Ruleset, per ADR-007)
        stat_scaling.insert(StatKey::MaxArmorSlots, StatScalingRule::flat(6.0));

        // Inventory capacities (GAME_RULES_REFERENCE §8):
        // Quick (Podręczne) = 20 + 2 * STR
        stat_scaling.insert(
            StatKey::QuickSpace,
            StatScalingRule::new(
                20.0,
                vec![ScalingTerm::from_stat("Siła", StatKey::Str, 2.0)],
            ),
        );

        // Backpack (Plecak) = 10 + 4 * MaxStamina
        stat_scaling.insert(
            StatKey::BackpackSpace,
            StatScalingRule::new(
                10.0,
                vec![ScalingTerm::from_stat(
                    "Wytrwałość",
                    StatKey::MaxStamina,
                    4.0,
                )],
            ),
        );

        // Back (Plecy) = 20
        stat_scaling.insert(StatKey::BackSpace, StatScalingRule::flat(20.0));

        // Quiver (Kołczan) = 0 (requires worn quiver / modifiers)
        stat_scaling.insert(StatKey::QuiverSpace, StatScalingRule::flat(0.0));

        Self {
            progression: ProgressionRules::default(),
            stat_scaling,
            coin_weights: CoinWeights::default(),
        }
    }
}
