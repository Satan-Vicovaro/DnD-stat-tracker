import copy
import json
import logging
import os
import sys
import threading
import urllib.request
from pathlib import Path

from models import Character, ItemLocation, get_armor_config
from serializer import build_item, serialize, deserialize

logger = logging.getLogger(__name__)


def get_data_path(relative_path: str) -> str:
    """Return the path for mutable data (saves), which lives next to the executable."""
    if getattr(sys, "frozen", False):
        base_path = os.path.dirname(sys.executable)
    else:
        base_path = os.path.abspath(".")
    return os.path.join(base_path, relative_path)


def get_resource_path(relative_path: str) -> str:
    """Return the path for external static resources (config), which lives next to the executable."""
    return get_data_path(relative_path)


_AUTOSAVE_PATH = get_data_path("data/quick_save.json")
_SAVES_DIR = get_data_path("data/saves")


class GameEngine:
    """Core game engine — state, rules, and persistence orchestration."""

    def __init__(self):
        self._history: list[Character] = []  # undo stack
        self._future: list[Character] = []  # redo stack
        self._max_history: int = 20

        # Load and cache shop data once at startup so every subsequent call
        # to get_shop_data() is a simple dict return with no disk I/O.
        self._shop_data: dict = self._load_shop_data()

        if os.path.exists(_AUTOSAVE_PATH):
            try:
                with open(_AUTOSAVE_PATH, "r", encoding="utf-8") as f:
                    data = json.load(f)
                self.hero = deserialize(data)
                logger.info(f"Loaded autosave: {self.hero.name} level {self.hero.level}")
            except Exception as e:
                logger.error(f"Failed to load autosave ({e}) — starting fresh")
                self.hero = self._create_starting_character()
        else:
            self.hero = self._create_starting_character()
            logger.info("No autosave found — starting fresh")

        # One-time migration: back-fill consumable_effects for items that were
        # saved before this field existed. Safe to call repeatedly — it is a
        # no-op for items that already have the field populated.
        self._patch_item_consumables()

    # ------------------------------------------------------------------
    # Character factory
    # ------------------------------------------------------------------

    def _create_starting_character(self) -> Character:
        hero = Character(name="Kajzer", level=1)
        hero.stats.base_str = 0
        hero.stats.base_dex = 0
        hero.stats.base_wis = 0
        hero.stats.base_cha = 0
        return hero

    def _patch_item_consumables(self):
        """Back-fill consumable_effects from shop data for items that predate the field.

        This used to run on every view-model render (causing disk I/O each time).
        Now it runs once after any hero load, which is all that was ever needed.
        """
        shop_items_map = {}
        for items in self._shop_data.values():
            for si in items:
                if si.get("name"):
                    shop_items_map[si["name"]] = si

        for item in self.hero.inventory:
            if not item.consumable_effects:
                shop_item = shop_items_map.get(item.name)
                if shop_item and shop_item.get("consumable_effects"):
                    item.consumable_effects = shop_item["consumable_effects"]
                    item.max_uses = shop_item.get("max_uses", 1)
                    if item.current_uses <= 1 and item.max_uses > 1:
                        item.current_uses = item.max_uses
                    else:
                        item.current_uses = max(1, item.current_uses)

    # ------------------------------------------------------------------
    # History / Undo / Redo
    # ------------------------------------------------------------------

    def _snapshot(self):
        """Deep-copy current hero onto the undo stack; clear redo branch."""
        self._history.append(copy.deepcopy(self.hero))
        if len(self._history) > self._max_history:
            self._history.pop(0)
        self._future.clear()

    def undo(self) -> bool:
        if not self._history:
            logger.warning("Undo requested but history is empty.")
            return False
        self._future.append(copy.deepcopy(self.hero))
        self.hero = self._history.pop()
        logger.info(f"Undo. History: {len(self._history)}, Future: {len(self._future)}")
        return True

    def redo(self) -> bool:
        if not self._future:
            logger.warning("Redo requested but future is empty.")
            return False
        self._history.append(copy.deepcopy(self.hero))
        self.hero = self._future.pop()
        logger.info(f"Redo. History: {len(self._history)}, Future: {len(self._future)}")
        return True

    def can_undo(self) -> bool:
        return len(self._history) > 0

    def can_redo(self) -> bool:
        return len(self._future) > 0

    # ------------------------------------------------------------------
    # Persistence
    # ------------------------------------------------------------------

    def save(self):
        """Auto-save current hero to data/autosave.json and sync to server."""
        os.makedirs(os.path.dirname(_AUTOSAVE_PATH), exist_ok=True)
        try:
            payload = serialize(self.hero)
            with open(_AUTOSAVE_PATH, "w", encoding="utf-8") as f:
                json.dump(payload, f, ensure_ascii=False, indent=2)
            logger.debug("Auto-saved.")
            
            # Sync to GM server using the dedicated sync service
            if hasattr(self, "sync_service") and self.sync_service is not None:
                sync_payload = payload.copy()
                try:
                    sync_payload["_view_model"] = self.get_character_view_model()
                except Exception as e:
                    logger.error(f"Failed to generate view model for sync: {e}")
                self.sync_service.queue_sync(sync_payload)

        except OSError as e:
            logger.error(f"Auto-save failed: {e}")

    def create_named_save(self) -> str:
        """Write a timestamped manual save to data/saves/. Returns filename."""
        from datetime import datetime

        os.makedirs(_SAVES_DIR, exist_ok=True)
        filename = datetime.now().strftime("%Y-%m-%dT%H-%M-%S") + ".json"
        path = os.path.join(_SAVES_DIR, filename)
        try:
            with open(path, "w", encoding="utf-8") as f:
                json.dump(serialize(self.hero), f, ensure_ascii=False, indent=2)
            logger.info(f"Named save created: {filename}")
            return filename
        except OSError as e:
            logger.error(f"Named save failed: {e}")
            return ""

    def list_named_saves(self) -> list:
        """Return metadata for all manual saves, newest first."""
        if not os.path.exists(_SAVES_DIR):
            return []
        result = []
        for filename in sorted(os.listdir(_SAVES_DIR), reverse=True):
            if not filename.endswith(".json"):
                continue
            path = os.path.join(_SAVES_DIR, filename)
            try:
                with open(path, "r", encoding="utf-8") as f:
                    data = json.load(f)
                result.append(
                    {
                        "filename": filename,
                        "timestamp": data.get("timestamp", filename),
                        "hero_name": data.get("name", "?"),
                        "level": data.get("level", 0),
                    }
                )
            except Exception as e:
                logger.warning(f"Skipping unreadable save {filename}: {e}")
        return result

    def load_named_save(self, filename: str) -> bool:
        """Load a specific manual save. Clears undo/redo history on success."""
        # Guard against path traversal — reject anything that isn't a plain
        # filename with no directory component. Using pathlib is safer than
        # string-contains checks, which can be bypassed with URL-encoding or
        # Unicode look-alike characters.
        if Path(filename).name != filename:
            logger.warning(f"Rejected suspicious filename: {filename!r}")
            return False
        path = os.path.join(_SAVES_DIR, filename)
        if not os.path.exists(path):
            return False
        try:
            with open(path, "r", encoding="utf-8") as f:
                data = json.load(f)
            self.hero = deserialize(data)
            self._history.clear()
            self._future.clear()
            self._patch_item_consumables()
            logger.info(f"Loaded named save: {filename}")
            return True
        except Exception as e:
            logger.error(f"Failed to load named save {filename}: {e}")
            return False

    # ------------------------------------------------------------------
    # View model
    # ------------------------------------------------------------------

    def get_view_model_for_data(self, raw_state: dict) -> dict:
        """Creates a view model from raw state without mutating the main engine."""
        import copy
        temp_engine = copy.copy(self)
        temp_engine.hero = deserialize(raw_state)
        temp_engine._patch_item_consumables()
        return temp_engine.get_character_view_model()

    def _get_active_armor_fragments(self):
        """Return list of (item, armor_type, type_effects_dict) for Armor items in CLOTHES slot,
        ordered by priority: best armor first (Stalowa > Płytowa > Półpłytowa > Skórzana > rest).
        """
        from models import get_item_armor_type, get_armor_config

        armor_cfg = get_armor_config()
        types_cfg = armor_cfg.get("types", {})
        priority = ["Stalowa", "Płytowa", "Półpłytowa", "Skórzana"]

        fragments = []
        for item in self.hero.inventory:
            if item.item_type != "Armor":
                continue
            loc = item.location
            loc_val = loc.value if hasattr(loc, "value") else loc
            if loc_val != "CLOTHES":
                continue
            armor_type = get_item_armor_type(item)
            effects = types_cfg.get(armor_type, {}).get("effects", {})
            fragments.append((item, armor_type, effects))

        def sort_key(pair):
            _, armor_type, _ = pair
            try:
                return priority.index(armor_type)
            except ValueError:
                return len(priority)

        fragments.sort(key=sort_key)
        return fragments

    def get_character_view_model(self) -> dict:
        """Returns the character data formatted for the frontend."""
        from dataclasses import asdict

        armor_cfg = get_armor_config()
        default_max_space = float(armor_cfg.get("max_space", 24))
        max_armor_space = float(self.hero.stat_manager.get_stat_breakdown("max_armor_space", base_value=default_max_space)["total"])

        # Single-pass armor fragment computation
        fragments = self._get_active_armor_fragments()
        armor_max_hp = 0
        armor_current_hp = 0
        broken_fragments = 0
        damaged_space = 0
        intact_space = 0
        armor_types_view = []

        for item, armor_type, effects in fragments:
            cfg_hp = effects.get("hp_per_fragment", 5.0)
            frag_max_hp = float(item.properties.get("max_hp", cfg_hp)) if hasattr(item, "properties") and isinstance(item.properties, dict) and "max_hp" in item.properties else cfg_hp
            frag_current_hp = max(0.0, frag_max_hp - item.damage_taken)
            is_broken = frag_current_hp <= 0 and frag_max_hp > 0
            item_space = float(item.space_taken or 0) * item.quantity

            armor_max_hp += frag_max_hp
            armor_current_hp += frag_current_hp
            if is_broken:
                broken_fragments += 1
                damaged_space += item_space
            else:
                intact_space += item_space

            armor_types_view.append({
                "item_id": item.item_id,
                "name": item.name,
                "subtype": "Armor",
                "armor_type": armor_type,
                "space_taken": item_space,
                "max_hp": int(frag_max_hp),
                "current_hp": int(frag_current_hp),
                "damage_taken": item.damage_taken,
                "is_broken": is_broken,
            })

        # Compute total used armor space
        total_armor_space_used = sum(float(item.space_taken or 0) * item.quantity for item, _, _ in fragments)

        base_max_hp = self.hero.max_hp
        current_armor_hp = int(armor_current_hp)
        current_base_hp = max(0, base_max_hp - self.hero.damage_taken_magical)
        current_mitigation = self.get_current_mitigation()

        health_split = {
            "armor_max_hp": int(armor_max_hp),
            "armor_current_hp": current_armor_hp,
            "base_max_hp": base_max_hp,
            "base_current_hp": current_base_hp,
            "total_max_hp": base_max_hp + int(armor_max_hp),
            "total_current_hp": current_base_hp + current_armor_hp,
            "current_mitigation": current_mitigation,
            "broken_fragments": broken_fragments,
        }

        view_model = {
            "name": self.hero.name,
            "level": self.hero.level,
            "notes": self.hero.notes,
            "unspent_stat_points": self.hero.unspent_stat_points,
            "hp": self.hero.current_hp,
            "health_split": health_split,
            "max_hp": self.hero.stat_manager.get_stat_breakdown("max_hp"),
            "defense": self.hero.stat_manager.get_stat_breakdown("defense"),
            "ap": self.hero.stat_manager.get_stat_breakdown("ap"),
            "current_action_points": self.hero.current_action_points,
            "stamina": self.hero.stat_manager.get_stat_breakdown("stamina"),
            "movement": self.hero.stat_manager.get_stat_breakdown("movement"),
            "stats": {
                "str": self.hero.stat_manager.get_stat_breakdown(
                    "str", base_value=self.hero.stats.str
                ),
                "dex": self.hero.stat_manager.get_stat_breakdown(
                    "dex", base_value=self.hero.stats.dex
                ),
                "wis": self.hero.stat_manager.get_stat_breakdown(
                    "wis", base_value=self.hero.stats.wis
                ),
                "cha": self.hero.stat_manager.get_stat_breakdown(
                    "cha", base_value=self.hero.stats.cha
                ),
            },
            "armor": {
                "max_space": max_armor_space,
                "total_used_space": int(total_armor_space_used),
                "remaining_space": int(max_armor_space - total_armor_space_used),
                "damaged_space": int(damaged_space),
                "intact_space": int(intact_space),
                "types": armor_types_view,
            },
            "economy": {
                "gold": self.hero.gold,
                "silver": self.hero.silver,
                "copper": self.hero.copper,
            },
            "inventory_space": self.hero.inventory_space,
            "inventory": [],
            "magia": {
                "max_mana": getattr(self.hero, "max_mana", 0),
                "max_mana_breakdown": self.hero.stat_manager.get_stat_breakdown("max_mana"),
                "mana_per_turn": getattr(self.hero, "mana_per_turn", 0),
                "mana_per_turn_breakdown": self.hero.stat_manager.get_stat_breakdown(
                    "mana_per_turn"
                ),
                "current_mana": getattr(self.hero, "current_mana", 0),
                "mana_spent_this_turn": getattr(self.hero, "mana_spent_this_turn", 0),
                "mana_buffs": getattr(self.hero, "mana_buffs", {}),
            },
        }

        active_containers = view_model["inventory_space"].get("active_containers", {})
        from models import get_game_rules

        clothes_ids = get_game_rules().get("inventory", {}).get("clothes_identifiers", ["ubrani"])

        for item in self.hero.inventory:
            item_dict = asdict(item)
            # active_containers is now keyed by item_id (stable UUID), not id()
            item_dict["is_active_container"] = item.item_id in active_containers
            item_dict["is_clothes"] = any(cid.lower() in item.name.lower() for cid in clothes_ids)
            if item.item_id in active_containers:
                item_dict["granted_space"] = active_containers[item.item_id]
            view_model["inventory"].append(item_dict)

        view_model["can_undo"] = self.can_undo()
        view_model["can_redo"] = self.can_redo()
        view_model["status_effects"] = [
            {
                "status_id": se.status_id,
                "title": se.title,
                "description": se.description,
                "active": se.active,
                "modifiers": [
                    {
                        "source": m.source,
                        "stat_name": m.stat_name,
                        "value": m.value,
                        "mod_type": m.mod_type,
                    }
                    for m in se.modifiers
                ],
            }
            for se in self.hero.status_effects
        ]

        return view_model

    # ------------------------------------------------------------------
    # Mutations
    # ------------------------------------------------------------------

    def set_mana_config(self, max_val: int, current_val: int = None) -> bool:
        self._snapshot()
        # max_val is ignored as max_mana is dynamically calculated
        if current_val is not None:
            self.hero.current_mana = min(current_val, self.hero.max_mana)
        return True

    def end_day(self) -> bool:
        """Restores current mana to max_mana"""
        self._snapshot()
        self.hero.current_mana = self.hero.max_mana
        # Optionally clear buffs on day end? Yes, makes sense.
        for k in self.hero.mana_buffs:
            self.hero.mana_buffs[k] = 0
        return True

    def heal_remaining_mana(self) -> bool:
        """Spends all current_mana and heals based on config"""
        char = self.hero
        if char.current_mana > 0:
            self._snapshot()
            mana_to_spend = char.current_mana
            char.current_mana = 0

            from models import get_game_rules

            rules = get_game_rules()
            heal_per_point = rules.get("magia", {}).get("healing_per_mana_day", 1)
            total_heal = heal_per_point * mana_to_spend

            # Heal physical then magical
            while total_heal > 0 and (
                char.damage_taken_physical > 0 or char.damage_taken_magical > 0
            ):
                if char.damage_taken_physical > 0:
                    char.damage_taken_physical -= 1
                elif char.damage_taken_magical > 0:
                    char.damage_taken_magical -= 1
                total_heal -= 1
            return True
        return False

    def activate_mana_effects(self, planned_buffs: dict) -> bool:
        """Spends mana and applies the planned buffs."""
        char = self.hero
        total_cost = sum(val for val in planned_buffs.values() if val > 0)
        mana_per_turn = char.mana_per_turn
        mana_available_this_turn = min(char.current_mana, mana_per_turn - char.mana_spent_this_turn)

        if (
            total_cost > 0
            and char.current_mana >= total_cost
            and mana_available_this_turn >= total_cost
        ):
            self._snapshot()
            char.current_mana -= total_cost
            char.mana_spent_this_turn += total_cost
            for stat, val in planned_buffs.items():
                if val > 0:
                    if stat == "Leczenie":
                        from models import get_game_rules

                        rules = get_game_rules()
                        heal_per_point = rules.get("magia", {}).get("healing_per_mana_day", 1)
                        total_heal = heal_per_point * val
                        while total_heal > 0 and (
                            char.damage_taken_physical > 0 or char.damage_taken_magical > 0
                        ):
                            if char.damage_taken_physical > 0:
                                char.damage_taken_physical -= 1
                            elif char.damage_taken_magical > 0:
                                char.damage_taken_magical -= 1
                            total_heal -= 1
                    elif stat in char.mana_buffs:
                        char.mana_buffs[stat] += val
            return True
        return False

    def cancel_mana_effects(self) -> bool:
        """Drops active buffs without refunding mana."""
        self._snapshot()
        for k in self.hero.mana_buffs:
            self.hero.mana_buffs[k] = 0
        return True

    def add_item_to_inventory(self, item_dict: dict, payment: dict, quantity: int = 1) -> bool:
        """Validate payment, deduct it (with auto currency breakdown), and add the item to inventory."""
        gold_cost = int(payment.get("gold", 0))
        silver_cost = int(payment.get("silver", 0))
        copper_cost = int(payment.get("copper", 0))

        total_hero_copper = (self.hero.gold * 10000) + (self.hero.silver * 100) + self.hero.copper
        total_cost_copper = (gold_cost * 10000) + (silver_cost * 100) + copper_cost

        if total_cost_copper > 0 and total_hero_copper < total_cost_copper:
            logger.warning(f"Insufficient total funds for payment: hero has {total_hero_copper} copper, needs {total_cost_copper} copper.")
            return False

        self._snapshot()
        if total_cost_copper > 0:
            remaining_copper = total_hero_copper - total_cost_copper
            self.hero.gold = remaining_copper // 10000
            remaining_copper %= 10000
            self.hero.silver = remaining_copper // 100
            remaining_copper %= 100
            self.hero.copper = remaining_copper

        # Try to stack with an existing item of the same name
        # Do not stack weapons, armor, or shields
        item_type = item_dict.get("item_type", "Misc")
        item_name = item_dict.get("name", "").lower()

        can_stack = True
        if item_type in ("Weapon", "Armor") or "tarcza" in item_name:
            can_stack = False

        if can_stack:
            for item in self.hero.inventory:
                if item.name == item_dict.get("name"):
                    item.quantity += quantity
                    logger.info(f"Stacked {quantity} of {item.name} to existing stack.")
                    return True

        if not can_stack and quantity > 1:
            for _ in range(quantity):
                single_item = build_item(item_dict)
                single_item.quantity = 1
                self.hero.inventory.append(single_item)
            logger.info(f"Added {quantity} separate unstacked {item_dict.get('name')} items.")
        else:
            item = build_item(item_dict)
            item.quantity = quantity
            self.hero.inventory.append(item)
            logger.info(f"Added item {item.name} (x{quantity}) to inventory at {item.location}.")
        return True

    def add_item_to_inventory_raw(self, item_dict: dict) -> bool:
        """Add an item directly without checking payment, used for taking from Wagon."""
        self._snapshot()
        item_type = item_dict.get("item_type", "Misc")
        item_name = item_dict.get("name", "").lower()

        can_stack = True
        if item_type in ("Weapon", "Armor") or "tarcza" in item_name:
            can_stack = False

        quantity = item_dict.get("quantity", 1)
        if can_stack:
            for item in self.hero.inventory:
                if item.name == item_dict.get("name"):
                    item.quantity += quantity
                    logger.info(f"Stacked {quantity} of {item.name} from Wagon to existing stack.")
                    return True

        if not can_stack and quantity > 1:
            for _ in range(quantity):
                single_item = build_item(item_dict)
                single_item.location = ItemLocation.STASH
                single_item.is_equipped = False
                single_item.quantity = 1
                self.hero.inventory.append(single_item)
        else:
            item = build_item(item_dict)
            item.location = ItemLocation.STASH
            item.is_equipped = False
            item.quantity = quantity
            self.hero.inventory.append(item)
        logger.info(f"Added item {item.name} from Wagon to inventory.")
        return True

    def edit_inventory_item(self, index: int, item_dict: dict) -> tuple[bool, str]:
        if index < 0 or index >= len(self.hero.inventory):
            return False, "Nieprawidłowy indeks przedmiotu."

        old_item = self.hero.inventory[index]
        old_loc = old_item.location
        new_loc = item_dict.get("location")

        # Check if the item is being moved to a different location
        if new_loc:
            old_loc_str = old_loc.value if hasattr(old_loc, "value") else old_loc
            if new_loc != old_loc_str:
                from models import get_game_rules

                costs = get_game_rules().get("inventory", {}).get("action_costs", {})
                ap_cost = costs.get(f"move_from_{old_loc_str}", 0)

                if ap_cost > 0:
                    self.hero.current_action_points -= ap_cost
                    logger.info(
                        f"Moved item from {old_loc_str} to {new_loc}. Deducted {ap_cost} AP."
                    )

                if new_loc == "CLOTHES":
                    from models import ItemLocation, get_armor_config

                    # Allow multiple armor items in CLOTHES up to max_space
                    # Only restrict if the item being moved is armor
                    item_being_moved = self.hero.inventory[index]
                    if item_being_moved.item_type == "Armor":
                        armor_cfg = get_armor_config()
                        default_max_space = float(armor_cfg.get("max_space", 24))
                        max_space = float(self.hero.stat_manager.get_stat_breakdown("max_armor_space", base_value=default_max_space)["total"])
                        current_clothes_space = sum(
                            float(getattr(inv_item, "space_taken", 0) or 0) * getattr(inv_item, "quantity", 1)
                            for i, inv_item in enumerate(self.hero.inventory)
                            if i != index and inv_item.item_type == "Armor" and (
                                inv_item.location == ItemLocation.CLOTHES
                                or getattr(inv_item.location, "value", inv_item.location) == "CLOTHES"
                            )
                        )
                        raw_needed = item_dict.get("space_taken") if "space_taken" in item_dict else item_being_moved.space_taken
                        space_needed = float(raw_needed or 0) * getattr(item_being_moved, "quantity", 1)
                        if current_clothes_space + space_needed > max_space:
                            free_space = max(0.0, max_space - current_clothes_space)
                            msg = f"Nie można założyć '{item_being_moved.name}': Brak miejsca na pancerz w Ubraniu! (Wymagane: {space_needed:.1f}, Wolne: {free_space:.1f}/{int(max_space)})"
                            logger.warning(msg)
                            return False, msg
                    else:
                        # Non-armor items: keep old single-item CLOTHES restriction
                        for i, inv_item in enumerate(self.hero.inventory):
                            if i != index and (
                                inv_item.location == ItemLocation.CLOTHES
                                or getattr(inv_item.location, "value", inv_item.location) == "CLOTHES"
                            ) and inv_item.item_type != "Armor":
                                inv_item.location = ItemLocation.BACKPACK
                                logger.info(f"Auto-unequipped {inv_item.name} to backpack.")

                # Automatically unequip when moving to a new location
                item_dict["is_equipped"] = False

        self._snapshot()
        old_item = self.hero.inventory.pop(index)
        item = build_item(item_dict, fallback=old_item)
        self.hero.inventory.insert(index, item)
        logger.info(f"Edited item at index {index}.")
        return True, "OK"

    def update_item_card_input(self, index: int, slot_index: int, value: str) -> bool:
        if index < 0 or index >= len(self.hero.inventory):
            return False
        # Do not take a snapshot here to avoid undo-spam while typing
        item = self.hero.inventory[index]
        if not hasattr(item, "card_inputs"):
            item.card_inputs = []
        while len(item.card_inputs) <= slot_index:
            item.card_inputs.append("")
        item.card_inputs[slot_index] = value
        return True

    def toggle_equip_inventory_item(self, index: int) -> tuple[bool, str]:
        if index < 0 or index >= len(self.hero.inventory):
            return False, "Nieprawidłowy indeks przedmiotu."

        item = self.hero.inventory[index]

        provides_space = any(
            mod.stat_name in ("backpack_space", "quick_space", "quiver_space", "back_space")
            for mod in item.modifiers
        )
        if not provides_space:
            return False, "Tego przedmiotu nie można założyć w ten sposób."

        if item.is_equipped:
            item.is_equipped = False
            self.save()
            return True, "Zdjęto przedmiot."

        has_backpack = any(mod.stat_name == "backpack_space" for mod in item.modifiers)
        for other in self.hero.inventory:
            if other.is_equipped and other != item:
                other_has_backpack = any(
                    mod.stat_name == "backpack_space" for mod in other.modifiers
                )

                # Only backpacks are mutually exclusive. Other spaces (like quick_space) stack!
                if has_backpack and other_has_backpack:
                    other.is_equipped = False

        item.is_equipped = True
        self.save()
        return True, "Założono przedmiot."

    def remove_inventory_item(self, index: int) -> bool:
        if index < 0 or index >= len(self.hero.inventory):
            return False
        self._snapshot()
        item = self.hero.inventory.pop(index)
        logger.info(f"Removed item {item.name} from inventory.")
        return True

    def use_inventory_item(self, index: int, override_value: int = None, pa_cost: float = None) -> bool:
        if index < 0 or index >= len(self.hero.inventory):
            return False

        item = self.hero.inventory[index]

        if pa_cost is None:
            from models import get_game_rules
            costs = get_game_rules().get("inventory", {}).get("action_costs", {})
            loc_str = item.location.value if hasattr(item.location, "value") else item.location
            ap_cost = costs.get(f"use_from_{loc_str}", 0)
        else:
            ap_cost = float(pa_cost)

        if self.hero.current_action_points < ap_cost:
            logger.warning(
                f"Not enough AP to use item {item.name}. Need {ap_cost}, have {self.hero.current_action_points}"
            )
            return False

        # Take exactly ONE snapshot for this entire action.
        self._snapshot()

        self.hero.current_action_points = max(0.0, self.hero.current_action_points - ap_cost)

        effects = item.consumable_effects or {}

        heal_val = effects.get("heal_health")
        if heal_val:
            heal = min(heal_val, self.hero.damage_taken_magical)
            self.hero.damage_taken_magical -= heal
            logger.info(f"Healed base health by {heal}")

        if effects.get("dynamic_heal") and override_value is not None:
            heal = min(override_value, self.hero.damage_taken_magical)
            self.hero.damage_taken_magical -= heal
            logger.info(f"Healed base health by {heal} (dynamic)")

        repair_val = effects.get("repair_armor")
        if repair_val:
            # Repair armor fragments in reverse priority (worst first)
            remaining_repair = int(repair_val)
            for armor_frag, armor_type, frag_effects in reversed(self._get_active_armor_fragments()):
                if remaining_repair <= 0:
                    break
                healable = min(armor_frag.damage_taken, remaining_repair)
                if healable > 0:
                    armor_frag.damage_taken -= healable
                    remaining_repair -= healable
            logger.info(f"Repaired armor by {repair_val - remaining_repair}")

        item.current_uses -= 1
        if item.current_uses <= 0:
            if getattr(item, "quantity", 1) > 1:
                item.quantity -= 1
                item.current_uses = item.max_uses
                logger.info(
                    f"Item {item.name} stack decremented to {item.quantity}. Uses reset to {item.max_uses}."
                )
            else:
                self.hero.inventory.pop(index)
                logger.info(f"Item {item.name} consumed and removed.")
        else:
            logger.info(f"Item {item.name} used. {item.current_uses}/{item.max_uses} uses left.")

        return True

    def modify_item_quantity(self, index: int, delta: int) -> bool:
        if index < 0 or index >= len(self.hero.inventory):
            return False

        item = self.hero.inventory[index]
        self._snapshot()
        if item.quantity + delta <= 0:
            self.hero.inventory.pop(index)
            logger.info(f"Item {item.name} removed (quantity reached 0).")
        else:
            item.quantity += delta
            logger.info(f"Item {item.name} quantity changed by {delta} to {item.quantity}.")
        return True

    def swap_inventory_items(self, index1: int, index2: int) -> bool:
        if index1 < 0 or index1 >= len(self.hero.inventory):
            return False
        if index2 < 0 or index2 >= len(self.hero.inventory):
            return False
        if index1 == index2:
            return True

        self._snapshot()
        self.hero.inventory[index1], self.hero.inventory[index2] = (
            self.hero.inventory[index2],
            self.hero.inventory[index1],
        )
        logger.info(f"Swapped inventory items at indices {index1} and {index2}.")
        return True

    def modify_money(self, currency_type: str, delta: int) -> bool:
        if not hasattr(self.hero, currency_type):
            return False
        current = getattr(self.hero, currency_type)
        if current + delta < 0:
            return False
        self._snapshot()
        setattr(self.hero, currency_type, current + delta)
        logger.info(f"Money {currency_type} changed by {delta}. " f"New total: {current + delta}")
        return True

    def set_money(self, currency_type: str, value: int) -> bool:
        if not hasattr(self.hero, currency_type):
            return False
        value = max(0, value)
        self._snapshot()
        setattr(self.hero, currency_type, value)
        logger.info(f"Money {currency_type} set to {value}.")
        return True

    def update_name(self, new_name: str):
        self._snapshot()
        self.hero.name = new_name
        logger.info(f"Hero name updated to: {new_name}")

    def update_notes(self, new_notes: str):
        self._snapshot()
        self.hero.notes = new_notes
        logger.info("Hero notes updated.")

    def modify_level(self, delta: int) -> bool:
        if self.hero.level + delta < 1:
            return False
        self._snapshot()
        self.hero.level += delta
        logger.info(f"Hero level changed to {self.hero.level}")
        return True

    def modify_stat(self, stat_name: str, delta: int):
        stat_attr = f"base_{stat_name}"
        if not hasattr(self.hero.stats, stat_attr):
            return False
        current = getattr(self.hero.stats, stat_attr)
        if delta < 0 and current + delta < 0:
            return False
        if delta > 0 and self.hero.unspent_stat_points < delta:
            logger.warning("Not enough unspent stat points.")
            return False
        self._snapshot()
        setattr(self.hero.stats, stat_attr, current + delta)
        logger.info(f"Hero stat {stat_name} modified by {delta}")
        return True

    def modify_max_armor_space(self, delta: int) -> bool:
        from models import get_armor_config
        default_max = get_armor_config().get("max_space", 24)
        current = getattr(self.hero, "max_armor_space", default_max)
        if current + delta < 1:
            return False
        self._snapshot()
        self.hero.max_armor_space = current + delta
        logger.info(f"Hero max_armor_space modified by {delta}. New total: {self.hero.max_armor_space}")
        return True

    def set_max_armor_space(self, value: int) -> bool:
        value = max(1, value)
        self._snapshot()
        self.hero.max_armor_space = value
        logger.info(f"Hero max_armor_space set to {value}")
        return True

    # ------------------------------------------------------------------
    # Status Effects
    # ------------------------------------------------------------------

    def add_status_effect(self, effect_dict: dict) -> bool:
        """Add a new status effect to the character."""
        from models import StatusEffect, Modifier
        import uuid as _uuid

        mods = [
            Modifier(
                source=m.get("source", effect_dict.get("title", "Status")),
                stat_name=m.get("stat_name", ""),
                value=float(m.get("value", 0.0)),
                mod_type=m.get("mod_type", "ADD"),
            )
            for m in effect_dict.get("modifiers", [])
        ]
        se = StatusEffect(
            title=effect_dict.get("title", "Status"),
            description=effect_dict.get("description", ""),
            active=effect_dict.get("active", True),
            modifiers=mods,
            status_id=effect_dict.get("status_id") or str(_uuid.uuid4()),
        )
        self._snapshot()
        self.hero.status_effects.append(se)
        logger.info(f"Added status effect: {se.title}")
        return True

    def remove_status_effect(self, status_id: str) -> bool:
        """Remove a status effect by its ID."""
        for i, se in enumerate(self.hero.status_effects):
            if se.status_id == status_id:
                self._snapshot()
                self.hero.status_effects.pop(i)
                logger.info(f"Removed status effect: {se.title}")
                return True
        logger.warning(f"Status effect {status_id!r} not found.")
        return False

    def toggle_status_effect(self, status_id: str) -> bool:
        """Toggle the active state of a status effect."""
        for se in self.hero.status_effects:
            if se.status_id == status_id:
                self._snapshot()
                se.active = not se.active
                logger.info(f"Toggled status effect {se.title!r} → active={se.active}")
                return True
        logger.warning(f"Status effect {status_id!r} not found.")
        return False

    def update_status_effect(self, status_id: str, effect_dict: dict) -> bool:
        """Replace a status effect's data in-place."""
        from models import Modifier

        for se in self.hero.status_effects:
            if se.status_id == status_id:
                self._snapshot()
                se.title = effect_dict.get("title", se.title)
                se.description = effect_dict.get("description", se.description)
                se.active = effect_dict.get("active", se.active)
                se.modifiers = [
                    Modifier(
                        source=m.get("source", se.title),
                        stat_name=m.get("stat_name", ""),
                        value=float(m.get("value", 0.0)),
                        mod_type=m.get("mod_type", "ADD"),
                    )
                    for m in effect_dict.get("modifiers", [])
                ]
                logger.info(f"Updated status effect: {se.title}")
                return True
        logger.warning(f"Status effect {status_id!r} not found.")
        return False

    def get_current_mitigation(self) -> int:
        """Compute total damage mitigation from active armor fragments in CLOTHES slot.

        Uses each armor item's own damage_taken to determine if the fragment is
        broken (damage_taken >= max_hp). Best armor absorbs damage first.
        Magic DR bonus from mana buffs is also included.
        """
        from models import get_game_rules

        rules = get_game_rules().get("combat", {})
        broken_mult = rules.get("broken_fragment_mitigation_multiplier", 0.5)

        mitigation = 0
        for item, armor_type, effects in self._get_active_armor_fragments():
            cfg_hp = effects.get("hp_per_fragment", 5.0)
            frag_max_hp = float(item.properties.get("max_hp", cfg_hp)) if hasattr(item, "properties") and isinstance(item.properties, dict) and "max_hp" in item.properties else cfg_hp
            mit_per_frag = effects.get("mitigation_per_fragment", 0)

            if frag_max_hp > 0 and item.damage_taken >= frag_max_hp:
                # Fragment is broken -> provides broken_mult of mitigation
                mitigation += int(mit_per_frag * broken_mult)
            else:
                mitigation += mit_per_frag

        # Add magic damage reduction
        magic_dr = self.hero.mana_buffs.get("Redukcja obrażeń", 0)
        mitigation += magic_dr

        return mitigation

    def reset_action_points(self) -> bool:
        """Reset current AP to maximum (start-of-turn reset)."""
        self._snapshot()
        self.hero.current_action_points = self.hero.max_action_points
        self.hero.mana_spent_this_turn = 0
        for k in self.hero.mana_buffs:
            self.hero.mana_buffs[k] = 0
        logger.info(f"AP reset to {self.hero.current_action_points}")
        return True

    def set_action_points(self, value: float) -> bool:
        """Manually set current AP, clamped between 0 and max."""
        clamped = max(0.0, min(float(value), self.hero.max_action_points))
        self._snapshot()
        self.hero.current_action_points = clamped
        logger.info(f"AP set to {clamped}")
        return True

    def apply_damage(self, damage_type: str, amount: int) -> bool:
        """Applies damage considering armor mitigation for physical damage."""
        if amount < 0:
            return False

        self._snapshot()

        if damage_type == "physical":
            mitigation = self.get_current_mitigation()
            effective_damage = max(0, amount - mitigation)

            # Apply effective damage to armor fragments in priority order
            remaining = effective_damage
            for item, armor_type, effects in self._get_active_armor_fragments():
                if remaining <= 0:
                    break
                cfg_hp = effects.get("hp_per_fragment", 5.0)
                frag_max_hp = float(item.properties.get("max_hp", cfg_hp)) if hasattr(item, "properties") and isinstance(item.properties, dict) and "max_hp" in item.properties else cfg_hp
                frag_capacity = max(0.0, frag_max_hp - item.damage_taken)
                absorbed = min(remaining, frag_capacity)
                item.damage_taken += int(absorbed)
                remaining -= absorbed

            # Any remaining damage hits base HP
            if remaining > 0:
                self.hero.damage_taken_magical += int(remaining)

            logger.info(
                f"Physical damage: {amount}, Mitigation: {mitigation}, Effective: {effective_damage}, "
                f"HP overflow: {max(0, int(remaining))}"
            )
        elif damage_type == "magical":
            self.hero.damage_taken_magical += amount
            logger.info(f"Magical damage: {amount}")
        else:
            return False

        return True

    def adjust_health(self, amount: int) -> bool:
        """Manually adjust base health. Positive amount = heal, Negative = damage."""
        if amount == 0:
            return False
        self._snapshot()
        if amount > 0:
            heal = min(amount, self.hero.damage_taken_magical)
            self.hero.damage_taken_magical -= heal
            logger.info(f"Healed base health by {heal}")
        else:
            self.hero.damage_taken_magical += abs(amount)
            logger.info(f"Damaged base health by {abs(amount)}")
        return True

    def adjust_armor_health(self, amount: int) -> bool:
        """Manually adjust armor health across active fragments.
        Positive = repair (worst fragments first), Negative = damage (best fragments first)."""
        if amount == 0:
            return False
        self._snapshot()
        if amount > 0:
            # Repair: heal worst (most damaged) fragments first
            remaining = amount
            for item, armor_type, effects in reversed(self._get_active_armor_fragments()):
                if remaining <= 0:
                    break
                healable = min(item.damage_taken, remaining)
                if healable > 0:
                    item.damage_taken -= int(healable)
                    remaining -= healable
            repaired = amount - remaining
            logger.info(f"Repaired armor by {repaired}")
        else:
            # Damage: hit best fragments first
            remaining = abs(amount)
            for item, armor_type, effects in self._get_active_armor_fragments():
                if remaining <= 0:
                    break
                cfg_hp = effects.get("hp_per_fragment", 5.0)
                frag_max_hp = float(item.properties.get("max_hp", cfg_hp)) if hasattr(item, "properties") and isinstance(item.properties, dict) and "max_hp" in item.properties else cfg_hp
                frag_capacity = max(0.0, frag_max_hp - item.damage_taken)
                absorbed = min(remaining, frag_capacity)
                item.damage_taken += int(absorbed)
                remaining -= absorbed
            damaged = abs(amount) - remaining
            logger.info(f"Damaged armor by {damaged}")
        return True

    def get_shop_data(self) -> dict:
        """Return cached shop data — loaded once at startup, no disk I/O."""
        return self._shop_data

    def _load_shop_data(self) -> dict:
        """Read all shop JSON files from disk and normalise item names.

        Called once in ``__init__``. All subsequent access should go through
        ``get_shop_data()`` which returns the cached result.
        """
        shop_dir = get_resource_path("config/shop")
        categories = {
            "Broń biała": "bron_biala_structured.json",
            "Broń zasięgowa": "bron_zasiegowa_structured.json",
            "Tarcze": "tarcze_structured.json",
            "Zbroje": "zbroje_structured.json",
            "Różne": "rozne_structured.json",
        }
        shop_data = {}
        for category, filename in categories.items():
            path = os.path.join(shop_dir, filename)
            if os.path.exists(path):
                try:
                    with open(path, "r", encoding="utf-8") as f:
                        items = json.load(f)
                    # Normalise every item to have a 'name' field so that
                    # frontend code doesn't need a fragile multi-field OR-chain.
                    for item in items:
                        if "name" not in item:
                            item["name"] = (
                                item.get("weapon_name")
                                or item.get("item_name")
                                or item.get("tarcza")
                                or item.get("zbroja")
                                or "Nieznany Przedmiot"
                            )
                        # Set default item_type and subtype per category if not explicitly set
                        if category == "Broń biała":
                            item.setdefault("item_type", "Weapon")
                            item.setdefault("subtype", "Melee")
                        elif category == "Broń zasięgowa":
                            item.setdefault("item_type", "Weapon")
                            item.setdefault("subtype", "Ranged")
                        elif category == "Tarcze":
                            item.setdefault("item_type", "Weapon")
                            item.setdefault("subtype", "Shield")
                        elif category == "Zbroje":
                            item.setdefault("item_type", "Armor")
                            # Do NOT override subtype — the shop JSON sets the armor type key
                        elif category == "Różne":
                            item.setdefault("item_type", "Misc")
                            name_l = item["name"].lower()
                            if any(k in name_l for k in ("kołczan", "kolczan", "plecak")):
                                item.setdefault("subtype", "Container")
                            else:
                                item.setdefault("subtype", "Misc")

                    shop_data[category] = items
                except Exception as e:
                    logger.error(f"Error loading {filename}: {e}")
                    shop_data[category] = []
            else:
                shop_data[category] = []

        # Separate ammunition into its own category
        if "Broń zasięgowa" in shop_data:
            bron = shop_data["Broń zasięgowa"]
            # Weapons have action_cost in their actions; ammunition effects don't
            def is_weapon(item):
                actions = item.get("actions", [])
                return actions and any(a.get("action_cost") for a in actions)
            bronie_wlasciwe = [item for item in bron if is_weapon(item)]
            amunicja = [item for item in bron if not is_weapon(item)]
            for ammo_item in amunicja:
                ammo_item["item_type"] = "Misc"
                ammo_item["subtype"] = "Ammo"

            shop_data["Broń zasięgowa"] = bronie_wlasciwe
            if amunicja:
                shop_data["Amunicja"] = amunicja

        return shop_data


# GameEngine is instantiated in main.py and injected into api.py.
# Do NOT create a module-level instance here — importing this module must
# have no side-effects (disk I/O, etc.) so it can be imported safely in tests.
