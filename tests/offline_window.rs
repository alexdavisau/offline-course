//! Phase 17, Task 2: the phone window of a course (PWA design section 3.3).

use std::collections::HashSet;
use std::path::Path;
use trainer::module::{load_module, Module};
use trainer::offline::phone_window;
use trainer::progress::{Event, EventKind, ProgressStore};

fn load(dir: &str) -> Module {
    load_module(Path::new(dir)).unwrap_or_else(|d| panic!("{d:?}"))
}

/// The `window` fixture cut down to `keys`, in that order. Lessons:
/// o1 o2 o3 (offline), n1 (online), c1 (computer, no sandbox).
fn linear(keys: &[&str]) -> Module {
    let mut m = load("tests/fixtures_offline/window");
    let all = m.chapters[0].lessons.clone();
    m.chapters[0].lessons = keys
        .iter()
        .map(|k| all.iter().find(|l| l.key == *k).unwrap().clone())
        .collect();
    m
}

fn set(keys: &[&str]) -> HashSet<String> {
    keys.iter().map(|k| k.to_string()).collect()
}

fn v(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|k| k.to_string()).collect()
}

#[test]
fn linear_stops_at_first_computer_lesson() {
    let m = linear(&["o1", "o2", "c1", "o3"]);
    let w = phone_window(&m, &set(&[]), false);
    assert_eq!(w.online_open, v(&["o1", "o2"]));
    assert_eq!(w.blocked_online.as_deref(), Some("c1"));
    assert_eq!(w.offline_open, v(&["o1", "o2"]));
    assert_eq!(w.blocked_offline.as_deref(), Some("c1"));
    assert!(!w.start_on_computer);
}

#[test]
fn offline_also_stops_at_online_lesson() {
    let m = linear(&["o1", "n1", "o2"]);
    let w = phone_window(&m, &set(&[]), false);
    assert_eq!(w.offline_open, v(&["o1"]));
    assert_eq!(w.blocked_offline.as_deref(), Some("n1"));
    assert_eq!(w.online_open, v(&["o1", "n1", "o2"]));
    assert_eq!(w.blocked_online, None);
}

#[test]
fn passing_the_blocker_opens_next_batch() {
    let m = linear(&["o1", "c1", "o2", "n1"]);
    let w = phone_window(&m, &set(&["c1"]), false);
    assert_eq!(w.online_open, v(&["o1", "c1", "o2", "n1"]));
    assert_eq!(w.blocked_online, None);
}

#[test]
fn done_lessons_stay_open_for_review() {
    let m = linear(&["o1", "c1", "o2"]);
    let w = phone_window(&m, &set(&["o2"]), false);
    assert_eq!(w.online_open, v(&["o1", "o2"]));
    assert_eq!(w.blocked_online.as_deref(), Some("c1"));
}

#[test]
fn first_lesson_computer_means_start_on_computer() {
    let m = linear(&["c1", "o1"]);
    let w = phone_window(&m, &set(&[]), false);
    assert!(w.start_on_computer);
    assert!(w.online_open.is_empty());
    assert_eq!(w.blocked_online.as_deref(), Some("c1"));
}

#[test]
fn routes_are_separate_paths() {
    let m = load("tests/fixtures_offline/routes");
    let w = phone_window(&m, &set(&[]), false);
    // The SQL chapter blocks only itself; the no-SQL chapter is open.
    assert_eq!(w.online_open, v(&["s1", "n1", "n2"]));
    assert_eq!(w.blocked_online.as_deref(), Some("s2"));
    assert!(!w.start_on_computer);
    // One route fully passed opens the closing chapter.
    let w = phone_window(&m, &set(&["n1", "n2"]), false);
    assert_eq!(w.online_open, v(&["s1", "n1", "n2", "z1"]));
    let w = phone_window(&m, &set(&["s1", "s2", "s3"]), false);
    assert_eq!(w.online_open, v(&["s1", "s2", "s3", "n1", "n2", "z1"]));
    assert_eq!(w.blocked_online, None);
    // A half-passed route does not.
    let w = phone_window(&m, &set(&["n1"]), false);
    assert!(!w.online_open.contains(&"z1".to_string()));
}

fn passed(lesson_id: &str, revision: u32) -> Event {
    Event {
        event_id: format!("e-{lesson_id}-{revision}"),
        learner_id: "alex".into(),
        device_id: "dev".into(),
        module_id: "window".into(),
        module_version: "0.1.0".into(),
        lesson_id: lesson_id.into(),
        kind: EventKind::Passed,
        detail: serde_json::json!({ "revision": revision }),
        at: 1_788_000_000,
    }
}

#[test]
fn stale_pass_still_unlocks() {
    let mut m = linear(&["c1", "o1"]);
    m.chapters[0].lessons[0].revision = 2;
    let dir = tempfile::tempdir().unwrap();
    let store = ProgressStore::open(&dir.path().join("progress.db")).unwrap();
    let id = m.lesson_id(&m.chapters[0].lessons[0]);
    store.append(&passed(&id, 1)).unwrap();
    // Not done at the current revision...
    assert!(store.done_lessons("alex", &m).unwrap().is_empty());
    // ...but it unlocks the window.
    let got = store.passed_any_revision("alex", &m).unwrap();
    assert_eq!(got, set(&["c1"]));
    let w = phone_window(&m, &got, false);
    assert_eq!(w.online_open, v(&["c1", "o1"]));
}
