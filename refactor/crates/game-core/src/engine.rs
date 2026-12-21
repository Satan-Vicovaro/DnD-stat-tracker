use std::fmt;

use serde::{Deserialize, Serialize};

use crate::character::{Character, CharacterError, CoreStat};
use crate::rules::Ruleset;
use crate::stats::{
    BonusScope, CharacterStatsSnapshot, Modifier, ModifierProvider, StatBreakdown, StatCalculator,
    StatKey, StatQuery,
};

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
    Reset {
        #[serde(default)]
        name: Option<String>,
    },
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
    EngineReset {
        name: String,
    },
}

/// Errors returned when a [`GameCommand`] fails domain validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    Character(CharacterError),
    EmptyName,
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

/// Stateful, pure-Rust headless game engine shared by CLI and GUI frontends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameEngine {
    pub character: Character,
    pub rules: Ruleset,
    pub custom_modifiers: Vec<Modifier>,
}

impl GameEngine {
    /// Start a new session with default [`Ruleset`] and a fresh Level-1 character.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            character: Character::new(name),
            rules: Ruleset::default(),
            custom_modifiers: Vec::new(),
        }
    }

    /// Start a new session with a custom [`Ruleset`].
    pub fn with_rules(name: impl Into<String>, rules: Ruleset) -> Self {
        Self {
            character: Character::new(name),
            rules,
            custom_modifiers: Vec::new(),
        }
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
                self.custom_modifiers.clear();
                Ok(vec![DomainEvent::EngineReset { name: next_name }])
            }
        }
    }

    /// Compute the full [`CharacterStatsSnapshot`] for the current state.
    pub fn snapshot(&self) -> CharacterStatsSnapshot {
        let custom = SliceModifierProvider(&self.custom_modifiers);
        let mut calc = StatCalculator::with_base_scaling(&self.rules);
        calc.add_provider(&custom);
        calc.snapshot(&self.character)
    }

    /// Compute the full [`StatBreakdown`] for any [`StatKey`].
    pub fn stat_breakdown(&self, stat: &StatKey) -> StatBreakdown {
        let custom = SliceModifierProvider(&self.custom_modifiers);
        let mut calc = StatCalculator::with_base_scaling(&self.rules);
        calc.add_provider(&custom);
        calc.stat_breakdown(&self.character, stat)
    }

    /// Shorthand for `self.stat_breakdown(stat).total`.
    pub fn stat_total(&self, stat: &StatKey) -> i32 {
        self.stat_breakdown(stat).total
    }

    /// Compute the derivative-eligible [`StatBreakdown`] (excluding `AttributeOnly` bonuses).
    pub fn stat_breakdown_for_derivatives(&self, stat: &StatKey) -> StatBreakdown {
        let custom = SliceModifierProvider(&self.custom_modifiers);
        let mut calc = StatCalculator::with_base_scaling(&self.rules);
        calc.add_provider(&custom);
        calc.stat_breakdown_for_derivatives(&self.character, stat)
    }

    /// Shorthand for `self.stat_breakdown_for_derivatives(stat).total`.
    pub fn stat_total_for_derivatives(&self, stat: &StatKey) -> i32 {
        self.stat_breakdown_for_derivatives(stat).total
    }
}

impl Default for GameEngine {
    fn default() -> Self {
        Self::new("Kajzer")
    }
}
