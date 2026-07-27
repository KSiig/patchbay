//! Daemon state shape — in-memory only in M0. No disk persistence.
//!
//! The daemon owns one [`DaemonState`] and shares it with the tick loop and
//! the IPC server (both added in later issues). This skeleton is established
//! here so the daemon crate can compile against a stable type from day one.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::tmux::TmuxSession;

/// In-memory daemon state. Mutated on each tick by the tmux shellout; read
/// by the IPC server when a client subscribes to `session_list`.
///
/// `sessions` is empty until the tmux shellout lands; `tmux_available` is
/// `false` until the parser wires up. `tick_interval` is `None` to mean "use
/// the default", allowing config layering (env var, later: TOML) without
/// changing the struct shape.
#[derive(Debug)]
pub struct DaemonState {
    pub sessions: Vec<TmuxSession>,
    pub tmux_available: bool,
    pub started_at_epoch_ms: u64,
    pub tick_interval: Option<Duration>,
}

impl DaemonState {
    /// Construct a fresh daemon state. `started_at_epoch_ms` is captured at
    /// call time so the IPC server can report uptime without leaking
    /// `Instant::now()` across the wire.
    pub fn new() -> Self {
        Self {
            sessions: Vec::new(),
            tmux_available: false,
            started_at_epoch_ms: epoch_ms_now(),
            tick_interval: None,
        }
    }
}

impl Default for DaemonState {
    fn default() -> Self {
        Self::new()
    }
}

/// Snapshot of [`DaemonState`] serialised for IPC delivery. Only fields the
/// TUI cares about cross the wire.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonSnapshot {
    pub sessions: Vec<TmuxSession>,
    pub tmux_available: bool,
    pub started_at_epoch_ms: u64,
}

impl From<&DaemonState> for DaemonSnapshot {
    fn from(state: &DaemonState) -> Self {
        Self {
            sessions: state.sessions.clone(),
            tmux_available: state.tmux_available,
            started_at_epoch_ms: state.started_at_epoch_ms,
        }
    }
}

/// Current wall-clock time in milliseconds since the Unix epoch.
///
/// Wrapped so callers don't have to spell out the `SystemTime::duration_since`
/// ceremony at every call site.
pub fn epoch_ms_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_state_is_empty() {
        let s = DaemonState::new();
        assert!(s.sessions.is_empty());
        assert!(!s.tmux_available);
        assert!(s.tick_interval.is_none());
        // Epoch ms must be a positive value — the test runs well after 1970.
        assert!(s.started_at_epoch_ms > 0);
    }

    #[test]
    fn snapshot_carries_public_fields() {
        let s = DaemonState::new();
        let snap = DaemonSnapshot::from(&s);
        assert!(snap.sessions.is_empty());
        assert!(!snap.tmux_available);
        assert_eq!(snap.started_at_epoch_ms, s.started_at_epoch_ms);
    }

    #[test]
    fn epoch_ms_now_is_monotonic() {
        let a = epoch_ms_now();
        std::thread::sleep(Duration::from_millis(2));
        let b = epoch_ms_now();
        assert!(b >= a);
    }
}
