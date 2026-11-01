//! Plan 2g Task 6: the Insights read path, its cache and single flight
//! (spec §3.4, §3.6, §3.8 and examples 11 and 14).
//!
//! Server role, on [`TestServer`] (an importing library and a manual
//! clock), with the shared fixture written into the real stores by
//! [`Fx::load`].

#[path = "support/zips.rs"]
mod zips;

#[path = "support/insights.rs"]
mod insights;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use insights::*;
use rusqlite::params;
use serde_json::{json, Value};
use trainer::accounts::UserRole;
use trainer::courses::targets::Target;
use trainer::courses::visibility::{Mode, Visibility};
use trainer::insights::cache::{InsightsCache, InsightsError};
use trainer::insights::read::{gather, gather_with};
use trainer::insights::{facts, Facts, INSIGHTS_CACHE_TTL, REFRESH_MIN_GAP};
use zips::Files;

/// Table walks, computations and history reads so far.
fn counters(ts: &TestServer, cache: &InsightsCache) -> (u64, u64, u64) {
    (
        ts.state.store.table_walks(),
        cache.computations(),
        ts.state.store.history_reads(),
    )
}

fn delta(before: (u64, u64, u64), after: (u64, u64, u64)) -> (u64, u64, u64) {
    (after.0 - before.0, after.1 - before.1, after.2 - before.2)
}

/// Demo active from 10 days ago; Ana finishes it, Eve fails L2.
fn small_fixture() -> Fx {
    let mut fx = Fx::new();
    fx.learner("ana");
    fx.learner("eve");
    for (i, k) in LESSONS.iter().enumerate() {
        fx.pass("ana", k, 1, 3 * DAY - i as i64 * 60);
    }
    for i in 0..3 {
        fx.attempt("eve", "L2", Fail, DAY - i * 60);
    }
    fx.active_since.insert(DEMO.into(), NOW - 10 * DAY);
    fx
}

fn loaded(fx: &Fx) -> TestServer {
    let ts = TestServer::new();
    fx.load(&ts);
    ts
}

fn as_json(f: &Facts) -> Value {
    serde_json::to_value(f).unwrap()
}

fn demo_started(f: &Facts) -> usize {
    f.people
        .iter()
        .filter(|p| p.courses.get(DEMO).is_some_and(|c| c.started))
        .count()
}

/// Appends one raw row to `events` under the next `seq`.
fn raw_event(ts: &TestServer, id: &str, kind: &str, detail: &str) {
    ts.raw()
        .execute(
            "INSERT INTO events (event_id, learner_id, device_id, module_id, module_version, \
             lesson_id, kind, detail, at, seq) \
             SELECT ?1, 'id-ana', 'dev', 'demo', '1.0.0', 'demo/L1', ?2, ?3, ?4, \
             COALESCE(MAX(seq), 0) + 1 FROM events",
            params![id, kind, detail, NOW - DAY],
        )
        .unwrap();
}

// ------------------------------------------------------------- the loader

/// B5: a fixture written into the real stores folds to exactly the numbers
/// the in-memory fixture gives.
#[test]
fn loaded_fixture_equals_in_memory() {
    let mut fx = Fx::new();
    fx.learner("ana");
    fx.learner("ben");
    fx.learner("eve");
    fx.learner("hana");
    fx.user("cara", &[UserRole::Learner, UserRole::Facilitator]);
    fx.learner("dev");
    fx.disable("dev");
    // Ana finishes, with opens.
    for (i, k) in LESSONS.iter().enumerate() {
        fx.open("ana", k, 4 * DAY - i as i64 * 600 + 300);
        fx.pass("ana", k, 1, 4 * DAY - i as i64 * 600);
    }
    // Ben: a linked local profile passes L1 offline; Ben passes L2.
    fx.link("laptop-ben", "ben");
    fx.pass("laptop-ben", "L1", 1, 9 * DAY);
    fx.pass("ben", "L2", 1, 8 * DAY);
    // Eve is Stuck on L2; Hana needed the answer on L3.
    for i in 0..3 {
        fx.attempt("eve", "L2", Fail, 2 * DAY - i * 60);
    }
    fx.revealed("hana", "L3", 5 * DAY);
    fx.pass("hana", "L3", 1, 5 * DAY - 60);
    fx.hinted("hana", "L1", 6 * DAY);
    fx.attempt("dev", "L1", Fail, 20 * DAY);
    // A real table plays L1 (Cara seated); a test table plays too.
    let t1 = fx.table("ev-real", false);
    let t2 = fx.table("ev-test", true);
    fx.seat("cara", &t1);
    fx.pass(&t1, "L1", 1, 3 * DAY);
    fx.pass(&t2, "L1", 1, 3 * DAY);
    // A second loaded course with an unreadable rule, and a removed one
    // with events.
    let extra: Files = demo_files([1, 1, 1])
        .into_iter()
        .map(|(p, b)| {
            if p == "module.toml" {
                let t = String::from_utf8(b)
                    .unwrap()
                    .replace(&format!("id = \"{DEMO}\""), "id = \"extra\"");
                (p, t.into_bytes())
            } else {
                (p, b)
            }
        })
        .collect();
    fx.courses.push(("extra".into(), extra));
    fx.attempt("eve", "extra/L1", Fail, DAY);
    fx.hide("extra", None);
    fx.attempt("ana", "old/L1", Fail, 30 * DAY);
    fx.remove_course("old");
    fx.hide(
        DEMO,
        Some(Visibility {
            mode: Mode::Except(vec![Target::User(user_id("dev"))]),
        }),
    );
    fx.assign(DEMO, None, &["ana", "ben"], Some("2027-01-01"));
    fx.assign("extra", Some(&["01-start"]), &["eve"], None);
    fx.active_since.insert(DEMO.into(), NOW - 40 * DAY);
    fx.active_since.insert("extra".into(), NOW - 20 * DAY);

    let want = fx.facts();
    let ts = loaded(&fx);
    let input = gather(&ts.state).unwrap();
    let got = facts(&input, NOW);
    assert_eq!(as_json(&got), as_json(&want));
    // The comparison isn't vacuous.
    assert_eq!(got.rows_read, fx.events.len());
    assert_eq!(got.removed_with_events, 1);
    assert_eq!(got.courses.len(), 2);
    assert_eq!(got.courses[0].active_since, Some(NOW - 40 * DAY));
    assert_eq!(got.courses[0].event_play.tables, 1);
    assert_eq!(input.opens.len(), 3);
    assert_eq!(input.assignments.len(), 2);
    assert_eq!(input.tables.len(), 2);
    assert_eq!(demo_started(&got), 5);
}

/// `active_since` is the later of the newest successful activation and
/// the active version's install; a refused or unchanged one doesn't count.
#[test]
fn active_since_is_the_newest_activation() {
    let ts = TestServer::new();
    let files = demo_files([1, 1, 1]);
    ts.set_to(NOW - 50 * DAY);
    ts.install(&files);
    let since = |ts: &TestServer| ts.courses.active_since().unwrap()[DEMO];
    assert_eq!(since(&ts), NOW - 50 * DAY);
    // 1.0.1 installed at -40 d, activated at -30 d.
    ts.set_to(NOW - 40 * DAY);
    let v2 = with_version(&files, "1.0.1");
    let plan = ts
        .courses
        .plan_install_files(
            DEMO,
            "1.0.1",
            &v2,
            &trainer::courses::Origin::Upload,
            &Default::default(),
        )
        .unwrap();
    let staged = trainer::courses::layout::stage(&ts.data, DEMO, "1.0.1", &v2).unwrap();
    trainer::courses::layout::commit(staged, &ts.data).unwrap();
    ts.courses
        .record_install(
            DEMO,
            "1.0.1",
            &plan,
            &trainer::courses::Origin::Upload,
            &json!({}),
            None,
        )
        .unwrap();
    assert_eq!(since(&ts), NOW - 50 * DAY, "installed, not active yet");
    ts.set_to(NOW - 30 * DAY);
    ts.courses.activate(DEMO, "1.0.1", None).unwrap();
    assert_eq!(since(&ts), NOW - 30 * DAY);
    // Activating the active version again is "unchanged"; a refusal row
    // is logged under the same action. Neither moves it.
    ts.set_to(NOW - 20 * DAY);
    ts.courses.activate(DEMO, "1.0.1", None).unwrap();
    ts.courses
        .append_log(&trainer::courses::LogEntry {
            actor: None,
            action: "activate",
            course_id: Some(DEMO),
            source_id: None,
            outcome: "refused",
            data: json!({}),
        })
        .unwrap();
    assert_eq!(since(&ts), NOW - 30 * DAY);
    // A removed course has none, and is listed as removed.
    ts.courses.remove(DEMO, None).unwrap();
    assert!(ts.courses.active_since().unwrap().is_empty());
    assert_eq!(
        ts.courses.removed_ids().unwrap(),
        [DEMO.to_string()].into_iter().collect()
    );
}

// --------------------------------------------------------- the cache (ex 11)

#[tokio::test]
async fn ex11_one_walk_then_cached() {
    let fx = small_fixture();
    let ts = loaded(&fx);
    let cache = ts.server().insights.clone();

    let c0 = counters(&ts, &cache);
    let first = cache.get(&ts.state).await.unwrap();
    // One walk, one computation, and no per-person history read (no
    // `events_for`: the `assign::progress` shape).
    assert_eq!(delta(c0, counters(&ts, &cache)), (1, 1, 0));
    assert_eq!(first.computed_at, NOW);
    assert_eq!(demo_started(&first), 2);

    let c1 = counters(&ts, &cache);
    for step in [0, 100, 199] {
        ts.advance(step);
        let again = cache.get(&ts.state).await.unwrap();
        assert!(Arc::ptr_eq(&again, &first));
    }
    assert_eq!(ts.now(), NOW + 299);
    assert_eq!(delta(c1, counters(&ts, &cache)), (0, 0, 0));

    // The lifetime passes.
    ts.advance(1);
    assert_eq!(ts.now() - first.computed_at, INSIGHTS_CACHE_TTL);
    let c2 = counters(&ts, &cache);
    let after_ttl = cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c2, counters(&ts, &cache)), (1, 1, 0));
    assert!(!Arc::ptr_eq(&after_ttl, &first));
    cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c2, counters(&ts, &cache)), (1, 1, 0), "cached again");

    // A course activation (an update, so a reload) drops it.
    ts.install(&with_version(&demo_files([1, 2, 1]), "1.0.1"));
    let c3 = counters(&ts, &cache);
    let after_update = cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c3, counters(&ts, &cache)), (1, 1, 0));
    assert_eq!(after_update.courses[0].version, "1.0.1");
    assert!(
        !after_update.people[0].courses[DEMO].finished,
        "L2 is now at revision 2"
    );
    cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c3, counters(&ts, &cache)), (1, 1, 0));

    // So does invalidate().
    cache.invalidate();
    let c4 = counters(&ts, &cache);
    cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c4, counters(&ts, &cache)), (1, 1, 0));
    cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c4, counters(&ts, &cache)), (1, 1, 0));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ex11_concurrent_first_requests_compute_once() {
    let fx = small_fixture();
    let ts = loaded(&fx);
    // Hold every computation open a moment, so the four requests overlap.
    let cache = Arc::new(InsightsCache::with_pages(
        1,
        Some(Arc::new(|| {
            std::thread::sleep(std::time::Duration::from_millis(5))
        })),
    ));
    let c0 = counters(&ts, &cache);
    let tasks: Vec<_> = (0..4)
        .map(|_| {
            let (cache, state) = (cache.clone(), ts.state.clone());
            tokio::spawn(async move { cache.get(&state).await.unwrap() })
        })
        .collect();
    let mut got = Vec::new();
    for t in tasks {
        got.push(t.await.unwrap());
    }
    assert_eq!(delta(c0, counters(&ts, &cache)), (1, 1, 0));
    for f in &got[1..] {
        assert!(Arc::ptr_eq(f, &got[0]));
    }
}

#[tokio::test]
async fn refresh_is_limited() {
    let ts = loaded(&small_fixture());
    let cache = ts.server().insights.clone();
    let cached = cache.get(&ts.state).await.unwrap();

    // Refresh recomputes, even within the lifetime.
    let c0 = counters(&ts, &cache);
    let fresh = cache.refresh(&ts.state).await.unwrap();
    assert_eq!(delta(c0, counters(&ts, &cache)), (1, 1, 0));
    assert!(!Arc::ptr_eq(&fresh, &cached));
    // And what it computed is what `get` serves next.
    assert!(Arc::ptr_eq(&cache.get(&ts.state).await.unwrap(), &fresh));

    // Again under 30 s later: refused, nothing computed.
    ts.advance(REFRESH_MIN_GAP as u64 - 1);
    let c1 = counters(&ts, &cache);
    assert_eq!(
        cache.refresh(&ts.state).await.unwrap_err(),
        InsightsError::TooSoon { retry_after: 1 }
    );
    assert_eq!(delta(c1, counters(&ts, &cache)), (0, 0, 0));
    // At 30 s it works.
    ts.advance(1);
    cache.refresh(&ts.state).await.unwrap();
    assert_eq!(delta(c1, counters(&ts, &cache)), (1, 1, 0));
    // The gap counts from when a refresh started.
    ts.advance(10);
    assert_eq!(
        cache.refresh(&ts.state).await.unwrap_err(),
        InsightsError::TooSoon {
            retry_after: REFRESH_MIN_GAP - 10
        }
    );
}

/// A caller that goes away mid-computation (a closed tab) never lets a
/// second computation run beside the first, and never wastes it: the
/// blocking task keeps the flight until it has stored its result, so the
/// next request is served that result.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_dropped_caller_never_overlaps_a_computation() {
    let fx = small_fixture();
    let ts = loaded(&fx);
    let breaks = Arc::new(AtomicUsize::new(0));
    let hook = {
        let breaks = breaks.clone();
        Arc::new(move || {
            breaks.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(20));
        })
    };
    let cache = Arc::new(InsightsCache::with_pages(1, Some(hook)));
    let first = {
        let (cache, state) = (cache.clone(), ts.state.clone());
        tokio::spawn(async move { cache.get(&state).await })
    };
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert!(
        breaks.load(Ordering::SeqCst) < 5,
        "still mid-read when aborted"
    );
    first.abort();
    assert!(first.await.unwrap_err().is_cancelled());
    // The next request waits for the orphaned computation and is served
    // what it stored.
    let a = cache.get(&ts.state).await.unwrap();
    let b = cache.get(&ts.state).await.unwrap();
    assert!(Arc::ptr_eq(&a, &b));
    assert_eq!(cache.computations(), 1);
    // One read, run to its end: a break after every page of 1 but the last.
    assert_eq!(breaks.load(Ordering::SeqCst), fx.events.len() - 1);
    assert_eq!(demo_started(&a), 2);
}

/// S11: a change during a computation (between two pages of its read)
/// leaves its result stale, so the next request computes again.
#[tokio::test]
async fn invalidate_during_a_computation_recomputes() {
    let ts = loaded(&small_fixture());
    let slot: Arc<Mutex<Option<Arc<InsightsCache>>>> = Arc::default();
    let fired = Arc::new(AtomicUsize::new(0));
    let hook = {
        let (slot, fired) = (slot.clone(), fired.clone());
        Arc::new(move || {
            // Only the first computation's first page break.
            if fired.fetch_add(1, Ordering::SeqCst) == 0 {
                if let Some(c) = slot.lock().unwrap().as_ref() {
                    c.invalidate();
                }
            }
        })
    };
    let cache = Arc::new(InsightsCache::with_pages(2, Some(hook)));
    *slot.lock().unwrap() = Some(cache.clone());

    let c0 = counters(&ts, &cache);
    cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c0, counters(&ts, &cache)), (1, 1, 0));
    assert!(
        fired.load(Ordering::SeqCst) >= 1,
        "the read had page breaks"
    );
    // Invalidated mid-way: computed again, once.
    let c1 = counters(&ts, &cache);
    cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c1, counters(&ts, &cache)), (1, 1, 0));
    cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c1, counters(&ts, &cache)), (1, 1, 0));
    // *slot holds the cache; drop the cycle.
    slot.lock().unwrap().take();
}

/// Minor 8: the cache holds the module set weakly, so a course update
/// frees the old set without waiting for someone to open Insights.
#[tokio::test]
async fn cache_lets_the_old_module_set_go() {
    let ts = loaded(&small_fixture());
    let cache = ts.server().insights.clone();
    cache.get(&ts.state).await.unwrap();
    let old = Arc::downgrade(&ts.state.modules.snapshot());
    assert!(old.upgrade().is_some(), "the live set is still held");

    ts.install(&with_version(&demo_files([1, 2, 1]), "1.0.1"));
    assert!(
        old.upgrade().is_none(),
        "nothing but the cache could keep the old set, and it holds it weakly"
    );

    let c0 = counters(&ts, &cache);
    let after = cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c0, counters(&ts, &cache)), (1, 1, 0));
    assert_eq!(after.courses[0].version, "1.0.1");
}

/// Review Focus 3: a reload during a computation leaves its result stale,
/// so the next request computes again against the new set.
#[tokio::test]
async fn reload_during_a_computation_recomputes() {
    let ts = Arc::new(loaded(&small_fixture()));
    let fired = Arc::new(AtomicUsize::new(0));
    let hook = {
        let (ts, fired) = (ts.clone(), fired.clone());
        Arc::new(move || {
            // Only the first computation's first page break.
            if fired.fetch_add(1, Ordering::SeqCst) == 0 {
                ts.install(&with_version(&demo_files([1, 2, 1]), "1.0.1"));
            }
        })
    };
    let cache = InsightsCache::with_pages(1, Some(hook));

    let c0 = counters(&ts, &cache);
    cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c0, counters(&ts, &cache)), (1, 1, 0));
    assert!(
        fired.load(Ordering::SeqCst) >= 1,
        "the read had page breaks"
    );
    // Reloaded mid-way: computed again, once, against the new version.
    let c1 = counters(&ts, &cache);
    let next = cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c1, counters(&ts, &cache)), (1, 1, 0));
    assert_eq!(next.courses[0].version, "1.0.1");
    cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c1, counters(&ts, &cache)), (1, 1, 0));
}

// ---------------------------------------------------------- failing loudly

#[tokio::test]
async fn ex14_unreadable_rows_are_counted() {
    let fx = small_fixture();
    let ts = loaded(&fx);
    raw_event(&ts, "bad-1", "attempt", "not json");
    // A kind from a newer binary is skipped, but not counted (S7).
    raw_event(&ts, "new-1", "some_new_kind", r#"{"x":1}"#);
    let f = ts.server().insights.get(&ts.state).await.unwrap();
    assert_eq!(f.skipped_rows, 1);
    assert_eq!(f.rows_read, fx.events.len() + 2);
    // The rest are counted.
    assert_eq!(demo_started(&f), 2);
    assert!(f.people[0].courses[DEMO].finished);
}

#[tokio::test]
async fn store_error_is_not_empty() {
    let ts = loaded(&small_fixture());
    let cache = ts.server().insights.clone();
    ts.raw()
        .execute("ALTER TABLE events RENAME TO events_gone", [])
        .unwrap();
    let c0 = counters(&ts, &cache);
    assert_eq!(
        cache.get(&ts.state).await.unwrap_err(),
        InsightsError::Failed
    );
    assert_eq!(delta(c0, counters(&ts, &cache)).1, 1);
    // The cause is logged.
    assert!(
        ts.log
            .lock()
            .unwrap()
            .iter()
            .any(|l| l.starts_with("insights: ") && l.contains("event table")),
        "{:?}",
        ts.log.lock().unwrap()
    );
    // Nothing was cached: the next request computes again, and works once
    // the table is back.
    assert_eq!(
        cache.get(&ts.state).await.unwrap_err(),
        InsightsError::Failed
    );
    assert_eq!(delta(c0, counters(&ts, &cache)).1, 2);
    ts.raw()
        .execute("ALTER TABLE events_gone RENAME TO events", [])
        .unwrap();
    let f = cache.get(&ts.state).await.unwrap();
    assert_eq!(delta(c0, counters(&ts, &cache)).1, 3);
    assert_eq!(demo_started(&f), 2);
}

/// The local app has no `lesson_opens` and no course store: Insights is
/// the server's, and says so rather than answering empty.
#[tokio::test]
async fn local_role_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let modules = Arc::new(trainer::web::SharedModules::new(Vec::new(), Vec::new()));
    let state = trainer::web::AppState::local(modules, tmp.path(), 0, None).unwrap();
    let err = gather(&state).err().expect("refused").to_string();
    assert!(err.contains("local app"), "{err}");
    // Through the cache: Failed, and no computation counted.
    let cache = InsightsCache::new();
    assert_eq!(cache.get(&state).await.unwrap_err(), InsightsError::Failed);
    assert_eq!(cache.computations(), 0);
}

// ------------------------------------------------------------- the paging

/// M12: the same facts whatever the page size, with one unreadable row
/// in the walk and more opens than a page.
#[test]
fn paged_read_equals_whole_read() {
    let mut fx = Fx::new();
    let names: Vec<String> = (0..20).map(|i| format!("p{i:02}")).collect();
    for n in &names {
        fx.learner(n);
    }
    for i in 0..5003i64 {
        let who = &names[(i % 20) as usize];
        let key = LESSONS[(i % 3) as usize];
        let ago = 40 * DAY - i * 300;
        match i % 7 {
            0 => fx.pass(who, key, 1, ago),
            1 => {
                fx.revealed(who, key, ago);
            }
            2 => {
                fx.hinted(who, key, ago);
            }
            3 => {
                fx.attempt(who, key, Blank, ago);
            }
            _ => {
                fx.attempt(who, key, Fail, ago);
            }
        }
        if fx.events.len() >= 5003 {
            break;
        }
    }
    fx.events.truncate(5003);
    for (i, n) in names.iter().enumerate().take(10) {
        fx.open(n, LESSONS[i % 3], 41 * DAY - i as i64);
    }
    fx.active_since.insert(DEMO.into(), NOW - 100 * DAY);
    // The unreadable row goes mid-walk at seq 2800: the last row of a
    // page of 7 (and of every page of 1), with rows after it, so a walk
    // that only advanced over readable rows would read it twice (M12).
    let tail = fx.events.split_off(2799);
    let ts = loaded(&fx);
    raw_event(&ts, "bad-1", "attempt", "{not json");
    ts.state.store.append_all(&tail).unwrap();
    fx.events.extend(tail);
    let bad_seq: i64 = ts
        .raw()
        .query_row("SELECT seq FROM events WHERE event_id = 'bad-1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(bad_seq, 2800);

    let mut seen = Vec::new();
    for rows in [1, 7, 2000, 10_000] {
        let (input, stats) =
            gather_with(&ts.state, ts.state.modules.snapshot(), rows, &mut || {}).unwrap();
        assert_eq!(input.rows_read, 5004, "page size {rows}");
        assert_eq!(input.skipped_rows, 1, "page size {rows}");
        assert_eq!(input.events.len(), 5003);
        assert_eq!(input.opens.len(), 10);
        let event_pages = 5004usize.div_ceil(rows);
        let open_pages = 10 / rows + 1;
        assert_eq!(stats.pages, event_pages + open_pages, "page size {rows}");
        seen.push(as_json(&facts(&input, NOW)));
    }
    assert_eq!(
        seen[0],
        as_json(&fx.facts())
            .as_object()
            .map(|o| {
                let mut o = o.clone();
                o.insert("rows_read".into(), json!(5004));
                o.insert("skipped_rows".into(), json!(1));
                Value::Object(o)
            })
            .unwrap()
    );
    for s in &seen[1..] {
        assert_eq!(s, &seen[0]);
    }
}

/// Rows appended after the walk began are left for the next one.
#[test]
fn rows_appended_during_the_walk_wait() {
    let ts = loaded(&small_fixture());
    let before = ts.state.store.max_seq_all().unwrap();
    let mut n = 0;
    let (input, _) = gather_with(&ts.state, ts.state.modules.snapshot(), 2, &mut || {
        n += 1;
        raw_event(&ts, &format!("late-{n}"), "attempt", r#"{"passed":false}"#);
    })
    .unwrap();
    assert!(n >= 2);
    assert_eq!(input.rows_read as i64, before);
    assert!(input
        .events
        .iter()
        .all(|e| !e.event_id.starts_with("late-")));
}

/// A test event deleted between pages (its tables and their events go)
/// still gives a result, with that table counted nowhere; a real table
/// still counts.
#[test]
fn deleted_test_event_mid_walk_is_harmless() {
    let mut fx = Fx::new();
    fx.learner("cara");
    let real = fx.table("ev-real", false);
    let test = fx.table("ev-test", true);
    fx.seat("cara", &test);
    for k in LESSONS {
        fx.pass(&test, k, 1, 2 * DAY);
        fx.pass(&real, k, 1, 2 * DAY);
    }
    fx.pass("cara", "L1", 1, DAY);
    fx.active_since.insert(DEMO.into(), NOW - 10 * DAY);
    let ts = loaded(&fx);

    let mut deleted = None;
    let (input, stats) = gather_with(&ts.state, ts.state.modules.snapshot(), 2, &mut || {
        if deleted.is_none() {
            deleted = Some(
                ts.server()
                    .events
                    .delete_test_event("ev-test", "u-admin")
                    .unwrap(),
            );
        }
    })
    .unwrap();
    let deleted = deleted.expect("the hook ran");
    assert_eq!(deleted.progress_events, 6);
    assert!(stats.pages > 2);
    // Some of the test table's rows were read before they went.
    assert!(input.events.iter().any(|e| e.learner_id == test));
    assert!(input.rows_read < fx.events.len());
    assert_eq!(input.tables.len(), 1, "the deleted event's table is gone");

    let f = facts(&input, NOW);
    let demo = &f.courses[0];
    assert_eq!((demo.event_play.tables, demo.event_play.events), (1, 1));
    assert_eq!(f.removed_with_events, 0);
    // The table's play is never Cara's: she started once, on her own.
    let cara = &f.people[0].courses[DEMO];
    assert!(cara.started && !cara.finished);
    assert_eq!(f.people.len(), 1);
}

/// `gather` reads event tables without closing idle events (overriding
/// M11): a read-only screen never changes an event's state.
#[test]
fn gather_closes_no_event() {
    let mut fx = Fx::new();
    fx.learner("cara");
    fx.table("ev-1", false);
    fx.active_since.insert(DEMO.into(), NOW - 10 * DAY);
    let ts = loaded(&fx);
    // A running event, idle for a long time.
    ts.raw()
        .execute(
            "UPDATE em_events SET state = 'running', created_at = ?1 WHERE id = 'ev-1'",
            params![SERVER_START],
        )
        .unwrap();
    let state = |ts: &TestServer| -> String {
        ts.raw()
            .query_row("SELECT state FROM em_events WHERE id = 'ev-1'", [], |r| {
                r.get(0)
            })
            .unwrap()
    };
    gather(&ts.state).unwrap();
    assert_eq!(state(&ts), "running");
    // The control: listing events does close it.
    ts.server().events.list().unwrap();
    assert_eq!(state(&ts), "closed");
}

/// `table_meta` leaves out an event marked deleted, even one whose tables
/// are still there (M8 of the review): nothing reads a deleted event.
#[test]
fn table_meta_leaves_out_deleted_events() {
    let mut fx = Fx::new();
    fx.table("ev-kept", false);
    fx.table("ev-gone", true);
    fx.active_since.insert(DEMO.into(), NOW - 10 * DAY);
    let ts = loaded(&fx);
    let ids = |ts: &TestServer| -> Vec<String> {
        ts.server()
            .events
            .table_meta()
            .unwrap()
            .0
            .into_iter()
            .map(|t| t.event_id)
            .collect()
    };
    assert_eq!(ids(&ts), ["ev-kept", "ev-gone"]);
    // Marked deleted, its em_teams row left in place.
    ts.raw()
        .execute(
            "INSERT INTO em_deleted_events (event_id, at, actor_user_id, data_json) \
             VALUES ('ev-gone', ?1, 'u-admin', '{}')",
            params![NOW],
        )
        .unwrap();
    let teams: i64 = ts
        .raw()
        .query_row(
            "SELECT COUNT(*) FROM em_teams WHERE event_id = 'ev-gone'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(teams, 1);
    assert_eq!(ids(&ts), ["ev-kept"]);
}

/// An event whose settings can't be read is skipped and counted, never
/// fatal (§3.8): its tables count as tests, so nowhere, and the count is
/// of events, not tables. A store error still fails (the other test).
#[tokio::test]
async fn unreadable_event_settings_are_counted_not_fatal() {
    let build = |with_new: bool| {
        let mut fx = Fx::new();
        fx.learner("cara");
        let ok = fx.table("ev-ok", false);
        fx.pass(&ok, "L1", 1, 2 * DAY);
        if with_new {
            let a = fx.table("ev-new", false);
            let b = fx.table("ev-new", false);
            fx.pass(&a, "L1", 1, 2 * DAY);
            fx.pass(&b, "L2", 1, 2 * DAY);
        }
        fx.pass("cara", "L1", 1, DAY);
        fx.active_since.insert(DEMO.into(), NOW - 10 * DAY);
        fx
    };
    let ts = loaded(&build(true));
    ts.raw()
        .execute(
            "UPDATE em_events SET settings_json = 'not json' WHERE id = 'ev-new'",
            [],
        )
        .unwrap();
    let (meta, unreadable) = ts.server().events.table_meta().unwrap();
    assert_eq!(unreadable, 1, "one event, two tables");
    let new: Vec<_> = meta.iter().filter(|t| t.event_id == "ev-new").collect();
    assert_eq!(new.len(), 2);
    assert!(new.iter().all(|t| t.test));

    let f = ts.server().insights.get(&ts.state).await.unwrap();
    assert_eq!(f.skipped_rows, 1);
    let demo = &f.courses[0];
    assert_eq!((demo.event_play.tables, demo.event_play.events), (1, 1));
    // Nobody's facts differ from the same fixture without ev-new.
    let control = loaded(&build(false));
    let g = control.server().insights.get(&control.state).await.unwrap();
    assert_eq!(g.skipped_rows, 0);
    assert_eq!(as_json(&f)["people"], as_json(&g)["people"]);
}
