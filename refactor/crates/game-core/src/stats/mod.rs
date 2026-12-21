mod providers;

pub use providers::BaseScalingProvider;

use serde::{Deserialize, Serialize};

use crate::character::{Character, CoreStat};
use crate::rules::Ruleset;

/// Epsilon used when nudging IEEE-754 half-way results (e.g. `0.49999999999999994`)
/// so mathematical rounding (`0.5` away from zero) behaves predictably.
const ROUND_EPSILON: f64 = 1e-9;

/// Threshold below which a modifier contribution is treated as zero and omitted
/// from [`StatBreakdown::contributions`].
const ZERO_EPSILON: f64 = 1e-9;

/// Mathematical integer rounding: halves (`0.5`) round away from zero.
///
/// Examples:
/// - `0.49 -> 0`
/// - `0.50 -> 1`
/// - `1.50 -> 2`
/// - `2.50 -> 3`
/// - `-0.50 -> -1`
pub fn round_stat(value: f64) -> i32 {
    if !value.is_finite() {
        return 0;
    }
    let adjusted = if value > 0.0 {
        value + ROUND_EPSILON
    } else if value < 0.0 {
        value - ROUND_EPSILON
    } else {
        0.0
    };
    adjusted.round() as i32
}

/// Identifies any core attribute, derived stat, capacity stat, or custom extension stat.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatKey {
    // Core attributes
    Str,
    Dex,
    Wis,
    Cha,
    // Derived combat & resource stats
    MaxHp,
    Defense,
    MaxAp,
    MaxStamina,
    Movement,
    MaxMana,
    ManaPerTurn,
    // Armor & inventory capacity stats
    MaxArmorSlots,
    QuickSpace,
    BackpackSpace,
    BackSpace,
    QuiverSpace,
    // Extension hook for homebrew / future stats
    Custom(String),
}

impl StatKey {
    /// If this key refers to one of the four primary attributes, return it.
    pub fn as_core_stat(&self) -> Option<CoreStat> {
        match self {
            StatKey::Str => Some(CoreStat::Str),
            StatKey::Dex => Some(CoreStat::Dex),
            StatKey::Wis => Some(CoreStat::Wis),
            StatKey::Cha => Some(CoreStat::Cha),
            _ => None,
        }
    }

    pub fn custom(name: impl Into<String>) -> Self {
        Self::Custom(name.into())
    }
}

/// Controls whether an additional attribute bonus also cascades into derived stat scaling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BonusScope {
    /// Option 1: adds to the attribute AND feeds into all derived stats that scale from it
    /// (e.g. `+1 DEX` increases `DEX`, `Defense`, `Mana/Turn`, etc.).
    #[default]
    WithDerivatives,
    /// Option 2: adds ONLY to the attribute itself (e.g. `+1 DEX` for rolls/checks),
    /// without changing any derived stats.
    AttributeOnly,
}

/// How a [`Modifier`] combines with other modifiers on the same stat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModifierOp {
    /// Added to the stat before multiplicative modifiers are applied.
    #[default]
    Add,
    /// Multiplies the running total sequentially after all `Add` terms are summed.
    Mult,
}

/// A single stat adjustment contributed by a source (base scaling, item, armor, status, buff, etc.).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Modifier {
    pub source: String,
    pub stat: StatKey,
    pub value: f64,
    #[serde(default)]
    pub op: ModifierOp,
    #[serde(default)]
    pub scope: BonusScope,
}

impl Modifier {
    /// Construct an additive modifier (`+value` or `-value`) that cascades into derivatives.
    pub fn add(source: impl Into<String>, stat: StatKey, value: f64) -> Self {
        Self {
            source: source.into(),
            stat,
            value,
            op: ModifierOp::Add,
            scope: BonusScope::WithDerivatives,
        }
    }

    /// Construct an additive modifier that applies ONLY to the target stat itself
    /// (does not cascade into derived stats).
    pub fn add_attribute_only(source: impl Into<String>, stat: StatKey, value: f64) -> Self {
        Self::add(source, stat, value).attribute_only()
    }

    /// Construct a multiplicative modifier (`* factor`, e.g. `1.5` for `+50%`)
    /// that cascades into derivatives.
    pub fn mult(source: impl Into<String>, stat: StatKey, factor: f64) -> Self {
        Self {
            source: source.into(),
            stat,
            value: factor,
            op: ModifierOp::Mult,
            scope: BonusScope::WithDerivatives,
        }
    }

    /// Set the [`BonusScope`] of this modifier.
    pub fn with_scope(mut self, scope: BonusScope) -> Self {
        self.scope = scope;
        self
    }

    /// Mark this modifier as [`BonusScope::AttributeOnly`] (no effect on derived stats).
    pub fn attribute_only(self) -> Self {
        self.with_scope(BonusScope::AttributeOnly)
    }
}

/// Single line item inside a [`StatBreakdown`] explaining where a stat value came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatContribution {
    pub source: String,
    pub value: f64,
    pub op: ModifierOp,
    pub scope: BonusScope,
    /// Present for [`ModifierOp::Mult`] entries (e.g. `Some(1.5)` for `×1.5`).
    pub factor: Option<f64>,
}

/// Full audit trail of how a stat's final integer value was calculated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatBreakdown {
    pub stat: StatKey,
    /// Exact unrounded value after all `Add` and `Mult` modifiers.
    pub raw_total: f64,
    /// Mathematically rounded integer value (`0.5` rounds away from zero).
    pub total: i32,
    /// Non-zero contributions in deterministic evaluation order.
    pub contributions: Vec<StatContribution>,
}

/// Read-only query handle passed to [`ModifierProvider`]s so derived rules can look up
/// other resolved stats (e.g. `MaxHp` reading resolved `Str`) with automatic cycle protection.
pub struct StatQuery<'a, 'b> {
    calculator: &'a StatCalculator<'a>,
    character: &'a Character,
    visiting: &'b mut Vec<StatKey>,
}

impl<'a, 'b> StatQuery<'a, 'b> {
    pub fn character(&self) -> &'a Character {
        self.character
    }

    pub fn rules(&self) -> &'a Ruleset {
        self.calculator.rules
    }

    /// Resolve another stat's full final integer value (including `AttributeOnly` bonuses).
    pub fn stat_total(&mut self, stat: &StatKey) -> i32 {
        self.calculator
            .resolve_inner(self.character, stat, true, self.visiting)
            .total
    }

    /// Resolve another stat's derivative-eligible integer value (excluding `AttributeOnly` bonuses).
    ///
    /// Derived stat formulas (e.g. `Defense` scaling from `DEX`) use this so
    /// [`BonusScope::AttributeOnly`] bonuses only affect the attribute itself.
    pub fn stat_for_derivatives(&mut self, stat: &StatKey) -> i32 {
        self.calculator
            .resolve_inner(self.character, stat, false, self.visiting)
            .total
    }
}

/// Extension trait for plugging any rule source into the stat calculation pipeline.
///
/// Future subsystems (armor penalties, equipped items, status effects, mana buffs,
/// racial/class passives) each implement this trait without modifying existing code.
pub trait ModifierProvider {
    fn collect_modifiers(
        &self,
        stat: &StatKey,
        query: &mut StatQuery<'_, '_>,
        out: &mut Vec<Modifier>,
    );
}

/// Resolves character stats deterministically from a [`Ruleset`] and an ordered list of
/// [`ModifierProvider`]s.
pub struct StatCalculator<'a> {
    rules: &'a Ruleset,
    providers: Vec<&'a dyn ModifierProvider>,
}

impl<'a> StatCalculator<'a> {
    /// Create an empty calculator with no providers registered.
    pub fn new(rules: &'a Ruleset) -> Self {
        Self {
            rules,
            providers: Vec::new(),
        }
    }

    /// Create a calculator pre-loaded with [`BaseScalingProvider`].
    pub fn with_base_scaling(rules: &'a Ruleset) -> Self {
        let mut calc = Self::new(rules);
        calc.add_provider(&BaseScalingProvider);
        calc
    }

    /// Append a [`ModifierProvider`] to the end of the pipeline.
    pub fn add_provider(&mut self, provider: &'a dyn ModifierProvider) -> &mut Self {
        self.providers.push(provider);
        self
    }

    /// Compute the full [`StatBreakdown`] for `stat` (includes both `WithDerivatives` and `AttributeOnly` bonuses).
    pub fn stat_breakdown(&self, character: &Character, stat: &StatKey) -> StatBreakdown {
        let mut visiting = Vec::new();
        self.resolve_inner(character, stat, true, &mut visiting)
    }

    /// Shorthand for `self.stat_breakdown(character, stat).total`.
    pub fn stat_total(&self, character: &Character, stat: &StatKey) -> i32 {
        self.stat_breakdown(character, stat).total
    }

    /// Compute the [`StatBreakdown`] used when feeding `stat` into derived formulas
    /// (excludes [`BonusScope::AttributeOnly`] bonuses).
    pub fn stat_breakdown_for_derivatives(
        &self,
        character: &Character,
        stat: &StatKey,
    ) -> StatBreakdown {
        let mut visiting = Vec::new();
        self.resolve_inner(character, stat, false, &mut visiting)
    }

    /// Shorthand for `self.stat_breakdown_for_derivatives(character, stat).total`.
    pub fn stat_total_for_derivatives(&self, character: &Character, stat: &StatKey) -> i32 {
        self.stat_breakdown_for_derivatives(character, stat).total
    }

    /// Compute a full snapshot of all core and standard derived stats.
    pub fn snapshot(&self, character: &Character) -> CharacterStatsSnapshot {
        CharacterStatsSnapshot {
            level: character.level,
            unspent_stat_points: character.unspent_stat_points(self.rules),
            str: self.stat_breakdown(character, &StatKey::Str),
            dex: self.stat_breakdown(character, &StatKey::Dex),
            wis: self.stat_breakdown(character, &StatKey::Wis),
            cha: self.stat_breakdown(character, &StatKey::Cha),
            max_hp: self.stat_breakdown(character, &StatKey::MaxHp),
            defense: self.stat_breakdown(character, &StatKey::Defense),
            max_ap: self.stat_breakdown(character, &StatKey::MaxAp),
            max_stamina: self.stat_breakdown(character, &StatKey::MaxStamina),
            movement: self.stat_breakdown(character, &StatKey::Movement),
            max_mana: self.stat_breakdown(character, &StatKey::MaxMana),
            mana_per_turn: self.stat_breakdown(character, &StatKey::ManaPerTurn),
            max_armor_slots: self.stat_breakdown(character, &StatKey::MaxArmorSlots),
        }
    }

    fn resolve_inner(
        &self,
        character: &Character,
        stat: &StatKey,
        include_attribute_only: bool,
        visiting: &mut Vec<StatKey>,
    ) -> StatBreakdown {
        if visiting.contains(stat) {
            return StatBreakdown {
                stat: stat.clone(),
                raw_total: 0.0,
                total: 0,
                contributions: Vec::new(),
            };
        }

        visiting.push(stat.clone());

        let mut collected = Vec::new();
        for provider in &self.providers {
            let mut query = StatQuery {
                calculator: self,
                character,
                visiting,
            };
            provider.collect_modifiers(stat, &mut query, &mut collected);
        }

        visiting.pop();

        // Seed core attributes with allocated points + innate bonuses matching the active scope filter.
        let mut add_groups: Vec<(String, BonusScope, f64)> = Vec::new();
        let mut base_seed = 0.0;
        if let Some(core) = stat.as_core_stat() {
            let base_val = f64::from(character.attributes.base(core));
            let cascading_bonus = f64::from(
                character
                    .attributes
                    .bonus(core, BonusScope::WithDerivatives),
            );
            let direct_bonus = if include_attribute_only {
                f64::from(character.attributes.bonus(core, BonusScope::AttributeOnly))
            } else {
                0.0
            };

            base_seed = base_val + cascading_bonus + direct_bonus;
            if base_val.abs() > ZERO_EPSILON {
                add_groups.push(("Baza".to_string(), BonusScope::WithDerivatives, base_val));
            }
            if cascading_bonus.abs() > ZERO_EPSILON {
                add_groups.push((
                    "Bonus postaci".to_string(),
                    BonusScope::WithDerivatives,
                    cascading_bonus,
                ));
            }
            if direct_bonus.abs() > ZERO_EPSILON {
                add_groups.push((
                    "Bonus postaci (tylko atrybut)".to_string(),
                    BonusScope::AttributeOnly,
                    direct_bonus,
                ));
            }
        }

        let mut mult_mods = Vec::new();
        let mut add_mod_sum = 0.0;
        for modifier in collected
            .into_iter()
            .filter(|m| &m.stat == stat)
            .filter(|m| include_attribute_only || m.scope == BonusScope::WithDerivatives)
        {
            match modifier.op {
                ModifierOp::Add => {
                    add_mod_sum += modifier.value;
                    if let Some((_, _, existing)) = add_groups
                        .iter_mut()
                        .find(|(src, sc, _)| src == &modifier.source && *sc == modifier.scope)
                    {
                        *existing += modifier.value;
                    } else {
                        add_groups.push((modifier.source, modifier.scope, modifier.value));
                    }
                }
                ModifierOp::Mult => {
                    mult_mods.push(modifier);
                }
            }
        }

        let mut contributions: Vec<StatContribution> = add_groups
            .into_iter()
            .filter(|(_, _, val)| val.abs() > ZERO_EPSILON)
            .map(|(source, scope, value)| StatContribution {
                source,
                value,
                op: ModifierOp::Add,
                scope,
                factor: None,
            })
            .collect();

        let mut raw_total = base_seed + add_mod_sum;

        for mult in mult_mods {
            let next_total = raw_total * mult.value;
            let delta = next_total - raw_total;
            raw_total = next_total;
            if delta.abs() > ZERO_EPSILON {
                contributions.push(StatContribution {
                    source: mult.source,
                    value: delta,
                    op: ModifierOp::Mult,
                    scope: mult.scope,
                    factor: Some(mult.value),
                });
            }
        }

        StatBreakdown {
            stat: stat.clone(),
            raw_total,
            total: round_stat(raw_total),
            contributions,
        }
    }
}

/// Complete resolved view of a character's stats at a point in time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterStatsSnapshot {
    pub level: u32,
    pub unspent_stat_points: i32,
    pub str: StatBreakdown,
    pub dex: StatBreakdown,
    pub wis: StatBreakdown,
    pub cha: StatBreakdown,
    pub max_hp: StatBreakdown,
    pub defense: StatBreakdown,
    pub max_ap: StatBreakdown,
    pub max_stamina: StatBreakdown,
    pub movement: StatBreakdown,
    pub max_mana: StatBreakdown,
    pub mana_per_turn: StatBreakdown,
    pub max_armor_slots: StatBreakdown,
}
