use serde_json::json;
use std::path::Path;
use trainer::module::{load_module, Module};
use trainer::progress::{device_id, Event, EventKind, ProgressStore};

fn fixture() -> Module {
    load_module(Path::new("tests/fixtures/mini")).unwrap()
}

fn passed(id: &str, m: &Module, learner: &str, revision: u32) -> Event {
    Event {
        event_id: id.into(),
        learner_id: learner.into(),
        device_id: "d".into(),
        module_id: m.id.clone(),
        module_version: m.version.clone(),
        lesson_id: "mini/01-hello".into(),
        kind: EventKind::Passed,
        detail: json!({ "revision": revision }),
        at: 1,
    }
}

fn store(dir: &tempfile::TempDir) -> ProgressStore {
    ProgressStore::open(&dir.path().join("progress.db")).unwrap()
}

fn set_revision(m: &mut Module, key: &str, rev: u32) {
    for c in m.chapters.iter_mut() {
        for l in c.lessons.iter_mut().filter(|l| l.key == key) {
            l.revision = rev;
        }
    }
}

#[test]
fn append_is_idempotent() {
    let (m, d) = (fixture(), tempfile::tempdir().unwrap());
    let s = store(&d);
    let u = s.create_learner("Sam").unwrap();
    let e = passed("e1", &m, &u.id, 1);
    s.append(&e).unwrap();
    s.append(&e).unwrap();
    assert_eq!(s.events_for(&u.id).unwrap(), vec![e]);
    assert_eq!(s.learners().unwrap(), vec![u]);
}

#[test]
fn done_respects_revision() {
    let (mut m, d) = (fixture(), tempfile::tempdir().unwrap());
    let s = store(&d);
    let u = s.create_learner("Sam").unwrap();
    set_revision(&mut m, "01-hello", 1);
    s.append(&passed("e1", &m, &u.id, 1)).unwrap();
    assert!(s.done_lessons(&u.id, &m).unwrap().contains("01-hello"));
    set_revision(&mut m, "01-hello", 2);
    assert!(!s.done_lessons(&u.id, &m).unwrap().contains("01-hello"));
    s.append(&passed("e2", &m, &u.id, 2)).unwrap();
    assert!(s.done_lessons(&u.id, &m).unwrap().contains("01-hello"));
}

#[test]
fn upgrade_without_revision_keeps_done() {
    let (mut m, d) = (fixture(), tempfile::tempdir().unwrap());
    let s = store(&d);
    let u = s.create_learner("Sam").unwrap();
    s.append(&passed(
        "e1",
        &m,
        &u.id,
        m.lesson("01-hello").unwrap().revision,
    ))
    .unwrap();
    m.version = "9.9.9".into();
    assert!(s.done_lessons(&u.id, &m).unwrap().contains("01-hello"));
}

#[test]
fn done_is_per_learner() {
    let (m, d) = (fixture(), tempfile::tempdir().unwrap());
    let s = store(&d);
    let a = s.create_learner("A").unwrap();
    let b = s.create_learner("B").unwrap();
    s.append(&passed("e1", &m, &a.id, 1)).unwrap();
    assert!(s.done_lessons(&b.id, &m).unwrap().is_empty());
}

#[test]
fn device_id_stable() {
    let d = tempfile::tempdir().unwrap();
    let a = device_id(d.path()).unwrap();
    assert_eq!(a.len(), 36);
    assert_eq!(a, device_id(d.path()).unwrap());
}

#[test]
fn device_id_unwritable_is_error() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("f");
    std::fs::write(&file, "x").unwrap();
    assert!(device_id(&file.join("sub")).is_err());
}

#[test]
fn corrupt_event_row_is_an_error() {
    let (m, d) = (fixture(), tempfile::tempdir().unwrap());
    let s = store(&d);
    let u = s.create_learner("Sam").unwrap();
    drop(s);
    let c = rusqlite::Connection::open(d.path().join("progress.db")).unwrap();
    c.execute(
        // Unknown kinds are skipped (forward compatibility); bad JSON is corruption.
        "INSERT INTO events VALUES ('x', ?1, 'd', 'mini', '1', 'mini/01-hello', 'passed', '{not json', 1)",
        [&u.id],
    )
    .unwrap();
    let s = store(&d);
    assert!(s.events_for(&u.id).is_err());
    assert!(s.done_lessons(&u.id, &m).is_err());
}

#[test]
fn revealed_events_round_trip_and_do_not_count_as_done() {
    let (m, d) = (fixture(), tempfile::tempdir().unwrap());
    let s = store(&d);
    let u = s.create_learner("Sam").unwrap();
    let mut e = passed("r1", &m, &u.id, 1);
    e.kind = EventKind::Revealed;
    e.detail = json!({});
    s.append(&e).unwrap();
    s.append(&e).unwrap();
    let got = s.events_for(&u.id).unwrap();
    assert_eq!(got, vec![e]);
    assert!(s.done_lessons(&u.id, &m).unwrap().is_empty());
}

#[test]
fn unknown_event_kinds_are_skipped_not_fatal() {
    let (m, d) = (fixture(), tempfile::tempdir().unwrap());
    let s = store(&d);
    let u = s.create_learner("Sam").unwrap();
    let e = passed("p1", &m, &u.id, 1);
    s.append(&e).unwrap();
    // A newer binary sharing this data dir wrote a kind this one doesn't know.
    rusqlite::Connection::open(d.path().join("progress.db"))
        .unwrap()
        .execute(
            "INSERT INTO events (event_id, learner_id, device_id, module_id, module_version, lesson_id, kind, detail, at)
             VALUES ('f1', ?1, 'd', 'mini', '0.1.0', 'mini/01-hello', 'from_the_future', '{}', 2)",
            [&u.id],
        )
        .unwrap();
    assert_eq!(s.events_for(&u.id).unwrap(), vec![e]);
    assert_eq!(s.done_lessons(&u.id, &m).unwrap().len(), 1);
}

#[cfg(unix)]
#[test]
fn progress_db_is_mode_0600() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let d = tempfile::tempdir().unwrap();
    let fresh = d.path().join("data").join("progress.db");
    let s = ProgressStore::open(&fresh).unwrap();
    assert_eq!(mode(&fresh), 0o600);
    // SQLite gives the WAL file the database's mode.
    assert_eq!(mode(&fresh.with_extension("db-wal")), 0o600);
    drop(s);

    let existing = d.path().join("old.db");
    drop(rusqlite::Connection::open(&existing).unwrap());
    std::fs::set_permissions(&existing, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(mode(&existing), 0o644);
    drop(ProgressStore::open(&existing).unwrap());
    assert_eq!(mode(&existing), 0o600);
}
