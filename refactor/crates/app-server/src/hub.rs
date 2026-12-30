use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use game_core::{GmWsMessage, RollEntry, ServerWsMessage, WagonState};
use tokio::sync::mpsc;

type TextTx = mpsc::UnboundedSender<String>;
pub type TextRx = mpsc::UnboundedReceiver<String>;

/// How many recent Roll20 rolls are kept in memory and shown to players.
pub const MAX_RECENT_ROLLS: usize = 20;
/// Upper bound of remembered roll ids (de-dup across Roll20 page reloads); cleared when exceeded.
const MAX_SEEN_ROLL_IDS: usize = 10_000;

#[derive(Default)]
struct HubInner {
    players: HashMap<i64, Vec<(u64, TextTx)>>,
    gms: Vec<(u64, TextTx)>,
    rolls: VecDeque<RollEntry>,
    seen_roll_ids: HashSet<String>,
}

/// Live in-memory registry of connected Player and GM WebSockets.
#[derive(Clone, Default)]
pub struct Hub {
    inner: Arc<RwLock<HubInner>>,
    next_conn_id: Arc<AtomicU64>,
}

impl Hub {
    pub fn new() -> Self {
        Self::default()
    }

    fn alloc_id(&self) -> u64 {
        self.next_conn_id.fetch_add(1, Ordering::Relaxed).saturating_add(1)
    }

    pub fn register_player(&self, account_id: i64) -> (u64, TextRx, usize) {
        let conn_id = self.alloc_id();
        let (tx, rx) = mpsc::unbounded_channel();
        let count = if let Ok(mut guard) = self.inner.write() {
            let list = guard.players.entry(account_id).or_default();
            list.push((conn_id, tx));
            list.len()
        } else {
            1
        };
        (conn_id, rx, count)
    }

    pub fn unregister_player(&self, account_id: i64, conn_id: u64) -> usize {
        if let Ok(mut guard) = self.inner.write()
            && let Some(list) = guard.players.get_mut(&account_id)
        {
            list.retain(|(id, _)| *id != conn_id);
            let remaining = list.len();
            if remaining == 0 {
                guard.players.remove(&account_id);
            }
            return remaining;
        }
        0
    }

    pub fn player_connection_count(&self, account_id: i64) -> usize {
        self.inner
            .read()
            .ok()
            .and_then(|g| g.players.get(&account_id).map(Vec::len))
            .unwrap_or(0)
    }

    pub fn register_gm(&self) -> (u64, TextRx) {
        let conn_id = self.alloc_id();
        let (tx, rx) = mpsc::unbounded_channel();
        if let Ok(mut guard) = self.inner.write() {
            guard.gms.push((conn_id, tx));
        }
        (conn_id, rx)
    }

    pub fn unregister_gm(&self, conn_id: u64) {
        if let Ok(mut guard) = self.inner.write() {
            guard.gms.retain(|(id, _)| *id != conn_id);
        }
    }

    pub fn send_to_player_conn(&self, account_id: i64, conn_id: u64, msg: &ServerWsMessage) {
        let Ok(payload) = serde_json::to_string(msg) else {
            return;
        };
        if let Ok(guard) = self.inner.read()
            && let Some(list) = guard.players.get(&account_id)
            && let Some((_, tx)) = list.iter().find(|(id, _)| *id == conn_id)
        {
            let _ = tx.send(payload);
        }
    }

    pub fn send_to_other_player_conns(
        &self,
        account_id: i64,
        exclude_conn_id: u64,
        msg: &ServerWsMessage,
    ) {
        let Ok(payload) = serde_json::to_string(msg) else {
            return;
        };
        if let Ok(guard) = self.inner.read()
            && let Some(list) = guard.players.get(&account_id)
        {
            for (id, tx) in list {
                if *id != exclude_conn_id {
                    let _ = tx.send(payload.clone());
                }
            }
        }
    }

    /// Notify all active WebSockets of `account_id` to log out immediately and drop their channels.
    pub fn kick_player(&self, account_id: i64, reason: impl Into<String>) {
        let msg = ServerWsMessage::ForceLogout {
            reason: reason.into(),
        };
        let payload = serde_json::to_string(&msg).ok();
        if let Ok(mut guard) = self.inner.write()
            && let Some(list) = guard.players.remove(&account_id)
            && let Some(p) = payload
        {
            for (_, tx) in list {
                let _ = tx.send(p.clone());
            }
        }
    }

    pub fn broadcast_gm(&self, msg: &GmWsMessage) {
        let Ok(payload) = serde_json::to_string(msg) else {
            return;
        };
        if let Ok(guard) = self.inner.read() {
            for (_, tx) in &guard.gms {
                let _ = tx.send(payload.clone());
            }
        }
    }

    pub fn broadcast_wagon(&self, wagon: &WagonState) {
        let player_payload = serde_json::to_string(&ServerWsMessage::WagonSync {
            wagon: wagon.clone(),
        })
        .ok();
        let gm_payload = serde_json::to_string(&GmWsMessage::WagonSync {
            wagon: wagon.clone(),
        })
        .ok();

        if let Ok(guard) = self.inner.read() {
            if let Some(p) = player_payload {
                for list in guard.players.values() {
                    for (_, tx) in list {
                        let _ = tx.send(p.clone());
                    }
                }
            }
            if let Some(g) = gm_payload {
                for (_, tx) in &guard.gms {
                    let _ = tx.send(g.clone());
                }
            }
        }
    }

    /// Snapshot of the most recent Roll20 rolls (oldest first).
    pub fn recent_rolls(&self) -> Vec<RollEntry> {
        self.inner
            .read()
            .map(|g| g.rolls.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Append new (not yet seen) rolls, keep the last [`MAX_RECENT_ROLLS`], and push the
    /// updated feed to every connected player. Returns how many rolls were new.
    pub fn push_rolls(&self, incoming: Vec<RollEntry>) -> usize {
        let mut added = 0;
        let snapshot = {
            let Ok(mut guard) = self.inner.write() else {
                return 0;
            };
            if guard.seen_roll_ids.len() > MAX_SEEN_ROLL_IDS {
                let keep: HashSet<String> = guard.rolls.iter().map(|r| r.id.clone()).collect();
                guard.seen_roll_ids = keep;
            }
            for roll in incoming {
                if guard.seen_roll_ids.insert(roll.id.clone()) {
                    guard.rolls.push_back(roll);
                    added += 1;
                }
            }
            while guard.rolls.len() > MAX_RECENT_ROLLS {
                guard.rolls.pop_front();
            }
            if added == 0 {
                return 0;
            }
            guard.rolls.iter().cloned().collect::<Vec<_>>()
        };

        let Ok(payload) = serde_json::to_string(&ServerWsMessage::RollFeed { rolls: snapshot })
        else {
            return added;
        };
        if let Ok(guard) = self.inner.read() {
            for list in guard.players.values() {
                for (_, tx) in list {
                    let _ = tx.send(payload.clone());
                }
            }
        }
        added
    }
}
