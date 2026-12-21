use game_core::{
    ArmorSnapshot, Character, CharacterStatsSnapshot, DomainEvent, GameCommand, GameEngine,
    InventoryItem, InventorySpaceSnapshot, ItemTemplate, Modifier, ShopTab, StatBreakdown,
    StatKey, Wallet,
};
use serde::{Deserialize, Serialize};

/// Non-mutating query / assertion requests supported in `--json` headless mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum JsonQuery {
    Snapshot,
    Inventory,
    Armor,
    Shop {
        #[serde(default = "default_shop_tab")]
        tab: ShopTab,
        #[serde(default)]
        query: String,
    },
    Explain {
        stat: StatKey,
        #[serde(default)]
        for_derivatives: bool,
    },
    Assert {
        stat: StatKey,
        expected: i32,
        #[serde(default)]
        for_derivatives: bool,
    },
    AssertUnspent {
        expected: i32,
    },
    ListModifiers,
}

fn default_shop_tab() -> ShopTab {
    ShopTab::All
}

/// Any single NDJSON line accepted in `--json` mode: either a query or a [`GameCommand`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum JsonRequest {
    Query(JsonQuery),
    Command(GameCommand),
}

/// Structured NDJSON response emitted for each input line in `--json` mode.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct JsonResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<DomainEvent>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub character: Option<Character>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<CharacterStatsSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown: Option<StatBreakdown>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modifiers: Option<Vec<Modifier>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<Wallet>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inventory: Option<Vec<InventoryItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spaces: Option<InventorySpaceSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub armor: Option<ArmorSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shop: Option<Vec<ItemTemplate>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<i32>,
}

impl JsonResponse {
    fn ok_empty() -> Self {
        Self {
            ok: true,
            ..Self::default()
        }
    }

    fn err(msg: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: Some(msg.into()),
            ..Self::default()
        }
    }
}

/// Parse and execute a single JSON line against `engine`.
pub fn execute_json_line(engine: &mut GameEngine, line: &str) -> JsonResponse {
    let request = match serde_json::from_str::<JsonRequest>(line) {
        Ok(req) => req,
        Err(err) => return JsonResponse::err(format!("invalid JSON request: {err}")),
    };

    match request {
        JsonRequest::Query(query) => match query {
            JsonQuery::Snapshot => JsonResponse {
                character: Some(engine.character.clone()),
                snapshot: Some(engine.snapshot()),
                wallet: Some(engine.wallet),
                armor: Some(engine.armor_snapshot()),
                ..JsonResponse::ok_empty()
            },
            JsonQuery::Inventory => JsonResponse {
                wallet: Some(engine.wallet),
                inventory: Some(engine.inventory.clone()),
                spaces: Some(engine.inventory_spaces()),
                armor: Some(engine.armor_snapshot()),
                ..JsonResponse::ok_empty()
            },
            JsonQuery::Armor => JsonResponse {
                armor: Some(engine.armor_snapshot()),
                ..JsonResponse::ok_empty()
            },
            JsonQuery::Shop { tab, query } => JsonResponse {
                shop: Some(
                    engine
                        .shop_items(tab, &query)
                        .into_iter()
                        .cloned()
                        .collect(),
                ),
                ..JsonResponse::ok_empty()
            },
            JsonQuery::Explain {
                stat,
                for_derivatives,
            } => {
                let breakdown = if for_derivatives {
                    engine.stat_breakdown_for_derivatives(&stat)
                } else {
                    engine.stat_breakdown(&stat)
                };
                JsonResponse {
                    breakdown: Some(breakdown),
                    ..JsonResponse::ok_empty()
                }
            }
            JsonQuery::Assert {
                stat,
                expected,
                for_derivatives,
            } => {
                let actual = if for_derivatives {
                    engine.stat_total_for_derivatives(&stat)
                } else {
                    engine.stat_total(&stat)
                };
                if actual == expected {
                    JsonResponse {
                        actual: Some(actual),
                        expected: Some(expected),
                        ..JsonResponse::ok_empty()
                    }
                } else {
                    JsonResponse {
                        actual: Some(actual),
                        expected: Some(expected),
                        ..JsonResponse::err(format!(
                            "assertion failed for {stat:?}: expected {expected}, got {actual}"
                        ))
                    }
                }
            }
            JsonQuery::AssertUnspent { expected } => {
                let actual = engine.character.unspent_stat_points(&engine.rules);
                if actual == expected {
                    JsonResponse {
                        actual: Some(actual),
                        expected: Some(expected),
                        ..JsonResponse::ok_empty()
                    }
                } else {
                    JsonResponse {
                        actual: Some(actual),
                        expected: Some(expected),
                        ..JsonResponse::err(format!(
                            "assertion failed for unspent_stat_points: expected {expected}, got {actual}"
                        ))
                    }
                }
            }
            JsonQuery::ListModifiers => JsonResponse {
                modifiers: Some(engine.custom_modifiers.clone()),
                ..JsonResponse::ok_empty()
            },
        },
        JsonRequest::Command(cmd) => match engine.apply(cmd) {
            Ok(events) => JsonResponse {
                events: Some(events),
                snapshot: Some(engine.snapshot()),
                ..JsonResponse::ok_empty()
            },
            Err(err) => JsonResponse::err(err.to_string()),
        },
    }
}
