//! `patchbay-daemon` — long-running primary process. Owns state, hosts tmux
//! orchestration, runs the IPC server and the tick loop.
//!
//! In the current milestone the daemon is a placeholder: it constructs a
//! [`DaemonState`], initialises tracing, prints a startup message, and exits.
//! The actual tokio main loop, signal handling, socket bind, and tick work
//! land in the next milestone issues.

use anyhow::Result;
use patchbay_core::DaemonState;
use tracing_subscriber::EnvFilter;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .init();

    let _state = DaemonState::new();

    tracing::info!("patchbay-daemon: skeleton ready (real loop lands in the next milestone issue)");
    Ok(())
}
