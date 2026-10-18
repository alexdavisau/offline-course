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
/// directory. On unix the file is mode 0600, including one that already
/// existed with a looser mode.
pub fn open(path: &Path) -> anyhow::Result<Connection> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    restrict(path)?;
    let conn = Connection::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    // The timeout first: switching to WAL takes a lock another process may hold.
    conn.busy_timeout(BUSY_TIMEOUT)?;
    let mode: String = retry_busy(|| conn.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0)))?;
    if !mode.eq_ignore_ascii_case("wal") {
        anyhow::bail!("{} did not switch to WAL (got {mode})", path.display());
    }
    Ok(conn)
}

/// Runs a store's `CREATE … IF NOT EXISTS` batch in one IMMEDIATE
/// transaction. Taking the write lock up front lets the busy timeout
/// apply; a plain batch reads the schema first and can fail at once with
/// SQLITE_BUSY when another connection writes in between.
pub fn create_schema(conn: &mut Connection, sql: &str) -> anyhow::Result<()> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    tx.execute_batch(sql)?;
    tx.commit()?;
    Ok(())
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

/// Creates `path` as 0600 if absent and tightens it if present. SQLite
/// gives its `-wal` and `-shm` files the database file's mode.
#[cfg(unix)]
fn restrict(path: &Path) -> anyhow::Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)
        .with_context(|| format!("cannot create {}", path.display()))?;
    let perms = fs::metadata(path)?.permissions();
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
