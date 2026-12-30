use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::items::ActionCard;
use crate::stats::{CharacterStatsSnapshot, Modifier, ModifierProvider, StatKey, StatQuery, round_stat};

/// Incoming damage channel (`GAME_RULES_REFERENCE §6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageType {
    /// Reduced by total mitigation (`armor_reduction + mana DR`), absorbed by pooled armor HP first,
    /// then overflows into base HP.
    Physical,
    /// Bypasses armor mitigation and armor HP completely, hitting base HP directly.
    Magical,
}

/// Mana expenditure categories available in the Battle tab (`Magia i Efekty`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ManaBuffKind {
    Defense,
    ActionPoints,
    Stamina,
    Movement,
    DamageReduction,
    Heal,
    RerollDice,
    Other,
}

impl ManaBuffKind {
    /// Display order matching the Battle tab (`Magia i Efekty`).
    pub const ALL: [Self; 8] = [
        Self::Defense,
        Self::ActionPoints,
        Self::Stamina,
        Self::Movement,
        Self::DamageReduction,
        Self::Heal,
        Self::RerollDice,
        Self::Other,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Defense => "Obrona",
            Self::ActionPoints => "Akcje",
            Self::Stamina => "Wytrwałość",
            Self::Movement => "Ruch",
            Self::DamageReduction => "Redukcja obrażeń",
            Self::Heal => "Leczenie",
            Self::RerollDice => "Przerzucenie kostki",
            Self::Other => "Inne",
        }
    }

    /// True if spending mana in this category leaves an active round-scoped buff value.
    /// (`Heal` applies immediately to base HP and is not stored as an active buff.)
    pub const fn persists_for_round(self) -> bool {
        !matches!(self, Self::Heal)
    }

    /// Derived stat modified by this mana buff, if any (`1 mana = +1`).
    pub const fn target_stat(self) -> Option<StatKey> {
        match self {
            Self::Defense => Some(StatKey::Defense),
            Self::ActionPoints => Some(StatKey::MaxAp),
            Self::Stamina => Some(StatKey::MaxStamina),
            Self::Movement => Some(StatKey::Movement),
            Self::DamageReduction | Self::Heal | Self::RerollDice | Self::Other => None,
        }
    }
}

/// Per-weapon stamina slot state tracked during the active combat round.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WeaponSlotState {
    #[serde(default)]
    pub card_input: Option<i32>,
    #[serde(default)]
    pub override_action_index: Option<usize>,
    #[serde(default)]
    pub used: bool,
    #[serde(default)]
    pub paid_ap_cost: f64,
}

/// Serializable live combat state owned by [`crate::GameEngine`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CombatState {
    #[serde(default = "default_round")]
    pub round_number: u32,
    #[serde(default)]
    pub damage_taken_base: i32,
    /// `None` means uninitialized / synced to full `max_ap`.
    #[serde(default)]
    pub current_ap: Option<f64>,
    /// `None` means uninitialized / synced to full `max_mana`.
    #[serde(default)]
    pub current_mana: Option<i32>,
    #[serde(default)]
    pub mana_spent_this_turn: i32,
    #[serde(default)]
    pub mana_buffs: BTreeMap<ManaBuffKind, i32>,
    /// Keyed by `(inventory_item_id, slot_index)`.
    #[serde(default)]
    pub weapon_slots: BTreeMap<(u64, usize), WeaponSlotState>,
}

fn default_round() -> u32 {
    1
}

impl Default for CombatState {
    fn default() -> Self {
        Self {
            round_number: 1,
            damage_taken_base: 0,
            current_ap: None,
            current_mana: None,
            mana_spent_this_turn: 0,
            mana_buffs: BTreeMap::new(),
            weapon_slots: BTreeMap::new(),
        }
    }
}

impl CombatState {
    pub fn active_buff(&self, kind: ManaBuffKind) -> i32 {
        self.mana_buffs.get(&kind).copied().unwrap_or(0).max(0)
    }

    pub fn effective_current_ap(&self, max_ap: f64) -> f64 {
        let cap = max_ap.max(0.0);
        match self.current_ap {
            Some(v) if v.is_finite() => v.clamp(0.0, cap),
            _ => cap,
        }
    }

    pub fn effective_current_mana(&self, max_mana: i32) -> i32 {
        let cap = max_mana.max(0);
        match self.current_mana {
            Some(v) => v.clamp(0, cap),
            None => cap,
        }
    }

    /// Heal base HP by up to `amount`, returning the actual HP restored.
    pub fn heal_base_hp(&mut self, amount: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let healed = amount.min(self.damage_taken_base.max(0));
        self.damage_taken_base = (self.damage_taken_base - healed).max(0);
        healed
    }

    /// Remove all weapon slot entries belonging to `item_id`.
    pub fn clear_weapon_slots_for_item(&mut self, item_id: u64) {
        self.weapon_slots.retain(|(id, _), _| *id != item_id);
    }

    pub fn slot(&self, item_id: u64, slot_index: usize) -> Option<&WeaponSlotState> {
        self.weapon_slots.get(&(item_id, slot_index))
    }
}

/// [`ModifierProvider`] that feeds active round mana buffs into [`crate::StatCalculator`].
pub struct ManaBuffProvider<'a>(pub &'a BTreeMap<ManaBuffKind, i32>);

impl ModifierProvider for ManaBuffProvider<'_> {
    fn collect_modifiers(
        &self,
        stat: &StatKey,
        _query: &mut StatQuery<'_, '_>,
        out: &mut Vec<Modifier>,
    ) {
        for (&kind, &value) in self.0 {
            if value <= 0 {
                continue;
            }
            if let Some(target) = kind.target_stat()
                && &target == stat
            {
                out.push(Modifier::add("Magia", target, f64::from(value)));
            }
        }
    }
}

/// Computed read-only combat snapshot returned by [`crate::GameEngine::combat_snapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CombatSnapshot {
    pub round_number: u32,
    pub base_current_hp: i32,
    pub base_max_hp: i32,
    pub damage_taken_base: i32,
    pub armor_current_hp: i32,
    pub armor_max_hp: i32,
    pub total_current_hp: i32,
    pub total_max_hp: i32,
    pub armor_reduction: i32,
    pub mana_damage_reduction: i32,
    pub total_mitigation: i32,
    pub current_ap: f64,
    pub max_ap: f64,
    pub current_mana: i32,
    pub max_mana: i32,
    pub mana_per_turn: i32,
    pub mana_spent_this_turn: i32,
    pub turn_mana_current: i32,
    pub turn_mana_max: i32,
    pub turn_mana_available: i32,
    pub mana_buffs: BTreeMap<ManaBuffKind, i32>,
    pub stamina_slots: usize,
}

/// Outcome of resolving a weapon's action cards against a drawn card value.
#[derive(Debug, Clone, PartialEq)]
pub enum SlotActionResolution<'a> {
    /// No drawn card entered yet for this slot.
    Empty,
    /// A card number was entered, but the weapon has no action cards defined.
    NoActionsDefined,
    /// Entered card number is strictly lower than every action card's minimum value.
    TooLow { entered: i32, lowest_required: i32 },
    /// One or more action cards unlocked (`card_value <= entered`).
    Unlocked {
        primary_index: usize,
        primary: &'a ActionCard,
        /// All other unlocked actions (excluding `primary`), sorted by `card_value` ascending.
        alternatives: Vec<(usize, &'a ActionCard)>,
    },
}

/// Minimum `card_value` that qualifies as an Ultimate action card (highlighted in Amber).
pub const ULTIMATE_CARD_VALUE: i32 = 10;

/// Resolve which action card is active (and which lower/other variants are unlocked) for a slot.
pub fn resolve_slot_actions<'a>(
    actions: &'a [ActionCard],
    card_input: Option<i32>,
    override_action_index: Option<usize>,
) -> SlotActionResolution<'a> {
    let Some(entered) = card_input else {
        return SlotActionResolution::Empty;
    };
    if actions.is_empty() {
        return SlotActionResolution::NoActionsDefined;
    }

    let mut unlocked: Vec<(usize, &'a ActionCard)> = actions
        .iter()
        .enumerate()
        .filter(|(_, act)| act.card_value <= entered)
        .collect();

    if unlocked.is_empty() {
        let lowest_required = actions.iter().map(|a| a.card_value).min().unwrap_or(0);
        return SlotActionResolution::TooLow {
            entered,
            lowest_required,
        };
    }

    unlocked.sort_by_key(|(idx, act)| (act.card_value, *idx));

    // Default primary is the highest unlocked card; honor valid manual override if unlocked.
    let (primary_index, primary) = match override_action_index
        .and_then(|ov| unlocked.iter().find(|(idx, _)| *idx == ov).copied())
    {
        Some(chosen) => chosen,
        None => unlocked[unlocked.len() - 1],
    };

    let alternatives = unlocked
        .into_iter()
        .filter(|(idx, _)| *idx != primary_index)
        .collect();

    SlotActionResolution::Unlocked {
        primary_index,
        primary,
        alternatives,
    }
}

/// Result of evaluating a weapon/ammo roll formula against current character stats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollEvaluation {
    /// Original trimmed text (or `"—"` when empty/`"X"`/`"-"`).
    pub raw: String,
    /// Dice tokens found in order (e.g. `["2d20", "2d8"]`).
    pub dice_terms: Vec<String>,
    /// True if the formula contained at least one numeric or attribute bonus term.
    pub has_bonus_terms: bool,
    /// True if the formula referenced at least one character attribute (`str`/`dex`/`wis`/`cha`).
    pub has_stat_terms: bool,
    /// Rounded total modifier bonus across all non-dice terms.
    pub bonus: i32,
    /// True if the formula is static/non-computable (`"—"`, `"zawsze"`, complex ammo note, etc.).
    pub is_static: bool,
}

impl RollEvaluation {
    /// Formatted calculated bonus badge (`"+6"`, `"-2"`, `"8"`), or `None` when nothing dynamic
    /// was computed (e.g. static strings, pure dice, or plain numeric constants like `"-2"` or
    /// `"3d10+12"` whose bonus is already written literally in the formula).
    pub fn calc_badge(&self) -> Option<String> {
        if self.is_static || !self.has_stat_terms {
            return None;
        }
        if !self.dice_terms.is_empty() {
            if self.has_bonus_terms {
                Some(format!("{:+}", self.bonus))
            } else {
                None
            }
        } else if self.has_bonus_terms {
            Some(self.bonus.to_string())
        } else {
            None
        }
    }
}

/// Evaluate a weapon roll formula such as `"d20+dex"`, `"d6+1/2(dex+str)"`, `"2d20+2d8+2dex"`,
/// `"d20-2+dex"`, or `"3xstr"` against the character's current resolved attributes.
pub fn evaluate_roll_formula(formula: &str, stats: &CharacterStatsSnapshot) -> RollEvaluation {
    let trimmed = formula.trim();
    if trimmed.is_empty() || trimmed == "-" || trimmed == "—" || trimmed.eq_ignore_ascii_case("x") {
        return RollEvaluation {
            raw: "—".to_string(),
            dice_terms: Vec::new(),
            has_bonus_terms: false,
            has_stat_terms: false,
            bonus: 0,
            is_static: true,
        };
    }
    if trimmed.eq_ignore_ascii_case("zawsze")
        || trimmed.contains("-->")
        || trimmed.contains("stała")
        || trimmed.contains("stala")
    {
        return RollEvaluation {
            raw: trimmed.to_string(),
            dice_terms: Vec::new(),
            has_bonus_terms: false,
            has_stat_terms: false,
            bonus: 0,
            is_static: true,
        };
    }

    let compact: String = trimmed
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase();

    let mut parser = FormulaParser {
        bytes: compact.as_bytes(),
        pos: 0,
        str_val: f64::from(stats.str.total),
        dex_val: f64::from(stats.dex.total),
        wis_val: f64::from(stats.wis.total),
        cha_val: f64::from(stats.cha.total),
        dice_terms: Vec::new(),
        has_bonus_terms: false,
        has_stat_terms: false,
    };

    match parser.parse_full_expr() {
        Some(total_bonus) => RollEvaluation {
            raw: trimmed.to_string(),
            dice_terms: parser.dice_terms,
            has_bonus_terms: parser.has_bonus_terms,
            has_stat_terms: parser.has_stat_terms,
            bonus: round_stat(total_bonus),
            is_static: false,
        },
        None => RollEvaluation {
            raw: trimmed.to_string(),
            dice_terms: Vec::new(),
            has_bonus_terms: false,
            has_stat_terms: false,
            bonus: 0,
            is_static: true,
        },
    }
}

struct FormulaParser<'a> {
    bytes: &'a [u8],
    pos: usize,
    str_val: f64,
    dex_val: f64,
    wis_val: f64,
    cha_val: f64,
    dice_terms: Vec<String>,
    has_bonus_terms: bool,
    has_stat_terms: bool,
}

impl<'a> FormulaParser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_full_expr(&mut self) -> Option<f64> {
        let val = self.parse_sum(true)?;
        if self.pos == self.bytes.len() {
            Some(val)
        } else {
            None
        }
    }

    fn parse_sum(&mut self, allow_dice: bool) -> Option<f64> {
        let mut sum = 0.0;
        let mut first = true;
        loop {
            let sign = match self.peek() {
                Some(b'+') => {
                    self.pos += 1;
                    1.0
                }
                Some(b'-') => {
                    self.pos += 1;
                    -1.0
                }
                Some(b')') | None if !first => break,
                _ if first => 1.0,
                _ => return None,
            };
            first = false;

            // Check for a dice token like `d20`, `2d6`, `k20`, `1k8` at top-level sum.
            if allow_dice && let Some(dice) = self.try_parse_dice() {
                // Reject slash-separated dice expressions like `d4/2xd4` so they stay static.
                if self.peek() == Some(b'/') {
                    return None;
                }
                let formatted = if sign < 0.0 {
                    format!("-{dice}")
                } else {
                    dice
                };
                self.dice_terms.push(formatted);
                continue;
            }

            let term = self.parse_term()?;
            self.has_bonus_terms = true;
            sum += sign * term;
        }
        Some(sum)
    }

    fn try_parse_dice(&mut self) -> Option<String> {
        let saved = self.pos;
        let count_start = self.pos;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        let count_end = self.pos;

        let is_die_letter = matches!(self.peek(), Some(b'd' | b'k'));
        if !is_die_letter {
            self.pos = saved;
            return None;
        }
        // Make sure `dex` is NOT misread as die `d`!
        let next_after_d = self.bytes.get(self.pos + 1).copied();
        if !matches!(next_after_d, Some(b'0'..=b'9')) {
            self.pos = saved;
            return None;
        }

        self.pos += 1; // consume 'd' or 'k'
        let sides_start = self.pos;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        let sides_end = self.pos;

        // Ensure it's not immediately followed by a letter (malformed token)
        if matches!(self.peek(), Some(b'a'..=b'z')) {
            self.pos = saved;
            return None;
        }

        let count_str = std::str::from_utf8(&self.bytes[count_start..count_end]).ok()?;
        let sides_str = std::str::from_utf8(&self.bytes[sides_start..sides_end]).ok()?;
        Some(format!("{count_str}d{sides_str}"))
    }

    /// Parses a multiplicative term: optional coefficient (number or `a/b`), optional `x`/`*`,
    /// followed by optional stat identifier or parenthesized sub-expression.
    fn parse_term(&mut self) -> Option<f64> {
        let mut coeff: Option<f64> = None;

        if matches!(self.peek(), Some(b'0'..=b'9' | b'.')) {
            let num = self.parse_number()?;
            if self.peek() == Some(b'/') {
                self.pos += 1;
                let den = self.parse_number()?;
                if den == 0.0 {
                    return None;
                }
                coeff = Some(num / den);
            } else {
                coeff = Some(num);
            }
            // Optional explicit multiplier `x` or `*`
            if matches!(self.peek(), Some(b'x' | b'*')) {
                self.pos += 1;
            }
        }

        if self.peek() == Some(b'(') {
            self.pos += 1;
            let inner = self.parse_sum(false)?;
            if self.peek() != Some(b')') {
                return None;
            }
            self.pos += 1;
            return Some(coeff.unwrap_or(1.0) * inner);
        }

        if let Some(stat_val) = self.try_parse_stat() {
            return Some(coeff.unwrap_or(1.0) * stat_val);
        }

        coeff
    }

    fn parse_number(&mut self) -> Option<f64> {
        let start = self.pos;
        let mut seen_dot = false;
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                self.pos += 1;
            } else if b == b'.' && !seen_dot {
                seen_dot = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return None;
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        s.parse::<f64>().ok()
    }

    fn try_parse_stat(&mut self) -> Option<f64> {
        let rem = std::str::from_utf8(&self.bytes[self.pos..]).ok()?;
        for (prefix, val) in [
            ("str", self.str_val),
            ("sil", self.str_val),
            ("sił", self.str_val),
            ("dex", self.dex_val),
            ("zwi", self.dex_val),
            ("wis", self.wis_val),
            ("wie", self.wis_val),
            ("cha", self.cha_val),
        ] {
            if rem.starts_with(prefix) {
                self.pos += prefix.len();
                self.has_stat_terms = true;
                return Some(val);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{Character, CoreStat};
    use crate::rules::Ruleset;
    use crate::stats::StatCalculator;

    fn sample_stats(str_v: i32, dex_v: i32, wis_v: i32, cha_v: i32) -> CharacterStatsSnapshot {
        let rules = Ruleset::default();
        let mut ch = Character::new("Tester");
        ch.set_level(20).expect("level 20");
        ch.modify_base_stat(CoreStat::Str, str_v, &rules).expect("str");
        ch.modify_base_stat(CoreStat::Dex, dex_v, &rules).expect("dex");
        ch.modify_base_stat(CoreStat::Wis, wis_v, &rules).expect("wis");
        ch.modify_base_stat(CoreStat::Cha, cha_v, &rules).expect("cha");
        StatCalculator::with_base_scaling(&rules).snapshot(&ch)
    }

    #[test]
    fn evaluates_catalog_weapon_formulas() {
        let stats = sample_stats(4, 3, 2, 1);

        let e1 = evaluate_roll_formula("d20+dex", &stats);
        assert_eq!(e1.dice_terms, vec!["d20"]);
        assert_eq!(e1.bonus, 3);
        assert_eq!(e1.calc_badge().as_deref(), Some("+3"));

        // Sword: d6+1/2(dex+str) -> (3+4)/2 = 3.5 -> round_stat(3.5) = 4
        let e2 = evaluate_roll_formula("d6+1/2(dex+str)", &stats);
        assert_eq!(e2.dice_terms, vec!["d6"]);
        assert_eq!(e2.bonus, 4);
        assert_eq!(e2.calc_badge().as_deref(), Some("+4"));

        // Longbow ultimate: 2d20+2d8+2dex -> +6
        let e3 = evaluate_roll_formula("2d20+2d8+2dex", &stats);
        assert_eq!(e3.dice_terms, vec!["2d20", "2d8"]);
        assert_eq!(e3.bonus, 6);
        assert_eq!(e3.calc_badge().as_deref(), Some("+6"));

        // Hand crossbow ultimate: d20+1/2xdex -> 1.5 -> 2
        let e4 = evaluate_roll_formula("d20+1/2xdex", &stats);
        assert_eq!(e4.dice_terms, vec!["d20"]);
        assert_eq!(e4.bonus, 2);

        // Mace: d20-4+dex -> -1, and 3xstr -> 12
        let e5 = evaluate_roll_formula("d20-4+dex", &stats);
        assert_eq!(e5.bonus, -1);
        assert_eq!(e5.calc_badge().as_deref(), Some("-1"));

        let e6 = evaluate_roll_formula("3xstr", &stats);
        assert!(e6.dice_terms.is_empty());
        assert_eq!(e6.bonus, 12);
        assert_eq!(e6.calc_badge().as_deref(), Some("12"));

        // Morningstar: d8+1.5str -> +6
        let e7 = evaluate_roll_formula("d8+1.5str", &stats);
        assert_eq!(e7.bonus, 6);

        // Pure dice & pure constants: no redundant calc badge (already literal in formula)
        let e8 = evaluate_roll_formula("d20", &stats);
        assert_eq!(e8.dice_terms, vec!["d20"]);
        assert_eq!(e8.calc_badge(), None);

        let e9 = evaluate_roll_formula("-2", &stats);
        assert_eq!(e9.bonus, -2);
        assert_eq!(e9.calc_badge(), None);

        let e10 = evaluate_roll_formula("3d10+12", &stats);
        assert_eq!(e10.bonus, 12);
        assert_eq!(e10.calc_badge(), None);

        // Static strings
        assert!(evaluate_roll_formula("zawsze", &stats).is_static);
        assert!(evaluate_roll_formula("X", &stats).is_static);
        assert!(evaluate_roll_formula("", &stats).is_static);
        assert!(evaluate_roll_formula("d4/2xd4", &stats).is_static);
        assert!(evaluate_roll_formula("d6+stała --> 2d4 + 0.5 stała", &stats).is_static);
    }

    #[test]
    fn resolves_weapon_slot_actions_and_overrides() {
        let actions = vec![
            ActionCard {
                card_value: 2,
                action_name: "Cios".into(),
                action_cost: 1.0,
                range: "Mele".into(),
                hit_roll: "d20+dex".into(),
                damage_roll: "d6+str".into(),
                targets: "1".into(),
                turn_execution: "Gracza".into(),
                description: String::new(),
            },
            ActionCard {
                card_value: 6,
                action_name: "Pchnięcie".into(),
                action_cost: 1.5,
                range: "5ft".into(),
                hit_roll: "d20+dex".into(),
                damage_roll: "d8+str".into(),
                targets: "1".into(),
                turn_execution: "Gracza".into(),
                description: String::new(),
            },
            ActionCard {
                card_value: 10,
                action_name: "Finał".into(),
                action_cost: 2.0,
                range: "Mele".into(),
                hit_roll: "d20+2dex".into(),
                damage_roll: "2d8+str".into(),
                targets: "1".into(),
                turn_execution: "Gracza".into(),
                description: String::new(),
            },
        ];

        assert_eq!(
            resolve_slot_actions(&actions, None, None),
            SlotActionResolution::Empty
        );
        assert_eq!(
            resolve_slot_actions(&actions, Some(1), None),
            SlotActionResolution::TooLow {
                entered: 1,
                lowest_required: 2
            }
        );

        // Card 8 unlocks 2 and 6, defaulting to 6 (index 1) with alternative 2 (index 0)
        match resolve_slot_actions(&actions, Some(8), None) {
            SlotActionResolution::Unlocked {
                primary_index,
                primary,
                alternatives,
            } => {
                assert_eq!(primary_index, 1);
                assert_eq!(primary.action_name, "Pchnięcie");
                assert_eq!(alternatives.len(), 1);
                assert_eq!(alternatives[0].0, 0);
            }
            other => panic!("expected Unlocked, got {other:?}"),
        }

        // Override to index 0 when card 10 is entered -> primary is 0, alternatives are [1, 2]
        match resolve_slot_actions(&actions, Some(10), Some(0)) {
            SlotActionResolution::Unlocked {
                primary_index,
                alternatives,
                ..
            } => {
                assert_eq!(primary_index, 0);
                assert_eq!(alternatives.len(), 2);
                assert_eq!(alternatives[0].0, 1);
                assert_eq!(alternatives[1].0, 2);
            }
            other => panic!("expected Unlocked, got {other:?}"),
        }

        // Invalid override (index 2 requires 10, entered 7) falls back to highest unlocked (index 1)
        match resolve_slot_actions(&actions, Some(7), Some(2)) {
            SlotActionResolution::Unlocked { primary_index, .. } => {
                assert_eq!(primary_index, 1);
            }
            other => panic!("expected Unlocked, got {other:?}"),
        }
    }
}
