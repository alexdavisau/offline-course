//! Plan 2d Task 1: the event store, its lifecycle, teams and roster.
//!
//! The case modules are read in place, never copied or edited; the
//! Python refusal uses `tests/fixtures_events/`, a neutral fixture.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, UNIX_EPOCH};

use sha2::{Digest, Sha256};
use trainer::accounts::{AccountStore, ManualClock, UserRole};
use trainer::eventmode::expiry::{AUTO_CLOSE_ACTOR, AUTO_CLOSE_SECS, PAUSED_AUTO_CLOSE_SECS};
use trainer::eventmode::state::{elapsed, scoring_window, transition};
use trainer::eventmode::{
    EventError, EventSettings, EventState, EventStore, LogKind, SeatBy, TeamMode,
    EVENT_PYTHON_REASON,
};
use trainer::module::{load_module, Module};

const START: u64 = 1_800_000_000;

// ---------------------------------------------------------------- helpers

/// The digest of the case fixtures, taken the first time any test here
/// reads them.
static CASE_DIGEST_BEFORE: OnceLock<String> = OnceLock::new();

/// SHA-256 over every file (path and bytes) under the two case modules.
fn case_digest() -> String {
    fn walk(dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else {
                out.insert(p.display().to_string(), std::fs::read(&p).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(Path::new("modules/case-0"), &mut files);
    walk(Path::new("modules/case-1"), &mut files);
    let mut h = Sha256::new();
    for (path, bytes) in &files {
        h.update(path.as_bytes());
        h.update([0]);
        h.update((bytes.len() as u64).to_le_bytes());
        h.update(bytes);
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn case(name: &str) -> Module {
    CASE_DIGEST_BEFORE.get_or_init(case_digest);
    load_module(&Path::new("modules").join(name)).expect("case module loads")
}

fn fixture() -> Module {
    load_module(Path::new("tests/fixtures_events/events")).expect("event fixture loads")
}

fn settings(play: &[&str], gated: &[&str]) -> EventSettings {
    EventSettings {
        play_chapters: play.iter().map(|s| s.to_string()).collect(),
        gated_chapters: gated.iter().map(|s| s.to_string()).collect(),
        ..EventSettings::default()
    }
}

struct Env {
    _dir: tempfile::TempDir,
    clock: Arc<ManualClock>,
    accounts: Arc<AccountStore>,
    events: EventStore,
}

impl Env {
    fn new() -> Env {
        Env::with_audit(None)
    }

    /// An env whose store writes its own audit lines to `sink`.
    fn with_audit(sink: Option<Arc<Mutex<Vec<String>>>>) -> Env {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("progress.db");
        let clock = Arc::new(ManualClock::new(UNIX_EPOCH + Duration::from_secs(START)));
        let accounts = Arc::new(AccountStore::open(&db).unwrap());
        let mut events = EventStore::open(&db, accounts.clone(), clock.clone()).unwrap();
        if let Some(sink) = sink {
            events = events.with_audit(Arc::new(move |line| sink.lock().unwrap().push(line)));
        }
        Env {
            _dir: dir,
            clock,
            accounts,
            events,
        }
    }

    fn user(&self, name: &str, roles: &[UserRole]) -> String {
        self.accounts
            .create_user(name, name, None, roles)
            .unwrap()
            .id
    }

    fn learner(&self, name: &str) -> String {
        self.user(name, &[UserRole::Learner])
    }

    fn facilitator(&self) -> String {
        self.user("fac", &[UserRole::Facilitator])
    }

    /// A draft event on the fixture's warm-up chapter.
    fn event(&self, by: &str, title: &str) -> String {
        self.event_with(by, title, settings(&["01-warm-up"], &["03-debrief"]))
    }

    fn event_with(&self, by: &str, title: &str, s: EventSettings) -> String {
        self.events
            .create(title, &fixture(), s, true, by)
            .expect("event created")
            .id
    }

    fn advance(&self, secs: u64) {
        self.clock.advance(Duration::from_secs(secs));
    }

    fn go(&self, id: &str, to: EventState, by: &str) {
        self.events
            .transition(id, to, Some(&fixture()), true, by)
            .expect("transition");
    }

    fn log_len(&self, id: &str) -> usize {
        self.events.log(id).unwrap().len()
    }
}

// ---------------------------------------------------------- state machine

#[test]
fn state_machine_allows_only_listed_transitions() {
    use EventState::*;
    let all = [Draft, Lobby, Running, Paused, Revealed, Closed];
    let allowed = [
        (Draft, Lobby),
        (Lobby, Running),
        (Running, Paused),
        (Paused, Running),
        (Running, Revealed),
        (Paused, Revealed),
        (Revealed, Closed),
        (Draft, Closed),
        (Lobby, Closed),
        (Running, Closed),
        (Paused, Closed),
    ];
    for from in all {
        for to in all {
            let want = allowed.contains(&(from, to));
            assert_eq!(
                transition(from, to).is_ok(),
                want,
                "{from:?} -> {to:?} should be {}",
                if want { "allowed" } else { "refused" }
            );
        }
    }
}

#[test]
fn nothing_leaves_closed_or_returns_from_revealed() {
    use EventState::*;
    for to in [Draft, Lobby, Running, Paused, Revealed, Closed] {
        assert!(transition(Closed, to).is_err(), "closed -> {to:?}");
    }
    for to in [Draft, Lobby, Running, Paused, Revealed] {
        assert!(transition(Revealed, to).is_err(), "revealed -> {to:?}");
    }

    // The store applies the same rule, and a refusal writes nothing.
    let env = Env::new();
    let fac = env.facilitator();
    let id = env.event(&fac, "Night one");
    env.go(&id, EventState::Lobby, &fac);
    env.go(&id, EventState::Running, &fac);
    env.go(&id, EventState::Revealed, &fac);
    let before = env.events.get(&id).unwrap();
    let err = env
        .events
        .transition(&id, EventState::Running, Some(&fixture()), true, &fac)
        .unwrap_err();
    assert_eq!(err.status(), 409);
    let after = env.events.get(&id).unwrap();
    assert_eq!(after.state, EventState::Revealed);
    assert_eq!(after.version, before.version, "a refusal writes nothing");
    env.events.close(&id, &fac).unwrap();
    assert_eq!(env.events.get(&id).unwrap().state, EventState::Closed);
    assert_eq!(
        env.events
            .transition(&id, EventState::Lobby, Some(&fixture()), true, &fac)
            .unwrap_err()
            .status(),
        409
    );
}

#[test]
fn elapsed_excludes_paused_time() {
    let env = Env::new();
    let fac = env.facilitator();
    let id = env.event(&fac, "Clocked");
    let t0 = START as i64;
    env.advance(30);
    env.go(&id, EventState::Lobby, &fac);
    env.advance(60); // lobby time doesn't count
    env.go(&id, EventState::Running, &fac); // t0 + 90
    env.advance(100);
    env.go(&id, EventState::Paused, &fac); // t0 + 190: 100 s run
    env.advance(500);
    env.go(&id, EventState::Running, &fac); // t0 + 690
    env.advance(40);
    let log = env.events.log(&id).unwrap();
    let now = t0 + 730;
    assert_eq!(elapsed(&log, now), 140, "100 s, a pause, then 40 s running");
    env.go(&id, EventState::Revealed, &fac); // t0 + 730
    env.advance(1000);
    let log = env.events.log(&id).unwrap();
    assert_eq!(
        elapsed(&log, t0 + 1730),
        140,
        "the clock stops at the reveal"
    );
    env.go(&id, EventState::Closed, &fac); // t0 + 1730
    let log = env.events.log(&id).unwrap();
    assert_eq!(
        scoring_window(&log),
        (Some(t0 + 90), Some(t0 + 730), Some(t0 + 1730))
    );
    // Log rows carry the injected clock's time.
    assert!(log.iter().all(|r| r.at >= t0 && r.at <= t0 + 1730));
}

// --------------------------------------------------------------- settings

#[test]
fn settings_validate_against_case_fixtures() {
    for name in ["case-0", "case-1"] {
        let m = case(name);
        let first_key = m.chapters[0].lessons[0].key.clone();

        // The no-SQL variant, gated debrief: valid with or without the
        // sandbox, and its scope opens with the case brief (P5).
        let s = settings(&["02-without-sql"], &["03-case-closed"]);
        assert_eq!(s.validate(&m, false), Ok(()), "{name}: no-SQL, no sandbox");
        assert_eq!(s.validate(&m, true), Ok(()), "{name}: no-SQL, sandbox");
        let scope: Vec<&str> = s.play_scope(&m).iter().map(|l| l.key.as_str()).collect();
        assert_eq!(scope[0], first_key, "{name}: scope starts with the brief");
        assert!(scope
            .iter()
            .all(|k| *k == first_key || k.ends_with("-no-sql")));
        assert_eq!(
            scope.len(),
            7,
            "{name}: the brief, five clues, the accusation"
        );
        assert!(!scope.contains(&"five-decisions"), "gated lessons stay out");
        assert_eq!(
            s.accusation_lesson(&m).map(|l| l.key.as_str()),
            Some("accusation-no-sql")
        );

        // The SQL chapter: six editor lessons without the sandbox (P7, P8).
        let s = settings(&["01-the-case"], &["03-case-closed"]);
        let errs = s.validate(&m, false).expect_err("needs the sandbox");
        let editor: Vec<&str> = m.chapters[0]
            .lessons
            .iter()
            .filter(|l| l.work_area == trainer::module::WorkArea::Editor)
            .map(|l| l.key.as_str())
            .collect();
        assert_eq!(editor.len(), 6, "{name}: six editor lessons");
        for k in &editor {
            assert!(
                errs.iter().any(|e| e.contains(&format!("\"{k}\""))),
                "{name}: {k} is named in {errs:?}"
            );
        }
        assert_eq!(errs.len(), 6, "{name}: only the editor lessons: {errs:?}");
        assert_eq!(
            s.validate(&m, true),
            Ok(()),
            "{name}: valid with the sandbox"
        );

        // Refusals.
        let both = settings(&["02-without-sql"], &["02-without-sql"]);
        assert!(both.validate(&m, true).is_err(), "same chapter in both");
        let missing = settings(&["09-nowhere"], &["03-case-closed"]);
        let errs = missing.validate(&m, true).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("09-nowhere")), "{errs:?}");
        let two = settings(&["01-the-case", "02-without-sql"], &["03-case-closed"]);
        assert!(
            two.validate(&m, true).is_err(),
            "two accusations, none chosen"
        );
        let mut hints = settings(&["02-without-sql"], &["03-case-closed"]);
        hints.hint_unlock_after = 11;
        let errs = hints.validate(&m, true).unwrap_err();
        assert!(
            errs.iter().any(|e| e.contains("hint_unlock_after")),
            "{errs:?}"
        );
        let mut points = settings(&["02-without-sql"], &["03-case-closed"]);
        points.points.accusation_bonus[0] = 1001;
        assert!(points.validate(&m, true).is_err(), "points out of range");
        assert!(settings(&[], &["03-case-closed"])
            .validate(&m, true)
            .is_err());
        assert!(settings(&["02-without-sql"], &[])
            .validate(&m, true)
            .is_err());

        // Defaults: the SQL chapter with the sandbox, the no-SQL one without.
        let d = EventSettings::default_for(&m, true);
        assert_eq!(d.play_chapters, ["01-the-case"]);
        assert_eq!(d.gated_chapters, ["03-case-closed"]);
        let d = EventSettings::default_for(&m, false);
        assert_eq!(d.play_chapters, ["02-without-sql"]);
        assert_eq!(d.validate(&m, false), Ok(()));
    }

    // A play chapter with no project, from the neutral fixture: a chosen
    // accusation outside the play chapters is refused too.
    let m = fixture();
    let mut s = settings(&["01-warm-up"], &["03-debrief"]);
    assert_eq!(s.validate(&m, true), Ok(()));
    s.accusation = Some("first".into());
    assert_eq!(s.validate(&m, true), Ok(()), "a chosen accusation");
    s.accusation = Some("review".into());
    assert!(s.validate(&m, true).is_err(), "accusation outside play");
}

#[test]
fn a_play_chapter_without_a_project_is_refused() {
    let m = case("case-0");
    // Every case chapter ends with a project, so strip one from a copy in
    // memory (the files are untouched).
    let mut m2 = m.clone();
    for l in &mut m2.chapters[1].lessons {
        l.project = false;
    }
    let errs = settings(&["02-without-sql"], &["03-case-closed"])
        .validate(&m2, true)
        .unwrap_err();
    assert!(errs.iter().any(|e| e.contains("accusation")), "{errs:?}");
}

#[test]
fn settings_reject_unknown_keys_and_fill_defaults() {
    let s: EventSettings =
        serde_json::from_str(r#"{"play_chapters":["a"],"gated_chapters":["b"]}"#).unwrap();
    assert_eq!(s.team_mode, TeamMode::Assigned);
    assert_eq!(s.hint_unlock_after, 2);
    assert_eq!(s.duration_min, Some(20));
    assert_eq!(s.points.clue, 100);
    assert_eq!(s.points.clue_bonus, [50, 30, 20]);
    assert_eq!(s.points.accusation, 300);
    assert_eq!(s.points.accusation_bonus, [300, 200, 100]);
    assert_eq!(s.points.optional_goal, 50);
    assert_eq!(s.points.debrief, 150);
    assert!(serde_json::from_str::<EventSettings>(r#"{"show_answer":true}"#).is_err());
    assert!(serde_json::from_str::<EventSettings>(r#"{"points":{"bonus":1}}"#).is_err());
    let s: EventSettings = serde_json::from_str(r#"{"team_mode":"self_select"}"#).unwrap();
    assert_eq!(s.team_mode, TeamMode::SelfSelect);
}

#[test]
fn settings_refuse_lessons_that_run_learner_python() {
    let m = fixture();
    let s = settings(&["02-python"], &["03-debrief"]);
    let errs = s.validate(&m, true).expect_err("Python is refused");
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert!(errs[0].contains("\"script\""), "{errs:?}");
    assert!(errs[0].contains(EVENT_PYTHON_REASON), "{errs:?}");
    // Gated chapters are held to the same rule.
    let s = settings(&["01-warm-up"], &["02-python"]);
    let errs = s.validate(&m, true).expect_err("gated Python is refused");
    assert!(errs.iter().any(|e| e.contains("\"script\"")), "{errs:?}");
    // And the store won't create such an event.
    let env = Env::new();
    let fac = env.facilitator();
    let err = env
        .events
        .create(
            "Py",
            &m,
            settings(&["02-python"], &["03-debrief"]),
            true,
            &fac,
        )
        .unwrap_err();
    assert_eq!(err.status(), 400);
    assert!(err.to_string().contains(EVENT_PYTHON_REASON), "{err}");
}

// ------------------------------------------------------------------ teams

#[test]
fn team_learner_ids_are_unique_and_prefixed() {
    let env = Env::new();
    let fac = env.facilitator();
    let a = env.event(&fac, "A");
    let b = env.event(&fac, "B");
    let mut seen = std::collections::HashSet::new();
    for id in [&a, &b] {
        for _ in 0..3 {
            env.events.add_team(id, None, &fac).unwrap();
        }
    }
    let renamed = env.events.teams(&a).unwrap()[0].id.clone();
    env.events
        .rename_team(&a, &renamed, "The Owls", &fac)
        .unwrap();
    for id in [&a, &b] {
        let teams = env.events.teams(id).unwrap();
        assert_eq!(teams.len(), 3);
        for (i, t) in teams.iter().enumerate() {
            let u = uuid::Uuid::parse_str(&t.id).expect("team id is a UUID");
            assert_eq!(u.get_version(), Some(uuid::Version::Random), "UUID v4");
            assert_eq!(t.learner_id, format!("team:{}", t.id));
            assert_eq!(t.position, i as i64 + 1);
            assert!(seen.insert(t.learner_id.clone()), "unique learner id");
        }
    }
    let names: Vec<String> = env
        .events
        .teams(&a)
        .unwrap()
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(names, ["The Owls", "Table 2", "Table 3"]);
}

// ----------------------------------------------------------------- roster

#[test]
fn user_in_one_live_event_at_a_time() {
    let env = Env::new();
    let fac = env.facilitator();
    let sam = env.learner("sam");
    let first = env.event(&fac, "First night");
    let second = env.event(&fac, "Second night");
    env.events.add_members(&first, &[&sam], None, &fac).unwrap();
    env.go(&first, EventState::Lobby, &fac);
    let err = env
        .events
        .add_members(&second, &[&sam], None, &fac)
        .unwrap_err();
    assert_eq!(err.status(), 409);
    assert!(err.to_string().contains("First night"), "{err}");

    // A draft that shares a member can't open its lobby either.
    let third = env.event(&fac, "Third night");
    let kim = env.learner("kim");
    env.events.add_members(&third, &[&kim], None, &fac).unwrap();
    env.events.add_members(&first, &[&kim], None, &fac).unwrap();
    let err = env
        .events
        .transition(&third, EventState::Lobby, Some(&fixture()), true, &fac)
        .unwrap_err();
    assert_eq!(err.status(), 409);
    assert!(err.to_string().contains("First night"), "{err}");

    let (live, team) = env.events.live_membership(&sam).unwrap().unwrap();
    assert_eq!(live.id, first);
    assert!(team.is_none());

    env.events.close(&first, &fac).unwrap();
    assert!(env.events.live_membership(&sam).unwrap().is_none());
    env.events
        .add_members(&second, &[&sam], None, &fac)
        .expect("free after the first closes");
    env.go(&third, EventState::Lobby, &fac);
}

#[test]
fn only_enabled_accounts_with_a_role_can_be_members() {
    let env = Env::new();
    let fac = env.facilitator();
    let id = env.event(&fac, "Night");
    let admin = env.user("boss", &[UserRole::Admin]);
    let facil = env.user("helper", &[UserRole::Facilitator]);
    let gone = env.learner("gone");
    env.accounts.set_disabled(&gone, true).unwrap();
    let nobody = env.user("nobody", &[]);
    // A disabled account and one with no role are refused, by name.
    for (who, name) in [(&gone, "gone"), (&nobody, "nobody")] {
        let err = env.events.add_members(&id, &[who], None, &fac).unwrap_err();
        assert_eq!(err.status(), 400, "{name}");
        assert!(err.to_string().contains(name), "{err}");
    }
    let err = env
        .events
        .add_members(&id, &["no-such-user"], None, &fac)
        .unwrap_err();
    assert_eq!(err.status(), 400);
    assert!(env.events.members(&id).unwrap().is_empty(), "nothing added");
    // Roles are additive: an admin or a facilitator may sit at a real
    // event's table, as may a learner who is also an admin.
    let both = env.user("both", &[UserRole::Learner, UserRole::Admin]);
    for who in [&admin, &facil, &both] {
        env.events.add_members(&id, &[who], None, &fac).unwrap();
    }
    assert_eq!(env.events.members(&id).unwrap().len(), 3);
}

#[test]
fn self_select_seating_rules() {
    let env = Env::new();
    let fac = env.facilitator();
    let sam = env.learner("sam");
    let mut s = settings(&["01-warm-up"], &["03-debrief"]);
    s.team_mode = TeamMode::SelfSelect;
    let id = env.event_with(&fac, "Pick a table", s);
    let t1 = env.events.add_team(&id, None, &fac).unwrap().id;
    let t2 = env.events.add_team(&id, None, &fac).unwrap().id;
    env.events.add_members(&id, &[&sam], None, &fac).unwrap();
    env.go(&id, EventState::Lobby, &fac);

    env.events
        .seat(&id, &sam, Some(&t1), SeatBy::Member)
        .unwrap();
    env.events
        .seat(&id, &sam, Some(&t2), SeatBy::Member)
        .unwrap();
    let (_, team) = env.events.live_membership(&sam).unwrap().unwrap();
    assert_eq!(team.unwrap().id, t2, "switched tables");

    env.go(&id, EventState::Running, &fac);
    let err = env
        .events
        .seat(&id, &sam, Some(&t1), SeatBy::Member)
        .unwrap_err();
    assert_eq!(err.status(), 409, "fixed once running");

    // Assigned mode: never by the member.
    let kim = env.learner("kim");
    let id2 = env.event(&fac, "Assigned");
    let t = env.events.add_team(&id2, None, &fac).unwrap().id;
    env.events.add_members(&id2, &[&kim], None, &fac).unwrap();
    env.go(&id2, EventState::Lobby, &fac);
    let err = env
        .events
        .seat(&id2, &kim, Some(&t), SeatBy::Member)
        .unwrap_err();
    assert_eq!(err.status(), 403);
    // A team of another event is refused.
    let err = env
        .events
        .seat(&id2, &kim, Some(&t1), SeatBy::Facilitator(&fac))
        .unwrap_err();
    assert_eq!(err.status(), 404);
}

#[test]
fn facilitator_can_move_until_reveal() {
    let env = Env::new();
    let fac = env.facilitator();
    let sam = env.learner("sam");
    let late = env.learner("late");
    let id = env.event(&fac, "Moves");
    let t1 = env.events.add_team(&id, None, &fac).unwrap().id;
    let t2 = env.events.add_team(&id, None, &fac).unwrap().id;
    env.events
        .add_members(&id, &[&sam], Some(&t1), &fac)
        .unwrap();
    env.go(&id, EventState::Lobby, &fac);
    env.go(&id, EventState::Running, &fac);
    let by = SeatBy::Facilitator(&fac);
    env.events.seat(&id, &sam, Some(&t2), by).unwrap();
    env.go(&id, EventState::Paused, &fac);
    env.events.seat(&id, &sam, None, by).unwrap();
    let m = env.events.members(&id).unwrap();
    assert_eq!(m[0].team_id, None);
    assert_eq!(m[0].seated_at, None);
    env.events.seat(&id, &sam, Some(&t1), by).unwrap();
    // A latecomer can be added while running or paused.
    env.events
        .add_members(&id, &[&late], Some(&t2), &fac)
        .unwrap();
    env.go(&id, EventState::Running, &fac);
    env.events.remove(&id, &late, &fac).unwrap();
    env.go(&id, EventState::Revealed, &fac);

    assert_eq!(
        env.events
            .seat(&id, &sam, Some(&t2), by)
            .unwrap_err()
            .status(),
        409
    );
    assert_eq!(
        env.events.remove(&id, &sam, &fac).unwrap_err().status(),
        409
    );
    let late2 = env.learner("later");
    assert_eq!(
        env.events
            .add_members(&id, &[&late2], None, &fac)
            .unwrap_err()
            .status(),
        409
    );
    let (_, team) = env.events.live_membership(&sam).unwrap().unwrap();
    assert_eq!(team.unwrap().id, t1, "revealed is still live");
}

#[test]
fn recent_closed_membership_is_seven_days() {
    let env = Env::new();
    let fac = env.facilitator();
    let sam = env.learner("sam");
    let id = env.event(&fac, "Done");
    env.events.add_members(&id, &[&sam], None, &fac).unwrap();
    assert!(env.events.recent_closed_membership(&sam).unwrap().is_none());
    env.events.close(&id, &fac).unwrap();
    // Read against the store's own clock (P9), not a caller's.
    env.advance(7 * 86_400);
    let got = env.events.recent_closed_membership(&sam).unwrap();
    assert_eq!(got.map(|e| e.id), Some(id.clone()));
    env.advance(1);
    assert!(env.events.recent_closed_membership(&sam).unwrap().is_none());
}

// -------------------------------------------------------------------- log

#[test]
fn log_is_append_only() {
    // No statement in src/eventmode updates or deletes a log row.
    let re = regex::Regex::new(r"(?i)\b(update|delete\s+from|replace\s+into)\s+em_log\b").unwrap();
    for e in std::fs::read_dir("src/eventmode").unwrap() {
        let p = e.unwrap().path();
        let src = std::fs::read_to_string(&p).unwrap();
        assert!(!re.is_match(&src), "{} changes em_log rows", p.display());
    }

    // Across a full lifecycle the log only grows, and every write bumps
    // the event's version.
    let env = Env::new();
    let fac = env.facilitator();
    let sam = env.learner("sam");
    let kim = env.learner("kim");
    let id = env.event(&fac, "Lifecycle");
    let mut len = env.log_len(&id);
    let mut version = env.events.get(&id).unwrap().version;
    let mut step = |env: &Env, what: &str| {
        let n = env.log_len(&id);
        let v = env.events.get(&id).unwrap().version;
        assert!(n > len, "{what}: log grew ({len} -> {n})");
        assert!(v > version, "{what}: version went up");
        len = n;
        version = v;
    };
    let t1 = env.events.add_team(&id, None, &fac).unwrap().id;
    step(&env, "team_added");
    env.events.rename_team(&id, &t1, "Owls", &fac).unwrap();
    step(&env, "team_renamed");
    env.events
        .set_settings(
            &id,
            &fixture(),
            settings(&["01-warm-up"], &["03-debrief"]),
            true,
            &fac,
        )
        .unwrap();
    step(&env, "settings_changed");
    env.events
        .add_members(&id, &[&sam, &kim], None, &fac)
        .unwrap();
    step(&env, "member_added");
    env.go(&id, EventState::Lobby, &fac);
    step(&env, "lobby");
    env.events
        .seat(&id, &sam, Some(&t1), SeatBy::Facilitator(&fac))
        .unwrap();
    step(&env, "member_seated");
    env.go(&id, EventState::Running, &fac);
    step(&env, "running");
    env.events.remove(&id, &kim, &fac).unwrap();
    step(&env, "member_removed");
    env.go(&id, EventState::Paused, &fac);
    step(&env, "paused");
    env.go(&id, EventState::Running, &fac);
    step(&env, "resumed");
    env.go(&id, EventState::Revealed, &fac);
    step(&env, "revealed");
    env.events.close(&id, &fac).unwrap();
    step(&env, "closed");

    let log = env.events.log(&id).unwrap();
    let seqs: Vec<i64> = log.iter().map(|r| r.seq).collect();
    let mut sorted = seqs.clone();
    sorted.sort();
    assert_eq!(seqs, sorted, "in sequence order");
    // The removed member's history stays in the log.
    assert!(log
        .iter()
        .any(|r| r.user_id.as_deref() == Some(kim.as_str())));
    // After close, settings are fixed and the roster is kept.
    assert_eq!(env.events.members(&id).unwrap().len(), 1);
    assert_eq!(env.events.teams(&id).unwrap().len(), 1);
    assert!(env
        .events
        .set_settings(
            &id,
            &fixture(),
            settings(&["01-warm-up"], &["03-debrief"]),
            true,
            &fac
        )
        .is_err());

    // The database refuses edits too, from any connection.
    let raw = rusqlite::Connection::open(env._dir.path().join("progress.db")).unwrap();
    assert!(raw.execute("UPDATE em_log SET at = 0", []).is_err());
    assert!(raw.execute("DELETE FROM em_log", []).is_err());
    assert_eq!(env.log_len(&id), len);
}

#[test]
fn errors_carry_their_status() {
    let env = Env::new();
    let fac = env.facilitator();
    assert!(matches!(
        env.events.get("nope").unwrap_err(),
        EventError::NotFound(_)
    ));
    assert_eq!(
        env.events
            .transition("nope", EventState::Lobby, Some(&fixture()), true, &fac)
            .unwrap_err()
            .status(),
        404
    );
}

// --------------------------------------------------------------- fixtures

#[test]
fn case_fixtures_untouched() {
    let before = CASE_DIGEST_BEFORE.get_or_init(case_digest).clone();
    // Exercise everything that reads the case modules, then hash again.
    for name in ["case-0", "case-1"] {
        let m = case(name);
        for sandbox in [false, true] {
            let d = EventSettings::default_for(&m, sandbox);
            let _ = d.validate(&m, sandbox);
            let _ = d.play_scope(&m);
        }
    }
    assert_eq!(case_digest(), before, "the case modules changed");
}

// ------------------------------------------------- Task 1 review rulings

/// Two stores on one `progress.db` (two connections), each adding the same
/// learner to a different live event at the same moment: exactly one wins,
/// every round (M3).
#[test]
fn one_live_event_per_person_survives_a_race() {
    let env = Env::new();
    let fac = env.facilitator();
    let a = env.event(&fac, "A");
    let b = env.event(&fac, "B");
    env.go(&a, EventState::Lobby, &fac);
    env.go(&b, EventState::Lobby, &fac);
    let other = EventStore::open(
        &env._dir.path().join("progress.db"),
        env.accounts.clone(),
        env.clock.clone(),
    )
    .unwrap();
    for round in 0..20 {
        let sam = env.learner(&format!("sam{round}"));
        let barrier = std::sync::Barrier::new(2);
        let (ra, rb) = std::thread::scope(|sc| {
            let ha = sc.spawn(|| {
                barrier.wait();
                env.events.add_members(&a, &[&sam], None, &fac)
            });
            let hb = sc.spawn(|| {
                barrier.wait();
                other.add_members(&b, &[&sam], None, &fac)
            });
            (ha.join().unwrap(), hb.join().unwrap())
        });
        let (winner, loser) = match (&ra, &rb) {
            (Ok(_), Err(e)) => (&a, e),
            (Err(e), Ok(_)) => (&b, e),
            _ => panic!("round {round}: exactly one add wins: {ra:?} {rb:?}"),
        };
        assert_eq!(loser.status(), 409, "round {round}: {loser}");
        let (live, _) = env.events.live_membership(&sam).unwrap().unwrap();
        assert_eq!(&live.id, winner, "round {round}");
    }
}

/// `play_scope` follows `builds_on` one level: a play lesson's direct
/// `builds_on` is in scope, what that lesson builds on is not (M4).
#[test]
fn play_scope_follows_builds_on_one_level() {
    let mut m = fixture();
    let wrap = m.chapters[1]
        .lessons
        .iter_mut()
        .find(|l| l.key == "wrap")
        .unwrap();
    wrap.builds_on = vec!["finale".into()];
    let s = settings(&["02-python"], &["03-debrief"]);
    let keys: Vec<&str> = s.play_scope(&m).iter().map(|l| l.key.as_str()).collect();
    // `finale` builds on `first` and `second`, which stay out.
    assert_eq!(keys, ["finale", "script", "wrap"]);
}

/// A member may pick their own table in `draft` too (M4).
#[test]
fn self_select_members_can_seat_in_draft() {
    let env = Env::new();
    let fac = env.facilitator();
    let sam = env.learner("sam");
    let mut s = settings(&["01-warm-up"], &["03-debrief"]);
    s.team_mode = TeamMode::SelfSelect;
    let id = env.event_with(&fac, "Draft seats", s);
    let t = env.events.add_team(&id, None, &fac).unwrap().id;
    env.events.add_members(&id, &[&sam], None, &fac).unwrap();
    env.events
        .seat(&id, &sam, Some(&t), SeatBy::Member)
        .unwrap();
    let m = env.events.members(&id).unwrap();
    assert_eq!(m[0].team_id.as_deref(), Some(t.as_str()));
}

/// Adding someone already on the roster, with no table or their own, does
/// nothing: no log row, no version bump (M4).
#[test]
fn re_adding_a_member_is_a_no_op() {
    let env = Env::new();
    let fac = env.facilitator();
    let sam = env.learner("sam");
    let id = env.event(&fac, "Twice");
    let t = env.events.add_team(&id, None, &fac).unwrap().id;
    let added = env
        .events
        .add_members(&id, &[&sam, &sam], Some(&t), &fac)
        .unwrap();
    assert_eq!(
        added,
        std::slice::from_ref(&sam),
        "listed twice, added once"
    );
    let before = (env.log_len(&id), env.events.get(&id).unwrap().version);
    for team in [None, Some(t.as_str())] {
        let added = env.events.add_members(&id, &[&sam], team, &fac).unwrap();
        assert!(added.is_empty(), "{team:?}");
    }
    assert_eq!(
        (env.log_len(&id), env.events.get(&id).unwrap().version),
        before
    );
}

/// Re-adding a member with a different table is a clear 409, not a seat
/// request silently dropped (M5).
#[test]
fn re_adding_a_member_at_another_table_is_409() {
    let env = Env::new();
    let fac = env.facilitator();
    let sam = env.learner("sam");
    let kim = env.learner("kim");
    let id = env.event(&fac, "Moves");
    let t1 = env.events.add_team(&id, None, &fac).unwrap().id;
    let t2 = env.events.add_team(&id, None, &fac).unwrap().id;
    env.events
        .add_members(&id, &[&sam], Some(&t1), &fac)
        .unwrap();
    env.events.add_members(&id, &[&kim], None, &fac).unwrap();
    let before = env.log_len(&id);

    let err = env
        .events
        .add_members(&id, &[&sam], Some(&t2), &fac)
        .unwrap_err();
    assert_eq!(err.status(), 409);
    assert!(
        err.to_string()
            .contains("sam is already in this event (at \"Table 1\")"),
        "{err}"
    );
    let err = env
        .events
        .add_members(&id, &[&kim], Some(&t2), &fac)
        .unwrap_err();
    assert_eq!(err.status(), 409);
    assert!(
        err.to_string()
            .contains("kim is already in this event (not seated)"),
        "{err}"
    );
    // A newcomer in the same request isn't added either.
    let lee = env.learner("lee");
    assert!(env
        .events
        .add_members(&id, &[&lee, &sam], Some(&t2), &fac)
        .is_err());
    assert_eq!(env.events.members(&id).unwrap().len(), 2);
    assert_eq!(env.log_len(&id), before, "nothing changed");
    let m = env.events.members(&id).unwrap();
    assert_eq!(
        m[0].team_id.as_deref(),
        Some(t1.as_str()),
        "still at Table 1"
    );
}

/// A settings row written by a newer binary, with keys this one doesn't
/// know, still reads and lists; request bodies stay strict (M7).
#[test]
fn stored_settings_with_unknown_keys_still_read() {
    let env = Env::new();
    let fac = env.facilitator();
    let id = env.event(&fac, "Newer");
    let raw = rusqlite::Connection::open(env._dir.path().join("progress.db")).unwrap();
    let mut v = serde_json::to_value(env.events.get(&id).unwrap().settings).unwrap();
    v["show_timer"] = serde_json::json!(true);
    v["points"]["streak"] = serde_json::json!(25);
    v["points"]["clue"] = serde_json::json!(120);
    raw.execute(
        "UPDATE em_events SET settings_json = ?2 WHERE id = ?1",
        rusqlite::params![id, v.to_string()],
    )
    .unwrap();

    let ev = env.events.get(&id).expect("reads");
    assert_eq!(ev.settings.points.clue, 120, "known keys kept");
    assert_eq!(ev.settings.play_chapters, ["01-warm-up"]);
    assert_eq!(env.events.list().expect("lists").len(), 1);
    assert!(
        serde_json::from_value::<EventSettings>(v).is_err(),
        "a request body with those keys is still refused"
    );
}

/// A change made by this binary keeps the stored keys it doesn't know
/// (Task 2 review M1), and a change that changes nothing writes nothing
/// (M4).
#[test]
fn update_keeps_unknown_stored_keys_and_skips_no_ops() {
    let env = Env::new();
    let fac = env.facilitator();
    let id = env.event(&fac, "Newer");
    let raw = rusqlite::Connection::open(env._dir.path().join("progress.db")).unwrap();
    let mut v = serde_json::to_value(env.events.get(&id).unwrap().settings).unwrap();
    v["show_timer"] = serde_json::json!(true);
    v["points"]["streak"] = serde_json::json!(25);
    raw.execute(
        "UPDATE em_events SET settings_json = ?2 WHERE id = ?1",
        rusqlite::params![id, v.to_string()],
    )
    .unwrap();
    let m = fixture();
    let before = (env.log_len(&id), env.events.get(&id).unwrap().version);
    let empty = serde_json::json!({});
    let (_, changed) = env
        .events
        .update(&id, Some(&m), Some("Newer"), Some(&empty), true, &fac)
        .unwrap();
    assert!(!changed);
    assert_eq!(
        (env.log_len(&id), env.events.get(&id).unwrap().version),
        before,
        "a no-op writes nothing"
    );

    let patch = serde_json::json!({"hint_unlock_after": 4, "points": {"clue": 90}});
    let (ev, changed) = env
        .events
        .update(&id, Some(&m), None, Some(&patch), true, &fac)
        .unwrap();
    assert!(changed);
    assert_eq!(ev.settings.hint_unlock_after, 4);
    let stored: String = raw
        .query_row(
            "SELECT settings_json FROM em_events WHERE id = ?1",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    let stored: serde_json::Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(stored["show_timer"], true, "{stored}");
    assert_eq!(stored["points"]["streak"], 25, "{stored}");
    assert_eq!(stored["points"]["clue"], 90);
    assert_eq!(stored["hint_unlock_after"], 4);
}

/// One unreadable row: listed as such, the rest list normally, and only
/// that event is refused, with a 409 saying why (Task 2 review I1).
#[test]
fn an_unreadable_row_is_listed_not_fatal() {
    let env = Env::new();
    let fac = env.facilitator();
    let good = env.event(&fac, "Good");
    let bad = env.event(&fac, "Bad");
    let raw = rusqlite::Connection::open(env._dir.path().join("progress.db")).unwrap();
    // A newer team mode, and a number stored wider than this binary reads.
    raw.execute(
        "UPDATE em_events SET settings_json = '{\"team_mode\":\"random\"}', \
         version = 1.5 WHERE id = ?1",
        [&bad],
    )
    .unwrap();
    let rows = env.events.summaries().expect("the list still reads");
    assert_eq!(rows.len(), 2);
    let unreadable: Vec<_> = rows.iter().filter_map(|r| r.as_ref().err()).collect();
    assert_eq!(unreadable.len(), 1);
    assert_eq!(unreadable[0].id, bad);
    assert_eq!(unreadable[0].title.as_deref(), Some("Bad"));
    assert!(unreadable[0]
        .reason
        .contains(trainer::eventmode::UNREADABLE_REASON));
    assert!(rows
        .iter()
        .any(|r| r.as_ref().is_ok_and(|s| s.event.id == good)));

    let err = env.events.get(&bad).unwrap_err();
    assert_eq!(err.status(), 409, "{err}");
    assert!(matches!(err, EventError::Unreadable(_)));
    let err = env
        .events
        .transition(&bad, EventState::Lobby, Some(&fixture()), true, &fac)
        .unwrap_err();
    assert_eq!(err.status(), 409);
    assert!(env.events.get(&good).is_ok());
}

// ------------------------------------------------------ auto-close (M2)

const DAY: u64 = AUTO_CLOSE_SECS as u64;

/// The last log row of `id`.
fn last_row(env: &Env, id: &str) -> trainer::eventmode::LogRow {
    env.events.log(id).unwrap().pop().unwrap()
}

/// Final review M2: a lobby left for a day closes itself (an abort), on
/// the next read, by the store's clock; its member is free again.
#[test]
fn a_forgotten_lobby_closes_after_a_day() {
    let lines = Arc::new(Mutex::new(Vec::new()));
    let env = Env::with_audit(Some(lines.clone()));
    let fac = env.facilitator();
    let sam = env.learner("sam");
    let id = env.event(&fac, "Forgotten");
    env.events.add_members(&id, &[&sam], None, &fac).unwrap();
    env.advance(3600); // a draft never closes itself
    env.go(&id, EventState::Lobby, &fac);
    let opened = START as i64 + 3600;

    env.advance(DAY - 1);
    assert_eq!(env.events.get(&id).unwrap().state, EventState::Lobby);
    assert!(env.events.live_membership(&sam).unwrap().is_some());
    assert!(lines.lock().unwrap().is_empty());

    env.advance(1);
    assert!(
        env.events.live_membership(&sam).unwrap().is_none(),
        "free again"
    );
    let ev = env.events.get(&id).unwrap();
    assert_eq!(ev.state, EventState::Closed);
    let row = last_row(&env, &id);
    assert_eq!(row.kind, LogKind::Transition);
    assert_eq!(row.actor_user_id, AUTO_CLOSE_ACTOR);
    assert_eq!(row.at, opened + AUTO_CLOSE_SECS);
    assert_eq!(
        row.data,
        serde_json::json!({"from": "lobby", "to": "closed", "auto": true, "changed_at": opened})
    );
    assert_eq!(
        *lines.lock().unwrap(),
        [format!(
            "event: action auto_close event {id} from lobby last changed {opened} (no change for 24 h)"
        )]
    );
    // Closed once: later reads write nothing more.
    let n = env.log_len(&id);
    env.advance(DAY);
    env.events.get(&id).unwrap();
    assert_eq!(env.log_len(&id), n);

    // They can join and play another event.
    let next = env.event(&fac, "Next night");
    env.events.add_members(&next, &[&sam], None, &fac).unwrap();
    env.go(&next, EventState::Lobby, &fac);
}

/// The day counts from the event's last change of any kind: each
/// transition (open, Start, Pause, Resume) gives a fresh day; a draft
/// never closes.
#[test]
fn the_day_counts_from_the_last_change() {
    let env = Env::new();
    let fac = env.facilitator();
    let id = env.event(&fac, "Long night");
    let draft = env.event(&fac, "Still a draft");
    env.go(&id, EventState::Lobby, &fac);
    env.advance(DAY - 10);
    env.go(&id, EventState::Running, &fac);
    env.advance(DAY - 10);
    env.go(&id, EventState::Paused, &fac);
    env.advance(DAY - 10);
    env.go(&id, EventState::Running, &fac); // resumed
    env.advance(DAY - 1);
    assert_eq!(env.events.get(&id).unwrap().state, EventState::Running);
    env.advance(1);
    assert_eq!(env.events.get(&id).unwrap().state, EventState::Closed);
    assert_eq!(last_row(&env, &id).data["from"], "running");
    assert_eq!(env.events.get(&draft).unwrap().state, EventState::Draft);
}

/// Re-review ruling: an event paused overnight is still there to resume
/// the next morning, and plays on with a fresh day.
#[test]
fn a_paused_event_resumes_the_next_morning() {
    let env = Env::new();
    let fac = env.facilitator();
    let id = env.event(&fac, "Overnight");
    env.go(&id, EventState::Lobby, &fac);
    env.go(&id, EventState::Running, &fac);
    env.advance(3 * 3600);
    env.go(&id, EventState::Paused, &fac);
    env.advance(DAY + 12 * 3600); // a day and a half paused
    assert_eq!(env.events.get(&id).unwrap().state, EventState::Paused);
    env.go(&id, EventState::Running, &fac);
    env.advance(DAY - 1);
    assert_eq!(env.events.get(&id).unwrap().state, EventState::Running);
}

/// A paused event waits a week from its pause, then closes itself (an
/// abort, before the reveal).
#[test]
fn a_paused_event_closes_after_a_week() {
    let lines = Arc::new(Mutex::new(Vec::new()));
    let env = Env::with_audit(Some(lines.clone()));
    let fac = env.facilitator();
    let id = env.event(&fac, "Left paused");
    env.go(&id, EventState::Lobby, &fac);
    env.go(&id, EventState::Running, &fac);
    env.advance(600);
    env.go(&id, EventState::Paused, &fac);
    let paused = START as i64 + 600;
    env.advance(PAUSED_AUTO_CLOSE_SECS as u64 - 1);
    assert_eq!(env.events.get(&id).unwrap().state, EventState::Paused);
    assert!(lines.lock().unwrap().is_empty());
    env.advance(DAY + 1); // 8 days paused
    assert_eq!(env.events.get(&id).unwrap().state, EventState::Closed);
    let row = last_row(&env, &id);
    assert_eq!(row.actor_user_id, AUTO_CLOSE_ACTOR);
    assert_eq!(
        row.data,
        serde_json::json!({"from": "paused", "to": "closed", "auto": true, "changed_at": paused})
    );
    assert_eq!(
        *lines.lock().unwrap(),
        [format!(
            "event: action auto_close event {id} from paused last changed {paused} (no change for 168 h)"
        )]
    );
}

/// A running event left idle for 25 hours, with no transition since its
/// Start, has closed itself.
#[test]
fn a_running_event_idle_for_25_hours_closes() {
    let env = Env::new();
    let fac = env.facilitator();
    let id = env.event(&fac, "Idle");
    env.go(&id, EventState::Lobby, &fac);
    env.go(&id, EventState::Running, &fac);
    env.advance(25 * 3600);
    assert_eq!(env.events.get(&id).unwrap().state, EventState::Closed);
    assert_eq!(last_row(&env, &id).data["from"], "running");
}

/// A revealed event closes the same way: an ordinary close after the
/// reveal (its final board is kept on the first read that scores it).
/// Writes find it closed too.
#[test]
fn a_forgotten_reveal_closes_after_a_day() {
    let env = Env::new();
    let fac = env.facilitator();
    let id = env.event(&fac, "Revealed");
    let team = env.events.add_team(&id, None, &fac).unwrap();
    env.go(&id, EventState::Lobby, &fac);
    env.go(&id, EventState::Running, &fac);
    env.go(&id, EventState::Revealed, &fac);
    env.advance(DAY);
    let err = env
        .events
        .award(&id, &team.id, 10, "Late", &fac)
        .unwrap_err();
    assert_eq!(err.status(), 409, "{err}");
    assert_eq!(env.events.get(&id).unwrap().state, EventState::Closed);
    assert_eq!(last_row(&env, &id).data["from"], "revealed");
    let (_, _, closed) = scoring_window(&env.events.log(&id).unwrap());
    assert_eq!(closed, Some(START as i64 + AUTO_CLOSE_SECS));
}
