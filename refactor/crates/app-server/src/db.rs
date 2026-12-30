use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use game_core::{
    AccountRole, GameCommand, GameEngine, GameError, InventoryItem, ItemLocation, WagonCommand,
    WagonState,
};
use rand::RngCore;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params, types::ValueRef};
use serde::Serialize;

pub const SESSION_TTL_SECS: i64 = 30 * 24 * 60 * 60;
const DEFAULT_MAX_QUERY_ROWS: usize = 500;
const MAX_BROWSE_PAGE_SIZE: usize = 200;
const MIN_USERNAME_LEN: usize = 2;
const MIN_PASSWORD_LEN: usize = 4;
const WRITE_BUSY_TIMEOUT_MS: i64 = 5000;
const READONLY_BUSY_TIMEOUT_MS: i64 = 3000;

#[derive(Debug)]
pub enum DbError {
    Sqlite(rusqlite::Error),
    Serde(serde_json::Error),
    Io(std::io::Error),
    Game(GameError),
    NotFound(String),
    Conflict(String),
    InvalidInput(String),
    Forbidden(String),
    Internal(String),
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::Sqlite(e) => write!(f, "SQLite error: {e}"),
            DbError::Serde(e) => write!(f, "JSON error: {e}"),
            DbError::Io(e) => write!(f, "I/O error: {e}"),
            DbError::Game(e) => write!(f, "{e}"),
            DbError::NotFound(m)
            | DbError::Conflict(m)
            | DbError::InvalidInput(m)
            | DbError::Forbidden(m)
            | DbError::Internal(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<rusqlite::Error> for DbError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

impl From<serde_json::Error> for DbError {
    fn from(value: serde_json::Error) -> Self {
        Self::Serde(value)
    }
}

impl From<std::io::Error> for DbError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<GameError> for DbError {
    fn from(value: GameError) -> Self {
        Self::Game(value)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountRecord {
    pub id: i64,
    pub username: String,
    pub role: AccountRole,
    pub character_name: Option<String>,
    pub created_at: i64,
    pub last_seen_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TableColumnInfo {
    pub name: String,
    pub col_type: String,
    pub not_null: bool,
    pub pk: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TableInfo {
    pub name: String,
    pub row_count: i64,
    pub columns: Vec<TableColumnInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TableBrowseResult {
    pub table: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub total_rows: i64,
    pub page: usize,
    pub page_size: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SqlQueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub row_count: usize,
    pub truncated: bool,
    pub elapsed_ms: f64,
}

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
    path: PathBuf,
}

pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn hash_password(password: &str) -> Result<String, DbError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| DbError::Internal(format!("Błąd hashowania hasła: {e}")))
}

fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

fn generate_session_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    let mut hex = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

fn sqlite_val_to_json(val: ValueRef<'_>) -> serde_json::Value {
    match val {
        ValueRef::Null => serde_json::Value::Null,
        ValueRef::Integer(i) => serde_json::Value::from(i),
        ValueRef::Real(f) => serde_json::Number::from_f64(f)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null),
        ValueRef::Text(bytes) => serde_json::Value::String(String::from_utf8_lossy(bytes).into_owned()),
        ValueRef::Blob(bytes) => serde_json::Value::String(format!("<BLOB {} bytes>", bytes.len())),
    }
}

fn quote_ident(ident: &str) -> String {
    format!("\"{}\"", ident.replace('"', "\"\""))
}

struct AuthRow {
    id: i64,
    username: String,
    password_hash: String,
    role: String,
    character_name: Option<String>,
    created_at: i64,
}

struct SessionRow {
    id: i64,
    username: String,
    role: String,
    character_name: Option<String>,
    created_at: i64,
    last_seen_at: Option<i64>,
    expires_at: i64,
}

pub struct AtomicDepositResult {
    pub character_rev: u64,
    pub updated_at: i64,
    pub engine: GameEngine,
    pub wagon: WagonState,
}

pub struct AtomicWithdrawResult {
    pub item: InventoryItem,
    pub character_rev: u64,
    pub updated_at: i64,
    pub engine: GameEngine,
    pub wagon: WagonState,
}

impl Database {
    /// Open (or create) the SQLite database at `path`, enable WAL mode and foreign keys,
    /// and run idempotent schema migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(&path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "busy_timeout", WRITE_BUSY_TIMEOUT_MS)?;

        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS accounts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                username TEXT NOT NULL UNIQUE COLLATE NOCASE,
                password_hash TEXT NOT NULL,
                role TEXT NOT NULL CHECK(role IN ('player', 'gm')),
                created_at INTEGER NOT NULL,
                last_seen_at INTEGER
            );

            CREATE TABLE IF NOT EXISTS sessions (
                token TEXT PRIMARY KEY,
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                created_at INTEGER NOT NULL,
                expires_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_sessions_account_id ON sessions(account_id);

            CREATE TABLE IF NOT EXISTS characters (
                account_id INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
                character_name TEXT NOT NULL,
                rev INTEGER NOT NULL DEFAULT 1,
                state_json TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS wagon (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                max_space REAL,
                next_item_id INTEGER NOT NULL DEFAULT 1,
                rev INTEGER NOT NULL DEFAULT 1,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS wagon_items (
                id INTEGER PRIMARY KEY,
                sort_order INTEGER NOT NULL,
                name TEXT NOT NULL,
                category TEXT NOT NULL,
                quantity INTEGER NOT NULL,
                space_taken REAL NOT NULL,
                item_json TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_wagon_items_sort ON wagon_items(sort_order);
            "#,
        )?;

        let now = now_epoch();
        conn.execute(
            "INSERT OR IGNORE INTO wagon (id, max_space, next_item_id, rev, updated_at) VALUES (1, NULL, 1, 1, ?1)",
            params![now],
        )?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            path,
        })
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>, DbError> {
        self.conn
            .lock()
            .map_err(|_| DbError::Internal("Database mutex poisoned".to_string()))
    }

    /// Ensure at least one GM account exists. If none exists, create one with the given credentials.
    pub fn ensure_seed_gm(&self, username: &str, password: &str) -> Result<bool, DbError> {
        let conn = self.lock_conn()?;
        let gm_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM accounts WHERE role = 'gm'", [], |r| r.get(0))?;
        if gm_count > 0 {
            return Ok(false);
        }

        let trimmed = username.trim();
        if trimmed.is_empty() || password.is_empty() {
            return Err(DbError::InvalidInput(
                "GM username and password cannot be empty".to_string(),
            ));
        }

        let hash = hash_password(password)?;
        let now = now_epoch();
        conn.execute(
            "INSERT INTO accounts (username, password_hash, role, created_at) VALUES (?1, ?2, 'gm', ?3)",
            params![trimmed, hash, now],
        )?;
        Ok(true)
    }

    /// Verify username & password, create a persistent session token, and return `(account, token)`.
    pub fn authenticate(&self, username: &str, password: &str) -> Result<Option<(AccountRecord, String)>, DbError> {
        let trimmed = username.trim();
        if trimmed.is_empty() || password.is_empty() {
            return Ok(None);
        }

        let conn = self.lock_conn()?;
        let row: Option<AuthRow> = conn
            .query_row(
                r#"
                SELECT a.id, a.username, a.password_hash, a.role, c.character_name, a.created_at
                FROM accounts a
                LEFT JOIN characters c ON c.account_id = a.id
                WHERE a.username = ?1
                "#,
                params![trimmed],
                |r| {
                    Ok(AuthRow {
                        id: r.get(0)?,
                        username: r.get(1)?,
                        password_hash: r.get(2)?,
                        role: r.get(3)?,
                        character_name: r.get(4)?,
                        created_at: r.get(5)?,
                    })
                },
            )
            .optional()?;

        let Some(auth) = row else {
            return Ok(None);
        };

        if !verify_password(password, &auth.password_hash) {
            return Ok(None);
        }

        let Some(role) = AccountRole::parse(&auth.role) else {
            return Err(DbError::Internal(format!("Invalid role in DB: {}", auth.role)));
        };

        let now = now_epoch();
        let token = generate_session_token();
        let expires_at = now.saturating_add(SESSION_TTL_SECS);
        conn.execute(
            "INSERT INTO sessions (token, account_id, created_at, expires_at) VALUES (?1, ?2, ?3, ?4)",
            params![token, auth.id, now, expires_at],
        )?;
        conn.execute(
            "UPDATE accounts SET last_seen_at = ?1 WHERE id = ?2",
            params![now, auth.id],
        )?;

        Ok(Some((
            AccountRecord {
                id: auth.id,
                username: auth.username,
                role,
                character_name: auth.character_name,
                created_at: auth.created_at,
                last_seen_at: Some(now),
            },
            token,
        )))
    }

    /// Look up a valid, non-expired session token and return the owning [`AccountRecord`].
    pub fn get_session_account(&self, token: &str) -> Result<Option<AccountRecord>, DbError> {
        let now = now_epoch();
        let conn = self.lock_conn()?;
        let row: Option<SessionRow> = conn
            .query_row(
                r#"
                SELECT a.id, a.username, a.role, c.character_name, a.created_at, a.last_seen_at, s.expires_at
                FROM sessions s
                JOIN accounts a ON a.id = s.account_id
                LEFT JOIN characters c ON c.account_id = a.id
                WHERE s.token = ?1
                "#,
                params![token],
                |r| {
                    Ok(SessionRow {
                        id: r.get(0)?,
                        username: r.get(1)?,
                        role: r.get(2)?,
                        character_name: r.get(3)?,
                        created_at: r.get(4)?,
                        last_seen_at: r.get(5)?,
                        expires_at: r.get(6)?,
                    })
                },
            )
            .optional()?;

        let Some(sess) = row else {
            return Ok(None);
        };

        if sess.expires_at < now {
            let _ = conn.execute("DELETE FROM sessions WHERE token = ?1", params![token]);
            return Ok(None);
        }

        let Some(role) = AccountRole::parse(&sess.role) else {
            return Ok(None);
        };

        Ok(Some(AccountRecord {
            id: sess.id,
            username: sess.username,
            role,
            character_name: sess.character_name,
            created_at: sess.created_at,
            last_seen_at: sess.last_seen_at,
        }))
    }

    pub fn delete_session(&self, token: &str) -> Result<(), DbError> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM sessions WHERE token = ?1", params![token])?;
        Ok(())
    }

    pub fn touch_last_seen(&self, account_id: i64) -> Result<i64, DbError> {
        let now = now_epoch();
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE accounts SET last_seen_at = ?1 WHERE id = ?2",
            params![now, account_id],
        )?;
        Ok(now)
    }

    /// List all accounts (players & GMs) ordered by role and username.
    pub fn list_accounts(&self) -> Result<Vec<AccountRecord>, DbError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            r#"
            SELECT a.id, a.username, a.role, c.character_name, a.created_at, a.last_seen_at
            FROM accounts a
            LEFT JOIN characters c ON c.account_id = a.id
            ORDER BY CASE a.role WHEN 'gm' THEN 0 ELSE 1 END, LOWER(a.username)
            "#,
        )?;
        let rows = stmt.query_map([], |r| {
            let role_str: String = r.get(2)?;
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                role_str,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, Option<i64>>(5)?,
            ))
        })?;

        let mut out = Vec::new();
        for item in rows {
            let (id, username, role_str, character_name, created_at, last_seen_at) = item?;
            let role = AccountRole::parse(&role_str).unwrap_or(AccountRole::Player);
            out.push(AccountRecord {
                id,
                username,
                role,
                character_name,
                created_at,
                last_seen_at,
            });
        }
        Ok(out)
    }

    /// Create a new 1:1 player account + initial [`GameEngine`] character in a single transaction.
    pub fn create_player_account(
        &self,
        username: &str,
        password: &str,
        character_name: Option<&str>,
    ) -> Result<(AccountRecord, GameEngine, i64), DbError> {
        let uname = username.trim();
        if uname.len() < MIN_USERNAME_LEN {
            return Err(DbError::InvalidInput(format!(
                "Nazwa użytkownika musi mieć co najmniej {MIN_USERNAME_LEN} znaki."
            )));
        }
        if password.len() < MIN_PASSWORD_LEN {
            return Err(DbError::InvalidInput(format!(
                "Hasło musi mieć co najmniej {MIN_PASSWORD_LEN} znaki."
            )));
        }
        let char_name = character_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(uname);

        let hash = hash_password(password)?;
        let engine = GameEngine::new(char_name);
        let state_json = serde_json::to_string(&engine)?;
        let now = now_epoch();

        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;

        let exists: i64 = tx.query_row(
            "SELECT COUNT(*) FROM accounts WHERE username = ?1",
            params![uname],
            |r| r.get(0),
        )?;
        if exists > 0 {
            return Err(DbError::Conflict(format!(
                "Konto o nazwie '{uname}' już istnieje."
            )));
        }

        tx.execute(
            "INSERT INTO accounts (username, password_hash, role, created_at) VALUES (?1, ?2, 'player', ?3)",
            params![uname, hash, now],
        )?;
        let account_id = tx.last_insert_rowid();

        tx.execute(
            "INSERT INTO characters (account_id, character_name, rev, state_json, updated_at) VALUES (?1, ?2, 1, ?3, ?4)",
            params![account_id, char_name, state_json, now],
        )?;

        tx.commit()?;

        Ok((
            AccountRecord {
                id: account_id,
                username: uname.to_string(),
                role: AccountRole::Player,
                character_name: Some(char_name.to_string()),
                created_at: now,
                last_seen_at: None,
            },
            engine,
            now,
        ))
    }

    /// Reset an account's password and revoke all active sessions for that account.
    pub fn reset_password(&self, account_id: i64, new_password: &str) -> Result<String, DbError> {
        if new_password.len() < MIN_PASSWORD_LEN {
            return Err(DbError::InvalidInput(format!(
                "Nowe hasło musi mieć co najmniej {MIN_PASSWORD_LEN} znaki."
            )));
        }
        let hash = hash_password(new_password)?;
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;

        let username: Option<String> = tx
            .query_row(
                "SELECT username FROM accounts WHERE id = ?1",
                params![account_id],
                |r| r.get(0),
            )
            .optional()?;
        let Some(username) = username else {
            return Err(DbError::NotFound(format!("Konto #{account_id} nie istnieje.")));
        };

        tx.execute(
            "UPDATE accounts SET password_hash = ?1 WHERE id = ?2",
            params![hash, account_id],
        )?;
        tx.execute(
            "DELETE FROM sessions WHERE account_id = ?1",
            params![account_id],
        )?;
        tx.commit()?;
        Ok(username)
    }

    /// Delete an account (cascading its sessions and character). Prevents deleting self or GM accounts.
    pub fn delete_account(&self, account_id: i64, acting_gm_id: i64) -> Result<String, DbError> {
        if account_id == acting_gm_id {
            return Err(DbError::Forbidden(
                "Nie możesz usunąć własnego konta GM.".to_string(),
            ));
        }

        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;

        let row: Option<(String, String)> = tx
            .query_row(
                "SELECT username, role FROM accounts WHERE id = ?1",
                params![account_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((username, role)) = row else {
            return Err(DbError::NotFound(format!("Konto #{account_id} nie istnieje.")));
        };

        if role == "gm" {
            let gm_count: i64 =
                tx.query_row("SELECT COUNT(*) FROM accounts WHERE role = 'gm'", [], |r| {
                    r.get(0)
                })?;
            if gm_count <= 1 {
                return Err(DbError::Forbidden(
                    "Nie można usunąć ostatniego konta GM.".to_string(),
                ));
            }
        }

        tx.execute("DELETE FROM accounts WHERE id = ?1", params![account_id])?;
        tx.commit()?;
        Ok(username)
    }

    fn load_character_from_conn(
        conn: &Connection,
        account_id: i64,
    ) -> Result<(u64, GameEngine, i64), DbError> {
        let row: Option<(i64, String, i64)> = conn
            .query_row(
                "SELECT rev, state_json, updated_at FROM characters WHERE account_id = ?1",
                params![account_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((rev, json, updated_at)) = row else {
            return Err(DbError::NotFound(format!(
                "Brak postaci przypisanej do konta #{account_id}."
            )));
        };
        let engine: GameEngine = serde_json::from_str(&json)?;
        Ok((rev.max(1) as u64, engine, updated_at))
    }

    /// Load a player's character snapshot, rev, and updated_at timestamp.
    pub fn load_character(&self, account_id: i64) -> Result<(u64, GameEngine, i64), DbError> {
        let conn = self.lock_conn()?;
        Self::load_character_from_conn(&conn, account_id)
    }

    /// Save a player's latest character snapshot and bump its monotonic `rev`.
    pub fn save_character_snapshot(
        &self,
        account_id: i64,
        engine: &GameEngine,
    ) -> Result<(u64, i64), DbError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        let saved = Self::save_character_in_tx(&tx, account_id, engine)?;
        tx.commit()?;
        Ok(saved)
    }

    /// Load all player accounts + their latest character snapshots (for GM dashboard).
    pub fn list_all_player_characters(
        &self,
    ) -> Result<Vec<(AccountRecord, u64, GameEngine, i64)>, DbError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            r#"
            SELECT a.id, a.username, a.created_at, a.last_seen_at, c.character_name, c.rev, c.state_json, c.updated_at
            FROM accounts a
            JOIN characters c ON c.account_id = a.id
            WHERE a.role = 'player'
            ORDER BY LOWER(a.username)
            "#,
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, Option<i64>>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, i64>(7)?,
            ))
        })?;

        let mut out = Vec::new();
        for row in rows {
            let (id, username, created_at, last_seen_at, character_name, rev, json, updated_at) =
                row?;
            let engine: GameEngine = serde_json::from_str(&json)?;
            out.push((
                AccountRecord {
                    id,
                    username,
                    role: AccountRole::Player,
                    character_name: Some(character_name),
                    created_at,
                    last_seen_at,
                },
                rev.max(1) as u64,
                engine,
                updated_at,
            ));
        }
        Ok(out)
    }

    // --- Shared Wagon (Server-Authoritative, Atomic SQLite Transactions) ---

    fn load_wagon_from_conn(conn: &Connection) -> Result<WagonState, DbError> {
        let (max_space, next_item_id, rev): (Option<f64>, i64, i64) = conn.query_row(
            "SELECT max_space, next_item_id, rev FROM wagon WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;

        let mut stmt = conn.prepare(
            "SELECT item_json FROM wagon_items ORDER BY sort_order ASC, id ASC",
        )?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut items = Vec::new();
        for json in rows {
            let mut item: InventoryItem = serde_json::from_str(&json?)?;
            item.location = ItemLocation::Wagon;
            items.push(item);
        }

        Ok(WagonState {
            items,
            max_space,
            next_item_id: next_item_id.max(1) as u64,
            rev: rev.max(1) as u64,
        })
    }

    fn save_wagon_in_tx(tx: &rusqlite::Transaction<'_>, wagon: &WagonState) -> Result<(), DbError> {
        let now = now_epoch();
        tx.execute(
            "UPDATE wagon SET max_space = ?1, next_item_id = ?2, rev = ?3, updated_at = ?4 WHERE id = 1",
            params![wagon.max_space, wagon.next_item_id as i64, wagon.rev as i64, now],
        )?;
        tx.execute("DELETE FROM wagon_items", [])?;

        let mut stmt = tx.prepare(
            r#"
            INSERT INTO wagon_items (id, sort_order, name, category, quantity, space_taken, item_json, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
        )?;
        for (idx, item) in wagon.items.iter().enumerate() {
            let json = serde_json::to_string(item)?;
            stmt.execute(params![
                item.id as i64,
                idx as i64,
                item.name,
                item.category.display_name(),
                i64::from(item.quantity),
                item.total_space(),
                json,
                now
            ])?;
        }
        Ok(())
    }

    pub fn load_wagon(&self) -> Result<WagonState, DbError> {
        let conn = self.lock_conn()?;
        Self::load_wagon_from_conn(&conn)
    }

    /// Atomically replace the shared Wagon state (used by migration / admin import scripts).
    pub fn replace_wagon(&self, wagon: &WagonState) -> Result<(), DbError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        Self::save_wagon_in_tx(&tx, wagon)?;
        tx.commit()?;
        Ok(())
    }

    fn save_character_in_tx(
        tx: &rusqlite::Transaction<'_>,
        account_id: i64,
        engine: &GameEngine,
    ) -> Result<(u64, i64), DbError> {
        let state_json = serde_json::to_string(engine)?;
        let char_name = engine.character.name.trim();
        let now = now_epoch();

        let current_rev: Option<i64> = tx
            .query_row(
                "SELECT rev FROM characters WHERE account_id = ?1",
                params![account_id],
                |r| r.get(0),
            )
            .optional()?;

        let next_rev = current_rev.unwrap_or(0).saturating_add(1);
        if current_rev.is_some() {
            tx.execute(
                "UPDATE characters SET character_name = ?1, rev = ?2, state_json = ?3, updated_at = ?4 WHERE account_id = ?5",
                params![char_name, next_rev, state_json, now, account_id],
            )?;
        } else {
            tx.execute(
                "INSERT INTO characters (account_id, character_name, rev, state_json, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![account_id, char_name, next_rev, state_json, now],
            )?;
        }
        tx.execute(
            "UPDATE accounts SET last_seen_at = ?1 WHERE id = ?2",
            params![now, account_id],
        )?;
        Ok((next_rev as u64, now))
    }

    /// Execute a [`WagonCommand`] inside a SQLite transaction, enforcing optional optimistic
    /// concurrency (`expected_rev`) so stale concurrent edits cannot silently overwrite newer ones.
    pub fn apply_wagon_command(
        &self,
        cmd: WagonCommand,
        expected_rev: Option<u64>,
    ) -> Result<WagonState, DbError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        let mut wagon = Self::load_wagon_from_conn(&tx)?;
        if let Some(expected) = expected_rev
            && wagon.rev != expected
        {
            return Err(DbError::Conflict(
                "Ktoś właśnie zmienił ten przedmiot w Wozie. Odświeżono dane — spróbuj ponownie."
                    .to_string(),
            ));
        }
        wagon.apply(cmd)?;
        Self::save_wagon_in_tx(&tx, &wagon)?;
        tx.commit()?;
        Ok(wagon)
    }

    /// Atomically remove `local_item_id` from the player's character and insert it into the
    /// shared Wagon within a single SQLite transaction (impossible to clone or lose items).
    pub fn deposit_item_atomic(
        &self,
        account_id: i64,
        local_item_id: u64,
        player_state: Option<GameEngine>,
        anchor_id: Option<u64>,
        after: bool,
    ) -> Result<AtomicDepositResult, DbError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;

        let mut engine = match player_state {
            Some(state) => state,
            None => Self::load_character_from_conn(&tx, account_id)?.1,
        };

        let Some(item) = engine
            .inventory
            .iter()
            .find(|i| i.id == local_item_id)
            .cloned()
        else {
            return Err(DbError::NotFound(
                "Przedmiot nie istnieje w ekwipunku lub został już przeniesiony.".to_string(),
            ));
        };

        engine.apply(GameCommand::RemoveItem { id: local_item_id })?;
        let (character_rev, updated_at) = Self::save_character_in_tx(&tx, account_id, &engine)?;

        let mut wagon = Self::load_wagon_from_conn(&tx)?;
        wagon.deposit_item(item, anchor_id, after);
        Self::save_wagon_in_tx(&tx, &wagon)?;

        tx.commit()?;
        Ok(AtomicDepositResult {
            character_rev,
            updated_at,
            engine,
            wagon,
        })
    }

    /// Atomically remove `wagon_item_id` from the shared Wagon and insert it into the
    /// player's character within a single SQLite transaction (impossible to clone or lose items).
    pub fn withdraw_item_atomic(
        &self,
        account_id: i64,
        wagon_item_id: u64,
        destination: ItemLocation,
        player_state: Option<GameEngine>,
        anchor_id: Option<u64>,
        after: bool,
    ) -> Result<AtomicWithdrawResult, DbError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;

        let mut wagon = Self::load_wagon_from_conn(&tx)?;
        let item = wagon.withdraw_item(wagon_item_id)?;

        let mut engine = match player_state {
            Some(state) => state,
            None => Self::load_character_from_conn(&tx, account_id)?.1,
        };
        engine.receive_external_item(item.clone(), destination, anchor_id, after);

        let (character_rev, updated_at) = Self::save_character_in_tx(&tx, account_id, &engine)?;
        Self::save_wagon_in_tx(&tx, &wagon)?;

        tx.commit()?;
        Ok(AtomicWithdrawResult {
            item,
            character_rev,
            updated_at,
            engine,
            wagon,
        })
    }

    // --- GM SQLite Viewer (Option 4A: Read-Only Browser + SQL Console + Online Backup) ---

    fn open_readonly(&self) -> Result<Connection, DbError> {
        let conn = Connection::open_with_flags(
            &self.path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        conn.pragma_update(None, "query_only", "ON")?;
        conn.pragma_update(None, "busy_timeout", READONLY_BUSY_TIMEOUT_MS)?;
        Ok(conn)
    }

    pub fn list_tables(&self) -> Result<Vec<TableInfo>, DbError> {
        let conn = self.open_readonly()?;
        let mut stmt = conn.prepare(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )?;
        let table_names: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;

        let mut tables = Vec::with_capacity(table_names.len());
        for name in table_names {
            let quoted = quote_ident(&name);
            let row_count: i64 =
                conn.query_row(&format!("SELECT COUNT(*) FROM {quoted}"), [], |r| r.get(0))?;
            let mut col_stmt = conn.prepare(&format!("PRAGMA table_info({quoted})"))?;
            let columns = col_stmt
                .query_map([], |r| {
                    Ok(TableColumnInfo {
                        name: r.get(1)?,
                        col_type: r.get(2)?,
                        not_null: r.get::<_, i64>(3)? != 0,
                        pk: r.get::<_, i64>(5)? != 0,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            tables.push(TableInfo {
                name,
                row_count,
                columns,
            });
        }
        Ok(tables)
    }

    pub fn browse_table(
        &self,
        table: &str,
        page: usize,
        page_size: usize,
        search: Option<&str>,
        sort_col: Option<&str>,
        sort_desc: bool,
    ) -> Result<TableBrowseResult, DbError> {
        let tables = self.list_tables()?;
        let Some(info) = tables.into_iter().find(|t| t.name == table) else {
            return Err(DbError::NotFound(format!("Tabela '{table}' nie istnieje.")));
        };

        let col_names: Vec<String> = info.columns.iter().map(|c| c.name.clone()).collect();
        let page = page.max(1);
        let page_size = page_size.clamp(1, MAX_BROWSE_PAGE_SIZE);
        let offset = (page - 1) * page_size;
        let quoted_table = quote_ident(&info.name);

        let search_trimmed = search.map(str::trim).filter(|s| !s.is_empty());
        let where_clause = if search_trimmed.is_some() && !col_names.is_empty() {
            let parts: Vec<String> = col_names
                .iter()
                .map(|c| format!("CAST({} AS TEXT) LIKE ?1", quote_ident(c)))
                .collect();
            format!(" WHERE {}", parts.join(" OR "))
        } else {
            String::new()
        };

        let order_clause = if let Some(sc) = sort_col
            && col_names.iter().any(|c| c == sc)
        {
            let dir = if sort_desc { "DESC" } else { "ASC" };
            format!(" ORDER BY {} {dir}", quote_ident(sc))
        } else {
            String::new()
        };

        let conn = self.open_readonly()?;
        let count_sql = format!("SELECT COUNT(*) FROM {quoted_table}{where_clause}");
        let total_rows: i64 = if let Some(q) = search_trimmed {
            let pattern = format!("%{q}%");
            conn.query_row(&count_sql, params![pattern], |r| r.get(0))?
        } else {
            conn.query_row(&count_sql, [], |r| r.get(0))?
        };

        let select_cols = col_names
            .iter()
            .map(|c| quote_ident(c))
            .collect::<Vec<_>>()
            .join(", ");
        let data_sql = format!(
            "SELECT {select_cols} FROM {quoted_table}{where_clause}{order_clause} LIMIT {page_size} OFFSET {offset}"
        );
        let mut stmt = conn.prepare(&data_sql)?;
        let col_count = col_names.len();

        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<Vec<serde_json::Value>> {
            let mut vals = Vec::with_capacity(col_count);
            for i in 0..col_count {
                vals.push(sqlite_val_to_json(r.get_ref(i)?));
            }
            Ok(vals)
        };

        let rows: Vec<Vec<serde_json::Value>> = if let Some(q) = search_trimmed {
            let pattern = format!("%{q}%");
            stmt.query_map(params![pattern], map_row)?
                .collect::<Result<Vec<_>, _>>()?
        } else {
            stmt.query_map([], map_row)?
                .collect::<Result<Vec<_>, _>>()?
        };

        Ok(TableBrowseResult {
            table: info.name,
            columns: col_names,
            rows,
            total_rows,
            page,
            page_size,
        })
    }

    /// Run a strictly read-only SQL query (enforced by SQLite `OPEN_READ_ONLY` + `PRAGMA query_only = ON`).
    pub fn run_readonly_sql(&self, sql: &str) -> Result<SqlQueryResult, DbError> {
        let trimmed = sql.trim();
        if trimmed.is_empty() {
            return Err(DbError::InvalidInput("Zapytanie SQL jest puste.".to_string()));
        }

        let start = Instant::now();
        let conn = self.open_readonly()?;
        let mut stmt = conn.prepare(trimmed)?;
        let columns: Vec<String> = stmt.column_names().into_iter().map(str::to_string).collect();
        let col_count = columns.len();

        let mut raw_rows = stmt.query([])?;
        let mut rows = Vec::new();
        let mut truncated = false;
        while let Some(r) = raw_rows.next()? {
            if rows.len() >= DEFAULT_MAX_QUERY_ROWS {
                truncated = true;
                break;
            }
            let mut vals = Vec::with_capacity(col_count);
            for i in 0..col_count {
                vals.push(sqlite_val_to_json(r.get_ref(i)?));
            }
            rows.push(vals);
        }

        let elapsed_ms = (start.elapsed().as_secs_f64() * 1000.0 * 100.0).round() / 100.0;
        let row_count = rows.len();
        Ok(SqlQueryResult {
            columns,
            rows,
            row_count,
            truncated,
            elapsed_ms,
        })
    }

    /// Produce a consistent online `.sqlite` backup file using `VACUUM INTO`.
    pub fn backup_database_bytes(&self) -> Result<Vec<u8>, DbError> {
        let token = generate_session_token();
        let tmp_path = std::env::temp_dir().join(format!("gk_backup_{}.sqlite", &token[..16]));
        let tmp_str = tmp_path.to_string_lossy().to_string();

        {
            let conn = self.lock_conn()?;
            conn.execute("VACUUM INTO ?1", params![tmp_str])?;
        }

        let bytes = std::fs::read(&tmp_path);
        let _ = std::fs::remove_file(&tmp_path);
        Ok(bytes?)
    }
}
