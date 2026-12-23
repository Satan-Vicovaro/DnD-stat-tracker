//! Readable specification tests for Shop, Exact-Coin Economy, Reworked Armor (ADR-007),
//! Worn Containers, Pocketed Clothing Fallback, Custom Categories, and Stack Split/Merge.

use game_core::{
    ArmorTier, CoinType, ConsumableEffect, ConsumableSpec, DomainEvent, GameCommand, GameEngine,
    GameError, ItemCategory, ItemDraft, ItemLocation, Modifier, Payment, ShopTab, StatKey,
    clothing_suggested_unit_cost, repair_kit_suggested_cost,
};

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn shop_catalog_has_five_tabs_subcategories_and_polish_accent_insensitive_search() {
    let engine = GameEngine::new("Kajzer");

    // 59 cleaned-up items across 5 tabs
    assert_eq!(engine.shop_catalog.len(), 59);
    assert_eq!(ShopTab::ALL.len(), 5);
    assert!(!engine.shop_items(ShopTab::Weapons, "").is_empty());
    assert!(!engine.shop_items(ShopTab::Protection, "").is_empty());
    assert!(!engine.shop_items(ShopTab::Gear, "").is_empty());
    assert!(!engine.shop_items(ShopTab::ConsumablesAndMagic, "").is_empty());

    // Standalone legacy "Ubranie z kieszeniami" and split light/heavy armor tools are gone;
    // replaced by pocketed clothing option + unified "Zestaw naprawczy".
    assert!(
        engine
            .shop_catalog
            .iter()
            .all(|t| t.name != "Ubranie z kieszeniami")
    );
    assert!(
        engine
            .shop_catalog
            .iter()
            .any(|t| t.id == "repair-kit" && t.is_repair_kit)
    );

    // Accent-insensitive Polish search: "luk" finds Łuk krótki & Łuk długi; "plonac" finds burning ammo
    let bows = engine.shop_items(ShopTab::Weapons, "luk");
    assert!(bows.iter().any(|i| i.id == "ranged-luk-krotki"));
    assert!(bows.iter().any(|i| i.id == "ranged-luk-dlugi"));
    let burning = engine.shop_items(ShopTab::All, "plonac");
    assert_eq!(burning.len(), 2);
}

#[test]
fn exact_coin_economy_blocks_auto_exchange_and_adds_coin_weight_to_backpack() {
    let mut engine = GameEngine::new("Kajzer");
    engine
        .apply(GameCommand::SetCoin {
            coin: CoinType::Gold,
            amount: 10,
        })
        .expect("set gold");

    // 10 Gold cannot pay a 5 Silver cost (no automatic currency exchange per ADR-007)
    let err = engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "melee-buzdygan".to_string(),
            quantity: 1,
            payment: Payment::silver(5),
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect_err("exact coin check must reject missing silver");
    assert!(matches!(err, GameError::InsufficientFunds { .. }));

    // Add 100 Silver and 50 Copper -> backpack coin weight = 10*0.005 + 100*0.004 + 50*0.01 = 0.05 + 0.4 + 0.5 = 0.95
    engine
        .apply(GameCommand::SetCoin {
            coin: CoinType::Silver,
            amount: 100,
        })
        .expect("set silver");
    engine
        .apply(GameCommand::SetCoin {
            coin: CoinType::Copper,
            amount: 50,
        })
        .expect("set copper");

    let spaces = engine.inventory_spaces();
    assert!(approx_eq(spaces.backpack.used, 0.95));

    // Paying 5 silver succeeds and reduces coin weight cleanly
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "melee-buzdygan".to_string(),
            quantity: 1,
            payment: Payment::silver(5),
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect("buy mace");
    assert_eq!(engine.wallet.silver, 95);
    assert_eq!(engine.inventory.len(), 1);
    assert_eq!(engine.inventory[0].location, ItemLocation::Backpack);
}

#[test]
fn reworked_armor_slots_pooled_hp_penalties_and_whole_armor_repair() {
    let mut engine = GameEngine::new("Kajzer");
    // Level 1 baseline: Defense 10, MaxAp 1, MaxStamina 1, Movement 30, MaxArmorSlots 6
    engine
        .apply(GameCommand::SetCoin {
            coin: CoinType::Silver,
            amount: 1000,
        })
        .expect("coins");

    // Buy 7 Plate fragments (stacked in Backpack at first)
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "armor-plytowa".to_string(),
            quantity: 7,
            payment: Payment::silver(350),
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect("buy 7 plate");
    let stack_id = engine.inventory[0].id;
    assert_eq!(engine.inventory[0].quantity, 7);

    // Equip 6 fragments into Worn (each auto-splits 1 off the stack)
    for _ in 0..6 {
        engine
            .apply(GameCommand::EquipItem { id: stack_id })
            .expect("equip plate fragment");
    }
    // 7th fragment is blocked by max_armor_slots (6/6)
    assert_eq!(
        engine.apply(GameCommand::EquipItem { id: stack_id }),
        Err(GameError::ArmorSlotsFull { used: 6, max: 6 })
    );

    // Verify full Plate suit @ 6 slots per ADR-007:
    // 30 HP, 18 Reduction, full repair = (1 + 18) * 30 = 570 silver
    // Flat penalties: Def -6 (10->4), AP -3 (1->-2), Stam -1.5 (1 - 1.5 = -0.5 -> -1), Move -9 (30->21)
    let armor = engine.armor_snapshot();
    assert_eq!(armor.worn_slots, 6);
    assert_eq!(armor.armor_max_hp, 30);
    assert_eq!(armor.armor_current_hp, 30);
    assert_eq!(armor.total_reduction, 18);
    assert_eq!(armor.full_repair_cost_silver, 570);
    assert_eq!(engine.stat_total(&StatKey::Defense), 4);
    assert_eq!(engine.stat_total(&StatKey::Movement), 21);

    // Even at 0 armor HP, reduction and penalties stay at 100%
    engine
        .apply(GameCommand::AdjustArmorDamage { delta: 99 })
        .expect("zero armor hp");
    let broken = engine.armor_snapshot();
    assert_eq!(broken.armor_current_hp, 0);
    assert_eq!(broken.total_reduction, 18);
    assert_eq!(engine.stat_total(&StatKey::Defense), 4);

    // Repair full armor with coins -> costs 570 silver (650 - 570 = 80)
    engine
        .apply(GameCommand::RepairFullArmorWithCoins)
        .expect("repair with coins");
    assert_eq!(engine.armor_snapshot().armor_current_hp, 30);
    assert_eq!(engine.wallet.silver, 80);
}

#[test]
fn repair_kit_buys_with_budget_splits_merges_by_silver_and_shrinks_space_when_used() {
    let mut engine = GameEngine::new("Kajzer");
    assert_eq!(repair_kit_suggested_cost(100), 150);

    engine
        .apply(GameCommand::SetCoin {
            coin: CoinType::Silver,
            amount: 500,
        })
        .expect("coins");

    // Buy 1 Leather armor (1 slot -> 5 HP, 0 red -> C_full = (1+0)*5 = 5 silver) and equip it
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "armor-skorzana".to_string(),
            quantity: 1,
            payment: Payment::silver(15),
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect("buy leather");
    let armor_id = engine.inventory[0].id;
    engine
        .apply(GameCommand::EquipItem { id: armor_id })
        .expect("equip leather");

    // Buy Repair Kit with X = 100 silver budget (cost 150s, dynamic space = 0.05 * 100 = 5.0)
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "repair-kit".to_string(),
            quantity: 1,
            payment: Payment::silver(150),
            with_pockets: false,
            repair_budget_silver: Some(100),
        })
        .expect("buy repair kit");
    let kit_id = engine
        .inventory
        .iter()
        .find(|i| i.is_repair_kit())
        .expect("kit exists")
        .id;
    assert_eq!(
        engine
            .inventory
            .iter()
            .find(|i| i.id == kit_id)
            .expect("kit")
            .repair_kit_silver,
        Some(100)
    );
    assert!(approx_eq(
        engine
            .inventory
            .iter()
            .find(|i| i.id == kit_id)
            .expect("kit")
            .total_space(),
        5.0
    ));

    // Split kit by remaining_silver: 100s -> 60s + 40s (both stay in Backpack!)
    let split_events = engine
        .apply(GameCommand::SplitItem {
            id: kit_id,
            split_amount: 40,
        })
        .expect("split repair kit");
    let split_kit_id = match split_events.as_slice() {
        [DomainEvent::ItemSplit { new_item, .. }] => new_item.id,
        other => panic!("unexpected events: {other:?}"),
    };
    let k1 = engine.inventory.iter().find(|i| i.id == kit_id).expect("k1");
    let k2 = engine
        .inventory
        .iter()
        .find(|i| i.id == split_kit_id)
        .expect("k2");
    assert_eq!(k1.location, ItemLocation::Backpack);
    assert_eq!(k2.location, ItemLocation::Backpack);
    assert_eq!(k1.repair_kit_silver, Some(60));
    assert_eq!(k2.repair_kit_silver, Some(40));
    assert!(approx_eq(k1.total_space(), 3.0));
    assert!(approx_eq(k2.total_space(), 2.0));

    // Merge them back via MergeItems -> 100s again
    assert_eq!(engine.mergeable_peer_ids(kit_id), vec![split_kit_id]);
    engine
        .apply(GameCommand::MergeItems {
            target_id: kit_id,
            source_id: split_kit_id,
        })
        .expect("merge repair kits");
    let merged = engine.inventory.iter().find(|i| i.id == kit_id).expect("merged");
    assert_eq!(merged.repair_kit_silver, Some(100));

    // Damage leather armor (3 dmg), repair full armor using the kit (C_full = 5s -> kit shrinks to 95s, space 4.75)
    engine
        .apply(GameCommand::AdjustArmorDamage { delta: 3 })
        .expect("damage leather");
    engine
        .apply(GameCommand::RepairFullArmorWithKit { kit_id })
        .expect("repair with kit");
    assert_eq!(engine.armor_snapshot().armor_current_hp, 5);
    let after = engine.inventory.iter().find(|i| i.id == kit_id).expect("after");
    assert_eq!(after.repair_kit_silver, Some(95));
    assert!(approx_eq(after.total_space(), 4.75));
}

#[test]
fn containers_allow_owning_multiple_with_only_one_active_and_weight_exempt() {
    let mut engine = GameEngine::new("Kajzer");
    // Baseline Backpack max = 10 + 4*1 = 14; Quiver max = 0 (hidden)
    assert_eq!(engine.stat_total(&StatKey::BackpackSpace), 14);
    assert!(!engine.inventory_spaces().quiver.visible);

    // Buy 2 Plecaks (free for test) -> stacked in Backpack (space 5*2 = 10)
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "gear-plecak".to_string(),
            quantity: 2,
            payment: Payment::ZERO,
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect("buy 2 backpacks");
    let bp_stack_id = engine.inventory[0].id;
    assert!(approx_eq(engine.inventory_spaces().backpack.used, 10.0));

    // Equip 1 Plecak -> auto-splits 1 into Worn (+10 backpack space -> 24, weight-exempt),
    // while the 2nd Plecak remains in Backpack (still weighs 5.0 and grants 0 extra space!)
    engine
        .apply(GameCommand::EquipItem { id: bp_stack_id })
        .expect("equip 1 backpack");
    assert_eq!(engine.stat_total(&StatKey::BackpackSpace), 24);
    assert!(approx_eq(engine.inventory_spaces().backpack.used, 5.0));

    // Buy & equip Plecak podróżnika (+20) -> swaps old Plecak out to Backpack cleanly
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "gear-plecak-podroznika".to_string(),
            quantity: 1,
            payment: Payment::ZERO,
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect("buy traveler backpack");
    let traveler_id = engine
        .inventory
        .iter()
        .find(|i| i.name == "Plecak podróżnika")
        .expect("traveler")
        .id;
    engine
        .apply(GameCommand::EquipItem { id: traveler_id })
        .expect("equip traveler");
    assert_eq!(engine.stat_total(&StatKey::BackpackSpace), 34); // 14 + 20, NOT +30!

    // Same for Quiver: own 2 Kołczans -> only 1 active (+10), buying arrows routes to Quiver
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "gear-kolczan".to_string(),
            quantity: 2,
            payment: Payment::ZERO,
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect("buy 2 quivers");
    let quiver_stack_id = engine
        .inventory
        .iter()
        .find(|i| i.name == "Kołczan")
        .expect("quiver")
        .id;
    engine
        .apply(GameCommand::EquipItem {
            id: quiver_stack_id,
        })
        .expect("equip 1 quiver");
    assert_eq!(engine.stat_total(&StatKey::QuiverSpace), 10);
    assert!(engine.inventory_spaces().quiver.visible);

    // Buying 10 arrows auto-places into Quiver when active
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "ammo-strzala".to_string(),
            quantity: 10,
            payment: Payment::ZERO,
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect("buy arrows");
    let arrows = engine
        .inventory
        .iter()
        .find(|i| i.name == "Strzała")
        .expect("arrows");
    assert_eq!(arrows.location, ItemLocation::Quiver);
    assert!(approx_eq(engine.inventory_spaces().quiver.used, 5.0));
}

#[test]
fn pocketed_clothing_grants_quick_space_unarmored_and_falls_back_to_backpack_when_armored() {
    let mut engine = GameEngine::new("Kajzer");
    assert_eq!(clothing_suggested_unit_cost(50, false), 50);
    assert_eq!(clothing_suggested_unit_cost(50, true), 60);

    // Baseline: Quick 20, Backpack 14
    assert_eq!(engine.stat_total(&StatKey::QuickSpace), 20);
    assert_eq!(engine.stat_total(&StatKey::BackpackSpace), 14);

    // Buy & equip Plecak (+10 Backpack -> 24) and pocketed Ubrania mieszczańskie
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "gear-plecak".to_string(),
            quantity: 1,
            payment: Payment::ZERO,
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect("buy backpack");
    let bp_id = engine.inventory[0].id;
    engine
        .apply(GameCommand::EquipItem { id: bp_id })
        .expect("equip backpack");

    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "cloth-mieszczanskie".to_string(),
            quantity: 1,
            payment: Payment::ZERO,
            with_pockets: true,
            repair_budget_silver: None,
        })
        .expect("buy pocketed outfit");
    let outfit_id = engine
        .inventory
        .iter()
        .find(|i| i.has_pockets)
        .expect("outfit")
        .id;
    assert_eq!(
        engine
            .inventory
            .iter()
            .find(|i| i.id == outfit_id)
            .expect("outfit")
            .name,
        "Ubrania mieszczańskie (z kieszeniami)"
    );
    engine
        .apply(GameCommand::EquipItem { id: outfit_id })
        .expect("equip outfit");

    // Unarmored -> +5 goes to QuickSpace (20 -> 25), Backpack stays 24
    assert_eq!(engine.stat_total(&StatKey::QuickSpace), 25);
    assert_eq!(engine.stat_total(&StatKey::BackpackSpace), 24);
    assert!(engine.inventory_spaces().pockets_in_quick);
    assert!(!engine.inventory_spaces().pockets_in_backpack);

    // Equip 1 Leather armor (0 stamina penalty) -> +5 falls back to BackpackSpace ADDITIVELY (24 -> 29)!
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "armor-skorzana".to_string(),
            quantity: 1,
            payment: Payment::ZERO,
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect("buy leather");
    let armor_id = engine
        .inventory
        .iter()
        .find(|i| i.armor_tier == Some(ArmorTier::Leather))
        .expect("leather")
        .id;
    engine
        .apply(GameCommand::EquipItem { id: armor_id })
        .expect("equip leather");

    assert_eq!(engine.stat_total(&StatKey::QuickSpace), 20);
    assert_eq!(engine.stat_total(&StatKey::BackpackSpace), 29);
    assert!(!engine.inventory_spaces().pockets_in_quick);
    assert!(engine.inventory_spaces().pockets_in_backpack);

    // Unequip armor -> +5 returns to QuickSpace
    engine
        .apply(GameCommand::UnequipItem { id: armor_id })
        .expect("unequip leather");
    assert_eq!(engine.stat_total(&StatKey::QuickSpace), 25);
    assert_eq!(engine.stat_total(&StatKey::BackpackSpace), 24);
}

#[test]
fn splitting_merging_and_multi_use_preservation_work_cleanly_in_same_section() {
    let mut engine = GameEngine::new("Kajzer");

    // Buy 5 small potions -> 1 stack of 5 in Backpack
    engine
        .apply(GameCommand::BuyCatalogItem {
            template_id: "cons-mikstura-mala".to_string(),
            quantity: 5,
            payment: Payment::ZERO,
            with_pockets: false,
            repair_budget_silver: None,
        })
        .expect("buy 5 potions");
    let id1 = engine.inventory[0].id;

    // Split 5x -> 3x + 2x in the SAME section (Backpack)
    let events = engine
        .apply(GameCommand::SplitItem {
            id: id1,
            split_amount: 2,
        })
        .expect("split 5 into 3 and 2");
    let id2 = match events.as_slice() {
        [DomainEvent::ItemSplit { new_item, .. }] => new_item.id,
        other => panic!("unexpected events: {other:?}"),
    };
    assert_eq!(engine.inventory.len(), 2);
    assert_eq!(engine.inventory[0].quantity, 3);
    assert_eq!(engine.inventory[1].quantity, 2);
    assert_eq!(engine.inventory[0].location, ItemLocation::Backpack);
    assert_eq!(engine.inventory[1].location, ItemLocation::Backpack);

    // Move 2x to Equipped and back to Backpack -> stays separate (no surprise auto-merge)
    engine
        .apply(GameCommand::MoveItem {
            id: id2,
            destination: ItemLocation::Equipped,
        })
        .expect("move to equipped");
    engine
        .apply(GameCommand::MoveItem {
            id: id2,
            destination: ItemLocation::Backpack,
        })
        .expect("move back to backpack");
    assert_eq!(engine.inventory.len(), 2);
    assert!(engine.section_has_mergeable_duplicates(ItemLocation::Backpack));

    // Explicit MergeItems combines them back into 5x
    engine
        .apply(GameCommand::MergeItems {
            target_id: id1,
            source_id: id2,
        })
        .expect("merge back to 5");
    assert_eq!(engine.inventory.len(), 1);
    assert_eq!(engine.inventory[0].quantity, 5);

    // Multi-use consumable: create 2x item with 4 max uses, use once (3/4), split -> (3/4) + (4/4),
    // use second stack too (3/4) -> merging two partially-used stacks is blocked!
    let custom_events = engine
        .apply(GameCommand::AddCustomItem {
            draft: ItemDraft {
                name: "Bandaże polowe".to_string(),
                category: ItemCategory::Consumable,
                description: String::new(),
                space_taken: 0.5,
                quantity: 2,
                modifiers: Vec::new(),
                actions: Vec::new(),
                armor_tier: None,
                has_pockets: false,
                container: None,
                consumable: Some(ConsumableSpec {
                    effect: ConsumableEffect::FixedHeal { amount: 5 },
                    max_uses: 4,
                }),
                repair_kit_silver: None,
                magic_capacity: None,
            },
            location: ItemLocation::Backpack,
            payment: Payment::ZERO,
        })
        .expect("add multi-use item");
    let band_id = match custom_events.as_slice() {
        [DomainEvent::ItemAdded { item, .. }] => item.id,
        other => panic!("unexpected events: {other:?}"),
    };
    engine
        .apply(GameCommand::UseItem {
            id: band_id,
            heal_override: None,
        })
        .expect("use once");
    let split_band = engine
        .apply(GameCommand::SplitItem {
            id: band_id,
            split_amount: 1,
        })
        .expect("split multi-use");
    let band2_id = match split_band.as_slice() {
        [DomainEvent::ItemSplit { new_item, .. }] => new_item.id,
        other => panic!("unexpected events: {other:?}"),
    };
    assert_eq!(
        engine
            .inventory
            .iter()
            .find(|i| i.id == band_id)
            .expect("b1")
            .current_uses,
        3
    );
    assert_eq!(
        engine
            .inventory
            .iter()
            .find(|i| i.id == band2_id)
            .expect("b2")
            .current_uses,
        4
    );
    // While band2 is full (4/4), they ARE mergeable; once band2 is also used (3/4), merge is blocked
    assert!(!engine.mergeable_peer_ids(band_id).is_empty());
    engine
        .apply(GameCommand::UseItem {
            id: band2_id,
            heal_override: None,
        })
        .expect("use second");
    assert!(engine.mergeable_peer_ids(band_id).is_empty());
    assert!(matches!(
        engine.apply(GameCommand::MergeItems {
            target_id: band_id,
            source_id: band2_id,
        }),
        Err(GameError::CannotMerge { .. })
    ));
}

#[test]
fn custom_categories_cannot_delete_non_empty_and_stash_limit_is_customizable() {
    let mut engine = GameEngine::new("Kajzer");

    // Stash starts unlimited; user can set and clear a space limit
    assert_eq!(engine.inventory_spaces().stash.max, None);
    engine
        .apply(GameCommand::SetCategorySpaceLimit {
            location: ItemLocation::Stash,
            max_space: Some(50.0),
        })
        .expect("set stash limit");
    assert_eq!(engine.inventory_spaces().stash.max, Some(50.0));
    engine
        .apply(GameCommand::SetCategorySpaceLimit {
            location: ItemLocation::Stash,
            max_space: None,
        })
        .expect("clear stash limit");
    assert_eq!(engine.inventory_spaces().stash.max, None);

    // Built-in formula slot rejects manual space limit
    assert_eq!(
        engine.apply(GameCommand::SetCategorySpaceLimit {
            location: ItemLocation::Backpack,
            max_space: Some(99.0),
        }),
        Err(GameError::CategoryLimitNotEditable)
    );

    // Create custom category (unlimited by default)
    let created = engine
        .apply(GameCommand::CreateCustomCategory {
            name: "Juki konia".to_string(),
            max_space: None,
        })
        .expect("create custom category");
    let cat_id = match created.as_slice() {
        [DomainEvent::CustomCategoryCreated { category }] => category.id,
        other => panic!("unexpected events: {other:?}"),
    };
    assert_eq!(engine.inventory_spaces().custom[0].space.max, None);

    // Put an item with +5 STR modifier into custom category -> modifier must NOT apply there!
    let added = engine
        .apply(GameCommand::AddCustomItem {
            draft: ItemDraft {
                name: "Pierścień Siły".to_string(),
                category: ItemCategory::Misc,
                description: String::new(),
                space_taken: 1.0,
                quantity: 1,
                modifiers: vec![Modifier::add("Pierścień Siły", StatKey::Str, 5.0)],
                actions: Vec::new(),
                armor_tier: None,
                has_pockets: false,
                container: None,
                consumable: None,
                repair_kit_silver: None,
                magic_capacity: None,
            },
            location: ItemLocation::Custom { id: cat_id },
            payment: Payment::ZERO,
        })
        .expect("add ring to custom category");
    let ring_id = match added.as_slice() {
        [DomainEvent::ItemAdded { item, .. }] => item.id,
        other => panic!("unexpected events: {other:?}"),
    };
    assert_eq!(engine.stat_total(&StatKey::Str), 0);

    // Cannot delete non-empty custom category!
    assert_eq!(
        engine.apply(GameCommand::DeleteCustomCategory { id: cat_id }),
        Err(GameError::CategoryNotEmpty {
            id: cat_id,
            item_count: 1
        })
    );

    // Move ring to Equipped -> modifier activates (+5 STR, +15 MaxHp) and category can now be deleted
    engine
        .apply(GameCommand::MoveItem {
            id: ring_id,
            destination: ItemLocation::Equipped,
        })
        .expect("move ring to equipped");
    assert_eq!(engine.stat_total(&StatKey::Str), 5);
    assert_eq!(engine.stat_total(&StatKey::MaxHp), 25); // 10 + 3*5

    engine
        .apply(GameCommand::DeleteCustomCategory { id: cat_id })
        .expect("delete now-empty custom category");
    assert!(engine.custom_categories.is_empty());
}

#[test]
fn swapping_items_works_within_section_across_sections_and_with_worn_gear() {
    let mut engine = GameEngine::new("Kajzer");

    // Buy sword, dagger, leather armor, plate armor
    for tpl in [
        "melee-miecz-dlugi",
        "melee-topor",
        "armor-skorzana",
        "armor-plytowa",
    ] {
        engine
            .apply(GameCommand::BuyCatalogItem {
                template_id: tpl.to_string(),
                quantity: 1,
                payment: Payment::ZERO,
                with_pockets: false,
                repair_budget_silver: None,
            })
            .expect("buy item");
    }

    let sword_id = engine.inventory[0].id;
    let dagger_id = engine.inventory[1].id;
    let leather_id = engine.inventory[2].id;
    let plate_id = engine.inventory[3].id;

    // Move sword to Equipped; dagger stays in Backpack
    engine
        .apply(GameCommand::MoveItem {
            id: sword_id,
            destination: ItemLocation::Equipped,
        })
        .expect("move sword");

    // 1) Cross-section swap: sword (Equipped) <-> dagger (Backpack)
    engine
        .apply(GameCommand::SwapItems {
            first_id: sword_id,
            second_id: dagger_id,
        })
        .expect("cross-section swap");
    assert_eq!(
        engine.inventory.iter().find(|i| i.id == sword_id).unwrap().location,
        ItemLocation::Backpack
    );
    assert_eq!(
        engine.inventory.iter().find(|i| i.id == dagger_id).unwrap().location,
        ItemLocation::Equipped
    );

    // 2) Same-section swap: leather <-> plate in Backpack swaps their ordering
    let pos_leather_before = engine.inventory.iter().position(|i| i.id == leather_id).unwrap();
    let pos_plate_before = engine.inventory.iter().position(|i| i.id == plate_id).unwrap();
    engine
        .apply(GameCommand::SwapItems {
            first_id: leather_id,
            second_id: plate_id,
        })
        .expect("same-section swap");
    assert_eq!(
        engine.inventory.iter().position(|i| i.id == leather_id).unwrap(),
        pos_plate_before
    );
    assert_eq!(
        engine.inventory.iter().position(|i| i.id == plate_id).unwrap(),
        pos_leather_before
    );

    // 3) Equip leather, then swap worn leather <-> plate in Backpack!
    engine
        .apply(GameCommand::EquipItem { id: leather_id })
        .expect("equip leather");
    assert_eq!(engine.armor_snapshot().total_reduction, 0);

    engine
        .apply(GameCommand::SwapItems {
            first_id: leather_id,
            second_id: plate_id,
        })
        .expect("swap worn leather with plate");
    assert_eq!(
        engine.inventory.iter().find(|i| i.id == plate_id).unwrap().location,
        ItemLocation::Worn
    );
    assert_eq!(
        engine.inventory.iter().find(|i| i.id == leather_id).unwrap().location,
        ItemLocation::Backpack
    );
    assert_eq!(engine.armor_snapshot().total_reduction, 3);

    // 4) Swapping worn plate with non-wearable sword is rejected cleanly
    assert_eq!(
        engine.apply(GameCommand::SwapItems {
            first_id: plate_id,
            second_id: sword_id,
        }),
        Err(GameError::ItemNotWearable { id: sword_id })
    );

    // 5) MoveItemRelative: insert dagger between sword and leather in Backpack
    // Currently Backpack has [leather, sword] (in some order); place sword before leather, then dagger after sword -> [sword, dagger, leather]
    engine
        .apply(GameCommand::MoveItemRelative {
            id: sword_id,
            anchor_id: leather_id,
            after: false,
        })
        .expect("sword before leather");
    engine
        .apply(GameCommand::MoveItemRelative {
            id: dagger_id,
            anchor_id: sword_id,
            after: true,
        })
        .expect("dagger after sword");
    let bp_ids: Vec<u64> = engine
        .inventory
        .iter()
        .filter(|i| i.location == ItemLocation::Backpack)
        .map(|i| i.id)
        .collect();
    assert_eq!(bp_ids, vec![sword_id, dagger_id, leather_id]);
}
