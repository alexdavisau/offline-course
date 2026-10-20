//! Facilitator prizes (Plan 2d Task 6): an `award` log row adds or takes
//! away points for one table, and a `void` row cancels one. Awards are a
//! scoring adjustment, never a message: the scorer
//! ([`super::score`]) reads them back and members meet them only in the
//! leaderboard breakdown, from the reveal. Nothing is ever deleted.
//!
//! Both are written in one transaction with the checks that guard them, so
//! a close or a second void can't slip between the check and the write.

use rusqlite::{params, OptionalExtension};

use super::score::{award_data, void_data};
use super::{
    get_event, get_team, record, EventError, EventResult, EventState, EventStore, LogKind, Record,
};

/// The most points one award adds or takes away.
pub const MAX_AWARD_POINTS: i64 = 1000;
/// The longest award label, in characters.
pub const MAX_AWARD_LABEL_CHARS: usize = 60;

/// Awards and voids are allowed while the event runs, is paused or is
/// revealed. After the close the final board is frozen.
fn check_open(state: EventState, what: &str) -> EventResult<()> {
    match state {
        EventState::Running | EventState::Paused | EventState::Revealed => Ok(()),
        EventState::Closed => Err(EventError::Conflict(format!(
            "{what} can't change once the event is closed: its final board is kept"
        ))),
        s => Err(EventError::Conflict(format!(
            "{what} can't change until the event starts; it is {}",
            s.as_str()
        ))),
    }
}

impl EventStore {
    /// Awards `team_id` `points` (-1000 to 1000) for `label` (1 to
    /// 60 plain characters). Returns the award's `em_log.seq`, which a
    /// void names.
    pub fn award(
        &self,
        id: &str,
        team_id: &str,
        points: i64,
        label: &str,
        by: &str,
    ) -> EventResult<i64> {
        let label = super::checked_name(label, MAX_AWARD_LABEL_CHARS, "An award's label")?;
        if !(-MAX_AWARD_POINTS..=MAX_AWARD_POINTS).contains(&points) {
            return Err(EventError::Invalid(vec![format!(
                "An award is worth -{MAX_AWARD_POINTS} to {MAX_AWARD_POINTS} points"
            )]));
        }
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            check_open(ev.state, "Awards")?;
            get_team(tx, id, team_id)?;
            record(
                tx,
                &Record {
                    event_id: id,
                    at: now,
                    actor: by,
                    kind: LogKind::Award,
                    team_id: Some(team_id),
                    user_id: None,
                    data: award_data(points, &label),
                },
            )?;
            Ok(tx.last_insert_rowid())
        })
    }

    /// Cancels the award at log `seq` `award`, with a `void` row for the
    /// same table. 404 when this event has no such row; 409 when the row
    /// isn't an award (a void, or anything else) or is already voided.
    /// Returns the void's own `seq`.
    pub fn void_award(&self, id: &str, award: i64, by: &str) -> EventResult<i64> {
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            check_open(ev.state, "Awards")?;
            let row: Option<(String, Option<String>)> = tx
                .query_row(
                    "SELECT kind, team_id FROM em_log WHERE event_id = ?1 AND seq = ?2",
                    params![id, award],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let Some((kind, team)) = row else {
                return Err(EventError::NotFound("No such award in this event".into()));
            };
            let team = match (LogKind::parse(&kind), team) {
                (Some(LogKind::Award), Some(team)) => team,
                _ => return Err(EventError::Conflict("That log entry isn't an award".into())),
            };
            let voided: i64 = tx.query_row(
                "SELECT COUNT(*) FROM em_log WHERE event_id = ?1 AND kind = 'void' \
                 AND team_id = ?2 AND json_extract(data_json, '$.award') = ?3",
                params![id, team, award],
                |r| r.get(0),
            )?;
            if voided > 0 {
                return Err(EventError::Conflict("That award is already voided".into()));
            }
            record(
                tx,
                &Record {
                    event_id: id,
                    at: now,
                    actor: by,
                    kind: LogKind::Void,
                    team_id: Some(&team),
                    user_id: None,
                    data: void_data(award),
                },
            )?;
            Ok(tx.last_insert_rowid())
        })
    }
}
