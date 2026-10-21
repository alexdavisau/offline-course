//! Plan 2d.1: event test mode. A test event runs exactly as a real one,
//! but its members never see a score, a rank or a leaderboard, before or
//! after the reveal; facilitators still see everything; the switch moves
//! only in draft or lobby; and a test event can be deleted in draft or
//! once closed, removing exactly its own data.
//!
//! Every member response is scanned for the board's keys, in every state.

use std::collections::BTreeSet;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use rusqlite::Connection;
use serde_json::{json, Value};
use trainer::accounts::{User, UserRole};

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

#[path = "support/events.rs"]
mod events;
use events::{Ev, Server};

const HIDDEN: &str = "Results are hidden for a test event";

/// Keys that carry a board, a score or a rank: never in a test event's
/// member response. (`total` is a board row's, and also the module list's
/// lesson count, so it is looked for in the event routes only.)
const BOARD_KEYS: &[&str] = &[
    "score",
    "rank",
    "rows",
    "breakdown",
    "bonus_mode",
    "solves",
    "score_unavailable",
];

/// Every object key anywhere in `v`.
fn keys(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(o) => {
            for (k, child) in o {
                out.insert(k.clone());
                keys(child, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|c| keys(c, out)),
        _ => {}
    }
}

/// Fails when `body` holds any of [`BOARD_KEYS`], or says the board is
/// visible.
fn assert_no_board(what: &str, body: &Value) {
    let mut found = BTreeSet::new();
    keys(body, &mut found);
    if what.contains("/api/event") || what.ends_with("status") {
        assert!(
            !found.contains("total"),
            "{what}: a member sees \"total\": {body}"
        );
    }
    for k in BOARD_KEYS {
        assert!(!found.contains(*k), "{what}: a member sees {k:?}: {body}");
    }
    assert_ne!(
        body.get("leaderboard_visible"),
        Some(&json!(true)),
        "{what}: {body}"
    );
}

async fn check(s: &Server, cookie: &str, key: &str, answer: &str) -> Value {
    s.clock.advance(Duration::from_secs(1));
    let (status, body) = s
        .send(
            cookie,
            Method::POST,
            &format!("/api/lessons/events/{key}/check"),
            Some(json!({ "answer": answer })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{key}: {body}");
    body
}

/// A draft event on the fixture with `tables` tables; `test` sets the switch.
async fn event(s: &Server, tables: usize, test: bool) -> Ev {
    s.event("events", tables, json!({ "test": test })).await
}

async fn detail(s: &Server, ev: &Ev) -> (StatusCode, Value) {
    s.fac(
        Method::GET,
        &format!("/api/facilitator/events/{}", ev.id),
        None,
    )
    .await
}

async fn delete(s: &Server, ev: &Ev) -> (StatusCode, Value) {
    s.fac(
        Method::DELETE,
        &format!("/api/facilitator/events/{}", ev.id),
        None,
    )
    .await
}

async fn fac_board(s: &Server, ev: &Ev) -> Value {
    let (status, body) = s
        .fac(
            Method::GET,
            &format!("/api/facilitator/events/{}/leaderboard", ev.id),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// Every route a member's screens read, plus a check, scanned; returns
/// the status.
async fn scan_member(s: &Server, cookie: &str, state: &str, play: bool) -> Value {
    let (status, st) = s.send(cookie, Method::GET, "/api/event/status", None).await;
    assert_eq!(status, StatusCode::OK, "{state}: {st}");
    assert_no_board(&format!("{state}: status"), &st);
    assert_eq!(st["leaderboard_visible"], false, "{state}: {st}");

    let (status, body) = s
        .send(cookie, Method::GET, "/api/event/leaderboard", None)
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{state}: {body}");
    assert_eq!(body, json!({ "error": HIDDEN }), "{state}");

    for path in [
        "/api/event/leaderboard?event=x",
        "/api/me",
        "/api/modules",
        "/api/modules/events",
        "/api/lessons/events/first",
        "/api/lessons/events/review",
    ] {
        let (_, body) = s.send(cookie, Method::GET, path, None).await;
        assert_no_board(&format!("{state}: {path}"), &body);
    }
    if play {
        let (_, body) = s
            .send(
                cookie,
                Method::POST,
                "/api/lessons/events/second/check",
                Some(json!({"answer": "wrong"})),
            )
            .await;
        assert_no_board(&format!("{state}: check"), &body);
    }
    st
}

// ---------------------------------------------------- results stay private

/// Members of a test event (a learner and a facilitator rehearsing) never
/// get a score, a rank or a board, in any state; the facilitator sees the
/// same board a real event would show, throughout.
#[tokio::test]
async fn test_event_members_never_see_results() {
    let s = Server::new();
    let ann = s.learner("ann");
    let colleague = s.user_with("cole", &[UserRole::Facilitator]);
    let bob = s.learner("bob");
    let (a, c, b) = (s.cookie(&ann), s.cookie(&colleague), s.cookie(&bob));
    let ev = event(&s, 2, true).await;
    s.seat_at(&ev, &[&ann, &colleague], 0).await;
    s.seat_at(&ev, &[&bob], 1).await;

    s.go(&ev, "lobby").await;
    for cookie in [&a, &c, &b] {
        let st = scan_member(&s, cookie, "lobby", false).await;
        assert_eq!(st["event"]["test"], true);
    }

    s.go(&ev, "running").await;
    assert_eq!(check(&s, &a, "first", "one").await["passed"], true);
    assert_eq!(check(&s, &c, "second", "two").await["passed"], true);
    assert_eq!(check(&s, &b, "first", "one").await["passed"], true);
    assert_eq!(check(&s, &a, "finale", "three").await["passed"], true);
    for cookie in [&a, &c, &b] {
        scan_member(&s, cookie, "running", true).await;
    }
    s.go(&ev, "paused").await;
    for cookie in [&a, &c, &b] {
        scan_member(&s, cookie, "paused", false).await;
    }
    s.go(&ev, "running").await;
    s.clock.advance(Duration::from_secs(1));
    s.go(&ev, "revealed").await;
    assert_eq!(check(&s, &a, "review", "five").await["passed"], true);
    for cookie in [&a, &c, &b] {
        scan_member(&s, cookie, "revealed", false).await;
    }

    // The facilitator sees everything, as for a real event.
    let board = fac_board(&s, &ev).await;
    let rows = board["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["team_id"], ev.teams[0].as_str());
    assert_eq!(rows[0]["rank"], 1);
    assert!(rows[0]["total"].as_i64().unwrap() > rows[1]["total"].as_i64().unwrap());
    let (status, live) = s
        .fac(
            Method::GET,
            &format!("/api/facilitator/events/{}/board", ev.id),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{live}");
    assert_eq!(live["tables"].as_array().unwrap().len(), 2);

    // (The scoring window is half-open: a close in the same second as a
    // debrief pass would leave it out.)
    s.clock.advance(Duration::from_secs(1));
    s.go(&ev, "closed").await;
    for cookie in [&a, &c, &b] {
        let st = scan_member(&s, cookie, "closed", false).await;
        assert_eq!(st["event"]["state"], "closed");
        assert_eq!(st["event"]["test"], true);
    }
    // The final board was kept, for the facilitator.
    assert_eq!(fac_board(&s, &ev).await["rows"], board["rows"]);
}

/// The same event, real: the members see their score from the reveal.
#[tokio::test]
async fn a_real_event_still_shows_results_from_the_reveal() {
    let s = Server::new();
    let ann = s.learner("ann");
    let a = s.cookie(&ann);
    let ev = event(&s, 1, false).await;
    s.seat_at(&ev, &[&ann], 0).await;
    s.reach(&ev, "running").await;
    check(&s, &a, "first", "one").await;
    s.clock.advance(Duration::from_secs(1));
    s.go(&ev, "revealed").await;
    let (_, st) = s.send(&a, Method::GET, "/api/event/status", None).await;
    assert_eq!(st["leaderboard_visible"], true, "{st}");
    assert_eq!(st["event"]["test"], false);
    assert!(st["score"].is_number(), "{st}");
    let (status, _) = s
        .send(&a, Method::GET, "/api/event/leaderboard", None)
        .await;
    assert_eq!(status, StatusCode::OK);
}

// ------------------------------------------------------------- the switch

#[tokio::test]
async fn the_switch_is_stored_listed_and_moves_only_before_the_start() {
    let s = Server::new();
    let ev = event(&s, 1, true).await;
    let (_, d) = detail(&s, &ev).await;
    assert_eq!(d["settings"]["test"], true, "{d}");
    let (_, list) = s.fac(Method::GET, "/api/facilitator/events", None).await;
    assert_eq!(list[0]["test"], true, "{list}");

    // A real event's default is off.
    let real = s.event("events", 1, json!({})).await;
    let (_, d) = detail(&s, &real).await;
    assert_eq!(d["settings"]["test"], false);

    let set = |test: bool| json!({ "settings": { "test": test } });
    let path = format!("/api/facilitator/events/{}", ev.id);
    for state in ["draft", "lobby"] {
        if state == "lobby" {
            s.go(&ev, "lobby").await;
        }
        for on in [false, true] {
            let (status, body) = s.fac(Method::PATCH, &path, Some(set(on))).await;
            assert_eq!(status, StatusCode::OK, "{state}: {body}");
            assert_eq!(body["settings"]["test"], on, "{state}");
        }
    }
    for state in ["running", "paused", "revealed", "closed"] {
        s.go(&ev, state).await;
        let (status, body) = s.fac(Method::PATCH, &path, Some(set(false))).await;
        assert_eq!(status, StatusCode::CONFLICT, "{state}: {body}");
        let (_, d) = detail(&s, &ev).await;
        assert_eq!(d["settings"]["test"], true, "{state}: unchanged");
    }
    // A closed test event is still listed as a test.
    let (_, list) = s.fac(Method::GET, "/api/facilitator/events", None).await;
    let row = list
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == ev.id.as_str())
        .unwrap();
    assert_eq!(
        (row["state"].clone(), row["test"].clone()),
        (json!("closed"), json!(true))
    );

    // A stored row from before 2d.1 has no `test`: a real event.
    let conn = Connection::open(s.db_path()).unwrap();
    let stored: String = conn
        .query_row(
            "SELECT settings_json FROM em_events WHERE id = ?1",
            [&real.id],
            |r| r.get(0),
        )
        .unwrap();
    let mut v: Value = serde_json::from_str(&stored).unwrap();
    v.as_object_mut().unwrap().remove("test");
    conn.execute(
        "UPDATE em_events SET settings_json = ?2 WHERE id = ?1",
        rusqlite::params![real.id, v.to_string()],
    )
    .unwrap();
    let (status, d) = detail(&s, &real).await;
    assert_eq!(status, StatusCode::OK, "{d}");
    assert_eq!(d["settings"]["test"], false);
}

#[tokio::test]
async fn facilitators_play_only_in_a_test_event() {
    let s = Server::new();
    let cole = s.user_with("cole", &[UserRole::Facilitator]);
    let admin = s.user_with("ada", &[UserRole::Admin]);
    let real = event(&s, 1, false).await;
    let test = event(&s, 1, true).await;

    async fn add(s: &Server, ev: &Ev, who: &User) -> Value {
        let path = format!("/api/facilitator/events/{}/members", ev.id);
        let body = json!({"user_ids": [who.id]});
        s.fac(Method::POST, &path, Some(body)).await.1
    }
    let r = add(&s, &real, &cole).await;
    assert_eq!(r["added"], json!([]), "{r}");
    assert!(
        r["refused"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("only in a test event"),
        "{r}"
    );
    let r = add(&s, &test, &admin).await;
    assert_eq!(
        r["added"],
        json!([]),
        "an admin-only account still can't: {r}"
    );
    let r = add(&s, &test, &cole).await;
    assert_eq!(r["added"][0]["username"], "cole", "{r}");

    // The picker offers facilitators for a test event only.
    let names = |body: &Value| -> Vec<String> {
        body.as_array()
            .unwrap()
            .iter()
            .map(|u| u["username"].as_str().unwrap().to_string())
            .collect()
    };
    let (_, found) = s
        .fac(Method::GET, "/api/facilitator/users?q=co", None)
        .await;
    assert!(!names(&found).contains(&"cole".to_string()), "{found}");
    let (_, found) = s
        .fac(
            Method::GET,
            &format!("/api/facilitator/users?q=co&event={}", real.id),
            None,
        )
        .await;
    assert!(!names(&found).contains(&"cole".to_string()), "{found}");
    let (_, found) = s
        .fac(
            Method::GET,
            &format!("/api/facilitator/users?q=co&event={}", test.id),
            None,
        )
        .await;
    assert_eq!(names(&found), vec!["cole".to_string()], "{found}");

    // A test event with a facilitator on it can't become a real one.
    let path = format!("/api/facilitator/events/{}", test.id);
    let (status, body) = s
        .fac(
            Method::PATCH,
            &path,
            Some(json!({"settings": {"test": false}})),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(body["error"].as_str().unwrap().contains("cole"), "{body}");
    s.fac(
        Method::DELETE,
        &format!("/api/facilitator/events/{}/members/{}", test.id, cole.id),
        None,
    )
    .await;
    let (status, body) = s
        .fac(
            Method::PATCH,
            &path,
            Some(json!({"settings": {"test": false}})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

// --------------------------------------------------------------- deleting

fn count(conn: &Connection, sql: &str, id: &str) -> i64 {
    conn.query_row(sql, [id], |r| r.get(0)).unwrap()
}

/// Every row that belongs to event `id` and its tables, by table.
fn footprint(s: &Server, id: &str, teams: &[String]) -> Vec<(String, i64)> {
    let conn = Connection::open(s.db_path()).unwrap();
    let mut out = vec![
        (
            "em_events".into(),
            count(&conn, "SELECT COUNT(*) FROM em_events WHERE id = ?1", id),
        ),
        (
            "em_teams".into(),
            count(
                &conn,
                "SELECT COUNT(*) FROM em_teams WHERE event_id = ?1",
                id,
            ),
        ),
        (
            "em_members".into(),
            count(
                &conn,
                "SELECT COUNT(*) FROM em_members WHERE event_id = ?1",
                id,
            ),
        ),
        (
            "em_final_boards".into(),
            count(
                &conn,
                "SELECT COUNT(*) FROM em_final_boards WHERE event_id = ?1",
                id,
            ),
        ),
        (
            "em_log".into(),
            count(&conn, "SELECT COUNT(*) FROM em_log WHERE event_id = ?1", id),
        ),
        (
            "em_deleted_events".into(),
            count(
                &conn,
                "SELECT COUNT(*) FROM em_deleted_events WHERE event_id = ?1",
                id,
            ),
        ),
    ];
    let mut progress = 0;
    let mut files = 0;
    let mut seqs = 0;
    for t in teams {
        let team = format!("team:{t}");
        progress += count(
            &conn,
            "SELECT COUNT(*) FROM events WHERE learner_id = ?1",
            &team,
        );
        files += count(
            &conn,
            "SELECT COUNT(*) FROM work_files WHERE user_id = ?1",
            &team,
        );
        seqs += count(
            &conn,
            "SELECT COUNT(*) FROM user_seq WHERE user_id = ?1",
            &team,
        );
    }
    out.push(("progress".into(), progress));
    out.push(("work_files".into(), files));
    out.push(("user_seq".into(), seqs));
    out
}

fn get(fp: &[(String, i64)], name: &str) -> i64 {
    fp.iter().find(|(n, _)| n == name).unwrap().1
}

/// Every row of the whole database except `em_log`, as text, for "nothing
/// else changed".
fn everything_but(s: &Server, skip_event: &str, skip_teams: &[String]) -> Vec<String> {
    let conn = Connection::open(s.db_path()).unwrap();
    let tables: Vec<String> = {
        let mut st = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .unwrap();
        st.query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    let mut out = Vec::new();
    for t in tables {
        if t == "sessions" || t.starts_with("sqlite_") {
            continue;
        }
        let mut st = conn.prepare(&format!("SELECT * FROM \"{t}\"")).unwrap();
        let n = st.column_count();
        let rows = st
            .query_map([], |r| {
                let mut cells = Vec::new();
                for i in 0..n {
                    let v: rusqlite::types::Value = r.get(i)?;
                    cells.push(format!("{v:?}"));
                }
                Ok(cells.join("|"))
            })
            .unwrap();
        for row in rows {
            let row = row.unwrap();
            let mine =
                row.contains(skip_event) || skip_teams.iter().any(|t| row.contains(t.as_str()));
            if !mine {
                out.push(format!("{t}: {row}"));
            }
        }
    }
    out.sort();
    out
}

#[tokio::test]
async fn delete_is_refused_for_a_live_or_real_event() {
    let s = Server::new();
    let ann = s.learner("ann");
    let ev = event(&s, 1, true).await;
    s.seat_at(&ev, &[&ann], 0).await;
    for state in ["lobby", "running", "paused", "revealed"] {
        s.go(&ev, state).await;
        let (status, body) = delete(&s, &ev).await;
        assert_eq!(status, StatusCode::CONFLICT, "{state}: {body}");
        assert!(
            body["error"].as_str().unwrap().contains(state),
            "{state}: the reason names the state: {body}"
        );
        assert_eq!(detail(&s, &ev).await.0, StatusCode::OK, "{state}: kept");
    }

    // A real event can't be deleted at all, in draft or closed.
    let real = event(&s, 1, false).await;
    let (status, body) = delete(&s, &real).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(
        body["error"],
        "Only a test event can be deleted; a real event's results are kept"
    );
    s.reach(&real, "closed").await;
    assert_eq!(delete(&s, &real).await.0, StatusCode::CONFLICT);
    assert_eq!(detail(&s, &real).await.0, StatusCode::OK);

    let (status, _) = s
        .fac(Method::DELETE, "/api/facilitator/events/nope", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Not a member's to do.
    let (status, _) = s
        .send(
            &s.cookie(&ann),
            Method::DELETE,
            &format!("/api/facilitator/events/{}", ev.id),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn delete_in_draft_removes_the_event() {
    let s = Server::new();
    let ann = s.learner("ann");
    let ev = event(&s, 2, true).await;
    s.seat_at(&ev, &[&ann], 0).await;
    let before = footprint(&s, &ev.id, &ev.teams);
    assert_eq!(get(&before, "em_teams"), 2);
    assert_eq!(get(&before, "em_members"), 1);

    let (status, body) = delete(&s, &ev).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["tables"], 2);
    assert_eq!(body["members"], 1);
    assert_eq!(detail(&s, &ev).await.0, StatusCode::NOT_FOUND);
    let after = footprint(&s, &ev.id, &ev.teams);
    for (name, n) in &after {
        let want = match name.as_str() {
            // Kept, marked deleted: the log rows reference it.
            "em_events" | "em_deleted_events" => 1,
            // Closed first, with a log row saying so.
            "em_log" => get(&before, "em_log") + 1,
            _ => 0,
        };
        assert_eq!(*n, want, "{name}: {after:?}");
    }
    let conn = Connection::open(s.db_path()).unwrap();
    let state: String = conn
        .query_row("SELECT state FROM em_events WHERE id = ?1", [&ev.id], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(
        state, "closed",
        "a binary that doesn't know the mark finds it closed"
    );
    let (_, list) = s.fac(Method::GET, "/api/facilitator/events", None).await;
    assert_eq!(list, json!([]), "not listed");
    // Ann is in no event now, and can join another.
    let (_, st) = s
        .send(&s.cookie(&ann), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(st, json!({"event": null}));
}

/// A closed test event that was played: its delete removes exactly its
/// rows (the log kept), and leaves a real event's data, another test
/// event's and every member's own practice untouched.
#[tokio::test]
async fn delete_after_the_close_removes_exactly_the_events_data() {
    let s = Server::new();
    let ann = s.learner("ann");
    let bob = s.learner("bob");
    let kim = s.learner("kim");
    let (a, b, k) = (s.cookie(&ann), s.cookie(&bob), s.cookie(&kim));

    // Ann's own practice, before anything.
    check(&s, &a, "first", "one").await;

    // A real event, played and closed first (a person is in one live event).
    let real = event(&s, 1, false).await;
    s.seat_at(&real, &[&kim], 0).await;
    s.reach(&real, "running").await;
    check(&s, &k, "first", "one").await;
    s.go(&real, "revealed").await;
    s.go(&real, "closed").await;
    let real_board = fac_board(&s, &real).await;

    // Another test event, left in draft.
    let other = event(&s, 1, true).await;

    // The test event, played and closed.
    let ev = event(&s, 2, true).await;
    s.seat_at(&ev, &[&ann], 0).await;
    s.seat_at(&ev, &[&bob], 1).await;
    s.reach(&ev, "running").await;
    check(&s, &a, "first", "one").await;
    check(&s, &b, "first", "wrong").await;
    check(&s, &b, "second", "two").await;
    s.go(&ev, "revealed").await;
    s.go(&ev, "closed").await;
    fac_board(&s, &ev).await;
    // After the close each is themselves again: more practice of their own.
    check(&s, &b, "finale", "three").await;

    let before = footprint(&s, &ev.id, &ev.teams);
    assert_eq!(get(&before, "em_final_boards"), 1);
    assert!(get(&before, "progress") >= 3, "{before:?}");
    assert!(get(&before, "work_files") >= 2, "{before:?}");
    let rest = everything_but(&s, &ev.id, &ev.teams);
    let own = |u: &User| s.events_by_id(&u.id).len();
    let own_before = (own(&ann), own(&bob), own(&kim));
    assert!(own_before.0 >= 1 && own_before.1 >= 1);

    s.log.lock().unwrap().clear();
    let (status, body) = delete(&s, &ev).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["final_board"], true);
    assert_eq!(body["progress_events"], get(&before, "progress"));
    assert_eq!(body["work_files"], get(&before, "work_files"));
    assert_eq!(body["log_rows_kept"], get(&before, "em_log"));

    let after = footprint(&s, &ev.id, &ev.teams);
    for (name, n) in &after {
        let want = match name.as_str() {
            "em_events" | "em_deleted_events" => 1,
            "em_log" => get(&before, "em_log"),
            _ => 0,
        };
        assert_eq!(*n, want, "{name}: {after:?}");
    }
    assert_eq!(
        everything_but(&s, &ev.id, &ev.teams),
        rest,
        "nothing else changed"
    );
    assert_eq!((own(&ann), own(&bob), own(&kim)), own_before);
    assert_eq!(fac_board(&s, &real).await, real_board);
    assert_eq!(detail(&s, &other).await.0, StatusCode::OK);
    let (_, list) = s.fac(Method::GET, "/api/facilitator/events", None).await;
    let ids: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert!(
        !ids.contains(&ev.id.as_str()) && ids.contains(&real.id.as_str()),
        "{list}"
    );

    // One audit line, naming the event, the actor and the counts.
    let log = s.log.lock().unwrap().clone();
    let lines: Vec<&String> = log
        .iter()
        .filter(|l| l.contains("delete_test_event"))
        .collect();
    assert_eq!(lines.len(), 1, "{log:?}");
    assert!(
        lines[0].starts_with(&format!(
            "facilitator: action delete_test_event event {} actor fay ",
            ev.id
        )),
        "{}",
        lines[0]
    );
    assert!(
        lines[0].contains("from closed tables 2 members 2"),
        "{}",
        lines[0]
    );

    // The members' status no longer names it.
    for c in [&a, &b] {
        let (_, st) = s.send(c, Method::GET, "/api/event/status", None).await;
        assert_eq!(st, json!({"event": null}));
    }
    // Deleting again is 404.
    assert_eq!(delete(&s, &ev).await.0, StatusCode::NOT_FOUND);
}

/// The log stays append-only, and so does the deleted mark: nothing
/// about a delete goes round a trigger, and a deleted event can't come
/// back.
#[tokio::test]
async fn the_triggers_still_hold() {
    let s = Server::new();
    let ev = event(&s, 1, true).await;
    assert_eq!(delete(&s, &ev).await.0, StatusCode::OK);
    let conn = Connection::open(s.db_path()).unwrap();
    let err = conn
        .execute("DELETE FROM em_log WHERE event_id = ?1", [&ev.id])
        .unwrap_err();
    assert!(err.to_string().contains("append-only"), "{err}");
    for sql in [
        "DELETE FROM em_deleted_events WHERE event_id = ?1",
        "UPDATE em_deleted_events SET at = 0 WHERE event_id = ?1",
    ] {
        let err = conn.execute(sql, [&ev.id]).unwrap_err();
        assert!(err.to_string().contains("stays deleted"), "{err}");
    }
    let (at, by, data): (i64, String, String) = conn
        .query_row(
            "SELECT at, actor_user_id, data_json FROM em_deleted_events WHERE event_id = ?1",
            [&ev.id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert!(at > 0);
    assert_eq!(by, s.fay.id);
    let data: Value = serde_json::from_str(&data).unwrap();
    assert_eq!(data["from"], "draft");
    assert_eq!(data["tables"], 1);
    // Every facilitator route on it is 404 now.
    for (method, path) in [
        (Method::GET, format!("/api/facilitator/events/{}", ev.id)),
        (
            Method::GET,
            format!("/api/facilitator/events/{}/leaderboard", ev.id),
        ),
        (
            Method::GET,
            format!("/api/facilitator/events/{}/board", ev.id),
        ),
        (
            Method::POST,
            format!("/api/facilitator/events/{}/teams", ev.id),
        ),
    ] {
        let (status, body) = s.fac(method.clone(), &path, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}: {body}");
    }
}

// ------------------------------------------- the shared rules still hold

/// A test event counts for "one live event per person", both ways, like a
/// real one (review M5).
#[tokio::test]
async fn a_test_event_counts_for_one_live_event_per_person() {
    let s = Server::new();
    let ann = s.learner("ann");
    let bob = s.learner("bob");
    let test = event(&s, 1, true).await;
    let real = event(&s, 1, false).await;
    s.seat_at(&test, &[&ann], 0).await;
    s.seat_at(&real, &[&bob], 0).await;
    s.go(&test, "lobby").await;
    s.go(&real, "lobby").await;

    let add = |ev: &Ev, who: &User| {
        let path = format!("/api/facilitator/events/{}/members", ev.id);
        let body = json!({"user_ids": [who.id]});
        (path, body)
    };
    // Ann, live in the test event, can't join the real one.
    let (path, body) = add(&real, &ann);
    let (_, r) = s.fac(Method::POST, &path, Some(body)).await;
    assert_eq!(r["added"], json!([]), "{r}");
    assert!(
        r["refused"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("already in the live event"),
        "{r}"
    );
    // Bob, live in the real one, can't join the test event.
    let (path, body) = add(&test, &bob);
    let (_, r) = s.fac(Method::POST, &path, Some(body)).await;
    assert_eq!(r["added"], json!([]), "{r}");
    assert!(
        r["refused"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("already in the live event"),
        "{r}"
    );
}

/// A forgotten test event closes itself a day after its last change, like
/// a real one (review M5), and its members are told it ended in its own
/// words, with no board.
#[tokio::test]
async fn a_test_event_closes_itself_and_says_so() {
    let s = Server::new();
    let ann = s.learner("ann");
    let a = s.cookie(&ann);
    let ev = event(&s, 1, true).await;
    s.seat_at(&ev, &[&ann], 0).await;
    s.reach(&ev, "running").await;
    s.clock.advance(Duration::from_secs(
        trainer::eventmode::expiry::AUTO_CLOSE_SECS as u64 + 1,
    ));
    let (_, d) = detail(&s, &ev).await;
    assert_eq!(d["state"], "closed", "{d}");
    assert!(
        s.log
            .lock()
            .unwrap()
            .iter()
            .any(|l| l.contains("auto_close") && l.contains(&ev.id)),
        "an audit line for the automatic close"
    );
    let st = scan_member(&s, &a, "auto-closed", false).await;
    assert_eq!(st["notice"], "This test event has ended.", "{st}");
}

/// The facilitator's board names a test event as one, for the projector's
/// badge (review M1); a real event's says it isn't.
#[tokio::test]
async fn the_facilitator_board_says_test() {
    let s = Server::new();
    let test = event(&s, 1, true).await;
    let real = event(&s, 1, false).await;
    assert_eq!(fac_board(&s, &test).await["event"]["test"], true);
    assert_eq!(fac_board(&s, &real).await["event"]["test"], false);
}
