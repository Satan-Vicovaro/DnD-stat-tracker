use serde::{Deserialize, Serialize};

use crate::stats::{Modifier, ModifierProvider, StatKey, StatQuery};

/// A named buff, debuff, or condition that applies zero or more [`Modifier`]s
/// to **any** [`StatKey`] (core attribute, derived stat, capacity, or custom stat)
/// whenever [`Self::active`] is `true`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusEffect {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub active: bool,
    pub modifiers: Vec<Modifier>,
}

/// [`ModifierProvider`] feeding all active [`StatusEffect`] modifiers into [`crate::stats::StatCalculator`].
pub struct StatusEffectProvider<'a>(pub &'a [StatusEffect]);

impl ModifierProvider for StatusEffectProvider<'_> {
    fn collect_modifiers(
        &self,
        stat: &StatKey,
        _query: &mut StatQuery<'_, '_>,
        out: &mut Vec<Modifier>,
    ) {
        for effect in self.0 {
            if !effect.active {
                continue;
            }
            for modifier in &effect.modifiers {
                if &modifier.stat == stat {
                    out.push(modifier.clone());
                }
            }
        }
    }
}
