//! Phase 17 Task 5: `POST /api/offline/answers`, the answers a phone made
//! offline (PWA design section 3.6). Each is re-checked against the course
//! version it was made in and recorded at the time it was made, once
//! however often it is sent.

#[path = "support/zips.rs"]
mod zips;

#[path = "support/offline_env.rs"]
mod offline_env;

use axum::http::{Method, StatusCode};
use offline_env::*;
use serde_json::{json, Value};
use trainer::progress::EventKind;

/// `larch` 1.0.0 (blue) then 2.0.0 (green), which is loaded.
async fn two_versions() -> Env {
    let env = Env::new();
    env.import(&larch("1.0.0", "blue")).await;
    env.import(&larch("2.0.0", "green")).await;
    assert_eq!(env.loaded().as_deref(), Some("2.0.0"));
    env
}

fn status_of(results: &[Value]) -> Vec<&str> {
    results
        .iter()
        .map(|r| r["status"].as_str().unwrap())
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_records_at_given_version() {
    let env = two_versions().await;
    let made = now() - 3600;
    let results = env
        .statuses(
            &env.lee,
            json!([
                change("c1", "1.0.0", "colour", json!("blue"), true, made),
                // Right at 2.0.0, wrong at 1.0.0, where it was given.
                change("c2", "1.0.0", "colour", json!("green"), false, made + 5),
                change(
                    "c3",
                    "1.0.0",
                    "boxes",
                    json!(["one", "two"]),
                    true,
                    made + 10
                ),
            ]),
        )
        .await;
    assert_eq!(status_of(&results), ["recorded"; 3], "{results:?}");
    assert_eq!(results[0]["change_id"], "c1");
    assert_eq!(results[0]["passed"], true);
    assert_eq!(results[1]["passed"], false);

    let events = env.events(&env.lee);
    let by_id = |id: &str| events.iter().find(|e| e.event_id == id).cloned();
    let attempt = by_id("c1").expect("the attempt is recorded under the change id");
    assert_eq!(attempt.kind, EventKind::Attempt);
    assert_eq!(attempt.module_id, "larch");
    assert_eq!(attempt.module_version, "1.0.0");
    assert_eq!(attempt.lesson_id, "larch/colour");
    assert_eq!(attempt.at, made, "recorded when it was made on the phone");
    assert_eq!(attempt.detail["passed"], true);
    assert_eq!(attempt.detail["revision"], 1);
    let pass = by_id("c1:passed").expect("its pass");
    assert_eq!(pass.kind, EventKind::Passed);
    assert_eq!(pass.module_version, "1.0.0");
    assert_eq!(pass.at, made);
    let wrong = by_id("c2").unwrap();
    assert_eq!(wrong.detail["passed"], false);
    assert!(by_id("c2:passed").is_none());
    assert_eq!(by_id("c3:passed").unwrap().module_version, "1.0.0");

    // The boxes are saved as `PUT …/answers` saves them.
    let (status, v) = env
        .json(
            Method::GET,
            "/api/lessons/larch/boxes/answers",
            Some(&env.lee),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["answers"], json!(["one", "two"]));
    // The lesson counts as done, as a laptop pass at 1.0.0 would.
    let (_, lesson) = env
        .json(
            Method::GET,
            "/api/lessons/larch/boxes",
            Some(&env.lee),
            None,
        )
        .await;
    let strip = lesson["chapter"]["lessons"].as_array().unwrap();
    assert!(
        strip
            .iter()
            .any(|s| s["key"] == "boxes" && s["done"] == true),
        "{lesson}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_is_idempotent() {
    let env = two_versions().await;
    let body = json!([
        change("c1", "2.0.0", "colour", json!("green"), true, now() - 60),
        change(
            "c2",
            "2.0.0",
            "boxes",
            json!(["one", "nope"]),
            false,
            now() - 50
        ),
    ]);
    let first = env.statuses(&env.lee, body.clone()).await;
    assert_eq!(status_of(&first), ["recorded", "recorded"], "{first:?}");
    let (_, progress) = env
        .json(Method::GET, "/api/progress", Some(&env.lee), None)
        .await;
    let xp = progress["xp"].as_u64().unwrap();
    assert!(xp > 0, "{progress}");
    let count = env.events(&env.lee).len();

    // The response was lost: the phone sends the same changes again.
    let again = env.statuses(&env.lee, body.clone()).await;
    assert_eq!(status_of(&again), ["duplicate", "duplicate"], "{again:?}");
    assert_eq!(env.events(&env.lee).len(), count, "nothing recorded twice");
    assert_eq!(env.passes(&env.lee).len(), 1);
    let (_, progress) = env
        .json(Method::GET, "/api/progress", Some(&env.lee), None)
        .await;
    assert_eq!(progress["xp"].as_u64().unwrap(), xp, "XP once");

    // Someone else's change ids are never theirs to claim.
    let theirs = env.statuses(&env.kim, body).await;
    assert_eq!(status_of(&theirs), ["refused", "refused"], "{theirs:?}");
    assert!(theirs[0]["reason"].is_string());
    assert!(env.events(&env.kim).is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_server_verdict_wins() {
    let env = two_versions().await;
    let results = env
        .statuses(
            &env.lee,
            json!([change(
                "c1",
                "2.0.0",
                "colour",
                json!("red"),
                true,
                now() - 60
            )]),
        )
        .await;
    assert_eq!(status_of(&results), ["recorded"]);
    assert_eq!(results[0]["passed"], false);
    let events = env.events(&env.lee);
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].kind, EventKind::Attempt);
    assert_eq!(events[0].detail["passed"], false);
    assert!(env.passes(&env.lee).is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_version_gone_uses_phone_verdict() {
    let env = two_versions().await;
    // 0.9.0 was never kept here; the course still is.
    let results = env
        .statuses(
            &env.lee,
            json!([
                change("c1", "0.9.0", "colour", json!("whatever"), true, now() - 60),
                change("c2", "0.9.0", "boxes", json!(["x", "y"]), false, now() - 50),
            ]),
        )
        .await;
    assert_eq!(status_of(&results), ["recorded", "recorded"], "{results:?}");
    let events = env.events(&env.lee);
    let attempt = events.iter().find(|e| e.event_id == "c1").unwrap();
    assert_eq!(attempt.module_version, "0.9.0");
    assert_eq!(attempt.detail["passed"], true);
    assert_eq!(attempt.detail["phone_verdict"], true);
    let pass = events.iter().find(|e| e.event_id == "c1:passed").unwrap();
    assert_eq!(pass.module_version, "0.9.0");
    assert_eq!(pass.lesson_id, "larch/colour");
    assert!(events.iter().all(|e| e.event_id != "c2:passed"));
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_bad_clock_uses_server_time() {
    let env = two_versions().await;
    let before = now();
    let results = env
        .statuses(
            &env.lee,
            json!([
                // Before 2020-01-01.
                change("c1", "2.0.0", "colour", json!("green"), true, 1000),
                // More than five minutes ahead of the server.
                change(
                    "c2",
                    "2.0.0",
                    "boxes",
                    json!(["one", "two"]),
                    true,
                    before + 3600
                ),
                // A little ahead is a clock that's nearly right: kept.
                change("c3", "2.0.0", "colour", json!("blue"), false, before + 60),
            ]),
        )
        .await;
    let after = now();
    assert_eq!(status_of(&results), ["recorded"; 3], "{results:?}");
    let events = env.events(&env.lee);
    let at = |id: &str| events.iter().find(|e| e.event_id == id).unwrap().at;
    for id in ["c1", "c1:passed", "c2", "c2:passed"] {
        assert!(
            (before..=after).contains(&at(id)),
            "{id} at {} not the server's time",
            at(id)
        );
    }
    assert_eq!(at("c3"), before + 60);
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_invisible_course_still_recorded() {
    let env = two_versions().await;
    // Hidden from Lee after the phone took it offline.
    let (status, v) = env
        .json(
            Method::PUT,
            "/api/manage/courses/larch/visibility",
            Some(&env.fay),
            Some(json!({"mode": "only", "targets": [{"user": env.kim.id}]})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, _) = env
        .json(
            Method::GET,
            "/api/lessons/larch/colour",
            Some(&env.lee),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let results = env
        .statuses(
            &env.lee,
            json!([change(
                "c1",
                "2.0.0",
                "colour",
                json!("green"),
                true,
                now() - 60
            )]),
        )
        .await;
    assert_eq!(status_of(&results), ["recorded"], "{results:?}");
    assert_eq!(env.passes(&env.lee).len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_bad_shape_refused_alone() {
    let env = two_versions().await;
    let made = now() - 60;
    let results = env
        .statuses(
            &env.lee,
            json!([
                change("c1", "2.0.0", "colour", json!("green"), true, made),
                {"change_id": "c2", "module_id": "larch"},
                change("c3", "2.0.0", "boxes", json!(["one", "two"]), true, made),
                {"change_id": 7},
                change("c5", "2.0.0", "nope", json!("x"), true, made),
                change("c6", "2.0.0", "boxes", json!("not a list"), true, made),
                change("bad id with spaces", "2.0.0", "colour", json!("green"), true, made),
                change("c8", "not-a-version", "colour", json!("green"), true, made),
            ]),
        )
        .await;
    assert_eq!(
        status_of(&results),
        [
            "recorded", "refused", "recorded", "refused", "refused", "refused", "refused",
            "refused"
        ],
        "{results:?}"
    );
    assert_eq!(results[1]["change_id"], "c2");
    assert_eq!(results[3]["change_id"], Value::Null);
    for r in results.iter().filter(|r| r["status"] == "refused") {
        assert!(r["reason"].as_str().is_some_and(|s| !s.is_empty()), "{r}");
    }
    let ids: Vec<String> = env
        .events(&env.lee)
        .into_iter()
        .map(|e| e.event_id)
        .collect();
    assert_eq!(ids.len(), 4, "{ids:?}");
    // A field a newer phone adds is no reason to refuse an answer.
    let mut newer = change("c9", "2.0.0", "colour", json!("blue"), false, made);
    newer["shown_title"] = json!("A colour");
    let results = env.statuses(&env.lee, json!([newer])).await;
    assert_eq!(status_of(&results), ["recorded"], "{results:?}");
    // A body that isn't a list of changes at all is refused whole.
    let (status, _) = env
        .json(
            Method::POST,
            "/api/offline/answers",
            Some(&env.lee),
            Some(json!({"changes": "x"})),
        )
        .await;
    assert!(status.is_client_error(), "{status}");
    // Signed out: 401, and the phone keeps everything.
    let (status, _) = env
        .json(
            Method::POST,
            "/api/offline/answers",
            None,
            Some(json!({"changes": []})),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
