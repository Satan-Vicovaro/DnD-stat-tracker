use serde::{Deserialize, Serialize};

use crate::economy::{CoinWeights, Wallet};
use crate::items::{
    ArmorTier, CLOTHING_POCKETS_SPACE_BONUS, ContainerKind, InventoryItem, ItemCategory,
    ItemLocation,
};
use crate::stats::{Modifier, ModifierProvider, StatKey, StatQuery};

/// User-created custom inventory category (unlimited by default; optional user space limit).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomCategory {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub max_space: Option<f64>,
}

/// Summary of one worn armor fragment in `ItemLocation::Worn`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WornArmorFragment {
    pub item_id: u64,
    pub name: String,
    pub tier: ArmorTier,
    pub max_hp: i32,
    pub reduction: i32,
}

/// Snapshot of pooled armor state (`ADR-007` & `GAME_RULES_REFERENCE §5-§6`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmorSnapshot {
    pub worn_slots: u32,
    pub max_slots: i32,
    pub armor_max_hp: i32,
    pub armor_current_hp: i32,
    pub armor_damage_taken: i32,
    pub total_reduction: i32,
    /// Full whole-armor repair cost in silver: `(1 + R_armor) * armor_max_hp`.
    pub full_repair_cost_silver: i32,
    pub worn_fragments: Vec<WornArmorFragment>,
}

/// Used vs. maximum space snapshot for one inventory section.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlotSpaceSnapshot {
    pub used: f64,
    pub max: Option<f64>,
    pub visible: bool,
}

impl SlotSpaceSnapshot {
    pub fn is_over_capacity(&self) -> bool {
        self.max.is_some_and(|limit| self.used > limit + 1e-6)
    }
}

/// Snapshot of a single custom category's current space usage and metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomCategorySpaceSnapshot {
    pub id: u64,
    pub name: String,
    pub space: SlotSpaceSnapshot,
}

/// Full space and worn-slot summary across all inventory sections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventorySpaceSnapshot {
    pub equipped: SlotSpaceSnapshot,
    pub backpack: SlotSpaceSnapshot,
    pub back: SlotSpaceSnapshot,
    pub quiver: SlotSpaceSnapshot,
    pub stash: SlotSpaceSnapshot,
    pub custom: Vec<CustomCategorySpaceSnapshot>,
    pub worn_outfit_id: Option<u64>,
    pub worn_backpack_id: Option<u64>,
    pub worn_quiver_id: Option<u64>,
    pub worn_belt_id: Option<u64>,
    pub pockets_in_quick: bool,
    pub pockets_in_backpack: bool,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Counts worn armor fragments in `ItemLocation::Worn`.
pub fn count_worn_armor_fragments(items: &[InventoryItem]) -> u32 {
    items
        .iter()
        .filter(|i| i.location == ItemLocation::Worn && i.armor_tier.is_some())
        .count() as u32
}

/// Compute the reworked pooled armor snapshot (`ADR-007`).
pub fn compute_armor_snapshot(
    items: &[InventoryItem],
    max_slots: i32,
    armor_damage_taken: i32,
) -> ArmorSnapshot {
    let mut worn_fragments = Vec::new();
    let mut armor_max_hp = 0i32;
    let mut total_reduction = 0i32;

    for item in items {
        if item.location == ItemLocation::Worn
            && let Some(tier) = item.armor_tier
            && let Some(stats) = item.effective_armor_stats()
        {
            armor_max_hp = armor_max_hp.saturating_add(stats.hp_per_fragment);
            total_reduction = total_reduction.saturating_add(stats.reduction_per_fragment);
            worn_fragments.push(WornArmorFragment {
                item_id: item.id,
                name: item.name.clone(),
                tier,
                max_hp: stats.hp_per_fragment,
                reduction: stats.reduction_per_fragment,
            });
        }
    }

    let clamped_damage = armor_damage_taken.clamp(0, armor_max_hp);
    let armor_current_hp = (armor_max_hp - clamped_damage).max(0);
    let full_repair_cost_silver = if armor_max_hp > 0 {
        (1 + total_reduction).saturating_mul(armor_max_hp)
    } else {
        0
    };

    ArmorSnapshot {
        worn_slots: worn_fragments.len() as u32,
        max_slots,
        armor_max_hp,
        armor_current_hp,
        armor_damage_taken: clamped_damage,
        total_reduction,
        full_repair_cost_silver,
        worn_fragments,
    }
}

/// [`ModifierProvider`] that feeds active equipment modifiers, worn armor penalties,
/// worn container space bonuses, and pocketed clothing space bonuses into [`crate::StatCalculator`].
pub struct EquipmentModifierProvider<'a>(pub &'a [InventoryItem]);

impl ModifierProvider for EquipmentModifierProvider<'_> {
    fn collect_modifiers(
        &self,
        stat: &StatKey,
        _query: &mut StatQuery<'_, '_>,
        out: &mut Vec<Modifier>,
    ) {
        let has_worn_armor = count_worn_armor_fragments(self.0) > 0;

        for item in self.0 {
            if !item.location.is_active_gear() {
                continue;
            }

            // 1. Explicit stat modifiers on items in Equipped (Podręczne) or Worn (Na sobie)
            for modifier in &item.modifiers {
                if &modifier.stat == stat {
                    let mut m = modifier.clone();
                    if m.source.trim().is_empty() {
                        m.source = item.name.clone();
                    }
                    out.push(m);
                }
            }

            if item.location != ItemLocation::Worn {
                continue;
            }

            // 2. Flat armor tier penalties per worn fragment (ADR-007, 100% even at 0 armor HP)
            if let Some(s) = item.effective_armor_stats() {
                let source = format!("Zbroja: {}", item.name);
                match stat {
                    StatKey::Defense if s.defense_penalty != 0.0 => {
                        out.push(Modifier::add(source, StatKey::Defense, -s.defense_penalty));
                    }
                    StatKey::MaxAp if s.ap_penalty != 0.0 => {
                        out.push(Modifier::add(source, StatKey::MaxAp, -s.ap_penalty));
                    }
                    StatKey::MaxStamina if s.stamina_penalty != 0.0 => {
                        out.push(Modifier::add(
                            source,
                            StatKey::MaxStamina,
                            -s.stamina_penalty,
                        ));
                    }
                    StatKey::Movement if s.movement_penalty != 0.0 => {
                        out.push(Modifier::add(
                            source,
                            StatKey::Movement,
                            -s.movement_penalty,
                        ));
                    }
                    _ => {}
                }
            }

            // 3. Active worn containers (Backpack, Quiver, Belt)
            if let Some(container) = item.container {
                let target_stat = match container.kind {
                    ContainerKind::Backpack => StatKey::BackpackSpace,
                    ContainerKind::Quiver => StatKey::QuiverSpace,
                    ContainerKind::Belt => StatKey::QuickSpace,
                };
                if stat == &target_stat && container.bonus_space != 0.0 {
                    out.push(Modifier::add(
                        item.name.clone(),
                        target_stat,
                        container.bonus_space,
                    ));
                }
            }

            // 4. Pocketed clothing (+5 QuickSpace when unarmored, fallback +5 BackpackSpace when armored)
            if item.category == ItemCategory::Clothing && item.has_pockets {
                if !has_worn_armor && stat == &StatKey::QuickSpace {
                    out.push(Modifier::add(
                        format!("{} (kieszenie)", item.name),
                        StatKey::QuickSpace,
                        CLOTHING_POCKETS_SPACE_BONUS,
                    ));
                } else if has_worn_armor && stat == &StatKey::BackpackSpace {
                    out.push(Modifier::add(
                        format!("{} (kieszenie w zbroi)", item.name),
                        StatKey::BackpackSpace,
                        CLOTHING_POCKETS_SPACE_BONUS,
                    ));
                }
            }
        }
    }
}

/// Compute used vs. max space across all default & custom inventory categories.
#[allow(clippy::too_many_arguments)]
pub fn compute_inventory_spaces(
    items: &[InventoryItem],
    custom_categories: &[CustomCategory],
    wallet: Wallet,
    coin_weights: CoinWeights,
    max_quick: f64,
    max_backpack: f64,
    max_back: f64,
    max_quiver: f64,
    stash_max_space: Option<f64>,
) -> InventorySpaceSnapshot {
    let mut used_equipped = 0.0;
    let mut used_backpack = wallet.weight(coin_weights);
    let mut used_back = 0.0;
    let mut used_quiver = 0.0;
    let mut used_stash = 0.0;
    let mut quiver_has_items = false;

    let mut worn_outfit_id = None;
    let mut worn_backpack_id = None;
    let mut worn_quiver_id = None;
    let mut worn_belt_id = None;
    let mut worn_outfit_has_pockets = false;
    let has_worn_armor = count_worn_armor_fragments(items) > 0;

    let mut custom_used: Vec<(u64, f64)> = custom_categories.iter().map(|c| (c.id, 0.0)).collect();

    for item in items {
        let space = item.total_space();
        match item.location {
            ItemLocation::Equipped => used_equipped += space,
            ItemLocation::Backpack => used_backpack += space,
            ItemLocation::Back => used_back += space,
            ItemLocation::Quiver => {
                used_quiver += space;
                quiver_has_items = true;
            }
            ItemLocation::Stash => used_stash += space,
            ItemLocation::Wagon => {}
            ItemLocation::Worn => {
                if item.category == ItemCategory::Clothing && worn_outfit_id.is_none() {
                    worn_outfit_id = Some(item.id);
                    worn_outfit_has_pockets = item.has_pockets;
                }
                if let Some(c) = item.container {
                    match c.kind {
                        ContainerKind::Backpack => worn_backpack_id = Some(item.id),
                        ContainerKind::Quiver => worn_quiver_id = Some(item.id),
                        ContainerKind::Belt => worn_belt_id = Some(item.id),
                    }
                }
            }
            ItemLocation::Custom { id } => {
                if let Some((_, sum)) = custom_used.iter_mut().find(|(cid, _)| *cid == id) {
                    *sum += space;
                }
            }
        }
    }

    let custom = custom_categories
        .iter()
        .map(|cat| {
            let used = custom_used
                .iter()
                .find(|(cid, _)| *cid == cat.id)
                .map_or(0.0, |(_, u)| *u);
            CustomCategorySpaceSnapshot {
                id: cat.id,
                name: cat.name.clone(),
                space: SlotSpaceSnapshot {
                    used: round2(used),
                    max: cat.max_space.map(round2),
                    visible: true,
                },
            }
        })
        .collect();

    InventorySpaceSnapshot {
        equipped: SlotSpaceSnapshot {
            used: round2(used_equipped),
            max: Some(round2(max_quick.max(0.0))),
            visible: true,
        },
        backpack: SlotSpaceSnapshot {
            used: round2(used_backpack),
            max: Some(round2(max_backpack.max(0.0))),
            visible: true,
        },
        back: SlotSpaceSnapshot {
            used: round2(used_back),
            max: Some(round2(max_back.max(0.0))),
            visible: true,
        },
        quiver: SlotSpaceSnapshot {
            used: round2(used_quiver),
            max: Some(round2(max_quiver.max(0.0))),
            visible: max_quiver > 0.0 || quiver_has_items,
        },
        stash: SlotSpaceSnapshot {
            used: round2(used_stash),
            max: stash_max_space.map(round2),
            visible: true,
        },
        custom,
        worn_outfit_id,
        worn_backpack_id,
        worn_quiver_id,
        worn_belt_id,
        pockets_in_quick: worn_outfit_has_pockets && !has_worn_armor,
        pockets_in_backpack: worn_outfit_has_pockets && has_worn_armor,
    }
}
