//! Standing groups (Plan 2e Task 8 Step 6, Alex Q3): named sets of people,
//! managed in the app by admins and facilitators, that visibility rules
//! and assignments can name ([`super::targets::Target::Group`]). A person
//! can be in several. Removing a group sets `removed_at`; its rows stay,
//! and a removed group reaches nobody.
//!
//! Every change that could break the assignment invariant (E10: no live
//! assignment reaches a person who can't see its course), adding or
//! removing members and removing a group, checks it inside the same
//! IMMEDIATE transaction and is refused (409) naming the people and the
//! courses. A group still named by a visibility rule or a live assignment
//! can't be removed (409, naming the courses).

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::json;

use super::targets::{members, Target};
use super::visibility::Visibility;
use super::{append, CourseStore, LogEntry, Refusal};

/// `cm_groups` and `cm_group_members`. Additive only, like
/// [`super::SCHEMA`].
pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS cm_groups (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL COLLATE NOCASE,
    created_by TEXT,
    created_at INTEGER NOT NULL,
    removed_at INTEGER
);
CREATE TABLE IF NOT EXISTS cm_group_members (
    group_id TEXT NOT NULL REFERENCES cm_groups (id),
    user_id TEXT NOT NULL,
    added_by TEXT,
    added_at INTEGER NOT NULL,
    PRIMARY KEY (group_id, user_id)
);
CREATE INDEX IF NOT EXISTS cm_group_members_user ON cm_group_members (user_id);
-- A live group's name is unique in any case; a removed group frees it.
CREATE UNIQUE INDEX IF NOT EXISTS cm_groups_live_name ON cm_groups (name)
    WHERE removed_at IS NULL;
"#;

/// The longest group name, in characters.
pub const MAX_NAME_CHARS: usize = 80;

/// One live group and its members (user ids, sorted).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub created_by: Option<String>,
    pub created_at: i64,
    pub members: Vec<String>,
}

/// A change to a group: a new name, people to add and people to remove.
#[derive(Clone, Debug, Default)]
pub struct GroupChange {
    pub name: Option<String>,
    pub add: Vec<String>,
    pub remove: Vec<String>,
}

/// `name` trimmed, or why it can't name a group (422).
pub fn checked_name(name: &str) -> Result<String, Refusal> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Refusal::Invalid("A group needs a name".into()));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(Refusal::Invalid(format!(
            "A group's name is at most {MAX_NAME_CHARS} characters"
        )));
    }
    if name.chars().any(char::is_control) {
        return Err(Refusal::Invalid(
            "A group's name can't hold control characters".into(),
        ));
    }
    Ok(name.to_string())
}

/// A live group's id and name.
fn live(conn: &Connection, id: &str) -> rusqlite::Result<Option<(String, Option<String>, i64)>> {
    conn.query_row(
        "SELECT name, created_by, created_at FROM cm_groups WHERE id = ?1 AND removed_at IS NULL",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
    .optional()
}

fn group(conn: &Connection, id: &str) -> rusqlite::Result<Option<Group>> {
    let Some((name, created_by, created_at)) = live(conn, id)? else {
        return Ok(None);
    };
    Ok(Some(Group {
        id: id.to_string(),
        name,
        created_by,
        created_at,
        members: members(conn, id)?,
    }))
}

/// 422 unless every group `targets` names is live in `conn` (the
/// caller's transaction), so a rule or an assignment never names a group
/// removed meanwhile.
pub(super) fn require_live(conn: &Connection, targets: &[Target]) -> Result<(), Refusal> {
    for t in targets {
        if let Target::Group(g) = t {
            if live(conn, g)?.is_none() {
                return Err(Refusal::Invalid(format!("There is no group {g}")));
            }
        }
    }
    Ok(())
}

/// A live group's name, for a refusal.
pub(super) fn name_of(conn: &Connection, id: &str) -> rusqlite::Result<String> {
    Ok(live(conn, id)?.map_or_else(|| id.to_string(), |(name, _, _)| name))
}

/// A name a live group already has (`cm_groups_live_name`, any case).
fn taken(e: rusqlite::Error, name: &str) -> Refusal {
    match e {
        rusqlite::Error::SqliteFailure(f, _)
            if f.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            Refusal::Conflict(format!("There is already a group called {name}"))
        }
        e => e.into(),
    }
}

/// The courses (ids, sorted) whose visibility rule or live assignments
/// name group `id`.
fn courses_naming(conn: &Connection, id: &str) -> rusqlite::Result<Vec<String>> {
    let target = Target::Group(id.to_string());
    let mut out = std::collections::BTreeSet::new();
    let mut stmt = conn.prepare("SELECT id, visibility_json FROM cm_courses")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (course, rule) = row?;
        if Visibility::parse(&rule).is_some_and(|v| v.targets().contains(&target)) {
            out.insert(course);
        }
    }
    let mut stmt = conn.prepare(
        "SELECT course_id FROM cm_assignments \
         WHERE removed_at IS NULL AND target_kind = 'group' AND target_id = ?1",
    )?;
    for c in stmt.query_map([id], |r| r.get::<_, String>(0))? {
        out.insert(c?);
    }
    Ok(out.into_iter().collect())
}

/// Refuses (409) the change just made in `tx` to group `id` when it
/// breaks E10, naming the people and the courses. Only the courses the
/// group touches are weighed (those whose rule names it, or with a live
/// assignment to it): a member change can't alter any other, so an
/// unrelated course can never block a group edit.
fn still_reachable(tx: &Connection, id: &str) -> Result<(), Refusal> {
    let broken = super::assign::broken(tx, &courses_naming(tx, id)?)?;
    if broken.is_empty() {
        return Ok(());
    }
    let parts: Vec<String> = broken
        .iter()
        .map(|(course, people)| format!("{} ({course})", super::assign::listed(people)))
        .collect();
    Err(Refusal::Conflict(format!(
        "That would leave {} assigned a course they can't see: change the assignment or who sees the course first",
        parts.join("; ")
    )))
}

impl CourseStore {
    /// The live groups, by name.
    pub fn groups(&self) -> anyhow::Result<Vec<Group>> {
        let conn = self.conn();
        let ids: Vec<String> = conn
            .prepare("SELECT id FROM cm_groups WHERE removed_at IS NULL ORDER BY name, id")?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        let mut out = Vec::new();
        for id in ids {
            out.extend(group(&conn, &id)?);
        }
        Ok(out)
    }

    /// A live group.
    pub fn group(&self, id: &str) -> anyhow::Result<Option<Group>> {
        Ok(group(&self.conn(), id)?)
    }

    /// The live groups `user` is in.
    pub fn groups_of(&self, user: &str) -> anyhow::Result<std::collections::HashSet<String>> {
        Ok(super::targets::groups_of(&self.conn(), user)?)
    }

    /// Creates an empty group called `name`, logging `group_create`. 422
    /// for a blank or overlong name, 409 for one taken (any case).
    pub fn create_group(&self, name: &str, by: Option<&str>) -> Result<Group, Refusal> {
        let name = checked_name(name)?;
        self.write(|tx, now| {
            let id = uuid::Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO cm_groups (id, name, created_by, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![id, name, by, now],
            )
            .map_err(|e| taken(e, &name))?;
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "group_create",
                    course_id: None,
                    source_id: None,
                    outcome: "ok",
                    data: json!({"group": id, "name": name}),
                },
            )?;
            Ok(Group {
                id,
                name,
                created_by: by.map(str::to_string),
                created_at: now,
                members: Vec::new(),
            })
        })
    }

    /// Renames group `id` and adds and removes members, in one IMMEDIATE
    /// transaction that logs `group_change` (outcome `ok`, or `unchanged`).
    /// 404 for an unknown or removed group, 409 for a taken name and when
    /// the change would hide a course from someone it is assigned to
    /// (E10). The caller has checked that the people exist.
    pub fn change_group(
        &self,
        id: &str,
        change: &GroupChange,
        by: Option<&str>,
    ) -> Result<Group, Refusal> {
        let name = change.name.as_deref().map(checked_name).transpose()?;
        self.write(|tx, now| {
            let before = group(tx, id)?.ok_or_else(|| Refusal::NotFound("No such group".into()))?;
            let mut changed = false;
            if let Some(name) = name.as_deref().filter(|n| *n != before.name) {
                tx.execute(
                    "UPDATE cm_groups SET name = ?2 WHERE id = ?1",
                    params![id, name],
                )
                .map_err(|e| taken(e, name))?;
                changed = true;
            }
            let mut added = Vec::new();
            for user in &change.add {
                let n = tx.execute(
                    "INSERT INTO cm_group_members (group_id, user_id, added_by, added_at) \
                     VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING",
                    params![id, user, by, now],
                )?;
                if n == 1 {
                    added.push(user.clone());
                }
            }
            let mut removed = Vec::new();
            for user in &change.remove {
                let n = tx.execute(
                    "DELETE FROM cm_group_members WHERE group_id = ?1 AND user_id = ?2",
                    params![id, user],
                )?;
                if n == 1 {
                    removed.push(user.clone());
                }
            }
            changed |= !added.is_empty() || !removed.is_empty();
            still_reachable(tx, id)?;
            let after = group(tx, id)?.ok_or_else(|| Refusal::NotFound("No such group".into()))?;
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "group_change",
                    course_id: None,
                    source_id: None,
                    outcome: if changed { "ok" } else { "unchanged" },
                    data: json!({
                        "group": id,
                        "from": before.name,
                        "to": after.name,
                        "added": added,
                        "removed": removed,
                    }),
                },
            )?;
            Ok(after)
        })
    }

    /// Removes group `id` (sets `removed_at`), logging `group_remove`.
    /// 404 for an unknown or removed group; 409 while a visibility rule or
    /// a live assignment names it, naming the courses, or a theme's rule
    /// names it, naming the themes.
    pub fn remove_group(&self, id: &str, by: Option<&str>) -> Result<Group, Refusal> {
        self.write(|tx, now| {
            let g = group(tx, id)?.ok_or_else(|| Refusal::NotFound("No such group".into()))?;
            let naming = courses_naming(tx, id)?;
            if !naming.is_empty() {
                return Err(Refusal::Conflict(format!(
                    "{} is still named by {} (who sees {}, or an assignment): change that first",
                    g.name,
                    super::assign::listed(&naming),
                    if naming.len() == 1 { "it" } else { "them" },
                )));
            }
            // A theme's rule (Phase 15): removing a group an "except" rule
            // names would widen who may use the theme.
            let themes = crate::theme::access::themes_naming(tx, id)?;
            if !themes.is_empty() {
                return Err(Refusal::Conflict(format!(
                    "{} is still named by who may use the {} {}: change that first",
                    g.name,
                    if themes.len() == 1 { "theme" } else { "themes" },
                    super::assign::listed(&themes),
                )));
            }
            tx.execute(
                "UPDATE cm_groups SET removed_at = ?2 WHERE id = ?1",
                params![id, now],
            )?;
            still_reachable(tx, id)?;
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "group_remove",
                    course_id: None,
                    source_id: None,
                    outcome: "ok",
                    data: json!({"group": id, "name": g.name, "members": g.members}),
                },
            )?;
            Ok(g)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(checked_name("  Blue team ").unwrap(), "Blue team");
        assert!(checked_name("   ").is_err());
        assert!(checked_name("a\u{7}b").is_err());
        assert!(checked_name(&"x".repeat(MAX_NAME_CHARS)).is_ok());
        assert!(checked_name(&"x".repeat(MAX_NAME_CHARS + 1)).is_err());
    }
}
