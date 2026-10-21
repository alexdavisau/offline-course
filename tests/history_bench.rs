//! The R6 bench (Plan 2f Task 4), the r1r6 verification's method made
//! permanent. Ignored: run it on purpose, in release.
//!
//! `cargo test --release --locked --features sandbox --test history_bench -- --ignored --nocapture --test-threads=1`
//!
//! Server role, the repo's 8 modules (every lesson visible), one learner
//! with a linked local profile (an identity set of 2), and N events over
//! every lesson, half under each id: attempt, attempt, hinted, passed, at
//! the current revision. Per route, 1 warm request and 20 timed ones, in
//! process (`tower::oneshot`, no socket). Then `/healthz` timed while 4
//! `/api/modules` requests run at once.

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

#[path = "support/events.rs"]
mod events;

use std::time::{Duration, Instant};

use axum::http::{Method, StatusCode};
use serde_json::json;
use trainer::module::Module;
use trainer::progress::{Event, EventKind};

use events::{send, Server};

const LOCAL: &str = "laptop-bench";
const TIMED: usize = 20;

fn all_modules() -> Vec<Module> {
    let mut dirs: Vec<_> = std::fs::read_dir(events::repo("modules"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("module.toml").is_file())
        .collect();
    dirs.sort();
    dirs.iter()
        .map(|d| trainer::module::load_module(d).expect("module loads"))
        .collect()
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// p50, min and max in ms.
fn stats(mut v: Vec<Duration>) -> (f64, f64, f64) {
    v.sort();
    (ms(v[v.len() / 2]), ms(v[0]), ms(v[v.len() - 1]))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a bench: run in release with --ignored --nocapture"]
async fn history_bench() {
    println!(
        "| Events | Route | History reads per request | Rows read per request | p50 | min | max |"
    );
    println!("|---:|---|---:|---:|---:|---:|---:|");
    let mut health = Vec::new();
    for n in [1_000usize, 10_000, 100_000] {
        let s = Server::with_modules(all_modules(), |_| {});
        let sam = s.learner("bench");
        let cookie = s.cookie(&sam);
        let set = s.state.modules.snapshot();
        let lessons: Vec<(&Module, &trainer::module::Lesson)> = set
            .modules
            .iter()
            .flat_map(|m| m.lessons().map(move |l| (m, l)))
            .collect();
        assert_eq!(set.modules.len(), 8);
        let m0 = &set.modules[0];
        let mut batch = vec![Event {
            event_id: "link".into(),
            learner_id: LOCAL.into(),
            device_id: "laptop".into(),
            module_id: m0.id.clone(),
            module_version: m0.version.clone(),
            lesson_id: String::new(),
            kind: EventKind::LearnerLinked,
            detail: json!({"local_id": LOCAL, "server_id": sam.id}),
            at: 1,
        }];
        let kinds = [
            EventKind::Attempt,
            EventKind::Attempt,
            EventKind::Hinted,
            EventKind::Passed,
        ];
        for i in 0..n {
            let (m, l) = lessons[i % lessons.len()];
            batch.push(Event {
                event_id: format!("e{i}"),
                learner_id: if i % 2 == 0 {
                    sam.id.clone()
                } else {
                    LOCAL.into()
                },
                device_id: "d".into(),
                module_id: m.id.clone(),
                module_version: m.version.clone(),
                lesson_id: m.lesson_id(l),
                kind: kinds[(i / lessons.len()) % kinds.len()],
                detail: json!({"revision": l.revision}),
                at: 10 + i as i64,
            });
        }
        for chunk in batch.chunks(10_000) {
            s.state.store.append_all(chunk).unwrap();
        }
        assert_eq!(s.state.store.identity_set(&sam.id).unwrap().len(), 2);
        let rows = s.state.store.events_for(&sam.id).unwrap().len();
        if n == 1_000 {
            println!("<!-- {} lessons -->", lessons.len());
        }

        for path in ["/api/modules", "/api/progress"] {
            let get = || send(&s.app, Some(&cookie), Method::GET, path, None);
            let (status, body) = get().await;
            assert_eq!(status, StatusCode::OK, "{body}");
            let before = s.state.store.history_reads();
            let mut times = Vec::new();
            for _ in 0..TIMED {
                let t = Instant::now();
                let (status, _) = get().await;
                times.push(t.elapsed());
                assert_eq!(status, StatusCode::OK);
            }
            let reads = (s.state.store.history_reads() - before) / TIMED as u64;
            let (p50, min, max) = stats(times);
            println!(
                "| {n} | `GET {path}` | {reads} | {} | {p50:.1} ms | {min:.1} | {max:.1} |",
                reads as usize * rows
            );
        }

        // `/healthz` (`SELECT 1` on the same store) while 4 library
        // requests run at once; 5 rounds.
        let mut times = Vec::new();
        for _ in 0..5 {
            let load: Vec<_> = (0..4)
                .map(|_| {
                    let (app, c) = (s.app.clone(), cookie.clone());
                    tokio::spawn(async move {
                        send(&app, Some(&c), Method::GET, "/api/modules", None).await
                    })
                })
                .collect();
            tokio::time::sleep(Duration::from_millis(5)).await;
            let t = Instant::now();
            let (status, _) = send(&s.app, None, Method::GET, "/healthz", None).await;
            times.push(t.elapsed());
            assert_eq!(status, StatusCode::OK);
            for l in load {
                assert_eq!(l.await.unwrap().0, StatusCode::OK);
            }
        }
        health.push((n, stats(times)));
    }
    println!();
    println!("| Events | `/healthz` under 4× `/api/modules`, p50 | min | max |");
    println!("|---:|---:|---:|---:|");
    for (n, (p50, min, max)) in health {
        println!("| {n} | {p50:.1} ms | {min:.1} | {max:.1} |");
    }
}
