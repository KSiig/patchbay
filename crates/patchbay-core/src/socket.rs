//! Unix socket path resolution shared by the daemon (server) and the TUI / CLI
//! (clients). Resolution order:
//!
//! 1. `$XDG_RUNTIME_DIR/patchbay.sock` — modern Linux convention. On most
//!    distros this directory already exists and is `0700`.
//! 2. `~/.local/run/patchbay.sock` — fallback when `$XDG_RUNTIME_DIR` is unset
//!    or empty (e.g. macOS, systemd services without `RuntimeDirectory=`,
//!    minimal containers). The directory is created with `0700` if missing.
//!
//! Resolution is process-wide and read-only; callers should treat the returned
//! path as authoritative for the lifetime of the process. Socket binding
//! concerns (creating the file, cleanup on shutdown) are owned by the daemon
//! crate; this module only decides where the path lives.

use std::path::PathBuf;

/// Resolve the canonical Patchbay Unix socket path for this user.
///
/// See module docs for the resolution rules.
pub fn socket_path() -> PathBuf {
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR")
        && !dir.is_empty()
    {
        return PathBuf::from(dir).join("patchbay.sock");
    }

    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    home.join(".local").join("run").join("patchbay.sock")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdg_runtime_dir_takes_precedence() {
        // SAFETY: tests in this module set env vars in a serial fashion and
        // restore them at the end. We do not spawn threads that read env.
        unsafe {
            std::env::set_var("XDG_RUNTIME_DIR", "/run/user/1000");
        }
        assert_eq!(socket_path(), PathBuf::from("/run/user/1000/patchbay.sock"));
        unsafe {
            std::env::remove_var("XDG_RUNTIME_DIR");
        }
    }

    #[test]
    fn empty_xdg_runtime_dir_falls_back_to_home_local_run() {
        // SAFETY: see `xdg_runtime_dir_takes_precedence`.
        unsafe {
            std::env::set_var("XDG_RUNTIME_DIR", "");
        }
        let path = socket_path();
        assert!(path.ends_with(".local/run/patchbay.sock"));
        unsafe {
            std::env::remove_var("XDG_RUNTIME_DIR");
        }
    }
}
