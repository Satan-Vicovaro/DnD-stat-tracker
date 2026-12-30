#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::net::SocketAddr;
use std::path::PathBuf;

use app_server::{AppState, Database, Hub, LoginRateLimiter, build_router};
use tracing::{error, info};

fn read_dotenv_map() -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for path in [".env", "server.env"] {
        let Ok(content) = std::fs::read_to_string(path) else {
            continue;
        };
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                let key = k.trim().to_string();
                let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
                if !key.is_empty() {
                    map.entry(key).or_insert(val);
                }
            }
        }
    }
    map
}

fn env_or(
    dotenv: &std::collections::HashMap<String, String>,
    key: &str,
    default: &str,
) -> String {
    std::env::var(key)
        .ok()
        .or_else(|| dotenv.get(key).cloned())
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| default.to_string())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "app_server=info,tower_http=info".into()),
        )
        .init();

    let dotenv = read_dotenv_map();

    let host = env_or(&dotenv, "HOST", "0.0.0.0");
    let port: u16 = env_or(&dotenv, "PORT", "8000")
        .parse()
        .unwrap_or(8000);
    let db_path = PathBuf::from(env_or(&dotenv, "DB_PATH", "./data/giera_kajzera.sqlite"));
    let web_dir = PathBuf::from(env_or(&dotenv, "WEB_DIR", "./web"));
    let gm_username = env_or(&dotenv, "GM_USERNAME", "gm");
    let gm_password = env_or(&dotenv, "GM_PASSWORD", "password123");
    let secure_cookies = env_or(&dotenv, "SECURE_COOKIES", "false")
        .eq_ignore_ascii_case("true");
    let roll_token = Some(env_or(&dotenv, "ROLL20_TOKEN", "")).filter(|t| !t.is_empty());
    if roll_token.is_none() {
        info!("ROLL20_TOKEN not set; POST /api/rolls is disabled");
    }
    let allowed_origin = Some(env_or(&dotenv, "ALLOWED_ORIGIN", "")).filter(|o| !o.is_empty());
    if let Some(ref origin) = allowed_origin {
        info!(allowed_origin = %origin, "WebSocket Origin strictly pinned");
    } else {
        info!("ALLOWED_ORIGIN not set; WebSocket Origin will enforce same-host matching");
    }

    let db = match Database::open(&db_path) {
        Ok(db) => db,
        Err(e) => {
            error!(path = %db_path.display(), error = %e, "Failed to open SQLite database");
            std::process::exit(1);
        }
    };

    match db.ensure_seed_gm(&gm_username, &gm_password) {
        Ok(true) => info!(username = %gm_username, "Created initial seed GM account"),
        Ok(false) => info!("Existing GM account found in database"),
        Err(e) => {
            error!(error = %e, "Failed to seed GM account");
            std::process::exit(1);
        }
    }

    let state = AppState {
        db,
        hub: Hub::new(),
        web_dir: web_dir.clone(),
        secure_cookies,
        roll_token,
        allowed_origin,
        login_limiter: LoginRateLimiter::new(),
    };

    let app = build_router(state);
    let addr: SocketAddr = format!("{host}:{port}")
        .parse()
        .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], port)));

    info!(
        addr = %addr,
        db = %db_path.display(),
        web = %web_dir.display(),
        "Starting Giera Kajzera Rust server"
    );

    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            error!(addr = %addr, error = %e, "Failed to bind TCP listener");
            std::process::exit(1);
        }
    };

    if let Err(e) = axum::serve(listener, app).await {
        error!(error = %e, "Server exited with error");
        std::process::exit(1);
    }
}
