#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod json_mode;
pub mod text;

use std::io::{BufRead, Write};

use game_core::GameEngine;
use json_mode::{JsonResponse, execute_json_line};
use text::{TextAction, execute_statement, split_statements};

/// Run an interactive REPL loop reading lines from `reader` and writing prompts/output to `writer`.
pub fn run_repl<R: BufRead, W: Write>(
    engine: &mut GameEngine,
    mut reader: R,
    mut writer: W,
) -> Result<(), String> {
    writeln!(
        writer,
        "Giera Kajzera Headless CLI (type 'help' for commands, 'quit' to exit)"
    )
    .map_err(|e| e.to_string())?;

    let mut line = String::new();
    loop {
        write!(writer, "> ").map_err(|e| e.to_string())?;
        writer.flush().map_err(|e| e.to_string())?;

        line.clear();
        let bytes = reader.read_line(&mut line).map_err(|e| e.to_string())?;
        if bytes == 0 {
            break;
        }

        for stmt in split_statements(&line) {
            match execute_statement(engine, &stmt) {
                Ok(TextAction::Output(out)) => {
                    if !out.is_empty() {
                        writeln!(writer, "{out}").map_err(|e| e.to_string())?;
                    }
                }
                Ok(TextAction::Exit) => return Ok(()),
                Err(err) => {
                    writeln!(writer, "Error: {err}").map_err(|e| e.to_string())?;
                }
            }
        }
    }

    Ok(())
}

/// Run a non-interactive text script (batch file, `-c` inline string, or piped stdin).
///
/// Fails fast on the first parse, domain, or assertion error so scripts can be used
/// as automated verification tests.
pub fn run_text_script<R: BufRead, W: Write>(
    engine: &mut GameEngine,
    reader: R,
    mut writer: W,
) -> Result<(), String> {
    for (idx, line_res) in reader.lines().enumerate() {
        let line_no = idx + 1;
        let line = line_res.map_err(|e| format!("line {line_no}: I/O error: {e}"))?;
        for stmt in split_statements(&line) {
            match execute_statement(engine, &stmt) {
                Ok(TextAction::Output(out)) => {
                    if !out.is_empty() {
                        writeln!(writer, "{out}").map_err(|e| e.to_string())?;
                    }
                }
                Ok(TextAction::Exit) => return Ok(()),
                Err(err) => {
                    return Err(format!("line {line_no}: {err}"));
                }
            }
        }
    }
    Ok(())
}

/// Run headless NDJSON mode: each non-empty line on `reader` is a JSON request,
/// and each corresponding output line on `writer` is a serialized [`JsonResponse`].
///
/// Returns `Ok(true)` if all requests succeeded (`ok: true`), or `Ok(false)` if any
/// request returned `ok: false` (so callers can set a non-zero exit code in batch runs).
pub fn run_json_stream<R: BufRead, W: Write>(
    engine: &mut GameEngine,
    reader: R,
    mut writer: W,
) -> Result<bool, String> {
    let mut all_ok = true;
    for line_res in reader.lines() {
        let line = line_res.map_err(|e| e.to_string())?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp: JsonResponse = execute_json_line(engine, trimmed);
        if !resp.ok {
            all_ok = false;
        }
        let serialized = serde_json::to_string(&resp).map_err(|e| e.to_string())?;
        writeln!(writer, "{serialized}").map_err(|e| e.to_string())?;
        writer.flush().map_err(|e| e.to_string())?;
    }
    Ok(all_ok)
}
