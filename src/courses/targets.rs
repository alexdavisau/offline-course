//! Who a course rule names (Plan 2e): a person, or a standing group
//! (Task 8 Step 6, Alex Q3) managed in the app by admins and
//! facilitators. [`includes`] is the only place membership is decided, so
//! visibility and assignment can never disagree about who a target
//! reaches; [`groups_of`] and [`members`] read `cm_group_members` for it.
//! A removed group reaches nobody. `users.team_id` stays unused, and 2d's
//! event tables stay separate.

use std::collections::HashSet;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

/// One target of a visibility rule or an assignment, stored as
/// `{"user": "<user id>"}` or `{"group": "<group id>"}`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Target {
    /// One account, by its user id.
    User(String),
    /// A standing group, by its id: its members while it isn't removed.
    Group(String),
}

/// One person as [`includes`] weighs them: their user id and the live
/// groups they are in ([`groups_of`]).
#[derive(Clone, Copy, Debug)]
pub struct Person<'a> {
    pub id: &'a str,
    pub groups: &'a HashSet<String>,
}

/// Whether `target` reaches `who`.
pub fn includes(target: &Target, who: &Person<'_>) -> bool {
    match target {
        Target::User(id) => id == who.id,
        Target::Group(g) => who.groups.contains(g),
    }
}

/// The groups `user` is a member of that aren't removed, on `conn` (any
/// connection to `progress.db`, or the caller's transaction).
pub fn groups_of(conn: &Connection, user: &str) -> rusqlite::Result<HashSet<String>> {
    let mut stmt = conn.prepare(
        "SELECT m.group_id FROM cm_group_members m JOIN cm_groups g ON g.id = m.group_id \
         WHERE m.user_id = ?1 AND g.removed_at IS NULL",
    )?;
    let rows = stmt.query_map([user], |r| r.get(0))?;
    rows.collect()
}

/// The members (user ids, sorted) of `group`; none once it is removed.
pub fn members(conn: &Connection, group: &str) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT m.user_id FROM cm_group_members m JOIN cm_groups g ON g.id = m.group_id \
         WHERE m.group_id = ?1 AND g.removed_at IS NULL ORDER BY m.user_id",
    )?;
    let rows = stmt.query_map([group], |r| r.get(0))?;
    rows.collect()
}

/// The people (user ids) `target` reaches now.
pub fn reached(conn: &Connection, target: &Target) -> rusqlite::Result<Vec<String>> {
    match target {
        Target::User(id) => Ok(vec![id.clone()]),
        Target::Group(g) => members(conn, g),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_people_and_groups() {
        let groups: HashSet<String> = ["g1".to_string()].into();
        let lee = Person {
            id: "lee",
            groups: &groups,
        };
        assert!(includes(&Target::User("lee".into()), &lee));
        assert!(!includes(&Target::User("kim".into()), &lee));
        assert!(includes(&Target::Group("g1".into()), &lee));
        assert!(!includes(&Target::Group("g2".into()), &lee));
        assert_eq!(
            serde_json::to_string(&Target::Group("g1".into())).unwrap(),
            r#"{"group":"g1"}"#
        );
    }
}
