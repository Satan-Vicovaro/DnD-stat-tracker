#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use app_server::Database;
use app_server::migrate::{
    LegacyCharacterExport, LegacyItem, convert_legacy_character, convert_legacy_wagon,
    import_character_into_db,
};

struct CliArgs {
    db_path: PathBuf,
    imports_dir: PathBuf,
    default_password: String,
    dry_run: bool,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut db_path = PathBuf::from("./data/giera_kajzera.sqlite");
    let mut imports_dir = PathBuf::from("./imports");
    let mut default_password =
        std::env::var("MIGRATE_DEFAULT_PASSWORD").unwrap_or_else(|_| "changeme123".to_string());
    let mut dry_run = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--db" => {
                db_path = PathBuf::from(args.next().ok_or("--db requires a path")?);
            }
            "--imports" => {
                imports_dir = PathBuf::from(args.next().ok_or("--imports requires a directory")?);
            }
            "--default-password" => {
                default_password = args
                    .next()
                    .ok_or("--default-password requires a value")?;
            }
            "--dry-run" => {
                dry_run = true;
            }
            "-h" | "--help" => {
                println!(
                    "Usage: migrate_legacy [--db PATH] [--imports DIR] [--default-password PASS] [--dry-run]\n\
                     \n\
                     Imports legacy character exports (<username>.json) and wagon.json into SQLite.\n\
                     Notes are intentionally skipped (not yet supported in the new UI)."
                );
                std::process::exit(0);
            }
            other => return Err(format!("Unknown argument: {other}")),
        }
    }

    Ok(CliArgs {
        db_path,
        imports_dir,
        default_password,
        dry_run,
    })
}

fn main() {
    let cli = match parse_args() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(2);
        }
    };

    let entries = match std::fs::read_dir(&cli.imports_dir) {
        Ok(rd) => rd,
        Err(e) => {
            eprintln!(
                "Failed to read imports directory {}: {e}",
                cli.imports_dir.display()
            );
            std::process::exit(1);
        }
    };

    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();

    if files.is_empty() {
        eprintln!("No .json files found in {}", cli.imports_dir.display());
        std::process::exit(1);
    }

    let db = if cli.dry_run {
        None
    } else {
        match Database::open(&cli.db_path) {
            Ok(db) => Some(db),
            Err(e) => {
                eprintln!("Failed to open SQLite DB {}: {e}", cli.db_path.display());
                std::process::exit(1);
            }
        }
    };

    if cli.dry_run {
        println!("[DRY RUN] Validating imports in {} ...", cli.imports_dir.display());
    } else {
        println!(
            "Migrating imports from {} into {} ...",
            cli.imports_dir.display(),
            cli.db_path.display()
        );
    }

    for path in files {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");
        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Failed to read {}: {e}", path.display());
                std::process::exit(1);
            }
        };

        if stem.eq_ignore_ascii_case("wagon") {
            let legacy_items: Vec<LegacyItem> = match serde_json::from_str(&raw) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("Failed to parse wagon JSON {}: {e}", path.display());
                    std::process::exit(1);
                }
            };
            let wagon = convert_legacy_wagon(&legacy_items);
            if let Some(ref db) = db
                && let Err(e) = db.replace_wagon(&wagon)
            {
                eprintln!("Failed to write wagon to SQLite: {e}");
                std::process::exit(1);
            }
            let total_space: f64 = wagon.items.iter().map(|i| i.total_space()).sum();
            println!(
                "  [WAGON] {} items migrated (total space: {:.1})",
                wagon.items.len(),
                total_space
            );
            continue;
        }

        let export: LegacyCharacterExport = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Failed to parse character JSON {}: {e}", path.display());
                std::process::exit(1);
            }
        };

        if let Some(ref db) = db {
            match import_character_into_db(db, stem, &cli.default_password, &export) {
                Ok((acc_id, created, report)) => {
                    let action = if created { "CREATED" } else { "UPDATED" };
                    println!(
                        "  [{action}] user='{stem}' (id={acc_id}) char='{}' lvl={} items={} statuses={} armor_dmg={}",
                        report.character_name,
                        report.level,
                        report.items_migrated,
                        report.status_effects_migrated,
                        report.worn_armor_damage
                    );
                    for w in &report.warnings {
                        println!("    WARN: {w}");
                    }
                }
                Err(e) => {
                    eprintln!("Failed to import character '{stem}': {e}");
                    std::process::exit(1);
                }
            }
        } else {
            match convert_legacy_character(&export) {
                Ok((engine, report)) => {
                    let snap = engine.combat_snapshot();
                    let armor = engine.armor_snapshot();
                    println!(
                        "  [OK] user='{stem}' char='{}' lvl={} HP={}/{} Armor={}/{} (Red {}) Mana={}/{} Coins={}g/{}s/{}c items={} statuses={}",
                        report.character_name,
                        report.level,
                        snap.base_current_hp,
                        snap.base_max_hp,
                        armor.armor_current_hp,
                        armor.armor_max_hp,
                        armor.total_reduction,
                        snap.current_mana,
                        snap.max_mana,
                        engine.wallet.gold,
                        engine.wallet.silver,
                        engine.wallet.copper,
                        report.items_migrated,
                        report.status_effects_migrated
                    );
                    for w in &report.warnings {
                        println!("    WARN: {w}");
                    }
                }
                Err(e) => {
                    eprintln!("Failed to convert character '{stem}': {e}");
                    std::process::exit(1);
                }
            }
        }
    }

    println!("Done.");
}
