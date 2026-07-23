//! Patchbay core — shared types and helpers used by every binary in the
//! workspace. Anything crossing a process boundary (IPC envelopes, tmux parser
//! output, daemon state shape) lives here so the daemon, TUI, and CLI never
//! fork copies of the same struct.
//!
//! Modules are populated as the milestone issues that own them land:
//!
//! - [`tmux`] — session row shape produced by the daemon's `tmux list-sessions`
//!   shellout.
//! - [`state`] — in-memory daemon state + serialised snapshot.
//! - [`socket`] — Unix socket path resolution shared by the server and clients.
//! - `ipc` — envelope types and framing; added when the IPC server / client
//!   land in the next milestone issue.

pub mod socket;
pub mod state;
pub mod tmux;

pub use state::DaemonState;
pub use tmux::TmuxSession;
