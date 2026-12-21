use game_core::{
    BonusScope, CoreStat, DomainEvent, GameCommand, GameEngine, Modifier, ModifierOp,
    StatBreakdown, StatKey,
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
  assert <stat> == <int>                  Assert final stat value
  assert deriv <stat> == <int>            Assert derivative-eligible stat value
  assert unspent == <int>                 Assert unspent stat points
  reset [name]                            Reset character to fresh Level 1
  quit | exit                             Exit interactive REPL

Stats: str, dex, wis, cha, hp (max_hp), def (defense), ap (max_ap),
       stam (stamina/max_stamina), move (movement), mana (max_mana),
       mana_turn (mana_per_turn), armor_slots (max_armor_slots), custom:<name>";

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
    // Supported forms:
    //   assert unspent == <int>
    //   assert <stat> == <int>
    //   assert deriv <stat> == <int>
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
    let str_s = format_core(engine, "STR", StatKey::Str, snap.str.total);
    let dex_s = format_core(engine, "DEX", StatKey::Dex, snap.dex.total);
    let wis_s = format_core(engine, "WIS", StatKey::Wis, snap.wis.total);
    let cha_s = format_core(engine, "CHA", StatKey::Cha, snap.cha.total);

    format!(
        "Hero: {} | Lv {} | Unspent: {}\n{} | {} | {} | {}\nHP {} | DEF {} | AP {} | STAM {} | MOVE {} | MANA {} ({}/turn) | ARMOR SLOTS {}",
        engine.character.name,
        snap.level,
        snap.unspent_stat_points,
        str_s,
        dex_s,
        wis_s,
        cha_s,
        snap.max_hp.total,
        snap.defense.total,
        snap.max_ap.total,
        snap.max_stamina.total,
        snap.movement.total,
        snap.max_mana.total,
        snap.mana_per_turn.total,
        snap.max_armor_slots.total,
    )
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
            DomainEvent::EngineReset { name } => format!("Reset character '{name}' to Level 1"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}
