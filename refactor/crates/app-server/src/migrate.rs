use std::collections::BTreeMap;

use game_core::{
    ActionCard, ArmorTier, BonusScope, CoinType, ConsumableEffect, ConsumableSpec, ContainerKind,
    ContainerSpec, CoreStat, GameCommand, GameEngine, InventoryItem, ItemCategory, ItemDraft,
    ItemLocation, ManaBuffKind, Modifier, ModifierOp, Payment, REPAIR_KIT_SPACE_PER_SILVER,
    StatKey, WagonState,
};
use serde::Deserialize;

use crate::db::{Database, DbError};

/// Legacy Python/Flet character JSON export format (`imports/*.json`).
#[derive(Debug, Deserialize)]
pub struct LegacyCharacterExport {
    pub name: String,
    #[serde(default = "default_level")]
    pub level: u32,
    #[serde(default)]
    pub base_str: i32,
    #[serde(default)]
    pub base_dex: i32,
    #[serde(default)]
    pub base_wis: i32,
    #[serde(default)]
    pub base_cha: i32,
    #[serde(default)]
    pub mod_str: i32,
    #[serde(default)]
    pub mod_dex: i32,
    #[serde(default)]
    pub mod_wis: i32,
    #[serde(default)]
    pub mod_cha: i32,
    #[serde(default)]
    pub damage_taken_physical: i32,
    #[serde(default)]
    pub damage_taken_magical: i32,
    #[serde(default)]
    pub current_action_points: Option<f64>,
    #[serde(default)]
    pub gold: u32,
    #[serde(default)]
    pub silver: u32,
    #[serde(default)]
    pub copper: u32,
    #[serde(default)]
    pub current_mana: Option<i32>,
    #[serde(default)]
    pub mana_spent_this_turn: i32,
    #[serde(default)]
    pub mana_buffs: BTreeMap<String, i32>,
    #[serde(default)]
    pub status_effects: Vec<LegacyStatusEffect>,
    #[serde(default)]
    pub inventory: Vec<LegacyItem>,
    #[serde(default)]
    pub notes: String,
}

fn default_level() -> u32 {
    1
}

#[derive(Debug, Deserialize)]
pub struct LegacyStatusEffect {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub modifiers: Vec<LegacyModifier>,
}

#[derive(Debug, Deserialize)]
pub struct LegacyModifier {
    #[serde(default)]
    pub source: String,
    pub stat_name: String,
    #[serde(default)]
    pub value: f64,
    #[serde(default)]
    pub mod_type: String,
}

#[derive(Debug, Deserialize)]
pub struct LegacyActionCard {
    #[serde(default)]
    pub card_value: serde_json::Value,
    #[serde(default)]
    pub action_name: String,
    #[serde(default)]
    pub action_cost: serde_json::Value,
    #[serde(default)]
    pub range_str: String,
    #[serde(default)]
    pub hit_roll: String,
    #[serde(default)]
    pub damage_roll: String,
    #[serde(default)]
    pub targets: String,
    #[serde(default)]
    pub turn_execution: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct LegacyItem {
    #[serde(default)]
    pub item_type: String,
    #[serde(default)]
    pub subtype: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub space_taken: f64,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub is_equipped: bool,
    #[serde(default)]
    pub modifiers: Vec<LegacyModifier>,
    #[serde(default)]
    pub consumable_effects: BTreeMap<String, serde_json::Value>,
    #[serde(default = "default_one")]
    pub max_uses: u32,
    #[serde(default = "default_one")]
    pub current_uses: u32,
    #[serde(default = "default_one")]
    pub quantity: u32,
    #[serde(default)]
    pub properties: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub actions: Vec<LegacyActionCard>,
    #[serde(default)]
    pub damage_taken: i32,
}

fn default_one() -> u32 {
    1
}

/// Summary of a migrated character returned for logging / verification.
#[derive(Debug, Clone)]
pub struct MigrationReport {
    pub character_name: String,
    pub level: u32,
    pub items_migrated: usize,
    pub status_effects_migrated: usize,
    pub worn_armor_damage: i32,
    pub warnings: Vec<String>,
}

fn parse_json_i32(val: &serde_json::Value) -> i32 {
    match val {
        serde_json::Value::Number(n) => n
            .as_i64()
            .map(|v| v as i32)
            .or_else(|| n.as_f64().map(|v| v.round() as i32))
            .unwrap_or(0),
        serde_json::Value::String(s) => s.trim().parse::<i32>().unwrap_or(0),
        _ => 0,
    }
}

fn parse_json_f64(val: &serde_json::Value) -> f64 {
    match val {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0),
        serde_json::Value::String(s) => s.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

fn map_stat_key(raw: &str) -> StatKey {
    match raw.trim().to_ascii_lowercase().as_str() {
        "str" => StatKey::Str,
        "dex" => StatKey::Dex,
        "wis" => StatKey::Wis,
        "cha" => StatKey::Cha,
        "max_hp" | "hp" => StatKey::MaxHp,
        "defense" | "def" => StatKey::Defense,
        "ap" | "max_ap" => StatKey::MaxAp,
        "stamina" | "max_stamina" => StatKey::MaxStamina,
        "movement" | "move" => StatKey::Movement,
        "max_mana" => StatKey::MaxMana,
        "mana_per_turn" => StatKey::ManaPerTurn,
        "quick_space" => StatKey::QuickSpace,
        "backpack_space" => StatKey::BackpackSpace,
        "back_space" => StatKey::BackSpace,
        "quiver_space" => StatKey::QuiverSpace,
        "armor_slots" | "max_armor_slots" => StatKey::MaxArmorSlots,
        other => StatKey::Custom(other.to_string()),
    }
}

fn map_modifier(m: &LegacyModifier, fallback_source: &str) -> Modifier {
    let op = if m.mod_type.trim().eq_ignore_ascii_case("MULT") {
        ModifierOp::Mult
    } else {
        ModifierOp::Add
    };
    let source = if m.source.trim().is_empty() {
        fallback_source.to_string()
    } else {
        m.source.trim().to_string()
    };
    Modifier {
        source,
        stat: map_stat_key(&m.stat_name),
        value: m.value,
        op,
        scope: BonusScope::WithDerivatives,
    }
}

fn map_action_card(a: &LegacyActionCard) -> ActionCard {
    ActionCard {
        card_value: parse_json_i32(&a.card_value),
        action_name: a.action_name.trim().to_string(),
        action_cost: parse_json_f64(&a.action_cost),
        range: a.range_str.trim().to_string(),
        hit_roll: a.hit_roll.trim().to_string(),
        damage_roll: a.damage_roll.trim().to_string(),
        targets: a.targets.trim().to_string(),
        turn_execution: a.turn_execution.trim().to_string(),
        description: a.description.trim().to_string(),
    }
}

fn map_armor_tier(item: &LegacyItem) -> Option<ArmorTier> {
    let raw = item
        .properties
        .get("armor_type")
        .and_then(|v| v.as_str())
        .unwrap_or(&item.name)
        .to_ascii_lowercase();
    if raw.contains("półpłyt") || raw.contains("polplyt") {
        Some(ArmorTier::HalfPlate)
    } else if raw.contains("płyt") || raw.contains("plyt") {
        Some(ArmorTier::Plate)
    } else if raw.contains("stal") {
        Some(ArmorTier::Steel)
    } else if raw.contains("skórz")
        || raw.contains("skorz")
        || item.item_type.eq_ignore_ascii_case("Armor")
        || item.subtype.eq_ignore_ascii_case("Armor")
    {
        Some(ArmorTier::Leather)
    } else {
        None
    }
}

fn map_mana_buff_kind(label: &str) -> Option<ManaBuffKind> {
    match label.trim().to_ascii_lowercase().as_str() {
        "obrona" => Some(ManaBuffKind::Defense),
        "akcje" => Some(ManaBuffKind::ActionPoints),
        "wytrwałość" | "wytrwalosc" => Some(ManaBuffKind::Stamina),
        "ruch" => Some(ManaBuffKind::Movement),
        "redukcja obrażeń" | "redukcja obrazen" => Some(ManaBuffKind::DamageReduction),
        "leczenie" => Some(ManaBuffKind::Heal),
        "przerzucenie kostki" => Some(ManaBuffKind::RerollDice),
        "inne" => Some(ManaBuffKind::Other),
        _ => None,
    }
}

fn convert_legacy_item(item: &LegacyItem, for_wagon: bool) -> (ItemDraft, ItemLocation) {
    let name_lower = item.name.to_ascii_lowercase();
    let is_repair_kit = item.consumable_effects.contains_key("repair_armor");
    let has_dynamic_heal = item
        .consumable_effects
        .get("dynamic_heal")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let is_container = item.subtype.eq_ignore_ascii_case("Container");
    let armor_tier = map_armor_tier(item);

    let category = if item.subtype.eq_ignore_ascii_case("Melee") {
        ItemCategory::Melee
    } else if item.subtype.eq_ignore_ascii_case("Ranged") {
        ItemCategory::Ranged
    } else if item.subtype.eq_ignore_ascii_case("Ammo") {
        ItemCategory::Ammo
    } else if item.subtype.eq_ignore_ascii_case("Shield") {
        ItemCategory::Shield
    } else if armor_tier.is_some() {
        ItemCategory::Armor
    } else if is_container {
        ItemCategory::Container
    } else if is_repair_kit {
        ItemCategory::RepairKit
    } else if has_dynamic_heal
        || name_lower.contains("mikstur")
        || name_lower.contains("fiolka")
        || name_lower.contains("piguł")
        || name_lower.contains("pigul")
        || name_lower.contains("ptoka")
    {
        ItemCategory::Consumable
    } else if name_lower.contains("zaopatrzenie") {
        ItemCategory::Supply
    } else if name_lower.contains("kamień") || name_lower.contains("kamien") {
        ItemCategory::MagicStone
    } else if name_lower.contains("ubrani") {
        ItemCategory::Clothing
    } else {
        ItemCategory::Misc
    };

    let mut modifiers: Vec<Modifier> = item
        .modifiers
        .iter()
        .map(|m| map_modifier(m, &item.name))
        .collect();

    // Extract ContainerSpec from capacity modifiers on Container items so space isn't double-counted.
    let mut container = None;
    if category == ItemCategory::Container
        && let Some(pos) = modifiers.iter().position(|m| {
            matches!(
                m.stat,
                StatKey::BackpackSpace | StatKey::QuiverSpace | StatKey::QuickSpace
            )
        })
    {
        let cap_mod = modifiers.remove(pos);
        let kind = match cap_mod.stat {
            StatKey::QuiverSpace => ContainerKind::Quiver,
            StatKey::QuickSpace => ContainerKind::Belt,
            _ => ContainerKind::Backpack,
        };
        container = Some(ContainerSpec {
            kind,
            bonus_space: cap_mod.value.max(0.0),
        });
    }

    let consumable = if has_dynamic_heal {
        Some(ConsumableSpec {
            effect: ConsumableEffect::DynamicHeal,
            max_uses: item.max_uses.max(1),
        })
    } else if matches!(category, ItemCategory::Consumable | ItemCategory::Supply) {
        Some(ConsumableSpec {
            effect: ConsumableEffect::GenericUse,
            max_uses: item.max_uses.max(1),
        })
    } else {
        None
    };

    let repair_kit_silver = if is_repair_kit {
        let from_space = if item.space_taken > 0.0 {
            (item.space_taken / REPAIR_KIT_SPACE_PER_SILVER).round() as u32
        } else {
            0
        };
        let from_effect = item
            .consumable_effects
            .get("repair_armor")
            .map(|v| (parse_json_i32(v).max(1) as u32) * 10)
            .unwrap_or(100);
        Some(from_space.max(from_effect).max(1))
    } else {
        None
    };

    let location = if for_wagon {
        ItemLocation::Wagon
    } else if is_container && item.is_equipped {
        ItemLocation::Worn
    } else {
        match item.location.trim().to_ascii_uppercase().as_str() {
            "CLOTHES" | "WORN" => ItemLocation::Worn,
            "EQUIPPED" => ItemLocation::Equipped,
            "BACK" => ItemLocation::Back,
            "QUIVER" => ItemLocation::Quiver,
            "STASH" => ItemLocation::Stash,
            _ => ItemLocation::Backpack,
        }
    };

    let actions: Vec<ActionCard> = item.actions.iter().map(map_action_card).collect();

    let draft = ItemDraft {
        name: item.name.trim().to_string(),
        category,
        description: item.description.trim().to_string(),
        space_taken: item.space_taken.max(0.0),
        quantity: if is_repair_kit || location == ItemLocation::Worn {
            1
        } else {
            item.quantity.max(1)
        },
        modifiers,
        actions,
        armor_tier,
        armor_override: None,
        has_pockets: false,
        container,
        consumable,
        repair_kit_silver,
        magic_capacity: None,
    };

    (draft, location)
}

fn push_inline_markdown_ops(text: &str, ops: &mut Vec<serde_json::Value>) {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut plain = String::new();

    let flush_plain = |buf: &mut String, out: &mut Vec<serde_json::Value>| {
        if !buf.is_empty() {
            out.push(serde_json::json!({ "insert": std::mem::take(buf) }));
        }
    };

    while i < len {
        // Markdown backslash escape (e.g. `\-`, `\*`, `\_`)
        if bytes[i] == b'\\' && i + 1 < len {
            let next_ch = text[i + 1..].chars().next();
            if let Some(ch) = next_ch
                && matches!(ch, '\\' | '*' | '_' | '-' | '#' | '[' | ']' | '~' | '`' | '>')
            {
                plain.push(ch);
                i += 1 + ch.len_utf8();
                continue;
            }
        }

        // Bold `**...**`
        if text[i..].starts_with("**")
            && let Some(rel_end) = text[i + 2..].find("**")
            && rel_end > 0
        {
            flush_plain(&mut plain, ops);
            let inner = &text[i + 2..i + 2 + rel_end];
            ops.push(serde_json::json!({
                "insert": inner,
                "attributes": { "bold": true }
            }));
            i += 4 + rel_end;
            continue;
        }

        // Strikethrough `~~...~~`
        if text[i..].starts_with("~~")
            && let Some(rel_end) = text[i + 2..].find("~~")
            && rel_end > 0
        {
            flush_plain(&mut plain, ops);
            let inner = &text[i + 2..i + 2 + rel_end];
            ops.push(serde_json::json!({
                "insert": inner,
                "attributes": { "strike": true }
            }));
            i += 4 + rel_end;
            continue;
        }

        // Inline code `` `...` ``
        if bytes[i] == b'`'
            && let Some(rel_end) = text[i + 1..].find('`')
            && rel_end > 0
        {
            flush_plain(&mut plain, ops);
            let inner = &text[i + 1..i + 1 + rel_end];
            ops.push(serde_json::json!({
                "insert": inner,
                "attributes": { "code": true }
            }));
            i += 2 + rel_end;
            continue;
        }

        // Italic `*...*` (must not start with space after `*`)
        if bytes[i] == b'*'
            && !text[i + 1..].starts_with(' ')
            && let Some(rel_end) = text[i + 1..].find('*')
            && rel_end > 0
            && !text[i + 1..i + 1 + rel_end].ends_with(' ')
        {
            flush_plain(&mut plain, ops);
            let inner = &text[i + 1..i + 1 + rel_end];
            ops.push(serde_json::json!({
                "insert": inner,
                "attributes": { "italic": true }
            }));
            i += 2 + rel_end;
            continue;
        }

        if let Some(ch) = text[i..].chars().next() {
            plain.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    flush_plain(&mut plain, ops);
}

fn parse_ordered_prefix(line: &str) -> Option<&str> {
    let digits = line.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && line[digits..].starts_with(". ") {
        Some(&line[digits + 2..])
    } else {
        None
    }
}

/// Convert legacy TOAST UI Markdown notes into Quill 2 Delta JSON (`{"ops":[...]}`).
pub fn markdown_to_quill_delta(md: &str) -> String {
    let normalized = md.replace("\r\n", "\n");
    if normalized.trim().is_empty() {
        return String::new();
    }

    let mut lines: Vec<&str> = normalized.split('\n').collect();
    while lines.last().is_some_and(|l| {
        let t = l.trim();
        t.is_empty() || t.eq_ignore_ascii_case("<br>") || t.eq_ignore_ascii_case("<br/>") || t.eq_ignore_ascii_case("<br />")
    }) {
        lines.pop();
    }
    if lines.is_empty() {
        return String::new();
    }

    let mut ops: Vec<serde_json::Value> = Vec::new();
    for raw_line in lines {
        let trimmed = raw_line.trim();
        if trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("<br>")
            || trimmed.eq_ignore_ascii_case("<br/>")
            || trimmed.eq_ignore_ascii_case("<br />")
        {
            ops.push(serde_json::json!({ "insert": "\n" }));
            continue;
        }

        let (body, block_attrs): (&str, Option<serde_json::Value>) =
            if let Some(rest) = raw_line.strip_prefix("### ") {
                (rest, Some(serde_json::json!({ "header": 3 })))
            } else if let Some(rest) = raw_line.strip_prefix("## ") {
                (rest, Some(serde_json::json!({ "header": 2 })))
            } else if let Some(rest) = raw_line.strip_prefix("# ") {
                (rest, Some(serde_json::json!({ "header": 1 })))
            } else if let Some(rest) = raw_line
                .strip_prefix("* [x] ")
                .or_else(|| raw_line.strip_prefix("* [X] "))
                .or_else(|| raw_line.strip_prefix("- [x] "))
                .or_else(|| raw_line.strip_prefix("- [X] "))
            {
                (rest, Some(serde_json::json!({ "list": "checked" })))
            } else if let Some(rest) = raw_line
                .strip_prefix("* [ ] ")
                .or_else(|| raw_line.strip_prefix("- [ ] "))
            {
                (rest, Some(serde_json::json!({ "list": "unchecked" })))
            } else if let Some(rest) = raw_line
                .strip_prefix("* ")
                .or_else(|| raw_line.strip_prefix("- "))
            {
                (rest, Some(serde_json::json!({ "list": "bullet" })))
            } else if let Some(rest) = parse_ordered_prefix(raw_line) {
                (rest, Some(serde_json::json!({ "list": "ordered" })))
            } else if let Some(rest) = raw_line.strip_prefix("> ") {
                (rest, Some(serde_json::json!({ "blockquote": true })))
            } else {
                (raw_line, None)
            };

        push_inline_markdown_ops(body, &mut ops);
        if let Some(attrs) = block_attrs {
            ops.push(serde_json::json!({ "insert": "\n", "attributes": attrs }));
        } else {
            ops.push(serde_json::json!({ "insert": "\n" }));
        }
    }

    serde_json::to_string(&serde_json::json!({ "ops": ops })).unwrap_or_default()
}

/// Convert a legacy character JSON export into a live [`GameEngine`].
pub fn convert_legacy_character(
    export: &LegacyCharacterExport,
) -> Result<(GameEngine, MigrationReport), DbError> {
    let mut engine = GameEngine::new(export.name.trim());
    let mut warnings = Vec::new();

    engine.apply(GameCommand::SetLevel {
        level: export.level.max(1),
    })?;

    for (stat, target) in [
        (CoreStat::Str, export.base_str),
        (CoreStat::Dex, export.base_dex),
        (CoreStat::Wis, export.base_wis),
        (CoreStat::Cha, export.base_cha),
    ] {
        let current = engine.character.attributes.base(stat);
        let delta = target - current;
        if delta != 0 {
            engine.apply(GameCommand::ModifyBaseStat { stat, delta })?;
        }
    }

    for (stat, bonus) in [
        (CoreStat::Str, export.mod_str),
        (CoreStat::Dex, export.mod_dex),
        (CoreStat::Wis, export.mod_wis),
        (CoreStat::Cha, export.mod_cha),
    ] {
        if bonus != 0 {
            engine.apply(GameCommand::SetBonusStat {
                stat,
                scope: BonusScope::WithDerivatives,
                value: bonus,
            })?;
        }
    }

    engine.apply(GameCommand::SetCoin {
        coin: CoinType::Gold,
        amount: export.gold,
    })?;
    engine.apply(GameCommand::SetCoin {
        coin: CoinType::Silver,
        amount: export.silver,
    })?;
    engine.apply(GameCommand::SetCoin {
        coin: CoinType::Copper,
        amount: export.copper,
    })?;

    // Status effects
    for se in &export.status_effects {
        let title = se.title.trim();
        if title.is_empty() {
            continue;
        }
        let modifiers: Vec<Modifier> = se
            .modifiers
            .iter()
            .map(|m| map_modifier(m, title))
            .collect();
        engine.apply(GameCommand::AddStatusEffect {
            title: title.to_string(),
            description: se.description.trim().to_string(),
            active: se.active,
            modifiers,
        })?;
    }

    // Inventory items (add Worn items first so container capacities are active before Backpack/Quiver)
    let mut converted: Vec<(ItemDraft, ItemLocation, i32, u32)> = export
        .inventory
        .iter()
        .map(|it| {
            let (draft, loc) = convert_legacy_item(it, false);
            (draft, loc, it.damage_taken.max(0), it.current_uses.max(1))
        })
        .collect();
    converted.sort_by_key(|(_, loc, _, _)| if *loc == ItemLocation::Worn { 0 } else { 1 });

    let mut worn_armor_damage = 0i32;
    for (draft, location, dmg_taken, current_uses) in converted {
        if location == ItemLocation::Worn && draft.category == ItemCategory::Armor {
            worn_armor_damage += dmg_taken;
        }
        let name_for_warn = draft.name.clone();
        let res = engine.apply(GameCommand::AddCustomItem {
            draft: draft.clone(),
            location,
            payment: Payment::default(),
        });
        if let Err(err) = res {
            // Fall back to Backpack if a Worn constraint (e.g. duplicate exclusive container) rejected it.
            warnings.push(format!(
                "Item '{name_for_warn}' moved to Backpack (original slot {location:?} rejected: {err})"
            ));
            engine.apply(GameCommand::AddCustomItem {
                draft,
                location: ItemLocation::Backpack,
                payment: Payment::default(),
            })?;
        }
        if let Some(last) = engine.inventory.last_mut()
            && let Some(cons) = last.consumable
        {
            last.current_uses = current_uses.clamp(1, cons.max_uses.max(1));
        }
    }

    // Combat, HP, Armor damage, AP, Mana
    let armor_snap = engine.armor_snapshot();
    let total_armor_dmg = (worn_armor_damage + export.damage_taken_physical.max(0))
        .min(armor_snap.armor_max_hp.max(0));
    engine.armor_damage_taken = total_armor_dmg;
    engine.combat.damage_taken_base = export.damage_taken_magical.max(0);
    engine.combat.current_ap = export.current_action_points;
    engine.combat.current_mana = export.current_mana;
    engine.combat.mana_spent_this_turn = export.mana_spent_this_turn.max(0);
    for (label, val) in &export.mana_buffs {
        if *val > 0
            && let Some(kind) = map_mana_buff_kind(label)
            && kind.persists_for_round()
        {
            engine.combat.mana_buffs.insert(kind, *val);
        }
    }

    let delta_notes = markdown_to_quill_delta(&export.notes);
    if !delta_notes.is_empty() {
        engine.apply(GameCommand::SetNotes {
            content: delta_notes,
        })?;
    }

    let report = MigrationReport {
        character_name: engine.character.name.clone(),
        level: engine.character.level,
        items_migrated: engine.inventory.len(),
        status_effects_migrated: engine.status_effects.len(),
        worn_armor_damage: total_armor_dmg,
        warnings,
    };

    Ok((engine, report))
}

/// Convert a legacy `wagon.json` array into a [`WagonState`].
pub fn convert_legacy_wagon(items: &[LegacyItem]) -> WagonState {
    let mut wagon = WagonState::default();
    let mut next_id = 1u64;
    for it in items {
        let (draft, _) = convert_legacy_item(it, true);
        let current_uses = draft
            .consumable
            .map_or(1, |c| it.current_uses.clamp(1, c.max_uses.max(1)));
        wagon.items.push(InventoryItem {
            id: next_id,
            template_id: None,
            name: draft.name,
            category: draft.category,
            description: draft.description,
            space_taken: draft.space_taken,
            quantity: draft.quantity,
            location: ItemLocation::Wagon,
            modifiers: draft.modifiers,
            actions: draft.actions,
            armor_tier: draft.armor_tier,
            armor_override: draft.armor_override,
            has_pockets: draft.has_pockets,
            container: draft.container,
            consumable: draft.consumable,
            current_uses,
            repair_kit_silver: draft.repair_kit_silver,
            magic_capacity: draft.magic_capacity,
        });
        next_id += 1;
    }
    wagon.next_item_id = next_id;
    wagon.rev = 1;
    wagon
}

/// Upsert a migrated player account & character snapshot into SQLite.
/// Creates the account if missing (with `default_password`), or overwrites its character snapshot if it already exists.
pub fn import_character_into_db(
    db: &Database,
    username: &str,
    default_password: &str,
    export: &LegacyCharacterExport,
) -> Result<(i64, bool, MigrationReport), DbError> {
    let (engine, report) = convert_legacy_character(export)?;
    let existing = db
        .list_accounts()?
        .into_iter()
        .find(|a| a.username.eq_ignore_ascii_case(username));

    let (account_id, created) = if let Some(acc) = existing {
        (acc.id, false)
    } else {
        let (acc, _, _) = db.create_player_account(username, default_password, Some(&engine.character.name))?;
        (acc.id, true)
    };

    db.save_character_snapshot(account_id, &engine)?;
    Ok((account_id, created, report))
}
