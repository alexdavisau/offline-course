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
//! Then, for a seated member (Task 4), by the [`Action`]:
//! - **Python** refused at request time: a lesson with an editable `.py`
//!   (a module reload can make one) is 409 [`super::EVENT_PYTHON_REASON`]
//!   for every action but viewing (P4);
//! - **Show answer** is off: 403 [`SOLUTION_OFF`] in every state;
//! - the **state rules** ([`EventView::rule`]):
//!
//! | State | Play lessons | Gated lessons |
//! |---|---|---|
//! | `lobby` | a waiting card ([`LOBBY`]); every action 423 | locked ([`GATED`]) |
//! | `running` | everything; the hint as [`super::hints`] says | locked |
//! | `paused` | viewing only; every action 423 [`PAUSED`] | locked |
//! | `revealed` | viewing only; every action 423 [`CASE_CLOSED`] | everything |
//!
//! A locked lesson's JSON is a card (`{key, title, locked, reason}`) and
//! every action on it, its file and answer reads included, is 423. After
//! `closed` the member is themselves again. Everyone else, and every
//! other module, is untouched.
//!
//! The gate is read once, when a request starts. A check runs for seconds,
//! so `check` reads it again just before it records the attempt
//! ([`same_table`]); what is left is the moment between that read and the
//! write, which the scorer's window covers for the reveal and the close
//! (Task 5).

use std::collections::HashSet;

use super::hints::Window;
use super::identity::{event_seat, Seat};
use super::{
    refuse_learner_python, Event, EventError, EventResult, EventState, EventStore, Team, TeamMode,
};
use crate::module::{Lesson, Module};

/// What a member is told about a lesson outside the event.
pub const OUT_OF_SCOPE: &str = "That isn't part of this event";
/// What an unseated member of an `assigned` event is told.
pub const WAIT_FOR_SEAT: &str = "Waiting for the facilitator to seat you";
/// What an unseated member of a `self_select` event is told.
pub const PICK_TABLE: &str = "Pick your table first";
/// A play lesson before the event starts.
pub const LOBBY: &str = "The facilitator hasn't started yet";
/// A gated lesson before the reveal.
pub const GATED: &str = "The facilitator opens this at the end";
/// Any action on a play lesson while the event is paused.
pub const PAUSED: &str = "Paused by the facilitator";
/// Any action on a play lesson after the reveal.
pub const CASE_CLOSED: &str = "The case is closed";
/// Show answer, for a member, in any state (Alex Q6).
pub const SOLUTION_OFF: &str = "Show answer is off during events";
/// Any action while the loaded module isn't the version the event plays
/// (a redeploy once the event has started): nothing is recorded against
/// it. Before the start the event follows the course instead.
pub const MODULE_CHANGED: &str = "This event's course changed on the server. Ask your facilitator.";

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

    /// Whether the lesson is in a gated chapter.
    pub fn is_gated(&self, key: &str) -> bool {
        self.gated.contains(key)
    }

    /// Why the lesson shows as a card instead of itself: gated before the
    /// reveal, or any lesson in the lobby.
    pub fn card(&self, key: &str) -> Option<&'static str> {
        if self.locked(key) {
            Some(GATED)
        } else if self.event.state == EventState::Lobby {
            Some(LOBBY)
        } else {
            None
        }
    }

    /// Why the lesson can be viewed but not acted on: a play lesson while
    /// paused or after the reveal.
    fn read_only(&self, key: &str) -> Option<&'static str> {
        if self.gated.contains(key) {
            return None;
        }
        match self.event.state {
            EventState::Paused => Some(PAUSED),
            EventState::Revealed => Some(CASE_CLOSED),
            _ => None,
        }
    }

    /// The state rules for a seated member's `a` on `key` (the table in
    /// the module docs). The hint's own rule is the hint route's.
    pub fn rule(&self, key: &str, a: Action) -> EventResult<()> {
        if a == Action::Solution {
            return Err(EventError::Forbidden(SOLUTION_OFF.into()));
        }
        if let Some(why) = self.card(key) {
            return Err(EventError::Locked(why.into()));
        }
        match self.read_only(key) {
            Some(why) if a != Action::View => Err(EventError::Locked(why.into())),
            _ => Ok(()),
        }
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

    /// Whether a Check saves the typed answer before it runs. Practice
    /// does, as before events, so a busy or failed run never loses it. An
    /// event check saves it only once the check may be recorded for the
    /// table (after the second gate read), so a check that spans a pause,
    /// close or move changes nothing for the old table.
    pub fn saves_draft_before_check(&self) -> bool {
        matches!(self, Gate::Own { .. })
    }

    /// The event's view of the module, when acting for a table.
    pub fn view(&self) -> Option<&EventView> {
        match self {
            Gate::Own { .. } => None,
            Gate::Event(t) => Some(&t.view),
        }
    }
}

/// The scope (403) and the seating (423): who `user` acts as on `l`,
/// before any rule that reads the action.
fn seated(store: &EventStore, user: &str, m: &Module, l: &Lesson) -> EventResult<Gate> {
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

/// The gate for `user`'s `action` on lesson `l` of `m`: the scope (403),
/// the seating (423), then for a seated member's action the module
/// version (409 [`MODULE_CHANGED`]) and the Python re-check (409, P4),
/// Show answer (403) and the state rules (423). A seated member acts
/// as their table.
pub fn gate(
    store: &EventStore,
    user: &str,
    m: &Module,
    l: &Lesson,
    action: Action,
) -> EventResult<Gate> {
    let g = seated(store, user, m, l)?;
    if let Gate::Event(t) = &g {
        if action != Action::View {
            // The event is scored against its own module version only. In
            // the lobby every action waits anyway: Start brings the event
            // to the course as loaded then, or refuses (I1).
            if t.view.event.state != EventState::Lobby && m.version != t.view.event.module_version {
                return Err(EventError::Conflict(MODULE_CHANGED.into()));
            }
            // The lesson as loaded now: a reload can change it (P4).
            refuse_learner_python(l).map_err(|why| EventError::Conflict(why.into()))?;
        }
        t.view.rule(&l.key, action)?;
    }
    Ok(g)
}

/// The gate for the lesson GET: who `user` acts as, and, for a member,
/// why the lesson shows as a card (`{key, title, locked, reason}`) rather
/// than itself (P22: placed after `Target::find`).
pub fn lesson_gate(
    store: &EventStore,
    user: &str,
    m: &Module,
    l: &Lesson,
) -> EventResult<(Gate, Option<&'static str>)> {
    let g = seated(store, user, m, l)?;
    let card = g.view().and_then(|v| v.card(&l.key));
    Ok((g, card))
}

/// The lesson's scoring window in the member's event, from the log rows
/// this binary can read (rows of unknown kinds are skipped, per row).
pub fn lesson_window(store: &EventStore, t: &TableGate, key: &str) -> EventResult<Window> {
    let log = store.readable_log(&t.view.event.id)?;
    Ok(Window::for_lesson(&log, t.view.is_gated(key)))
}

/// Whether `again`, the gate read a second time, still lets the request
/// write where `first` would: the same learner id, so a check that ran
/// while the event paused or closed, or while its member was moved or
/// removed, isn't recorded for the old table (Task 3 review M3).
pub fn same_table(first: &Gate, again: &Gate) -> bool {
    first.learner_id() == again.learner_id()
}

#[cfg(test)]
mod tests {
    use super::{same_table, EventView, Gate, TableGate};
    use crate::eventmode::{Event, EventSettings, EventState, Team};

    #[test]
    fn same_table_compares_who_the_request_writes_as() {
        assert!(same_table(&Gate::own("ann"), &Gate::own("ann")));
        assert!(!same_table(&Gate::own("ann"), &Gate::own("team:x")));
    }

    /// Final review M4: practice saves the typed answer before its check
    /// runs, as before events; an event check only once it may record.
    #[test]
    fn only_practice_saves_the_draft_before_the_check() {
        assert!(Gate::own("ann").saves_draft_before_check());
        let team = Team {
            id: "t".into(),
            event_id: "e".into(),
            name: "Table 1".into(),
            position: 1,
            learner_id: Team::learner_id_for("t"),
            created_at: 0,
        };
        let event = Event {
            id: "e".into(),
            title: "Night".into(),
            module_id: "m".into(),
            module_version: "1".into(),
            settings: EventSettings::default(),
            state: EventState::Running,
            created_by: "fay".into(),
            created_at: 0,
            version: 1,
        };
        let g = Gate::Event(Box::new(TableGate {
            view: EventView {
                event,
                team: Some(team.clone()),
                play: Default::default(),
                gated: Default::default(),
            },
            team,
            actor_user_id: "ann".into(),
        }));
        assert!(!g.saves_draft_before_check());
    }
}
