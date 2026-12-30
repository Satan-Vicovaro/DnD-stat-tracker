#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod db;
pub mod hub;
pub mod migrate;
pub mod routes;

pub use db::Database;
pub use hub::Hub;
pub use routes::{
    AppState, LoginRateLimiter, MAX_PAYLOAD_BYTES, SESSION_COOKIE_NAME, build_router,
};
