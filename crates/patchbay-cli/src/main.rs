//! `patchbay` CLI dispatch entry-point.
//!
//! Dispatches on the first positional argument to one of the Patchbay
//! subcommands. In the current milestone each subcommand prints a placeholder
//! help message — the actual binary dispatch (running the daemon, launching
//! the TUI) lands when their respective crates gain real `main` bodies.
//!
//! During development it's often simpler to invoke the per-crate binaries
//! directly (`cargo run -p patchbay-daemon`, `cargo run -p patchbay-tui`).
//! This unified entry-point exists so end-users get a single `patchbay`
//! command once everything is wired up.
//!
//! ## Subcommands
//!
//! - `daemon` — start the long-running daemon (placeholder)
//! - `tui`    — launch the terminal UI (placeholder)
//! - `cli`    — meta-help for this CLI itself
//!
//! The `mcp` subcommand lands in a later milestone.

use std::process::ExitCode;

const USAGE: &str = "\
patchbay — tmux-overlay TUI for AI session context-switching

Usage:
  patchbay <SUBCOMMAND>

Subcommands:
  daemon    Start the long-running Patchbay daemon (state owner, IPC server)
  tui       Launch the terminal UI (thin frontend over the daemon socket)
  cli       Show help for the CLI itself
  help      Print this message

Run `patchbay <subcommand> --help` for subcommand-specific options.";

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().collect();
    let sub = argv.get(1).map(String::as_str);

    match sub {
        None | Some("help") | Some("-h") | Some("--help") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some("daemon") => {
            println!("patchbay daemon: placeholder. Run `patchbay-daemon` directly.");
            ExitCode::SUCCESS
        }
        Some("tui") => {
            println!("patchbay tui: placeholder. Run `patchbay-tui` directly.");
            ExitCode::SUCCESS
        }
        Some("cli") => {
            println!("patchbay cli — see top-level `patchbay help`.");
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("patchbay: unknown subcommand `{other}`");
            eprintln!();
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
