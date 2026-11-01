//! Process plumbing shared by every child the app spawns: the spawn lock and
//! the environment allowlist. Always compiled, so the server build of
//! `check::command` still links without the PTY code (`crate::pty`).

use std::sync::{Mutex, MutexGuard};

/// Why a learner-code path is refused: the server role (at runtime) or a
/// build without the `local` feature (at compile time).
pub const LOCAL_ONLY: &str = "Do this in the local app";

/// Held while creating a child's pipes and spawning it. On platforms without
/// `pipe2` (macOS) a pipe is made close-on-exec only after it is created, so
/// a child spawned by another thread in that window inherits it and holds it
/// open: the first process then never sees EOF. Every spawn that makes pipes
/// or ptys takes this lock.
static SPAWN_LOCK: Mutex<()> = Mutex::new(());

/// Takes the process-wide spawn lock (poisoning is harmless: it guards no data).
pub fn spawn_lock() -> MutexGuard<'static, ()> {
    SPAWN_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// The variables a lesson's processes keep from the app's environment: HOME,
/// USER, LOGNAME, LANG, LC_* and TMPDIR, those the OS needs
/// (`crate::platform::os_keeps_env`), plus any starting with one of
/// `keep_prefixes`. Everything else is dropped. Shared by `clean_env` (the
/// terminal and Neovim) and `run_process` (checks and **Run**).
pub fn allowlisted(keep_prefixes: &[&str]) -> Vec<(String, String)> {
    std::env::vars()
        .filter(|(k, _)| {
            matches!(k.as_str(), "HOME" | "USER" | "LOGNAME" | "LANG" | "TMPDIR")
                || k.starts_with("LC_")
                || crate::platform::os_keeps_env(k)
                || keep_prefixes.iter().any(|p| k.starts_with(p))
        })
        .collect()
}
