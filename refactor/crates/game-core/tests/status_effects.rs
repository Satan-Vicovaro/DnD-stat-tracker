//! Readable specification tests for Status Effects targeting ANY attribute/stat:
//! core attributes (with derivatives or attribute-only), derived combat/resource stats,
//! armor/inventory capacities, multiplicative effects, and arbitrary custom stats.

use game_core::{DomainEvent, GameCommand, GameEngine, GameError, Modifier, StatKey};

#[test]
fn status_effect_can_modify_any_stat_core_derived_capacity_and_custom() {
    // GIVEN: Fresh Level-1 character (HP 10, Def 10, AP 1, Move 30, ArmorSlots 6, Mana 1)
    let mut engine = GameEngine::new("Kajzer");
    let luck = StatKey::custom("Szczęście");

    // WHEN: Adding a status effect modifying a mix of:
    //   - Core attribute with derivatives: +2 STR (-> STR +2 AND MaxHp +6)
    //   - Core attribute only:             +3 DEX AttributeOnly (-> DEX +3, Defense NOT boosted by DEX)
    //   - Derived stats directly:          +4 Defense, +10 Movement, +2 MaxArmorSlots, +5 MaxMana
    //   - Capacity stat:                   +15 BackpackSpace
    //   - Custom user-defined attribute:   +7 Szczęście
    let events = engine
        .apply(GameCommand::AddStatusEffect {
            title: "Aura Mistrza".to_string(),
            description: "Wzmacnia różne parametry postaci.".to_string(),
            active: true,
            modifiers: vec![
                Modifier::add("", StatKey::Str, 2.0),
                Modifier::add_attribute_only("", StatKey::Dex, 3.0),
                Modifier::add("", StatKey::Defense, 4.0),
                Modifier::add("", StatKey::Movement, 10.0),
                Modifier::add("", StatKey::MaxArmorSlots, 2.0),
                Modifier::add("", StatKey::MaxMana, 5.0),
                Modifier::add("", StatKey::BackpackSpace, 15.0),
                Modifier::add("", luck.clone(), 7.0),
            ],
        })
        .expect("valid status effect");

    assert!(matches!(
        events.as_slice(),
        [DomainEvent::StatusEffectAdded { effect }] if effect.id == 1 && effect.title == "Aura Mistrza"
    ));

    // THEN: Every targeted stat updates according to its scope and formula
    assert_eq!(engine.stat_total(&StatKey::Str), 2);
    assert_eq!(engine.stat_total(&StatKey::MaxHp), 16); // 10 base + 3 * 2 STR
    assert_eq!(engine.stat_total(&StatKey::Dex), 3); // AttributeOnly -> total 3
    assert_eq!(engine.stat_total_for_derivatives(&StatKey::Dex), 0); // excluded from derivatives
    assert_eq!(engine.stat_total(&StatKey::Defense), 14); // 10 base + 4 direct (NOT +3 from DEX)
    assert_eq!(engine.stat_total(&StatKey::Movement), 40); // 30 + 10
    assert_eq!(engine.stat_total(&StatKey::MaxArmorSlots), 8); // 6 + 2
    assert_eq!(engine.stat_total(&StatKey::MaxMana), 6); // 1 (level) + 5
    assert_eq!(engine.stat_total(&StatKey::BackpackSpace), 29); // 10 base + 4 * 1 Stamina + 15 status
    assert_eq!(engine.stat_total(&luck), 7);
}

#[test]
fn toggling_editing_and_removing_status_effects_updates_stats_immediately() {
    let mut engine = GameEngine::new("Kajzer");

    // Add active status: +5 Defense and x1.5 MaxHp -> HP = 15, Def = 15
    engine
        .apply(GameCommand::AddStatusEffect {
            title: "Tarcza Wiary".to_string(),
            description: String::new(),
            active: true,
            modifiers: vec![
                Modifier::add("Tarcza Wiary", StatKey::Defense, 5.0),
                Modifier::mult("Tarcza Wiary", StatKey::MaxHp, 1.5),
            ],
        })
        .expect("status added");

    assert_eq!(engine.stat_total(&StatKey::Defense), 15);
    assert_eq!(engine.stat_total(&StatKey::MaxHp), 15);

    // Toggle OFF -> stats revert to baseline (HP 10, Def 10)
    engine
        .apply(GameCommand::ToggleStatusEffect { id: 1 })
        .expect("status toggled off");
    assert_eq!(engine.stat_total(&StatKey::Defense), 10);
    assert_eq!(engine.stat_total(&StatKey::MaxHp), 10);

    // Update status (re-activate and change to +2 MaxAp)
    engine
        .apply(GameCommand::UpdateStatusEffect {
            id: 1,
            title: "Przyspieszenie".to_string(),
            description: "+2 PA".to_string(),
            active: true,
            modifiers: vec![Modifier::add("", StatKey::MaxAp, 2.0)],
        })
        .expect("status updated");
    assert_eq!(engine.stat_total(&StatKey::Defense), 10);
    assert_eq!(engine.stat_total(&StatKey::MaxAp), 3); // 1 base + 2

    // Remove status -> back to baseline AP 1
    engine
        .apply(GameCommand::RemoveStatusEffect { id: 1 })
        .expect("status removed");
    assert!(engine.status_effects.is_empty());
    assert_eq!(engine.stat_total(&StatKey::MaxAp), 1);
}

#[test]
fn status_effect_validation_rejects_empty_title_and_unknown_id() {
    let mut engine = GameEngine::new("Kajzer");

    assert_eq!(
        engine.apply(GameCommand::AddStatusEffect {
            title: "   ".to_string(),
            description: String::new(),
            active: true,
            modifiers: Vec::new(),
        }),
        Err(GameError::EmptyStatusTitle)
    );
    assert_eq!(
        engine.apply(GameCommand::ToggleStatusEffect { id: 999 }),
        Err(GameError::StatusNotFound { id: 999 })
    );
    assert_eq!(
        engine.apply(GameCommand::RemoveStatusEffect { id: 999 }),
        Err(GameError::StatusNotFound { id: 999 })
    );
}
