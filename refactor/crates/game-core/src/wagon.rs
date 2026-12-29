use serde::{Deserialize, Serialize};

use crate::engine::{GameError, validate_optional_space};
use crate::inventory::SlotSpaceSnapshot;
use crate::items::{InventoryItem, ItemDraft, ItemLocation};

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Commands executed atomically against the shared party [`WagonState`] on the server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum WagonCommand {
    SetSpaceLimit {
        max_space: Option<f64>,
    },
    AddCustomItem {
        draft: ItemDraft,
    },
    UpdateItem {
        id: u64,
        draft: ItemDraft,
    },
    RemoveItem {
        id: u64,
    },
    SplitItem {
        id: u64,
        split_amount: u32,
    },
    MergeItems {
        target_id: u64,
        source_id: u64,
    },
    MergeAllDuplicates,
    SwapItems {
        first_id: u64,
        second_id: u64,
    },
    MoveItemRelative {
        id: u64,
        anchor_id: u64,
        after: bool,
    },
    UseItem {
        id: u64,
    },
    ModifyItemQuantity {
        id: u64,
        delta: i32,
    },
}

/// Server-authoritative shared party Wagon (`Wóz`) supporting the same item operations
/// and optional space limit as personal inventory sections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WagonState {
    #[serde(default)]
    pub items: Vec<InventoryItem>,
    #[serde(default)]
    pub max_space: Option<f64>,
    #[serde(default = "default_next_id")]
    pub next_item_id: u64,
    #[serde(default = "default_rev")]
    pub rev: u64,
}

fn default_next_id() -> u64 {
    1
}

fn default_rev() -> u64 {
    1
}

impl Default for WagonState {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            max_space: None,
            next_item_id: 1,
            rev: 1,
        }
    }
}

impl WagonState {
    fn alloc_item_id(&mut self) -> u64 {
        let id = self.next_item_id.max(1);
        self.next_item_id = id.saturating_add(1);
        id
    }

    /// Compute used vs. optional maximum space across all items currently in the Wagon.
    pub fn space_snapshot(&self) -> SlotSpaceSnapshot {
        let used: f64 = self.items.iter().map(InventoryItem::total_space).sum();
        SlotSpaceSnapshot {
            used: round2(used),
            max: self.max_space,
            visible: true,
        }
    }

    /// True if at least one pair of items in the Wagon can be merged.
    pub fn has_mergeable_duplicates(&self) -> bool {
        for i in 0..self.items.len() {
            for j in (i + 1)..self.items.len() {
                if self.items[i].is_merge_compatible_with(&self.items[j]) {
                    return true;
                }
            }
        }
        false
    }

    /// Return the first compatible merge peer ID for `id` inside the Wagon.
    pub fn first_merge_target(&self, id: u64) -> Option<u64> {
        let item = self.items.iter().find(|i| i.id == id)?;
        self.items
            .iter()
            .find(|other| other.id != id && item.is_merge_compatible_with(other))
            .map(|other| other.id)
    }

    /// Deposit an item transferred from a player's inventory into the shared Wagon.
    /// Assigns a fresh Wagon item ID, sets `location = ItemLocation::Wagon`,
    /// optionally inserts before/after `anchor_id`, and bumps `rev`.
    pub fn deposit_item(
        &mut self,
        mut item: InventoryItem,
        anchor_id: Option<u64>,
        after: bool,
    ) -> InventoryItem {
        item.id = self.alloc_item_id();
        item.location = ItemLocation::Wagon;
        if let Some(anchor) = anchor_id
            && let Some(pos) = self.items.iter().position(|i| i.id == anchor)
        {
            let idx = if after { pos + 1 } else { pos };
            self.items.insert(idx.min(self.items.len()), item.clone());
        } else {
            self.items.push(item.clone());
        }
        self.rev = self.rev.saturating_add(1);
        item
    }

    /// Atomically remove and return an item from the shared Wagon so a player can receive it.
    pub fn withdraw_item(&mut self, id: u64) -> Result<InventoryItem, GameError> {
        let Some(pos) = self.items.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        let item = self.items.remove(pos);
        self.rev = self.rev.saturating_add(1);
        Ok(item)
    }

    /// Apply an in-place [`WagonCommand`] and bump `rev` on success.
    pub fn apply(&mut self, command: WagonCommand) -> Result<(), GameError> {
        match command {
            WagonCommand::SetSpaceLimit { max_space } => {
                self.max_space = validate_optional_space(max_space)?;
            }
            WagonCommand::AddCustomItem { draft } => {
                self.add_custom_item(draft)?;
            }
            WagonCommand::UpdateItem { id, draft } => {
                self.update_item(id, draft)?;
            }
            WagonCommand::RemoveItem { id } => {
                let Some(pos) = self.items.iter().position(|i| i.id == id) else {
                    return Err(GameError::ItemNotFound { id });
                };
                self.items.remove(pos);
            }
            WagonCommand::SplitItem { id, split_amount } => {
                self.split_item(id, split_amount)?;
            }
            WagonCommand::MergeItems {
                target_id,
                source_id,
            } => {
                self.merge_items(target_id, source_id)?;
            }
            WagonCommand::MergeAllDuplicates => {
                self.merge_all_duplicates();
            }
            WagonCommand::SwapItems {
                first_id,
                second_id,
            } => {
                let Some(idx1) = self.items.iter().position(|i| i.id == first_id) else {
                    return Err(GameError::ItemNotFound { id: first_id });
                };
                let Some(idx2) = self.items.iter().position(|i| i.id == second_id) else {
                    return Err(GameError::ItemNotFound { id: second_id });
                };
                if idx1 != idx2 {
                    self.items.swap(idx1, idx2);
                }
            }
            WagonCommand::MoveItemRelative {
                id,
                anchor_id,
                after,
            } => {
                self.move_item_relative(id, anchor_id, after)?;
            }
            WagonCommand::UseItem { id } => {
                self.use_item(id)?;
            }
            WagonCommand::ModifyItemQuantity { id, delta } => {
                self.modify_item_quantity(id, delta)?;
            }
        }
        self.rev = self.rev.saturating_add(1);
        Ok(())
    }

    fn add_custom_item(&mut self, draft: ItemDraft) -> Result<(), GameError> {
        let id = self.alloc_item_id();
        let item = InventoryItem::from_draft(id, ItemLocation::Wagon, draft)?;
        self.items.push(item);
        Ok(())
    }

    fn update_item(&mut self, id: u64, draft: ItemDraft) -> Result<(), GameError> {
        let Some(pos) = self.items.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        self.items[pos].apply_draft(draft, false)?;
        self.items[pos].location = ItemLocation::Wagon;
        Ok(())
    }

    fn split_item(&mut self, id: u64, split_amount: u32) -> Result<(), GameError> {
        let Some(pos) = self.items.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        let available = self.items[pos].splittable_amount();
        if split_amount == 0 || split_amount >= available {
            return Err(GameError::CannotSplit {
                id,
                amount: split_amount,
                available,
            });
        }
        let new_id = self.alloc_item_id();
        let mut new_item = self.items[pos].split_off(new_id, split_amount);
        new_item.location = ItemLocation::Wagon;
        self.items.insert(pos + 1, new_item);
        Ok(())
    }

    fn merge_items(&mut self, target_id: u64, source_id: u64) -> Result<(), GameError> {
        if target_id == source_id {
            return Err(GameError::CannotMerge {
                target_id,
                source_id,
            });
        }
        let Some(target_pos) = self.items.iter().position(|i| i.id == target_id) else {
            return Err(GameError::ItemNotFound { id: target_id });
        };
        let Some(source_pos) = self.items.iter().position(|i| i.id == source_id) else {
            return Err(GameError::ItemNotFound { id: source_id });
        };
        if !self.items[target_pos].is_merge_compatible_with(&self.items[source_pos]) {
            return Err(GameError::CannotMerge {
                target_id,
                source_id,
            });
        }

        let source = self.items.remove(source_pos);
        let adjusted_target = if source_pos < target_pos {
            target_pos - 1
        } else {
            target_pos
        };
        self.items[adjusted_target].absorb_merge(source);
        Ok(())
    }

    fn merge_all_duplicates(&mut self) {
        let mut i = 0;
        while i < self.items.len() {
            let mut j = i + 1;
            while j < self.items.len() {
                if self.items[i].is_merge_compatible_with(&self.items[j]) {
                    let src = self.items.remove(j);
                    self.items[i].absorb_merge(src);
                } else {
                    j += 1;
                }
            }
            i += 1;
        }
    }

    fn move_item_relative(&mut self, id: u64, anchor_id: u64, after: bool) -> Result<(), GameError> {
        let Some(src_pos) = self.items.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        if !self.items.iter().any(|i| i.id == anchor_id) {
            return Err(GameError::ItemNotFound { id: anchor_id });
        }
        if id == anchor_id {
            return Ok(());
        }
        let item = self.items.remove(src_pos);
        let new_anchor = self
            .items
            .iter()
            .position(|i| i.id == anchor_id)
            .unwrap_or(self.items.len());
        let insert_idx = if after {
            (new_anchor + 1).min(self.items.len())
        } else {
            new_anchor
        };
        self.items.insert(insert_idx, item);
        Ok(())
    }

    fn use_item(&mut self, id: u64) -> Result<(), GameError> {
        let Some(pos) = self.items.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        let Some(spec) = self.items[pos].consumable else {
            return Err(GameError::ItemNotConsumable { id });
        };
        let max_uses = spec.max_uses.max(1);
        let item = &mut self.items[pos];
        if item.current_uses > 1 {
            item.current_uses -= 1;
        } else if item.quantity > 1 {
            item.quantity -= 1;
            item.current_uses = max_uses;
        } else {
            self.items.remove(pos);
        }
        Ok(())
    }

    fn modify_item_quantity(&mut self, id: u64, delta: i32) -> Result<(), GameError> {
        let Some(pos) = self.items.iter().position(|i| i.id == id) else {
            return Err(GameError::ItemNotFound { id });
        };
        if self.items[pos].is_repair_kit() || delta == 0 {
            return Ok(());
        }
        let next = i64::from(self.items[pos].quantity) + i64::from(delta);
        if next <= 0 {
            self.items.remove(pos);
        } else {
            self.items[pos].quantity = next.min(i64::from(u32::MAX)) as u32;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ItemCategory;

    fn sample_draft(name: &str, qty: u32, space: f64) -> ItemDraft {
        ItemDraft {
            name: name.to_string(),
            category: ItemCategory::Supply,
            description: String::new(),
            space_taken: space,
            quantity: qty,
            modifiers: Vec::new(),
            actions: Vec::new(),
            armor_tier: None,
            armor_override: None,
            has_pockets: false,
            container: None,
            consumable: None,
            repair_kit_silver: None,
            magic_capacity: None,
        }
    }

    #[test]
    fn wagon_supports_size_limit_split_merge_reorder_and_transfers() {
        let mut wagon = WagonState::default();
        assert_eq!(wagon.space_snapshot().max, None);

        wagon
            .apply(WagonCommand::SetSpaceLimit {
                max_space: Some(120.0),
            })
            .unwrap();
        assert_eq!(wagon.space_snapshot().max, Some(120.0));

        wagon
            .apply(WagonCommand::AddCustomItem {
                draft: sample_draft("Lina konopna", 5, 2.0),
            })
            .unwrap();
        assert_eq!(wagon.items.len(), 1);
        assert_eq!(wagon.space_snapshot().used, 10.0);

        let first_id = wagon.items[0].id;
        wagon
            .apply(WagonCommand::SplitItem {
                id: first_id,
                split_amount: 2,
            })
            .unwrap();
        assert_eq!(wagon.items.len(), 2);
        assert_eq!(wagon.items[0].quantity, 3);
        assert_eq!(wagon.items[1].quantity, 2);
        assert!(wagon.has_mergeable_duplicates());

        let second_id = wagon.items[1].id;
        wagon
            .apply(WagonCommand::MoveItemRelative {
                id: second_id,
                anchor_id: first_id,
                after: false,
            })
            .unwrap();
        assert_eq!(wagon.items[0].id, second_id);

        wagon.apply(WagonCommand::MergeAllDuplicates).unwrap();
        assert_eq!(wagon.items.len(), 1);
        assert_eq!(wagon.items[0].quantity, 5);

        let withdrawn = wagon.withdraw_item(wagon.items[0].id).unwrap();
        assert_eq!(withdrawn.quantity, 5);
        assert!(wagon.items.is_empty());

        // Second withdraw of same ID fails cleanly (no cloning!)
        assert!(matches!(
            wagon.withdraw_item(withdrawn.id),
            Err(GameError::ItemNotFound { .. })
        ));

        let deposited = wagon.deposit_item(withdrawn, None, false);
        assert_eq!(deposited.location, ItemLocation::Wagon);
        assert_eq!(wagon.items.len(), 1);
    }
}
