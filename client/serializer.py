"""serializer.py — Character ↔ dict conversion.

This module is the single source of truth for translating between live
Character objects and plain JSON-serialisable dicts.  It has NO
dependency on engine.py or api.py (only on models), so there is no
risk of circular imports.
"""

import re
import uuid
from datetime import datetime

from models import (
    Character,
    Item,
    ItemLocation,
    Modifier,
    Weapon,
    ActionCard,
    Armor,
    StatusEffect,
)

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------


def parse_space_taken(value) -> float:
    """Coerce a space-taken value (int, float, or string like '1,5') to float."""
    if isinstance(value, (int, float)):
        return float(value)
    if isinstance(value, str):
        val = value.replace(",", ".")
        match = re.search(r"[-+]?\d*\.\d+|\d+", val)
        if match:
            return float(match.group())
    return 0.0


# ---------------------------------------------------------------------------
# Item builder  (used both by save-loading AND the live frontend mutations)
# ---------------------------------------------------------------------------


def build_item(item_dict: dict, fallback: Item = None) -> Item:
    """Construct a typed Item / Weapon / Armor from a dict.

    Args:
        item_dict: Incoming data dict (from JS frontend or a save file).
        fallback:  An existing Item whose fields are used as defaults when
                   a key is absent from ``item_dict`` (used during edits).
    """
    item_type = item_dict.get("item_type", fallback.item_type if fallback else "Misc")
    location_str = item_dict.get("location", fallback.location.value if fallback else "BACKPACK")
    if location_str == "WAGON":
        location_str = "STASH"
    location = ItemLocation(location_str)

    # Auto-place specific named containers into their natural slot ONLY for new items
    if fallback is None:
        name_lower = item_dict.get("name", "").lower()
        if name_lower in ("kołczan", "kolczan"):
            location = ItemLocation.QUIVER
            item_dict["is_equipped"] = True
        elif name_lower in ("plecak", "plecak podróżnika", "plecak podroznika"):
            location = ItemLocation.BACKPACK
            item_dict["is_equipped"] = True
        elif name_lower in ("ubranie z kieszeniami", "ubrania z kieszeniami", "pasek z mocowaniem"):
            location = ItemLocation.EQUIPPED
            item_dict["is_equipped"] = True

    modifiers = [
        Modifier(
            source=m.get("source", item_dict.get("name")),
            stat_name=m.get("stat_name"),
            value=m.get("value"),
            mod_type=m.get("mod_type", "ADD"),
        )
        for m in item_dict.get("modifiers", [])
    ]

    fb_name = fallback.name if fallback else "Unknown Item"
    fb_desc = fallback.description if fallback else ""
    fb_space = fallback.space_taken if fallback else 0.0
    fb_subtype = fallback.subtype if fallback else ""
    fb_effects = fallback.consumable_effects if fallback else {}
    fb_max_uses = fallback.max_uses if fallback else 1
    fb_current_uses = fallback.current_uses if fallback else 1
    fb_action_cost = fallback.action_cost if fallback else ""
    fb_properties = fallback.properties if fallback else {}
    fb_is_equipped = fallback.is_equipped if fallback else False
    fb_card_inputs = fallback.card_inputs if fallback else []
    # Preserve the item's stable UUID; generate a new one only for brand-new items.
    fb_item_id = fallback.item_id if fallback else str(uuid.uuid4())

    subtype = item_dict.get("subtype", fb_subtype)

    # Auto-infer subtype for legacy save items missing explicit subtype
    if not subtype:
        name_lower = (item_dict.get("name") or fb_name or "").lower()
        if "tarcza" in name_lower:
            subtype = "Shield"
        elif any(kw in name_lower for kw in ("kula", "amunicja", "strzał", "strzal", "bełt", "belt")):
            subtype = "Ammo"
        elif any(kw in name_lower for kw in ("kołczan", "kolczan", "plecak")):
            subtype = "Container"
        elif item_type == "Armor":
            subtype = "Armor"
        elif item_type == "Weapon":
            actions = item_dict.get("actions", [])
            is_ranged = False
            for act in actions:
                r = str(act.get("range") or act.get("range_str") or "").lower()
                if r and "mele" not in r and r != "0":
                    is_ranged = True
                    break
            subtype = "Ranged" if is_ranged else "Melee"
        else:
            subtype = "Misc"

    consumable_effects = item_dict.get("consumable_effects", fb_effects)
    max_uses = item_dict.get("max_uses", fb_max_uses)
    current_uses = item_dict.get("current_uses", fb_current_uses)
    action_cost = item_dict.get("action_cost", fb_action_cost)
    quantity = item_dict.get("quantity", fallback.quantity if fallback else 1)
    is_equipped = item_dict.get("is_equipped", fb_is_equipped)
    card_inputs = item_dict.get("card_inputs", fb_card_inputs)
    item_id = item_dict.get("item_id", fb_item_id)
    damage_taken = int(item_dict.get("damage_taken", getattr(fallback, "damage_taken", 0) if fallback else 0))
    space_taken = parse_space_taken(item_dict.get("space_taken", fb_space))

    # Collect arbitrary properties from the shop JSON
    properties = dict(fb_properties)
    if "properties" in item_dict:
        properties.update(item_dict["properties"])
    else:
        exclude_keys = {
            "name",
            "description",
            "space_taken",
            "location",
            "modifiers",
            "item_type",
            "subtype",
            "consumable_effects",
            "max_uses",
            "current_uses",
            "action_cost",
            "quantity",
            "item_id",
            "is_equipped",
            "card_inputs",
            "actions",
            "effect_value",
            "uses_durability",
            "cost_type",
            "weapon_name",
            "item_name",
            "tarcza",
            "zbroja",
            "cost_silver",
            "quantity_or_cost",
        }
    if item_type == "Armor":
        subtype = "Armor"
        if not properties.get("armor_type"):
            raw_sub = item_dict.get("subtype") or (fallback.subtype if fallback else "")
            if raw_sub in ["Stalowa", "Płytowa", "Półpłytowa", "Skórzana"]:
                properties["armor_type"] = raw_sub
            else:
                from models import get_item_armor_type
                properties["armor_type"] = get_item_armor_type(type("TmpItem", (), {"name": item_dict.get("name", ""), "properties": properties, "subtype": raw_sub})())
        if "max_hp" not in properties:
            properties["max_hp"] = 5
        if current_uses <= 0:
            current_uses = 1
        from models import get_armor_config
        atype = properties.get("armor_type")
        cfg_types = get_armor_config().get("types", {})
        if atype in cfg_types:
            space_taken = float(cfg_types[atype].get("space_per_fragment", space_taken))

    actions = [
        ActionCard(
            card_value=a.get("card_value", 0),
            action_name=a.get("action_name", ""),
            action_cost=a.get("action_cost", 0),
            range_str=a.get("range_str", a.get("range", "")),
            hit_roll=a.get("hit_roll", ""),
            damage_roll=a.get("damage_roll", ""),
            targets=a.get("targets", ""),
            turn_execution=a.get("turn_execution", ""),
            description=a.get("description", ""),
        )
        for a in item_dict.get("actions", [])
    ]

    if item_type == "Weapon":
        return Weapon(
            name=item_dict.get("name", fb_name),
            description=item_dict.get("description", fb_desc),
            space_taken=space_taken,
            location=location,
            modifiers=modifiers,
            subtype=subtype,
            consumable_effects=consumable_effects,
            max_uses=max_uses,
            current_uses=current_uses,
            action_cost=action_cost,
            properties=properties,
            quantity=quantity,
            is_equipped=is_equipped,
            card_inputs=card_inputs,
            item_id=item_id,
            actions=actions,
        )

    if item_type == "Armor":
        return Armor(
            name=item_dict.get("name", fb_name),
            description=item_dict.get("description", fb_desc),
            space_taken=space_taken,
            location=location,
            modifiers=modifiers,
            subtype=subtype,
            consumable_effects=consumable_effects,
            max_uses=max_uses,
            current_uses=current_uses,
            action_cost=action_cost,
            properties=properties,
            quantity=quantity,
            is_equipped=is_equipped,
            card_inputs=card_inputs,
            actions=actions,
            item_id=item_id,
            damage_taken=damage_taken,
        )

    return Item(
        name=item_dict.get("name", fb_name),
        description=item_dict.get("description", fb_desc),
        space_taken=space_taken,
        location=location,
        modifiers=modifiers,
        item_type=item_type,
        subtype=subtype,
        consumable_effects=consumable_effects,
        max_uses=max_uses,
        current_uses=current_uses,
        action_cost=action_cost,
        properties=properties,
        quantity=quantity,
        is_equipped=is_equipped,
        card_inputs=card_inputs,
        actions=actions,
        item_id=item_id,
        damage_taken=damage_taken,
    )


# ---------------------------------------------------------------------------
# Serialize  (Character → dict)
# ---------------------------------------------------------------------------


def serialize(hero: Character) -> dict:
    """Convert a live Character to a plain JSON-serialisable dict."""
    inventory = []
    for item in hero.inventory:
        entry: dict = {
            "item_type": item.item_type,
            "subtype": item.subtype,
            "item_id": item.item_id,
            "name": item.name,
            "description": item.description,
            "space_taken": item.space_taken,
            "location": item.location.value,  # enum → string
            "is_equipped": item.is_equipped,
            "card_inputs": item.card_inputs,
            "modifiers": [
                {
                    "source": m.source,
                    "stat_name": m.stat_name,
                    "value": m.value,
                    "mod_type": m.mod_type,
                }
                for m in item.modifiers
            ],
            "consumable_effects": item.consumable_effects,
            "max_uses": item.max_uses,
            "current_uses": item.current_uses,
            "action_cost": item.action_cost,
            "quantity": item.quantity,
            "properties": item.properties,
            "damage_taken": item.damage_taken,
        }
        if hasattr(item, "actions") and item.actions:
            entry["actions"] = [
                {
                    "card_value": a.card_value,
                    "action_name": a.action_name,
                    "action_cost": a.action_cost,
                    "range_str": a.range_str,
                    "hit_roll": a.hit_roll,
                    "damage_roll": a.damage_roll,
                    "targets": a.targets,
                    "turn_execution": a.turn_execution,
                    "description": a.description,
                }
                for a in item.actions
            ]
        inventory.append(entry)

    return {
        "timestamp": datetime.now().isoformat(timespec="seconds"),
        # Identity
        "name": hero.name,
        "level": hero.level,
        "notes": hero.notes,
        # Base stats
        "base_str": hero.stats.base_str,
        "base_dex": hero.stats.base_dex,
        "base_wis": hero.stats.base_wis,
        "base_cha": hero.stats.base_cha,
        # Stat modifiers (from items/buffs, usually 0)
        "mod_str": hero.stats.mod_str,
        "mod_dex": hero.stats.mod_dex,
        "mod_wis": hero.stats.mod_wis,
        "mod_cha": hero.stats.mod_cha,
        # Combat state
        "max_armor_space": getattr(hero, "max_armor_space", 24),
        "damage_taken_physical": hero.damage_taken_physical,
        "damage_taken_magical": hero.damage_taken_magical,
        "current_action_points": hero.current_action_points,
        # Economy
        "gold": hero.gold,
        "silver": hero.silver,
        "copper": hero.copper,
        # Magia (Mana)
        "max_mana": hero.max_mana,
        "current_mana": hero.current_mana,
        "mana_spent_this_turn": hero.mana_spent_this_turn,
        "mana_buffs": hero.mana_buffs,
        # Status effects
        "status_effects": [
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
            for se in hero.status_effects
        ],
        # Inventory
        "inventory": inventory,
    }


# ---------------------------------------------------------------------------
# Deserialize  (dict → Character)
# ---------------------------------------------------------------------------


def deserialize(data: dict) -> Character:
    """Reconstruct a Character object from a save dict."""
    hero = Character(name=data["name"], level=data["level"])

    hero.notes = data.get("notes", "")

    # Base stats
    hero.stats.base_str = data.get("base_str", 0)
    hero.stats.base_dex = data.get("base_dex", 0)
    hero.stats.base_wis = data.get("base_wis", 0)
    hero.stats.base_cha = data.get("base_cha", 0)
    # Stat modifiers
    hero.stats.mod_str = data.get("mod_str", 0)
    hero.stats.mod_dex = data.get("mod_dex", 0)
    hero.stats.mod_wis = data.get("mod_wis", 0)
    hero.stats.mod_cha = data.get("mod_cha", 0)

    # Combat state
    hero.max_armor_space = data.get("max_armor_space", 24)
    hero.damage_taken_physical = data.get("damage_taken_physical", 0)
    hero.damage_taken_magical = data.get("damage_taken_magical", 0)
    hero.current_action_points = data.get("current_action_points", 0.0)

    # Economy
    hero.gold = data.get("gold", 0)
    hero.silver = data.get("silver", 0)
    hero.copper = data.get("copper", 0)

    # Magia (Mana)
    if "current_mana" in data:
        hero.current_mana = data["current_mana"]
    if "mana_spent_this_turn" in data:
        hero.mana_spent_this_turn = data["mana_spent_this_turn"]
    hero.mana_buffs = data.get(
        "mana_buffs",
        {
            "Obrona": 0,
            "Akcje": 0,
            "Wytrwałość": 0,
            "Ruch": 0,
            "Redukcja obrażeń": 0,
            "Przerzucenie kostki": 0,
            "Inne": 0,
        },
    )

    # Status effects
    for se_dict in data.get("status_effects", []):
        mods = [
            Modifier(
                source=m.get("source", se_dict.get("title", "Status")),
                stat_name=m.get("stat_name", ""),
                value=m.get("value", 0.0),
                mod_type=m.get("mod_type", "ADD"),
            )
            for m in se_dict.get("modifiers", [])
        ]
        hero.status_effects.append(
            StatusEffect(
                title=se_dict.get("title", "Status"),
                description=se_dict.get("description", ""),
                active=se_dict.get("active", True),
                modifiers=mods,
                status_id=se_dict.get("status_id", str(uuid.uuid4())),
            )
        )

    # Inventory
    for item_dict in data.get("inventory", []):
        hero.inventory.append(build_item(item_dict))

    # Backward compatibility migration for legacy saves using armor_quantities:
    # If an old save file contains armor_quantities, migrate those quantities into
    # real inventory Armor items in CLOTHES so no character stats/items are lost.
    armor_quantities = data.get("armor_quantities", {})
    if armor_quantities and isinstance(armor_quantities, dict):
        from models import get_armor_config, get_item_armor_type
        armor_cfg = get_armor_config()
        types_cfg = armor_cfg.get("types", {})
        max_armor_space = float(data.get("max_armor_space", armor_cfg.get("max_space", 24)))

        # Count existing armor fragments currently equipped in CLOTHES
        existing_counts = {}
        current_clothes_space = 0.0
        for item in hero.inventory:
            if item.item_type == "Armor" and item.location == ItemLocation.CLOTHES:
                atype = get_item_armor_type(item)
                existing_counts[atype] = existing_counts.get(atype, 0) + item.quantity
                current_clothes_space += item.space_taken * item.quantity

        for atype, req_qty in armor_quantities.items():
            if not isinstance(req_qty, int) or req_qty <= 0:
                continue
            current_qty = existing_counts.get(atype, 0)
            needed = req_qty - current_qty
            if needed > 0:
                type_info = types_cfg.get(atype, {})
                space_per_frag = float(type_info.get("space_per_fragment", 4))
                for _ in range(needed):
                    target_loc = ItemLocation.CLOTHES if (current_clothes_space + space_per_frag <= max_armor_space) else ItemLocation.BACKPACK
                    if target_loc == ItemLocation.CLOTHES:
                        current_clothes_space += space_per_frag
                    armor_item = Armor(
                        name=f"Zbroja {atype.lower()}",
                        description=f"Fragment zbroi ({atype}).",
                        space_taken=space_per_frag,
                        location=target_loc,
                        subtype="Armor",
                        properties={"armor_type": atype, "max_hp": 5},
                        quantity=1,
                        damage_taken=0,
                    )
                    hero.inventory.append(armor_item)

    # Unstack any Armor items with quantity > 1 into individual separate items
    import copy
    unstacked_inventory = []
    for item in hero.inventory:
        if item.item_type == "Armor" and item.quantity > 1:
            qty = item.quantity
            for _ in range(qty):
                new_item = copy.deepcopy(item)
                new_item.quantity = 1
                new_item.item_id = str(uuid.uuid4())
                unstacked_inventory.append(new_item)
        else:
            unstacked_inventory.append(item)
    hero.inventory = unstacked_inventory

    return hero
