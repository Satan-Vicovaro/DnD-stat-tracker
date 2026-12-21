//! Readable specification tests for Step 1: Character Stats, Progression & Modifier Pipeline.
//!
//! Each test follows a plain **GIVEN / WHEN / THEN** structure with explicit expected math
//! so game rules can be verified directly by reading the test file.

use game_core::{
    BonusScope, Character, CharacterError, CoreStat, Modifier, ModifierOp, ModifierProvider,
    Ruleset, ScalingTerm, StatCalculator, StatKey, StatQuery, StatScalingRule, round_stat,
};

// ============================================================================
// Test Helpers
// ============================================================================

/// Tiny fluent builder to make test setup read like a tabletop character sheet.
struct HeroBuilder {
    character: Character,
    rules: Ruleset,
}

impl HeroBuilder {
    fn new(name: &str) -> Self {
        Self {
            character: Character::new(name),
            rules: Ruleset::default(),
        }
    }

    fn level(mut self, level: u32) -> Self {
        self.character.set_level(level).expect("valid level >= 1");
        self
    }

    fn stats(mut self, str_pts: i32, dex_pts: i32, wis_pts: i32, cha_pts: i32) -> Self {
        self.character.attributes.base_str = str_pts;
        self.character.attributes.base_dex = dex_pts;
        self.character.attributes.base_wis = wis_pts;
        self.character.attributes.base_cha = cha_pts;
        self
    }

    fn bonus_with_derivatives(mut self, stat: CoreStat, value: i32) -> Self {
        self.character
            .set_bonus_stat(stat, BonusScope::WithDerivatives, value);
        self
    }

    fn bonus_attribute_only(mut self, stat: CoreStat, value: i32) -> Self {
        self.character
            .set_bonus_stat(stat, BonusScope::AttributeOnly, value);
        self
    }

    fn build(self) -> (Character, Ruleset) {
        (self.character, self.rules)
    }
}

/// Simple modifier provider used in tests to simulate future subsystems
/// (items, armor penalties, status effects, buffs, racial traits).
struct StaticModifiers(Vec<Modifier>);

impl ModifierProvider for StaticModifiers {
    fn collect_modifiers(
        &self,
        stat: &StatKey,
        _query: &mut StatQuery<'_, '_>,
        out: &mut Vec<Modifier>,
    ) {
        for modifier in &self.0 {
            if &modifier.stat == stat {
                out.push(modifier.clone());
            }
        }
    }
}

// ============================================================================
// 1. Mathematical Rounding (0.5 rounds up / away from zero)
// ============================================================================

#[test]
fn mathematical_rounding_rounds_halves_up_to_integer() {
    // Below 0.5 rounds toward zero
    assert_eq!(round_stat(0.0), 0);
    assert_eq!(round_stat(0.49), 0);
    assert_eq!(round_stat(1.499), 1);
    assert_eq!(round_stat(-0.49), 0);

    // Exact 0.5 and above rounds away from zero (mathematical half-up)
    assert_eq!(round_stat(0.5), 1);
    assert_eq!(round_stat(1.5), 2);
    assert_eq!(round_stat(2.5), 3);
    assert_eq!(round_stat(-0.5), -1);
    assert_eq!(round_stat(-1.5), -2);

    // IEEE-754 drift near 0.5 (1.0 - 5 * 0.1 = 0.49999999999999994) still rounds to 1
    let drifted_half = 1.0 - 0.1 - 0.1 - 0.1 - 0.1 - 0.1;
    assert_eq!(round_stat(drifted_half), 1);
}

// ============================================================================
// 2. Level & Stat-Point Progression
// ============================================================================

#[test]
fn level_progression_grants_3_points_at_level_1_and_2_per_extra_level() {
    let rules = Ruleset::default();
    let mut hero = Character::new("Kajzer");

    // Level 1: 3 starting points
    assert_eq!(hero.earned_stat_points(&rules), 3);
    assert_eq!(hero.unspent_stat_points(&rules), 3);

    // Level 5: 3 + (5 - 1) * 2 = 11 points
    hero.set_level(5).expect("level 5 is valid");
    assert_eq!(hero.earned_stat_points(&rules), 11);
    assert_eq!(hero.unspent_stat_points(&rules), 11);

    // Modify level by +1 -> Level 6: 3 + 5 * 2 = 13 points
    hero.modify_level(1).expect("level up succeeds");
    assert_eq!(hero.level, 6);
    assert_eq!(hero.earned_stat_points(&rules), 13);
}

#[test]
fn allocating_and_refunding_stat_points_enforces_rules() {
    let rules = Ruleset::default();
    let mut hero = Character::new("Kajzer"); // Level 1 -> 3 unspent points

    // Spend 2 into STR and 1 into DEX -> 0 left
    hero.modify_base_stat(CoreStat::Str, 2, &rules)
        .expect("spending 2 of 3 succeeds");
    hero.modify_base_stat(CoreStat::Dex, 1, &rules)
        .expect("spending last 1 succeeds");
    assert_eq!(hero.unspent_stat_points(&rules), 0);

    // Cannot spend when 0 points remain
    let err = hero.modify_base_stat(CoreStat::Wis, 1, &rules);
    assert_eq!(
        err,
        Err(CharacterError::InsufficientStatPoints {
            requested: 1,
            available: 0,
        })
    );

    // Refund 1 STR -> 1 unspent point available again
    hero.modify_base_stat(CoreStat::Str, -1, &rules)
        .expect("refunding 1 STR succeeds");
    assert_eq!(hero.attributes.base_str, 1);
    assert_eq!(hero.unspent_stat_points(&rules), 1);

    // Cannot reduce a base attribute below 0
    let below_zero = hero.modify_base_stat(CoreStat::Cha, -1, &rules);
    assert_eq!(
        below_zero,
        Err(CharacterError::StatBelowZero { stat: CoreStat::Cha })
    );
}

#[test]
fn level_cannot_drop_below_1() {
    let mut hero = Character::new("Kajzer");

    assert_eq!(hero.set_level(0), Err(CharacterError::LevelBelowMinimum));
    assert_eq!(
        hero.modify_level(-1),
        Err(CharacterError::LevelBelowMinimum)
    );
    assert_eq!(hero.level, 1);
}

#[test]
fn leveling_down_after_spending_points_blocks_further_spending_until_refunded() {
    let rules = Ruleset::default();
    let mut hero = Character::new("Kajzer");

    // Level 2 gives 5 points; spend all 5 on STR
    hero.set_level(2).expect("level 2 is valid");
    hero.modify_base_stat(CoreStat::Str, 5, &rules)
        .expect("spending 5 of 5 succeeds");

    // Drop back to Level 1 (only 3 earned) -> -2 unspent points
    hero.modify_level(-1).expect("level 1 is valid");
    assert_eq!(hero.unspent_stat_points(&rules), -2);

    // Further spending is blocked, while refunding is still allowed
    assert_eq!(
        hero.modify_base_stat(CoreStat::Dex, 1, &rules),
        Err(CharacterError::InsufficientStatPoints {
            requested: 1,
            available: -2,
        })
    );
    hero.modify_base_stat(CoreStat::Str, -2, &rules)
        .expect("refunding 2 STR brings unspent back to 0");
    assert_eq!(hero.unspent_stat_points(&rules), 0);
}

// ============================================================================
// 3. Baseline Level-1 Character (0 Allocated Stats)
// ============================================================================

#[test]
fn fresh_level_1_character_has_expected_baseline_stats() {
    let (hero, rules) = HeroBuilder::new("Kajzer").level(1).stats(0, 0, 0, 0).build();
    let calc = StatCalculator::with_base_scaling(&rules);
    let snap = calc.snapshot(&hero);

    assert_eq!(snap.level, 1);
    assert_eq!(snap.unspent_stat_points, 3);
    assert_eq!(snap.str.total, 0);
    assert_eq!(snap.dex.total, 0);
    assert_eq!(snap.wis.total, 0);
    assert_eq!(snap.cha.total, 0);

    assert_eq!(snap.max_hp.total, 10); // 10 + 0 + 0
    assert_eq!(snap.defense.total, 10); // 10 + 0 + 0
    assert_eq!(snap.max_ap.total, 1); // 1 + 0 + 0
    assert_eq!(snap.max_stamina.total, 1); // 1 + 0 + 0
    assert_eq!(snap.movement.total, 30); // flat 30
    assert_eq!(snap.max_mana.total, 1); // 0 + 0 + level(1)
    assert_eq!(snap.mana_per_turn.total, 0); // 0 + 0
    assert_eq!(snap.max_armor_slots.total, 6); // default 6 slots (ADR-007)
}

// ============================================================================
// 4. Individual Derived Stat Formulas & Rounding
// ============================================================================

#[test]
fn max_hp_scales_with_level_and_str() {
    // Formula: 10 + 2 * (level - 1) + 3 * STR
    // Level 4, STR 5 -> 10 + 6 + 15 = 31
    let (hero, rules) = HeroBuilder::new("Wojownik")
        .level(4)
        .stats(5, 0, 0, 0)
        .build();
    let calc = StatCalculator::with_base_scaling(&rules);
    let hp = calc.stat_breakdown(&hero, &StatKey::MaxHp);

    assert_eq!(hp.raw_total, 31.0);
    assert_eq!(hp.total, 31);
    assert_eq!(hp.contributions.len(), 3); // Baza (10), Poziom (+6), Siła (+15)
}

#[test]
fn defense_scales_with_level_and_dex_with_mathematical_rounding() {
    // Formula: 10 + 0.8 * (level - 1) + 1.0 * DEX
    let rules = Ruleset::default();
    let calc = StatCalculator::with_base_scaling(&rules);

    // Level 2, DEX 0 -> 10.8 -> rounds to 11
    let (h2, _) = HeroBuilder::new("L2").level(2).build();
    let d2 = calc.stat_breakdown(&h2, &StatKey::Defense);
    assert!((d2.raw_total - 10.8).abs() < 1e-9);
    assert_eq!(d2.total, 11);

    // Level 5, DEX 2 -> 10 + 3.2 + 2 = 15.2 -> rounds to 15
    let (h5, _) = HeroBuilder::new("L5").level(5).stats(0, 2, 0, 0).build();
    let d5 = calc.stat_breakdown(&h5, &StatKey::Defense);
    assert!((d5.raw_total - 15.2).abs() < 1e-9);
    assert_eq!(d5.total, 15);
}

#[test]
fn max_ap_scales_with_level_and_wis_with_half_up_rounding() {
    // Formula: 1 + 0.5 * (level - 1) + 0.5 * WIS
    let rules = Ruleset::default();
    let calc = StatCalculator::with_base_scaling(&rules);

    // Level 1, WIS 1 -> 1.0 + 0.0 + 0.5 = 1.5 -> rounds UP to 2
    let (h1, _) = HeroBuilder::new("Mag").level(1).stats(0, 0, 1, 0).build();
    assert_eq!(calc.stat_breakdown(&h1, &StatKey::MaxAp).raw_total, 1.5);
    assert_eq!(calc.stat_total(&h1, &StatKey::MaxAp), 2);

    // Level 4, WIS 3 -> 1.0 + 1.5 + 1.5 = 4.0 -> 4
    let (h4, _) = HeroBuilder::new("Mag").level(4).stats(0, 0, 3, 0).build();
    assert_eq!(calc.stat_total(&h4, &StatKey::MaxAp), 4);
}

#[test]
fn max_stamina_scales_with_level_and_cha_with_half_up_rounding() {
    // Formula: 1 + 0.25 * (level - 1) + 0.25 * CHA
    let rules = Ruleset::default();
    let calc = StatCalculator::with_base_scaling(&rules);

    // Level 1, CHA 1 -> 1.25 -> rounds DOWN to 1
    let (c1, _) = HeroBuilder::new("C1").level(1).stats(0, 0, 0, 1).build();
    assert_eq!(calc.stat_total(&c1, &StatKey::MaxStamina), 1);

    // Level 1, CHA 2 -> 1.50 -> rounds UP to 2
    let (c2, _) = HeroBuilder::new("C2").level(1).stats(0, 0, 0, 2).build();
    assert_eq!(calc.stat_total(&c2, &StatKey::MaxStamina), 2);

    // Level 3, CHA 1 -> 1 + 0.5 + 0.25 = 1.75 -> rounds UP to 2
    let (c3, _) = HeroBuilder::new("C3").level(3).stats(0, 0, 0, 1).build();
    assert_eq!(calc.stat_total(&c3, &StatKey::MaxStamina), 2);
}

#[test]
fn max_mana_and_mana_per_turn_follow_ratio_formulas() {
    // Max Mana    = (2/3) * WIS + (1/3) * CHA + level
    // Mana / Turn = (1/3) * STR + (2/3) * DEX
    // Given: Level 4, STR 2, DEX 4, WIS 3, CHA 2
    //   Max Mana    = 2.0 + 0.6667 + 4.0 = 6.6667 -> 7
    //   Mana / Turn = 0.6667 + 2.6667    = 3.3333 -> 3
    let (hero, rules) = HeroBuilder::new("Zaklinacz")
        .level(4)
        .stats(2, 4, 3, 2)
        .build();
    let calc = StatCalculator::with_base_scaling(&rules);

    assert_eq!(calc.stat_total(&hero, &StatKey::MaxMana), 7);
    assert_eq!(calc.stat_total(&hero, &StatKey::ManaPerTurn), 3);
}

// ============================================================================
// 5. Modifier Pipeline, Cascading Stats & Extensibility
// ============================================================================

#[test]
fn additive_modifiers_group_by_source_and_multiplicative_apply_last() {
    // GIVEN: Level 1 hero (base MaxHp = 10)
    //   + Ring A (+3 MaxHp), Ring A (+2 MaxHp) -> grouped as "Pierścień" (+5)
    //   + Curse (-2 MaxHp) + Blessing (+2 MaxHp) from same source -> net 0 (omitted)
    //   * Giant's Elixir (x1.5) -> (10 + 5) * 1.5 = 22.5 -> rounds UP to 23
    let (hero, rules) = HeroBuilder::new("Kajzer").level(1).build();
    let extra = StaticModifiers(vec![
        Modifier::add("Pierścień", StatKey::MaxHp, 3.0),
        Modifier::add("Pierścień", StatKey::MaxHp, 2.0),
        Modifier::add("Równowaga", StatKey::MaxHp, 2.0),
        Modifier::add("Równowaga", StatKey::MaxHp, -2.0),
        Modifier::mult("Eliksir Giganta", StatKey::MaxHp, 1.5),
    ]);

    let mut calc = StatCalculator::with_base_scaling(&rules);
    calc.add_provider(&extra);

    let hp = calc.stat_breakdown(&hero, &StatKey::MaxHp);

    assert_eq!(hp.raw_total, 22.5);
    assert_eq!(hp.total, 23);

    // Breakdown should show: Baza (+10), Pierścień (+5), Eliksir Giganta (+7.5, x1.5)
    assert_eq!(hp.contributions.len(), 3);
    assert_eq!(hp.contributions[0].source, "Baza");
    assert_eq!(hp.contributions[0].value, 10.0);
    assert_eq!(hp.contributions[1].source, "Pierścień");
    assert_eq!(hp.contributions[1].value, 5.0);
    assert_eq!(hp.contributions[2].source, "Eliksir Giganta");
    assert_eq!(hp.contributions[2].value, 7.5);
    assert_eq!(hp.contributions[2].op, ModifierOp::Mult);
    assert_eq!(hp.contributions[2].factor, Some(1.5));
}

#[test]
fn additional_attribute_with_derivatives_updates_stat_and_all_derived_stats() {
    // OPTION 1 (BonusScope::WithDerivatives):
    // GIVEN: Level 1 hero with base STR 1, innate +2 DEX (WithDerivatives),
    //        and an item granting +3 STR (WithDerivatives) + +2 MaxArmorSlots.
    // THEN:
    //   Total STR     = 1 + 3 = 4   -> MaxHp = 10 + 3 * 4 = 22
    //   Total DEX     = 0 + 2 = 2   -> Defense = 10 + 2 = 12
    //   Mana / Turn   = (1/3)*4 + (2/3)*2 = 2.667 -> 3
    //   MaxArmorSlots = 6 + 2 = 8
    let (hero, rules) = HeroBuilder::new("Tytan")
        .level(1)
        .stats(1, 0, 0, 0)
        .bonus_with_derivatives(CoreStat::Dex, 2)
        .build();
    let buffs = StaticModifiers(vec![
        Modifier::add("Pas Siły", StatKey::Str, 3.0),
        Modifier::add("Mistrz Pancerza", StatKey::MaxArmorSlots, 2.0),
    ]);

    let mut calc = StatCalculator::with_base_scaling(&rules);
    calc.add_provider(&buffs);

    assert_eq!(calc.stat_total(&hero, &StatKey::Str), 4);
    assert_eq!(calc.stat_total_for_derivatives(&hero, &StatKey::Str), 4);
    assert_eq!(calc.stat_total(&hero, &StatKey::MaxHp), 22);

    assert_eq!(calc.stat_total(&hero, &StatKey::Dex), 2);
    assert_eq!(calc.stat_total_for_derivatives(&hero, &StatKey::Dex), 2);
    assert_eq!(calc.stat_total(&hero, &StatKey::Defense), 12);

    assert_eq!(calc.stat_total(&hero, &StatKey::ManaPerTurn), 3);
    assert_eq!(calc.stat_total(&hero, &StatKey::MaxArmorSlots), 8);
}

#[test]
fn additional_attribute_only_updates_stat_without_changing_derived_stats() {
    // OPTION 2 (BonusScope::AttributeOnly):
    // GIVEN: Level 1 hero (0 base stats) with:
    //   - innate +3 DEX (AttributeOnly)
    //   - item +4 STR (AttributeOnly)
    // THEN:
    //   Total DEX = 3, Total STR = 4 (available for rolls & checks)
    //   Derivative DEX = 0, Derivative STR = 0
    //   Derived stats stay at Level-1 baseline: MaxHp = 10, Defense = 10, Mana/Turn = 0
    let (hero, rules) = HeroBuilder::new("Złodziej")
        .level(1)
        .bonus_attribute_only(CoreStat::Dex, 3)
        .build();
    let item_buffs = StaticModifiers(vec![Modifier::add_attribute_only(
        "Rękawice Chwytu",
        StatKey::Str,
        4.0,
    )]);

    let mut calc = StatCalculator::with_base_scaling(&rules);
    calc.add_provider(&item_buffs);

    // Core attributes include the attribute-only bonuses
    assert_eq!(calc.stat_total(&hero, &StatKey::Dex), 3);
    assert_eq!(calc.stat_total(&hero, &StatKey::Str), 4);

    // Derivative inputs exclude attribute-only bonuses
    assert_eq!(calc.stat_total_for_derivatives(&hero, &StatKey::Dex), 0);
    assert_eq!(calc.stat_total_for_derivatives(&hero, &StatKey::Str), 0);

    // Derived stats are completely untouched
    assert_eq!(calc.stat_total(&hero, &StatKey::MaxHp), 10);
    assert_eq!(calc.stat_total(&hero, &StatKey::Defense), 10);
    assert_eq!(calc.stat_total(&hero, &StatKey::ManaPerTurn), 0);
}

#[test]
fn mixed_with_derivatives_and_attribute_only_bonuses_combine_cleanly() {
    // GIVEN: Level 1 hero with:
    //   - base DEX = 2
    //   - innate +1 DEX (WithDerivatives)
    //   - innate +2 DEX (AttributeOnly)
    //   - item "Pierścień" +1 DEX (WithDerivatives)
    //   - item "Eliksir"   +3 DEX (AttributeOnly)
    // THEN:
    //   Total DEX          = 2 + 1 + 2 + 1 + 3 = 9
    //   Derivative DEX     = 2 + 1 + 1         = 4  (excludes +2 innate & +3 item AttributeOnly)
    //   Defense            = 10 + 4            = 14 (scales only from Derivative DEX)
    let (hero, rules) = HeroBuilder::new("Łowca")
        .level(1)
        .stats(0, 2, 0, 0)
        .bonus_with_derivatives(CoreStat::Dex, 1)
        .bonus_attribute_only(CoreStat::Dex, 2)
        .build();
    let items = StaticModifiers(vec![
        Modifier::add("Pierścień", StatKey::Dex, 1.0),
        Modifier::add("Eliksir", StatKey::Dex, 3.0).attribute_only(),
    ]);

    let mut calc = StatCalculator::with_base_scaling(&rules);
    calc.add_provider(&items);

    let dex = calc.stat_breakdown(&hero, &StatKey::Dex);
    assert_eq!(dex.total, 9);
    assert_eq!(calc.stat_total_for_derivatives(&hero, &StatKey::Dex), 4);
    assert_eq!(calc.stat_total(&hero, &StatKey::Defense), 14);

    // Breakdown preserves each contribution's scope for UI inspection
    assert!(dex.contributions.iter().any(|c| {
        c.source == "Eliksir" && c.value == 3.0 && c.scope == BonusScope::AttributeOnly
    }));
    assert!(dex.contributions.iter().any(|c| {
        c.source == "Pierścień" && c.value == 1.0 && c.scope == BonusScope::WithDerivatives
    }));
}

#[test]
fn ruleset_can_be_extended_with_custom_stats_and_swapped_formulas() {
    // GIVEN: A customized Ruleset where:
    //   1. MaxAp scales from DEX instead of WIS (demonstrating 1-line rule tuning)
    //   2. A brand-new custom stat "health_regen" = 1 + 0.1 * MaxHp (derived-from-derived!)
    let mut rules = Ruleset::default();
    rules.set_stat_rule(
        StatKey::MaxAp,
        StatScalingRule::new(
            1.0,
            vec![
                ScalingTerm::per_level_above_one(0.5),
                ScalingTerm::from_stat("Zwinność", StatKey::Dex, 0.5),
            ],
        ),
    );
    let regen_key = StatKey::custom("health_regen");
    rules.set_stat_rule(
        regen_key.clone(),
        StatScalingRule::new(
            1.0,
            vec![ScalingTerm::from_stat("Max HP", StatKey::MaxHp, 0.1)],
        ),
    );

    // Level 1, STR 5 (MaxHp = 25), DEX 4 -> MaxAp = 1 + 2 = 3; health_regen = 1 + 2.5 = 3.5 -> 4
    let (hero, _) = HeroBuilder::new("Homebrew")
        .level(1)
        .stats(5, 4, 0, 0)
        .build();
    let calc = StatCalculator::with_base_scaling(&rules);

    assert_eq!(calc.stat_total(&hero, &StatKey::MaxAp), 3);
    assert_eq!(calc.stat_breakdown(&hero, &regen_key).raw_total, 3.5);
    assert_eq!(calc.stat_total(&hero, &regen_key), 4);
}

#[test]
fn cyclic_custom_stat_rules_terminate_safely_without_overflow() {
    // GIVEN: Misconfigured cyclic rules A -> B -> A
    let mut rules = Ruleset::default();
    let stat_a = StatKey::custom("cycle_a");
    let stat_b = StatKey::custom("cycle_b");
    rules.set_stat_rule(
        stat_a.clone(),
        StatScalingRule::new(5.0, vec![ScalingTerm::from_stat("B", stat_b.clone(), 1.0)]),
    );
    rules.set_stat_rule(
        stat_b,
        StatScalingRule::new(3.0, vec![ScalingTerm::from_stat("A", stat_a.clone(), 1.0)]),
    );

    let hero = Character::new("CycleTest");
    let calc = StatCalculator::with_base_scaling(&rules);

    // A evaluates B -> B sees A is already visiting (returns 0), so B = 3, A = 5 + 3 = 8
    assert_eq!(calc.stat_total(&hero, &stat_a), 8);
}
