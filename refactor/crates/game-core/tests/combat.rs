use std::collections::BTreeMap;

use game_core::{
    CoreStat, DamageType, DomainEvent, GameCommand, GameEngine, GameError, ItemLocation,
    ManaBuffKind, Payment, StatKey,
};

fn setup_fighter() -> GameEngine {
    let mut engine = GameEngine::new("Giermek");
    engine.apply(GameCommand::SetLevel { level: 5 }).unwrap();
    // Level 5 gives 3 + 2*4 = 11 stat points
    engine
        .apply(GameCommand::ModifyBaseStat {
            stat: CoreStat::Str,
            delta: 3,
        })
        .unwrap();
    engine
        .apply(GameCommand::ModifyBaseStat {
            stat: CoreStat::Dex,
            delta: 3,
        })
        .unwrap();
    engine
        .apply(GameCommand::ModifyBaseStat {
            stat: CoreStat::Wis,
            delta: 3,
        })
        .unwrap();
    engine
        .apply(GameCommand::ModifyBaseStat {
            stat: CoreStat::Cha,
            delta: 2,
        })
        .unwrap();
    engine
}

#[test]
fn physical_and_magical_damage_follow_adr007_rules() {
    let mut engine = setup_fighter();
    // Give 2 Plate armor fragments (each +5 HP, 3 reduction -> 10 armor HP, 6 reduction)
    for _ in 0..2 {
        let events = engine
            .apply(GameCommand::BuyCatalogItem {
                template_id: "armor-plytowa".into(),
                quantity: 1,
                payment: Payment::default(),
                with_pockets: false,
                repair_budget_silver: None,
            })
            .unwrap();
        let id = events
            .iter()
            .find_map(|e| match e {
                DomainEvent::ItemAdded { item, .. } => Some(item.id),
                _ => None,
            })
            .unwrap();
        engine.apply(GameCommand::EquipItem { id }).unwrap();
    }

    let snap0 = engine.combat_snapshot();
    assert_eq!(snap0.armor_max_hp, 10);
    assert_eq!(snap0.armor_current_hp, 10);
    assert_eq!(snap0.total_mitigation, 6);
    let base_max = snap0.base_max_hp;
    assert_eq!(snap0.base_current_hp, base_max);

    // Physical hit of 10 -> mitigated by 6 -> 4 effective -> absorbed by armor (6/10 left)
    let ev1 = engine
        .apply(GameCommand::ApplyDamage {
            damage_type: DamageType::Physical,
            amount: 10,
        })
        .unwrap();
    assert_eq!(
        ev1,
        vec![DomainEvent::DamageApplied {
            damage_type: DamageType::Physical,
            raw_amount: 10,
            mitigation: 6,
            armor_absorbed: 4,
            base_hp_damage: 0,
        }]
    );
    let snap1 = engine.combat_snapshot();
    assert_eq!(snap1.armor_current_hp, 6);
    assert_eq!(snap1.base_current_hp, base_max);

    // Physical hit of 15 -> mitigated by 6 -> 9 effective -> 6 absorbed by armor (now 0/10), 3 overflows to base HP
    engine
        .apply(GameCommand::ApplyDamage {
            damage_type: DamageType::Physical,
            amount: 15,
        })
        .unwrap();
    let snap2 = engine.combat_snapshot();
    assert_eq!(snap2.armor_current_hp, 0);
    assert_eq!(snap2.base_current_hp, base_max - 3);
    // ADR-007: 100% armor reduction retained even at 0 armor HP!
    assert_eq!(snap2.total_mitigation, 6);

    // Another physical hit of 8 at 0 armor HP -> mitigated by 6 -> only 2 hits base HP
    engine
        .apply(GameCommand::ApplyDamage {
            damage_type: DamageType::Physical,
            amount: 8,
        })
        .unwrap();
    assert_eq!(engine.combat_snapshot().base_current_hp, base_max - 5);

    // Magical hit of 7 -> completely bypasses mitigation & armor
    engine
        .apply(GameCommand::ApplyDamage {
            damage_type: DamageType::Magical,
            amount: 7,
        })
        .unwrap();
    assert_eq!(engine.combat_snapshot().base_current_hp, base_max - 12);

    // Manual heal base HP by +5
    engine
        .apply(GameCommand::AdjustBaseHealth { delta: 5 })
        .unwrap();
    assert_eq!(engine.combat_snapshot().base_current_hp, base_max - 7);
}

#[test]
fn mana_buffs_modify_stats_enforce_turn_cap_and_reset_on_next_round() {
    let mut engine = setup_fighter();
    let before = engine.snapshot();
    let c0 = engine.combat_snapshot();
    assert!(c0.max_mana >= 7); // (2/3)*3 + (1/3)*2 + 5 = 7.67 -> 8
    assert_eq!(c0.current_mana, c0.max_mana);
    assert_eq!(c0.mana_per_turn, 3); // (1/3)*3 + (2/3)*3 = 3

    // Damage base HP by 4 so we can test Leczenie
    engine
        .apply(GameCommand::ApplyDamage {
            damage_type: DamageType::Magical,
            amount: 4,
        })
        .unwrap();

    // Try spending more than mana_per_turn -> rejected
    let mut too_much = BTreeMap::new();
    too_much.insert(ManaBuffKind::Defense, 4);
    assert!(matches!(
        engine.apply(GameCommand::ActivateManaEffects { buffs: too_much }),
        Err(GameError::InsufficientMana { .. })
    ));

    // Spend 3 mana (within turn cap): +1 Defense, +1 DamageReduction, +1 Heal
    let mut buffs = BTreeMap::new();
    buffs.insert(ManaBuffKind::Defense, 1);
    buffs.insert(ManaBuffKind::DamageReduction, 1);
    buffs.insert(ManaBuffKind::Heal, 1);
    engine
        .apply(GameCommand::ActivateManaEffects { buffs })
        .unwrap();

    let after = engine.snapshot();
    let c1 = engine.combat_snapshot();
    assert_eq!(after.defense.total, before.defense.total + 1);
    assert_eq!(c1.total_mitigation, 1);
    assert_eq!(c1.damage_taken_base, 3);
    assert_eq!(c1.current_mana, c0.max_mana - 3);
    assert_eq!(c1.mana_spent_this_turn, 3);
    assert_eq!(c1.turn_mana_available, 0);

    // Cancel buffs drops Defense & DR without refunding mana
    engine.apply(GameCommand::CancelManaEffects).unwrap();
    assert_eq!(engine.stat_total(&StatKey::Defense), before.defense.total);
    assert_eq!(engine.combat_snapshot().total_mitigation, 0);
    assert_eq!(engine.combat_snapshot().current_mana, c0.max_mana - 3);

    // NextRound resets mana_spent_this_turn & restores AP, increments round
    engine.apply(GameCommand::NextRound).unwrap();
    let c2 = engine.combat_snapshot();
    assert_eq!(c2.round_number, 2);
    assert_eq!(c2.mana_spent_this_turn, 0);
    assert_eq!(c2.turn_mana_available, 3);

    // Activate Akcje mana buff -> increases max_ap AND current_ap immediately
    let ap_before = c2.current_ap;
    let mut ap_buff = BTreeMap::new();
    ap_buff.insert(ManaBuffKind::ActionPoints, 1);
    engine
        .apply(GameCommand::ActivateManaEffects { buffs: ap_buff })
        .unwrap();
    let c3 = engine.combat_snapshot();
    assert!((c3.max_ap - (ap_before + 1.0)).abs() < 1e-6);
    assert!((c3.current_ap - (ap_before + 1.0)).abs() < 1e-6);

    // EndDay restores full mana and clears buffs
    engine.apply(GameCommand::EndDay).unwrap();
    let c4 = engine.combat_snapshot();
    assert_eq!(c4.current_mana, c4.max_mana);
    assert!(c4.mana_buffs.is_empty());
}

#[test]
fn weapon_slots_unlock_override_execute_undo_and_clear_on_round() {
    let mut engine = setup_fighter();
    // Buy Sword (Miecz) and move to Equipped (Podręczne)
    let events = engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "melee-miecz".into(),
            quantity: 1,
            payment: Payment::default(),
            with_pockets: false,
            repair_budget_silver: None,
        })
        .unwrap();
    let sword_id = events
        .iter()
        .find_map(|e| match e {
            DomainEvent::ItemAdded { item, .. } => Some(item.id),
            _ => None,
        })
        .unwrap();
    engine
        .apply(GameCommand::MoveItem {
            id: sword_id,
            destination: ItemLocation::Equipped,
        })
        .unwrap();

    // Set AP to 1.0 so we can test cost validation
    engine
        .apply(GameCommand::SetActionPoints { value: 1.0 })
        .unwrap();

    // Drawn card 7 unlocks card 0 (Cięcie, 1 PA), card 2 (Blok, 0.5 PA), card 5 (Cios w plecy, 0 PA), card 7 (Pchnięcie, 1 PA)
    engine
        .apply(GameCommand::SetWeaponSlotCard {
            item_id: sword_id,
            slot_index: 0,
            card_value: Some(7),
        })
        .unwrap();

    // Selecting locked card 10 (index 4) fails
    assert!(matches!(
        engine.apply(GameCommand::SelectWeaponSlotAction {
            item_id: sword_id,
            slot_index: 0,
            action_index: 4,
        }),
        Err(GameError::WeaponActionNotUnlocked { .. })
    ));

    // Selecting lower unlocked card 2 (index 1, Blok, 0.5 PA) succeeds
    engine
        .apply(GameCommand::SelectWeaponSlotAction {
            item_id: sword_id,
            slot_index: 0,
            action_index: 1,
        })
        .unwrap();

    // Execute slot 0 -> deducts 0.5 PA (1.0 -> 0.5) and marks used
    let use_ev = engine
        .apply(GameCommand::UseWeaponSlotAction {
            item_id: sword_id,
            slot_index: 0,
        })
        .unwrap();
    assert!(matches!(
        use_ev.as_slice(),
        [DomainEvent::WeaponActionUsed { ap_cost, .. }] if (*ap_cost - 0.5).abs() < 1e-6
    ));
    assert!((engine.combat_snapshot().current_ap - 0.5).abs() < 1e-6);

    // Double use rejected
    assert!(matches!(
        engine.apply(GameCommand::UseWeaponSlotAction {
            item_id: sword_id,
            slot_index: 0,
        }),
        Err(GameError::WeaponSlotAlreadyUsed { .. })
    ));

    // Slot 1 with card 7 (default Pchnięcie, 1.0 PA) fails because only 0.5 PA left
    engine
        .apply(GameCommand::SetWeaponSlotCard {
            item_id: sword_id,
            slot_index: 1,
            card_value: Some(7),
        })
        .unwrap();
    assert!(matches!(
        engine.apply(GameCommand::UseWeaponSlotAction {
            item_id: sword_id,
            slot_index: 1,
        }),
        Err(GameError::InsufficientActionPoints { .. })
    ));

    // Undo slot 0 -> refunds 0.5 PA back to 1.0 PA
    engine
        .apply(GameCommand::UndoWeaponSlotAction {
            item_id: sword_id,
            slot_index: 0,
        })
        .unwrap();
    assert!((engine.combat_snapshot().current_ap - 1.0).abs() < 1e-6);
    assert!(!engine.combat.slot(sword_id, 0).unwrap().used);

    // Now slot 1 (1.0 PA) succeeds!
    engine
        .apply(GameCommand::UseWeaponSlotAction {
            item_id: sword_id,
            slot_index: 1,
        })
        .unwrap();
    assert!((engine.combat_snapshot().current_ap - 0.0).abs() < 1e-6);

    // NextRound clears all weapon slots and restores full AP
    engine.apply(GameCommand::NextRound).unwrap();
    assert!(engine.combat.weapon_slots.is_empty());
    assert!(engine.combat_snapshot().current_ap >= 4.0);
}

#[test]
fn modify_item_quantity_adjusts_and_removes_ammo_at_zero() {
    let mut engine = setup_fighter();
    let events = engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "ammo-strzala".into(),
            quantity: 2,
            payment: Payment::default(),
            with_pockets: false,
            repair_budget_silver: None,
        })
        .unwrap();
    let arrow_id = events
        .iter()
        .find_map(|e| match e {
            DomainEvent::ItemAdded { item, .. } => Some(item.id),
            _ => None,
        })
        .unwrap();

    engine
        .apply(GameCommand::ModifyItemQuantity {
            id: arrow_id,
            delta: 1,
        })
        .unwrap();
    assert_eq!(engine.inventory[0].quantity, 3);

    engine
        .apply(GameCommand::ModifyItemQuantity {
            id: arrow_id,
            delta: -3,
        })
        .unwrap();
    assert!(engine.inventory.is_empty());
}
