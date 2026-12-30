use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use app_server::{AppState, Database, Hub, LoginRateLimiter, MAX_PAYLOAD_BYTES, build_router};
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use futures_util::{SinkExt, StreamExt};
use game_core::{
    ClientWsMessage, GameCommand, GmWsMessage, ItemCategory, ItemDraft, ItemLocation,
    ServerWsMessage, WagonCommand,
};
use http_body_util::BodyExt;
use tokio_tungstenite::tungstenite::{Message as WsMsg, client::IntoClientRequest};
use tower::ServiceExt;

const TEST_ROLL_TOKEN: &str = "test-roll-token";

fn temp_db_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "gk_test_{label}_{}_{nanos}.sqlite",
        std::process::id()
    ))
}

fn setup_state(label: &str) -> (AppState, PathBuf) {
    let path = temp_db_path(label);
    let db = Database::open(&path).unwrap();
    db.ensure_seed_gm("gm", "gm_secret_123").unwrap();
    let state = AppState {
        db,
        hub: Hub::new(),
        web_dir: PathBuf::from("./web"),
        secure_cookies: false,
        roll_token: Some(TEST_ROLL_TOKEN.to_string()),
        allowed_origin: None,
        login_limiter: LoginRateLimiter::new(),
    };
    (state, path)
}

async fn login_cookie(app: &axum::Router, username: &str, password: &str) -> (StatusCode, Option<String>) {
    let body = serde_json::json!({ "username": username, "password": password }).to_string();
    let req = Request::builder()
        .method("POST")
        .uri("/api/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let cookie = resp
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(';').next())
        .map(str::to_string);
    (status, cookie)
}

async fn read_json(resp: axum::response::Response) -> serde_json::Value {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn auth_gm_accounts_and_sqlite_viewer_end_to_end() {
    let (state, db_path) = setup_state("http_flow");
    let app = build_router(state);

    // Bad login rejected
    let (st, _) = login_cookie(&app, "gm", "wrong").await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    // GM login succeeds
    let (st, gm_cookie) = login_cookie(&app, "gm", "gm_secret_123").await;
    assert_eq!(st, StatusCode::OK);
    let gm_cookie = gm_cookie.unwrap();

    // GM creates a player account (1 account = 1 character)
    let create_req = Request::builder()
        .method("POST")
        .uri("/api/gm/accounts")
        .header(header::COOKIE, &gm_cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::json!({
                "username": "khorak",
                "password": "player_pass",
                "character_name": "Khorak Żelazny"
            })
            .to_string(),
        ))
        .unwrap();
    let create_resp = app.clone().oneshot(create_req).await.unwrap();
    assert_eq!(create_resp.status(), StatusCode::CREATED);
    let created = read_json(create_resp).await;
    let player_id = created["id"].as_i64().unwrap();
    assert_eq!(created["username"], "khorak");
    assert_eq!(created["character_name"], "Khorak Żelazny");

    // Player logs in and cannot access GM endpoints
    let (st, player_cookie) = login_cookie(&app, "khorak", "player_pass").await;
    assert_eq!(st, StatusCode::OK);
    let player_cookie = player_cookie.unwrap();

    let forbidden_req = Request::builder()
        .method("GET")
        .uri("/api/gm/accounts")
        .header(header::COOKIE, &player_cookie)
        .body(Body::empty())
        .unwrap();
    let forbidden_resp = app.clone().oneshot(forbidden_req).await.unwrap();
    assert_eq!(forbidden_resp.status(), StatusCode::FORBIDDEN);

    // GM SQLite viewer: list tables & browse characters
    let tables_req = Request::builder()
        .uri("/api/gm/db/tables")
        .header(header::COOKIE, &gm_cookie)
        .body(Body::empty())
        .unwrap();
    let tables_resp = app.clone().oneshot(tables_req).await.unwrap();
    assert_eq!(tables_resp.status(), StatusCode::OK);
    let tables_json = read_json(tables_resp).await;
    let table_names: Vec<&str> = tables_json["tables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(table_names.contains(&"accounts"));
    assert!(table_names.contains(&"characters"));
    assert!(table_names.contains(&"wagon"));
    assert!(table_names.contains(&"wagon_items"));

    let browse_req = Request::builder()
        .uri("/api/gm/db/tables/characters?search=Khorak")
        .header(header::COOKIE, &gm_cookie)
        .body(Body::empty())
        .unwrap();
    let browse_resp = app.clone().oneshot(browse_req).await.unwrap();
    assert_eq!(browse_resp.status(), StatusCode::OK);
    let browse_json = read_json(browse_resp).await;
    assert_eq!(browse_json["total_rows"], 1);

    // Read-only SQL query works for SELECT
    let select_req = Request::builder()
        .method("POST")
        .uri("/api/gm/db/query")
        .header(header::COOKIE, &gm_cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::json!({ "sql": "SELECT username, role FROM accounts ORDER BY id" })
                .to_string(),
        ))
        .unwrap();
    let select_resp = app.clone().oneshot(select_req).await.unwrap();
    assert_eq!(select_resp.status(), StatusCode::OK);
    let select_json = read_json(select_resp).await;
    assert_eq!(select_json["row_count"], 2);

    // Read-only SQL console strictly blocks write queries!
    let write_req = Request::builder()
        .method("POST")
        .uri("/api/gm/db/query")
        .header(header::COOKIE, &gm_cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::json!({ "sql": "DELETE FROM accounts" }).to_string(),
        ))
        .unwrap();
    let write_resp = app.clone().oneshot(write_req).await.unwrap();
    assert_eq!(write_resp.status(), StatusCode::BAD_REQUEST);

    // Online .sqlite backup produces valid SQLite header
    let backup_req = Request::builder()
        .uri("/api/gm/db/backup")
        .header(header::COOKIE, &gm_cookie)
        .body(Body::empty())
        .unwrap();
    let backup_resp = app.clone().oneshot(backup_req).await.unwrap();
    assert_eq!(backup_resp.status(), StatusCode::OK);
    let backup_bytes = backup_resp.into_body().collect().await.unwrap().to_bytes();
    assert!(backup_bytes.starts_with(b"SQLite format 3\0"));

    // Reset player password revokes old player session
    let reset_req = Request::builder()
        .method("POST")
        .uri(format!("/api/gm/accounts/{player_id}/reset-password"))
        .header(header::COOKIE, &gm_cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::json!({ "new_password": "new_pass_99" }).to_string(),
        ))
        .unwrap();
    let reset_resp = app.clone().oneshot(reset_req).await.unwrap();
    assert_eq!(reset_resp.status(), StatusCode::OK);

    let me_req = Request::builder()
        .uri("/api/me")
        .header(header::COOKIE, &player_cookie)
        .body(Body::empty())
        .unwrap();
    let me_json = read_json(app.clone().oneshot(me_req).await.unwrap()).await;
    assert_eq!(me_json["authenticated"], false);

    // Login works with new password
    let (st, _) = login_cookie(&app, "khorak", "new_pass_99").await;
    assert_eq!(st, StatusCode::OK);

    // Delete player account
    let del_req = Request::builder()
        .method("DELETE")
        .uri(format!("/api/gm/accounts/{player_id}"))
        .header(header::COOKIE, &gm_cookie)
        .body(Body::empty())
        .unwrap();
    let del_resp = app.clone().oneshot(del_req).await.unwrap();
    assert_eq!(del_resp.status(), StatusCode::OK);

    let _ = std::fs::remove_file(&db_path);
}

async fn connect_ws(addr: SocketAddr, path: &str, cookie: &str) -> tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>> {
    let url = format!("ws://{addr}{path}");
    let mut req = url.into_client_request().unwrap();
    req.headers_mut()
        .insert(header::COOKIE, cookie.parse().unwrap());
    let (stream, _) = tokio_tungstenite::connect_async(req).await.unwrap();
    stream
}

#[tokio::test]
async fn live_websocket_sync_presence_and_atomic_shared_wagon() {
    let (state, db_path) = setup_state("ws_flow");
    let db_check = state.db.clone();
    let (alice_acc, _, _) = state
        .db
        .create_player_account("alice", "pass1234", Some("Alicja"))
        .unwrap();
    let (bob_acc, _, _) = state
        .db
        .create_player_account("bob", "pass1234", Some("Boromir"))
        .unwrap();

    let app = build_router(state);
    let (_, gm_cookie) = login_cookie(&app, "gm", "gm_secret_123").await;
    let (_, alice_cookie) = login_cookie(&app, "alice", "pass1234").await;
    let (_, bob_cookie) = login_cookie(&app, "bob", "pass1234").await;
    let gm_cookie = gm_cookie.unwrap();
    let alice_cookie = alice_cookie.unwrap();
    let bob_cookie = bob_cookie.unwrap();

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server_handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    // 1. GM connects and gets InitialState with both players offline
    let mut gm_ws = connect_ws(addr, "/ws/gm", &gm_cookie).await;
    let first_gm = gm_ws.next().await.unwrap().unwrap();
    let gm_init: GmWsMessage = serde_json::from_str(first_gm.to_text().unwrap()).unwrap();
    match gm_init {
        GmWsMessage::InitialState { players, wagon } => {
            assert_eq!(players.len(), 2);
            assert!(players.iter().all(|p| !p.online));
            assert!(wagon.items.is_empty());
        }
        other => panic!("Expected InitialState, got {other:?}"),
    }

    // 2. Alice connects -> receives WelcomePlayer; GM receives PlayerPresence(online=true)
    let mut alice_ws = connect_ws(addr, "/ws/player", &alice_cookie).await;
    let welcome_msg: ServerWsMessage =
        serde_json::from_str(alice_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    let (mut alice_engine, alice_rev) = match welcome_msg {
        ServerWsMessage::WelcomePlayer {
            username,
            rev,
            state,
            ..
        } => {
            assert_eq!(username, "alice");
            assert_eq!(state.character.name, "Alicja");
            (*state, rev)
        }
        other => panic!("Expected WelcomePlayer, got {other:?}"),
    };

    let presence_msg: GmWsMessage =
        serde_json::from_str(gm_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert!(matches!(
        presence_msg,
        GmWsMessage::PlayerPresence {
            online: true,
            active_connections: 1,
            ..
        }
    ));

    // 3. Alice levels up and adds an item, then pushes SaveSnapshot -> GM sees updated level & stats immediately
    alice_engine
        .apply(GameCommand::SetLevel { level: 5 })
        .unwrap();
    alice_engine
        .apply(GameCommand::AddCustomItem {
            draft: ItemDraft {
                name: "Pochodnia".to_string(),
                category: ItemCategory::Supply,
                description: String::new(),
                space_taken: 0.5,
                quantity: 4,
                modifiers: Vec::new(),
                actions: Vec::new(),
                armor_tier: None,
                armor_override: None,
                has_pockets: false,
                container: None,
                consumable: None,
                repair_kit_silver: None,
                magic_capacity: None,
            },
            location: ItemLocation::Backpack,
            payment: Default::default(),
        })
        .unwrap();

    alice_ws
        .send(WsMsg::Text(
            serde_json::to_string(&ClientWsMessage::SaveSnapshot {
                base_rev: alice_rev,
                state: Box::new(alice_engine.clone()),
            })
            .unwrap()
            .into(),
        ))
        .await
        .unwrap();

    let saved: ServerWsMessage =
        serde_json::from_str(alice_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert!(matches!(saved, ServerWsMessage::SnapshotSaved { rev } if rev > alice_rev));

    let gm_upd: GmWsMessage =
        serde_json::from_str(gm_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    match gm_upd {
        GmWsMessage::PlayerUpdated { player } => {
            assert_eq!(player.username, "alice");
            assert_eq!(player.level, 5);
            assert_eq!(player.item_count, 1);
        }
        other => panic!("Expected PlayerUpdated, got {other:?}"),
    }

    // 4. Bob connects too; Alice deposits Pochodnia x4 into shared Wagon and sets Wagon size limit = 80
    let mut bob_ws = connect_ws(addr, "/ws/player", &bob_cookie).await;
    let _bob_welcome = bob_ws.next().await.unwrap().unwrap();
    let _gm_bob_presence = gm_ws.next().await.unwrap().unwrap();

    let torch = alice_engine.inventory[0].clone();
    alice_ws
        .send(WsMsg::Text(
            serde_json::to_string(&ClientWsMessage::WagonDeposit {
                request_id: 1,
                local_item_id: torch.id,
                player_state: Some(Box::new(alice_engine.clone())),
                anchor_id: None,
                after: false,
            })
            .unwrap()
            .into(),
        ))
        .await
        .unwrap();

    let ack: ServerWsMessage =
        serde_json::from_str(alice_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert!(matches!(
        ack,
        ServerWsMessage::WagonDepositAck {
            request_id: 1,
            ref state,
            ..
        } if state.inventory.is_empty()
    ));

    // Single-transaction guarantee: Alice's character in SQLite already has 0 items without any separate SaveSnapshot!
    let (_, alice_db_after_deposit, _) = db_check.load_character(alice_acc.id).unwrap();
    assert!(alice_db_after_deposit.inventory.is_empty());

    let alice_wagon: ServerWsMessage =
        serde_json::from_str(alice_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    let (wagon_item_id, wagon_rev_after_deposit) = match alice_wagon {
        ServerWsMessage::WagonSync { wagon } => {
            assert_eq!(wagon.items.len(), 1);
            assert_eq!(wagon.items[0].name, "Pochodnia");
            (wagon.items[0].id, wagon.rev)
        }
        other => panic!("Expected WagonSync, got {other:?}"),
    };

    // Bob immediately received WagonSync too!
    let bob_wagon: ServerWsMessage =
        serde_json::from_str(bob_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert!(matches!(bob_wagon, ServerWsMessage::WagonSync { wagon } if wagon.items.len() == 1));

    // Optimistic concurrency on Wagon UpdateItem:
    // Bob edits Pochodnia with current expected_rev -> succeeds and bumps rev;
    // Alice tries to edit Pochodnia with stale expected_rev -> rejected with Error + fresh WagonSync!
    bob_ws
        .send(WsMsg::Text(
            serde_json::to_string(&ClientWsMessage::WagonAction {
                command: WagonCommand::UpdateItem {
                    id: wagon_item_id,
                    draft: ItemDraft {
                        name: "Pochodnia Bobowa".to_string(),
                        category: ItemCategory::Supply,
                        description: "Edycja Boba".to_string(),
                        space_taken: 0.5,
                        quantity: 4,
                        modifiers: Vec::new(),
                        actions: Vec::new(),
                        armor_tier: None,
                        armor_override: None,
                        has_pockets: false,
                        container: None,
                        consumable: None,
                        repair_kit_silver: None,
                        magic_capacity: None,
                    },
                },
                expected_rev: Some(wagon_rev_after_deposit),
            })
            .unwrap()
            .into(),
        ))
        .await
        .unwrap();
    let bob_edit_sync: ServerWsMessage =
        serde_json::from_str(bob_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert!(matches!(
        bob_edit_sync,
        ServerWsMessage::WagonSync { ref wagon } if wagon.items[0].name == "Pochodnia Bobowa"
    ));
    let _alice_edit_sync = alice_ws.next().await.unwrap().unwrap();

    // Alice sends stale edit using old `wagon_rev_after_deposit` -> rejected cleanly!
    alice_ws
        .send(WsMsg::Text(
            serde_json::to_string(&ClientWsMessage::WagonAction {
                command: WagonCommand::UpdateItem {
                    id: wagon_item_id,
                    draft: ItemDraft {
                        name: "Nadpisana Pochodnia".to_string(),
                        category: ItemCategory::Supply,
                        description: String::new(),
                        space_taken: 0.5,
                        quantity: 4,
                        modifiers: Vec::new(),
                        actions: Vec::new(),
                        armor_tier: None,
                        armor_override: None,
                        has_pockets: false,
                        container: None,
                        consumable: None,
                        repair_kit_silver: None,
                        magic_capacity: None,
                    },
                },
                expected_rev: Some(wagon_rev_after_deposit),
            })
            .unwrap()
            .into(),
        ))
        .await
        .unwrap();
    let stale_err: ServerWsMessage =
        serde_json::from_str(alice_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert!(matches!(stale_err, ServerWsMessage::Error { .. }));
    let resync_after_stale: ServerWsMessage =
        serde_json::from_str(alice_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert!(matches!(
        resync_after_stale,
        ServerWsMessage::WagonSync { ref wagon } if wagon.items[0].name == "Pochodnia Bobowa"
    ));

    // Bob sets Wagon limit to 80
    bob_ws
        .send(WsMsg::Text(
            serde_json::to_string(&ClientWsMessage::WagonAction {
                command: WagonCommand::SetSpaceLimit {
                    max_space: Some(80.0),
                },
                expected_rev: None,
            })
            .unwrap()
            .into(),
        ))
        .await
        .unwrap();
    let bob_sync1: ServerWsMessage =
        serde_json::from_str(bob_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert!(matches!(bob_sync1, ServerWsMessage::WagonSync { wagon } if wagon.max_space == Some(80.0)));
    let _alice_sync1 = alice_ws.next().await.unwrap().unwrap();

    // Bob withdraws wagon_item_id atomically; SQLite commits both wagon removal & Bob's character addition!
    bob_ws
        .send(WsMsg::Text(
            serde_json::to_string(&ClientWsMessage::WagonWithdraw {
                request_id: 42,
                wagon_item_id,
                destination: ItemLocation::Backpack,
                player_state: None,
                anchor_id: None,
                after: false,
            })
            .unwrap()
            .into(),
        ))
        .await
        .unwrap();

    let bob_withdraw_ack: ServerWsMessage =
        serde_json::from_str(bob_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert!(matches!(
        bob_withdraw_ack,
        ServerWsMessage::WagonWithdrawAck {
            request_id: 42,
            ref state,
            ..
        } if state.inventory.len() == 1 && state.inventory[0].name == "Pochodnia Bobowa"
    ));
    let (_, bob_db_after_withdraw, _) = db_check.load_character(bob_acc.id).unwrap();
    assert_eq!(bob_db_after_withdraw.inventory.len(), 1);
    assert_eq!(bob_db_after_withdraw.inventory[0].name, "Pochodnia Bobowa");

    let _bob_empty_wagon = bob_ws.next().await.unwrap().unwrap();
    let _alice_empty_wagon = alice_ws.next().await.unwrap().unwrap();

    // Alice tries to withdraw same already-taken item -> rejected cleanly!
    alice_ws
        .send(WsMsg::Text(
            serde_json::to_string(&ClientWsMessage::WagonWithdraw {
                request_id: 99,
                wagon_item_id,
                destination: ItemLocation::Backpack,
                player_state: None,
                anchor_id: None,
                after: false,
            })
            .unwrap()
            .into(),
        ))
        .await
        .unwrap();
    let alice_err: ServerWsMessage =
        serde_json::from_str(alice_ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert!(matches!(
        alice_err,
        ServerWsMessage::Error {
            request_id: Some(99),
            ..
        }
    ));

    server_handle.abort();
    let _ = std::fs::remove_file(&db_path);
}

fn rolls_request(token: &str, ids: &[&str]) -> Request<Body> {
    let rolls: Vec<serde_json::Value> = ids
        .iter()
        .map(|id| {
            serde_json::json!({
                "id": id,
                "who": "Khorak",
                "formula": "1d20",
                "total": 20,
                "dice": [{ "sides": 20, "value": 20, "crit_success": true }]
            })
        })
        .collect();
    Request::builder()
        .method("POST")
        .uri("/api/rolls")
        .header(header::CONTENT_TYPE, "application/json")
        .header("X-Roll-Token", token)
        .body(Body::from(serde_json::json!({ "rolls": rolls }).to_string()))
        .unwrap()
}

#[tokio::test]
async fn roll20_ingest_requires_token_and_dedupes() {
    let (state, db_path) = setup_state("rolls");
    let hub = state.hub.clone();
    let app = build_router(state);

    let resp = app.clone().oneshot(rolls_request("wrong", &["a"])).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    assert!(hub.recent_rolls().is_empty());

    let resp = app
        .clone()
        .oneshot(rolls_request(TEST_ROLL_TOKEN, &["a", "b"]))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(read_json(resp).await["added"], 2);

    // Re-sending (e.g. after Roll20 page reload) must not duplicate.
    let resp = app
        .clone()
        .oneshot(rolls_request(TEST_ROLL_TOKEN, &["a", "b", "c"]))
        .await
        .unwrap();
    assert_eq!(read_json(resp).await["added"], 1);

    let rolls = hub.recent_rolls();
    let ids: Vec<&str> = rolls.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["a", "b", "c"]);
    assert!(rolls[0].dice[0].crit_success);
    assert!(rolls[0].received_at > 0);

    let _ = std::fs::remove_file(db_path);
}

/// `web/index.html` intercepts the feed by this exact JSON prefix before forwarding to Wasm.
#[test]
fn roll_feed_json_prefix_matches_html_host() {
    let json = serde_json::to_string(&ServerWsMessage::RollFeed { rolls: vec![] }).unwrap();
    assert!(json.starts_with(r#"{"type":"roll_feed""#), "{json}");
}

#[tokio::test]
async fn security_login_rate_limit_ws_origin_and_payload_cap() {
    let (mut state, db_path) = setup_state("security_hardening");
    state.allowed_origin = Some("https://giera.example.com".to_string());
    let app = build_router(state);

    // 1) Login rate limiting per X-Forwarded-For IP (10 allowed, 11th returns 429)
    for i in 0..11 {
        let req = Request::builder()
            .method("POST")
            .uri("/api/login")
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", "203.0.113.10")
            .body(Body::from(
                serde_json::json!({ "username": "gm", "password": "wrong" }).to_string(),
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        if i < 10 {
            assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
        } else {
            assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
        }
    }

    // Different IP is unaffected and can log in cleanly
    let ok_login = Request::builder()
        .method("POST")
        .uri("/api/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-forwarded-for", "203.0.113.11")
        .body(Body::from(
            serde_json::json!({ "username": "gm", "password": "gm_secret_123" }).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(ok_login).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let gm_cookie = resp
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    // 2) HTTP body cap matches MAX_PAYLOAD_BYTES (oversized request rejected with 413)
    let oversized = "x".repeat(MAX_PAYLOAD_BYTES + 1024);
    let big_req = Request::builder()
        .method("POST")
        .uri("/api/rolls")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-roll-token", TEST_ROLL_TOKEN)
        .body(Body::from(oversized))
        .unwrap();
    let resp = app.clone().oneshot(big_req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::PAYLOAD_TOO_LARGE);

    // 3) WebSocket Origin check rejects missing or mismatched Origin with 403
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let server_handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let ws_url = format!("ws://{addr}/ws/gm");
    let mut bad_req = ws_url.clone().into_client_request().unwrap();
    bad_req
        .headers_mut()
        .insert(header::COOKIE, gm_cookie.parse().unwrap());
    bad_req
        .headers_mut()
        .insert(header::ORIGIN, "https://evil.example.net".parse().unwrap());
    let bad_err = tokio_tungstenite::connect_async(bad_req).await.unwrap_err();
    assert!(
        format!("{bad_err}").contains("403"),
        "expected 403 Forbidden for bad WS Origin, got: {bad_err}"
    );

    let mut ok_req = ws_url.into_client_request().unwrap();
    ok_req
        .headers_mut()
        .insert(header::COOKIE, gm_cookie.parse().unwrap());
    ok_req
        .headers_mut()
        .insert(header::ORIGIN, "https://giera.example.com".parse().unwrap());
    let (mut ws_stream, _) = tokio_tungstenite::connect_async(ok_req).await.unwrap();
    let _ = ws_stream.close(None).await;

    server_handle.abort();
    let _ = std::fs::remove_file(db_path);
}

#[test]
fn migrate_legacy_imports_characters_custom_items_and_wagon() {
    use app_server::migrate::{
        LegacyCharacterExport, LegacyItem, convert_legacy_wagon, import_character_into_db,
    };

    let db_path = temp_db_path("migrate_legacy");
    let db = Database::open(&db_path).unwrap();

    let imports_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../imports");
    let khorak_raw = std::fs::read_to_string(imports_dir.join("khorak.json")).unwrap();
    let mansza_raw = std::fs::read_to_string(imports_dir.join("mansza.json")).unwrap();
    let wagon_raw = std::fs::read_to_string(imports_dir.join("wagon.json")).unwrap();

    let khorak: LegacyCharacterExport = serde_json::from_str(&khorak_raw).unwrap();
    let mansza: LegacyCharacterExport = serde_json::from_str(&mansza_raw).unwrap();
    let wagon_items: Vec<LegacyItem> = serde_json::from_str(&wagon_raw).unwrap();

    let (k_id, created, k_rep) =
        import_character_into_db(&db, "khorak", "temp_pass_123", &khorak).unwrap();
    assert!(created);
    assert!(k_rep.warnings.is_empty(), "warnings: {:?}", k_rep.warnings);
    assert_eq!(k_rep.items_migrated, 20);
    assert_eq!(k_rep.status_effects_migrated, 7);

    let (_, k_engine, _) = db.load_character(k_id).unwrap();
    assert_eq!(k_engine.character.name, "Khorak");
    assert_eq!(k_engine.character.level, 8);
    assert_eq!(k_engine.wallet.silver, 353);
    assert_eq!(k_engine.combat_snapshot().base_current_hp, 28);
    assert_eq!(k_engine.combat_snapshot().current_mana, 10);
    let greatsword = k_engine
        .inventory
        .iter()
        .find(|i| i.name == "DOJEBANY Miecz dwuręczny")
        .unwrap();
    assert_eq!(greatsword.actions.len(), 6);
    let staff = k_engine
        .inventory
        .iter()
        .find(|i| i.name == "kostur operacyjny")
        .unwrap();
    assert_eq!(staff.actions.len(), 4);

    // Khorak's Markdown notes should migrate into valid Quill Delta JSON with headings, lists, and italic
    let k_delta: serde_json::Value = serde_json::from_str(&k_engine.notes).unwrap();
    let k_ops = k_delta["ops"].as_array().unwrap();
    assert!(k_ops.iter().any(|op| op["insert"] == "Krasnolud Khorak,"));
    assert!(k_ops.iter().any(|op| op["attributes"]["header"] == 2));
    assert!(k_ops.iter().any(|op| op["attributes"]["list"] == "bullet"));
    assert!(k_ops.iter().any(|op| op["attributes"]["list"] == "ordered"));
    assert!(k_ops.iter().any(|op| {
        op["insert"] == "super dowlonego" && op["attributes"]["italic"] == true
    }));
    assert!(
        k_ops
            .iter()
            .any(|op| op["insert"] == "- Zasięg broni"),
        "escaped markdown dash should unescape cleanly"
    );

    let (m_id, created, m_rep) =
        import_character_into_db(&db, "mansza", "temp_pass_123", &mansza).unwrap();
    assert!(created);
    assert!(m_rep.warnings.is_empty(), "warnings: {:?}", m_rep.warnings);
    assert_eq!(m_rep.items_migrated, 16);
    let (_, m_engine, _) = db.load_character(m_id).unwrap();
    assert_eq!(m_engine.armor_snapshot().armor_current_hp, 26);
    assert_eq!(m_engine.armor_snapshot().armor_max_hp, 30);
    let m_delta: serde_json::Value = serde_json::from_str(&m_engine.notes).unwrap();
    let m_ops = m_delta["ops"].as_array().unwrap();
    assert!(m_ops.iter().any(|op| op["insert"] == "moge robic lepiej potki"));
    let morningstar = m_engine
        .inventory
        .iter()
        .find(|i| i.name == "Morning star dwuręczny złoty")
        .unwrap();
    assert_eq!(morningstar.actions.len(), 4);

    let wagon = convert_legacy_wagon(&wagon_items);
    db.replace_wagon(&wagon).unwrap();
    let loaded_wagon = db.load_wagon().unwrap();
    assert_eq!(loaded_wagon.items.len(), 13);
    assert!(
        loaded_wagon
            .items
            .iter()
            .any(|i| i.name == "Narzędzia lekkie zbroje" && i.repair_kit_silver == Some(200))
    );

    let _ = std::fs::remove_file(db_path);
}

#[tokio::test]
async fn gm_http_import_character_creates_account_and_imports_wagon() {
    let (state, db_path) = setup_state("gm_http_import");
    let app = build_router(state);

    let (st, gm_cookie) = login_cookie(&app, "gm", "gm_secret_123").await;
    assert_eq!(st, StatusCode::OK);
    let gm_cookie = gm_cookie.unwrap();

    let imports_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../imports");
    let khorak_val: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(imports_dir.join("khorak.json")).unwrap(),
    )
    .unwrap();
    let wagon_val: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(imports_dir.join("wagon.json")).unwrap(),
    )
    .unwrap();

    // 1) Import Khorak via GM HTTP endpoint -> creates account + character snapshot
    let import_char_req = Request::builder()
        .method("POST")
        .uri("/api/gm/import/character")
        .header(header::COOKIE, &gm_cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::json!({
                "username": "khorak",
                "password": "migrated_password_99",
                "export": khorak_val
            })
            .to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(import_char_req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = read_json(resp).await;
    assert_eq!(body["created"], true);
    assert_eq!(body["character_name"], "Khorak");
    assert_eq!(body["items_migrated"], 20);
    assert_eq!(body["status_effects_migrated"], 7);

    // Newly created player can immediately log in with the password set during import
    let (st, player_cookie) = login_cookie(&app, "khorak", "migrated_password_99").await;
    assert_eq!(st, StatusCode::OK);
    assert!(player_cookie.is_some());

    // 2) Import Wagon via GM HTTP endpoint
    let import_wagon_req = Request::builder()
        .method("POST")
        .uri("/api/gm/import/wagon")
        .header(header::COOKIE, &gm_cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::json!({ "items": wagon_val }).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(import_wagon_req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let wbody = read_json(resp).await;
    assert_eq!(wbody["items_migrated"], 13);

    let _ = std::fs::remove_file(db_path);
}
