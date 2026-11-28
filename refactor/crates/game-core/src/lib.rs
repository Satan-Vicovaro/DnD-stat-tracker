#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

/// Placeholder readiness check for the `game-core` workspace crate.
pub fn workspace_ready() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_core_workspace_ready() {
        assert!(workspace_ready());
    }
}
