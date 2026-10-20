//! The event gate (Plan 2d): the one place an event's rules meet a lesson
//! request. Every lesson handler calls [`gate`] once `Target::find` has the
//! lesson; `module_detail` and `list_modules` call [`module_view`] per
//! module (P1).
//!
//! For a member of a live event, on that event's module, this task's
//! rules are:
//! - the **scope**: only the play scope (P5) and the gated chapters are
//!   part of the event; anything else is 403 [`OUT_OF_SCOPE`];
//! - the **seating**: a member not yet at a table gets 423 on every lesson
//!   of the module ([`WAIT_FOR_SEAT`] or [`PICK_TABLE`]);
//! - the **identity**: a seated member acts as their table
//!   ([`super::identity`]).
//!
//! The state rules (lobby, pause, the gated reveal, hints and Show answer)
//! are Task 4's, and read the [`Action`]. Everyone else, and every other
//! module, is untouched.

use std::collections::HashSet;

use super::identity::{event_seat, Seat};
use super::{Event, EventError, EventResult, EventState, EventStore, Team, TeamMode};
use crate::module::{Lesson, Module};

/// What a member is told about a lesson outside the event.
pub const OUT_OF_SCOPE: &str = "That isn't part of this event";
/// What an unseated member of an `assigned` event is told.
pub const WAIT_FOR_SEAT: &str = "Waiting for the facilitator to seat you";
/// What an unseated member of a `self_select` event is told.
pub const PICK_TABLE: &str = "Pick your table first";

/// What a lesson request does, for the state rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Reading the lesson, a file or the answer boxes.
    View,
    Check,
    Hint,
    /// Saving the answer boxes.
    SaveDraft,
    /// Saving or dismissing a working file.
    SaveFile,
    Reset,
    Solution,
    Run,
}

/// How an event shows a module to one of its members.
#[derive(Debug, Clone)]
pub struct EventView {
    pub event: Event,
    /// `None`: not yet at a table.
    pub team: Option<Team>,
    play: HashSet<String>,
    gated: HashSet<String>,
}

impl EventView {
    fn new(seat: Seat, m: &Module) -> Self {
        let keys = |ls: Vec<&Lesson>| ls.into_iter().map(|l| l.key.clone()).collect();
        EventView {
            play: keys(seat.event.settings.play_scope(m)),
            gated: keys(seat.event.settings.gated_lessons(m)),
            event: seat.event,
            team: seat.team,
        }
    }

    /// Whether the lesson is part of the event: in its play scope or a
    /// gated chapter.
    pub fn in_scope(&self, key: &str) -> bool {
        self.play.contains(key) || self.gated.contains(key)
    }

    /// Whether the lesson is gated and the facilitator hasn't revealed it.
    pub fn locked(&self, key: &str) -> bool {
        self.gated.contains(key) && self.event.state != EventState::Revealed
    }

    /// The learner id the member acts as here: their table's, once seated.
    pub fn learner_id(&self) -> Option<&str> {
        self.team.as_ref().map(|t| t.learner_id.as_str())
    }
}

/// How a module shows to a person.
#[derive(Debug, Clone)]
pub enum ModuleView {
    /// As practice: theirs, whole.
    Own,
    /// As their live event's module.
    Event(Box<EventView>),
}

/// How `m` shows to `user`. A live event of theirs on `m` that this binary
/// can't read is [`EventError::Unreadable`] (never `Own`).
pub fn module_view(store: &EventStore, user: &str, m: &Module) -> EventResult<ModuleView> {
    Ok(match event_seat(store, user, &m.id)? {
        Some(seat) => ModuleView::Event(Box::new(EventView::new(seat, m))),
        None => ModuleView::Own,
    })
}

/// Who a lesson request acts as, once the gate has let it through.
#[derive(Debug, Clone)]
pub enum Gate {
    /// The person themselves: not an event lesson for them.
    Own { learner_id: String },
    /// A seated member on their live event's module, acting as the table.
    Event(Box<TableGate>),
}

/// A seated member's request on their live event's module.
#[derive(Debug, Clone)]
pub struct TableGate {
    pub view: EventView,
    pub team: Team,
    /// The real person, recorded on every event written for the table.
    pub actor_user_id: String,
}

impl Gate {
    /// The person acting as themselves (the local app, or no event).
    pub fn own(learner_id: &str) -> Self {
        Gate::Own {
            learner_id: learner_id.to_string(),
        }
    }

    /// The learner id progress, working files and drafts go under.
    pub fn learner_id(&self) -> &str {
        match self {
            Gate::Own { learner_id } => learner_id,
            Gate::Event(t) => &t.team.learner_id,
        }
    }

    /// The real person, when acting for a table.
    pub fn actor_user_id(&self) -> Option<&str> {
        match self {
            Gate::Own { .. } => None,
            Gate::Event(t) => Some(&t.actor_user_id),
        }
    }

    /// The event's view of the module, when acting for a table.
    pub fn view(&self) -> Option<&EventView> {
        match self {
            Gate::Own { .. } => None,
            Gate::Event(t) => Some(&t.view),
        }
    }
}

/// The gate for `user`'s `action` on lesson `l` of `m`. The scope comes
/// first (403), then the seating (423); a seated member acts as their
/// table. Task 4 adds the state rules, which read `_action`.
pub fn gate(
    store: &EventStore,
    user: &str,
    m: &Module,
    l: &Lesson,
    _action: Action,
) -> EventResult<Gate> {
    let view = match module_view(store, user, m)? {
        ModuleView::Own => return Ok(Gate::own(user)),
        ModuleView::Event(view) => view,
    };
    if !view.in_scope(&l.key) {
        return Err(EventError::Forbidden(OUT_OF_SCOPE.into()));
    }
    let Some(team) = view.team.clone() else {
        return Err(EventError::Locked(
            match view.event.settings.team_mode {
                TeamMode::Assigned => WAIT_FOR_SEAT,
                TeamMode::SelfSelect => PICK_TABLE,
            }
            .into(),
        ));
    };
    Ok(Gate::Event(Box::new(TableGate {
        view: *view,
        team,
        actor_user_id: user.to_string(),
    })))
}
