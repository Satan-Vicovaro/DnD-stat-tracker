use serde::{Deserialize, Serialize};

use crate::economy::Wallet;
use crate::engine::GameEngine;
use crate::items::{InventoryItem, ItemLocation};
use crate::wagon::{WagonCommand, WagonState};

/// Account role governing entry routing and permissions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountRole {
    Player,
    Gm,
}

impl AccountRole {
    pub fn as_str(self) -> &'static str {
        match self {
            AccountRole::Player => "player",
            AccountRole::Gm => "gm",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "player" => Some(AccountRole::Player),
            "gm" => Some(AccountRole::Gm),
            _ => None,
        }
    }
}

/// Live computed summary of a player's character for the GM Dashboard.
/// Calculated server-side directly via [`GameEngine`] so formulas never drift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GmCharacterSummary {
    pub account_id: i64,
    pub username: String,
    pub character_name: String,
    pub level: u32,
    pub online: bool,
    pub active_connections: usize,
    pub last_seen_at: Option<i64>,
    pub updated_at: i64,
    pub rev: u64,
    pub hp_current: i32,
    pub hp_max: i32,
    pub armor_current: i32,
    pub armor_max: i32,
    pub armor_reduction: i32,
    pub armor_slots_used: u32,
    pub armor_slots_max: i32,
    pub ap_current: f64,
    pub ap_max: f64,
    pub mana_current: i32,
    pub mana_max: i32,
    pub mana_per_turn: i32,
    pub str_total: i32,
    pub dex_total: i32,
    pub wis_total: i32,
    pub cha_total: i32,
    pub defense: i32,
    pub stamina: i32,
    pub movement: i32,
    pub wallet: Wallet,
    pub active_statuses: Vec<String>,
    pub item_count: usize,
}

impl GmCharacterSummary {
    /// Build a live GM summary directly from a player's [`GameEngine`] snapshot.
    #[allow(clippy::too_many_arguments)]
    pub fn from_engine(
        account_id: i64,
        username: String,
        engine: &GameEngine,
        rev: u64,
        online: bool,
        active_connections: usize,
        last_seen_at: Option<i64>,
        updated_at: i64,
    ) -> Self {
        let stats = engine.snapshot();
        let armor = engine.armor_snapshot();
        let combat = engine.combat_snapshot();
        let active_statuses = engine
            .status_effects
            .iter()
            .filter(|s| s.active)
            .map(|s| s.title.clone())
            .collect();

        Self {
            account_id,
            username,
            character_name: engine.character.name.clone(),
            level: engine.character.level,
            online,
            active_connections,
            last_seen_at,
            updated_at,
            rev,
            hp_current: combat.base_current_hp,
            hp_max: combat.base_max_hp,
            armor_current: armor.armor_current_hp,
            armor_max: armor.armor_max_hp,
            armor_reduction: armor.total_reduction,
            armor_slots_used: armor.worn_slots,
            armor_slots_max: armor.max_slots,
            ap_current: combat.current_ap,
            ap_max: combat.max_ap,
            mana_current: combat.current_mana,
            mana_max: combat.max_mana,
            mana_per_turn: combat.mana_per_turn,
            str_total: stats.str.total,
            dex_total: stats.dex.total,
            wis_total: stats.wis.total,
            cha_total: stats.cha.total,
            defense: stats.defense.total,
            stamina: stats.max_stamina.total,
            movement: stats.movement.total,
            wallet: engine.wallet,
            active_statuses,
            item_count: engine.inventory.len(),
        }
    }
}

/// Messages sent from a logged-in Player Wasm client to the server over `/ws/player`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientWsMessage {
    /// Save the player's latest character snapshot (`GameEngine`) to SQLite and notify GMs.
    SaveSnapshot {
        base_rev: u64,
        state: Box<GameEngine>,
    },
    /// Execute an in-place operation on the shared Wagon (limit, split, merge, edit, reorder, etc.).
    WagonAction {
        command: WagonCommand,
        /// Optional optimistic-concurrency guard (used for edits to detect concurrent modifications).
        #[serde(default)]
        expected_rev: Option<u64>,
    },
    /// Atomically move an item from the player's inventory into the shared Wagon in one DB transaction.
    WagonDeposit {
        request_id: u64,
        local_item_id: u64,
        /// Latest player engine state (still containing `local_item_id`) so server updates both
        /// `characters` and `wagon_items` in a single atomic SQLite transaction.
        #[serde(default)]
        player_state: Option<Box<GameEngine>>,
        #[serde(default)]
        anchor_id: Option<u64>,
        #[serde(default)]
        after: bool,
    },
    /// Atomically withdraw an item from the shared Wagon into the player's inventory in one DB transaction.
    WagonWithdraw {
        request_id: u64,
        wagon_item_id: u64,
        destination: ItemLocation,
        /// Latest player engine state so server updates both `wagon_items` and `characters`
        /// in a single atomic SQLite transaction.
        #[serde(default)]
        player_state: Option<Box<GameEngine>>,
        #[serde(default)]
        anchor_id: Option<u64>,
        #[serde(default)]
        after: bool,
    },
    Ping,
}

/// A single die inside an external (Roll20) roll.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RollDie {
    pub sides: u32,
    pub value: i64,
    #[serde(default)]
    pub crit_success: bool,
    #[serde(default)]
    pub crit_fail: bool,
}

/// One dice roll scraped from the Roll20 chat by the userscript (`tools/roll20-rolls.user.js`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RollEntry {
    /// Roll20 `data-messageid` (unique, used for de-duplication).
    pub id: String,
    pub who: String,
    pub formula: String,
    pub total: f64,
    #[serde(default)]
    pub dice: Vec<RollDie>,
    /// Unix epoch seconds when the server received the roll (set server-side).
    #[serde(default)]
    pub received_at: i64,
}

/// Messages sent from the server to a Player Wasm client over `/ws/player`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerWsMessage {
    /// Sent immediately upon WebSocket connect with the player's saved character and shared Wagon.
    WelcomePlayer {
        username: String,
        rev: u64,
        state: Box<GameEngine>,
        wagon: WagonState,
    },
    /// Confirms the player's latest `SaveSnapshot` persisted to SQLite at `rev`.
    SnapshotSaved {
        rev: u64,
    },
    /// Syncs character state to another open tab belonging to the same player account.
    CharacterSync {
        rev: u64,
        state: Box<GameEngine>,
    },
    /// Broadcast whenever anyone modifies, deposits into, or withdraws from the shared Wagon.
    WagonSync {
        wagon: WagonState,
    },
    /// Confirms that `local_item_id` was atomically moved from the player's character into the shared Wagon.
    WagonDepositAck {
        request_id: u64,
        local_item_id: u64,
        character_rev: u64,
        state: Box<GameEngine>,
    },
    /// Delivers the atomically withdrawn Wagon item & committed character snapshot exclusively to the requesting player.
    WagonWithdrawAck {
        request_id: u64,
        item: Box<InventoryItem>,
        destination: ItemLocation,
        character_rev: u64,
        state: Box<GameEngine>,
    },
    /// Non-fatal error (e.g. another player already took or edited that Wagon item).
    Error {
        message: String,
        #[serde(default)]
        request_id: Option<u64>,
    },
    /// Sent when GM deletes the account or resets its password; client logs out cleanly.
    ForceLogout {
        reason: String,
    },
    /// Latest Roll20 dice rolls (oldest first). Rendered by the HTML host (`index.html`), not Wasm.
    RollFeed {
        rolls: Vec<RollEntry>,
    },
    Pong,
}

/// Messages sent from the server to GM dashboard clients over `/ws/gm`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GmWsMessage {
    InitialState {
        players: Vec<GmCharacterSummary>,
        wagon: WagonState,
    },
    PlayerUpdated {
        player: GmCharacterSummary,
    },
    PlayerPresence {
        account_id: i64,
        online: bool,
        active_connections: usize,
        last_seen_at: Option<i64>,
    },
    PlayerRemoved {
        account_id: i64,
    },
    WagonSync {
        wagon: WagonState,
    },
}
