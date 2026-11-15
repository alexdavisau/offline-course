//! Saved answers for a deleted course (PWA design section 3.6), in
//! `progress.db`: `offline_saved` holds each answer a phone sent for a
//! course the server no longer loads, one row per answer, until that
//! version is imported again ([`crate::web::replay_saved`]) or an admin
//! says **I've permanently deleted it**. `offline_purged` marks each
//! course version deleted for good: from then on late answers for it are
//! accepted and discarded, until it is imported again.

use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;
use serde_json::Value;

/// The two tables. Additive only.
pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS offline_saved (
    change_id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    module_id TEXT NOT NULL,
    module_version TEXT NOT NULL,
    lesson_key TEXT NOT NULL,
    revision INTEGER NOT NULL,
    given TEXT NOT NULL,
    phone_passed INTEGER NOT NULL,
    at INTEGER NOT NULL,
    received_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS offline_saved_version ON offline_saved (module_id, module_version);
CREATE TABLE IF NOT EXISTS offline_purged (
    module_id TEXT NOT NULL,
    module_version TEXT NOT NULL,
    purged_by TEXT NOT NULL,
    purged_at INTEGER NOT NULL,
    PRIMARY KEY (module_id, module_version)
);
";

/// One saved answer: who gave it, where, what they gave (as the phone
/// sent it: a string, or one per box), the phone's verdict and when it
/// was made (`at`, the server's time when the phone's clock was wrong).
#[derive(Debug, Clone, PartialEq)]
pub struct SavedAnswer {
    pub change_id: String,
    pub user_id: String,
    pub module_id: String,
    pub module_version: String,
    pub lesson_key: String,
    pub revision: u32,
    pub given: Value,
    pub phone_passed: bool,
    pub at: i64,
    pub received_at: i64,
}

/// What [`SavedStore::save`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveOutcome {
    /// A new row.
    New,
    /// This person's row was already there (the phone sent it again).
    Already,
    /// The version was permanently deleted: nothing kept.
    Discarded,
    /// Another person's row holds this change id: nothing kept.
    Taken,
}

/// The notice's line for one course version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SavedSummary {
    pub module_id: String,
    pub module_version: String,
    pub answers: u64,
    pub people: u64,
    /// When the earliest and latest of them were made.
    pub first: i64,
    pub last: i64,
}

pub struct SavedStore {
    conn: Mutex<Connection>,
    /// Serialises the permanently deleted marks (fix round 1, I1): a purge
    /// and an import's clear-and-replay never interleave.
    marks: Mutex<()>,
}

impl std::fmt::Debug for SavedStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SavedStore")
    }
}

impl SavedStore {
    /// Opens `progress.db` through `db::open` and creates the tables.
    pub fn open(path: &std::path::Path) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(&mut conn, SCHEMA)?;
        Ok(SavedStore {
            conn: Mutex::new(conn),
            marks: Mutex::new(()),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Holds the marks: [`purge`](Self::purge) and
    /// [`clear_purge`](Self::clear_purge) need it, so a purge and an
    /// import's clear and replay (or the purge route's "is it loaded"
    /// check and its purge) happen one after the other.
    pub fn hold_marks(&self) -> MarksHold<'_> {
        MarksHold {
            _guard: self.marks.lock().unwrap_or_else(|e| e.into_inner()),
        }
    }

    /// Keeps `a` unless its version is marked permanently deleted, in one
    /// IMMEDIATE transaction, so a purge can never land between the check
    /// and the write. `since` is when that version was last installed or
    /// activated: a mark from before then is stale and discards nothing.
    pub fn save(&self, a: &SavedAnswer, since: Option<i64>) -> anyhow::Result<SaveOutcome> {
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(at) = purged_at(&tx, &a.module_id, &a.module_version)? {
            if since.is_none_or(|s| at >= s) {
                return Ok(SaveOutcome::Discarded);
            }
        }
        let owner: Option<String> = tx
            .query_row(
                "SELECT user_id FROM offline_saved WHERE change_id = ?1",
                [&a.change_id],
                |r| r.get(0),
            )
            .optional()?;
        let out = match owner {
            Some(o) if o == a.user_id => SaveOutcome::Already,
            Some(_) => SaveOutcome::Taken,
            None => {
                tx.execute(
                    "INSERT INTO offline_saved (change_id, user_id, module_id, module_version, \
                     lesson_key, revision, given, phone_passed, at, received_at) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                    params![
                        a.change_id,
                        a.user_id,
                        a.module_id,
                        a.module_version,
                        a.lesson_key,
                        a.revision,
                        a.given.to_string(),
                        a.phone_passed,
                        a.at,
                        a.received_at
                    ],
                )?;
                SaveOutcome::New
            }
        };
        tx.commit()?;
        Ok(out)
    }

    /// The saved answers for `module_id` at `version`, oldest first.
    pub fn answers_for(&self, module_id: &str, version: &str) -> anyhow::Result<Vec<SavedAnswer>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT change_id, user_id, module_id, module_version, lesson_key, revision, given, \
             phone_passed, at, received_at FROM offline_saved \
             WHERE module_id = ?1 AND module_version = ?2 ORDER BY at, change_id",
        )?;
        let rows = stmt.query_map(params![module_id, version], |r| {
            let given: String = r.get(6)?;
            Ok(SavedAnswer {
                change_id: r.get(0)?,
                user_id: r.get(1)?,
                module_id: r.get(2)?,
                module_version: r.get(3)?,
                lesson_key: r.get(4)?,
                revision: r.get(5)?,
                // Written from a `Value`, so it reads back; `null` otherwise.
                given: serde_json::from_str(&given).unwrap_or(Value::Null),
                phone_passed: r.get(7)?,
                at: r.get(8)?,
                received_at: r.get(9)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Deletes one saved answer (it has been recorded).
    pub fn forget(&self, change_id: &str) -> anyhow::Result<()> {
        self.conn().execute(
            "DELETE FROM offline_saved WHERE change_id = ?1",
            [change_id],
        )?;
        Ok(())
    }

    /// The notice: per course version, how many answers from how many
    /// people, and when the first and last were made, by id and version.
    pub fn summary(&self) -> anyhow::Result<Vec<SavedSummary>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT module_id, module_version, COUNT(*), COUNT(DISTINCT user_id), MIN(at), MAX(at) \
             FROM offline_saved GROUP BY module_id, module_version \
             ORDER BY module_id, module_version",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(SavedSummary {
                module_id: r.get(0)?,
                module_version: r.get(1)?,
                answers: r.get(2)?,
                people: r.get(3)?,
                first: r.get(4)?,
                last: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// **I've permanently deleted it**: deletes the saved answers for
    /// `module_id` at `version` and marks that version, as `by` at `now`,
    /// in one IMMEDIATE transaction. How many were deleted; with none,
    /// nothing is marked.
    pub fn purge(
        &self,
        _hold: &MarksHold<'_>,
        module_id: &str,
        version: &str,
        by: &str,
        now: i64,
    ) -> anyhow::Result<usize> {
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "DELETE FROM offline_saved WHERE module_id = ?1 AND module_version = ?2",
            params![module_id, version],
        )?;
        if n > 0 {
            tx.execute(
                "INSERT INTO offline_purged (module_id, module_version, purged_by, purged_at) \
                 VALUES (?1, ?2, ?3, ?4) ON CONFLICT (module_id, module_version) \
                 DO UPDATE SET purged_by = excluded.purged_by, purged_at = excluded.purged_at",
                params![module_id, version, by, now],
            )?;
        }
        tx.commit()?;
        Ok(n)
    }

    /// Whether `module_id` at `version` is marked permanently deleted.
    pub fn is_purged(&self, module_id: &str, version: &str) -> anyhow::Result<bool> {
        Ok(purged_at(&self.conn(), module_id, version)?.is_some())
    }

    /// Removes the permanently deleted mark (that version was imported
    /// again): `true` when there was one.
    pub fn clear_purge(
        &self,
        _hold: &MarksHold<'_>,
        module_id: &str,
        version: &str,
    ) -> anyhow::Result<bool> {
        let n = self.conn().execute(
            "DELETE FROM offline_purged WHERE module_id = ?1 AND module_version = ?2",
            params![module_id, version],
        )?;
        Ok(n > 0)
    }
}

/// Proof the marks are held: see [`SavedStore::hold_marks`].
pub struct MarksHold<'a> {
    _guard: std::sync::MutexGuard<'a, ()>,
}

/// When `module_id` at `version` was marked permanently deleted, if it is.
fn purged_at(conn: &Connection, module_id: &str, version: &str) -> rusqlite::Result<Option<i64>> {
    conn.query_row(
        "SELECT purged_at FROM offline_purged WHERE module_id = ?1 AND module_version = ?2",
        params![module_id, version],
        |r| r.get(0),
    )
    .optional()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn answer(id: &str, user: &str, at: i64) -> SavedAnswer {
        SavedAnswer {
            change_id: id.into(),
            user_id: user.into(),
            module_id: "larch".into(),
            module_version: "1.0.0".into(),
            lesson_key: "colour".into(),
            revision: 1,
            given: json!(["a", "b"]),
            phone_passed: true,
            at,
            received_at: at + 5,
        }
    }

    #[test]
    fn saves_once_and_purges_for_good() {
        let dir = tempfile::tempdir().unwrap();
        let s = SavedStore::open(&dir.path().join("progress.db")).unwrap();
        assert_eq!(
            s.save(&answer("c1", "u1", 10), None).unwrap(),
            SaveOutcome::New
        );
        assert_eq!(
            s.save(&answer("c1", "u1", 10), None).unwrap(),
            SaveOutcome::Already
        );
        assert_eq!(
            s.save(&answer("c1", "u2", 10), None).unwrap(),
            SaveOutcome::Taken
        );
        assert_eq!(
            s.save(&answer("c2", "u2", 30), None).unwrap(),
            SaveOutcome::New
        );
        assert_eq!(
            s.answers_for("larch", "1.0.0").unwrap()[0],
            answer("c1", "u1", 10)
        );
        assert_eq!(
            s.summary().unwrap(),
            vec![SavedSummary {
                module_id: "larch".into(),
                module_version: "1.0.0".into(),
                answers: 2,
                people: 2,
                first: 10,
                last: 30,
            }]
        );
        assert_eq!(
            s.purge(&s.hold_marks(), "larch", "2.0.0", "admin", 50)
                .unwrap(),
            0
        );
        assert!(!s.is_purged("larch", "2.0.0").unwrap());
        assert_eq!(
            s.purge(&s.hold_marks(), "larch", "1.0.0", "admin", 50)
                .unwrap(),
            2
        );
        assert!(s.is_purged("larch", "1.0.0").unwrap());
        assert!(s.summary().unwrap().is_empty());
        assert_eq!(
            s.save(&answer("c3", "u1", 60), None).unwrap(),
            SaveOutcome::Discarded
        );
        assert!(s.clear_purge(&s.hold_marks(), "larch", "1.0.0").unwrap());
        assert_eq!(
            s.save(&answer("c3", "u1", 60), None).unwrap(),
            SaveOutcome::New
        );
        s.forget("c3").unwrap();
        assert!(s.answers_for("larch", "1.0.0").unwrap().is_empty());
    }
}
