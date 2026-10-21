//! GitHub course sources in the store (Plan 2e Task 5): `cm_sources`.
//!
//! A source is a repository, a ref (`None`: the default branch) and a
//! folder in it (`None`: the top). Its id is 12 lower-case hex digits, so
//! its token's secret name, [`secret_name`], is always a valid one. The
//! token itself lives only in [`super::secrets::SecretStore`]; nothing here
//! reads or holds it. Adding and removing a source each append their
//! `cm_log` row in the same transaction.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::json;

use super::{append, CourseStore, LogEntry, Refusal};

/// One `cm_sources` row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Source {
    pub id: String,
    pub owner: String,
    pub repo: String,
    #[serde(rename = "ref")]
    pub git_ref: Option<String>,
    pub path: Option<String>,
    pub added_by: Option<String>,
    pub added_at: i64,
    pub last_checked_at: Option<i64>,
    pub last_commit: Option<String>,
    pub last_result_json: Option<String>,
}

impl Source {
    /// `owner/repo`.
    pub fn full_name(&self) -> String {
        format!("{}/{}", self.owner, self.repo)
    }

    /// What [`super::github`] fetches.
    pub fn repo_ref(&self) -> super::github::Repo<'_> {
        super::github::Repo {
            owner: &self.owner,
            repo: &self.repo,
            git_ref: self.git_ref.as_deref(),
        }
    }
}

/// The secret holding source `id`'s token.
pub fn secret_name(id: &str) -> String {
    format!("source-{id}")
}

/// Whether `id` can be a source id (12 lower-case hex digits).
pub fn is_source_id(id: &str) -> bool {
    id.len() == 12 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

const SELECT_SOURCE: &str = "SELECT id, owner, repo, ref, path, added_by, added_at, \
     last_checked_at, last_commit, last_result_json FROM cm_sources";

fn source_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Source> {
    Ok(Source {
        id: r.get(0)?,
        owner: r.get(1)?,
        repo: r.get(2)?,
        git_ref: r.get(3)?,
        path: r.get(4)?,
        added_by: r.get(5)?,
        added_at: r.get(6)?,
        last_checked_at: r.get(7)?,
        last_commit: r.get(8)?,
        last_result_json: r.get(9)?,
    })
}

/// Source `id`, unless it has been removed.
fn get_source(conn: &Connection, id: &str) -> rusqlite::Result<Option<Source>> {
    conn.query_row(
        &format!("{SELECT_SOURCE} WHERE id = ?1 AND removed_at IS NULL"),
        [id],
        source_row,
    )
    .optional()
}

impl CourseStore {
    /// Every source, oldest first.
    pub fn sources(&self) -> anyhow::Result<Vec<Source>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "{SELECT_SOURCE} WHERE removed_at IS NULL ORDER BY added_at, id"
        ))?;
        let rows = stmt.query_map([], source_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn source(&self, id: &str) -> anyhow::Result<Option<Source>> {
        Ok(get_source(&self.conn(), id)?)
    }

    /// The ids of the courses (removed or not) imported from source `id`.
    pub fn source_courses(&self, id: &str) -> anyhow::Result<Vec<(String, bool)>> {
        let conn = self.conn();
        let mut stmt =
            conn.prepare("SELECT id, state FROM cm_courses WHERE source_id = ?1 ORDER BY id")?;
        let rows = stmt.query_map([id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)? == "removed"))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Adds a source (fields checked by [`super::github::parse_source`])
    /// and logs `source_add`. The same repository, ref and folder twice is
    /// refused (409); owner and repository compare without case, as
    /// GitHub's do. A **removed** source with the same repository, ref and
    /// folder comes back instead, with its id (logged `restored`), so the
    /// courses removed with it are this source's again and re-importing
    /// restores them; E30 refuses them only to *another* source (Task 5
    /// review M4).
    pub fn add_source(
        &self,
        owner: &str,
        repo: &str,
        git_ref: Option<&str>,
        path: Option<&str>,
        by: Option<&str>,
    ) -> Result<Source, Refusal> {
        self.add_source_then(owner, repo, git_ref, path, by, |_| Ok(()))
    }

    /// [`add_source`](Self::add_source), calling `before_restore` with a
    /// removed source's id inside the transaction, before it comes back;
    /// an error refuses the add and restores nothing. The route clears
    /// the source's token there, so an old token never returns under a
    /// new adder (Task 5 re-review N1).
    pub fn add_source_then(
        &self,
        owner: &str,
        repo: &str,
        git_ref: Option<&str>,
        path: Option<&str>,
        by: Option<&str>,
        before_restore: impl FnOnce(&str) -> Result<(), Refusal>,
    ) -> Result<Source, Refusal> {
        self.write(|tx, now| {
            let same: Option<(String, Option<i64>)> = tx
                .query_row(
                    "SELECT id, removed_at FROM cm_sources WHERE lower(owner) = lower(?1) \
                     AND lower(repo) = lower(?2) AND coalesce(ref, '') = ?3 \
                     AND coalesce(path, '') = ?4 ORDER BY removed_at IS NOT NULL LIMIT 1",
                    params![owner, repo, git_ref.unwrap_or(""), path.unwrap_or("")],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let (id, restored) = match same {
                Some((id, None)) => {
                    return Err(Refusal::Conflict(format!(
                        "{owner}/{repo} is already a source with that ref and folder ({id})"
                    )))
                }
                Some((id, Some(_))) => {
                    before_restore(&id)?;
                    // A fresh start: no stale check result either (N3).
                    tx.execute(
                        "UPDATE cm_sources SET removed_at = NULL, added_by = ?2, added_at = ?3, \
                         last_checked_at = NULL, last_commit = NULL, last_result_json = NULL \
                         WHERE id = ?1",
                        params![id, by, now],
                    )?;
                    (id, true)
                }
                None => {
                    let id = uuid::Uuid::new_v4().simple().to_string()[..12].to_string();
                    tx.execute(
                        "INSERT INTO cm_sources (id, owner, repo, ref, path, added_by, added_at) \
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        params![id, owner, repo, git_ref, path, by, now],
                    )?;
                    (id, false)
                }
            };
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "source_add",
                    course_id: None,
                    source_id: Some(&id),
                    outcome: "ok",
                    data: json!({
                        "repo": format!("{owner}/{repo}"),
                        "ref": git_ref,
                        "path": path,
                        "restored": restored,
                    }),
                },
            )?;
            get_source(tx, &id)?.ok_or_else(|| Refusal::Store(anyhow::anyhow!("lost source {id}")))
        })
    }

    /// Removes source `id` and logs `source_remove`. Refused (409) while a
    /// course imported from it isn't removed: its updates come from here.
    /// The row is kept, marked removed, so adding the same source again
    /// brings it back ([`add_source`](Self::add_source)). The caller
    /// clears its secret.
    pub fn remove_source(&self, id: &str, by: Option<&str>) -> Result<Source, Refusal> {
        self.write(|tx, now| {
            let s =
                get_source(tx, id)?.ok_or_else(|| Refusal::NotFound(format!("No source {id}")))?;
            let mut stmt = tx.prepare(
                "SELECT id FROM cm_courses WHERE source_id = ?1 AND state <> 'removed' ORDER BY id",
            )?;
            let using: Vec<String> = stmt
                .query_map([id], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            drop(stmt);
            if !using.is_empty() {
                return Err(Refusal::Conflict(format!(
                    "{} is the source of {}; remove {} first",
                    s.full_name(),
                    using.join(", "),
                    if using.len() == 1 {
                        "that course"
                    } else {
                        "those courses"
                    }
                )));
            }
            tx.execute(
                "UPDATE cm_sources SET removed_at = ?2 WHERE id = ?1",
                params![id, now],
            )?;
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "source_remove",
                    course_id: None,
                    source_id: Some(id),
                    outcome: "ok",
                    data: json!({ "repo": s.full_name() }),
                },
            )?;
            Ok(s)
        })
    }

    /// Records a fetch from source `id`: when, the commit it resolved to
    /// (kept from before when `None`), and its result (never a token or
    /// a URL).
    pub fn record_check(
        &self,
        id: &str,
        commit: Option<&str>,
        result: &serde_json::Value,
    ) -> Result<(), Refusal> {
        self.write(|tx, now| {
            tx.execute(
                "UPDATE cm_sources SET last_checked_at = ?2, \
                 last_commit = coalesce(?3, last_commit), last_result_json = ?4 WHERE id = ?1",
                params![id, now, commit, result.to_string()],
            )?;
            Ok(())
        })
    }
}
