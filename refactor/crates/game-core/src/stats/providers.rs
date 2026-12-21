use crate::rules::ScalingSource;
use crate::stats::{Modifier, ModifierProvider, StatKey, StatQuery};

/// Default [`ModifierProvider`] that evaluates base values and scaling terms from [`crate::rules::Ruleset`].
///
/// Core attributes (`Str`, `Dex`, `Wis`, `Cha`) are seeded directly from [`crate::character::Character`]
/// and skipped here to keep attribute dependencies clean and acyclic.
#[derive(Debug, Default, Clone, Copy)]
pub struct BaseScalingProvider;

impl ModifierProvider for BaseScalingProvider {
    fn collect_modifiers(
        &self,
        stat: &StatKey,
        query: &mut StatQuery<'_, '_>,
        out: &mut Vec<Modifier>,
    ) {
        if stat.as_core_stat().is_some() {
            return;
        }

        let Some(rule) = query.rules().stat_rule(stat).cloned() else {
            return;
        };

        if rule.base != 0.0 {
            out.push(Modifier::add("Baza", stat.clone(), rule.base));
        }

        for term in &rule.terms {
            let source_value = match &term.source {
                ScalingSource::Level => f64::from(query.character().level),
                // Only derivative-eligible attribute/stat values feed into derived scaling.
                ScalingSource::Stat(source_stat) => {
                    f64::from(query.stat_for_derivatives(source_stat))
                }
            };
            let contribution = term.evaluate(source_value);
            if contribution != 0.0 {
                out.push(Modifier::add(term.label.clone(), stat.clone(), contribution));
            }
        }
    }
}
