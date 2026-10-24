//! The Insights bench (Plan 2g Task 6 Step 5, spec example 12): the cold
//! computation time and the lock hold of the paged read. Ignored: run it
//! on purpose, in release.
//!
//! `cargo test --release --locked --features sandbox --test insights_bench -- --ignored --nocapture --test-threads=1`
//!
//! Server role, the repo's 8 modules, 200 learners, and 100k then 1M
//! events spread over the learners and every lesson (attempts failing and
//! passing, passes, hints and reveals, at the current revision). For each
//! size, five cold `get`s (median), each while another thread appends a
//! Check's attempt every 10 ms, recording the worst append wait and the
//! longest page hold the read measured. At 1M, a sweep of page sizes in
//! steps of 500 records each one's longest hold, to choose
//! `INSIGHTS_PAGE_ROWS` (the largest whose hold is at most 20 ms).
//!
//! Pass: the worst append wait is at most the longest page hold + 25 ms,
//! at both sizes.

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

#[path = "support/events.rs"]
mod events;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;
use trainer::insights::cache::InsightsCache;
use trainer::insights::read::gather_with;
use trainer::insights::INSIGHTS_PAGE_ROWS;
use trainer::module::Module;
use trainer::progress::{Event, EventKind};

use events::Server;

const USERS: usize = 200;
const RUNS: usize = 5;
/// The page-size bound the constant is chosen under.
const HOLD_BOUND: Duration = Duration::from_millis(20);
/// The slack the append wait is allowed over the longest hold.
const WAIT_SLACK: Duration = Duration::from_millis(25);
/// The largest page size the sweep tries.
const SWEEP_TO: usize = 30_000;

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

/// Event `i` of the seeded table: user `i % USERS`, a lesson spread by a
/// multiplicative hash, a kind by `i % 8`.
fn seeded(i: usize, users: &[String], lessons: &[(String, String, String, u32)]) -> Event {
    let (module_id, module_version, lesson_id, revision) =
        &lessons[(i.wrapping_mul(2_654_435_761)) % lessons.len()];
    let (kind, detail) = match i % 8 {
        0..=2 => (
            EventKind::Attempt,
            json!({"passed": false, "right": 0, "of": 1, "optional_met": 0, "blank": false,
                   "fault": false, "failures": ["Your answer doesn't match"],
                   "revision": revision}),
        ),
        3 => (
            EventKind::Attempt,
            json!({"passed": true, "right": 1, "of": 1, "optional_met": 0, "blank": false,
                   "fault": false, "failures": [], "revision": revision}),
        ),
        4 => (EventKind::Passed, json!({"revision": revision})),
        5 => (EventKind::Hinted, json!({"revision": revision})),
        6 => (EventKind::Revealed, json!({"revision": revision})),
        _ => (
            EventKind::Attempt,
            json!({"passed": false, "right": 0, "of": 1, "optional_met": 0, "blank": true,
                   "fault": false, "failures": [], "revision": revision}),
        ),
    };
    Event {
        event_id: format!("ev-{i}"),
        learner_id: users[i % users.len()].clone(),
        device_id: "bench".into(),
        module_id: module_id.clone(),
        module_version: module_version.clone(),
        lesson_id: lesson_id.clone(),
        kind,
        detail,
        // A year back, one event a few seconds apart.
        at: 1_800_000_000 - 31_536_000 + (i as i64) * 3,
    }
}

/// This process's resident set in MB, from `ps` (`None` where there is
/// none to ask).
fn rss_mb() -> Option<u64> {
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .ok()?;
    let kb: u64 = String::from_utf8_lossy(&out.stdout).trim().parse().ok()?;
    Some(kb / 1024)
}

/// One cold `get`'s measurements.
struct Cold {
    took: Duration,
    worst_wait: Duration,
    hold: Duration,
    /// The resident set before, and the most seen during, in MB.
    rss: (u64, u64),
}

/// One cold `get` while a Check's append runs every 10 ms: the time,
/// the worst append wait, the longest page hold and the resident set.
async fn cold_get(s: &Server, cache: &InsightsCache, user: &str) -> Cold {
    cache.invalidate();
    let before = rss_mb().unwrap_or(0);
    let stop = Arc::new(AtomicBool::new(false));
    let worst = Arc::new(AtomicU64::new(0));
    let peak = Arc::new(AtomicU64::new(before));
    let appender = {
        let (store, stop, worst, peak) = (
            s.state.store.clone(),
            stop.clone(),
            worst.clone(),
            peak.clone(),
        );
        let user = user.to_string();
        std::thread::spawn(move || {
            let mut n = 0u64;
            while !stop.load(Ordering::SeqCst) {
                n += 1;
                let e = Event {
                    event_id: uuid::Uuid::new_v4().to_string(),
                    learner_id: user.clone(),
                    device_id: "check".into(),
                    module_id: "bench".into(),
                    module_version: "0".into(),
                    lesson_id: format!("bench/{n}"),
                    kind: EventKind::Attempt,
                    detail: json!({"passed": false}),
                    at: 1_800_000_000,
                };
                let t = Instant::now();
                store.append(&e).unwrap();
                let waited = t.elapsed().as_micros() as u64;
                worst.fetch_max(waited, Ordering::SeqCst);
                if n.is_multiple_of(10) {
                    peak.fetch_max(rss_mb().unwrap_or(0), Ordering::SeqCst);
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        })
    };
    let t = Instant::now();
    cache.get(&s.state).await.unwrap();
    let took = t.elapsed();
    stop.store(true, Ordering::SeqCst);
    appender.join().unwrap();
    Cold {
        took,
        worst_wait: Duration::from_micros(worst.load(Ordering::SeqCst)),
        hold: cache.last_stats().unwrap().longest_hold,
        rss: (before, peak.load(Ordering::SeqCst)),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a bench: run in release with --ignored --nocapture"]
async fn insights_bench() {
    let s = Server::with_modules(all_modules(), |_| {});
    let set = s.state.modules.snapshot();
    assert_eq!(set.modules.len(), 8);
    let lessons: Vec<(String, String, String, u32)> = set
        .modules
        .iter()
        .flat_map(|m| {
            m.lessons()
                .map(move |l| (m.id.clone(), m.version.clone(), m.lesson_id(l), l.revision))
        })
        .collect();
    let users: Vec<String> = (0..USERS)
        .map(|i| s.learner(&format!("learner{i:03}")).id)
        .collect();
    println!(
        "{} modules, {} lessons, {} users, page size {INSIGHTS_PAGE_ROWS}",
        set.modules.len(),
        lessons.len(),
        users.len()
    );
    drop(set);
    let cache = InsightsCache::new();

    println!("| Rows | Cold get (median of {RUNS}) | min | max | Page size | Longest hold | Worst append wait | Pass | RSS before → peak during |");
    println!("|---:|---:|---:|---:|---:|---:|---:|---|---:|");
    let mut seeded_to = 0;
    let mut failures = Vec::new();
    for n in [100_000usize, 1_000_000] {
        let t = Instant::now();
        let batch: Vec<Event> = (seeded_to..n)
            .map(|i| seeded(i, &users, &lessons))
            .collect();
        for chunk in batch.chunks(10_000) {
            s.state.store.append_all(chunk).unwrap();
        }
        drop(batch);
        seeded_to = n;
        eprintln!("seeded {n} rows in {:.1} s", t.elapsed().as_secs_f64());

        let mut times = Vec::new();
        let (mut worst, mut hold) = (Duration::ZERO, Duration::ZERO);
        let mut rss = (u64::MAX, 0);
        for _ in 0..RUNS {
            let c = cold_get(&s, &cache, &users[0]).await;
            times.push(c.took);
            worst = worst.max(c.worst_wait);
            hold = hold.max(c.hold);
            rss = (rss.0.min(c.rss.0), rss.1.max(c.rss.1));
        }
        times.sort();
        let pass = worst <= hold + WAIT_SLACK;
        if !pass {
            failures.push(n);
        }
        println!(
            "| {n} | {:.0} ms | {:.0} | {:.0} | {INSIGHTS_PAGE_ROWS} | {:.1} ms | {:.1} ms | {} | {} → {} MB |",
            ms(times[RUNS / 2]),
            ms(times[0]),
            ms(times[RUNS - 1]),
            ms(hold),
            ms(worst),
            if pass { "yes" } else { "NO" },
            rss.0,
            rss.1
        );
    }

    // The page-size sweep at 1M (the read only, no appender): each size's
    // worst longest hold over three reads.
    println!("\n| Page size | Pages | Longest hold (1M, worst of 3) | ≤ 20 ms |");
    println!("|---:|---:|---:|---|");
    let mut chosen = None;
    for rows in (500..=SWEEP_TO).step_by(500) {
        let mut hold = Duration::ZERO;
        let mut pages = 0;
        for _ in 0..3 {
            let st = s.state.clone();
            let (_, stats) = tokio::task::spawn_blocking(move || {
                gather_with(&st, st.modules.snapshot(), rows, &mut || {})
            })
            .await
            .unwrap()
            .unwrap();
            hold = hold.max(stats.longest_hold);
            pages = stats.pages;
        }
        let ok = hold <= HOLD_BOUND;
        if ok {
            chosen = Some(rows);
        }
        println!(
            "| {rows} | {pages} | {:.1} ms | {} |",
            ms(hold),
            if ok { "yes" } else { "no" }
        );
    }
    println!("\nlargest page size with a hold ≤ 20 ms at 1M: {chosen:?}");
    assert!(
        failures.is_empty(),
        "the append wait exceeded the longest hold + 25 ms at {failures:?} rows"
    );
}
