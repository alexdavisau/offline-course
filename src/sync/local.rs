//! The local app's sync bookkeeping in `progress.db` (design §3.11):
//! which profile is paired with which server, the cursors, what each
//! working file looked like when it last went up or came down, and the
//! profile's preferences.
//!
//! The device token is kept here in plain text: the local app has to send
//! it. `db::open` keeps `progress.db` at mode 0600, and the token is never
//! logged or returned by any route (`SyncState`'s `Debug` redacts it).

use std::fmt;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{Map, Value};

use crate::accounts::files::WorkFile;
use crate::accounts::prefs::{self, Prefs};

/// A profile's stored preferences JSON, when saved, and when last pushed.
pub type StoredPrefs = (Map<String, Value>, i64, Option<i64>);

/// One paired profile.
#[derive(Clone, PartialEq, Eq)]
pub struct SyncState {
    pub local_learner_id: String,
    /// `http://host[:port]`.
    pub server_url: String,
    pub server_user_id: String,
    /// The account's display name, as the server gave it when pairing.
    pub server_user_name: String,
    pub device_token: String,
    /// The local events `seq` pushed so far.
    pub pushed_seq: i64,
    /// The server's events cursor.
    pub events_after: i64,
    /// The server's working files cursor.
    pub files_after: i64,
    /// Unix seconds of the last sync that finished.
    pub last_ok_at: Option<i64>,
    /// Why the last sync stopped, for the person; `None` after a good one.
    pub last_error: Option<String>,
    /// The last sync stopped because the server could not be reached.
    pub offline: bool,
}

impl fmt::Debug for SyncState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SyncState")
            .field("local_learner_id", &self.local_learner_id)
            .field("server_url", &self.server_url)
            .field("server_user_id", &self.server_user_id)
            .field("device_token", &"<redacted>")
            .field("pushed_seq", &self.pushed_seq)
            .field("events_after", &self.events_after)
            .field("files_after", &self.files_after)
            .field("last_ok_at", &self.last_ok_at)
            .field("last_error", &self.last_error)
            .field("offline", &self.offline)
            .finish()
    }
}

/// Where a working file stands with the server: the server `seq` it was
/// last pushed or pulled at, and the SHA-256 (hex) of the content then.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileMark {
    pub base_seq: Option<i64>,
    pub pushed_sha256: Option<String>,
}

/// Which working file: a lesson revision of a profile, and the name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileKey {
    pub local_learner_id: String,
    pub module_id: String,
    pub lesson_key: String,
    pub revision: i64,
    pub name: String,
}

pub struct SyncStore {
    conn: Mutex<Connection>,
}

const STATE_COLUMNS: &str = "local_learner_id, server_url, server_user_id, server_user_name,
     device_token, pushed_seq, events_after, files_after, last_ok_at, last_error, offline";

fn state_row(r: &rusqlite::Row) -> rusqlite::Result<SyncState> {
    Ok(SyncState {
        local_learner_id: r.get(0)?,
        server_url: r.get(1)?,
        server_user_id: r.get(2)?,
        server_user_name: r.get(3)?,
        device_token: r.get(4)?,
        pushed_seq: r.get(5)?,
        events_after: r.get(6)?,
        files_after: r.get(7)?,
        last_ok_at: r.get(8)?,
        last_error: r.get(9)?,
        offline: r.get(10)?,
    })
}

impl SyncStore {
    /// Opens `progress.db` through `db::open` and creates the tables.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(
            &mut conn,
            "CREATE TABLE IF NOT EXISTS sync_state (
                 local_learner_id TEXT PRIMARY KEY,
                 server_url TEXT NOT NULL,
                 server_user_id TEXT NOT NULL,
                 server_user_name TEXT NOT NULL DEFAULT '',
                 device_token TEXT NOT NULL,
                 pushed_seq INTEGER NOT NULL DEFAULT 0,
                 events_after INTEGER NOT NULL DEFAULT 0,
                 files_after INTEGER NOT NULL DEFAULT 0,
                 last_ok_at INTEGER,
                 last_error TEXT,
                 offline INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS file_sync (
                 local_learner_id TEXT NOT NULL,
                 module_id TEXT NOT NULL,
                 lesson_key TEXT NOT NULL,
                 revision INTEGER NOT NULL,
                 name TEXT NOT NULL,
                 base_seq INTEGER,
                 pushed_sha256 TEXT,
                 PRIMARY KEY (local_learner_id, module_id, lesson_key, revision, name)
             );
             CREATE TABLE IF NOT EXISTS pending_files (
                 local_learner_id TEXT NOT NULL,
                 module_id TEXT NOT NULL,
                 lesson_key TEXT NOT NULL,
                 revision INTEGER NOT NULL,
                 name TEXT NOT NULL,
                 seq INTEGER NOT NULL,
                 json TEXT NOT NULL,
                 PRIMARY KEY (local_learner_id, module_id, lesson_key, revision, name)
             );
             CREATE TABLE IF NOT EXISTS local_prefs (
                 local_learner_id TEXT PRIMARY KEY,
                 json TEXT NOT NULL,
                 updated_at INTEGER NOT NULL,
                 pushed_at INTEGER
             );
             CREATE TABLE IF NOT EXISTS module_sources (
                 module_id TEXT NOT NULL,
                 version TEXT NOT NULL,
                 server_origin TEXT NOT NULL,
                 installed_at INTEGER NOT NULL,
                 PRIMARY KEY (module_id, version)
             );
             CREATE TABLE IF NOT EXISTS module_trust (
                 module_id TEXT NOT NULL,
                 version TEXT NOT NULL,
                 server_origin TEXT NOT NULL,
                 trusted_at INTEGER NOT NULL,
                 PRIMARY KEY (module_id, version, server_origin)
             );",
        )?;
        Ok(SyncStore {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The profile's pairing, if it has one.
    pub fn state(&self, local: &str) -> anyhow::Result<Option<SyncState>> {
        Ok(self
            .conn()
            .query_row(
                &format!("SELECT {STATE_COLUMNS} FROM sync_state WHERE local_learner_id = ?1"),
                [local],
                state_row,
            )
            .optional()?)
    }

    /// Every paired profile.
    pub fn paired(&self) -> anyhow::Result<Vec<SyncState>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {STATE_COLUMNS} FROM sync_state ORDER BY local_learner_id"
        ))?;
        let rows = stmt.query_map([], state_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Records a new pairing with fresh cursors, and no file marks or
    /// pending files from any earlier pairing. `false` when the profile is
    /// already paired (nothing changes).
    pub fn add(
        &self,
        local: &str,
        server_url: &str,
        user_id: &str,
        user_name: &str,
        token: &str,
    ) -> anyhow::Result<bool> {
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let paired = tx
            .prepare("SELECT 1 FROM sync_state WHERE local_learner_id = ?1")?
            .exists([local])?;
        if paired {
            return Ok(false);
        }
        forget_files(&tx, local)?;
        tx.execute(
            "INSERT INTO sync_state
                 (local_learner_id, server_url, server_user_id, server_user_name, device_token)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![local, server_url, user_id, user_name, token],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// Forgets the pairing, the file marks and the pending files. Events,
    /// files and preferences stay.
    pub fn remove(&self, local: &str) -> anyhow::Result<bool> {
        let conn = self.conn();
        forget_files(&conn, local)?;
        Ok(conn.execute(
            "DELETE FROM sync_state WHERE local_learner_id = ?1",
            [local],
        )? == 1)
    }

    /// Keeps a pulled file whose module or lesson isn't installed here, to
    /// apply when it is. A later change to the same file replaces it.
    pub fn add_pending(&self, local: &str, f: &WorkFile) -> anyhow::Result<()> {
        self.conn().execute(
            "INSERT INTO pending_files
                 (local_learner_id, module_id, lesson_key, revision, name, seq, json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (local_learner_id, module_id, lesson_key, revision, name)
             DO UPDATE SET seq = excluded.seq, json = excluded.json
             WHERE excluded.seq > pending_files.seq",
            params![
                local,
                f.module_id,
                f.lesson_key,
                f.revision,
                f.name,
                f.seq,
                serde_json::to_string(f)?
            ],
        )?;
        Ok(())
    }

    /// The profile's pending files, oldest change first.
    pub fn pending(&self, local: &str) -> anyhow::Result<Vec<WorkFile>> {
        let conn = self.conn();
        let mut stmt = conn
            .prepare("SELECT json FROM pending_files WHERE local_learner_id = ?1 ORDER BY seq")?;
        let rows: Vec<String> = stmt
            .query_map([local], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        rows.iter().map(|j| Ok(serde_json::from_str(j)?)).collect()
    }

    /// A pending file was applied, or is no longer wanted.
    pub fn remove_pending(&self, local: &str, f: &WorkFile) -> anyhow::Result<()> {
        self.conn().execute(
            "DELETE FROM pending_files WHERE local_learner_id = ?1 AND module_id = ?2
               AND lesson_key = ?3 AND revision = ?4 AND name = ?5 AND seq = ?6",
            params![local, f.module_id, f.lesson_key, f.revision, f.name, f.seq],
        )?;
        Ok(())
    }

    pub fn set_pushed_seq(&self, local: &str, seq: i64) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE sync_state SET pushed_seq = ?2 WHERE local_learner_id = ?1",
            params![local, seq],
        )?;
        Ok(())
    }

    pub fn set_cursors(
        &self,
        local: &str,
        events_after: i64,
        files_after: i64,
    ) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE sync_state SET events_after = ?2, files_after = ?3 WHERE local_learner_id = ?1",
            params![local, events_after, files_after],
        )?;
        Ok(())
    }

    /// A sync finished at `at`.
    pub fn set_ok(&self, local: &str, at: i64) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE sync_state SET last_ok_at = ?2, last_error = NULL, offline = 0
             WHERE local_learner_id = ?1",
            params![local, at],
        )?;
        Ok(())
    }

    /// A sync stopped: why, and whether it was for want of the server.
    pub fn set_error(&self, local: &str, message: &str, offline: bool) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE sync_state SET last_error = ?2, offline = ?3 WHERE local_learner_id = ?1",
            params![local, message, offline],
        )?;
        Ok(())
    }

    /// The file's mark; the default (nothing known) when it has none.
    pub fn file_mark(&self, k: &FileKey) -> anyhow::Result<Option<FileMark>> {
        Ok(self
            .conn()
            .query_row(
                "SELECT base_seq, pushed_sha256 FROM file_sync
                 WHERE local_learner_id = ?1 AND module_id = ?2 AND lesson_key = ?3
                   AND revision = ?4 AND name = ?5",
                params![
                    k.local_learner_id,
                    k.module_id,
                    k.lesson_key,
                    k.revision,
                    k.name
                ],
                |r| {
                    Ok(FileMark {
                        base_seq: r.get(0)?,
                        pushed_sha256: r.get(1)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn set_file_mark(&self, k: &FileKey, mark: &FileMark) -> anyhow::Result<()> {
        self.conn().execute(
            "INSERT INTO file_sync
                 (local_learner_id, module_id, lesson_key, revision, name, base_seq, pushed_sha256)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (local_learner_id, module_id, lesson_key, revision, name)
             DO UPDATE SET base_seq = excluded.base_seq, pushed_sha256 = excluded.pushed_sha256",
            params![
                k.local_learner_id,
                k.module_id,
                k.lesson_key,
                k.revision,
                k.name,
                mark.base_seq,
                mark.pushed_sha256
            ],
        )?;
        Ok(())
    }

    /// The profile's stored JSON and when it was saved, and the save time
    /// last pushed (`None` if never).
    fn prefs_row(
        conn: &Connection,
        local: &str,
    ) -> anyhow::Result<Option<(String, i64, Option<i64>)>> {
        Ok(conn
            .query_row(
                "SELECT json, updated_at, pushed_at FROM local_prefs WHERE local_learner_id = ?1",
                [local],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?)
    }

    /// The profile's preferences, when they were saved, and the save time
    /// last pushed (`None` if never).
    pub fn prefs(&self, local: &str) -> anyhow::Result<Option<(Prefs, i64, Option<i64>)>> {
        match Self::prefs_row(&self.conn(), local)? {
            Some((json, at, pushed)) => Ok(Some((serde_json::from_str(&json)?, at, pushed))),
            None => Ok(None),
        }
    }

    /// The profile's stored JSON as it is pushed, keys this app doesn't
    /// know included, with the same times as [`SyncStore::prefs`].
    pub fn prefs_json(&self, local: &str) -> anyhow::Result<Option<StoredPrefs>> {
        match Self::prefs_row(&self.conn(), local)? {
            Some((json, at, pushed)) => match serde_json::from_str(&json)? {
                Value::Object(m) => Ok(Some((m, at, pushed))),
                _ => Ok(Some((Map::new(), at, pushed))),
            },
            None => Ok(None),
        }
    }

    /// The profile's preferences, or the defaults.
    pub fn current_prefs(&self, local: &str) -> anyhow::Result<Prefs> {
        Ok(self.prefs(local)?.map(|(p, _, _)| p).unwrap_or_default())
    }

    /// A save in this app (paired or not): merges into the preferences, to
    /// be pushed, and returns what they now are. Invalid ones are refused
    /// with a [`PrefsProblem`](crate::accounts::prefs::PrefsProblem).
    pub fn set_prefs(
        &self,
        local: &str,
        incoming: &Value,
        updated_at: i64,
    ) -> anyhow::Result<Prefs> {
        let (incoming, _) = prefs::check(incoming)?;
        let conn = self.conn();
        let stored = Self::prefs_row(&conn, local)?.map(|(j, _, _)| j);
        let (merged, kept) = prefs::merge(stored.as_deref(), &incoming)?;
        conn.execute(
            "INSERT INTO local_prefs (local_learner_id, json, updated_at, pushed_at)
             VALUES (?1, ?2, ?3, NULL)
             ON CONFLICT (local_learner_id) DO UPDATE SET
                 json = excluded.json, updated_at = excluded.updated_at, pushed_at = NULL",
            params![local, serde_json::to_string(&merged)?, updated_at],
        )?;
        Ok(kept)
    }

    /// The server's preferences, merged in unless the local ones are later
    /// (the last writer wins; a tie goes to the server, which keeps its own
    /// on a tie too, so both sides agree). Merged, not replaced: a server
    /// that sends this app fewer keys than it keeps (one that thinks it
    /// older) leaves the rest here. They need no push. `true` when kept.
    pub fn take_server_prefs(
        &self,
        local: &str,
        server: &Value,
        updated_at: i64,
    ) -> anyhow::Result<bool> {
        let Ok((server, _)) = prefs::check(server) else {
            return Ok(false);
        };
        let conn = self.conn();
        let stored = Self::prefs_row(&conn, local)?;
        if stored.as_ref().is_some_and(|(_, at, _)| *at > updated_at) {
            return Ok(false);
        }
        let Ok((merged, _)) = prefs::merge(stored.as_ref().map(|(j, _, _)| j.as_str()), &server)
        else {
            return Ok(false);
        };
        let n = conn.execute(
            "INSERT INTO local_prefs (local_learner_id, json, updated_at, pushed_at)
             VALUES (?1, ?2, ?3, ?3)
             ON CONFLICT (local_learner_id) DO UPDATE SET
                 json = excluded.json, updated_at = excluded.updated_at,
                 pushed_at = excluded.updated_at
             WHERE excluded.updated_at >= local_prefs.updated_at",
            params![local, serde_json::to_string(&merged)?, updated_at],
        )?;
        Ok(n == 1)
    }

    /// The preferences saved at `updated_at` reached the server (or it had
    /// newer ones). A later local save is still to push.
    pub fn prefs_pushed(&self, local: &str, updated_at: i64) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE local_prefs SET pushed_at = ?2
             WHERE local_learner_id = ?1 AND updated_at = ?2",
            params![local, updated_at],
        )?;
        Ok(())
    }
}

impl SyncStore {
    /// Records which server a downloaded module version came from. Kept
    /// here, not beside the module, so a bundle can't claim another origin.
    pub fn set_module_source(
        &self,
        module_id: &str,
        version: &str,
        server_origin: &str,
        at: i64,
    ) -> anyhow::Result<()> {
        self.conn().execute(
            "INSERT INTO module_sources (module_id, version, server_origin, installed_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (module_id, version) DO UPDATE SET
                 server_origin = excluded.server_origin, installed_at = excluded.installed_at",
            params![module_id, version, server_origin, at],
        )?;
        Ok(())
    }

    /// The server a downloaded module version came from, or
    /// [`UNKNOWN_ORIGIN`] for a folder with no record (copied in by hand,
    /// or downloaded before origins were recorded).
    pub fn module_source(&self, module_id: &str, version: &str) -> anyhow::Result<String> {
        Ok(self
            .conn()
            .query_row(
                "SELECT server_origin FROM module_sources WHERE module_id = ?1 AND version = ?2",
                params![module_id, version],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or_else(|| UNKNOWN_ORIGIN.to_string()))
    }

    /// The person agreed to run this module version's code, as downloaded
    /// from `server_origin`. Per computer: the code runs as its user,
    /// whichever profile is open.
    pub fn trust_module(
        &self,
        module_id: &str,
        version: &str,
        server_origin: &str,
        at: i64,
    ) -> anyhow::Result<()> {
        self.conn().execute(
            "INSERT OR IGNORE INTO module_trust (module_id, version, server_origin, trusted_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![module_id, version, server_origin, at],
        )?;
        Ok(())
    }

    /// Whether this exact version, from this origin, is trusted.
    pub fn is_trusted(
        &self,
        module_id: &str,
        version: &str,
        server_origin: &str,
    ) -> anyhow::Result<bool> {
        Ok(self
            .conn()
            .prepare(
                "SELECT 1 FROM module_trust
                 WHERE module_id = ?1 AND version = ?2 AND server_origin = ?3",
            )?
            .exists(params![module_id, version, server_origin])?)
    }
}

/// The origin of a downloaded module with no `module_sources` row.
pub const UNKNOWN_ORIGIN: &str = "unknown";

/// Drops a profile's file marks and pending files.
fn forget_files(conn: &Connection, local: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM file_sync WHERE local_learner_id = ?1", [local])?;
    conn.execute(
        "DELETE FROM pending_files WHERE local_learner_id = ?1",
        [local],
    )?;
    Ok(())
}
