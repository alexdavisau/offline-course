//! Working files on the server: each user's lesson files and
//! answer drafts, kept as rows in `progress.db`. The server never writes
//! them to disk and never runs them.
//!
//! Every change takes the next number from the user's own counter
//! (`user_seq`), so `seq` orders a user's changes whatever the devices'
//! clocks say; it is the sync cursor (`since`). A deletion is a change too:
//! the row stays as a tombstone (`deleted`, empty content) under a new
//! `seq`, so a device past the old cursor still hears of it.

use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};

use super::{unix_seconds, Clock};

/// The largest working file, in bytes.
pub const MAX_FILE_BYTES: usize = 256 * 1024;
/// The most one lesson revision may hold for a user, conflict copies included.
pub const MAX_LESSON_BYTES: usize = 2 * 1024 * 1024;
/// What a losing version is kept as: `<name>.conflict`.
pub const CONFLICT_SUFFIX: &str = ".conflict";
/// How far in the past a device's `edited_at` may be: 400 days.
pub const MAX_EDIT_AGE_SECS: i64 = 400 * 24 * 60 * 60;
/// How far ahead of the server's clock a device's `edited_at` may be.
pub const MAX_CLOCK_AHEAD_SECS: i64 = 300;
/// The refusal for an `edited_at` outside those bounds.
pub const BAD_CLOCK: &str = "device clock looks wrong";

/// [`FileError::BadClock`] unless `edited_at` is Unix seconds no older
/// than [`MAX_EDIT_AGE_SECS`] and no more than [`MAX_CLOCK_AHEAD_SECS`]
/// ahead of `now`. Sync also bounds preference times with it.
pub fn check_edited_at(edited_at: i64, now: i64) -> Result<(), FileError> {
    if edited_at <= 0
        || edited_at < now - MAX_EDIT_AGE_SECS
        || edited_at > now + MAX_CLOCK_AHEAD_SECS
    {
        return Err(FileError::BadClock);
    }
    Ok(())
}

/// `<name>.conflict`.
pub fn conflict_name(name: &str) -> String {
    format!("{name}{CONFLICT_SUFFIX}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkFile {
    pub user_id: String,
    pub module_id: String,
    pub lesson_key: String,
    pub revision: i64,
    pub name: String,
    /// Empty for a tombstone.
    pub content: String,
    /// Unix seconds, from the device that made the edit.
    pub edited_at: i64,
    pub device_id: String,
    pub seq: i64,
    /// A tombstone: the file was deleted at `seq`. Only `since` returns these.
    pub deleted: bool,
}

/// What a write did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum PutOutcome {
    /// Written as the file, under this new `seq`.
    Stored { seq: i64 },
    /// Both sides changed since `base_seq`. The later edit holds the name,
    /// re-stamped at `winner_seq` either way, so every device pulls the
    /// resolution; the other is kept as `loser_name`.
    Conflict { winner_seq: i64, loser_name: String },
    /// The stored content was already this; nothing was written. `seq` is
    /// the stored one, so the device can move its base forward.
    Unchanged { seq: i64 },
    /// A device's deletion was applied: the row is a tombstone at `seq`.
    Deleted { seq: i64 },
}

impl PutOutcome {
    /// The `seq` the name holds after this write.
    pub fn seq(&self) -> i64 {
        match self {
            PutOutcome::Stored { seq }
            | PutOutcome::Unchanged { seq }
            | PutOutcome::Deleted { seq } => *seq,
            PutOutcome::Conflict { winner_seq, .. } => *winner_seq,
        }
    }
}

#[derive(Debug)]
pub enum FileError {
    /// Over [`MAX_FILE_BYTES`] or [`MAX_LESSON_BYTES`]; the message is for the person.
    TooLarge(String),
    /// `edited_at` is not Unix seconds within the allowed window ([`BAD_CLOCK`]).
    BadClock,
    /// A `.conflict` name: only the store makes those.
    ConflictName(String),
    /// A page save whose conflict would replace another device's waiting
    /// `<name>.conflict` copy ([`ConflictGuard::KeepOtherDevices`]); nothing
    /// was written. Holds the file's name.
    UnresolvedConflict(String),
    /// A dismiss of a `.conflict` copy the page saw at an older `seq`: the
    /// copy changed since it was shown, so nothing was deleted. Holds the
    /// copy's name.
    CopyChanged(String),
    Db(rusqlite::Error),
}

/// What a conflict may do to an existing `<name>.conflict` copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictGuard {
    /// Replace it (a sync push: the device already holds both versions).
    Replace,
    /// Refuse to replace a live copy with different content made by a
    /// device other than the writer's (a page save): someone has to use
    /// or dismiss it first, so that device's version is never lost.
    KeepOtherDevices,
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::TooLarge(msg) => write!(f, "{msg}"),
            FileError::BadClock => write!(f, "{BAD_CLOCK}"),
            FileError::ConflictName(n) => write!(f, "{n} is kept by the server; it can't be saved"),
            FileError::UnresolvedConflict(n) => write!(
                f,
                "{n} has another device's copy waiting: use it or dismiss it first"
            ),
            FileError::CopyChanged(n) => write!(f, "{n} changed since it was shown: choose again"),
            FileError::Db(e) => write!(f, "working files database: {e}"),
        }
    }
}

impl std::error::Error for FileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FileError::Db(e) => Some(e),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for FileError {
    fn from(e: rusqlite::Error) -> Self {
        FileError::Db(e)
    }
}

/// Which lesson revision a file belongs to.
struct Place<'a> {
    user: &'a str,
    module: &'a str,
    key: &'a str,
    revision: i64,
}

/// Deletes every working file (tombstones and conflict copies included)
/// and the change counter of `team_id`, a table's `team:` id, on `conn`
/// (inside the caller's transaction): only a test event's delete does this.
/// No device ever syncs a table's files, so no tombstone is needed and none
/// is left. Any other id is refused. Returns how many files went.
pub fn delete_team_files(conn: &Connection, team_id: &str) -> anyhow::Result<usize> {
    if !crate::progress::is_team_id(team_id) {
        anyhow::bail!("only a table's working files can be deleted");
    }
    if !crate::db::has_table(conn, "work_files")? {
        return Ok(0);
    }
    let n = conn.execute("DELETE FROM work_files WHERE user_id = ?1", [team_id])?;
    conn.execute("DELETE FROM user_seq WHERE user_id = ?1", [team_id])?;
    Ok(n)
}

pub struct FileStore {
    conn: Mutex<Connection>,
    clock: Arc<dyn Clock>,
    /// The server's own device id, for edits made in its web pages.
    device_id: String,
}

const COLUMNS: &str =
    "user_id, module_id, lesson_key, revision, name, content, edited_at, device_id, seq, deleted";

const PLACE: &str = "user_id = ?1 AND module_id = ?2 AND lesson_key = ?3 AND revision = ?4";

fn row(r: &rusqlite::Row) -> rusqlite::Result<WorkFile> {
    Ok(WorkFile {
        user_id: r.get(0)?,
        module_id: r.get(1)?,
        lesson_key: r.get(2)?,
        revision: r.get(3)?,
        name: r.get(4)?,
        content: r.get(5)?,
        edited_at: r.get(6)?,
        device_id: r.get(7)?,
        seq: r.get(8)?,
        deleted: r.get(9)?,
    })
}

impl FileStore {
    /// Opens `progress.db` through `db::open` and creates the tables.
    /// `device_id` and `clock` stamp the edits made through the server's
    /// own pages ([`save`](Self::save)); `clock` also bounds `edited_at`.
    pub fn open(path: &Path, clock: Arc<dyn Clock>, device_id: &str) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(
            &mut conn,
            "CREATE TABLE IF NOT EXISTS user_seq (
                 user_id TEXT PRIMARY KEY,
                 seq INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS work_files (
                 user_id TEXT NOT NULL,
                 module_id TEXT NOT NULL,
                 lesson_key TEXT NOT NULL,
                 revision INTEGER NOT NULL,
                 name TEXT NOT NULL,
                 content TEXT NOT NULL,
                 edited_at INTEGER NOT NULL,
                 device_id TEXT NOT NULL,
                 seq INTEGER NOT NULL,
                 deleted INTEGER NOT NULL DEFAULT 0,
                 PRIMARY KEY (user_id, module_id, lesson_key, revision, name)
             );
             CREATE INDEX IF NOT EXISTS work_files_seq ON work_files (user_id, seq);",
        )?;
        migrate_deleted(&mut conn)?;
        Ok(FileStore {
            conn: Mutex::new(conn),
            clock,
            device_id: device_id.to_string(),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn now(&self) -> i64 {
        unix_seconds(self.clock.now())
    }

    /// A live file; `None` when there is none or it was deleted.
    pub fn get(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
    ) -> Result<Option<WorkFile>, FileError> {
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        Ok(fetch(&self.conn(), &place, name)?.filter(|f| !f.deleted))
    }

    /// Whether the user deleted the file: its row is a tombstone. A file
    /// they never had is not deleted.
    pub fn is_deleted(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
    ) -> Result<bool, FileError> {
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        Ok(fetch(&self.conn(), &place, name)?.is_some_and(|f| f.deleted))
    }

    /// Every live file of one lesson revision, by name.
    pub fn list(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
    ) -> Result<Vec<WorkFile>, FileError> {
        let conn = self.conn();
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        Ok(live_rows(&conn, &place)?)
    }

    /// Writes `content` as `name` from a device that last saw `base_seq`.
    /// With no live row, or `base_seq` equal to the row's `seq`,
    /// it is stored. The same content is `Unchanged`. Otherwise both sides
    /// changed: the later `edited_at` holds the name (a tie goes to the
    /// higher `device_id`, then to this write) and the other is kept as
    /// `<name>.conflict`, replacing any earlier conflict copy.
    ///
    /// `edited_at` must be Unix seconds no older than 400 days and no more
    /// than 5 minutes ahead of the server ([`FileError::BadClock`]), so a
    /// wrong clock or milliseconds can't win every later conflict. A
    /// `.conflict` name is refused: only the store makes those.
    ///
    /// The 2 MB lesson cap counts a conflict's kept copy too, so near the
    /// cap a winning write can be refused (413) for its loser's sake. The
    /// refusal is loud; dropping the loser instead would lose an edit.
    #[allow(clippy::too_many_arguments)]
    pub fn put(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
        content: &str,
        edited_at: i64,
        device_id: &str,
        base_seq: Option<i64>,
    ) -> Result<PutOutcome, FileError> {
        let edit = Edit {
            content,
            edited_at,
            device_id,
        };
        self.put_guarded(
            user,
            module,
            key,
            revision,
            name,
            edit,
            base_seq,
            ConflictGuard::Replace,
        )
    }

    /// [`put`](Self::put) in its own write transaction, with `guard`.
    #[allow(clippy::too_many_arguments)]
    fn put_guarded(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
        incoming: Edit,
        base_seq: Option<i64>,
        guard: ConflictGuard,
    ) -> Result<PutOutcome, FileError> {
        check_edited_at(incoming.edited_at, self.now())?;
        let mut conn = self.conn();
        // IMMEDIATE: the read, the size check and the write see one state.
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        let outcome = write(&tx, &place, name, incoming, base_seq, guard)?;
        tx.commit()?;
        Ok(outcome)
    }

    /// [`put`](Self::put) inside the caller's open write transaction on
    /// `conn` (any connection to `progress.db`), which the caller commits
    /// or rolls back: a sync push applies its whole batch this way.
    #[allow(clippy::too_many_arguments)]
    pub fn put_in(
        &self,
        conn: &Connection,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
        content: &str,
        edited_at: i64,
        device_id: &str,
        base_seq: Option<i64>,
    ) -> Result<PutOutcome, FileError> {
        check_edited_at(edited_at, self.now())?;
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        let incoming = Edit {
            content,
            edited_at,
            device_id,
        };
        write(
            conn,
            &place,
            name,
            incoming,
            base_seq,
            ConflictGuard::Replace,
        )
    }

    /// A device's deletion of `name` (a dismissed `.conflict` copy, or a
    /// file a local Reset removed), inside the caller's open write
    /// transaction. It applies only when the device had seen the stored
    /// version (`base_seq` is its `seq`): the row becomes a tombstone under
    /// a new `seq` ([`PutOutcome::Deleted`]). A newer version the device
    /// hadn't seen is kept and re-stamped under a new `seq`, so the device
    /// pulls it back ([`PutOutcome::Unchanged`] with that `seq`). With no
    /// live row nothing changes (`Unchanged`, `seq` 0 when there was none).
    #[allow(clippy::too_many_arguments)]
    pub fn delete_in(
        &self,
        conn: &Connection,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
        edited_at: i64,
        base_seq: Option<i64>,
    ) -> Result<PutOutcome, FileError> {
        check_edited_at(edited_at, self.now())?;
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        let stored = match fetch(conn, &place, name)? {
            Some(f) if !f.deleted => f,
            Some(f) => return Ok(PutOutcome::Unchanged { seq: f.seq }),
            None => return Ok(PutOutcome::Unchanged { seq: 0 }),
        };
        if base_seq == Some(stored.seq) {
            tombstone(conn, &place, name, edited_at)?;
            let seq = fetch(conn, &place, name)?.map_or(0, |f| f.seq);
            return Ok(PutOutcome::Deleted { seq });
        }
        let kept = Edit {
            content: &stored.content,
            edited_at: stored.edited_at,
            device_id: &stored.device_id,
        };
        let seq = upsert(conn, &place, name, &kept)?;
        Ok(PutOutcome::Unchanged { seq })
    }

    /// An edit made in the server's own pages: [`put`](Self::put) stamped
    /// with the server's device id and the time now. A page that read the
    /// file at `base_seq` and saves after another device goes through the
    /// same conflict rule, so neither version is lost; but where its loser
    /// would replace another device's waiting `.conflict` copy, nothing is
    /// written ([`FileError::UnresolvedConflict`]).
    #[allow(clippy::too_many_arguments)]
    pub fn save(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
        content: &str,
        base_seq: Option<i64>,
    ) -> Result<PutOutcome, FileError> {
        let edit = Edit {
            content,
            edited_at: self.now(),
            device_id: &self.device_id,
        };
        self.put_guarded(
            user,
            module,
            key,
            revision,
            name,
            edit,
            base_seq,
            ConflictGuard::KeepOtherDevices,
        )
    }

    /// Deletes one file, leaving a tombstone under a new `seq`; `false`
    /// when there was no live file.
    pub fn delete(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
    ) -> Result<bool, FileError> {
        self.dismiss(user, module, key, revision, name, None)
    }

    /// [`delete`](Self::delete), but only of the version a page saw: with
    /// `seen`, a live file stored at another `seq` (a newer save replaced
    /// it since) is left as it is ([`FileError::CopyChanged`]). So a
    /// Dismiss or a Use it acts only on the copy the person was shown.
    pub fn dismiss(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        name: &str,
        seen: Option<i64>,
    ) -> Result<bool, FileError> {
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let (Some(seen), Some(live)) = (seen, fetch(&tx, &place, name)?.filter(|f| !f.deleted)) {
            if live.seq != seen {
                return Err(FileError::CopyChanged(name.to_string()));
            }
        }
        let found = tombstone(&tx, &place, name, self.now())?;
        tx.commit()?;
        Ok(found)
    }

    /// Discards the user's edits to one lesson in a single transaction.
    /// Each live file of `revision` named in `starters` is set back to its
    /// starter (a write, so other devices hear of it); every other file of
    /// the lesson, conflict copies and older revisions included, becomes a
    /// tombstone. A deleted file of `revision` named in `restore` (one with
    /// a real starter) gets its starter back too, as a reset working copy
    /// does.
    pub fn reset(
        &self,
        user: &str,
        module: &str,
        key: &str,
        revision: i64,
        starters: &HashMap<String, String>,
        restore: &[&str],
    ) -> Result<(), FileError> {
        let now = self.now();
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rows: Vec<WorkFile> = {
            let mut stmt = tx.prepare(&format!(
                "SELECT {COLUMNS} FROM work_files
                 WHERE user_id = ?1 AND module_id = ?2 AND lesson_key = ?3 AND deleted = 0
                   AND revision <= ?4"
            ))?;
            let rows = stmt
                .query_map(params![user, module, key, revision], row)?
                .collect::<Result<_, _>>()?;
            rows
        };
        for f in rows {
            let place = Place {
                user,
                module,
                key,
                revision: f.revision,
            };
            match starters.get(&f.name).filter(|_| f.revision == revision) {
                Some(start) if *start == f.content => {}
                Some(start) => {
                    let edit = Edit {
                        content: start,
                        edited_at: now,
                        device_id: &self.device_id,
                    };
                    upsert(&tx, &place, &f.name, &edit)?;
                }
                None => {
                    tombstone(&tx, &place, &f.name, now)?;
                }
            }
        }
        let place = Place {
            user,
            module,
            key,
            revision,
        };
        for name in restore {
            let Some(start) = starters.get(*name) else {
                continue;
            };
            if fetch(&tx, &place, name)?.is_some_and(|f| f.deleted) {
                let edit = Edit {
                    content: start,
                    edited_at: now,
                    device_id: &self.device_id,
                };
                upsert(&tx, &place, name, &edit)?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Up to `limit` of the user's changes after `seq`, oldest first,
    /// tombstones included. The last one's `seq` is the next cursor; fewer
    /// than `limit` means there is no more.
    pub fn since(&self, user: &str, seq: i64, limit: usize) -> Result<Vec<WorkFile>, FileError> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {COLUMNS} FROM work_files WHERE user_id = ?1 AND seq > ?2 ORDER BY seq LIMIT ?3"
        ))?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let rows = stmt
            .query_map(params![user, seq, limit], row)?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }
}

/// The conflict rule of [`FileStore::put`], on `conn` inside an open
/// write transaction; the caller commits. `guard` says whether the loser
/// may replace another device's `.conflict` copy.
fn write(
    conn: &Connection,
    place: &Place,
    name: &str,
    incoming: Edit,
    base_seq: Option<i64>,
    guard: ConflictGuard,
) -> Result<PutOutcome, FileError> {
    if name.ends_with(CONFLICT_SUFFIX) {
        return Err(FileError::ConflictName(name.to_string()));
    }
    check_file_size(name, incoming.content)?;
    // A tombstone is no file: the write revives the row.
    let stored = fetch(conn, place, name)?.filter(|f| !f.deleted);
    let stored = match stored {
        Some(s) if s.content == incoming.content => {
            return Ok(PutOutcome::Unchanged { seq: s.seq })
        }
        Some(s) if base_seq != Some(s.seq) => s,
        _ => {
            check_lesson_size(conn, place, &[(name, incoming.content)])?;
            let seq = upsert(conn, place, name, &incoming)?;
            return Ok(PutOutcome::Stored { seq });
        }
    };
    let loser_name = conflict_name(name);
    let kept = Edit {
        content: &stored.content,
        edited_at: stored.edited_at,
        device_id: &stored.device_id,
    };
    let incoming_wins =
        (incoming.edited_at, incoming.device_id) >= (stored.edited_at, stored.device_id.as_str());
    let writer = incoming.device_id;
    let (winner, loser) = if incoming_wins {
        (incoming, kept)
    } else {
        (kept, incoming)
    };
    if guard == ConflictGuard::KeepOtherDevices {
        let waiting = fetch(conn, place, &loser_name)?.filter(|f| !f.deleted);
        if waiting.is_some_and(|w| w.content != loser.content && w.device_id != writer) {
            return Err(FileError::UnresolvedConflict(name.to_string()));
        }
    }
    check_lesson_size(
        conn,
        place,
        &[(name, winner.content), (&loser_name, loser.content)],
    )?;
    // The winner takes a new seq even when it was already stored, so a
    // device whose cursor is past its old seq still pulls the resolution.
    let winner_seq = upsert(conn, place, name, &winner)?;
    upsert(conn, place, &loser_name, &loser)?;
    Ok(PutOutcome::Conflict {
        winner_seq,
        loser_name,
    })
}

/// One version of a file's text and who made it when.
struct Edit<'a> {
    content: &'a str,
    edited_at: i64,
    device_id: &'a str,
}

/// Adds `deleted` to a `work_files` table made before tombstones.
fn migrate_deleted(conn: &mut Connection) -> anyhow::Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let has: bool = tx.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('work_files') WHERE name = 'deleted'",
        [],
        |r| r.get::<_, i64>(0).map(|n| n > 0),
    )?;
    if !has {
        tx.execute_batch("ALTER TABLE work_files ADD COLUMN deleted INTEGER NOT NULL DEFAULT 0;")?;
    }
    tx.commit()?;
    Ok(())
}

/// A row, tombstone or not.
fn fetch(conn: &Connection, p: &Place, name: &str) -> rusqlite::Result<Option<WorkFile>> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM work_files WHERE {PLACE} AND name = ?5"),
        params![p.user, p.module, p.key, p.revision, name],
        row,
    )
    .optional()
}

fn live_rows(conn: &Connection, p: &Place) -> rusqlite::Result<Vec<WorkFile>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM work_files WHERE {PLACE} AND deleted = 0 ORDER BY name"
    ))?;
    let rows = stmt
        .query_map(params![p.user, p.module, p.key, p.revision], row)?
        .collect();
    rows
}

/// The user's next `seq`.
fn next_seq(tx: &Connection, user: &str) -> rusqlite::Result<i64> {
    tx.query_row(
        "INSERT INTO user_seq (user_id, seq) VALUES (?1, 1)
         ON CONFLICT (user_id) DO UPDATE SET seq = seq + 1
         RETURNING seq",
        [user],
        |r| r.get(0),
    )
}

/// Writes the row, live, under the user's next `seq`.
fn upsert(tx: &Connection, p: &Place, name: &str, e: &Edit) -> rusqlite::Result<i64> {
    let seq = next_seq(tx, p.user)?;
    tx.execute(
        "INSERT INTO work_files (user_id, module_id, lesson_key, revision, name, content, edited_at, device_id, seq, deleted)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0)
         ON CONFLICT (user_id, module_id, lesson_key, revision, name) DO UPDATE SET
             content = excluded.content, edited_at = excluded.edited_at,
             device_id = excluded.device_id, seq = excluded.seq, deleted = 0",
        params![p.user, p.module, p.key, p.revision, name, e.content, e.edited_at, e.device_id, seq],
    )?;
    Ok(seq)
}

/// Turns a live row into a tombstone under a new `seq`; `false` if none.
fn tombstone(tx: &Connection, p: &Place, name: &str, at: i64) -> rusqlite::Result<bool> {
    if fetch(tx, p, name)?.is_none_or(|f| f.deleted) {
        return Ok(false);
    }
    let seq = next_seq(tx, p.user)?;
    tx.execute(
        &format!(
            "UPDATE work_files SET deleted = 1, content = '', edited_at = ?6, seq = ?7
             WHERE {PLACE} AND name = ?5"
        ),
        params![p.user, p.module, p.key, p.revision, name, at, seq],
    )?;
    Ok(true)
}

fn check_file_size(name: &str, content: &str) -> Result<(), FileError> {
    if content.len() > MAX_FILE_BYTES {
        return Err(FileError::TooLarge(format!(
            "{name} is over {} KB, the most a working file can hold",
            MAX_FILE_BYTES / 1024
        )));
    }
    Ok(())
}

/// Refuses writes that would take the lesson revision over
/// [`MAX_LESSON_BYTES`]. `writes` replace the rows of the same name.
fn check_lesson_size(tx: &Connection, p: &Place, writes: &[(&str, &str)]) -> Result<(), FileError> {
    let mut stmt = tx.prepare(&format!(
        "SELECT name, length(CAST(content AS BLOB)) FROM work_files WHERE {PLACE} AND deleted = 0"
    ))?;
    let rows: Vec<(String, i64)> = stmt
        .query_map(params![p.user, p.module, p.key, p.revision], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?
        .collect::<Result<_, _>>()?;
    let kept: i64 = rows
        .into_iter()
        .filter(|(name, _)| !writes.iter().any(|(w, _)| w == name))
        .map(|(_, n)| n)
        .sum();
    let added: usize = writes.iter().map(|(_, c)| c.len()).sum();
    if kept as usize + added > MAX_LESSON_BYTES {
        return Err(FileError::TooLarge(format!(
            "this lesson's files would be over {} MB together",
            MAX_LESSON_BYTES / (1024 * 1024)
        )));
    }
    Ok(())
}
