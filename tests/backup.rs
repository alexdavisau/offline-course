//! `trainer backup` (an online copy of `progress.db` while the server
//! writes) and `trainer healthcheck` (the container's probe), each run as
//! its own process against a scratch data directory.

use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;
use trainer::progress::{Event, EventKind, ProgressStore};

const BIN: &str = env!("CARGO_BIN_EXE_trainer");
const LEARNER: &str = "learner-1";

fn event(n: usize) -> Event {
    Event {
        event_id: format!("e-{n:08}"),
        learner_id: LEARNER.into(),
        device_id: "d".into(),
        module_id: "m".into(),
        module_version: "1.0.0".into(),
        lesson_id: "m/01".into(),
        kind: EventKind::Attempt,
        // Some bulk, so the database spans many pages.
        detail: json!({ "answer": "x".repeat(200), "n": n }),
        at: 1,
    }
}

fn backup(data: &Path, to: &Path) -> Output {
    Command::new(BIN)
        .args(["backup", "--data-dir"])
        .arg(data)
        .arg("--to")
        .arg(to)
        .output()
        .unwrap()
}

fn event_count(db: &Path) -> usize {
    ProgressStore::open(db)
        .unwrap()
        .events_for(LEARNER)
        .unwrap()
        .len()
}

/// A writer appends events the whole time three backups run. Every copy
/// passes `integrity_check`, opens as a progress store and holds a prefix
/// of the writes, and the writer loses nothing.
#[test]
fn backup_while_writing_is_consistent() {
    let data = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let db = data.path().join("progress.db");
    {
        let store = ProgressStore::open(&db).unwrap();
        let seed: Vec<Event> = (0..2000).map(event).collect();
        store.append_all(&seed).unwrap();
    }

    let stop = Arc::new(AtomicBool::new(false));
    let written = Arc::new(AtomicUsize::new(2000));
    let writer = {
        let (db, stop, written) = (db.clone(), stop.clone(), written.clone());
        std::thread::spawn(move || {
            let store = ProgressStore::open(&db).unwrap();
            while !stop.load(Ordering::SeqCst) {
                let n = written.load(Ordering::SeqCst);
                assert!(store.append(&event(n)).unwrap());
                written.store(n + 1, Ordering::SeqCst);
            }
        })
    };

    let mut copies = Vec::new();
    for i in 0..3 {
        let before = written.load(Ordering::SeqCst);
        let to = out.path().join(format!("copy-{i}.db"));
        let o = backup(data.path(), &to);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let after = written.load(Ordering::SeqCst);
        copies.push((to, before, after));
    }
    stop.store(true, Ordering::SeqCst);
    writer.join().unwrap();
    let total = written.load(Ordering::SeqCst);
    assert!(
        copies.last().unwrap().2 > copies[0].1,
        "the writer wrote while the backups ran"
    );

    for (to, before, after) in &copies {
        let conn = rusqlite::Connection::open(to).unwrap();
        let check: String = conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(check, "ok", "{}", to.display());
        drop(conn);
        let n = event_count(to);
        assert!(
            n >= *before && n <= *after,
            "{}: {n} events, expected {before}..={after}",
            to.display()
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(to).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "{} holds password hashes", to.display());
        }
    }
    // No temporary file is left beside the copies.
    let names: Vec<String> = std::fs::read_dir(out.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| !n.ends_with("-wal") && !n.ends_with("-shm"))
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
    // The backups cost the live writer nothing.
    assert_eq!(event_count(&db), total);
}

#[test]
fn backup_creates_missing_parent_dir() {
    let data = tempfile::tempdir().unwrap();
    ProgressStore::open(&data.path().join("progress.db"))
        .unwrap()
        .append(&event(1))
        .unwrap();
    let out = tempfile::tempdir().unwrap();
    let to = out.path().join("backups/2026/progress.db");
    let o = backup(data.path(), &to);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(event_count(&to), 1);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(to.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o750);
    }
}

#[test]
fn backup_fails_without_a_database() {
    let data = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let to = out.path().join("progress.db");
    let o = backup(data.path(), &to);
    assert!(!o.status.success());
    assert!(!to.exists(), "no copy of a database that isn't there");
    assert!(
        !data.path().join("progress.db").exists(),
        "a backup never creates the database it copies"
    );
}

fn healthcheck(url: &str) -> i32 {
    Command::new(BIN)
        .args(["healthcheck", "--url", url])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .code()
        .unwrap()
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

#[test]
fn healthcheck_exit_codes() {
    let data = tempfile::tempdir().unwrap();
    let mut child = Command::new(BIN)
        .args(["serve", "--data-dir"])
        .arg(data.path())
        .args(["--modules", "tests/fixtures_sync", "--bind", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut line = String::new();
    let port: u16 = loop {
        assert!(Instant::now() < deadline, "the server never started");
        line.clear();
        assert!(out.read_line(&mut line).unwrap() > 0, "the server exited");
        if let Some(addr) = line.trim().strip_prefix("Training server is listening on ") {
            break addr.rsplit(':').next().unwrap().parse().unwrap();
        }
    };
    std::thread::spawn(move || {
        let mut sink = Vec::new();
        let _ = out.read_to_end(&mut sink);
    });

    let healthy = healthcheck(&format!("http://127.0.0.1:{port}/healthz"));
    // A 404 is an answer, but not a healthy one.
    let not_found = healthcheck(&format!("http://127.0.0.1:{port}/no-such-page"));
    let _ = child.kill();
    let _ = child.wait();
    assert_eq!(healthy, 0);
    assert_eq!(not_found, 1);
    assert_eq!(nothing_answers(), 1);
}

/// The healthcheck's exit code for a port nothing answers on. A port found
/// free can be taken by another test's server before the healthcheck runs,
/// so the answer counts only if the port still refuses a connection
/// afterwards; otherwise it's tried again on a new port.
fn nothing_answers() -> i32 {
    for _ in 0..3 {
        let port = free_port();
        let code = healthcheck(&format!("http://127.0.0.1:{port}/healthz"));
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
            return code;
        }
    }
    panic!("every free port was taken by another test before the healthcheck ran");
}
