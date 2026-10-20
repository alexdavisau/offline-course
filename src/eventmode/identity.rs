//! Who a person acts as on a module (Plan 2d, design §3.10 "a team plays
//! as one learner identity").
//!
//! While a member's event is live, on that event's module, a seated member
//! acts as their table: `team:<team id>`. Everywhere else, and once the
//! event closes, they are themselves. The substitution can't happen when a
//! request is first resolved, which knows no module (P1): every lesson
//! handler, `module_detail` and `list_modules` ask here, through
//! [`super::gate`], once the module is known.
//!
//! The real person still keys the sandbox quota and run log, their
//! preferences and `actor_user_id` (P10, P33); only progress, working
//! files and drafts move to the table.

use super::{Event, EventError, EventResult, EventStore, Team};

/// What a member of a live event this binary can't read is told, on the
/// event's routes and on every lesson of its module: nothing falls back to
/// their own identity while the event may still be live.
pub const UNREADABLE_MEMBER: &str =
    "This event can't be opened on this server version. Ask your facilitator.";

/// A person's place in the live event that plays a module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    pub event: Event,
    /// `None`: on the roster, not yet at a table.
    pub team: Option<Team>,
}

/// The live event `user` is a member of, when it plays `module_id`; `None`
/// for anyone else and any other module. A live event of this person's
/// that doesn't read (a newer version's row) on `module_id` is
/// [`EventError::Unreadable`] with [`UNREADABLE_MEMBER`], never `None`.
pub fn event_seat(store: &EventStore, user: &str, module_id: &str) -> EventResult<Option<Seat>> {
    match store.live_membership(user) {
        Ok(Some((event, team))) if event.module_id == module_id => Ok(Some(Seat { event, team })),
        Ok(_) => Ok(None),
        Err(EventError::Unreadable(_)) => match store.live_event_ref(user)? {
            Some(r) if r.module_id != module_id => Ok(None),
            _ => Err(EventError::Unreadable(UNREADABLE_MEMBER.into())),
        },
        Err(e) => Err(e),
    }
}

/// The learner id `user` acts as on `module_id`: their table's `team:` id
/// while they are seated in a live event on that module, otherwise their
/// own id.
pub fn acting_learner(store: &EventStore, user: &str, module_id: &str) -> EventResult<String> {
    Ok(match event_seat(store, user, module_id)? {
        Some(Seat {
            team: Some(team), ..
        }) => team.learner_id,
        _ => user.to_string(),
    })
}
