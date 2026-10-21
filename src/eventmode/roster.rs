//! The roster (Plan 2d): who is in an event and at which table. The only
//! place membership and seating are decided.
//!
//! A facilitator adds existing learner accounts; nobody joins with a code.
//! A person is in at most one live event (lobby, running, paused or
//! revealed) at a time, so the gate knows which table they act for.

use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::Serialize;

use super::{
    get_event, get_team, record, Event, EventError, EventResult, EventState, EventStore, LogKind,
    Record, Team, TeamMode, NOT_DELETED,
};
use crate::accounts::{AccountStore, User, UserRole};

/// How long a closed event still shows on a member's status (P27).
pub const RECENT_CLOSED_SECS: i64 = 7 * 86_400;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Member {
    pub event_id: String,
    pub user_id: String,
    /// `None`: not yet seated.
    pub team_id: Option<String>,
    pub added_by: String,
    pub added_at: i64,
    pub seated_at: Option<i64>,
}

/// The live event a person is in, read from its plain columns only, so
/// it reads even when the event's settings don't (a newer version's row).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveEventRef {
    pub id: String,
    pub title: String,
    pub module_id: String,
}

/// Who is seating a member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatBy<'a> {
    /// A facilitator (their user id): may seat, move or unseat anyone until
    /// the reveal.
    Facilitator(&'a str),
    /// The member themselves: only in `self_select` mode, and only until
    /// the event starts running.
    Member,
}

const LIVE_STATES: &str = "('lobby', 'running', 'paused', 'revealed')";

/// An event on a module, from its plain columns only, so it reads even
/// when its settings don't (Plan 2e: a course change names the events it
/// touches).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModuleEvent {
    pub id: String,
    pub title: String,
    pub state: EventState,
    pub module_version: String,
    /// Whether a final board is kept for it (`em_final_boards`).
    pub board_kept: bool,
}

/// Whether `user` may be on `event`'s roster: a learner, or in a test
/// event a facilitator too (Plan 2d.1).
pub fn may_play(user: &User, event: &Event) -> bool {
    user.has_role(UserRole::Learner)
        || (event.settings.test && user.has_role(UserRole::Facilitator))
}

/// The usernames on `event_id`'s roster that couldn't be on a real
/// event's: no `learner` role (facilitators added to a test event). A
/// test event becomes a real one only without them.
pub(super) fn non_learners(
    conn: &Connection,
    accounts: &AccountStore,
    event_id: &str,
) -> EventResult<Vec<String>> {
    let mut out = Vec::new();
    for m in members_of(conn, event_id)? {
        if let Some(u) = accounts.get(&m.user_id)? {
            if !u.has_role(UserRole::Learner) {
                out.push(u.username);
            }
        }
    }
    Ok(out)
}

impl EventStore {
    /// Adds `user_ids` to the roster, seated at `team` if given. Each must
    /// be an enabled account with the `learner` role (or, in a test event,
    /// the `facilitator` role: colleagues rehearsing, Plan 2d.1), and not in
    /// another live event. Allowed until the reveal, so latecomers can be added.
    /// Someone already on this roster is left as they are when `team` is
    /// `None` or their own table; asking to seat them elsewhere is 409
    /// (seating is [`seat`](Self::seat)'s job), so a seat request is never
    /// dropped silently. Returns the ids actually added.
    pub fn add_members(
        &self,
        id: &str,
        user_ids: &[&str],
        team: Option<&str>,
        by: &str,
    ) -> EventResult<Vec<String>> {
        self.write(|tx, now| {
            // The accounts are read (on their own connection) while this
            // transaction holds the write lock, so an account disabled or
            // made a non-learner meanwhile can't be added (review M7).
            let ev = get_event(tx, id)?;
            let mut invalid = Vec::new();
            let mut users = Vec::new();
            for uid in user_ids {
                match self.accounts.get(uid)? {
                    None => invalid.push(format!("No such user ({uid})")),
                    Some(u) if u.disabled => {
                        invalid.push(format!("The account {} is disabled", u.username));
                    }
                    Some(u) if !may_play(&u, &ev) => invalid.push(format!(
                        "The account {} isn't a learner account, so can't play in an event{}",
                        u.username,
                        if u.has_role(UserRole::Facilitator) {
                            " (a facilitator can play only in a test event)"
                        } else {
                            ""
                        }
                    )),
                    Some(u) => users.push(u),
                }
            }
            if !invalid.is_empty() {
                return Err(EventError::Invalid(invalid));
            }
            if !ev.state.before_reveal() {
                return Err(EventError::Conflict(format!(
                    "People can't be added once the event is {}",
                    ev.state.as_str()
                )));
            }
            if let Some(t) = team {
                get_team(tx, id, t)?;
            }
            let mut conflicts = Vec::new();
            for u in &users {
                if let Some(other) = other_live_event(tx, &u.id, id)? {
                    conflicts.push(format!(
                        "The account {} is already in the live event \"{}\"",
                        u.username, other.title
                    ));
                }
            }
            if !conflicts.is_empty() {
                return Err(EventError::Conflict(conflicts.join("; ")));
            }
            for u in &users {
                let Some(m) = member(tx, id, &u.id)? else {
                    continue;
                };
                if team.is_some() && m.team_id.as_deref() != team {
                    let at = match &m.team_id {
                        Some(t) => format!("at \"{}\"", get_team(tx, id, t)?.name),
                        None => "not seated".to_string(),
                    };
                    conflicts.push(format!(
                        "The account {} is already in this event ({at}); move them to a table instead",
                        u.username
                    ));
                }
            }
            if !conflicts.is_empty() {
                return Err(EventError::Conflict(conflicts.join("; ")));
            }
            let mut added = Vec::new();
            for u in &users {
                if member(tx, id, &u.id)?.is_some() || added.contains(&u.id) {
                    continue;
                }
                tx.execute(
                    "INSERT INTO em_members (event_id, user_id, team_id, added_by, added_at, seated_at) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![id, u.id, team, by, now, team.map(|_| now)],
                )?;
                record(
                    tx,
                    &Record {
                        event_id: id,
                        at: now,
                        actor: by,
                        kind: LogKind::MemberAdded,
                        team_id: team,
                        user_id: Some(&u.id),
                        data: serde_json::json!({ "username": u.username }),
                    },
                )?;
                added.push(u.id.clone());
            }
            Ok(added)
        })
    }

    /// Seats `user` at `team`, or unseats them with `None`.
    pub fn seat(
        &self,
        id: &str,
        user: &str,
        team: Option<&str>,
        by: SeatBy<'_>,
    ) -> EventResult<()> {
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            let current = member(tx, id, user)?
                .ok_or_else(|| EventError::NotFound("That person isn't in this event".into()))?;
            let actor = match by {
                SeatBy::Facilitator(f) => {
                    if !ev.state.before_reveal() {
                        return Err(EventError::Conflict(format!(
                            "Tables are fixed once the event is {}",
                            ev.state.as_str()
                        )));
                    }
                    f
                }
                SeatBy::Member => {
                    if ev.settings.team_mode != TeamMode::SelfSelect {
                        return Err(EventError::Forbidden(
                            "The facilitator assigns tables in this event".into(),
                        ));
                    }
                    if !matches!(ev.state, EventState::Draft | EventState::Lobby) {
                        return Err(EventError::Conflict(
                            "Tables are fixed once the event has started".into(),
                        ));
                    }
                    user
                }
            };
            if let Some(t) = team {
                get_team(tx, id, t)?;
            }
            if current.team_id.as_deref() == team {
                return Ok(());
            }
            tx.execute(
                "UPDATE em_members SET team_id = ?3, seated_at = ?4 WHERE event_id = ?1 AND user_id = ?2",
                params![id, user, team, team.map(|_| now)],
            )?;
            record(
                tx,
                &Record {
                    event_id: id,
                    at: now,
                    actor,
                    kind: LogKind::MemberSeated,
                    team_id: team,
                    user_id: Some(user),
                    data: serde_json::json!({ "from": current.team_id }),
                },
            )
        })
    }

    /// Takes `user` off the roster, until the reveal. What they did stays
    /// with their table, and the log keeps the removal.
    pub fn remove(&self, id: &str, user: &str, by: &str) -> EventResult<()> {
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if !ev.state.before_reveal() {
                return Err(EventError::Conflict(format!(
                    "People can't be removed once the event is {}",
                    ev.state.as_str()
                )));
            }
            let current = member(tx, id, user)?
                .ok_or_else(|| EventError::NotFound("That person isn't in this event".into()))?;
            tx.execute(
                "DELETE FROM em_members WHERE event_id = ?1 AND user_id = ?2",
                params![id, user],
            )?;
            record(
                tx,
                &Record {
                    event_id: id,
                    at: now,
                    actor: by,
                    kind: LogKind::MemberRemoved,
                    team_id: current.team_id.as_deref(),
                    user_id: Some(user),
                    data: serde_json::json!({}),
                },
            )
        })
    }

    /// The roster, in the order people were added.
    pub fn members(&self, id: &str) -> EventResult<Vec<Member>> {
        let conn = self.conn();
        get_event(&conn, id)?;
        members_of(&conn, id)
    }

    /// The one live event `user` is in, and their table if seated.
    pub fn live_membership(&self, user: &str) -> EventResult<Option<(Event, Option<Team>)>> {
        self.close_idle_if_due()?;
        let conn = self.conn();
        let Some(ev) = other_live_event(&conn, user, "")? else {
            return Ok(None);
        };
        let m = member(&conn, &ev.id, user)?;
        let team = match m.and_then(|m| m.team_id) {
            Some(t) => Some(get_team(&conn, &ev.id, &t)?),
            None => None,
        };
        Ok(Some((ev, team)))
    }

    /// The live event `user` is on the roster of, from its plain columns:
    /// what [`live_membership`](Self::live_membership) finds, even when the
    /// event itself doesn't read.
    pub fn live_event_ref(&self, user: &str) -> EventResult<Option<LiveEventRef>> {
        self.close_idle_if_due()?;
        let conn = self.conn();
        Ok(conn
            .query_row(
                &format!(
                    "SELECT e.id, e.title, e.module_id FROM em_events e
                     JOIN em_members m ON m.event_id = e.id
                     WHERE m.user_id = ?1 AND e.state IN {LIVE_STATES}
                     ORDER BY e.created_at DESC, e.id LIMIT 1"
                ),
                [user],
                |r| {
                    Ok(LiveEventRef {
                        id: r.get(0)?,
                        title: r.get(1)?,
                        module_id: r.get(2)?,
                    })
                },
            )
            .optional()?)
    }

    /// The live events (lobby, running, paused or revealed) on module
    /// `module_id`, oldest first, as `(id, title, state)`. Events left idle
    /// are closed first, so one that has closed itself never holds a
    /// course back (Plan 2e: nothing changes a course a live event uses).
    pub fn live_events_for_module(
        &self,
        module_id: &str,
    ) -> EventResult<Vec<(String, String, EventState)>> {
        self.close_idle_if_due()?;
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT id, title, state FROM em_events
             WHERE module_id = ?1 AND state IN {LIVE_STATES} AND {NOT_DELETED}
             ORDER BY created_at, id"
        ))?;
        let rows = stmt.query_map([module_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get(1)?, r.get::<_, String>(2)?))
        })?;
        let mut out = Vec::new();
        for r in rows {
            let (id, title, state) = r?;
            let state = EventState::parse(&state)
                .ok_or_else(|| EventError::Unreadable(format!("event {id} has state {state}")))?;
            out.push((id, title, state));
        }
        Ok(out)
    }

    /// The events on module `module_id` in one of `states`, oldest first,
    /// with whether each has a final board kept: a course change names
    /// the drafts that follow it and keeps the closed events' boards
    /// first. Events left idle are closed first.
    pub fn events_for_module(
        &self,
        module_id: &str,
        states: &[EventState],
    ) -> EventResult<Vec<ModuleEvent>> {
        self.close_idle_if_due()?;
        let conn = self.conn();
        // A deleted test event (Plan 2d.1) is closed with its board gone:
        // listed, a swap would try to keep a board for an event nothing
        // opens, and refuse the change.
        let mut stmt = conn.prepare(&format!(
            "SELECT e.id, e.title, e.state, e.module_version,
                    EXISTS (SELECT 1 FROM em_final_boards b WHERE b.event_id = e.id)
             FROM em_events e WHERE e.module_id = ?1 AND e.{NOT_DELETED}
             ORDER BY e.created_at, e.id"
        ))?;
        let rows = stmt.query_map([module_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, bool>(4)?,
            ))
        })?;
        let mut out = Vec::new();
        for r in rows {
            let (id, title, state, module_version, board_kept) = r?;
            let state = EventState::parse(&state)
                .ok_or_else(|| EventError::Unreadable(format!("event {id} has state {state}")))?;
            if states.contains(&state) {
                out.push(ModuleEvent {
                    id,
                    title,
                    state,
                    module_version,
                    board_kept,
                });
            }
        }
        Ok(out)
    }

    /// The most recent event `user` is on the roster of that closed within
    /// [`RECENT_CLOSED_SECS`] before now, by the store's clock (P9, P27).
    pub fn recent_closed_membership(&self, user: &str) -> EventResult<Option<Event>> {
        self.close_idle_if_due()?;
        let conn = self.conn();
        let now = self.now();
        let id: Option<String> = conn
            .query_row(
                "SELECT e.id FROM em_events e
                 JOIN em_members m ON m.event_id = e.id AND m.user_id = ?1
                 JOIN em_log l ON l.event_id = e.id AND l.kind = 'transition'
                      AND json_extract(l.data_json, '$.to') = 'closed'
                 WHERE e.state = 'closed' AND l.at >= ?2 AND l.at <= ?3
                 ORDER BY l.at DESC, l.seq DESC LIMIT 1",
                params![user, now - RECENT_CLOSED_SECS, now],
                |r| r.get(0),
            )
            .optional()?;
        id.map(|id| get_event(&conn, &id)).transpose()
    }
}

const SELECT_MEMBER: &str =
    "SELECT event_id, user_id, team_id, added_by, added_at, seated_at FROM em_members";

fn member_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Member> {
    Ok(Member {
        event_id: r.get(0)?,
        user_id: r.get(1)?,
        team_id: r.get(2)?,
        added_by: r.get(3)?,
        added_at: r.get(4)?,
        seated_at: r.get(5)?,
    })
}

/// An event's roster, in the order people were added.
pub(super) fn members_of(conn: &Connection, event_id: &str) -> EventResult<Vec<Member>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT_MEMBER} WHERE event_id = ?1 ORDER BY added_at, rowid"
    ))?;
    let rows = stmt.query_map([event_id], member_from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn member(conn: &Connection, event_id: &str, user: &str) -> EventResult<Option<Member>> {
    Ok(conn
        .query_row(
            &format!("{SELECT_MEMBER} WHERE event_id = ?1 AND user_id = ?2"),
            [event_id, user],
            member_from_row,
        )
        .optional()?)
}

/// A live event other than `except` that `user` is on the roster of.
fn other_live_event(conn: &Connection, user: &str, except: &str) -> EventResult<Option<Event>> {
    let id: Option<String> = conn
        .query_row(
            &format!(
                "SELECT e.id FROM em_events e JOIN em_members m ON m.event_id = e.id
                 WHERE m.user_id = ?1 AND e.id <> ?2 AND e.state IN {LIVE_STATES}
                 ORDER BY e.created_at DESC, e.id LIMIT 1"
            ),
            [user, except],
            |r| r.get(0),
        )
        .optional()?;
    id.map(|id| get_event(conn, &id)).transpose()
}

/// Before `id` opens its lobby: none of its members may be in another live
/// event (a draft's roster can overlap one).
pub(super) fn check_no_other_live_event(
    tx: &Transaction<'_>,
    accounts: &AccountStore,
    id: &str,
) -> EventResult<()> {
    let users: Vec<String> = {
        let mut stmt = tx.prepare("SELECT user_id FROM em_members WHERE event_id = ?1")?;
        let rows = stmt.query_map([id], |r| r.get(0))?;
        rows.collect::<Result<_, _>>()?
    };
    let mut conflicts = Vec::new();
    for u in &users {
        if let Some(other) = other_live_event(tx, u, id)? {
            let name = accounts.get(u)?.map_or_else(|| u.clone(), |a| a.username);
            conflicts.push(format!(
                "The account {name} is already in the live event \"{}\"",
                other.title
            ));
        }
    }
    if conflicts.is_empty() {
        Ok(())
    } else {
        Err(EventError::Conflict(conflicts.join("; ")))
    }
}
