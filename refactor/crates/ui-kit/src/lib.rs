#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod context;
pub mod controls;
pub mod dice;
pub mod display;
pub mod icons;
pub mod inputs;
pub mod layout;
pub mod overlays;
mod primitives;
pub mod table;
pub mod testing;
pub mod theme;

#[cfg(test)]
mod tests;
