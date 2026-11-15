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
async fn unknown_course_refused_not_saved() {
    // A course this server never had, and a version the deleted course
    // never had: refused, so junk never reaches the admin notice.
    let env = deleted().await;
    let mut ghost = change("g1", "1.0.0", "colour", json!("blue"), true, now() - 60);
    ghost["module_id"] = json!("ghost");
    let results = env
        .statuses(
            &env.lee,
            json!([
                ghost,
                change("g2", "5.0.0", "colour", json!("blue"), true, now() - 60)
            ]),
        )
        .await;
    assert_eq!(status_of(&results), ["refused"; 2], "{results:?}");
    assert_eq!(results[0]["reason"], "unknown course version");
    assert_eq!(results[1]["reason"], "unknown course version");
    assert!(notice_rows(&env).await.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn marker_older_than_activation_is_ignored() {
    let env = deleted().await;
    let made = now() - 3600;
    env.statuses(&env.lee, lee_changes(made)).await;
    let (status, _) = env.purge(&env.fay, "1.0.0").await;
    assert_eq!(status, StatusCode::OK);
    env.import(&larch("1.0.0", "blue")).await;
    // As if clearing the mark had failed: it is still there, from before
    // the version came back.
    let db = rusqlite::Connection::open(env.data.join("progress.db")).unwrap();
    db.execute(
        "INSERT INTO offline_purged (module_id, module_version, purged_by, purged_at) \
         VALUES ('larch', '1.0.0', 'someone', 1)",
        [],
    )
    .unwrap();
    env.remove().await;
    let results = env
        .statuses(
            &env.kim,
            json!([change("k1", "1.0.0", "colour", json!("blue"), true, made)]),
        )
        .await;
    assert_eq!(status_of(&results), ["saved_deleted"], "{results:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn reimport_without_activating_clears_the_marker() {
    // Saved at 1.0.0, the course back at 2.0.0, 1.0.0's answers purged;
    // then 1.0.0 imported again (already kept: nothing to activate).
    let env = deleted().await;
    let made = now() - 3600;
    env.statuses(&env.lee, lee_changes(made)).await;
    env.import(&larch("2.0.0", "blue")).await;
    let (status, _) = env.purge(&env.fay, "1.0.0").await;
    assert_eq!(status, StatusCode::OK);
    let outcomes = env.import_as(&env.fay, &larch("1.0.0", "blue")).await;
    assert_eq!(outcomes, [trainer::courses::vet::Outcome::Noop]);
    env.remove().await;
    let results = env
        .statuses(
            &env.kim,
            json!([change("k1", "1.0.0", "colour", json!("blue"), true, made)]),
        )
        .await;
    assert_eq!(status_of(&results), ["saved_deleted"], "{results:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn loaded_version_is_never_shown_as_deleted_and_replays_on_start() {
    let env = Env::new();
    env.import(&larch("1.0.0", "blue")).await;
    // A saved answer whose replay never ran (the server stopped first).
    let saved = trainer::offline::saved::SavedAnswer {
        change_id: "c1".into(),
        user_id: env.lee.id.clone(),
        module_id: "larch".into(),
        module_version: "1.0.0".into(),
        lesson_key: "colour".into(),
        revision: 1,
        given: json!("blue"),
        phone_passed: true,
        at: now() - 3600,
        received_at: now() - 3000,
    };
    env.server().offline_saved.save(&saved, None).unwrap();
    assert!(
        notice_rows(&env).await.is_empty(),
        "1.0.0 is loaded, not deleted"
    );
    let env = env.restart();
    assert_eq!(env.passes(&env.lee).len(), 1);
    let db = rusqlite::Connection::open(env.data.join("progress.db")).unwrap();
    let left: i64 = db
        .query_row("SELECT COUNT(*) FROM offline_saved", [], |r| r.get(0))
        .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn scoped_facilitators_see_only_their_courses() {
    let env = Env::with_scope(trainer::courses::policy::FacilitatorScope::Own);
    env.import(&larch("1.0.0", "blue")).await;
    env.remove().await;
    env.statuses(&env.lee, lee_changes(now() - 3600)).await;
    assert_eq!(notice_rows(&env).await.len(), 1, "Fay imported it");
    let (status, v) = env.notice(&env.gus).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v, json!([]), "Gus may not manage it");
    let (_, v) = env.notice(&env.ada).await;
    assert_eq!(
        v.as_array().unwrap().len(),
        1,
        "an admin manages every course"
    );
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

#[tokio::test(flavor = "multi_thread")]
async fn saved_answers_are_audited_when_a_later_one_fails() {
    let env = deleted().await;
    let db = rusqlite::Connection::open(env.data.join("progress.db")).unwrap();
    db.execute_batch(
        "CREATE TRIGGER boom BEFORE INSERT ON offline_saved WHEN NEW.change_id = 'boom' \
         BEGIN SELECT RAISE(ABORT, 'disk on fire'); END;",
    )
    .unwrap();
    let made = now() - 60;
    let (status, _) = env
        .upload(
            &env.lee,
            json!([
                change("c1", "1.0.0", "colour", json!("blue"), true, made),
                change("boom", "1.0.0", "colour", json!("blue"), true, made),
            ]),
        )
        .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    let lines = env.log_lines("courses: offline answers saved");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains(": 1 from user"), "{}", lines[0]);
}
