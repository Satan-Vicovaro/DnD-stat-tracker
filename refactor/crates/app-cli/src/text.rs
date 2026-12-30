use game_core::{
    BonusScope, CoinType, CoreStat, DomainEvent, GameCommand, GameEngine, ItemCategory,
    ItemLocation, Modifier, ModifierOp, Payment, ShopTab, StatBreakdown, StatKey,
    clothing_suggested_unit_cost, repair_kit_suggested_cost,
};

/// Result of executing a single text command in REPL or script mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextAction {
    /// Continue execution, printing `output` if non-empty.
    Output(String),
    /// User requested to exit the session (`quit` / `exit`).
    Exit,
}

/// Help text printed by `help`.
pub const HELP_TEXT: &str = "\
Commands:
  help                                    Show this help
  show | stats                            Show full character stats summary
  explain <stat>                          Show detailed calculation breakdown for a stat
  name <new name>                         Rename character
  level <N | +N | -N>                     Set level (`level 4`) or adjust (`level +1`)
  stat <str|dex|wis|cha> <+N|-N>          Spend or refund base stat points
  bonus <str|dex|wis|cha> <N> [full|direct]
                                          Set innate attribute bonus (`full` = with derivatives,
                                          `direct` = attribute only)
  mod add <source> <stat> <+N|-N|xF> [full|direct]
                                          Add custom modifier (quote multi-word sources)
  mod rm <source>                         Remove custom modifiers by source
  mod clear                               Remove all custom modifiers
  mod list                                List active custom modifiers
  wallet | money                          Show coin balances
  coin <gold|silver|copper> <N|+N|-N>     Set or adjust coin count
  shop [all|weapons|protection|gear|consumables] [query...]
                                          List / search shop items by tab and subcategory
  buy <template_id> [qty] [pay=<S|Gg,Ss,Cc>] [pockets] [budget=<X>]
                                          Buy item from shop (auto-fills suggested silver if pay omitted)
  inv | inventory                         Show inventory sections, space bars, and items
  armor [dmg <+N|-N>]                     Show pooled armor state or adjust armor damage
  repair coins | repair kit <kit_id>      Repair full armor with silver coins or a Repair Kit
  equip <id> | unequip <id>               Wear/remove armor, clothing, backpack, quiver, or belt
  move <id> <slot>                        Move item (`equipped|backpack|back|quiver|worn|stash|custom:<id>`)
  split <id> <amount>                     Split stack (or Repair Kit silver) in the same section
  merge <target_id> <source_id>           Merge two compatible stacks (or Repair Kits) in same section
  merge all <slot>                        Merge all duplicate compatible stacks in a section
  use <id> [heal]                         Use a consumable item (0 AP)
  drop <id> | remove <id>                 Remove item from inventory
  cat add <name> [limit=<N>]              Create a custom inventory category (unlimited by default)
  cat rename <id> <new_name>              Rename a custom category
  cat limit <stash|custom:<id>> <N|none>  Set or clear optional space limit on Stash or custom category
  cat rm <id>                             Delete an empty custom category
  assert <stat> == <int>                  Assert final stat value
  assert deriv <stat> == <int>            Assert derivative-eligible stat value
  assert unspent == <int>                 Assert unspent stat points
  reset [name]                            Reset character to fresh Level 1
  quit | exit                             Exit interactive REPL

Stats: str, dex, wis, cha, hp (max_hp), def (defense), ap (max_ap),
       stam (stamina/max_stamina), move (movement), mana (max_mana),
       mana_turn (mana_per_turn), armor_slots (max_armor_slots),
       quick_space, backpack_space, back_space, quiver_space, custom:<name>";

/// Split a raw line on `;` outside quotes and strip `#` comments outside quotes.
pub fn split_statements(line: &str) -> Vec<String> {
    let mut statements = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for ch in line.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                current.push(ch);
            }
            '#' if !in_quotes => break,
            ';' if !in_quotes => {
                let trimmed = current.trim();
                if !trimmed.is_empty() {
                    statements.push(trimmed.to_string());
                }
                current.clear();
            }
            _ => current.push(ch),
        }
    }

    let trimmed = current.trim();
    if !trimmed.is_empty() {
        statements.push(trimmed.to_string());
    }

    statements
}

/// Tokenize a single statement, supporting `"quoted strings"`.
fn tokenize(input: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut has_token = false;

    for ch in input.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    tokens.push(std::mem::take(&mut current));
                    has_token = false;
                }
            }
            _ => {
                current.push(ch);
                has_token = true;
            }
        }
    }

    if in_quotes {
        return Err("unclosed quote in command".to_string());
    }
    if has_token {
        tokens.push(current);
    }

    Ok(tokens)
}

/// Parse a core attribute name (`str`, `dex`, `wis`, `cha`).
pub fn parse_core_stat(raw: &str) -> Result<CoreStat, String> {
    match raw.to_ascii_lowercase().as_str() {
        "str" | "sila" | "siła" => Ok(CoreStat::Str),
        "dex" | "zwinnosc" | "zwinność" => Ok(CoreStat::Dex),
        "wis" | "wiedza" => Ok(CoreStat::Wis),
        "cha" | "charyzma" => Ok(CoreStat::Cha),
        _ => Err(format!(
            "unknown core stat '{raw}' (expected: str, dex, wis, cha)"
        )),
    }
}

/// Parse any [`StatKey`] alias (case-insensitive) or `custom:<name>`.
pub fn parse_stat_key(raw: &str) -> Result<StatKey, String> {
    if let Some(custom_name) = raw
        .strip_prefix("custom:")
        .or_else(|| raw.strip_prefix("CUSTOM:"))
    {
        if custom_name.trim().is_empty() {
            return Err("custom stat name cannot be empty".to_string());
        }
        return Ok(StatKey::custom(custom_name.trim()));
    }

    match raw.to_ascii_lowercase().as_str() {
        "str" | "sila" | "siła" => Ok(StatKey::Str),
        "dex" | "zwinnosc" | "zwinność" => Ok(StatKey::Dex),
        "wis" | "wiedza" => Ok(StatKey::Wis),
        "cha" | "charyzma" => Ok(StatKey::Cha),
        "hp" | "max_hp" => Ok(StatKey::MaxHp),
        "def" | "defense" | "obrona" => Ok(StatKey::Defense),
        "ap" | "max_ap" | "akcje" => Ok(StatKey::MaxAp),
        "stam" | "stamina" | "max_stamina" | "wytrwalosc" | "wytrwałość" => {
            Ok(StatKey::MaxStamina)
        }
        "move" | "movement" | "ruch" => Ok(StatKey::Movement),
        "mana" | "max_mana" => Ok(StatKey::MaxMana),
        "mana_turn" | "mana_per_turn" => Ok(StatKey::ManaPerTurn),
        "armor_slots" | "max_armor_slots" => Ok(StatKey::MaxArmorSlots),
        "quick_space" => Ok(StatKey::QuickSpace),
        "backpack_space" => Ok(StatKey::BackpackSpace),
        "back_space" => Ok(StatKey::BackSpace),
        "quiver_space" => Ok(StatKey::QuiverSpace),
        _ => Err(format!("unknown stat '{raw}'")),
    }
}

/// Parse a [`BonusScope`] keyword (`full` vs `direct`).
pub fn parse_scope(raw: &str) -> Result<BonusScope, String> {
    match raw.to_ascii_lowercase().as_str() {
        "full" | "deriv" | "derivatives" | "with_derivatives" => Ok(BonusScope::WithDerivatives),
        "direct" | "only" | "attr" | "attribute_only" => Ok(BonusScope::AttributeOnly),
        _ => Err(format!(
            "unknown scope '{raw}' (expected: full | direct)"
        )),
    }
}

fn parse_coin_type(raw: &str) -> Result<CoinType, String> {
    match raw.to_ascii_lowercase().as_str() {
        "g" | "au" | "gold" | "zloto" | "złoto" => Ok(CoinType::Gold),
        "s" | "ag" | "silver" | "srebro" => Ok(CoinType::Silver),
        "c" | "cu" | "copper" | "braz" | "brąz" | "miedz" | "miedź" => Ok(CoinType::Copper),
        _ => Err(format!(
            "unknown coin '{raw}' (expected: gold, silver, copper)"
        )),
    }
}

fn parse_shop_tab(raw: &str) -> Option<ShopTab> {
    match raw.to_ascii_lowercase().as_str() {
        "all" | "wszystkie" => Some(ShopTab::All),
        "weapons" | "bron" | "broń" => Some(ShopTab::Weapons),
        "protection" | "ochrona" | "armor" => Some(ShopTab::Protection),
        "gear" | "ekwipunek" => Some(ShopTab::Gear),
        "consumables" | "magic" | "zuzywalne" | "zużywalne" => Some(ShopTab::ConsumablesAndMagic),
        _ => None,
    }
}

fn parse_location(raw: &str) -> Result<ItemLocation, String> {
    let lower = raw.to_ascii_lowercase();
    if let Some(id_str) = lower.strip_prefix("custom:") {
        let id = id_str
            .parse::<u64>()
            .map_err(|_| format!("invalid custom category id '{id_str}'"))?;
        return Ok(ItemLocation::Custom { id });
    }
    match lower.as_str() {
        "equipped" | "quick" | "podreczne" | "podręczne" => Ok(ItemLocation::Equipped),
        "backpack" | "bp" | "plecak" => Ok(ItemLocation::Backpack),
        "back" | "plecy" => Ok(ItemLocation::Back),
        "quiver" | "kolczan" | "kołczan" => Ok(ItemLocation::Quiver),
        "worn" | "clothes" | "ubranie" | "na_sobie" => Ok(ItemLocation::Worn),
        "stash" | "schowek" => Ok(ItemLocation::Stash),
        _ => Err(format!(
            "unknown slot '{raw}' (expected: equipped, backpack, back, quiver, worn, stash, custom:<id>)"
        )),
    }
}

fn parse_payment(raw: &str) -> Result<Payment, String> {
    if let Ok(silver) = raw.parse::<u32>() {
        return Ok(Payment::silver(silver));
    }
    let mut payment = Payment::ZERO;
    for part in raw.split(',') {
        let p = part.trim().to_ascii_lowercase();
        if p.is_empty() {
            continue;
        }
        if let Some(num) = p.strip_suffix('g').or_else(|| p.strip_suffix("au")) {
            payment.gold = num
                .parse::<u32>()
                .map_err(|_| format!("invalid gold amount '{part}'"))?;
        } else if let Some(num) = p.strip_suffix('s').or_else(|| p.strip_suffix("ag")) {
            payment.silver = num
                .parse::<u32>()
                .map_err(|_| format!("invalid silver amount '{part}'"))?;
        } else if let Some(num) = p.strip_suffix('c').or_else(|| p.strip_suffix("cu")) {
            payment.copper = num
                .parse::<u32>()
                .map_err(|_| format!("invalid copper amount '{part}'"))?;
        } else {
            return Err(format!(
                "invalid payment token '{part}' (expected e.g. '15' or '1g,5s,2c')"
            ));
        }
    }
    Ok(payment)
}

/// Execute a single parsed statement against `engine`.
pub fn execute_statement(engine: &mut GameEngine, statement: &str) -> Result<TextAction, String> {
    let tokens = tokenize(statement)?;
    let Some(cmd) = tokens.first().map(|s| s.to_ascii_lowercase()) else {
        return Ok(TextAction::Output(String::new()));
    };

    match cmd.as_str() {
        "help" | "?" => Ok(TextAction::Output(HELP_TEXT.to_string())),
        "quit" | "exit" => Ok(TextAction::Exit),
        "show" | "stats" => Ok(TextAction::Output(format_snapshot(engine))),
        "explain" => {
            let raw_stat = tokens
                .get(1)
                .ok_or_else(|| "usage: explain <stat>".to_string())?;
            let stat = parse_stat_key(raw_stat)?;
            let breakdown = engine.stat_breakdown(&stat);
            let deriv_note = if stat.as_core_stat().is_some() {
                let deriv = engine.stat_total_for_derivatives(&stat);
                if deriv != breakdown.total {
                    Some(deriv)
                } else {
                    None
                }
            } else {
                None
            };
            Ok(TextAction::Output(format_breakdown(&breakdown, deriv_note)))
        }
        "name" => {
            if tokens.len() < 2 {
                return Err("usage: name <new name>".to_string());
            }
            let new_name = tokens[1..].join(" ");
            let events = engine
                .apply(GameCommand::Rename { name: new_name })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "level" | "lvl" => {
            let arg = tokens
                .get(1)
                .ok_or_else(|| "usage: level <N | +N | -N>".to_string())?;
            let command = if arg.starts_with('+') || arg.starts_with('-') {
                let delta = arg
                    .parse::<i32>()
                    .map_err(|_| format!("invalid level delta '{arg}'"))?;
                GameCommand::ModifyLevel { delta }
            } else {
                let level = arg
                    .parse::<u32>()
                    .map_err(|_| format!("invalid level '{arg}'"))?;
                GameCommand::SetLevel { level }
            };
            let events = engine.apply(command).map_err(|e| e.to_string())?;
            let unspent = engine.character.unspent_stat_points(&engine.rules);
            Ok(TextAction::Output(format!(
                "{} (unspent stat points: {unspent})",
                format_events(&events)
            )))
        }
        "stat" => {
            let raw_stat = tokens
                .get(1)
                .ok_or_else(|| "usage: stat <str|dex|wis|cha> <+N|-N>".to_string())?;
            let raw_delta = tokens
                .get(2)
                .ok_or_else(|| "usage: stat <str|dex|wis|cha> <+N|-N>".to_string())?;
            let stat = parse_core_stat(raw_stat)?;
            let delta = raw_delta
                .parse::<i32>()
                .map_err(|_| format!("invalid delta '{raw_delta}'"))?;
            let events = engine
                .apply(GameCommand::ModifyBaseStat { stat, delta })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "bonus" => {
            let raw_stat = tokens
                .get(1)
                .ok_or_else(|| "usage: bonus <str|dex|wis|cha> <value> [full|direct]".to_string())?;
            let raw_val = tokens
                .get(2)
                .ok_or_else(|| "usage: bonus <str|dex|wis|cha> <value> [full|direct]".to_string())?;
            let stat = parse_core_stat(raw_stat)?;
            let value = raw_val
                .parse::<i32>()
                .map_err(|_| format!("invalid bonus value '{raw_val}'"))?;
            let scope = match tokens.get(3) {
                Some(raw_scope) => parse_scope(raw_scope)?,
                None => BonusScope::WithDerivatives,
            };
            let events = engine
                .apply(GameCommand::SetBonusStat { stat, scope, value })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "mod" => execute_mod_command(engine, &tokens[1..]),
        "wallet" | "money" => Ok(TextAction::Output(format!(
            "Wallet: {} Au | {} Ag | {} Cu",
            engine.wallet.gold, engine.wallet.silver, engine.wallet.copper
        ))),
        "coin" => execute_coin_command(engine, &tokens[1..]),
        "shop" => execute_shop_command(engine, &tokens[1..]),
        "buy" => execute_buy_command(engine, &tokens[1..]),
        "inv" | "inventory" => Ok(TextAction::Output(format_inventory(engine))),
        "armor" => execute_armor_command(engine, &tokens[1..]),
        "repair" => execute_repair_command(engine, &tokens[1..]),
        "equip" => {
            let id = parse_id(tokens.get(1), "usage: equip <item_id>")?;
            let events = engine
                .apply(GameCommand::EquipItem { id })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "unequip" => {
            let id = parse_id(tokens.get(1), "usage: unequip <item_id>")?;
            let events = engine
                .apply(GameCommand::UnequipItem { id })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "move" => {
            let id = parse_id(
                tokens.get(1),
                "usage: move <item_id> <slot> | move <item_id> <before|after> <anchor_id>",
            )?;
            let dest_raw = tokens.get(2).ok_or_else(|| {
                "usage: move <item_id> <slot> | move <item_id> <before|after> <anchor_id>"
                    .to_string()
            })?;
            let cmd = match dest_raw.to_ascii_lowercase().as_str() {
                "before" | "after" => {
                    let anchor_id = parse_id(
                        tokens.get(3),
                        "usage: move <item_id> <before|after> <anchor_id>",
                    )?;
                    GameCommand::MoveItemRelative {
                        id,
                        anchor_id,
                        after: dest_raw.eq_ignore_ascii_case("after"),
                    }
                }
                _ => {
                    let destination = parse_location(dest_raw)?;
                    GameCommand::MoveItem { id, destination }
                }
            };
            let events = engine.apply(cmd).map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "split" => {
            let id = parse_id(tokens.get(1), "usage: split <item_id> <amount>")?;
            let amount_raw = tokens
                .get(2)
                .ok_or_else(|| "usage: split <item_id> <amount>".to_string())?;
            let split_amount = amount_raw
                .parse::<u32>()
                .map_err(|_| format!("invalid split amount '{amount_raw}'"))?;
            let events = engine
                .apply(GameCommand::SplitItem { id, split_amount })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "merge" => execute_merge_command(engine, &tokens[1..]),
        "use" => {
            let id = parse_id(tokens.get(1), "usage: use <item_id> [heal]")?;
            let heal_override = match tokens.get(2) {
                Some(raw) => Some(
                    raw.parse::<i32>()
                        .map_err(|_| format!("invalid heal amount '{raw}'"))?,
                ),
                None => None,
            };
            let events = engine
                .apply(GameCommand::UseItem { id, heal_override })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "swap" => {
            let first_id = parse_id(tokens.get(1), "usage: swap <first_id> <second_id>")?;
            let second_id = parse_id(tokens.get(2), "usage: swap <first_id> <second_id>")?;
            let events = engine
                .apply(GameCommand::SwapItems {
                    first_id,
                    second_id,
                })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "drop" | "remove" => {
            let id = parse_id(tokens.get(1), "usage: drop <item_id>")?;
            let events = engine
                .apply(GameCommand::RemoveItem { id })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "cat" | "category" => execute_cat_command(engine, &tokens[1..]),
        "assert" => execute_assert(engine, &tokens[1..]),
        "reset" => {
            let name = if tokens.len() > 1 {
                Some(tokens[1..].join(" "))
            } else {
                None
            };
            let events = engine
                .apply(GameCommand::Reset { name })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        _ => Err(format!("unknown command '{cmd}' (type 'help' for usage)")),
    }
}

fn parse_id(raw: Option<&String>, usage: &str) -> Result<u64, String> {
    let s = raw.ok_or_else(|| usage.to_string())?;
    s.parse::<u64>()
        .map_err(|_| format!("invalid id '{s}' ({usage})"))
}

fn execute_coin_command(engine: &mut GameEngine, args: &[String]) -> Result<TextAction, String> {
    let coin_raw = args
        .first()
        .ok_or_else(|| "usage: coin <gold|silver|copper> <N|+N|-N>".to_string())?;
    let val_raw = args
        .get(1)
        .ok_or_else(|| "usage: coin <gold|silver|copper> <N|+N|-N>".to_string())?;
    let coin = parse_coin_type(coin_raw)?;
    let cmd = if val_raw.starts_with('+') || val_raw.starts_with('-') {
        let delta = val_raw
            .parse::<i32>()
            .map_err(|_| format!("invalid coin delta '{val_raw}'"))?;
        GameCommand::ModifyCoin { coin, delta }
    } else {
        let amount = val_raw
            .parse::<u32>()
            .map_err(|_| format!("invalid coin amount '{val_raw}'"))?;
        GameCommand::SetCoin { coin, amount }
    };
    let events = engine.apply(cmd).map_err(|e| e.to_string())?;
    Ok(TextAction::Output(format_events(&events)))
}

fn execute_shop_command(engine: &GameEngine, args: &[String]) -> Result<TextAction, String> {
    let (tab, query) = match args.first() {
        None => (ShopTab::All, String::new()),
        Some(first) => match parse_shop_tab(first) {
            Some(t) => (t, args[1..].join(" ")),
            None => (ShopTab::All, args.join(" ")),
        },
    };
    let items = engine.shop_items(tab, &query);
    if items.is_empty() {
        return Ok(TextAction::Output(format!(
            "Shop [{}] — no matching items.",
            tab.display_name()
        )));
    }
    let mut lines = vec![format!(
        "Shop [{}] ({} items):",
        tab.display_name(),
        items.len()
    )];
    for subcat in tab.subcategories() {
        let group: Vec<_> = items.iter().filter(|i| i.category == *subcat).collect();
        if group.is_empty() {
            continue;
        }
        lines.push(format!("  [{}]", subcat.display_name()));
        for item in group {
            lines.push(format!(
                "    {:24} {:28} {:10} space={:.2}",
                item.id,
                item.name,
                item.price.display_badge(),
                item.space_taken
            ));
        }
    }
    Ok(TextAction::Output(lines.join("\n")))
}

fn execute_buy_command(engine: &mut GameEngine, args: &[String]) -> Result<TextAction, String> {
    let template_id = args
        .first()
        .ok_or_else(|| {
            "usage: buy <template_id> [qty] [pay=<S|Gg,Ss,Cc>] [pockets] [budget=<X>]".to_string()
        })?
        .clone();

    let mut quantity: u32 = 1;
    let mut explicit_payment: Option<Payment> = None;
    let mut with_pockets = false;
    let mut repair_budget_silver: Option<u32> = None;

    for token in &args[1..] {
        let lower = token.to_ascii_lowercase();
        if lower == "pockets" || lower == "kieszenie" {
            with_pockets = true;
        } else if let Some(val) = lower.strip_prefix("pay=") {
            explicit_payment = Some(parse_payment(val)?);
        } else if let Some(val) = lower.strip_prefix("budget=") {
            repair_budget_silver = Some(
                val.parse::<u32>()
                    .map_err(|_| format!("invalid repair budget '{val}'"))?,
            );
        } else if let Ok(qty) = token.parse::<u32>() {
            quantity = qty;
        } else {
            return Err(format!("unrecognized buy option '{token}'"));
        }
    }

    let payment = match explicit_payment {
        Some(p) => p,
        None => {
            if let Some(tpl) = engine.shop_catalog.iter().find(|t| t.id == template_id) {
                if tpl.is_repair_kit {
                    let budget = repair_budget_silver.unwrap_or(0);
                    Payment::silver(repair_kit_suggested_cost(budget).saturating_mul(quantity))
                } else {
                    let unit = tpl.price.suggested_unit_silver().unwrap_or(0);
                    let adjusted = if tpl.supports_pockets {
                        clothing_suggested_unit_cost(unit, with_pockets)
                    } else {
                        unit
                    };
                    Payment::silver(adjusted.saturating_mul(quantity))
                }
            } else {
                Payment::ZERO
            }
        }
    };

    let events = engine
        .apply(GameCommand::BuyCatalogItem {
            template_id,
            quantity,
            payment,
            with_pockets,
            repair_budget_silver,
        })
        .map_err(|e| e.to_string())?;
    Ok(TextAction::Output(format_events(&events)))
}

fn execute_armor_command(engine: &mut GameEngine, args: &[String]) -> Result<TextAction, String> {
    if args.is_empty() {
        return Ok(TextAction::Output(format_armor(engine)));
    }
    if args[0].eq_ignore_ascii_case("dmg") || args[0].eq_ignore_ascii_case("damage") {
        let raw = args
            .get(1)
            .ok_or_else(|| "usage: armor dmg <+N|-N>".to_string())?;
        let delta = raw
            .parse::<i32>()
            .map_err(|_| format!("invalid armor damage delta '{raw}'"))?;
        let events = engine
            .apply(GameCommand::AdjustArmorDamage { delta })
            .map_err(|e| e.to_string())?;
        return Ok(TextAction::Output(format_events(&events)));
    }
    Err("usage: armor | armor dmg <+N|-N>".to_string())
}

fn execute_repair_command(engine: &mut GameEngine, args: &[String]) -> Result<TextAction, String> {
    let sub = args
        .first()
        .map(|s| s.to_ascii_lowercase())
        .ok_or_else(|| "usage: repair coins | repair kit <kit_id>".to_string())?;
    match sub.as_str() {
        "coins" | "silver" => {
            let events = engine
                .apply(GameCommand::RepairFullArmorWithCoins)
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "kit" => {
            let kit_id = parse_id(args.get(1), "usage: repair kit <kit_id>")?;
            let events = engine
                .apply(GameCommand::RepairFullArmorWithKit { kit_id })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        _ => Err("usage: repair coins | repair kit <kit_id>".to_string()),
    }
}

fn execute_merge_command(engine: &mut GameEngine, args: &[String]) -> Result<TextAction, String> {
    if args.first().is_some_and(|s| s.eq_ignore_ascii_case("all")) {
        let loc_raw = args
            .get(1)
            .ok_or_else(|| "usage: merge all <slot>".to_string())?;
        let location = parse_location(loc_raw)?;
        let events = engine
            .apply(GameCommand::MergeAllDuplicates { location })
            .map_err(|e| e.to_string())?;
        if events.is_empty() {
            return Ok(TextAction::Output("No duplicate stacks to merge.".to_string()));
        }
        return Ok(TextAction::Output(format_events(&events)));
    }
    let target_id = parse_id(args.first(), "usage: merge <target_id> <source_id>")?;
    let source_id = parse_id(args.get(1), "usage: merge <target_id> <source_id>")?;
    let events = engine
        .apply(GameCommand::MergeItems {
            target_id,
            source_id,
        })
        .map_err(|e| e.to_string())?;
    Ok(TextAction::Output(format_events(&events)))
}

fn execute_cat_command(engine: &mut GameEngine, args: &[String]) -> Result<TextAction, String> {
    let sub = args
        .first()
        .map(|s| s.to_ascii_lowercase())
        .ok_or_else(|| {
            "usage: cat <add|rename|limit|rm> ...".to_string()
        })?;
    match sub.as_str() {
        "add" | "create" => {
            let name = args
                .get(1)
                .ok_or_else(|| "usage: cat add <name> [limit=<N>]".to_string())?
                .clone();
            let mut max_space = None;
            if let Some(opt) = args.get(2) {
                let val = opt.strip_prefix("limit=").unwrap_or(opt);
                if !val.eq_ignore_ascii_case("none") {
                    max_space = Some(
                        val.parse::<f64>()
                            .map_err(|_| format!("invalid space limit '{val}'"))?,
                    );
                }
            }
            let events = engine
                .apply(GameCommand::CreateCustomCategory { name, max_space })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "rename" => {
            let id = parse_id(args.get(1), "usage: cat rename <id> <new_name>")?;
            if args.len() < 3 {
                return Err("usage: cat rename <id> <new_name>".to_string());
            }
            let name = args[2..].join(" ");
            let events = engine
                .apply(GameCommand::RenameCustomCategory { id, name })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "limit" => {
            let loc_raw = args
                .get(1)
                .ok_or_else(|| "usage: cat limit <stash|custom:<id>> <N|none>".to_string())?;
            let lim_raw = args
                .get(2)
                .ok_or_else(|| "usage: cat limit <stash|custom:<id>> <N|none>".to_string())?;
            let location = parse_location(loc_raw)?;
            let max_space = if lim_raw.eq_ignore_ascii_case("none")
                || lim_raw.eq_ignore_ascii_case("unlimited")
            {
                None
            } else {
                Some(
                    lim_raw
                        .parse::<f64>()
                        .map_err(|_| format!("invalid space limit '{lim_raw}'"))?,
                )
            };
            let events = engine
                .apply(GameCommand::SetCategorySpaceLimit {
                    location,
                    max_space,
                })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "rm" | "delete" => {
            let id = parse_id(args.get(1), "usage: cat rm <id>")?;
            let events = engine
                .apply(GameCommand::DeleteCustomCategory { id })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        _ => Err(format!(
            "unknown cat subcommand '{sub}' (expected: add, rename, limit, rm)"
        )),
    }
}

fn execute_mod_command(engine: &mut GameEngine, args: &[String]) -> Result<TextAction, String> {
    let sub = args
        .first()
        .map(|s| s.to_ascii_lowercase())
        .ok_or_else(|| "usage: mod <add|rm|clear|list> ...".to_string())?;

    match sub.as_str() {
        "add" => {
            if args.len() < 4 {
                return Err(
                    "usage: mod add <source> <stat> <+N|-N|xFactor> [full|direct]".to_string(),
                );
            }
            let source = args[1].clone();
            let stat = parse_stat_key(&args[2])?;
            let raw_val = &args[3];
            let (op, value) = if let Some(factor_str) = raw_val
                .strip_prefix('x')
                .or_else(|| raw_val.strip_prefix('X'))
                .or_else(|| raw_val.strip_prefix('*'))
            {
                let factor = factor_str
                    .parse::<f64>()
                    .map_err(|_| format!("invalid multiplier '{raw_val}'"))?;
                (ModifierOp::Mult, factor)
            } else {
                let add = raw_val
                    .parse::<f64>()
                    .map_err(|_| format!("invalid modifier value '{raw_val}'"))?;
                (ModifierOp::Add, add)
            };
            let scope = match args.get(4) {
                Some(raw_scope) => parse_scope(raw_scope)?,
                None => BonusScope::WithDerivatives,
            };
            let modifier = Modifier {
                source,
                stat,
                value,
                op,
                scope,
            };
            let events = engine
                .apply(GameCommand::AddModifier { modifier })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "rm" | "remove" => {
            if args.len() < 2 {
                return Err("usage: mod rm <source>".to_string());
            }
            let source = args[1..].join(" ");
            let events = engine
                .apply(GameCommand::RemoveModifiersBySource { source })
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "clear" => {
            let events = engine
                .apply(GameCommand::ClearModifiers)
                .map_err(|e| e.to_string())?;
            Ok(TextAction::Output(format_events(&events)))
        }
        "list" => {
            if engine.custom_modifiers.is_empty() {
                return Ok(TextAction::Output("No custom modifiers active.".to_string()));
            }
            let mut lines = Vec::new();
            for m in &engine.custom_modifiers {
                let val = match m.op {
                    ModifierOp::Add => format!("{:+.2}", m.value),
                    ModifierOp::Mult => format!("x{:.2}", m.value),
                };
                let scope_tag = match m.scope {
                    BonusScope::WithDerivatives => "",
                    BonusScope::AttributeOnly => " [attribute_only]",
                };
                lines.push(format!("  {} -> {:?} {}{}", m.source, m.stat, val, scope_tag));
            }
            Ok(TextAction::Output(lines.join("\n")))
        }
        _ => Err(format!(
            "unknown mod subcommand '{sub}' (expected: add, rm, clear, list)"
        )),
    }
}

fn execute_assert(engine: &GameEngine, args: &[String]) -> Result<TextAction, String> {
    if args.len() == 3 && args[0].eq_ignore_ascii_case("unspent") && args[1] == "==" {
        let expected = args[2]
            .parse::<i32>()
            .map_err(|_| format!("invalid expected integer '{}'", args[2]))?;
        let actual = engine.character.unspent_stat_points(&engine.rules);
        if actual == expected {
            return Ok(TextAction::Output(format!("OK: unspent == {expected}")));
        }
        return Err(format!(
            "ASSERTION FAILED: unspent expected {expected}, got {actual}"
        ));
    }

    let (for_derivatives, raw_stat, op, raw_expected) = if args.len() == 4
        && (args[0].eq_ignore_ascii_case("deriv") || args[0].eq_ignore_ascii_case("derivatives"))
    {
        (true, &args[1], &args[2], &args[3])
    } else if args.len() == 3 {
        (false, &args[0], &args[1], &args[2])
    } else {
        return Err(
            "usage: assert <stat> == <int> | assert deriv <stat> == <int> | assert unspent == <int>"
                .to_string(),
        );
    };

    if op != "==" {
        return Err(format!("expected '==' in assert, got '{op}'"));
    }

    let stat = parse_stat_key(raw_stat)?;
    let expected = raw_expected
        .parse::<i32>()
        .map_err(|_| format!("invalid expected integer '{raw_expected}'"))?;
    let actual = if for_derivatives {
        engine.stat_total_for_derivatives(&stat)
    } else {
        engine.stat_total(&stat)
    };

    let label = if for_derivatives {
        format!("deriv({stat:?})")
    } else {
        format!("{stat:?}")
    };

    if actual == expected {
        Ok(TextAction::Output(format!("OK: {label} == {expected}")))
    } else {
        Err(format!(
            "ASSERTION FAILED: {label} expected {expected}, got {actual}"
        ))
    }
}

fn format_core(engine: &GameEngine, label: &str, key: StatKey, total: i32) -> String {
    let deriv = engine.stat_total_for_derivatives(&key);
    if deriv != total {
        format!("{label} {total} (deriv: {deriv})")
    } else {
        format!("{label} {total}")
    }
}

pub fn format_snapshot(engine: &GameEngine) -> String {
    let snap = engine.snapshot();
    let armor = engine.armor_snapshot();
    let str_s = format_core(engine, "STR", StatKey::Str, snap.str.total);
    let dex_s = format_core(engine, "DEX", StatKey::Dex, snap.dex.total);
    let wis_s = format_core(engine, "WIS", StatKey::Wis, snap.wis.total);
    let cha_s = format_core(engine, "CHA", StatKey::Cha, snap.cha.total);

    format!(
        "Hero: {} | Lv {} | Unspent: {} | Wallet: {}Au {}Ag {}Cu\n{} | {} | {} | {}\nHP {} | ARMOR {}/{} HP ({}/{} slots, Red {}) | DEF {} | AP {} | STAM {} | MOVE {} | MANA {} ({}/turn)",
        engine.character.name,
        snap.level,
        snap.unspent_stat_points,
        engine.wallet.gold,
        engine.wallet.silver,
        engine.wallet.copper,
        str_s,
        dex_s,
        wis_s,
        cha_s,
        snap.max_hp.total,
        armor.armor_current_hp,
        armor.armor_max_hp,
        armor.worn_slots,
        armor.max_slots,
        armor.total_reduction,
        snap.defense.total,
        snap.max_ap.total,
        snap.max_stamina.total,
        snap.movement.total,
        snap.max_mana.total,
        snap.mana_per_turn.total,
    )
}

pub fn format_armor(engine: &GameEngine) -> String {
    let a = engine.armor_snapshot();
    let mut lines = vec![format!(
        "Armor: {}/{} slots | HP {}/{} | Red {} | Full repair: {} Ag",
        a.worn_slots,
        a.max_slots,
        a.armor_current_hp,
        a.armor_max_hp,
        a.total_reduction,
        a.full_repair_cost_silver
    )];
    if a.worn_fragments.is_empty() {
        lines.push("  (no worn armor fragments)".to_string());
    } else {
        for f in &a.worn_fragments {
            lines.push(format!(
                "  #{} {} [{}] (+5 HP, Red {})",
                f.item_id,
                f.name,
                f.tier.display_name(),
                f.reduction
            ));
        }
    }
    lines.join("\n")
}

fn format_space_label(used: f64, max: Option<f64>) -> String {
    match max {
        Some(limit) => format!("{used:.2}/{limit:.2}"),
        None => format!("{used:.2}/∞"),
    }
}

pub fn format_inventory(engine: &GameEngine) -> String {
    let spaces = engine.inventory_spaces();
    let armor = engine.armor_snapshot();
    let mut lines = vec![format!(
        "Wallet: {} Au | {} Ag | {} Cu",
        engine.wallet.gold, engine.wallet.silver, engine.wallet.copper
    )];

    let mut push_section = |title: &str, loc: ItemLocation, cap: String| {
        lines.push(format!("[{title}] ({cap})"));
        let items: Vec<_> = engine
            .inventory
            .iter()
            .filter(|i| i.location == loc)
            .collect();
        if items.is_empty() {
            lines.push("  (empty)".to_string());
        } else {
            for it in items {
                let qty_tag = if let Some(silver) = it.repair_kit_silver {
                    format!("{silver} Ag")
                } else {
                    format!("x{}", it.quantity)
                };
                let extra = if it.category == ItemCategory::Clothing && it.has_pockets {
                    " [kieszenie]"
                } else {
                    ""
                };
                lines.push(format!(
                    "  #{} {} ({}) [{}] space={:.2}{}",
                    it.id,
                    it.name,
                    qty_tag,
                    it.category.display_name(),
                    it.total_space(),
                    extra
                ));
            }
        }
    };

    push_section(
        "Na sobie (Ubranie i Oporządzenie)",
        ItemLocation::Worn,
        format!("zbroja {}/{}", armor.worn_slots, armor.max_slots),
    );
    push_section(
        "Podręczne",
        ItemLocation::Equipped,
        format_space_label(spaces.equipped.used, spaces.equipped.max),
    );
    push_section(
        "Plecak",
        ItemLocation::Backpack,
        format_space_label(spaces.backpack.used, spaces.backpack.max),
    );
    push_section(
        "Plecy",
        ItemLocation::Back,
        format_space_label(spaces.back.used, spaces.back.max),
    );
    if spaces.quiver.visible {
        push_section(
            "Kołczan",
            ItemLocation::Quiver,
            format_space_label(spaces.quiver.used, spaces.quiver.max),
        );
    }
    push_section(
        "Schowek",
        ItemLocation::Stash,
        format_space_label(spaces.stash.used, spaces.stash.max),
    );
    for cat in &spaces.custom {
        push_section(
            &format!("{} (custom:{})", cat.name, cat.id),
            ItemLocation::Custom { id: cat.id },
            format_space_label(cat.space.used, cat.space.max),
        );
    }
    lines.join("\n")
}

pub fn format_breakdown(breakdown: &StatBreakdown, deriv_note: Option<i32>) -> String {
    let mut lines = Vec::new();
    match deriv_note {
        Some(deriv) => lines.push(format!(
            "{:?} = {} (raw: {:.2}, for derivatives: {})",
            breakdown.stat, breakdown.total, breakdown.raw_total, deriv
        )),
        None => lines.push(format!(
            "{:?} = {} (raw: {:.2})",
            breakdown.stat, breakdown.total, breakdown.raw_total
        )),
    }

    if breakdown.contributions.is_empty() {
        lines.push("  (no contributions)".to_string());
    } else {
        for c in &breakdown.contributions {
            let scope_tag = match c.scope {
                BonusScope::WithDerivatives => "",
                BonusScope::AttributeOnly => " [attribute_only]",
            };
            match (c.op, c.factor) {
                (ModifierOp::Mult, Some(factor)) => lines.push(format!(
                    "  x{:.2} ({:+.2})  {}{}",
                    factor, c.value, c.source, scope_tag
                )),
                _ => lines.push(format!("  {:+.2}  {}{}", c.value, c.source, scope_tag)),
            }
        }
    }

    lines.join("\n")
}

fn format_events(events: &[DomainEvent]) -> String {
    events
        .iter()
        .map(|ev| match ev {
            DomainEvent::CharacterRenamed { name } => format!("Renamed character to '{name}'"),
            DomainEvent::LevelChanged {
                old_level,
                new_level,
            } => format!("Level {old_level} -> {new_level}"),
            DomainEvent::BaseStatChanged {
                stat,
                old_value,
                new_value,
                unspent_stat_points,
            } => format!(
                "{stat:?} base {old_value} -> {new_value} (unspent: {unspent_stat_points})"
            ),
            DomainEvent::BonusStatChanged {
                stat,
                scope,
                old_value,
                new_value,
            } => format!("{stat:?} bonus ({scope:?}) {old_value} -> {new_value}"),
            DomainEvent::ModifierAdded { modifier } => {
                format!(
                    "Added modifier '{}' on {:?} ({:?}, {:?})",
                    modifier.source, modifier.stat, modifier.op, modifier.scope
                )
            }
            DomainEvent::ModifiersRemoved { source, removed } => {
                format!("Removed {removed} modifier(s) matching '{source}'")
            }
            DomainEvent::ModifiersCleared { removed } => {
                format!("Cleared {removed} custom modifier(s)")
            }
            DomainEvent::StatusEffectAdded { effect } => {
                format!(
                    "Added status #{} '{}' ({} modifier(s), active={})",
                    effect.id,
                    effect.title,
                    effect.modifiers.len(),
                    effect.active
                )
            }
            DomainEvent::StatusEffectUpdated { effect } => {
                format!("Updated status #{} '{}'", effect.id, effect.title)
            }
            DomainEvent::StatusEffectToggled { id, active } => {
                format!("Status #{id} active -> {active}")
            }
            DomainEvent::StatusEffectRemoved { id } => {
                format!("Removed status #{id}")
            }
            DomainEvent::WalletChanged { wallet } => {
                format!("Wallet: {}Au {}Ag {}Cu", wallet.gold, wallet.silver, wallet.copper)
            }
            DomainEvent::ItemAdded { item, stacked } => {
                let verb = if *stacked { "Stacked" } else { "Added" };
                format!("{verb} #{} '{}' (x{})", item.id, item.name, item.quantity)
            }
            DomainEvent::ItemUpdated { item } => format!("Updated item #{} '{}'", item.id, item.name),
            DomainEvent::ItemRemoved { id } => format!("Removed item #{id}"),
            DomainEvent::ItemMoved { id, from, to } => format!("Moved item #{id} {from:?} -> {to:?}"),
            DomainEvent::ItemEquipped { id, displaced_id } => match displaced_id {
                Some(old) => format!("Equipped item #{id} (swapped out #{old})"),
                None => format!("Equipped item #{id}"),
            },
            DomainEvent::ItemUnequipped { id } => format!("Unequipped item #{id}"),
            DomainEvent::ItemsSwapped { first_id, second_id } => {
                format!("Swapped items #{first_id} <-> #{second_id}")
            }
            DomainEvent::ItemReordered { id, location } => {
                format!("Reordered item #{id} in {location:?}")
            }
            DomainEvent::ItemSplit { original_id, new_item } => {
                format!("Split item #{original_id} -> created #{} '{}'", new_item.id, new_item.name)
            }
            DomainEvent::ItemsMerged { target_id, removed_ids } => {
                format!("Merged {} item(s) into #{target_id}", removed_ids.len())
            }
            DomainEvent::ItemUsed { id, remaining_uses, remaining_quantity, removed, .. } => {
                if *removed {
                    format!("Used item #{id} (consumed)")
                } else {
                    format!("Used item #{id} (qty={remaining_quantity}, uses={remaining_uses})")
                }
            }
            DomainEvent::ArmorDamageChanged { armor_current_hp, armor_max_hp } => {
                format!("Armor HP: {armor_current_hp}/{armor_max_hp}")
            }
            DomainEvent::ArmorRepaired { silver_cost, kit_id } => match kit_id {
                Some(kid) => format!("Repaired full armor ({silver_cost} Ag via kit #{kid})"),
                None => format!("Repaired full armor ({silver_cost} Ag from wallet)"),
            },
            DomainEvent::CustomCategoryCreated { category } => {
                format!("Created category #{} '{}'", category.id, category.name)
            }
            DomainEvent::CustomCategoryRenamed { id, name } => {
                format!("Renamed category #{id} -> '{name}'")
            }
            DomainEvent::CategorySpaceLimitChanged { location, max_space } => {
                format!("Category {location:?} limit -> {max_space:?}")
            }
            DomainEvent::CustomCategoryReordered { id, new_index } => {
                format!("Reordered category #{id} -> index {new_index}")
            }
            DomainEvent::CustomCategoryDeleted { id } => format!("Deleted category #{id}"),
            DomainEvent::DamageApplied {
                damage_type,
                raw_amount,
                mitigation,
                armor_absorbed,
                base_hp_damage,
            } => format!(
                "Applied {raw_amount} {damage_type:?} damage (mit={mitigation}, armor=-{armor_absorbed}, hp=-{base_hp_damage})"
            ),
            DomainEvent::BaseHealthAdjusted {
                delta,
                current_hp,
                max_hp,
            } => format!("Base HP adjusted by {delta:+} -> {current_hp}/{max_hp}"),
            DomainEvent::ActionPointsChanged { current_ap, max_ap } => {
                format!("AP: {current_ap}/{max_ap}")
            }
            DomainEvent::RoundAdvanced {
                round_number,
                current_ap,
            } => format!("Advanced to round #{round_number} (AP={current_ap})"),
            DomainEvent::ManaChanged {
                current_mana,
                max_mana,
                ..
            } => format!("Mana: {current_mana}/{max_mana}"),
            DomainEvent::ManaEffectsActivated {
                total_cost,
                healed_hp,
            } => format!("Activated mana effects (cost={total_cost}, healed={healed_hp})"),
            DomainEvent::ManaEffectsCancelled => "Cancelled active mana effects".to_string(),
            DomainEvent::DayEnded {
                current_mana,
                max_mana,
            } => format!("Ended day (mana restored {current_mana}/{max_mana})"),
            DomainEvent::WeaponSlotUpdated {
                item_id,
                slot_index,
            } => format!("Updated weapon #{item_id} slot #{}", slot_index + 1),
            DomainEvent::WeaponActionUsed {
                item_id,
                slot_index,
                action_name,
                ap_cost,
            } => format!(
                "Used '{action_name}' on weapon #{item_id} slot #{} (-{ap_cost} PA)",
                slot_index + 1
            ),
            DomainEvent::WeaponActionUndone {
                item_id,
                slot_index,
                refunded_ap,
            } => format!(
                "Undid weapon #{item_id} slot #{} (+{refunded_ap} PA)",
                slot_index + 1
            ),
            DomainEvent::ItemQuantityChanged {
                id,
                quantity,
                removed,
            } => {
                if *removed {
                    format!("Item #{id} depleted and removed")
                } else {
                    format!("Item #{id} quantity -> {quantity}")
                }
            }
            DomainEvent::NotesUpdated { byte_len } => {
                format!("Notes updated ({byte_len} bytes)")
            }
            DomainEvent::EngineReset { name } => format!("Reset character '{name}' to Level 1"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}
