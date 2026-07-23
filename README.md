# Patchbay

A tmux-overlay TUI for context-switching across AI sessions, worktrees, and tickets.

Opinionated but configurable. Pluggable AI harnesses (Claude Code, OpenCode at launch). Pluggable ticketing at launch. Designed to offload mental decisions like "what should I switch into", "where is the PR for this", "what's the status" — so you just switch into the context and continue working.

## Status

Early bootstrap. See the current milestone and in-flight issues in this repo's tracker.

## Goal

Patchbay is a tmux-overlay TUI for context-switching across AI sessions and tickets. It surfaces the live tmux sessions, worktrees, and tickets you're juggling, and lets you jump between them without losing state — pick up where another session left off, switch into the right worktree for a ticket, and resume.

## Building

```sh
cargo build
```

`cargo build --release` produces four binaries:

| Binary           | Crate              | Purpose                                                          |
| ---------------- | ------------------ | ---------------------------------------------------------------- |
| `patchbay`       | `patchbay-cli`     | Unified CLI dispatch (`patchbay daemon`, `patchbay tui`, ...)    |
| `patchbay-daemon`| `patchbay-daemon`  | Long-running primary process — owns state, hosts the IPC server  |
| `patchbay-tui`   | `patchbay-tui`     | Thin ratatui + crossterm frontend (never shells out to tmux)     |
| `patchbay-core`  | (lib)              | Shared types: `TmuxSession`, `DaemonState`, IPC envelopes        |

## Workspace layout

```
crates/
  patchbay-core/      lib — shared types (no binaries)
  patchbay-daemon/    bin — patchbay-daemon
  patchbay-tui/       bin — patchbay-tui
  patchbay-cli/       bin — patchbay (dispatch entry-point)
```

## Running

Not yet usable. The daemon and TUI are skeletons — see the milestone issues in this repo's tracker for the in-flight work.

## License

[MIT](LICENSE) — see the [LICENSE](LICENSE) file for the full text.
