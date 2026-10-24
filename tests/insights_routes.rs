//! Plan 2g Task 7: the Insights routes, their CSV and its `cm_log` entry
//! (spec §3.2, §3.7, D2, D3 and examples 7, 8, 10, 13, 14 and 19).
//!
//! Server role, on [`TestServer`] (an importing library and a manual
//! clock), with the shared fixture written into the real stores by
//! [`Fx::load`]. Requests go through the real router, as `ada` (an admin)
//! unless a test says otherwise.

#[path = "support/zips.rs"]
mod zips;

#[path = "support/insights.rs"]
mod insights;

use std::collections::HashSet;

use axum::http::{Method, StatusCode};
use insights::*;
use rusqlite::params;
use serde_json::{json, Value};
use trainer::courses::assign::{self, Status};
use trainer::courses::targets::Target;
use trainer::courses::visibility::{Mode, Visibility};

/// The fixed 500 message (`api::INTERNAL_FAILURE`).
const INTERNAL_FAILURE: &str = "Something went wrong on the server";
const PEOPLE: &str = "/api/manage/insights/people";
const COURSES: &str = "/api/manage/insights/courses";
const REFRESH: &str = "/api/manage/insights/refresh";

fn loaded(fx: &Fx) -> TestServer {
    let ts = TestServer::new();
    fx.load(&ts);
    ts
}

/// The fixture loaded, and a session for `ada`.
fn full() -> (Fx, TestServer, String) {
    let fx = full_fixture();
    let ts = loaded(&fx);
    let ada = ts.cookie(&user_id("ada"));
    (fx, ts, ada)
}

async fn ok_json(ts: &TestServer, path: &str, cookie: &str) -> Value {
    let r = ts.get(path, cookie).await;
    assert_eq!(r.status, StatusCode::OK, "{path}: {}", r.text());
    r.json()
}

async fn ok_csv(ts: &TestServer, path: &str, cookie: &str) -> String {
    let r = ts.get(path, cookie).await;
    assert_eq!(r.status, StatusCode::OK, "{path}: {}", r.text());
    assert_eq!(
        r.header("content-type").as_deref(),
        Some("text/csv; charset=utf-8"),
        "{path}"
    );
    r.text()
}

fn usernames(people: &Value) -> Vec<String> {
    people["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["username"].as_str().unwrap().to_string())
        .collect()
}

fn demo_row(courses: &Value) -> Value {
    courses["courses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == DEMO)
        .cloned()
        .expect("demo is listed")
}

/// The CSV's records, split on CRLF, the trailing empty one dropped.
fn records(csv: &str) -> Vec<&str> {
    let mut v: Vec<&str> = csv.split("\r\n").collect();
    assert_eq!(v.pop(), Some(""), "the CSV ends with CRLF: {csv:?}");
    v
}

/// How many fields `record` has, quotes respected (RFC 4180).
fn width(record: &str) -> usize {
    let mut quoted = false;
    let mut n = 1;
    for ch in record.chars() {
        match ch {
            '"' => quoted = !quoted,
            ',' if !quoted => n += 1,
            _ => {}
        }
    }
    n
}

/// `record`'s fields, unquoted (RFC 4180: `""` inside quotes is `"`).
fn fields(record: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut chars = record.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                out.last_mut().unwrap().push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            c => out.last_mut().unwrap().push(c),
        }
    }
    out
}

/// Every record of `csv` has its header's width: one rectangular table.
fn assert_rectangular(csv: &str, what: &str) {
    let r = records(csv);
    assert!(!r.is_empty(), "{what}: no header");
    assert!(
        r.iter().all(|x| !x.is_empty()),
        "{what}: a blank line: {csv:?}"
    );
    let w = width(r[0]);
    for x in &r {
        assert_eq!(width(x), w, "{what}: {x:?} in {csv}");
    }
}

/// `cm_log` rows of `action` written since `before` rows.
fn new_rows(ts: &TestServer, before: usize) -> Vec<LogRow> {
    ts.cm_log().split_off(before)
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

/// Every object key anywhere in `v`.
fn keys(v: &Value, out: &mut HashSet<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                out.insert(k.clone());
                keys(x, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|x| keys(x, out)),
        _ => {}
    }
}

// ------------------------------------------------------------ the examples

/// Example 7: `sync-smoke` (disabled, one synced pass) counts nowhere by
/// default; with Include disabled it is in People and in demo's Started.
#[tokio::test]
async fn ex7_disabled_toggle() {
    let (_, ts, ada) = full();
    let people = ok_json(&ts, PEOPLE, &ada).await;
    assert!(!usernames(&people).contains(&"sync-smoke".to_string()));
    let with = ok_json(&ts, &format!("{PEOPLE}?include_disabled=true"), &ada).await;
    assert!(usernames(&with).contains(&"sync-smoke".to_string()));
    // Anything but `true` is false.
    let not = ok_json(&ts, &format!("{PEOPLE}?include_disabled=1"), &ada).await;
    assert!(!usernames(&not).contains(&"sync-smoke".to_string()));

    let started = |v: &Value| demo_row(v)["started"].as_u64().unwrap();
    let courses = ok_json(&ts, COURSES, &ada).await;
    let courses_with = ok_json(&ts, &format!("{COURSES}?include_disabled=true"), &ada).await;
    assert_eq!(started(&courses_with), started(&courses) + 1);
    // Ana, Ben, Eve, Gus, Hana, Hal and Mal (staff and tables left out).
    assert_eq!(started(&courses), 7);

    let csv = ok_csv(&ts, &format!("{PEOPLE}?format=csv"), &ada).await;
    assert!(!csv.contains("sync-smoke"), "{csv}");
    let csv = ok_csv(
        &ts,
        &format!("{PEOPLE}?include_disabled=true&format=csv"),
        &ada,
    )
    .await;
    assert!(csv.contains("sync-smoke"), "{csv}");
}

/// Example 8: no learner text in any route, as JSON or CSV, with or
/// without the flags; the reasons are labels only.
#[tokio::test]
async fn ex8_no_sentinel_in_any_response() {
    let (_, ts, ada) = full();
    let gets = insights_gets();
    assert!(gets.len() >= 56, "{}", gets.len());
    for path in &gets {
        let r = ts.get(path, &ada).await;
        assert_eq!(r.status, StatusCode::OK, "{path}: {}", r.text());
        let body = r.text();
        if path.contains("format=csv") {
            assert_rectangular(&body, path);
        }
        assert!(!body.contains("ZEBRA"), "{path}: {body}");
        assert!(!body.contains("Goal X"), "{path}: {body}");
    }
    let r = ts.send(Method::POST, REFRESH, Some(&ada), None).await;
    assert!(!r.text().contains("ZEBRA"));
    let l2 = ok_json(&ts, &format!("{COURSES}/{DEMO}/lessons/L2"), &ada).await;
    let labels: HashSet<&str> = l2["reasons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["label"].as_str().unwrap())
        .collect();
    for want in [
        "Wrong answer",
        "A line differs from the expected file",
        "Extra or wrong rows",
        "Code crashed",
    ] {
        assert!(labels.contains(want), "{want}: {labels:?}");
    }
    let l3 = ok_json(&ts, &format!("{COURSES}/{DEMO}/lessons/L3"), &ada).await;
    assert_eq!(l3["reasons"][0]["label"], "Other (check message)", "{l3}");
}

/// Example 10: a hidden course is listed with its tag and its full
/// numbers; a removed one is in no response, and counted in the note.
#[tokio::test]
async fn ex10_hidden_and_removed() {
    let open_fx = full_fixture();
    let open = loaded(&open_fx);
    let open_ada = open.cookie(&user_id("ada"));
    let mut fx = full_fixture();
    fx.hide(
        DEMO,
        Some(Visibility {
            mode: Mode::Only(vec![Target::Group("grp-hidden".into())]),
        }),
    );
    let ts = loaded(&fx);
    let ada = ts.cookie(&user_id("ada"));

    let shown = ok_json(&open, COURSES, &open_ada).await;
    let hidden = ok_json(&ts, COURSES, &ada).await;
    let mut row = demo_row(&hidden);
    assert_eq!(row["visibility"], "only 1 group", "{row}");
    assert_eq!(demo_row(&shown)["visibility"], Value::Null);
    row["visibility"] = Value::Null;
    assert_eq!(row, demo_row(&shown), "the same numbers, hidden or not");
    assert_eq!(hidden["removed_courses"], 1, "{hidden}");
    let csv = ok_csv(&ts, &format!("{COURSES}?format=csv"), &ada).await;
    assert!(csv.contains(",only 1 group,"), "{csv}");

    for path in insights_gets() {
        let body = ts.get(&path, &ada).await.text();
        assert!(!body.contains(RETIRED), "{path}: {body}");
    }
    let r = ts.get(&format!("{COURSES}/{RETIRED}"), &ada).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// Example 13: a formula display name exports as text, quoted.
#[tokio::test]
async fn ex13_csv_injection() {
    let (_, ts, ada) = full();
    let csv = ok_csv(&ts, &format!("{PEOPLE}?format=csv"), &ada).await;
    let mal = records(&csv)
        .into_iter()
        .find(|r| r.contains(",mal,"))
        .expect("mal's row");
    assert!(mal.starts_with(r#""'=HYPERLINK(""x"")",mal,"#), "{mal}");
    // No field of any CSV, every lesson part included, starts with a
    // formula character once unquoted, unless it is guarded with `'`.
    let mut checked = 0;
    for path in insights_gets().iter().filter(|p| p.contains("format=csv")) {
        let csv = ok_csv(&ts, path, &ada).await;
        for record in records(&csv) {
            for f in fields(record) {
                assert!(
                    !f.starts_with(['=', '+', '-', '@', '\t', '\r']),
                    "{path}: unguarded {f:?} in {record:?}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 1000, "{checked}");
    let stuck = ok_csv(
        &ts,
        &format!("{COURSES}/{DEMO}/lessons/L1?format=csv&part=stuck"),
        &ada,
    )
    .await;
    assert!(
        records(&stuck)
            .iter()
            .any(|r| r.starts_with(r#""'=HYPERLINK(""x"")",mal,"#)),
        "{stuck}"
    );
}

/// Example 14, a store error: every GET answers 500 with the fixed
/// message, as JSON and CSV, never an empty table, and no export is
/// logged.
#[tokio::test]
async fn ex14_store_error_is_500() {
    let (_, ts, ada) = full();
    ts.raw()
        .execute("ALTER TABLE events RENAME TO events_gone", [])
        .unwrap();
    let before = ts.cm_log().len();
    for path in insights_gets() {
        let r = ts.get(&path, &ada).await;
        assert_eq!(r.status, StatusCode::INTERNAL_SERVER_ERROR, "{path}");
        assert_eq!(r.json(), json!({"error": INTERNAL_FAILURE}), "{path}");
    }
    let rows = new_rows(&ts, before);
    assert!(rows.iter().all(|r| r.0 != "insights_export"), "{rows:#?}");
}

/// Example 14, an unreadable row: every view says one row was skipped.
#[tokio::test]
async fn ex14_unreadable_row_is_counted_on_every_view() {
    let (_, ts, ada) = full();
    raw_event(&ts, "bad-1", "attempt", "not json");
    let mut seen = 0;
    for path in insights_gets().iter().filter(|p| !p.contains("format=csv")) {
        let v = ok_json(&ts, path, &ada).await;
        assert_eq!(v["meta"]["skipped_rows"], 1, "{path}: {v}");
        seen += 1;
    }
    assert_eq!(seen, 28);
}

/// An unreadable event setting is skipped and counted, not a 500 (§3.8).
#[tokio::test]
async fn unreadable_event_settings_are_skipped_not_500() {
    let (_, ts, ada) = full();
    ts.raw()
        .execute(
            "UPDATE em_events SET settings_json = 'not json' WHERE id = 'ev-test'",
            [],
        )
        .unwrap();
    for path in insights_gets() {
        if path.contains("format=csv") {
            ok_csv(&ts, &path, &ada).await;
        } else {
            let v = ok_json(&ts, &path, &ada).await;
            assert_eq!(v["meta"]["skipped_rows"], 1, "{path}: {v}");
        }
    }
}

/// Example 19 and D3: the People CSV writes one `cm_log` row, before the
/// body, naming the table, the filters and the row count, never a name;
/// JSON GETs write none.
#[tokio::test]
async fn ex19_csv_export_logged() {
    let (fx, ts, ada) = full();
    let before = ts.cm_log().len();
    for path in insights_gets().iter().filter(|p| !p.contains("format=csv")) {
        ok_json(&ts, path, &ada).await;
    }
    assert_eq!(new_rows(&ts, before), vec![], "JSON GETs log nothing");

    let csv = ok_csv(
        &ts,
        &format!("{PEOPLE}?course={DEMO}&include_staff=true&format=csv"),
        &ada,
    )
    .await;
    let rows = new_rows(&ts, before);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    let (action, actor, course, outcome, data) = &rows[0];
    assert_eq!(action, "insights_export");
    assert_eq!(actor.as_deref(), Some(user_id("ada").as_str()));
    assert_eq!(course.as_deref(), Some(DEMO));
    assert_eq!(outcome, "ok");
    assert_eq!(data["table"], "people");
    assert_eq!(
        data["filters"],
        json!({"include_disabled": false, "include_staff": true, "course": DEMO})
    );
    let lines = records(&csv).len() - 1;
    assert!(lines >= 8, "{csv}");
    assert_eq!(data["rows"], lines, "{data}");
    let text = data.to_string();
    for u in &fx.users {
        assert!(!text.contains(&u.username), "{}: {text}", u.username);
        assert!(
            !text.contains(&u.display_name),
            "{}: {text}",
            u.display_name
        );
    }
    // Every table's CSV is logged under its own name.
    for (path, table) in [
        (COURSES.to_string(), "courses"),
        (format!("{COURSES}/{DEMO}"), "funnel"),
        (format!("{COURSES}/{DEMO}/lessons/L2"), "lesson-figures"),
        (
            format!("{COURSES}/{DEMO}/lessons/L2?part=figures"),
            "lesson-figures",
        ),
        (
            format!("{COURSES}/{DEMO}/lessons/L2?part=reasons"),
            "lesson-reasons",
        ),
        (
            format!("{COURSES}/{DEMO}/lessons/L2?part=stuck"),
            "lesson-stuck",
        ),
    ] {
        let n = ts.cm_log().len();
        let r = ts.get(&with_query(&path, "format=csv"), &ada).await;
        assert_eq!(r.status, StatusCode::OK);
        assert_eq!(
            r.header("content-disposition").as_deref(),
            Some(format!("attachment; filename=\"insights-{table}.csv\"").as_str())
        );
        let rows = new_rows(&ts, n);
        assert_eq!(rows.len(), 1, "{table}: {rows:#?}");
        assert_eq!(rows[0].4["table"], table);
        // No name in any part's log row, and the count is the data rows.
        assert_eq!(rows[0].4["rows"], records(&r.text()).len() - 1, "{table}");
        let text = rows[0].4.to_string();
        for u in &fx.users {
            assert!(!text.contains(&u.username), "{table}: {text}");
        }
        let course = (table != "courses").then_some(DEMO);
        assert_eq!(rows[0].2.as_deref(), course, "{table}");
    }
}

/// D3: an export whose log row can't be written is refused, and nothing
/// of the table is sent. JSON still works.
#[tokio::test]
async fn export_unlogged_is_refused() {
    let (_, ts, ada) = full();
    ts.raw()
        .execute_batch(
            "CREATE TRIGGER no_log BEFORE INSERT ON cm_log \
             BEGIN SELECT RAISE(ABORT, 'no log'); END;",
        )
        .unwrap();
    let r = ts.get(&format!("{PEOPLE}?format=csv"), &ada).await;
    assert_eq!(r.status, StatusCode::INTERNAL_SERVER_ERROR, "{}", r.text());
    assert_eq!(r.json(), json!({"error": INTERNAL_FAILURE}));
    assert_ne!(
        r.header("content-type").as_deref(),
        Some("text/csv; charset=utf-8")
    );
    ok_json(&ts, PEOPLE, &ada).await;
}

#[tokio::test]
async fn unknown_course_and_lesson_404() {
    let (_, ts, ada) = full();
    let before = ts.cm_log().len();
    for (path, message) in [
        (format!("{COURSES}/nope"), r#"no course "nope""#),
        (format!("{COURSES}/nope/lessons/L1"), r#"no course "nope""#),
        (
            format!("{COURSES}/{DEMO}/lessons/L9"),
            r#"no lesson "L9" in course "demo""#,
        ),
        (format!("{PEOPLE}?course=nope"), r#"no course "nope""#),
        // A removed course has no lessons to show either (example 10).
        (
            format!("{COURSES}/{RETIRED}/lessons/x"),
            r#"no course "retired-course""#,
        ),
    ] {
        for p in [path.clone(), with_query(&path, "format=csv")] {
            let r = ts.get(&p, &ada).await;
            assert_eq!(r.status, StatusCode::NOT_FOUND, "{p}");
            assert_eq!(r.json(), json!({"error": message}), "{p}");
        }
    }
    assert_eq!(new_rows(&ts, before), vec![], "a 404 exports nothing");
}

/// An unknown `format` is refused rather than guessed.
#[tokio::test]
async fn unknown_format_is_400() {
    let (_, ts, ada) = full();
    let r = ts.get(&format!("{PEOPLE}?format=xlsx"), &ada).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST, "{}", r.text());
    let r = ts.get(&format!("{PEOPLE}?format=json"), &ada).await;
    assert_eq!(r.status, StatusCode::OK);
}

/// No JSON body holds an event's `detail`, a device, an event id or raw
/// failures.
#[tokio::test]
async fn responses_carry_no_detail() {
    let (_, ts, ada) = full();
    let mut all = HashSet::new();
    for path in insights_gets().iter().filter(|p| !p.contains("format=csv")) {
        keys(&ok_json(&ts, path, &ada).await, &mut all);
    }
    keys(
        &ts.send(Method::POST, REFRESH, Some(&ada), None)
            .await
            .json(),
        &mut all,
    );
    for bad in ["detail", "device_id", "event_id", "failures"] {
        assert!(!all.contains(bad), "{bad} in {all:?}");
    }
    // The walk saw real content.
    assert!(
        all.contains("stuck_on") && all.contains("reasons"),
        "{all:?}"
    );
}

// ------------------------------------------------------------- refresh

/// Refresh recomputes at once, is logged, and is refused within 30 s with
/// `Retry-After` (and only `error` in the body).
#[tokio::test]
async fn refresh_logged_and_limited() {
    let (_, ts, ada) = full();
    let cache = ts.server().insights.clone();
    ok_json(&ts, COURSES, &ada).await;
    let c0 = cache.computations();
    let before = ts.cm_log().len();
    let r = ts.send(Method::POST, REFRESH, Some(&ada), None).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    assert_eq!(r.json(), json!({"computed_at": NOW}));
    assert_eq!(cache.computations() - c0, 1);
    let rows = new_rows(&ts, before);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0].0, "insights_refresh");
    assert_eq!(rows[0].1.as_deref(), Some(user_id("ada").as_str()));
    assert_eq!(rows[0].2, None);
    assert_eq!(rows[0].3, "ok");
    assert_eq!(rows[0].4, json!({}));

    ts.advance(10);
    let r = ts.send(Method::POST, REFRESH, Some(&ada), None).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(r.header("retry-after").as_deref(), Some("20"));
    let body = r.json();
    let fields: Vec<&String> = body.as_object().unwrap().keys().collect();
    assert_eq!(fields, ["error"], "{body}");
    assert_eq!(cache.computations() - c0, 1);

    ts.advance(20);
    let r = ts.send(Method::POST, REFRESH, Some(&ada), None).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    assert_eq!(r.json(), json!({"computed_at": NOW + 30}));
}

// ----------------------------------------------------------- the CSV shape

#[tokio::test]
async fn csv_headers_and_cells() {
    let (_, ts, ada) = full();
    let courses = ok_csv(&ts, &format!("{COURSES}?format=csv"), &ada).await;
    let c = records(&courses);
    assert_eq!(
        c[0],
        "id,title,visibility,started,finished,completion_n,completion_d,completion_pct,\
         median_finish_secs,active_7d,active_30d,stopped,event_play_tables,event_play_events"
    );
    // Seven started, one finished (a whole per cent, no median under three
    // finishers); five active in 7 days, seven in 30; Hal Stopped; one
    // real table in one event.
    assert_eq!(c[1], "demo,Demo Course,,7,1,1,7,14,,5,7,1,1,1", "{courses}");

    let funnel = ok_csv(&ts, &format!("{COURSES}/{DEMO}?format=csv"), &ada).await;
    let f = records(&funnel);
    assert_eq!(
        f[0],
        "chapter_title,key,title,passed_n,passed_d,passed_pct,stuck,stall"
    );
    assert_eq!(f.len(), 4, "{funnel}");
    assert!(f[1].starts_with("Start,L1,Lesson L1,"), "{funnel}");

    // L3's passer (Hana) has attempts without a revision too.
    let l3 = ok_csv(
        &ts,
        &format!("{COURSES}/{DEMO}/lessons/L3?format=csv"),
        &ada,
    )
    .await;
    assert!(l3.contains(",attempts_before_pass_median (approximate),"));

    let people = ok_csv(&ts, &format!("{PEOPLE}?format=csv"), &ada).await;
    let p = records(&people);
    assert_eq!(
        p[0],
        "display_name,username,started,finished,stopped,last_active,stuck_on,\
         assignment_course,assignment_status,assignment_done,assignment_total,due_on,due"
    );
    assert!(!p[0].contains("overdue"));
    let ana = p.iter().find(|r| r.starts_with("Ana,ana,")).unwrap();
    assert!(ana.ends_with(",demo,done,3,3,2026-10-30,false"), "{ana}");
    let ivy = p.iter().find(|r| r.starts_with("Ivy,ivy,")).unwrap();
    assert_eq!(*ivy, "Ivy,ivy,0,0,,,,demo,not_started,0,3,2026-10-30,true");
    let eve = p.iter().find(|r| r.starts_with("Eve,eve,")).unwrap();
    assert!(eve.ends_with(",demo/L2,,,,,,"), "{eve}");
    let hal = p.iter().find(|r| r.starts_with("Hal,hal,")).unwrap();
    assert!(hal.starts_with("Hal,hal,1,0,demo,"), "{hal}");
}

// ------------------------------------------------- the cache invalidation

/// Review Focus 1: a person disabled, or made staff, while Insights is
/// cached is left out of the very next People request.
#[tokio::test]
async fn user_change_invalidates_the_cache() {
    let (_, ts, ada) = full();
    let cache = ts.server().insights.clone();
    assert!(usernames(&ok_json(&ts, PEOPLE, &ada).await).contains(&"eve".into()));
    let c0 = cache.computations();
    // Cached: no computation.
    ok_json(&ts, PEOPLE, &ada).await;
    assert_eq!(cache.computations(), c0);

    let r = ts
        .send(
            Method::PATCH,
            &format!("/api/admin/users/{}", user_id("eve")),
            Some(&ada),
            Some(json!({"disabled": true})),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    let people = ok_json(&ts, PEOPLE, &ada).await;
    assert!(!usernames(&people).contains(&"eve".into()));
    assert_eq!(cache.computations() - c0, 1);

    let r = ts
        .send(
            Method::PATCH,
            &format!("/api/admin/users/{}", user_id("ben")),
            Some(&ada),
            Some(json!({"roles": ["learner", "facilitator"]})),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    let people = ok_json(&ts, PEOPLE, &ada).await;
    assert!(!usernames(&people).contains(&"ben".into()));
    assert_eq!(cache.computations() - c0, 2);

    let r = ts
        .send(
            Method::POST,
            "/api/admin/users",
            Some(&ada),
            Some(json!({"username": "newbie"})),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text());
    let people = ok_json(&ts, PEOPLE, &ada).await;
    assert!(usernames(&people).contains(&"newbie".into()));
    assert_eq!(cache.computations() - c0, 3);
}

fn assignments_of(people: &Value, who: &str) -> Vec<Value> {
    people["people"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["username"] == who)
        .unwrap_or_else(|| panic!("{who} in {people}"))["assignments"]
        .as_array()
        .unwrap()
        .clone()
}

#[tokio::test]
async fn assignment_change_invalidates_the_cache() {
    let (_, ts, ada) = full();
    let cache = ts.server().insights.clone();
    assert_eq!(
        assignments_of(&ok_json(&ts, PEOPLE, &ada).await, "eve"),
        Vec::<Value>::new()
    );
    let c0 = cache.computations();

    let r = ts
        .send(
            Method::POST,
            "/api/manage/assignments",
            Some(&ada),
            Some(json!({"course": DEMO, "targets": [{"user": user_id("eve")}]})),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text());
    let id = r.json()["assignments"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let a = assignments_of(&ok_json(&ts, PEOPLE, &ada).await, "eve");
    assert_eq!(a.len(), 1);
    assert_eq!(a[0]["due_on"], Value::Null);
    assert_eq!(cache.computations() - c0, 1);

    let path = format!("/api/manage/assignments/{id}");
    let r = ts
        .send(
            Method::PATCH,
            &path,
            Some(&ada),
            Some(json!({"due_on": "2026-12-01"})),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    let a = assignments_of(&ok_json(&ts, PEOPLE, &ada).await, "eve");
    assert_eq!(a[0]["due_on"], "2026-12-01");
    assert_eq!(cache.computations() - c0, 2);

    let r = ts.send(Method::DELETE, &path, Some(&ada), None).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    assert_eq!(
        assignments_of(&ok_json(&ts, PEOPLE, &ada).await, "eve"),
        Vec::<Value>::new()
    );
    assert_eq!(cache.computations() - c0, 3);
}

/// The other changes the module set's pointer doesn't show: a group's
/// members, a removed group, a course's visibility and a deleted test
/// event.
#[tokio::test]
async fn group_visibility_and_test_event_changes_invalidate_the_cache() {
    let (_, ts, ada) = full();
    let fay = ts.cookie(&user_id("fay"));
    let cache = ts.server().insights.clone();
    let r = ts
        .send(
            Method::POST,
            "/api/manage/groups",
            Some(&ada),
            Some(json!({"name": "Readers"})),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text());
    let g = r.json()["id"].as_str().unwrap().to_string();
    let r = ts
        .send(
            Method::POST,
            "/api/manage/assignments",
            Some(&ada),
            Some(json!({"course": DEMO, "targets": [{"group": g}]})),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text());
    let a = r.json()["assignments"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        assignments_of(&ok_json(&ts, PEOPLE, &ada).await, "mal"),
        Vec::<Value>::new()
    );
    let mut c = cache.computations();
    let mut step = |what: &str| {
        let now = cache.computations();
        assert_eq!(now - c, 1, "{what}");
        c = now;
    };

    // A member joins the assigned group.
    let r = ts
        .send(
            Method::PATCH,
            &format!("/api/manage/groups/{g}"),
            Some(&ada),
            Some(json!({"add": [user_id("mal")]})),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    assert_eq!(
        assignments_of(&ok_json(&ts, PEOPLE, &ada).await, "mal").len(),
        1
    );
    step("group change");

    // The group goes (its assignment first).
    let r = ts
        .send(
            Method::DELETE,
            &format!("/api/manage/assignments/{a}"),
            Some(&ada),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    ok_json(&ts, PEOPLE, &ada).await;
    step("unassign");
    let r = ts
        .send(
            Method::DELETE,
            &format!("/api/manage/groups/{g}"),
            Some(&ada),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    ok_json(&ts, PEOPLE, &ada).await;
    step("group remove");

    // Demo is hidden from Hal.
    let r = ts
        .send(
            Method::PUT,
            &format!("/api/manage/courses/{DEMO}/visibility"),
            Some(&ada),
            Some(json!({"mode": "except", "targets": [{"user": user_id("hal")}]})),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    let courses = ok_json(&ts, COURSES, &ada).await;
    assert_eq!(demo_row(&courses)["visibility"], "except 1 person");
    step("visibility");

    // The test event is deleted.
    let r = ts
        .send(
            Method::DELETE,
            "/api/facilitator/events/ev-test",
            Some(&fay),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    ok_json(&ts, COURSES, &ada).await;
    step("test event deleted");
}

// ------------------------------------------- one rule with assign::progress

/// B5: the People view's assignment status, done and total are exactly
/// what `assign::progress` gives for the same person and assignment:
/// not started, in progress (via a linked laptop), done and chapters
/// missing.
#[tokio::test]
async fn assignment_status_matches_assign_progress() {
    let mut fx = full_fixture();
    fx.assign(DEMO, Some(&["99-gone"]), &["hal"], None);
    fx.assign(DEMO, Some(&["01-start"]), &["hana"], None);
    let ts = loaded(&fx);
    let facts = ts.server().insights.get(&ts.state).await.unwrap();
    let mut statuses = HashSet::new();
    let mut compared = 0;
    for a in ts.courses.assignments(None).unwrap() {
        let progress = assign::progress(&ts.state, &a)
            .unwrap()
            .expect("demo is loaded");
        assert!(!progress.is_empty(), "{a:?}");
        for p in progress {
            let person = facts
                .people
                .iter()
                .find(|x| x.user_id == p.user)
                .expect("a person");
            let fact = person
                .assignments
                .iter()
                .find(|f| f.assignment_id == a.id)
                .unwrap_or_else(|| panic!("{} has {}", p.user, a.id));
            assert_eq!(
                (fact.status, fact.done, fact.total),
                (p.status, p.done, p.total),
                "{} on {}",
                p.user,
                a.id
            );
            statuses.insert(format!("{:?}", p.status));
            compared += 1;
        }
    }
    assert_eq!(compared, 5);
    for s in [
        Status::NotStarted,
        Status::InProgress,
        Status::Done,
        Status::ChaptersMissing,
    ] {
        assert!(statuses.contains(&format!("{s:?}")), "{s:?}: {statuses:?}");
    }
}

/// The attempts header says "approximate" only while an attempt without a
/// revision contributes.
#[tokio::test]
async fn lesson_csv_header_is_exact_when_every_attempt_has_a_revision() {
    let mut fx = Fx::new();
    fx.user("ada", &[trainer::accounts::UserRole::Admin]);
    fx.learner("kim");
    fx.attempt_rev("kim", "L1", Fail, json!(1), 2 * DAY);
    fx.attempt_rev("kim", "L1", Pass, json!(1), DAY);
    fx.pass_only("kim", "L1", 1, DAY);
    let ts = loaded(&fx);
    let ada = ts.cookie(&user_id("ada"));
    let csv = ok_csv(
        &ts,
        &format!("{COURSES}/{DEMO}/lessons/L1?format=csv"),
        &ada,
    )
    .await;
    let header = records(&csv)[0];
    assert!(header.contains(",attempts_before_pass_median,"), "{csv}");
    assert!(!header.contains("approximate"), "{csv}");
    assert!(
        records(&csv)[1].starts_with("demo,L1,Lesson L1,1,,1,1,"),
        "{csv}"
    );
}

/// Ruling on concern 1: a lesson's CSV is one rectangular table per file,
/// `?part=figures|reasons|stuck`, figures by default.
#[tokio::test]
async fn lesson_csv_is_one_table_per_part() {
    let (_, ts, ada) = full();
    let base = format!("{COURSES}/{DEMO}/lessons/L2?format=csv");
    let figures = ok_csv(&ts, &format!("{base}&part=figures"), &ada).await;
    let f = records(&figures);
    assert_eq!(
        f[0],
        "course_id,key,title,revision,revision_since,pass_rate_n,pass_rate_d,pass_rate_pct,\
         attempts_before_pass_median (approximate),first_time_n,first_time_d,first_time_pct,\
         hint_rate_n,hint_rate_d,hint_rate_pct,reveal_rate_n,reveal_rate_d,reveal_rate_pct,\
         needed_answer_n,needed_answer_d,needed_answer_pct,median_time_secs,timed_from_open,\
         timed_from_first_event"
    );
    assert_eq!(f.len(), 2, "one row of figures: {figures}");
    assert_eq!(width(f[1]), 24);
    assert_rectangular(&figures, "figures");

    // No part is the figures, byte for byte.
    assert_eq!(ok_csv(&ts, &base, &ada).await, figures);

    let reasons = ok_csv(&ts, &format!("{base}&part=reasons"), &ada).await;
    let r = records(&reasons);
    assert_eq!(r[0], "reason,attempts,people");
    assert!(r.len() >= 5, "{reasons}");
    assert!(r.contains(&"Wrong answer,1,1"), "{reasons}");
    assert_rectangular(&reasons, "reasons");

    let stuck = ok_csv(&ts, &format!("{base}&part=stuck"), &ada).await;
    let s = records(&stuck);
    assert_eq!(s[0], "display_name,username,since");
    assert_eq!(s.len(), 2, "{stuck}");
    assert!(
        regex::Regex::new(r"^Eve,eve,\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$")
            .unwrap()
            .is_match(s[1]),
        "{stuck}"
    );
    assert_rectangular(&stuck, "stuck");

    for part in LESSON_PARTS {
        let r = ts.get(&format!("{base}&part={part}"), &ada).await;
        assert_eq!(
            r.header("content-disposition").as_deref(),
            Some(format!("attachment; filename=\"insights-lesson-{part}.csv\"").as_str())
        );
    }

    // An unknown part is refused, and exports nothing.
    let before = ts.cm_log().len();
    for p in [format!("{base}&part=all"), format!("{base}&part=")] {
        let r = ts.get(&p, &ada).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{p}: {}", r.text());
        assert_eq!(
            r.json(),
            json!({"error": "part is figures (the default), reasons or stuck"})
        );
    }
    assert_eq!(new_rows(&ts, before), vec![]);
}

/// §3.1 (Alex): facilitators see every course in Insights, whatever
/// `--facilitator-course-scope` says. Under `own`, a facilitator who
/// imported nothing still sees demo, its funnel and its lessons.
#[tokio::test]
async fn facilitator_under_own_scope_sees_every_course() {
    let fx = full_fixture();
    let ts = TestServer::with_options(None, trainer::courses::policy::FacilitatorScope::Own);
    fx.load(&ts);
    // Demo was imported by someone else; Fay imported nothing.
    let demo = ts.courses.course(DEMO).unwrap().unwrap();
    assert_ne!(demo.imported_by.as_deref(), Some(user_id("fay").as_str()));
    let fay = ts.cookie(&user_id("fay"));
    let courses = ok_json(&ts, COURSES, &fay).await;
    assert_eq!(demo_row(&courses)["started"], 7);
    ok_json(&ts, &format!("{COURSES}/{DEMO}"), &fay).await;
    for k in LESSONS {
        ok_json(&ts, &format!("{COURSES}/{DEMO}/lessons/{k}"), &fay).await;
    }
    ok_csv(&ts, &format!("{PEOPLE}?course={DEMO}&format=csv"), &fay).await;
}

/// Review Focus 5: exports are logged against their course (ex19), but the
/// course page's history shows course changes, so a run of CSV downloads
/// can't push activations out of its newest 50 rows.
#[tokio::test]
async fn insights_exports_stay_out_of_course_history() {
    let (_fx, ts, ada) = full();
    fn row(action: &str) -> trainer::courses::LogEntry<'_> {
        trainer::courses::LogEntry {
            actor: None,
            action,
            course_id: Some(DEMO),
            source_id: None,
            outcome: "ok",
            data: json!({}),
        }
    }
    for _ in 0..60 {
        ts.courses.append_log(&row("activate")).unwrap();
    }
    // As 2g wrote them before this fix.
    for _ in 0..60 {
        ts.courses.append_log(&row("insights_export")).unwrap();
    }
    ok_csv(&ts, &format!("{COURSES}/{DEMO}?format=csv"), &ada).await;
    ok_csv(
        &ts,
        &format!("{COURSES}/{DEMO}/lessons/L2?format=csv"),
        &ada,
    )
    .await;

    let page = ok_json(&ts, &format!("/api/manage/courses/{DEMO}"), &ada).await;
    let log = page["log"].as_array().unwrap();
    assert_eq!(log.len(), 50, "{log:#?}");
    for r in log {
        let action = r["action"].as_str().unwrap();
        assert_eq!(action, "activate", "{r}");
        assert!(!action.starts_with("insights_"), "{r}");
    }
    let exports: i64 = ts
        .raw()
        .query_row(
            "SELECT COUNT(*) FROM cm_log WHERE action = 'insights_export' AND course_id = ?1",
            params![DEMO],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(exports, 62);
}

// ------------------------------------------------------------ audit lines

/// The server log names the actor by user id, as `cm_log` does, so an
/// audit line never carries a username.
#[tokio::test]
async fn audit_lines_name_the_actor_by_id() {
    let (_, ts, ada) = full();
    let before = ts.log.lock().unwrap().len();
    ok_csv(
        &ts,
        &format!("{PEOPLE}?course={DEMO}&include_staff=true&format=csv"),
        &ada,
    )
    .await;
    let r = ts.send(Method::POST, REFRESH, Some(&ada), None).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text());
    let lines = ts.log.lock().unwrap()[before..].to_vec();
    let ada_id = user_id("ada");
    assert_eq!(
        lines,
        vec![
            format!("courses: action insights_export target \"people\" actor {ada_id} outcome ok"),
            format!(
                "courses: action insights_refresh target \"insights\" actor {ada_id} outcome ok"
            ),
        ],
    );
    assert!(
        lines.iter().all(|l| !l.contains(" actor ada ")),
        "{lines:#?}"
    );
}
