//! `TmuxSession` — one row of `tmux list-sessions` parsed into a Rust struct.
//!
//! The struct shape lives here so the IPC layer can carry it across process
//! boundaries without the daemon and the TUI/CLI each defining their own
//! copy. The parser and shellout land in the next milestone issue.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// One tmux session as observed by `tmux list-sessions -F ...`.
///
/// `working_dir` is `None` when the session has been detached long enough that
/// tmux no longer reports a working directory (rare but observed); the TUI
/// must render that case without panicking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TmuxSession {
    pub name: String,
    pub created_at_epoch_s: u64,
    pub attached: bool,
    pub working_dir: Option<PathBuf>,
}

impl TmuxSession {
    /// Construct a session row. Used by the parser and by tests.
    pub fn new(
        name: impl Into<String>,
        created_at_epoch_s: u64,
        attached: bool,
        working_dir: Option<PathBuf>,
    ) -> Self {
        Self {
            name: name.into(),
            created_at_epoch_s,
            attached,
            working_dir,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_construction_round_trips() {
        let s = TmuxSession::new("dev", 1_700_000_000, true, Some(PathBuf::from("/tmp")));
        assert_eq!(s.name, "dev");
        assert!(s.attached);
        assert_eq!(s.working_dir, Some(PathBuf::from("/tmp")));

        let json = serde_json::to_string(&s).unwrap();
        let back: TmuxSession = serde_json::from_str(&json).unwrap();
        assert_eq!(s, back);
    }
}
