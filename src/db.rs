//! The one way to open `progress.db` (design §3.10).
//!
//! Every store opens its connection here, so they all share the same
//! settings: WAL, so readers never block the writer; a busy timeout, so a
//! second process (`--create-admin`, `backup`, `sync-audit`) waits for a
//! live server instead of failing; and owner-only permissions on unix,
//! because the file holds password hashes and device tokens.

use std::fs;
use std::path::Path;
use std::time::Duration;

use anyhow::Context;
use rusqlite::Connection;

/// How long a writer waits for another connection's lock before failing.
pub const BUSY_TIMEOUT: Duration = Duration::from_millis(5000);

/// Opens (creating if needed) the database at `path` and its parent
/// directory. On unix the file and its `-wal` and `-shm` files are mode
/// 0600, including ones that already existed with a looser mode.
///
/// The file is never opened outside SQLite. On POSIX, closing any
/// descriptor to a file drops every fcntl lock the process holds on it, so
/// an `open` + `close` here would silently release another connection's
/// locks; an outside reader (`sync-audit`, `sqlite3`) then deletes the WAL
/// that connection is still writing, and its later writes are lost.
/// Permissions are set by path (`chmod`), which opens nothing.
pub fn open(path: &Path) -> anyhow::Result<Connection> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    let conn = Connection::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    // Before anything is written, so the WAL and shared-memory files SQLite
    // creates next take the database file's owner-only mode.
    restrict(path)?;
    // The timeout first: switching to WAL takes a lock another process may hold.
    conn.busy_timeout(BUSY_TIMEOUT)?;
    let mode: String = retry_busy(|| conn.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0)))?;
    if !mode.eq_ignore_ascii_case("wal") {
        anyhow::bail!("{} did not switch to WAL (got {mode})", path.display());
    }
    restrict_companions(path)?;
    Ok(conn)
}

/// Runs a store's `CREATE … IF NOT EXISTS` batch in one IMMEDIATE
/// transaction. Taking the write lock up front lets the busy timeout
/// apply; a plain batch reads the schema first and can fail at once with
/// SQLITE_BUSY when another connection writes in between.
///
/// Retried as the switch to WAL is ([`retry_busy`]): on Windows, a second
/// connection opening a file the first is still setting up got SQLITE_BUSY
/// here at once, without the busy handler (ci-measure-3,
/// `concurrent_account_and_event_writes_do_not_fail`).
pub fn create_schema(conn: &mut Connection, sql: &str) -> anyhow::Result<()> {
    retry_busy(|| {
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        tx.execute_batch(sql)?;
        tx.commit()
    })?;
    Ok(())
}

/// Whether `progress.db` (through `conn`) has the table `name`: a store
/// that deletes rows another store owns (a test event's, Plan 2d.1) finds
/// nothing to delete when that store was never opened on this file.
pub fn has_table(conn: &Connection, name: &str) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [name],
        |r| r.get(0),
    )
}

/// Retries `f` while SQLite reports the database busy, up to
/// `BUSY_TIMEOUT`. Two processes opening a fresh file can both reach the
/// switch to WAL, and SQLite answers the loser SQLITE_BUSY without
/// calling the busy handler.
fn retry_busy<T>(mut f: impl FnMut() -> rusqlite::Result<T>) -> rusqlite::Result<T> {
    let deadline = std::time::Instant::now() + BUSY_TIMEOUT;
    loop {
        match f() {
            Err(rusqlite::Error::SqliteFailure(e, _))
                if e.code == rusqlite::ErrorCode::DatabaseBusy
                    && std::time::Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            r => return r,
        }
    }
}

/// `path` plus `suffix` (`-wal`, `-shm`).
fn companion(path: &Path, suffix: &str) -> std::path::PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(suffix);
    p.into()
}

/// Tightens the `-wal` and `-shm` files to 0600 when they exist.
fn restrict_companions(path: &Path) -> anyhow::Result<()> {
    for suffix in ["-wal", "-shm"] {
        let p = companion(path, suffix);
        if p.exists() {
            restrict(&p)?;
        }
    }
    Ok(())
}

/// Makes an existing `path` 0600, by path: `stat` and `chmod` only, never
/// an `open` (see [`open`]).
#[cfg(unix)]
fn restrict(path: &Path) -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let perms = fs::metadata(path)
        .with_context(|| format!("cannot read {}", path.display()))?
        .permissions();
    if perms.mode() & 0o777 != 0o600 {
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))
            .with_context(|| format!("cannot make {} owner-only", path.display()))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn restrict(_path: &Path) -> anyhow::Result<()> {
    Ok(())
}
