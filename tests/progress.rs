use serde_json::json;
use std::path::Path;
use trainer::game;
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
        "INSERT INTO events (event_id, learner_id, device_id, module_id, module_version, lesson_id, kind, detail, at)
         VALUES ('x', ?1, 'd', 'mini', '1', 'mini/01-hello', 'passed', '{not json', 1)",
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
    assert_eq!(mode(&fresh.with_extension("db-shm")), 0o600);
    drop(s);

    let existing = d.path().join("old.db");
    drop(rusqlite::Connection::open(&existing).unwrap());
    std::fs::set_permissions(&existing, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(mode(&existing), 0o644);
    drop(ProgressStore::open(&existing).unwrap());
    assert_eq!(mode(&existing), 0o600);

    // Loose companions left by another program are tightened too, while
    // that program still holds them open.
    let other = d.path().join("other.db");
    let holder = rusqlite::Connection::open(&other).unwrap();
    holder.pragma_update(None, "journal_mode", "WAL").unwrap();
    holder.execute_batch("CREATE TABLE t(a)").unwrap();
    for c in ["db-wal", "db-shm"] {
        let p = other.with_extension(c);
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    drop(ProgressStore::open(&other).unwrap());
    for c in ["db", "db-wal", "db-shm"] {
        assert_eq!(mode(&other.with_extension(c)), 0o600, "{c}");
    }
    drop(holder);
}

fn linked(id: &str, m: &Module, local: &str, server: &str) -> Event {
    Event {
        event_id: id.into(),
        learner_id: local.into(),
        device_id: "d".into(),
        module_id: m.id.clone(),
        module_version: m.version.clone(),
        lesson_id: String::new(),
        kind: EventKind::LearnerLinked,
        detail: json!({ "local_id": local, "server_id": server }),
        at: 1,
    }
}

#[test]
fn identity_set_follows_links_transitively() {
    let (m, d) = (fixture(), tempfile::tempdir().unwrap());
    let s = store(&d);
    s.append(&linked("l1", &m, "mac", "server")).unwrap();
    s.append(&linked("l2", &m, "pc", "server")).unwrap();
    s.append(&linked("l3", &m, "other", "someone-else"))
        .unwrap();
    assert_eq!(s.identity_set("mac").unwrap(), ["mac", "pc", "server"]);
    assert_eq!(s.identity_set("server").unwrap(), ["server", "mac", "pc"]);
    assert_eq!(s.identity_set("lone").unwrap(), ["lone"]);
    s.append(&passed("p1", &m, "pc", 1)).unwrap();
    assert!(s.done_lessons("mac", &m).unwrap().contains("01-hello"));
    assert!(s.done_lessons("other", &m).unwrap().is_empty());
}

#[test]
fn xp_not_awarded_twice_across_linked_ids() {
    let (m, d) = (fixture(), tempfile::tempdir().unwrap());
    let s = store(&d);
    let l = m.lesson("01-hello").unwrap();
    let rev = l.revision;
    let award = |e: &Event| {
        s.append_after(e, |history| game::xp_for_new_pass(history, &m, l))
            .unwrap()
    };
    assert!(award(&passed("p-local", &m, "local", rev)) > 0);
    s.append(&linked("link", &m, "local", "server")).unwrap();
    assert_eq!(award(&passed("p-server", &m, "server", rev)), 0);
    // An unlinked learner still earns it.
    assert!(award(&passed("p-other", &m, "other", rev)) > 0);
    let summary = game::summarise(
        &s.events_for("server").unwrap(),
        std::slice::from_ref(&m),
        0,
        2,
    );
    let alone = game::summarise(
        &s.events_for("other").unwrap(),
        std::slice::from_ref(&m),
        0,
        2,
    );
    assert_eq!(summary.xp, alone.xp, "one pass's XP across both ids");
}

#[test]
fn events_seq_migrates_existing_db() {
    let (m, d) = (fixture(), tempfile::tempdir().unwrap());
    let path = d.path().join("progress.db");
    {
        // The schema before `seq`.
        let c = rusqlite::Connection::open(&path).unwrap();
        c.execute_batch(
            "CREATE TABLE learners (id TEXT PRIMARY KEY, name TEXT NOT NULL);
             CREATE TABLE events (
                 event_id TEXT PRIMARY KEY, learner_id TEXT NOT NULL, device_id TEXT NOT NULL,
                 module_id TEXT NOT NULL, module_version TEXT NOT NULL, lesson_id TEXT NOT NULL,
                 kind TEXT NOT NULL, detail TEXT NOT NULL, at INTEGER NOT NULL
             );
             CREATE INDEX events_learner ON events (learner_id);",
        )
        .unwrap();
        for id in ["a", "b", "c", "gone", "d"] {
            c.execute(
                "INSERT INTO events VALUES (?1, 'sam', 'd', 'mini', '0.1.0', 'mini/01-hello', 'attempt', '{}', 5)",
                [id],
            )
            .unwrap();
        }
        // A gap in the rowids, as a deleted row leaves.
        c.execute("DELETE FROM events WHERE event_id = 'gone'", [])
            .unwrap();
    }
    let old: Vec<(String, i64)> = rows(&path, "rowid");
    let s = store(&d);
    assert_eq!(rows(&path, "seq"), old, "seq takes the old rowid");
    assert_eq!(old.last().unwrap().1, 5);
    assert!(s.append(&passed("new", &m, "sam", 1)).unwrap());
    assert!(
        !s.append(&passed("new", &m, "sam", 1)).unwrap(),
        "idempotent"
    );
    assert_eq!(rows(&path, "seq").last().unwrap(), &("new".to_string(), 6));
    // Opening again changes nothing.
    drop(s);
    let s = store(&d);
    assert_eq!(rows(&path, "seq").len(), 5);
    let page = s.events_after(&["sam".to_string()], 3, 10).unwrap();
    let ids: Vec<&str> = page.events.iter().map(|e| e.event_id.as_str()).collect();
    assert_eq!(ids, ["d", "new"]);
    assert_eq!(page.last_seq, Some(6));
}

/// `(event_id, column)` for every event, by that column.
fn rows(path: &Path, column: &str) -> Vec<(String, i64)> {
    let c = rusqlite::Connection::open(path).unwrap();
    let mut stmt = c
        .prepare(&format!(
            "SELECT event_id, {column} FROM events ORDER BY {column}"
        ))
        .unwrap();
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}
