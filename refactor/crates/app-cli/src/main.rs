#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use std::fs::File;
use std::io::{self, BufReader, Cursor, IsTerminal};
use std::process::ExitCode;

use app_cli::{run_json_stream, run_repl, run_text_script};
use game_core::GameEngine;

const USAGE: &str = "\
Giera Kajzera Headless CLI

USAGE:
  app-cli                         Interactive REPL (or batch script if stdin is piped)
  app-cli <script_file>           Run a text script file (fails non-zero on error/assert)
  app-cli -c \"<commands>\"         Run inline semicolon-separated commands
  app-cli --json                  Headless NDJSON mode over stdin/stdout
  app-cli --json <jsonl_file>     Run an NDJSON file (fails non-zero if any response is ok=false)
  app-cli --json -c '<json>'      Run one or more inline JSON lines
  app-cli --help                  Show this usage";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let mut json_mode = false;
    let mut inline_cmd: Option<String> = None;
    let mut file_path: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--json" => {
                json_mode = true;
            }
            "-c" | "--command" => {
                i += 1;
                if let Some(cmd) = args.get(i) {
                    inline_cmd = Some(cmd.clone());
                } else {
                    eprintln!("Error: -c requires a command string");
                    return ExitCode::FAILURE;
                }
            }
            other if other.starts_with('-') => {
                eprintln!("Error: unknown flag '{other}'\n\n{USAGE}");
                return ExitCode::FAILURE;
            }
            path => {
                if file_path.is_some() {
                    eprintln!("Error: multiple input files specified");
                    return ExitCode::FAILURE;
                }
                file_path = Some(path.to_string());
            }
        }
        i += 1;
    }

    let mut engine = GameEngine::default();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    if json_mode {
        let result = if let Some(inline) = inline_cmd {
            run_json_stream(&mut engine, Cursor::new(inline.into_bytes()), &mut out)
        } else if let Some(path) = file_path {
            match File::open(&path) {
                Ok(file) => run_json_stream(&mut engine, BufReader::new(file), &mut out),
                Err(err) => {
                    eprintln!("Error opening '{path}': {err}");
                    return ExitCode::FAILURE;
                }
            }
        } else {
            let stdin = io::stdin();
            run_json_stream(&mut engine, stdin.lock(), &mut out)
        };

        return match result {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::FAILURE,
            Err(err) => {
                eprintln!("Error: {err}");
                ExitCode::FAILURE
            }
        };
    }

    let result = if let Some(inline) = inline_cmd {
        run_text_script(&mut engine, Cursor::new(inline.into_bytes()), &mut out)
    } else if let Some(path) = file_path {
        match File::open(&path) {
            Ok(file) => run_text_script(&mut engine, BufReader::new(file), &mut out),
            Err(err) => {
                eprintln!("Error opening '{path}': {err}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        let stdin = io::stdin();
        if stdin.is_terminal() {
            run_repl(&mut engine, stdin.lock(), &mut out)
        } else {
            run_text_script(&mut engine, stdin.lock(), &mut out)
        }
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}
