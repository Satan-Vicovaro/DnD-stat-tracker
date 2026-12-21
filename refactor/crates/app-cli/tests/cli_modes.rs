//! Readable tests covering all 3 headless CLI modes:
//!   1. Interactive REPL
//!   2. Script / Batch mode (with comments, quoted sources, and assertions)
//!   3. Structured NDJSON headless mode (`--json`)

use std::io::Cursor;

use app_cli::json_mode::JsonResponse;
use app_cli::{run_json_stream, run_repl, run_text_script};
use game_core::GameEngine;

// ============================================================================
// Mode 1: Interactive REPL
// ============================================================================

#[test]
fn repl_runs_interactive_session_recovers_from_errors_and_exits_cleanly() {
    let mut engine = GameEngine::default();
    let input = "\
level 4
stat str +3
stat wis +99
explain hp
show
quit
";
    let mut out = Vec::new();

    run_repl(&mut engine, Cursor::new(input), &mut out).expect("REPL exits cleanly");

    let text = String::from_utf8(out).expect("valid UTF-8");
    assert!(text.contains("Level 1 -> 4 (unspent stat points: 9)"));
    assert!(text.contains("Str base 0 -> 3 (unspent: 6)"));
    // Domain error prints cleanly and does NOT abort the REPL session
    assert!(text.contains("Error: not enough unspent stat points"));
    // Explain shows full breakdown: Level 4 (+6), Base (+10), STR 3 (+9) = 25
    assert!(text.contains("MaxHp = 25 (raw: 25.00)"));
    assert!(text.contains("HP 25"));
}

// ============================================================================
// Mode 2: Script / Batch Runner
// ============================================================================

#[test]
fn text_script_executes_comments_modifiers_and_passing_assertions() {
    let mut engine = GameEngine::default();
    let script = r#"
# Build a Level-1 Rogue with mixed DEX bonuses
name Łowca
stat dex +2
bonus dex 1 full
bonus dex 2 direct
mod add "Pierścień" dex +1 full
mod add "Eliksir" dex +3 direct

# Total DEX = 2 + 1 + 2 + 1 + 3 = 9; Derivative DEX = 2 + 1 + 1 = 4 -> Defense = 14
assert dex == 9
assert deriv dex == 4
assert def == 14
assert unspent == 1
show
"#;
    let mut out = Vec::new();

    run_text_script(&mut engine, Cursor::new(script), &mut out)
        .expect("all script commands & assertions should pass");

    let text = String::from_utf8(out).expect("valid UTF-8");
    assert!(text.contains("OK: Dex == 9"));
    assert!(text.contains("OK: deriv(Dex) == 4"));
    assert!(text.contains("OK: Defense == 14"));
    assert!(text.contains("DEX 9 (deriv: 4)"));
}

#[test]
fn text_script_fails_fast_with_line_number_on_failed_assertion() {
    let mut engine = GameEngine::default();
    let script = "\
level 2
assert hp == 999
level 5
";
    let mut out = Vec::new();

    let err = run_text_script(&mut engine, Cursor::new(script), &mut out)
        .expect_err("assertion mismatch must fail script");

    assert!(err.contains("line 2:"));
    assert!(err.contains("ASSERTION FAILED"));
    // Must stop before line 3 executes
    assert_eq!(engine.character.level, 2);
}

// ============================================================================
// Mode 3: Structured Headless JSON (NDJSON)
// ============================================================================

#[test]
fn json_stream_handles_commands_queries_assertions_and_errors() {
    let mut engine = GameEngine::default();
    let ndjson = r#"
{"cmd": "set_level", "level": 3}
{"cmd": "modify_base_stat", "stat": "str", "delta": 2}
{"cmd": "set_bonus_stat", "stat": "dex", "scope": "attribute_only", "value": 3}
{"cmd": "add_modifier", "modifier": {"source": "Eliksir", "stat": "max_hp", "value": 1.5, "op": "mult"}}
{"cmd": "explain", "stat": "max_hp"}
{"cmd": "assert", "stat": "dex", "expected": 3}
{"cmd": "assert", "stat": "dex", "expected": 0, "for_derivatives": true}
{"cmd": "assert", "stat": "defense", "expected": 12}
{"cmd": "snapshot"}
"#;
    let mut out = Vec::new();

    let all_ok = run_json_stream(&mut engine, Cursor::new(ndjson), &mut out)
        .expect("JSON stream executes");
    assert!(all_ok, "every request in stream should succeed");

    let raw = String::from_utf8(out).expect("valid UTF-8");
    let responses: Vec<JsonResponse> = raw
        .lines()
        .map(|l| serde_json::from_str(l).expect("valid JSON response"))
        .collect();

    assert_eq!(responses.len(), 9);
    assert!(responses.iter().all(|r| r.ok));

    // Explain MaxHp: (10 base + 4 level + 6 STR) * 1.5 = 30
    let hp_breakdown = responses[4]
        .breakdown
        .as_ref()
        .expect("explain returns breakdown");
    assert_eq!(hp_breakdown.total, 30);

    // Snapshot reflects Level 3, DEX 3 (AttributeOnly), Defense 12 (10 + 1.6 -> 12)
    let snap = responses[8]
        .snapshot
        .as_ref()
        .expect("snapshot returns CharacterStatsSnapshot");
    assert_eq!(snap.level, 3);
    assert_eq!(snap.dex.total, 3);
    assert_eq!(snap.defense.total, 12);
    assert_eq!(snap.max_hp.total, 30);
}

#[test]
fn json_stream_reports_domain_errors_and_marks_batch_not_ok() {
    let mut engine = GameEngine::default();
    let ndjson = r#"{"cmd": "set_level", "level": 0}"#;
    let mut out = Vec::new();

    let all_ok = run_json_stream(&mut engine, Cursor::new(ndjson), &mut out)
        .expect("JSON stream handles error gracefully");
    assert!(!all_ok);

    let raw = String::from_utf8(out).expect("valid UTF-8");
    let resp: JsonResponse = serde_json::from_str(raw.trim()).expect("valid JSON error response");
    assert!(!resp.ok);
    assert!(
        resp.error
            .as_deref()
            .unwrap_or("")
            .contains("cannot be below 1")
    );
}
