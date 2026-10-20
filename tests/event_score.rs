//! Event scoring (Plan 2d Task 5): the rules table, solve order, the
//! scoring window, the scoring source and the tie-breaks, on the pure
//! scorer. The modules are read in place, never changed.

use std::collections::HashMap;

use serde_json::{json, Value};
use trainer::eventmode::score::{award_data, score, void_data, ItemKind, Leaderboard, Row};
use trainer::eventmode::{BonusMode, EventSettings, LogKind, LogRow, Points, Team};
use trainer::module::{load_module, Module};
use trainer::progress::{Event, EventKind};

const SERVER: &str = "server-device";
const RUNNING: i64 = 1_000;
const REVEALED: i64 = 2_000;
const CLOSED: i64 = 3_000;

fn module(path: &str) -> Module {
    load_module(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// The event fixture: play `01-warm-up` (clues `first`, `second`, the
/// accusation `finale`), gated `03-debrief` (`review`).
fn fixture() -> (Module, EventSettings) {
    let m = module("tests/fixtures_events/events");
    let s = EventSettings::default_for(&m, false);
    assert_eq!(s.accusation_lesson(&m).unwrap().key, "finale");
    (m, s)
}

fn teams(n: usize) -> Vec<Team> {
    (1..=n)
        .map(|i| Team {
            id: format!("t{i}"),
            event_id: "ev".into(),
            name: format!("Table {i}"),
            position: i as i64,
            learner_id: Team::learner_id_for(&format!("t{i}")),
            created_at: 0,
        })
        .collect()
}

fn transition(seq: i64, at: i64, from: &str, to: &str) -> LogRow {
    log_row(
        seq,
        at,
        LogKind::Transition,
        None,
        json!({"from": from, "to": to}),
    )
}

fn log_row(seq: i64, at: i64, kind: LogKind, team: Option<&str>, data: Value) -> LogRow {
    LogRow {
        seq,
        event_id: "ev".into(),
        at,
        actor_user_id: "fay".into(),
        kind,
        team_id: team.map(str::to_string),
        user_id: None,
        data,
    }
}

/// Lobby, running at [`RUNNING`], revealed at [`REVEALED`], closed at
/// [`CLOSED`].
fn full_log() -> Vec<LogRow> {
    vec![
        transition(1, 0, "draft", "lobby"),
        transition(2, RUNNING, "lobby", "running"),
        transition(3, REVEALED, "running", "revealed"),
        transition(4, CLOSED, "revealed", "closed"),
    ]
}

/// Builds each table's events, with a progress `seq` per event.
struct Script<'a> {
    m: &'a Module,
    seq: i64,
    events: HashMap<String, Vec<(i64, Event)>>,
}

impl<'a> Script<'a> {
    fn new(m: &'a Module) -> Self {
        Script {
            m,
            seq: 0,
            events: HashMap::new(),
        }
    }

    fn push(&mut self, team: &str, e: Event) -> &mut Event {
        self.seq += 1;
        let list = self.events.entry(team.to_string()).or_default();
        list.push((self.seq, e));
        &mut list.last_mut().unwrap().1
    }

    fn event(&self, team: &str, key: &str, at: i64, kind: EventKind, detail: Value) -> Event {
        let l = self.m.lesson(key).unwrap();
        Event {
            event_id: format!("e{}", self.seq + 1),
            learner_id: Team::learner_id_for(team),
            device_id: SERVER.into(),
            module_id: self.m.id.clone(),
            module_version: self.m.version.clone(),
            lesson_id: self.m.lesson_id(l),
            kind,
            detail,
            at,
        }
    }

    /// A passing attempt (and its `passed` row, which the scorer ignores).
    fn pass(&mut self, team: &str, key: &str, at: i64) -> &mut Event {
        let passed = self.event(team, key, at, EventKind::Passed, json!({"revision": 1}));
        let attempt = self.event(
            team,
            key,
            at,
            EventKind::Attempt,
            json!({"passed": true, "right": 1, "of": 1, "optional_met": 0, "blank": false}),
        );
        self.push(team, passed);
        self.push(team, attempt)
    }

    fn accuse(&mut self, team: &str, at: i64, optional_met: u64) {
        let e = self.pass(team, "finale", at);
        e.detail["optional_met"] = json!(optional_met);
    }

    fn wrong(&mut self, team: &str, key: &str, at: i64) {
        let e = self.event(
            team,
            key,
            at,
            EventKind::Attempt,
            json!({"passed": false, "right": 0, "of": 1, "optional_met": 0, "blank": false}),
        );
        self.push(team, e);
    }

    fn hint(&mut self, team: &str, key: &str, at: i64) {
        let e = self.event(team, key, at, EventKind::Hinted, json!({}));
        self.push(team, e);
    }
}

fn run(s: &EventSettings, m: &Module, n: usize, script: &Script, log: &[LogRow]) -> Leaderboard {
    score(s, m, &teams(n), &script.events, log, SERVER)
}

fn row<'a>(b: &'a Leaderboard, team: &str) -> &'a Row {
    b.rows.iter().find(|r| r.team_id == team).unwrap()
}

fn total(b: &Leaderboard, team: &str) -> i64 {
    row(b, team).total
}

/// The points of `team`'s breakdown items of `kind`.
fn items(b: &Leaderboard, team: &str, kind: ItemKind) -> Vec<i64> {
    row(b, team)
        .breakdown
        .iter()
        .filter(|i| i.item == kind)
        .map(|i| i.points)
        .collect()
}

// ------------------------------------------------- the rules table, by row

#[test]
fn rule_clue_passed_scores_once_per_team() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.pass("t1", "first", RUNNING + 10);
    sc.pass("t1", "first", RUNNING + 20);
    sc.pass("t1", "first", RUNNING + 30);
    let b = run(&s, &m, 1, &sc, &full_log());
    assert_eq!(items(&b, "t1", ItemKind::Clue), vec![100]);
    assert_eq!(items(&b, "t1", ItemKind::ClueBonus), vec![50]);
    assert_eq!(total(&b, "t1"), 150);
}

#[test]
fn rule_clue_solve_order_bonus() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    for (i, t) in ["t3", "t1", "t2"].iter().enumerate() {
        sc.pass(t, "first", RUNNING + 10 * (i as i64 + 1));
    }
    let b = run(&s, &m, 3, &sc, &full_log());
    assert_eq!(total(&b, "t3"), 150);
    assert_eq!(total(&b, "t1"), 130);
    assert_eq!(total(&b, "t2"), 120);
    let place = |t: &str| row(&b, t).solves[0].place;
    assert_eq!(
        (place("t3"), place("t1"), place("t2")),
        (Some(1), Some(2), Some(3))
    );
}

#[test]
fn rule_accusation_passed_scores_once_per_team() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.accuse("t1", RUNNING + 10, 0);
    sc.accuse("t1", RUNNING + 20, 0);
    let b = run(&s, &m, 1, &sc, &full_log());
    assert_eq!(items(&b, "t1", ItemKind::Accusation), vec![300]);
    assert_eq!(items(&b, "t1", ItemKind::AccusationBonus), vec![300]);
    assert_eq!(total(&b, "t1"), 600);
    assert_eq!(row(&b, "t1").accusation_at, Some(RUNNING + 10));
}

#[test]
fn rule_accusation_solve_order_bonus() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    for (i, t) in ["t2", "t4", "t1", "t3"].iter().enumerate() {
        sc.accuse(t, RUNNING + 10 * (i as i64 + 1), 0);
    }
    let b = run(&s, &m, 4, &sc, &full_log());
    assert_eq!(
        ["t2", "t4", "t1", "t3"].map(|t| total(&b, t)),
        [600, 500, 400, 300]
    );
}

#[test]
fn rule_optional_goals_met_in_the_passing_accusation() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.accuse("t1", RUNNING + 10, 1);
    // A later pass with more goals met changes nothing.
    sc.accuse("t1", RUNNING + 20, 3);
    sc.accuse("t2", RUNNING + 30, 2);
    let b = run(&s, &m, 2, &sc, &full_log());
    assert_eq!(items(&b, "t1", ItemKind::OptionalGoal), vec![50]);
    assert_eq!(total(&b, "t1"), 300 + 300 + 50);
    assert_eq!(items(&b, "t2", ItemKind::OptionalGoal), vec![100]);
    assert_eq!(total(&b, "t2"), 300 + 200 + 100);
}

#[test]
fn rule_debrief_scores_after_reveal_without_bonus() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.pass("t1", "review", REVEALED + 10);
    sc.pass("t2", "review", REVEALED + 20);
    let b = run(&s, &m, 2, &sc, &full_log());
    for t in ["t1", "t2"] {
        assert_eq!(items(&b, t, ItemKind::Debrief), vec![150]);
        assert_eq!(total(&b, t), 150);
        assert_eq!(row(&b, t).solves[0].place, None, "the race is over");
    }
}

#[test]
fn rule_facilitator_award() {
    let (m, s) = fixture();
    let sc = Script::new(&m);
    let mut log = full_log();
    log.push(log_row(
        5,
        RUNNING + 5,
        LogKind::Award,
        Some("t1"),
        award_data(75, "Best explanation"),
    ));
    log.push(log_row(
        6,
        RUNNING + 6,
        LogKind::Award,
        Some("t2"),
        award_data(-20, "Noise"),
    ));
    let b = run(&s, &m, 2, &sc, &log);
    assert_eq!(total(&b, "t1"), 75);
    assert_eq!(total(&b, "t2"), -20);
    let award = row(&b, "t1")
        .breakdown
        .iter()
        .find(|i| i.item == ItemKind::Award)
        .unwrap();
    assert_eq!(award.label.as_deref(), Some("Best explanation"));
    assert_eq!(award.award, Some(5));
}

#[test]
fn rule_wrong_answer_and_hint_cost_nothing() {
    wrong_answers_and_hints_cost_nothing();
}

// ------------------------------------------------------------ named cases

#[test]
fn clue_bonus_per_clue_by_solve_order() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.pass("t1", "first", RUNNING + 10);
    sc.pass("t2", "first", RUNNING + 20);
    sc.pass("t2", "second", RUNNING + 30);
    sc.pass("t1", "second", RUNNING + 40);
    let b = run(&s, &m, 2, &sc, &full_log());
    assert_eq!(items(&b, "t1", ItemKind::ClueBonus), vec![50, 30]);
    assert_eq!(items(&b, "t2", ItemKind::ClueBonus), vec![30, 50]);
    assert_eq!(total(&b, "t1"), 280);
    assert_eq!(total(&b, "t2"), 280);
}

#[test]
fn accusation_bonus_is_largest_by_default() {
    let p = Points::default();
    for i in 0..3 {
        assert!(p.accusation_bonus[i] > p.clue_bonus[i]);
        assert!(p.accusation_bonus[i] > p.optional_goal);
    }
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.pass("t1", "first", RUNNING + 1);
    sc.accuse("t2", RUNNING + 2, 0);
    let b = run(&s, &m, 2, &sc, &full_log());
    let biggest = |t: &str| {
        row(&b, t)
            .breakdown
            .iter()
            .filter(|i| matches!(i.item, ItemKind::ClueBonus | ItemKind::AccusationBonus))
            .map(|i| i.points)
            .max()
            .unwrap()
    };
    assert!(biggest("t2") > biggest("t1"));
}

#[test]
fn wrong_answers_and_hints_cost_nothing() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    for i in 0..5 {
        sc.wrong("t1", "first", RUNNING + 1 + i);
    }
    sc.hint("t1", "first", RUNNING + 6);
    sc.hint("t1", "finale", RUNNING + 7);
    sc.pass("t1", "first", RUNNING + 10);
    sc.accuse("t1", RUNNING + 20, 0);
    let mut clean = Script::new(&m);
    clean.pass("t1", "first", RUNNING + 10);
    clean.accuse("t1", RUNNING + 20, 0);
    let messy = run(&s, &m, 1, &sc, &full_log());
    let tidy = run(&s, &m, 1, &clean, &full_log());
    assert_eq!(total(&messy, "t1"), total(&tidy, "t1"));
    assert_eq!(row(&messy, "t1").breakdown, row(&tidy, "t1").breakdown);
    assert_eq!(row(&messy, "t1").wrong_answers, 5);
    assert_eq!(row(&tidy, "t1").wrong_answers, 0);
}

#[test]
fn wrong_answers_count_like_the_hint_rule() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.wrong("t1", "first", RUNNING + 1);
    sc.wrong("t1", "first", RUNNING - 1); // before the start
    let e = sc.event(
        "t1",
        "first",
        RUNNING + 2,
        EventKind::Attempt,
        json!({"passed": false, "blank": true}),
    );
    sc.push("t1", e);
    let e = sc.event(
        "t1",
        "first",
        RUNNING + 3,
        EventKind::Attempt,
        json!({"passed": false, "blank": false, "fault": true}),
    );
    sc.push("t1", e);
    sc.wrong("t1", "review", REVEALED + 1);
    let b = run(&s, &m, 1, &sc, &full_log());
    assert_eq!(row(&b, "t1").wrong_answers, 2);
}

#[test]
fn solve_order_ties_broken_by_seq() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    // The same second; t2's row has the lower seq.
    sc.pass("t2", "first", RUNNING + 10);
    sc.pass("t1", "first", RUNNING + 10);
    let b = run(&s, &m, 2, &sc, &full_log());
    assert_eq!(total(&b, "t2"), 150);
    assert_eq!(total(&b, "t1"), 130);
    assert_eq!(b.rows[0].team_id, "t2");
}

#[test]
fn fourth_and_later_get_base_only() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    for i in 1..=6 {
        sc.pass(&format!("t{i}"), "second", RUNNING + i);
    }
    let b = run(&s, &m, 6, &sc, &full_log());
    for (t, want) in [("t4", 100), ("t5", 100), ("t6", 100)] {
        assert_eq!(total(&b, t), want);
        assert!(items(&b, t, ItemKind::ClueBonus).is_empty());
    }
    assert_eq!(row(&b, "t5").solves[0].place, Some(5));
}

#[test]
fn only_server_recorded_events_score() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.pass("t1", "first", RUNNING + 10).device_id = "laptop".into();
    sc.accuse("t1", RUNNING + 11, 1);
    sc.events
        .get_mut("t1")
        .unwrap()
        .last_mut()
        .unwrap()
        .1
        .device_id = "laptop".into();
    sc.pass("t2", "first", RUNNING + 20);
    let b = run(&s, &m, 2, &sc, &full_log());
    assert_eq!(total(&b, "t1"), 0);
    assert!(row(&b, "t1").solves.is_empty());
    assert_eq!(total(&b, "t2"), 150, "the laptop's pass took no place");
}

#[test]
fn only_this_modules_events_score() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.pass("t1", "first", RUNNING + 10).module_version = "0.0.9".into();
    sc.pass("t1", "second", RUNNING + 11).module_id = "other".into();
    // Filed under another table's key: not this table's.
    sc.pass("t1", "finale", RUNNING + 12).learner_id = "team:t2".into();
    let b = run(&s, &m, 2, &sc, &full_log());
    assert_eq!(total(&b, "t1"), 0);
    assert_eq!(total(&b, "t2"), 0);
}

#[test]
fn events_outside_window_ignored() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.pass("t1", "first", RUNNING - 1); // before running
    sc.pass("t1", "second", REVEALED); // a play lesson at the reveal
    sc.accuse("t1", REVEALED + 5, 1); // after the reveal
    sc.pass("t1", "review", REVEALED - 1); // gated, before the reveal
    sc.pass("t2", "review", CLOSED); // gated, at the close
    sc.pass("t3", "first", RUNNING); // the first second counts
    sc.pass("t3", "review", CLOSED - 1);
    let b = run(&s, &m, 3, &sc, &full_log());
    assert_eq!(total(&b, "t1"), 0);
    assert_eq!(total(&b, "t2"), 0);
    assert_eq!(total(&b, "t3"), 150 + 150);

    // Before the event runs at all, nothing counts.
    let lobby = vec![transition(1, 0, "draft", "lobby")];
    let b = run(&s, &m, 3, &sc, &lobby);
    assert!(b.rows.iter().all(|r| r.total == 0));
}

#[test]
fn a_pause_does_not_close_the_window() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.pass("t1", "first", RUNNING + 500);
    let log = vec![
        transition(1, 0, "draft", "lobby"),
        transition(2, RUNNING, "lobby", "running"),
        transition(3, RUNNING + 100, "running", "paused"),
        transition(4, RUNNING + 400, "paused", "running"),
    ];
    let b = run(&s, &m, 1, &sc, &log);
    assert_eq!(total(&b, "t1"), 150);
}

#[test]
fn every_number_is_a_setting() {
    let (m, mut s) = fixture();
    s.points = Points {
        clue: 1,
        clue_bonus: [2, 3, 4],
        accusation: 5,
        accusation_bonus: [6, 7, 8],
        optional_goal: 9,
        debrief: 10,
    };
    let mut sc = Script::new(&m);
    for (i, t) in ["t1", "t2", "t3"].iter().enumerate() {
        let at = RUNNING + i as i64;
        sc.pass(t, "first", at);
        sc.accuse(t, at + 10, 1);
        sc.pass(t, "review", REVEALED + i as i64);
    }
    let b = run(&s, &m, 3, &sc, &full_log());
    for (t, place) in [("t1", 0), ("t2", 1), ("t3", 2)] {
        assert_eq!(items(&b, t, ItemKind::Clue), vec![1]);
        assert_eq!(items(&b, t, ItemKind::ClueBonus), vec![[2, 3, 4][place]]);
        assert_eq!(items(&b, t, ItemKind::Accusation), vec![5]);
        assert_eq!(
            items(&b, t, ItemKind::AccusationBonus),
            vec![[6, 7, 8][place]]
        );
        assert_eq!(items(&b, t, ItemKind::OptionalGoal), vec![9]);
        assert_eq!(items(&b, t, ItemKind::Debrief), vec![10]);
    }
    assert_eq!(total(&b, "t1"), 1 + 2 + 5 + 6 + 9 + 10);
}

#[test]
fn voided_award_removed() {
    let (m, s) = fixture();
    let sc = Script::new(&m);
    let mut log = full_log();
    log.push(log_row(
        5,
        RUNNING + 5,
        LogKind::Award,
        Some("t1"),
        award_data(100, "Best explanation"),
    ));
    log.push(log_row(
        6,
        RUNNING + 6,
        LogKind::Award,
        Some("t1"),
        award_data(40, "Teamwork"),
    ));
    log.push(log_row(
        7,
        RUNNING + 7,
        LogKind::Void,
        Some("t1"),
        void_data(5),
    ));
    let b = run(&s, &m, 1, &sc, &log);
    assert_eq!(total(&b, "t1"), 40);
    let labels: Vec<_> = row(&b, "t1")
        .breakdown
        .iter()
        .filter_map(|i| i.label.clone())
        .collect();
    assert_eq!(labels, vec!["Teamwork".to_string()]);
}

#[test]
fn an_award_that_does_not_read_is_skipped() {
    let (m, s) = fixture();
    let sc = Script::new(&m);
    let mut log = full_log();
    log.push(log_row(
        5,
        RUNNING,
        LogKind::Award,
        Some("t1"),
        json!({"points": "lots"}),
    ));
    log.push(log_row(
        6,
        RUNNING,
        LogKind::Award,
        Some("t1"),
        award_data(10, "Fine"),
    ));
    let b = run(&s, &m, 1, &sc, &log);
    assert_eq!(total(&b, "t1"), 10);
    assert_eq!(b.skipped, 1);
}

#[test]
fn equal_totals_go_to_the_earlier_accusation_then_last_clue_then_position() {
    let (m, mut s) = fixture();
    // Flat points, so totals tie by design.
    s.points.clue_bonus = [0, 0, 0];
    s.points.accusation_bonus = [0, 0, 0];
    let mut sc = Script::new(&m);
    // t3 and t2 accuse; t3 first. t4 and t1 don't accuse but pass both
    // clues; t4's last clue is earlier. t5 and t6 do nothing.
    sc.pass("t2", "first", RUNNING + 1);
    sc.accuse("t2", RUNNING + 50, 0);
    sc.pass("t3", "first", RUNNING + 2);
    sc.accuse("t3", RUNNING + 40, 0);
    sc.pass("t1", "first", RUNNING + 3);
    sc.pass("t1", "second", RUNNING + 30);
    sc.pass("t4", "first", RUNNING + 4);
    sc.pass("t4", "second", RUNNING + 20);
    // All four total 400: the tie-breaks decide.
    let mut log = full_log();
    log.push(log_row(
        5,
        RUNNING,
        LogKind::Award,
        Some("t1"),
        award_data(200, "x"),
    ));
    log.push(log_row(
        6,
        RUNNING,
        LogKind::Award,
        Some("t4"),
        award_data(200, "x"),
    ));
    let b = run(&s, &m, 6, &sc, &log);
    let order: Vec<&str> = b.rows.iter().map(|r| r.team_id.as_str()).collect();
    assert_eq!(order, ["t3", "t2", "t4", "t1", "t5", "t6"], "{b:#?}");
    let ranks: Vec<usize> = b.rows.iter().map(|r| r.rank).collect();
    assert_eq!(ranks, [1, 2, 3, 4, 5, 6]);
}

#[test]
fn leaderboard_is_deterministic() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    for i in 1..=5i64 {
        let t = format!("t{i}");
        sc.pass(&t, "first", RUNNING + 7 - i);
        sc.pass(&t, "second", RUNNING + 10); // all in the same second
        sc.wrong(&t, "finale", RUNNING + 11);
        if i % 2 == 1 {
            sc.accuse(&t, RUNNING + 20, (i % 3) as u64);
        }
        sc.pass(&t, "review", REVEALED + 1);
    }
    // A pause and resume early on: the play window opens at the first
    // `running` (t5's and t4's first passes come before the resume), which
    // only reading the log in `seq` order finds.
    let mut log = vec![
        transition(1, 0, "draft", "lobby"),
        transition(2, RUNNING, "lobby", "running"),
        transition(3, RUNNING + 3, "running", "paused"),
        transition(4, RUNNING + 4, "paused", "running"),
        transition(7, REVEALED, "running", "revealed"),
        transition(8, CLOSED, "revealed", "closed"),
    ];
    log.push(log_row(
        5,
        RUNNING,
        LogKind::Award,
        Some("t4"),
        award_data(30, "a"),
    ));
    log.push(log_row(6, RUNNING, LogKind::Void, Some("t4"), void_data(5)));
    let want = score(&s, &m, &teams(5), &sc.events, &log, SERVER);
    // Shuffled tables, events and log rows give the same board.
    let mut shuffled_teams = teams(5);
    shuffled_teams.reverse();
    shuffled_teams.swap(0, 2);
    let mut shuffled_events = sc.events.clone();
    for list in shuffled_events.values_mut() {
        list.reverse();
    }
    let mut shuffled_log = log.clone();
    shuffled_log.reverse();
    for _ in 0..5 {
        let got = score(
            &s,
            &m,
            &shuffled_teams,
            &shuffled_events,
            &shuffled_log,
            SERVER,
        );
        assert_eq!(got, want);
    }
    assert_eq!(
        serde_json::to_string(&want).unwrap(),
        serde_json::to_string(&score(&s, &m, &teams(5), &sc.events, &log, SERVER)).unwrap()
    );
}

#[test]
fn rows_show_counts_and_points_only() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    let e = sc.event(
        "t1",
        "finale",
        RUNNING + 1,
        EventKind::Attempt,
        json!({"passed": false, "right": 0, "of": 1, "blank": false,
               "failures": [{"goal": "the name"}]}),
    );
    sc.push("t1", e);
    let b = run(&s, &m, 1, &sc, &full_log());
    let text = serde_json::to_string(&b).unwrap();
    assert!(!text.contains("failures"), "{text}");
    assert!(!text.contains("the name"), "{text}");
    assert_eq!(row(&b, "t1").wrong_answers, 1);
}

#[test]
fn case_0_scope_scores_every_clue_and_the_stretch_goal() {
    let m = module("modules/case-0");
    let s = EventSettings::default_for(&m, false);
    let accusation = s.accusation_lesson(&m).unwrap().key.clone();
    let clues: Vec<String> = s
        .play_scope(&m)
        .into_iter()
        .filter(|l| l.key != accusation)
        .map(|l| l.key.clone())
        .collect();
    assert!(!clues.is_empty());
    let gated: Vec<String> = s
        .gated_lessons(&m)
        .into_iter()
        .map(|l| l.key.clone())
        .collect();
    let mut sc = Script::new(&m);
    for (i, key) in clues.iter().enumerate() {
        sc.pass("t1", key, RUNNING + i as i64);
    }
    let e = sc.pass("t1", &accusation, RUNNING + 100);
    e.detail["optional_met"] = json!(1);
    for key in &gated {
        sc.pass("t1", key, REVEALED + 1);
    }
    let b = run(&s, &m, 1, &sc, &full_log());
    let want = clues.len() as i64 * 150 + 600 + 50 + gated.len() as i64 * 150;
    assert_eq!(total(&b, "t1"), want, "{b:#?}");
    assert_eq!(row(&b, "t1").solves.len(), clues.len() + 1 + gated.len());
}

#[test]
fn faulted_pass_never_scores() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    sc.pass("t1", "first", RUNNING + 1).detail["fault"] = json!(true);
    sc.accuse("t1", RUNNING + 2, 1);
    sc.events
        .get_mut("t1")
        .unwrap()
        .last_mut()
        .unwrap()
        .1
        .detail["fault"] = json!(true);
    sc.pass("t2", "first", RUNNING + 3);
    let b = run(&s, &m, 2, &sc, &full_log());
    assert_eq!(total(&b, "t1"), 0);
    assert!(row(&b, "t1").solves.is_empty());
    assert_eq!(
        row(&b, "t1").wrong_answers,
        0,
        "a fault isn't a wrong answer"
    );
    assert_eq!(total(&b, "t2"), 150, "the faulted pass took no place");
}

#[test]
fn a_void_cancels_only_its_own_teams_award() {
    let (m, s) = fixture();
    let sc = Script::new(&m);
    let mut log = full_log();
    log.push(log_row(
        5,
        RUNNING,
        LogKind::Award,
        Some("t1"),
        award_data(70, "Kept"),
    ));
    log.push(log_row(6, RUNNING, LogKind::Void, Some("t2"), void_data(5)));
    log.push(log_row(7, RUNNING, LogKind::Void, None, void_data(5)));
    let b = run(&s, &m, 2, &sc, &log);
    assert_eq!(total(&b, "t1"), 70);
    log.push(log_row(8, RUNNING, LogKind::Void, Some("t1"), void_data(5)));
    let b = run(&s, &m, 2, &sc, &log);
    assert_eq!(total(&b, "t1"), 0);
}

#[test]
fn an_abort_before_the_reveal_closes_the_play_window() {
    let (m, s) = fixture();
    let mut sc = Script::new(&m);
    let aborted = RUNNING + 100;
    sc.pass("t1", "first", aborted - 1);
    sc.pass("t1", "second", aborted);
    sc.wrong("t1", "finale", aborted + 1);
    sc.pass("t1", "review", aborted + 2);
    let log = vec![
        transition(1, 0, "draft", "lobby"),
        transition(2, RUNNING, "lobby", "running"),
        transition(3, aborted, "running", "closed"),
    ];
    let b = run(&s, &m, 1, &sc, &log);
    assert_eq!(total(&b, "t1"), 150, "{b:#?}");
    assert_eq!(row(&b, "t1").wrong_answers, 0);
}

// ------------------------------------------- bonus mode (Task 5b, Alex)

/// The fixture's settings with `mode`.
fn with_mode(mode: BonusMode) -> (Module, EventSettings) {
    let (m, mut s) = fixture();
    s.bonus_mode = mode;
    (m, s)
}

/// `team`'s clue or accusation bonus on `key`, if it got one.
fn bonus_on(b: &Leaderboard, team: &str, key: &str) -> Option<i64> {
    row(b, team)
        .breakdown
        .iter()
        .find(|i| {
            matches!(i.item, ItemKind::ClueBonus | ItemKind::AccusationBonus)
                && i.lesson.as_deref() == Some(key)
        })
        .map(|i| i.points)
}

/// The tables in their order of place on `key`.
fn places_on(b: &Leaderboard, key: &str) -> Vec<String> {
    let mut out: Vec<(usize, String)> = b
        .rows
        .iter()
        .filter_map(|r| {
            let s = r.solves.iter().find(|s| s.lesson == key)?;
            Some((s.place?, r.team_id.clone()))
        })
        .collect();
    out.sort();
    out.into_iter().map(|(_, t)| t).collect()
}

#[test]
fn fastest_mode_rewards_split_times() {
    // t1 is first to everything, but slow on `second` (190 s against
    // t2's 150 s); its accusation comes 10 s after.
    for mode in [BonusMode::First, BonusMode::Fastest] {
        let (m, s) = with_mode(mode);
        let mut sc = Script::new(&m);
        sc.pass("t1", "first", RUNNING + 10);
        sc.pass("t2", "first", RUNNING + 100);
        sc.pass("t1", "second", RUNNING + 200);
        sc.pass("t2", "second", RUNNING + 250);
        sc.accuse("t1", RUNNING + 210, 0);
        sc.accuse("t2", RUNNING + 400, 0);
        let b = run(&s, &m, 2, &sc, &full_log());
        assert_eq!(b.bonus_mode, mode);
        // Base points never change with the mode.
        for t in ["t1", "t2"] {
            assert_eq!(items(&b, t, ItemKind::Clue), vec![100, 100], "{mode:?}");
            assert_eq!(items(&b, t, ItemKind::Accusation), vec![300], "{mode:?}");
        }
        assert_eq!(bonus_on(&b, "t1", "first"), Some(50), "{mode:?}");
        assert_eq!(bonus_on(&b, "t1", "finale"), Some(300), "{mode:?}");
        match mode {
            BonusMode::First => {
                assert_eq!(bonus_on(&b, "t1", "second"), Some(50));
                assert_eq!(bonus_on(&b, "t2", "second"), Some(30));
                assert_eq!(places_on(&b, "second"), ["t1", "t2"]);
            }
            BonusMode::Fastest => {
                assert_eq!(bonus_on(&b, "t2", "second"), Some(50));
                assert_eq!(bonus_on(&b, "t1", "second"), Some(30));
                assert_eq!(places_on(&b, "second"), ["t2", "t1"]);
            }
        }
    }
}

#[test]
fn fastest_mode_first_split_from_window_start() {
    let (m, s) = with_mode(BonusMode::Fastest);
    let mut sc = Script::new(&m);
    // `second` is t1's and t3's first solve, so their splits run from
    // the first `running` (80 s and 50 s); t2's from its `first` (70 s),
    // though t2 solves it last.
    sc.pass("t2", "first", RUNNING + 60);
    sc.pass("t3", "second", RUNNING + 50);
    sc.pass("t1", "second", RUNNING + 80);
    sc.pass("t2", "second", RUNNING + 130);
    let b = run(&s, &m, 3, &sc, &full_log());
    assert_eq!(places_on(&b, "second"), ["t3", "t2", "t1"]);
    assert_eq!(bonus_on(&b, "t3", "second"), Some(50));
    assert_eq!(bonus_on(&b, "t2", "second"), Some(30));
    assert_eq!(bonus_on(&b, "t1", "second"), Some(20));

    // The window opens at the first `running`, not the lobby, and a
    // re-entered `running` after a pause doesn't move it.
    let log = vec![
        transition(1, 0, "draft", "lobby"),
        transition(2, RUNNING, "lobby", "running"),
        transition(3, RUNNING + 1, "running", "paused"),
        transition(4, RUNNING + 2, "paused", "running"),
        transition(5, REVEALED, "running", "revealed"),
    ];
    let b = run(&s, &m, 3, &sc, &log);
    assert_eq!(places_on(&b, "second"), ["t3", "t2", "t1"]);
}

#[test]
fn fastest_mode_excludes_paused_time() {
    let (m, s) = with_mode(BonusMode::Fastest);
    let mut sc = Script::new(&m);
    // A 100 s pause falls inside t1's `second` split (140 s, 40 s of it
    // running) and inside t2's first split (130 s, 30 s running).
    sc.pass("t1", "first", RUNNING + 10);
    sc.pass("t2", "first", RUNNING + 130);
    sc.pass("t1", "second", RUNNING + 150);
    sc.pass("t2", "second", RUNNING + 180);
    let log = vec![
        transition(1, 0, "draft", "lobby"),
        transition(2, RUNNING, "lobby", "running"),
        transition(3, RUNNING + 20, "running", "paused"),
        transition(4, RUNNING + 120, "paused", "running"),
        transition(5, REVEALED, "running", "revealed"),
        transition(6, CLOSED, "revealed", "closed"),
    ];
    let b = run(&s, &m, 2, &sc, &log);
    assert_eq!(places_on(&b, "first"), ["t1", "t2"]);
    assert_eq!(places_on(&b, "second"), ["t1", "t2"], "40 s beats 50 s");
    assert_eq!(bonus_on(&b, "t1", "second"), Some(50));

    // The same solves with no pause: t1's 140 s loses to t2's 50 s.
    let b = run(&s, &m, 2, &sc, &full_log());
    assert_eq!(places_on(&b, "second"), ["t2", "t1"]);
}

#[test]
fn fastest_mode_ties_by_seq() {
    let (m, s) = with_mode(BonusMode::Fastest);
    let mut sc = Script::new(&m);
    // Both splits on `second` are 30 s; t2 solved later in time but its
    // row has the lower seq.
    sc.pass("t1", "first", RUNNING + 10);
    sc.pass("t2", "first", RUNNING + 20);
    sc.pass("t2", "second", RUNNING + 50);
    sc.pass("t1", "second", RUNNING + 40);
    let b = run(&s, &m, 2, &sc, &full_log());
    assert_eq!(places_on(&b, "second"), ["t2", "t1"]);
    assert_eq!(bonus_on(&b, "t2", "second"), Some(50));
    assert_eq!(bonus_on(&b, "t1", "second"), Some(30));
}

#[test]
fn fastest_mode_counts_only_counted_solves_as_previous() {
    let (m, s) = with_mode(BonusMode::Fastest);
    // t2's `second` split is 60 s in each case, though it solves it
    // after t1.
    let t2 = |sc: &mut Script| {
        sc.pass("t2", "first", RUNNING + 100);
        sc.pass("t2", "second", RUNNING + 160);
    };
    // t1's `first` passes on a laptop, faulted, and before the window
    // start none of its splits: `second`'s runs from the first
    // `running` (100 s).
    let mut sc = Script::new(&m);
    t2(&mut sc);
    sc.pass("t1", "first", RUNNING + 90).device_id = "laptop".into();
    sc.pass("t1", "first", RUNNING + 95).detail["fault"] = json!(true);
    sc.pass("t1", "first", RUNNING - 5);
    sc.pass("t1", "second", RUNNING + 100);
    let b = run(&s, &m, 2, &sc, &full_log());
    assert_eq!(places_on(&b, "second"), ["t2", "t1"]);

    // A second pass of `first` isn't a solve: t1's `second` split runs
    // from its first pass (90 s), not the later one (10 s).
    let mut sc = Script::new(&m);
    t2(&mut sc);
    sc.pass("t1", "first", RUNNING + 10);
    sc.pass("t1", "first", RUNNING + 90);
    sc.pass("t1", "second", RUNNING + 100);
    let b = run(&s, &m, 2, &sc, &full_log());
    assert_eq!(places_on(&b, "second"), ["t2", "t1"]);
}

#[test]
fn fastest_mode_is_deterministic() {
    let (m, s) = with_mode(BonusMode::Fastest);
    let mut sc = Script::new(&m);
    for i in 1..=4i64 {
        let t = format!("t{i}");
        sc.pass(&t, "first", RUNNING + 5 * i);
        sc.pass(&t, "second", RUNNING + 40 - i);
        sc.accuse(&t, RUNNING + 60, 0);
    }
    let log = vec![
        transition(1, 0, "draft", "lobby"),
        transition(2, RUNNING, "lobby", "running"),
        transition(3, RUNNING + 1, "running", "paused"),
        transition(4, RUNNING + 3, "paused", "running"),
        transition(5, REVEALED, "running", "revealed"),
    ];
    let want = run(&s, &m, 4, &sc, &log);
    let mut shuffled = sc.events.clone();
    for list in shuffled.values_mut() {
        list.reverse();
    }
    let mut shuffled_log = log.clone();
    shuffled_log.reverse();
    let mut shuffled_teams = teams(4);
    shuffled_teams.reverse();
    let got = score(&s, &m, &shuffled_teams, &shuffled, &shuffled_log, SERVER);
    assert_eq!(got, want);
}

#[test]
fn fastest_mode_late_table_splits_from_when_it_was_added() {
    // t2 joins 100 s into the event and solves `first` 10 s later; t1,
    // there from the start, takes 50 s. A late table's first split runs
    // from its own `team_added` row, so t2 is fastest.
    let (m, s) = with_mode(BonusMode::Fastest);
    let mut sc = Script::new(&m);
    sc.pass("t1", "first", RUNNING + 50);
    sc.pass("t2", "first", RUNNING + 110);
    let mut log = full_log();
    log.push(log_row(
        5,
        0,
        LogKind::TeamAdded,
        Some("t1"),
        json!({"name": "Table 1", "position": 1}),
    ));
    log.push(log_row(
        6,
        RUNNING + 100,
        LogKind::TeamAdded,
        Some("t2"),
        json!({"name": "Table 2", "position": 2}),
    ));
    let b = run(&s, &m, 2, &sc, &log);
    assert_eq!(places_on(&b, "first"), ["t2", "t1"]);
    assert_eq!(bonus_on(&b, "t2", "first"), Some(50));
    assert_eq!(bonus_on(&b, "t1", "first"), Some(30));

    // Without a readable row, the table's `created_at` says when.
    let mut late = teams(2);
    late[1].created_at = RUNNING + 100;
    let b = score(&s, &m, &late, &sc.events, &full_log(), SERVER);
    assert_eq!(places_on(&b, "first"), ["t2", "t1"]);

    // Under `first`, solve time alone decides, late or not.
    let (m, s) = with_mode(BonusMode::First);
    let b = run(&s, &m, 2, &sc, &log);
    assert_eq!(places_on(&b, "first"), ["t1", "t2"]);
}
