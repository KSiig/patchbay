//! `patchbay-tui` — thin ratatui + crossterm frontend. The TUI never shells
//! out to tmux directly; it pulls state from the daemon over a Unix socket.
//!
//! In the current milestone the TUI is a placeholder: it prints a one-line
//! notice and exits. The terminal lifecycle, render loop, and IPC client
//! hookup land in the next milestone issues.

use anyhow::Result;
use tracing_subscriber::EnvFilter;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .init();

    println!("patchbay-tui: placeholder (real TUI lands in the next milestone issue)");
    Ok(())
}
