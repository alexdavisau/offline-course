//! Phase 17 Task 5: answers a phone sends for a course that has since been
//! deleted are saved on the server (PWA design section 3.6), admins are
//! told in Manage, Courses, importing that version again records them,
//! and **I've permanently deleted it** clears them for good.

#[path = "support/zips.rs"]
mod zips;

#[path = "support/offline_env.rs"]
mod offline_env;

use axum::http::StatusCode;
use offline_env::*;
use serde_json::{json, Value};
use trainer::progress::EventKind;

/// `larch` 1.0.0 imported, then removed.
async fn deleted() -> Env {
    let env = Env::new();
    env.import(&larch("1.0.0", "blue")).await;
    env.remove().await;
    assert_eq!(env.loaded(), None);
    env
}

fn status_of(results: &[Value]) -> Vec<&str> {
    results
        .iter()
        .map(|r| r["status"].as_str().unwrap())
        .collect()
}

/// Lee's two answers at 1.0.0, made an hour ago.
fn lee_changes(made: i64) -> Value {
    json!([
        change("c1", "1.0.0", "colour", json!("blue"), true, made),
        change(
            "c2",
            "1.0.0",
            "boxes",
            json!(["one", "two"]),
            true,
            made + 10
        ),
    ])
}

async fn notice_rows(env: &Env) -> Vec<Value> {
    let (status, v) = env.notice(&env.fay).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    v.as_array().unwrap().clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn deleted_course_answers_are_saved() {
    let env = deleted().await;
    let made = now() - 3600;
    let results = env.statuses(&env.lee, lee_changes(made)).await;
    assert_eq!(status_of(&results), ["saved_deleted"; 2], "{results:?}");
    assert!(env.events(&env.lee).is_empty(), "nothing recorded yet");
    assert!(env.log_has("courses: offline answers saved"));
    let rows = notice_rows(&env).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["answers"], 2);
    // Sent again (the reply was lost): saved once.
    let again = env.statuses(&env.lee, lee_changes(made)).await;
    assert_eq!(status_of(&again), ["saved_deleted"; 2], "{again:?}");
    assert_eq!(notice_rows(&env).await[0]["answers"], 2);
    // Someone else can't claim those change ids.
    let theirs = env.statuses(&env.kim, lee_changes(made)).await;
    assert_eq!(status_of(&theirs), ["refused"; 2], "{theirs:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn notice_counts_answers_and_people() {
    let env = deleted().await;
    let made = now() - 3600;
    env.statuses(&env.lee, lee_changes(made)).await;
    env.statuses(
        &env.kim,
        json!([change(
            "k1",
            "1.0.0",
            "colour",
            json!("red"),
            false,
            made - 100
        )]),
    )
    .await;
    let rows = notice_rows(&env).await;
    assert_eq!(
        rows,
        vec![json!({
            "module_id": "larch",
            "module_version": "1.0.0",
            "answers": 3,
            "people": 2,
            "first": made - 100,
            "last": made + 10,
        })]
    );
    // An admin sees it too; a learner doesn't.
    let (status, _) = env.notice(&env.ada).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = env.notice(&env.lee).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test(flavor = "multi_thread")]
async fn reimport_same_version_replays() {
    let env = deleted().await;
    let made = now() - 3600;
    env.statuses(&env.lee, lee_changes(made)).await;
    env.import(&larch("1.0.0", "blue")).await;
    assert_eq!(env.loaded().as_deref(), Some("1.0.0"));
    let events = env.events(&env.lee);
    let by_id = |id: &str| events.iter().find(|e| e.event_id == id).cloned();
    let pass = by_id("c1:passed").expect("the saved answer became a pass");
    assert_eq!(pass.kind, EventKind::Passed);
    assert_eq!(pass.module_version, "1.0.0");
    assert_eq!(pass.at, made, "at the time it was made");
    assert!(by_id("c2:passed").is_some());
    assert_eq!(env.passes(&env.lee).len(), 2);
    assert!(notice_rows(&env).await.is_empty(), "the notice is gone");
    // The phone sending them once more records nothing new.
    let again = env.statuses(&env.lee, lee_changes(made)).await;
    assert_eq!(status_of(&again), ["duplicate"; 2], "{again:?}");
    assert_eq!(env.passes(&env.lee).len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn other_version_does_not_replay() {
    let env = deleted().await;
    env.statuses(&env.lee, lee_changes(now() - 3600)).await;
    env.import(&larch("2.0.0", "blue")).await;
    assert_eq!(env.loaded().as_deref(), Some("2.0.0"));
    assert!(env.events(&env.lee).is_empty());
    let rows = notice_rows(&env).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["module_version"], "1.0.0");
    assert_eq!(rows[0]["answers"], 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn purge_deletes_and_marks() {
    let env = deleted().await;
    env.statuses(&env.lee, lee_changes(now() - 3600)).await;
    // A learner may not; a version with nothing saved is unknown.
    let (status, _) = env.purge(&env.lee, "1.0.0").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = env.purge(&env.fay, "3.0.0").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(notice_rows(&env).await.len(), 1);

    let (status, v) = env.purge(&env.fay, "1.0.0").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["deleted"], 2);
    assert!(notice_rows(&env).await.is_empty());
    let lines: Vec<String> = env
        .log_lines("action offline_purge")
        .into_iter()
        .filter(|l| l.ends_with("outcome ok"))
        .collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains(&env.fay.id), "{}", lines[0]);
    // Nothing was ever recorded from them.
    assert!(env.events(&env.lee).is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn after_purge_late_answers_discarded() {
    let env = deleted().await;
    let made = now() - 3600;
    env.statuses(&env.lee, lee_changes(made)).await;
    let (status, _) = env.purge(&env.fay, "1.0.0").await;
    assert_eq!(status, StatusCode::OK);
    // A phone that was off for months.
    let late = env
        .statuses(
            &env.kim,
            json!([change("k1", "1.0.0", "colour", json!("blue"), true, made)]),
        )
        .await;
    assert_eq!(status_of(&late), ["discarded"], "{late:?}");
    // And the ones already saved, sent again.
    let again = env.statuses(&env.lee, lee_changes(made)).await;
    assert_eq!(status_of(&again), ["discarded"; 2], "{again:?}");
    assert!(notice_rows(&env).await.is_empty(), "no new notice");
    assert!(env.events(&env.kim).is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn reimport_clears_purge_marker() {
    let env = deleted().await;
    let made = now() - 3600;
    env.statuses(&env.lee, lee_changes(made)).await;
    let (status, _) = env.purge(&env.fay, "1.0.0").await;
    assert_eq!(status, StatusCode::OK);
    env.import(&larch("1.0.0", "blue")).await;
    assert!(env.events(&env.lee).is_empty(), "purged answers stay gone");
    env.remove().await;
    let results = env
        .statuses(
            &env.kim,
            json!([change("k1", "1.0.0", "colour", json!("blue"), true, made)]),
        )
        .await;
    assert_eq!(status_of(&results), ["saved_deleted"], "{results:?}");
    assert_eq!(notice_rows(&env).await[0]["answers"], 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn first_import_of_the_version_replays() {
    // An id this server never had (a `--modules` folder's, say): its
    // answers are saved, and its first import records them.
    let env = Env::new();
    let made = now() - 3600;
    let results = env.statuses(&env.lee, lee_changes(made)).await;
    assert_eq!(status_of(&results), ["saved_deleted"; 2], "{results:?}");
    env.import(&larch("1.0.0", "blue")).await;
    assert_eq!(env.passes(&env.lee).len(), 2);
    assert!(notice_rows(&env).await.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn roll_back_to_the_saved_version_replays() {
    // Answers saved at 1.0.0 while the course was deleted wait through its
    // return at 2.0.0, and a roll back to 1.0.0 records them.
    let env = deleted().await;
    env.statuses(&env.lee, lee_changes(now() - 3600)).await;
    env.import(&larch("2.0.0", "blue")).await;
    assert!(env.events(&env.lee).is_empty());
    let (status, v) = env
        .json(
            axum::http::Method::POST,
            "/api/manage/courses/larch/activate",
            Some(&env.fay),
            Some(json!({"version": "1.0.0"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(env.passes(&env.lee).len(), 2);
    assert!(notice_rows(&env).await.is_empty());
}
