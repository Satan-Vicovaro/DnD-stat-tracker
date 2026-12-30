use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use game_core::{
    AccountRole, ClientWsMessage, GmCharacterSummary, GmWsMessage, ServerWsMessage,
};
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

use crate::db::{AccountRecord, Database, DbError, SESSION_TTL_SECS, now_epoch};
use crate::hub::Hub;
use crate::migrate::{
    LegacyCharacterExport, LegacyItem, convert_legacy_wagon, import_character_into_db,
};

pub const SESSION_COOKIE_NAME: &str = "gk_session";
/// Shared upper bound for both HTTP request bodies and WebSocket messages/frames (512 KiB).
pub const MAX_PAYLOAD_BYTES: usize = 512 * 1024;

const LOGIN_RATE_LIMIT_MAX: usize = 10;
const LOGIN_RATE_LIMIT_WINDOW: Duration = Duration::from_secs(60);
const LOGIN_RATE_LIMIT_MAX_KEYS: usize = 4096;

/// Per-IP sliding-window rate limiter protecting `POST /api/login` against brute-force & Argon2 DoS.
#[derive(Clone, Default)]
pub struct LoginRateLimiter {
    buckets: Arc<Mutex<HashMap<String, VecDeque<Instant>>>>,
}

impl LoginRateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a login attempt for `key` and returns `true` if allowed, `false` if rate-limited.
    pub fn check_and_record(&self, key: &str) -> bool {
        let Ok(mut map) = self.buckets.lock() else {
            return true;
        };
        let now = Instant::now();
        let cutoff = now.checked_sub(LOGIN_RATE_LIMIT_WINDOW).unwrap_or(now);

        if map.len() >= LOGIN_RATE_LIMIT_MAX_KEYS && !map.contains_key(key) {
            map.retain(|_, q| {
                while q.front().is_some_and(|&ts| ts < cutoff) {
                    q.pop_front();
                }
                !q.is_empty()
            });
            if map.len() >= LOGIN_RATE_LIMIT_MAX_KEYS {
                return false;
            }
        }

        let bucket = map.entry(key.to_string()).or_default();
        while bucket.front().is_some_and(|&ts| ts < cutoff) {
            bucket.pop_front();
        }
        if bucket.len() >= LOGIN_RATE_LIMIT_MAX {
            return false;
        }
        bucket.push_back(now);
        true
    }
}

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub hub: Hub,
    pub web_dir: PathBuf,
    pub secure_cookies: bool,
    /// Shared secret required in `X-Roll-Token` by `POST /api/rolls` (Roll20 userscript).
    /// `None` disables the endpoint.
    pub roll_token: Option<String>,
    /// Optional explicit origin (e.g. `https://giera.example.com`) required on WebSocket upgrades.
    /// When `None`, any present `Origin` header must still match the request's `Host` header.
    pub allowed_origin: Option<String>,
    pub login_limiter: LoginRateLimiter,
}

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    fn unauthorized(message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, message)
    }

    fn forbidden(message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, message)
    }
}

impl From<DbError> for ApiError {
    fn from(value: DbError) -> Self {
        match value {
            DbError::NotFound(m) => Self::new(StatusCode::NOT_FOUND, m),
            DbError::Conflict(m) => Self::new(StatusCode::CONFLICT, m),
            DbError::InvalidInput(m) => Self::new(StatusCode::BAD_REQUEST, m),
            DbError::Forbidden(m) => Self::new(StatusCode::FORBIDDEN, m),
            DbError::Game(e) => Self::new(StatusCode::BAD_REQUEST, e.to_string()),
            DbError::Sqlite(e) => Self::new(StatusCode::BAD_REQUEST, format!("SQLite: {e}")),
            DbError::Serde(e) => Self::new(StatusCode::INTERNAL_SERVER_ERROR, format!("JSON: {e}")),
            DbError::Io(e) => Self::new(StatusCode::INTERNAL_SERVER_ERROR, format!("I/O: {e}")),
            DbError::Internal(m) => Self::new(StatusCode::INTERNAL_SERVER_ERROR, m),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = Json(serde_json::json!({ "error": self.message }));
        (self.status, body).into_response()
    }
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        // Unified frontend entry point & assets
        .route("/", get(serve_index))
        .route("/index.html", get(serve_index))
        .route("/app.wasm", get(serve_wasm))
        .route("/gm.js", get(serve_gm_js))
        .route("/gm.css", get(serve_gm_css))
        .route("/vendor/quill.js", get(serve_quill_js))
        .route("/vendor/quill.snow.css", get(serve_quill_css))
        // Auth endpoints
        .route("/api/me", get(api_me))
        .route("/api/login", post(api_login))
        .route("/api/logout", post(api_logout))
        // Roll20 userscript ingest
        .route("/api/rolls", post(api_ingest_rolls))
        // WebSockets
        .route("/ws/player", get(ws_player))
        .route("/ws/gm", get(ws_gm))
        // GM account management
        .route("/api/gm/accounts", get(api_gm_list_accounts).post(api_gm_create_account))
        .route("/api/gm/accounts/{id}", delete(api_gm_delete_account))
        .route(
            "/api/gm/accounts/{id}/reset-password",
            post(api_gm_reset_password),
        )
        // GM legacy JSON migration (character & shared wagon)
        .route("/api/gm/import/character", post(api_gm_import_character))
        .route("/api/gm/import/wagon", post(api_gm_import_wagon))
        // GM SQLite viewer (Option 4A: read-only browser + SQL console + backup)
        .route("/api/gm/db/tables", get(api_gm_db_tables))
        .route("/api/gm/db/tables/{table}", get(api_gm_db_browse_table))
        .route("/api/gm/db/query", post(api_gm_db_query))
        .route("/api/gm/db/backup", get(api_gm_db_backup))
        .layer(DefaultBodyLimit::max(MAX_PAYLOAD_BYTES))
        .with_state(state)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn extract_client_ip(headers: &HeaderMap) -> String {
    if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok())
        && let Some(first) = xff.split(',').next().map(str::trim).filter(|s| !s.is_empty())
    {
        return first.chars().take(64).collect();
    }
    if let Some(xri) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
        let trimmed = xri.trim();
        if !trimmed.is_empty() {
            return trimmed.chars().take(64).collect();
        }
    }
    "direct".to_string()
}

fn normalize_origin(raw: &str) -> String {
    raw.trim().trim_end_matches('/').to_ascii_lowercase()
}

fn extract_origin_host(origin: &str) -> Option<&str> {
    let rest = origin
        .trim()
        .strip_prefix("https://")
        .or_else(|| origin.trim().strip_prefix("http://"))?;
    let host = rest.split('/').next()?.trim();
    (!host.is_empty()).then_some(host)
}

/// Validates WebSocket `Origin` to prevent Cross-Site WebSocket Hijacking (CSWSH).
fn validate_ws_origin(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let origin = headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if let Some(allowed) = state.allowed_origin.as_deref() {
        let Some(origin) = origin else {
            return Err(ApiError::forbidden("Brak wymaganego nagłówka Origin."));
        };
        if normalize_origin(origin) != normalize_origin(allowed) {
            return Err(ApiError::forbidden("Niedozwolony Origin dla połączenia WebSocket."));
        }
        return Ok(());
    }

    // Even without ALLOWED_ORIGIN configured, reject cross-host browser Origin headers.
    if let Some(origin) = origin {
        let Some(origin_host) = extract_origin_host(origin) else {
            return Err(ApiError::forbidden("Nieprawidłowy nagłówek Origin."));
        };
        let req_host = headers
            .get("x-forwarded-host")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .or_else(|| headers.get(header::HOST).and_then(|v| v.to_str().ok()))
            .map(str::trim)
            .filter(|s| !s.is_empty());
        if let Some(host) = req_host
            && !origin_host.eq_ignore_ascii_case(host)
        {
            return Err(ApiError::forbidden("Niedozwolony Origin dla połączenia WebSocket."));
        }
    }
    Ok(())
}

fn extract_session_token(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in raw.split(';') {
        let trimmed = part.trim();
        if let Some(val) = trimmed.strip_prefix(&format!("{SESSION_COOKIE_NAME}=")) {
            let token = val.trim();
            if !token.is_empty() {
                return Some(token.to_string());
            }
        }
    }
    None
}

fn build_session_cookie(token: &str, max_age_secs: i64, secure: bool) -> String {
    let mut cookie = format!(
        "{SESSION_COOKIE_NAME}={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age_secs}"
    );
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

fn require_account(state: &AppState, headers: &HeaderMap) -> Result<AccountRecord, ApiError> {
    let Some(token) = extract_session_token(headers) else {
        return Err(ApiError::unauthorized("Wymagane logowanie."));
    };
    state
        .db
        .get_session_account(&token)?
        .ok_or_else(|| ApiError::unauthorized("Sesja wygasła lub jest nieprawidłowa."))
}

fn require_gm(state: &AppState, headers: &HeaderMap) -> Result<AccountRecord, ApiError> {
    let account = require_account(state, headers)?;
    if account.role != AccountRole::Gm {
        return Err(ApiError::forbidden("Brak uprawnień GM."));
    }
    Ok(account)
}

async fn serve_static_file(
    state: &AppState,
    filename: &str,
    content_type: &'static str,
) -> Result<Response, ApiError> {
    let path = state.web_dir.join(filename);
    let bytes = tokio::fs::read(&path).await.map_err(|_| {
        ApiError::new(
            StatusCode::NOT_FOUND,
            format!("Nie znaleziono pliku: {filename}"),
        )
    })?;
    let mut resp = Response::new(axum::body::Body::from(bytes));
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    resp.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(resp)
}

async fn serve_index(State(state): State<AppState>) -> Result<Response, ApiError> {
    serve_static_file(&state, "index.html", "text/html; charset=utf-8").await
}

async fn serve_wasm(State(state): State<AppState>) -> Result<Response, ApiError> {
    serve_static_file(&state, "app.wasm", "application/wasm").await
}

async fn serve_gm_js(State(state): State<AppState>) -> Result<Response, ApiError> {
    serve_static_file(&state, "gm.js", "application/javascript; charset=utf-8").await
}

async fn serve_gm_css(State(state): State<AppState>) -> Result<Response, ApiError> {
    serve_static_file(&state, "gm.css", "text/css; charset=utf-8").await
}

async fn serve_quill_js(State(state): State<AppState>) -> Result<Response, ApiError> {
    serve_static_file(&state, "vendor/quill.js", "application/javascript; charset=utf-8").await
}

async fn serve_quill_css(State(state): State<AppState>) -> Result<Response, ApiError> {
    serve_static_file(&state, "vendor/quill.snow.css", "text/css; charset=utf-8").await
}

// --- Auth API ---

#[derive(Serialize)]
struct MeResponse {
    authenticated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    account_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<AccountRole>,
    #[serde(skip_serializing_if = "Option::is_none")]
    character_name: Option<String>,
}

async fn api_me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<MeResponse>, ApiError> {
    let Some(token) = extract_session_token(&headers) else {
        return Ok(Json(MeResponse {
            authenticated: false,
            account_id: None,
            username: None,
            role: None,
            character_name: None,
        }));
    };
    match state.db.get_session_account(&token)? {
        Some(acc) => Ok(Json(MeResponse {
            authenticated: true,
            account_id: Some(acc.id),
            username: Some(acc.username),
            role: Some(acc.role),
            character_name: acc.character_name,
        })),
        None => Ok(Json(MeResponse {
            authenticated: false,
            account_id: None,
            username: None,
            role: None,
            character_name: None,
        })),
    }
}

#[derive(Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

async fn api_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> Result<Response, ApiError> {
    let client_ip = extract_client_ip(&headers);
    if !state.login_limiter.check_and_record(&client_ip) {
        warn!(client_ip = %client_ip, "Login rate limit exceeded");
        return Err(ApiError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "Zbyt wiele prób logowania. Spróbuj ponownie za minutę.",
        ));
    }

    let db = state.db.clone();
    let username = req.username;
    let password = req.password;

    let result = tokio::task::spawn_blocking(move || db.authenticate(&username, &password))
        .await
        .map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??;

    let Some((account, token)) = result else {
        return Err(ApiError::unauthorized("Nieprawidłowy login lub hasło."));
    };

    info!(username = %account.username, role = %account.role.as_str(), "User logged in");

    let cookie = build_session_cookie(&token, SESSION_TTL_SECS, state.secure_cookies);
    let body = Json(MeResponse {
        authenticated: true,
        account_id: Some(account.id),
        username: Some(account.username),
        role: Some(account.role),
        character_name: account.character_name,
    });

    let mut resp = body.into_response();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(header::SET_COOKIE, val);
    }
    Ok(resp)
}

async fn api_logout(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, ApiError> {
    if let Some(token) = extract_session_token(&headers) {
        let _ = state.db.delete_session(&token);
    }
    let cookie = build_session_cookie("", 0, state.secure_cookies);
    let mut resp = Json(serde_json::json!({ "ok": true })).into_response();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(header::SET_COOKIE, val);
    }
    Ok(resp)
}

// --- GM Account Management ---

#[derive(Serialize)]
struct GmAccountView {
    id: i64,
    username: String,
    role: AccountRole,
    character_name: Option<String>,
    created_at: i64,
    last_seen_at: Option<i64>,
    online: bool,
    active_connections: usize,
}

async fn api_gm_list_accounts(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<GmAccountView>>, ApiError> {
    let _gm = require_gm(&state, &headers)?;
    let accounts = state.db.list_accounts()?;
    let views = accounts
        .into_iter()
        .map(|a| {
            let active_connections = state.hub.player_connection_count(a.id);
            GmAccountView {
                id: a.id,
                username: a.username,
                role: a.role,
                character_name: a.character_name,
                created_at: a.created_at,
                last_seen_at: a.last_seen_at,
                online: active_connections > 0,
                active_connections,
            }
        })
        .collect();
    Ok(Json(views))
}

#[derive(Deserialize)]
struct CreateAccountRequest {
    username: String,
    password: String,
    #[serde(default)]
    character_name: Option<String>,
}

async fn api_gm_create_account(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateAccountRequest>,
) -> Result<(StatusCode, Json<GmAccountView>), ApiError> {
    let gm = require_gm(&state, &headers)?;
    let db = state.db.clone();
    let username = req.username;
    let password = req.password;
    let character_name = req.character_name;

    let (account, engine, updated_at) = tokio::task::spawn_blocking(move || {
        db.create_player_account(&username, &password, character_name.as_deref())
    })
    .await
    .map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??;

    info!(gm = %gm.username, new_user = %account.username, "GM created player account");

    let summary = GmCharacterSummary::from_engine(
        account.id,
        account.username.clone(),
        &engine,
        1,
        false,
        0,
        account.last_seen_at,
        updated_at,
    );
    state.hub.broadcast_gm(&GmWsMessage::PlayerUpdated {
        player: summary,
    });

    Ok((
        StatusCode::CREATED,
        Json(GmAccountView {
            id: account.id,
            username: account.username,
            role: account.role,
            character_name: account.character_name,
            created_at: account.created_at,
            last_seen_at: account.last_seen_at,
            online: false,
            active_connections: 0,
        }),
    ))
}

#[derive(Deserialize)]
struct ImportCharacterRequest {
    username: String,
    password: String,
    export: LegacyCharacterExport,
}

#[derive(Serialize)]
struct ImportCharacterResponse {
    account_id: i64,
    username: String,
    created: bool,
    character_name: String,
    level: u32,
    items_migrated: usize,
    status_effects_migrated: usize,
    worn_armor_damage: i32,
    warnings: Vec<String>,
}

async fn api_gm_import_character(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ImportCharacterRequest>,
) -> Result<(StatusCode, Json<ImportCharacterResponse>), ApiError> {
    let gm = require_gm(&state, &headers)?;
    let db = state.db.clone();
    let username = req.username.trim().to_string();
    let password = req.password;
    let export = req.export;

    let (account_id, created, report, rev, engine, updated_at) =
        tokio::task::spawn_blocking(move || -> Result<_, DbError> {
            let (acc_id, created, report) =
                import_character_into_db(&db, &username, &password, &export)?;
            let (rev, engine, updated_at) = db.load_character(acc_id)?;
            Ok((acc_id, created, report, rev, engine, updated_at))
        })
        .await
        .map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??;

    let final_username = req.username.trim().to_string();
    info!(
        gm = %gm.username,
        target_user = %final_username,
        created,
        items = report.items_migrated,
        "GM imported legacy character JSON"
    );

    let active_conns = state.hub.player_connection_count(account_id);
    let summary = GmCharacterSummary::from_engine(
        account_id,
        final_username.clone(),
        &engine,
        rev,
        active_conns > 0,
        active_conns,
        None,
        updated_at,
    );
    state.hub.broadcast_gm(&GmWsMessage::PlayerUpdated {
        player: summary,
    });
    if active_conns > 0 {
        state.hub.send_to_other_player_conns(
            account_id,
            0,
            &ServerWsMessage::CharacterSync {
                rev,
                state: Box::new(engine),
            },
        );
    }

    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((
        status,
        Json(ImportCharacterResponse {
            account_id,
            username: final_username,
            created,
            character_name: report.character_name,
            level: report.level,
            items_migrated: report.items_migrated,
            status_effects_migrated: report.status_effects_migrated,
            worn_armor_damage: report.worn_armor_damage,
            warnings: report.warnings,
        }),
    ))
}

#[derive(Deserialize)]
struct ImportWagonRequest {
    items: Vec<LegacyItem>,
}

async fn api_gm_import_wagon(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ImportWagonRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let gm = require_gm(&state, &headers)?;
    let wagon = convert_legacy_wagon(&req.items);
    state.db.replace_wagon(&wagon)?;
    let total_space: f64 = wagon.items.iter().map(|i| i.total_space()).sum();
    let count = wagon.items.len();

    info!(gm = %gm.username, items = count, "GM imported legacy wagon JSON");
    state.hub.broadcast_wagon(&wagon);

    Ok(Json(serde_json::json!({
        "ok": true,
        "items_migrated": count,
        "total_space": total_space,
    })))
}

#[derive(Deserialize)]
struct ResetPasswordRequest {
    new_password: String,
}

async fn api_gm_reset_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(account_id): Path<i64>,
    Json(req): Json<ResetPasswordRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let gm = require_gm(&state, &headers)?;
    let db = state.db.clone();
    let new_password = req.new_password;

    let username =
        tokio::task::spawn_blocking(move || db.reset_password(account_id, &new_password))
            .await
            .map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??;

    state
        .hub
        .kick_player(account_id, "Twoje hasło zostało zresetowane przez GM. Zaloguj się ponownie.");
    info!(gm = %gm.username, target = %username, "GM reset account password");

    Ok(Json(serde_json::json!({
        "ok": true,
        "username": username
    })))
}

async fn api_gm_delete_account(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(account_id): Path<i64>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let gm = require_gm(&state, &headers)?;
    let username = state.db.delete_account(account_id, gm.id)?;
    state
        .hub
        .kick_player(account_id, "Twoje konto zostało usunięte przez GM.");
    state
        .hub
        .broadcast_gm(&GmWsMessage::PlayerRemoved { account_id });
    info!(gm = %gm.username, deleted = %username, "GM deleted account");

    Ok(Json(serde_json::json!({
        "ok": true,
        "username": username
    })))
}

// --- GM SQLite Viewer (Option 4A) ---

async fn api_gm_db_tables(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let _gm = require_gm(&state, &headers)?;
    let tables = state.db.list_tables()?;
    Ok(Json(serde_json::json!({ "tables": tables })))
}

#[derive(Deserialize)]
struct BrowseTableQuery {
    #[serde(default = "default_page")]
    page: usize,
    #[serde(default = "default_page_size")]
    page_size: usize,
    #[serde(default)]
    search: Option<String>,
    #[serde(default)]
    sort_col: Option<String>,
    #[serde(default)]
    sort_dir: Option<String>,
}

fn default_page() -> usize {
    1
}

fn default_page_size() -> usize {
    50
}

async fn api_gm_db_browse_table(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(table): Path<String>,
    Query(q): Query<BrowseTableQuery>,
) -> Result<Json<crate::db::TableBrowseResult>, ApiError> {
    let _gm = require_gm(&state, &headers)?;
    let sort_desc = q
        .sort_dir
        .as_deref()
        .is_some_and(|d| d.eq_ignore_ascii_case("desc"));
    let result = state.db.browse_table(
        &table,
        q.page,
        q.page_size,
        q.search.as_deref(),
        q.sort_col.as_deref(),
        sort_desc,
    )?;
    Ok(Json(result))
}

#[derive(Deserialize)]
struct SqlQueryRequest {
    sql: String,
}

async fn api_gm_db_query(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<SqlQueryRequest>,
) -> Result<Json<crate::db::SqlQueryResult>, ApiError> {
    let _gm = require_gm(&state, &headers)?;
    let db = state.db.clone();
    let sql = req.sql;
    let result = tokio::task::spawn_blocking(move || db.run_readonly_sql(&sql))
        .await
        .map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??;
    Ok(Json(result))
}

async fn api_gm_db_backup(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let _gm = require_gm(&state, &headers)?;
    let db = state.db.clone();
    let bytes = tokio::task::spawn_blocking(move || db.backup_database_bytes())
        .await
        .map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??;

    let ts = now_epoch();
    let filename = format!("giera_kajzera_backup_{ts}.sqlite");
    let mut resp = Response::new(axum::body::Body::from(bytes));
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    if let Ok(cd) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
        resp.headers_mut().insert(header::CONTENT_DISPOSITION, cd);
    }
    resp.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(resp)
}

// --- Roll20 rolls ingest (Tampermonkey userscript) ---

const ROLL_TOKEN_HEADER: &str = "x-roll-token";
const MAX_ROLLS_PER_REQUEST: usize = 50;
const MAX_ROLL_TEXT_LEN: usize = 120;
const MAX_DICE_PER_ROLL: usize = 100;

#[derive(Deserialize)]
struct IngestRollsRequest {
    rolls: Vec<game_core::RollEntry>,
}

fn clip_text(raw: &str) -> String {
    raw.trim().chars().take(MAX_ROLL_TEXT_LEN).collect()
}

async fn api_ingest_rolls(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<IngestRollsRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let Some(expected) = state.roll_token.as_deref() else {
        return Err(ApiError::forbidden("Import rzutów wyłączony (brak ROLL20_TOKEN)."));
    };
    let provided = headers
        .get(ROLL_TOKEN_HEADER)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if !constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
        return Err(ApiError::unauthorized("Nieprawidłowy token rzutów."));
    }

    let now = now_epoch();
    let skip = body.rolls.len().saturating_sub(MAX_ROLLS_PER_REQUEST);
    let rolls: Vec<game_core::RollEntry> = body
        .rolls
        .into_iter()
        .skip(skip)
        .filter(|r| !r.id.trim().is_empty() && r.total.is_finite())
        .map(|mut r| {
            r.id = clip_text(&r.id);
            r.who = clip_text(&r.who);
            r.formula = clip_text(&r.formula);
            r.dice.truncate(MAX_DICE_PER_ROLL);
            r.received_at = now;
            r
        })
        .collect();

    let added = state.hub.push_rolls(rolls);
    Ok(Json(serde_json::json!({ "ok": true, "added": added })))
}

// --- WebSocket Handlers ---

async fn ws_player(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    validate_ws_origin(&state, &headers)?;
    let account = require_account(&state, &headers)?;
    if account.role != AccountRole::Player {
        return Err(ApiError::forbidden("Endpoint tylko dla kont graczy."));
    }
    Ok(ws
        .max_message_size(MAX_PAYLOAD_BYTES)
        .max_frame_size(MAX_PAYLOAD_BYTES)
        .on_upgrade(move |socket| handle_player_socket(socket, state, account)))
}

async fn handle_player_socket(socket: WebSocket, state: AppState, account: AccountRecord) {
    let (mut ws_tx, mut ws_rx) = socket.split();
    let (conn_id, mut rx, active_connections) = state.hub.register_player(account.id);
    let last_seen = state.db.touch_last_seen(account.id).ok();

    state.hub.broadcast_gm(&GmWsMessage::PlayerPresence {
        account_id: account.id,
        online: true,
        active_connections,
        last_seen_at: last_seen,
    });

    // Send initial WelcomePlayer snapshot + shared Wagon immediately.
    match (state.db.load_character(account.id), state.db.load_wagon()) {
        (Ok((rev, engine, _)), Ok(wagon)) => {
            state.hub.send_to_player_conn(
                account.id,
                conn_id,
                &ServerWsMessage::WelcomePlayer {
                    username: account.username.clone(),
                    rev,
                    state: Box::new(engine),
                    wagon,
                },
            );
        }
        (Err(e), _) | (_, Err(e)) => {
            error!(account_id = account.id, error = %e, "Failed to load initial state for player WS");
            state.hub.send_to_player_conn(
                account.id,
                conn_id,
                &ServerWsMessage::Error {
                    message: format!("Błąd ładowania postaci: {e}"),
                    request_id: None,
                },
            );
        }
    }

    let recent_rolls = state.hub.recent_rolls();
    if !recent_rolls.is_empty() {
        state.hub.send_to_player_conn(
            account.id,
            conn_id,
            &ServerWsMessage::RollFeed {
                rolls: recent_rolls,
            },
        );
    }

    let send_task = tokio::spawn(async move {
        while let Some(payload) = rx.recv().await {
            if ws_tx.send(Message::Text(payload.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(frame)) = ws_rx.next().await {
        match frame {
            Message::Text(text) => {
                handle_player_text_message(&state, &account, conn_id, text.as_str());
            }
            Message::Close(_) => break,
            _ => {}
        }
    }

    send_task.abort();
    let remaining = state.hub.unregister_player(account.id, conn_id);
    let last_seen = state.db.touch_last_seen(account.id).ok();
    state.hub.broadcast_gm(&GmWsMessage::PlayerPresence {
        account_id: account.id,
        online: remaining > 0,
        active_connections: remaining,
        last_seen_at: last_seen,
    });
}

fn broadcast_player_state_change(
    state: &AppState,
    account: &AccountRecord,
    conn_id: u64,
    rev: u64,
    updated_at: i64,
    engine: &game_core::GameEngine,
) {
    state.hub.send_to_other_player_conns(
        account.id,
        conn_id,
        &ServerWsMessage::CharacterSync {
            rev,
            state: Box::new(engine.clone()),
        },
    );
    let active_connections = state.hub.player_connection_count(account.id);
    let summary = GmCharacterSummary::from_engine(
        account.id,
        account.username.clone(),
        engine,
        rev,
        active_connections > 0,
        active_connections,
        Some(updated_at),
        updated_at,
    );
    state.hub.broadcast_gm(&GmWsMessage::PlayerUpdated {
        player: summary,
    });
}

fn send_wagon_error_and_resync(
    state: &AppState,
    account_id: i64,
    conn_id: u64,
    request_id: Option<u64>,
    message: String,
) {
    state.hub.send_to_player_conn(
        account_id,
        conn_id,
        &ServerWsMessage::Error {
            message,
            request_id,
        },
    );
    if let Ok(wagon) = state.db.load_wagon() {
        state
            .hub
            .send_to_player_conn(account_id, conn_id, &ServerWsMessage::WagonSync { wagon });
    }
}

fn handle_player_text_message(
    state: &AppState,
    account: &AccountRecord,
    conn_id: u64,
    text: &str,
) {
    let msg: ClientWsMessage = match serde_json::from_str(text) {
        Ok(m) => m,
        Err(e) => {
            warn!(account = %account.username, error = %e, "Invalid WS payload from player");
            state.hub.send_to_player_conn(
                account.id,
                conn_id,
                &ServerWsMessage::Error {
                    message: format!("Nieprawidłowy komunikat WS: {e}"),
                    request_id: None,
                },
            );
            return;
        }
    };

    match msg {
        ClientWsMessage::Ping => {
            state
                .hub
                .send_to_player_conn(account.id, conn_id, &ServerWsMessage::Pong);
        }
        ClientWsMessage::SaveSnapshot {
            base_rev: _,
            state: engine,
        } => match state.db.save_character_snapshot(account.id, &engine) {
            Ok((rev, updated_at)) => {
                state.hub.send_to_player_conn(
                    account.id,
                    conn_id,
                    &ServerWsMessage::SnapshotSaved { rev },
                );
                broadcast_player_state_change(state, account, conn_id, rev, updated_at, &engine);
            }
            Err(e) => {
                error!(account = %account.username, error = %e, "Failed saving character snapshot");
                state.hub.send_to_player_conn(
                    account.id,
                    conn_id,
                    &ServerWsMessage::Error {
                        message: format!("Błąd zapisu postaci: {e}"),
                        request_id: None,
                    },
                );
            }
        },
        ClientWsMessage::WagonAction {
            command,
            expected_rev,
        } => match state.db.apply_wagon_command(command, expected_rev) {
            Ok(wagon) => state.hub.broadcast_wagon(&wagon),
            Err(e) => send_wagon_error_and_resync(
                state,
                account.id,
                conn_id,
                None,
                format!("Wóz: {e}"),
            ),
        },
        ClientWsMessage::WagonDeposit {
            request_id,
            local_item_id,
            player_state,
            anchor_id,
            after,
        } => match state.db.deposit_item_atomic(
            account.id,
            local_item_id,
            player_state.map(|b| *b),
            anchor_id,
            after,
        ) {
            Ok(res) => {
                state.hub.send_to_player_conn(
                    account.id,
                    conn_id,
                    &ServerWsMessage::WagonDepositAck {
                        request_id,
                        local_item_id,
                        character_rev: res.character_rev,
                        state: Box::new(res.engine.clone()),
                    },
                );
                state.hub.broadcast_wagon(&res.wagon);
                broadcast_player_state_change(
                    state,
                    account,
                    conn_id,
                    res.character_rev,
                    res.updated_at,
                    &res.engine,
                );
            }
            Err(e) => send_wagon_error_and_resync(
                state,
                account.id,
                conn_id,
                Some(request_id),
                format!("Nie udało się przenieść do Wozu: {e}"),
            ),
        },
        ClientWsMessage::WagonWithdraw {
            request_id,
            wagon_item_id,
            destination,
            player_state,
            anchor_id,
            after,
        } => match state.db.withdraw_item_atomic(
            account.id,
            wagon_item_id,
            destination,
            player_state.map(|b| *b),
            anchor_id,
            after,
        ) {
            Ok(res) => {
                state.hub.send_to_player_conn(
                    account.id,
                    conn_id,
                    &ServerWsMessage::WagonWithdrawAck {
                        request_id,
                        item: Box::new(res.item),
                        destination,
                        character_rev: res.character_rev,
                        state: Box::new(res.engine.clone()),
                    },
                );
                state.hub.broadcast_wagon(&res.wagon);
                broadcast_player_state_change(
                    state,
                    account,
                    conn_id,
                    res.character_rev,
                    res.updated_at,
                    &res.engine,
                );
            }
            Err(e) => send_wagon_error_and_resync(
                state,
                account.id,
                conn_id,
                Some(request_id),
                format!("Nie udało się zabrać z Wozu: {e}"),
            ),
        },
    }
}

async fn ws_gm(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    validate_ws_origin(&state, &headers)?;
    let _gm = require_gm(&state, &headers)?;
    Ok(ws
        .max_message_size(MAX_PAYLOAD_BYTES)
        .max_frame_size(MAX_PAYLOAD_BYTES)
        .on_upgrade(move |socket| handle_gm_socket(socket, state)))
}

async fn handle_gm_socket(socket: WebSocket, state: AppState) {
    let (mut ws_tx, mut ws_rx) = socket.split();
    let (conn_id, mut rx) = state.hub.register_gm();

    // Build and push InitialState immediately to this GM client.
    let init_payload = match (state.db.list_all_player_characters(), state.db.load_wagon()) {
        (Ok(chars), Ok(wagon)) => {
            let players = chars
                .into_iter()
                .map(|(acc, rev, engine, updated_at)| {
                    let active_connections = state.hub.player_connection_count(acc.id);
                    GmCharacterSummary::from_engine(
                        acc.id,
                        acc.username,
                        &engine,
                        rev,
                        active_connections > 0,
                        active_connections,
                        acc.last_seen_at,
                        updated_at,
                    )
                })
                .collect();
            serde_json::to_string(&GmWsMessage::InitialState { players, wagon }).ok()
        }
        (Err(e), _) | (_, Err(e)) => {
            error!(error = %e, "Failed loading GM initial state");
            None
        }
    };

    let send_task = tokio::spawn(async move {
        if let Some(first) = init_payload
            && ws_tx.send(Message::Text(first.into())).await.is_err()
        {
            return;
        }
        while let Some(payload) = rx.recv().await {
            if ws_tx.send(Message::Text(payload.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(frame)) = ws_rx.next().await {
        if matches!(frame, Message::Close(_)) {
            break;
        }
    }

    send_task.abort();
    state.hub.unregister_gm(conn_id);
}
