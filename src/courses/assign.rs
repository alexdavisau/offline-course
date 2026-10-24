//! Course assignment (Plan 2e Task 8, Alex 2026-10-18): a manager assigns
//! a course, or some of its chapters, to people, with an optional due
//! date. Each person sees it under "Assigned to you" ([`assigned_to`]);
//! managers see progress per assignee ([`progress`]), counted from each
//! person's own identity set, so a pass recorded for an event table (a
//! `team:` id, Plan 2d) never counts.
//!
//! Assignments live in `cm_assignments`, one row per target. Removing one
//! sets `removed_at`; rows are never deleted.
//!
//! **One invariant** (E10): no live assignment reaches a person who can't
//! see its course. Every change that could break it (creating an
//! assignment, changing a course's visibility, adding or removing a
//! group's members, removing a group: [`super::groups`]) checks it inside the same
//! IMMEDIATE transaction as the change, and is refused (409) naming the
//! people and the course. Reach is judged as a learner would see the
//! course: the rule alone. Admins and facilitators see every course
//! whatever the rule, but that doesn't count here, so a change of roles
//! (`AccountStore::set_roles`) can never break the invariant and needs no
//! check of its own (review I1). Neither does a live event's membership,
//! which lasts only while the event runs.

use std::collections::{BTreeSet, HashSet};

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::json;

use super::targets::{groups_of, reached, Person, Target};
use super::visibility::{Viewer, Visibility};
use super::{append, get_course, CourseState, CourseStore, LogEntry, Refusal};
use crate::accounts::User;
use crate::module::Module;
use crate::progress::{done_keys, Event};
use crate::web::AppState;

/// `cm_assignments`. Additive only, like [`super::SCHEMA`].
pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS cm_assignments (
    id TEXT PRIMARY KEY,
    course_id TEXT NOT NULL,
    chapters_json TEXT,
    target_kind TEXT NOT NULL CHECK (target_kind IN ('user', 'group')),
    target_id TEXT NOT NULL,
    due_on TEXT,
    assigned_by TEXT,
    assigned_at INTEGER NOT NULL,
    removed_at INTEGER
);
CREATE INDEX IF NOT EXISTS cm_assignments_course ON cm_assignments (course_id)
    WHERE removed_at IS NULL;
CREATE INDEX IF NOT EXISTS cm_assignments_target ON cm_assignments (target_kind, target_id)
    WHERE removed_at IS NULL;
"#;

/// One live `cm_assignments` row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Assignment {
    pub id: String,
    pub course: String,
    /// The chapters (their folder names) it covers; `None` for the whole
    /// course.
    pub chapters: Option<Vec<String>>,
    pub target: Target,
    /// `YYYY-MM-DD`.
    pub due_on: Option<String>,
    pub assigned_by: Option<String>,
    pub assigned_at: i64,
}

/// A change to an assignment: each field `None` to leave it, `Some(None)`
/// to clear it.
#[derive(Clone, Debug, Default)]
pub struct AssignmentChange {
    pub due_on: Option<Option<String>>,
    pub chapters: Option<Option<Vec<String>>>,
}

/// Whether `s` is a real calendar date written `YYYY-MM-DD`
/// (`2026-02-30` isn't).
pub fn valid_due_on(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let num = |r: std::ops::Range<usize>| -> Option<u32> {
        let part = &s[r];
        part.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| part.parse().ok())
            .flatten()
    };
    let (Some(y), Some(m), Some(d)) = (num(0..4), num(5..7), num(8..10)) else {
        return false;
    };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    y >= 1 && (1..=days).contains(&d)
}

fn target_columns(t: &Target) -> (&'static str, &str) {
    match t {
        Target::User(id) => ("user", id),
        Target::Group(id) => ("group", id),
    }
}

/// A stored target; `None` for a kind this version doesn't know.
fn target_from(kind: &str, id: String) -> Option<Target> {
    match kind {
        "user" => Some(Target::User(id)),
        "group" => Some(Target::Group(id)),
        _ => None,
    }
}

const SELECT_ASSIGNMENT: &str = "SELECT id, course_id, chapters_json, target_kind, target_id, \
     due_on, assigned_by, assigned_at FROM cm_assignments";

/// A row as an [`Assignment`]; `None` for one this version can't read
/// (an unknown target kind, or chapters that aren't a list), which is
/// left out, never fatal.
fn assignment_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Option<Assignment>> {
    let chapters: Option<String> = r.get(2)?;
    let chapters = match chapters {
        None => None,
        Some(text) => match serde_json::from_str::<Vec<String>>(&text) {
            Ok(c) => Some(c),
            Err(_) => return Ok(None),
        },
    };
    let kind: String = r.get(3)?;
    let Some(target) = target_from(&kind, r.get(4)?) else {
        return Ok(None);
    };
    Ok(Some(Assignment {
        id: r.get(0)?,
        course: r.get(1)?,
        chapters,
        target,
        due_on: r.get(5)?,
        assigned_by: r.get(6)?,
        assigned_at: r.get(7)?,
    }))
}

fn query_assignments(
    conn: &Connection,
    filter: &str,
    args: impl rusqlite::Params,
) -> rusqlite::Result<Vec<Assignment>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT_ASSIGNMENT} WHERE removed_at IS NULL {filter} ORDER BY assigned_at, id"
    ))?;
    let rows = stmt.query_map(args, assignment_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.extend(r?);
    }
    Ok(out)
}

fn live_assignment(conn: &Connection, id: &str) -> rusqlite::Result<Option<Assignment>> {
    Ok(conn
        .query_row(
            &format!("{SELECT_ASSIGNMENT} WHERE id = ?1 AND removed_at IS NULL"),
            [id],
            assignment_row,
        )
        .optional()?
        .flatten())
}

/// A person's username for a refusal; their id when the account is gone.
fn username(conn: &Connection, user: &str) -> rusqlite::Result<String> {
    if !crate::db::has_table(conn, "users")? {
        return Ok(user.to_string());
    }
    Ok(conn
        .query_row("SELECT username FROM users WHERE id = ?1", [user], |r| {
            r.get(0)
        })
        .optional()?
        .unwrap_or_else(|| user.to_string()))
}

/// Course `course`'s rule as `conn` has it now: `All` for a course with no
/// row (a bundled one); `None` for a rule this version can't read.
fn current_rule(conn: &Connection, course: &str) -> rusqlite::Result<Option<Visibility>> {
    Ok(match get_course(conn, course)? {
        None => Some(Visibility::ALL),
        Some(c) => Visibility::parse(&c.visibility_json),
    })
}

/// The people (usernames, sorted) a live assignment of `course` reaches
/// whom `rule` hides it from, as `conn` has the assignments now, judged
/// as a learner would see it (roles don't count). `None` is a rule this
/// version can't read, which hides the course from everyone.
pub(super) fn hidden_assignees(
    conn: &Connection,
    course: &str,
    rule: Option<&Visibility>,
) -> rusqlite::Result<Vec<String>> {
    let mut people = BTreeSet::new();
    for a in query_assignments(conn, "AND course_id = ?1", [course])? {
        people.extend(reached(conn, &a.target)?);
    }
    let mut out = BTreeSet::new();
    for p in people {
        let groups = groups_of(conn, &p)?;
        let who = Person {
            id: &p,
            groups: &groups,
        };
        let sees = rule.is_some_and(|r| r.admits(Some(&who)));
        if !sees {
            out.insert(username(conn, &p)?);
        }
    }
    Ok(out.into_iter().collect())
}

/// Each of `courses` whose live assignees include someone who can't see
/// it, as `conn` has the rules, groups and assignments now: `(course,
/// usernames)`, in the order given. Empty when E10 holds for them.
pub(super) fn broken(
    conn: &Connection,
    courses: &[String],
) -> rusqlite::Result<Vec<(String, Vec<String>)>> {
    let mut out = Vec::new();
    for course in courses.iter().cloned() {
        let hidden = hidden_assignees(conn, &course, current_rule(conn, &course)?.as_ref())?;
        if !hidden.is_empty() {
            out.push((course, hidden));
        }
    }
    Ok(out)
}

/// Removes (sets `removed_at` on) every live assignment of `course`, in
/// the caller's transaction: removing a course removes its assignments,
/// logged in the `remove` row. Returns their ids.
pub(super) fn remove_for_course(
    tx: &Connection,
    course: &str,
    now: i64,
) -> rusqlite::Result<Vec<String>> {
    let ids: Vec<String> = query_assignments(tx, "AND course_id = ?1", [course])?
        .into_iter()
        .map(|a| a.id)
        .collect();
    tx.execute(
        "UPDATE cm_assignments SET removed_at = ?2 WHERE course_id = ?1 AND removed_at IS NULL",
        params![course, now],
    )?;
    Ok(ids)
}

/// "lee", "lee and ned", "kim, lee and ned".
pub(super) fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

impl CourseStore {
    /// Assigns `course` (`chapters` of it, or all of it) to each of
    /// `targets`, due `due_on`, in one IMMEDIATE transaction that logs one
    /// `assign` row. Refused (409) when a target already has a live
    /// assignment of the course, and when the course is hidden from anyone
    /// they reach (E10), naming them; 404 for a removed course. The caller
    /// has checked that the course is loaded, the chapters and people
    /// exist and the date is real.
    pub fn assign(
        &self,
        course: &str,
        chapters: Option<&[String]>,
        targets: &[Target],
        due_on: Option<&str>,
        by: Option<&str>,
    ) -> Result<Vec<Assignment>, Refusal> {
        let chapters_json = chapters.map(serde_json::to_string).transpose()?;
        self.write(|tx, now| {
            let row = get_course(tx, course)?;
            if row
                .as_ref()
                .is_some_and(|c| c.state == CourseState::Removed)
            {
                return Err(Refusal::NotFound(format!("No course {course}")));
            }
            super::groups::require_live(tx, targets)?;
            let mut already = Vec::new();
            for t in targets {
                let (kind, id) = target_columns(t);
                let found: Option<i64> = tx
                    .query_row(
                        "SELECT 1 FROM cm_assignments WHERE removed_at IS NULL \
                         AND course_id = ?1 AND target_kind = ?2 AND target_id = ?3",
                        params![course, kind, id],
                        |r| r.get(0),
                    )
                    .optional()?;
                if found.is_some() {
                    already.push(match t {
                        Target::User(u) => username(tx, u)?,
                        Target::Group(g) => super::groups::name_of(tx, g)?,
                    });
                }
            }
            if !already.is_empty() {
                return Err(Refusal::Conflict(format!(
                    "{} already {} an assignment of {course}: change that one instead",
                    listed(&already),
                    if already.len() == 1 { "has" } else { "have" },
                )));
            }
            let mut made = Vec::new();
            for t in targets {
                let (kind, id) = target_columns(t);
                let a = Assignment {
                    id: uuid::Uuid::new_v4().to_string(),
                    course: course.to_string(),
                    chapters: chapters.map(<[String]>::to_vec),
                    target: t.clone(),
                    due_on: due_on.map(str::to_string),
                    assigned_by: by.map(str::to_string),
                    assigned_at: now,
                };
                tx.execute(
                    "INSERT INTO cm_assignments (id, course_id, chapters_json, target_kind, \
                     target_id, due_on, assigned_by, assigned_at) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![a.id, course, chapters_json, kind, id, due_on, by, now],
                )?;
                made.push(a);
            }
            // E10, with the new rows in place: anyone they reach who can't
            // see the course refuses the lot.
            let hidden = hidden_assignees(tx, course, current_rule(tx, course)?.as_ref())?;
            if !hidden.is_empty() {
                return Err(Refusal::Conflict(format!(
                    "{course} is hidden from {}: change who sees it before assigning it to them",
                    listed(&hidden),
                )));
            }
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "assign",
                    course_id: Some(course),
                    source_id: row.as_ref().and_then(|c| c.source_id.as_deref()),
                    outcome: "ok",
                    data: json!({
                        "assignments": made.iter()
                            .map(|a| json!({"id": a.id, "target": a.target}))
                            .collect::<Vec<_>>(),
                        "chapters": chapters,
                        "due_on": due_on,
                    }),
                },
            )?;
            Ok(made)
        })
    }

    /// Changes a live assignment's due date or chapters, logging one
    /// `assign_change` row (outcome `ok`, or `unchanged`). 404 for an
    /// unknown or removed one. Returns it as it now is.
    pub fn change_assignment(
        &self,
        id: &str,
        change: &AssignmentChange,
        by: Option<&str>,
    ) -> Result<Assignment, Refusal> {
        self.write(|tx, now| {
            let from = live_assignment(tx, id)?
                .ok_or_else(|| Refusal::NotFound("No such assignment".into()))?;
            let mut to = from.clone();
            if let Some(d) = &change.due_on {
                to.due_on = d.clone();
            }
            if let Some(c) = &change.chapters {
                to.chapters = c.clone();
            }
            let changed = to != from;
            if changed {
                tx.execute(
                    "UPDATE cm_assignments SET due_on = ?2, chapters_json = ?3 WHERE id = ?1",
                    params![
                        id,
                        to.due_on,
                        to.chapters
                            .as_ref()
                            .map(serde_json::to_string)
                            .transpose()?
                    ],
                )?;
            }
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "assign_change",
                    course_id: Some(&from.course),
                    source_id: None,
                    outcome: if changed { "ok" } else { "unchanged" },
                    data: json!({
                        "id": id,
                        "from": {"due_on": from.due_on, "chapters": from.chapters},
                        "to": {"due_on": to.due_on, "chapters": to.chapters},
                    }),
                },
            )?;
            Ok(to)
        })
    }

    /// Removes a live assignment (sets `removed_at`), logging one
    /// `unassign` row. 404 for an unknown or removed one.
    pub fn unassign(&self, id: &str, by: Option<&str>) -> Result<Assignment, Refusal> {
        self.write(|tx, now| {
            let a = live_assignment(tx, id)?
                .ok_or_else(|| Refusal::NotFound("No such assignment".into()))?;
            tx.execute(
                "UPDATE cm_assignments SET removed_at = ?2 WHERE id = ?1",
                params![id, now],
            )?;
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "unassign",
                    course_id: Some(&a.course),
                    source_id: None,
                    outcome: "ok",
                    data: json!({"id": id, "target": a.target}),
                },
            )?;
            Ok(a)
        })
    }

    /// A live assignment.
    pub fn assignment(&self, id: &str) -> anyhow::Result<Option<Assignment>> {
        Ok(live_assignment(&self.conn(), id)?)
    }

    /// The live assignments, of `course` or of every course, oldest first.
    pub fn assignments(&self, course: Option<&str>) -> anyhow::Result<Vec<Assignment>> {
        let conn = self.conn();
        Ok(match course {
            Some(c) => query_assignments(&conn, "AND course_id = ?1", [c])?,
            None => query_assignments(&conn, "", [])?,
        })
    }

    /// The live assignments that reach `user`: to them, or to a live group
    /// they are in.
    pub fn assignments_reaching(&self, user: &str) -> anyhow::Result<Vec<Assignment>> {
        let conn = self.conn();
        Ok(query_assignments(
            &conn,
            "AND ((target_kind = 'user' AND target_id = ?1) OR (target_kind = 'group' \
             AND target_id IN (SELECT m.group_id FROM cm_group_members m \
             JOIN cm_groups g ON g.id = m.group_id \
             WHERE m.user_id = ?1 AND g.removed_at IS NULL)))",
            [user],
        )?)
    }

    /// The people (user ids) assignment `a` reaches now.
    pub fn reached_by(&self, a: &Assignment) -> anyhow::Result<Vec<String>> {
        Ok(reached(&self.conn(), &a.target)?)
    }

    /// How many people the live assignments of `course` reach, and how many
    /// of them name a group.
    pub fn assignment_counts(&self, course: &str) -> anyhow::Result<(usize, usize)> {
        let conn = self.conn();
        let mut people = HashSet::new();
        let mut groups = 0;
        for a in query_assignments(&conn, "AND course_id = ?1", [course])? {
            if !matches!(a.target, Target::User(_)) {
                groups += 1;
            }
            people.extend(reached(&conn, &a.target)?);
        }
        Ok((people.len(), groups))
    }
}

/// Where someone is with an assignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    NotStarted,
    InProgress,
    Done,
    /// A chapter it covers is gone from the course's active version (an
    /// update renamed or dropped it): the count covers only the chapters
    /// left, so a manager should change the assignment (review M3).
    ChaptersMissing,
}

/// One assignee's progress.
#[derive(Clone, Debug, Serialize)]
pub struct PersonProgress {
    /// Their user id.
    pub user: String,
    pub done: usize,
    pub total: usize,
    /// Unix seconds of their last event on a lesson in scope.
    pub last_activity_at: Option<i64>,
    pub status: Status,
    /// The chapters it covers that the active version no longer has.
    pub missing_chapters: Vec<String>,
}

/// The chapters in `chapters` that `m` doesn't have (none for the whole
/// course).
pub(crate) fn missing_chapters(m: &Module, chapters: Option<&[String]>) -> Vec<String> {
    chapters
        .unwrap_or_default()
        .iter()
        .filter(|d| !m.chapters.iter().any(|c| &c.dir == *d))
        .cloned()
        .collect()
}

/// The lessons of `m` in `chapters` (all of them for `None`): how many
/// `events` pass at their current revision, how many there are, and the
/// last event on one of them.
pub(crate) fn count(
    m: &Module,
    chapters: Option<&[String]>,
    events: &[Event],
) -> (usize, usize, Option<i64>) {
    let in_scope = |dir: &str| chapters.is_none_or(|c| c.iter().any(|d| d == dir));
    let lessons: Vec<_> = m
        .chapters
        .iter()
        .filter(|c| in_scope(&c.dir))
        .flat_map(|c| c.lessons.iter())
        .collect();
    let done = done_keys(events, m);
    let ids: HashSet<String> = lessons.iter().map(|l| m.lesson_id(l)).collect();
    let last = events
        .iter()
        .filter(|e| ids.contains(&e.lesson_id))
        .map(|e| e.at)
        .max();
    let passed = lessons.iter().filter(|l| done.contains(&l.key)).count();
    (passed, lessons.len(), last)
}

pub(crate) fn status(done: usize, total: usize, last: Option<i64>, missing: &[String]) -> Status {
    if !missing.is_empty() {
        Status::ChaptersMissing
    } else if total > 0 && done == total {
        Status::Done
    } else if done > 0 || last.is_some() {
        Status::InProgress
    } else {
        Status::NotStarted
    }
}

/// Progress per person `a` reaches, each from their own identity set (an
/// event table's `team:` id never joins one, P2), by user id. `None` when
/// its course isn't loaded (removed), so nothing can be counted.
pub fn progress(state: &AppState, a: &Assignment) -> anyhow::Result<Option<Vec<PersonProgress>>> {
    let Some(store) = super::swap::course_store(state) else {
        return Ok(None);
    };
    let set = state.modules.snapshot();
    let Some(m) = set.modules.iter().find(|m| m.id == a.course) else {
        return Ok(None);
    };
    let mut out = Vec::new();
    for user in store.reached_by(a)? {
        let events = state.store.events_for(&user)?;
        let (done, total, last) = count(m, a.chapters.as_deref(), &events);
        let missing = missing_chapters(m, a.chapters.as_deref());
        out.push(PersonProgress {
            user,
            done,
            total,
            last_activity_at: last,
            status: status(done, total, last, &missing),
            missing_chapters: missing,
        });
    }
    Ok(Some(out))
}

/// One entry of "Assigned to you".
#[derive(Clone, Debug, Serialize)]
pub struct Assigned {
    /// The assignment's id.
    pub id: String,
    pub course: String,
    pub title: String,
    pub chapters: Option<Vec<String>>,
    pub due_on: Option<String>,
    /// Who assigned it: their username (their id when the account is gone).
    pub assigned_by: Option<String>,
    pub done: usize,
    pub total: usize,
    pub status: Status,
    /// The chapters it covers that the active version no longer has.
    pub missing_chapters: Vec<String>,
}

/// "Assigned to you" for `user`: each live assignment reaching them whose
/// course is loaded (not removed) and that they can see, with their
/// progress, by due date (undated last), then title.
pub fn assigned_to(state: &AppState, user: &User) -> anyhow::Result<Vec<Assigned>> {
    let (Some(store), Some(server)) = (super::swap::course_store(state), state.server.as_ref())
    else {
        return Ok(Vec::new());
    };
    let assignments = store.assignments_reaching(&user.id)?;
    if assignments.is_empty() {
        return Ok(Vec::new());
    }
    let set = state.modules.snapshot();
    let viewer = Viewer::load(state, Some(user));
    let events = state.store.events_for(&user.id)?;
    let mut out = Vec::new();
    for a in assignments {
        let Some(m) = set.modules.iter().find(|m| m.id == a.course) else {
            continue;
        };
        if !viewer.sees(&m.id) {
            continue;
        }
        let (done, total, last) = count(m, a.chapters.as_deref(), &events);
        let missing = missing_chapters(m, a.chapters.as_deref());
        let assigned_by = a
            .assigned_by
            .as_deref()
            .map(|id| match server.accounts.get(id) {
                Ok(Some(u)) => u.username,
                _ => id.to_string(),
            });
        out.push(Assigned {
            id: a.id,
            course: a.course,
            title: m.title.clone(),
            chapters: a.chapters,
            due_on: a.due_on,
            assigned_by,
            done,
            total,
            status: status(done, total, last, &missing),
            missing_chapters: missing,
        });
    }
    out.sort_by(|x, y| {
        (x.due_on.is_none(), &x.due_on, &x.title, &x.id).cmp(&(
            y.due_on.is_none(),
            &y.due_on,
            &y.title,
            &y.id,
        ))
    });
    Ok(out)
}

/// Whether an entry is due: it has a date and isn't finished. One whose
/// chapters went missing stays due, so it never drops off silently.
pub fn is_due(a: &Assigned) -> bool {
    due_rule(a.due_on.as_deref(), a.done, a.total, a.status)
}

/// [`is_due`]'s rule on its parts, shared with Insights' assignment
/// status so the two can't drift (Plan 2g ruling S10).
pub fn due_rule(due_on: Option<&str>, done: usize, total: usize, status: Status) -> bool {
    due_on.is_some() && (done < total || status == Status::ChaptersMissing)
}

/// The seam for reminders (Alex Q2: in-platform first): `user`'s dated,
/// unfinished assignments, soonest first. The sign-in banner (Task 10)
/// reads them from `GET /api/assigned` and works out "due soon" and
/// "overdue" in the browser; nothing is sent by email or chat.
pub fn due(state: &AppState, user: &User) -> anyhow::Result<Vec<Assigned>> {
    Ok(assigned_to(state, user)?
        .into_iter()
        .filter(is_due)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_dates() {
        for ok in [
            "2026-11-01",
            "2028-02-29",
            "2000-02-29",
            "2026-12-31",
            "0001-01-01",
        ] {
            assert!(valid_due_on(ok), "{ok}");
        }
        for bad in [
            "2026-02-30",
            "2027-02-29",
            "1900-02-29",
            "2026-04-31",
            "2026-13-01",
            "2026-00-10",
            "2026-01-00",
            "0000-01-01",
            "2026-1-01",
            "2026/01/01",
            "+026-01-01",
            "2026-01-0a",
            "",
            "2026-01-011",
        ] {
            assert!(!valid_due_on(bad), "{bad}");
        }
    }

    #[test]
    fn names_listed() {
        let n = |v: &[&str]| listed(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(n(&["lee"]), "lee");
        assert_eq!(n(&["lee", "ned"]), "lee and ned");
        assert_eq!(n(&["kim", "lee", "ned"]), "kim, lee and ned");
    }

    #[test]
    fn due_rule_is_is_due() {
        let entry = |due_on: Option<&str>, done, total, status| Assigned {
            id: "a".into(),
            course: "c".into(),
            title: "C".into(),
            chapters: None,
            due_on: due_on.map(str::to_string),
            assigned_by: None,
            done,
            total,
            status,
            missing_chapters: Vec::new(),
        };
        for due_on in [None, Some("2026-11-01")] {
            for (done, total) in [(0, 3), (2, 3), (3, 3), (0, 0)] {
                for status in [
                    Status::NotStarted,
                    Status::InProgress,
                    Status::Done,
                    Status::ChaptersMissing,
                ] {
                    assert_eq!(
                        is_due(&entry(due_on, done, total, status)),
                        due_rule(due_on, done, total, status)
                    );
                }
            }
        }
        assert!(due_rule(Some("2026-11-01"), 2, 3, Status::InProgress));
        assert!(due_rule(Some("2026-11-01"), 3, 3, Status::ChaptersMissing));
        assert!(!due_rule(Some("2026-11-01"), 3, 3, Status::Done));
        assert!(!due_rule(None, 0, 3, Status::NotStarted));
    }

    #[test]
    fn statuses() {
        let none: &[String] = &[];
        assert_eq!(status(0, 2, None, none), Status::NotStarted);
        assert_eq!(status(0, 2, Some(1), none), Status::InProgress);
        assert_eq!(status(1, 2, Some(1), none), Status::InProgress);
        assert_eq!(status(2, 2, Some(1), none), Status::Done);
        assert_eq!(status(0, 0, None, none), Status::NotStarted);
        assert_eq!(
            status(0, 0, None, &["02-more".into()]),
            Status::ChaptersMissing
        );
    }
}
