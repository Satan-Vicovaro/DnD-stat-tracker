use game_core::{
    Character, CharacterStatsSnapshot, DomainEvent, GameCommand, GameEngine, Modifier,
    StatBreakdown, StatKey,
};
use serde::{Deserialize, Serialize};

/// Non-mutating query / assertion requests supported in `--json` headless mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum JsonQuery {
    Snapshot,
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

/// Any single NDJSON line accepted in `--json` mode: either a query or a [`GameCommand`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum JsonRequest {
    Query(JsonQuery),
    Command(GameCommand),
}

/// Structured NDJSON response emitted for each input line in `--json` mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    pub actual: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<i32>,
}

impl JsonResponse {
    fn err(msg: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: Some(msg.into()),
            events: None,
            character: None,
            snapshot: None,
            breakdown: None,
            modifiers: None,
            actual: None,
            expected: None,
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
                ok: true,
                error: None,
                events: None,
                character: Some(engine.character.clone()),
                snapshot: Some(engine.snapshot()),
                breakdown: None,
                modifiers: None,
                actual: None,
                expected: None,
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
                    ok: true,
                    error: None,
                    events: None,
                    character: None,
                    snapshot: None,
                    breakdown: Some(breakdown),
                    modifiers: None,
                    actual: None,
                    expected: None,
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
                        ok: true,
                        error: None,
                        events: None,
                        character: None,
                        snapshot: None,
                        breakdown: None,
                        modifiers: None,
                        actual: Some(actual),
                        expected: Some(expected),
                    }
                } else {
                    JsonResponse {
                        ok: false,
                        error: Some(format!(
                            "assertion failed for {stat:?}: expected {expected}, got {actual}"
                        )),
                        events: None,
                        character: None,
                        snapshot: None,
                        breakdown: None,
                        modifiers: None,
                        actual: Some(actual),
                        expected: Some(expected),
                    }
                }
            }
            JsonQuery::AssertUnspent { expected } => {
                let actual = engine.character.unspent_stat_points(&engine.rules);
                if actual == expected {
                    JsonResponse {
                        ok: true,
                        error: None,
                        events: None,
                        character: None,
                        snapshot: None,
                        breakdown: None,
                        modifiers: None,
                        actual: Some(actual),
                        expected: Some(expected),
                    }
                } else {
                    JsonResponse {
                        ok: false,
                        error: Some(format!(
                            "assertion failed for unspent_stat_points: expected {expected}, got {actual}"
                        )),
                        events: None,
                        character: None,
                        snapshot: None,
                        breakdown: None,
                        modifiers: None,
                        actual: Some(actual),
                        expected: Some(expected),
                    }
                }
            }
            JsonQuery::ListModifiers => JsonResponse {
                ok: true,
                error: None,
                events: None,
                character: None,
                snapshot: None,
                breakdown: None,
                modifiers: Some(engine.custom_modifiers.clone()),
                actual: None,
                expected: None,
            },
        },
        JsonRequest::Command(cmd) => match engine.apply(cmd) {
            Ok(events) => JsonResponse {
                ok: true,
                error: None,
                events: Some(events),
                character: None,
                snapshot: Some(engine.snapshot()),
                breakdown: None,
                modifiers: None,
                actual: None,
                expected: None,
            },
            Err(err) => JsonResponse::err(err.to_string()),
        },
    }
}
