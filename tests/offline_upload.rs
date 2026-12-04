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
    // 1.0.0 was installed here, but its folder is gone; the course is still loaded.
    std::fs::remove_dir_all(env.data.join("courses/larch/1.0.0")).unwrap();
    let results = env
        .statuses(
            &env.lee,
            json!([
                change("c1", "1.0.0", "colour", json!("whatever"), true, now() - 60),
                change("c2", "1.0.0", "boxes", json!(["x", "y"]), false, now() - 50),
            ]),
        )
        .await;
    assert_eq!(status_of(&results), ["recorded", "recorded"], "{results:?}");
    let events = env.events(&env.lee);
    let attempt = events.iter().find(|e| e.event_id == "c1").unwrap();
    assert_eq!(attempt.module_version, "1.0.0");
    assert_eq!(attempt.detail["passed"], true);
    assert_eq!(attempt.detail["phone_verdict"], true);
    let pass = events.iter().find(|e| e.event_id == "c1:passed").unwrap();
    assert_eq!(pass.module_version, "1.0.0");
    assert_eq!(pass.lesson_id, "larch/colour");
    assert!(events.iter().all(|e| e.event_id != "c2:passed"));
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_unknown_version_refused() {
    let env = two_versions().await;
    // 0.9.0 was never installed here: nobody's phone had it from us.
    let results = env
        .statuses(
            &env.lee,
            json!([change(
                "c1",
                "0.9.0",
                "colour",
                json!("blue"),
                true,
                now() - 60
            )]),
        )
        .await;
    assert_eq!(status_of(&results), ["refused"], "{results:?}");
    assert_eq!(results[0]["reason"], "unknown course version");
    assert!(env.events(&env.lee).is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_bundled_course_other_version_uses_phone_verdict() {
    // A `--modules` course has no kept versions: another version of it
    // is taken on the phone's word.
    let env = Env::with_bundled();
    let c = json!({
        "change_id": "f1", "module_id": "fir", "module_version": "0.5.0",
        "lesson_key": "say", "revision": 1, "given": "red", "phone_passed": true,
        "at": now() - 60,
    });
    let results = env.statuses(&env.lee, json!([c])).await;
    assert_eq!(status_of(&results), ["recorded"], "{results:?}");
    let pass = env.passes(&env.lee);
    assert_eq!(pass.len(), 1);
    assert_eq!(pass[0].module_version, "0.5.0");
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_keeps_a_newer_draft() {
    let env = two_versions().await;
    // Typed on the laptop after the phone's answer was made.
    let (status, v) = env
        .json(
            Method::PUT,
            "/api/lessons/larch/boxes/answers",
            Some(&env.lee),
            Some(json!({"answers": ["laptop", "typing"]})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let read = || async {
        let (_, v) = env
            .json(
                Method::GET,
                "/api/lessons/larch/boxes/answers",
                Some(&env.lee),
                None,
            )
            .await;
        v["answers"].clone()
    };
    let results = env
        .statuses(
            &env.lee,
            json!([change(
                "c1",
                "2.0.0",
                "boxes",
                json!(["one", "two"]),
                true,
                now() - 3600
            )]),
        )
        .await;
    assert_eq!(status_of(&results), ["recorded"], "{results:?}");
    assert_eq!(
        env.passes(&env.lee).len(),
        1,
        "the pass is recorded either way"
    );
    assert_eq!(
        read().await,
        json!(["laptop", "typing"]),
        "the newer draft stays"
    );
    // An answer made after the typing replaces it.
    let results = env
        .statuses(
            &env.lee,
            json!([change(
                "c2",
                "2.0.0",
                "boxes",
                json!(["one", "later"]),
                false,
                now() + 60
            )]),
        )
        .await;
    assert_eq!(status_of(&results), ["recorded"], "{results:?}");
    assert_eq!(read().await, json!(["one", "later"]));
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_duplicate_saves_the_boxes() {
    // The events were committed but the draft never saved (the server
    // stopped in between): sending it again saves the boxes.
    let env = two_versions().await;
    let made = now() - 60;
    let body = json!([change(
        "c1",
        "2.0.0",
        "boxes",
        json!(["one", "two"]),
        true,
        made
    )]);
    env.statuses(&env.lee, body.clone()).await;
    // Lose the draft as the crash would have.
    let db = rusqlite::Connection::open(env.data.join("progress.db")).unwrap();
    db.execute("DELETE FROM work_files WHERE name = 'answers.toml'", [])
        .unwrap();
    let again = env.statuses(&env.lee, body).await;
    assert_eq!(status_of(&again), ["duplicate"], "{again:?}");
    let (_, v) = env
        .json(
            Method::GET,
            "/api/lessons/larch/boxes/answers",
            Some(&env.lee),
            None,
        )
        .await;
    assert_eq!(v["answers"], json!(["one", "two"]));
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_body_has_a_byte_budget() {
    let env = two_versions().await;
    let big = "x".repeat(trainer::web::MAX_ANSWERS_BYTES + 1);
    let (status, bytes) = env
        .call(
            Method::POST,
            "/api/offline/answers",
            Some(&env.lee),
            Some((
                "application/json",
                format!("{{\"changes\": [], \"pad\": \"{big}\"}}").into_bytes(),
            )),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::PAYLOAD_TOO_LARGE,
        "{}",
        String::from_utf8_lossy(&bytes)
    );
    // A full batch of the largest answers fits the budget, even with
    // every character JSON-escaped (`\\u00XX`, six bytes) and the fields.
    // The budget the phone batches against: checked as this test builds.
    const _: () = assert!(
        trainer::web::MAX_CHANGES * (6 * trainer::web::MAX_GIVEN_BYTES + 1024)
            <= trainer::web::MAX_ANSWERS_BYTES
    );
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

/// An answer made on a phone for a lesson the server checks without running
/// code is taken even when the lesson isn't offline-tier to this server: a
/// narrower regex scanner in a later version mustn't strand answers phones
/// made under an earlier one (Phase 17 review M3). Here the pattern is
/// outside the phone's subset today.
#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_takes_a_code_free_lesson_outside_the_phone_tier() {
    let env = Env::new();
    let letters = "+++\nkey = \"letters\"\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\n\
         match = \"regex\"\nexpected = \"\\\\p{L}+\"\n+++\n# Letters\n\n## Concept\n\nC.\n\n\
         ## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nLetters only.\n";
    let files = zips::with(
        larch("1.0.0", "blue"),
        "01-start/03-letters/lesson.md",
        letters,
    );
    let files = zips::with(files, "solutions/01-start/03-letters/answer.txt", "abc\n");
    env.import(&files).await;
    let results = env
        .statuses(
            &env.lee,
            json!([
                change("c1", "1.0.0", "letters", json!("abc"), true, now() - 60),
                change("c2", "1.0.0", "letters", json!("a1"), false, now() - 50),
            ]),
        )
        .await;
    assert_eq!(status_of(&results), ["recorded", "recorded"], "{results:?}");
    assert_eq!(results[0]["passed"], true);
    assert_eq!(results[1]["passed"], false);
    let pass = env.passes(&env.lee);
    assert_eq!(pass.len(), 1);
    assert_eq!(pass[0].lesson_id, "larch/letters");
}

/// A phone's verdict for a version this server doesn't keep is checked
/// against the course it does load (Phase 17 review M4): the lesson must
/// exist there and be one a phone checks, and the revision recorded is the
/// server's, not the phone's.
#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_phone_verdict_checked_against_the_loaded_course() {
    let env = Env::with_bundled();
    let c = |id: &str, key: &str, revision: u32| {
        json!({
            "change_id": id, "module_id": "fir", "module_version": "0.5.0",
            "lesson_key": key, "revision": revision, "given": "red", "phone_passed": true,
            "at": now() - 60,
        })
    };
    let results = env
        .statuses(
            &env.lee,
            json!([c("f1", "nope", 1), c("f2", "ver", 1), c("f3", "say", 9)]),
        )
        .await;
    assert_eq!(
        status_of(&results),
        ["refused", "refused", "recorded"],
        "{results:?}"
    );
    assert!(
        results[0]["reason"]
            .as_str()
            .unwrap()
            .contains("no lesson nope"),
        "{results:?}"
    );
    assert!(
        results[1]["reason"]
            .as_str()
            .unwrap()
            .contains("isn't one a phone checks offline"),
        "{results:?}"
    );
    let pass = env.passes(&env.lee);
    assert_eq!(pass.len(), 1);
    assert_eq!(pass[0].lesson_id, "fir/say");
    assert_eq!(pass[0].detail["revision"], 1, "the server's revision");
    let events = env.events(&env.lee);
    let attempt = events.iter().find(|e| e.event_id == "f3").unwrap();
    assert_eq!(attempt.detail["revision"], 1);
}

/// A phone's verdict made at an older revision than the loaded lesson's
/// keeps that older revision, so it doesn't count as a pass of the changed
/// question (PR #62 review). A phone claiming a newer one gets the server's.
#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_phone_verdict_keeps_an_older_revision() {
    let env = Env::with_bundled();
    let c = json!({
        "change_id": "r1", "module_id": "fir", "module_version": "0.5.0",
        "lesson_key": "redo", "revision": 1, "given": "red", "phone_passed": true,
        "at": now() - 60,
    });
    let results = env.statuses(&env.lee, json!([c])).await;
    assert_eq!(status_of(&results), ["recorded"], "{results:?}");
    let pass = env.passes(&env.lee);
    assert_eq!(pass.len(), 1);
    assert_eq!(pass[0].lesson_id, "fir/redo");
    assert_eq!(
        pass[0].detail["revision"], 1,
        "the revision the phone answered"
    );
    let events = env.events(&env.lee);
    let attempt = events.iter().find(|e| e.event_id == "r1").unwrap();
    assert_eq!(attempt.detail["revision"], 1);
}

/// A resend after a lost reply gets "duplicate" with the outcome stored
/// the first time, so the phone can still keep a pass or show a server
/// fail (M8, M10; PR #62 review).
#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_duplicate_carries_the_stored_outcome() {
    let env = Env::with_bundled();
    let c = |id: &str, version: &str, key: &str, given: &str, phone_passed: bool| {
        json!({
            "change_id": id, "module_id": "fir", "module_version": version,
            "lesson_key": key, "revision": 2, "given": given,
            "phone_passed": phone_passed, "at": now() - 60,
        })
    };
    let sent = json!([
        // Checked here: the phone passed it, the server fails it.
        c("d1", "1.0.0", "say", "blue", true),
        // Checked here and passed.
        c("d2", "1.0.0", "say", "red", true),
        // The phone's own verdict, its version gone.
        c("d3", "0.5.0", "redo", "blue", true),
    ]);
    let first = env.statuses(&env.lee, sent.clone()).await;
    assert_eq!(status_of(&first), ["recorded"; 3], "{first:?}");
    let again = env.statuses(&env.lee, sent).await;
    assert_eq!(status_of(&again), ["duplicate"; 3], "{again:?}");
    let passed: Vec<_> = again.iter().map(|r| r["passed"].clone()).collect();
    assert_eq!(
        passed,
        [json!(false), json!(true), json!(true)],
        "{again:?}"
    );
}

/// A resend after a lost reply for a course deleted since: "duplicate"
/// with no `passed`, so the phone doesn't say "Open the lesson to try
/// again" (or mark anything done) for a course it is about to drop
/// (backlog, PR #62 re-review).
#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_duplicate_for_a_deleted_course_has_no_outcome() {
    let env = Env::new();
    env.import(&larch("1.0.0", "blue")).await;
    let sent = json!([
        // The phone passed it; the server fails it.
        change("g1", "1.0.0", "colour", json!("red"), true, now() - 60),
        change("g2", "1.0.0", "colour", json!("blue"), true, now() - 50),
    ]);
    let first = env.statuses(&env.lee, sent.clone()).await;
    assert_eq!(status_of(&first), ["recorded"; 2], "{first:?}");
    assert_eq!(first[0]["passed"], json!(false), "{first:?}");
    env.remove().await;
    assert_eq!(env.loaded(), None);
    let again = env.statuses(&env.lee, sent).await;
    assert_eq!(status_of(&again), ["duplicate"; 2], "{again:?}");
    for r in &again {
        assert!(r.get("passed").is_none(), "{again:?}");
    }
}

/// The same for a course still loaded but no longer shown to this learner
/// (its visibility changed): the phone drops it too, so a duplicate carries
/// no `passed` (Plan 22 review minor: `course_here` ignored visibility).
#[tokio::test(flavor = "multi_thread")]
async fn offline_upload_duplicate_for_a_hidden_course_has_no_outcome() {
    let env = Env::new();
    env.import(&larch("1.0.0", "blue")).await;
    let sent = json!([change(
        "h1",
        "1.0.0",
        "colour",
        json!("red"),
        true,
        now() - 60
    )]);
    let first = env.statuses(&env.lee, sent.clone()).await;
    assert_eq!(status_of(&first), ["recorded"], "{first:?}");
    assert_eq!(first[0]["passed"], json!(false), "{first:?}");
    let (status, v) = env
        .json(
            Method::PUT,
            "/api/manage/courses/larch/visibility",
            Some(&env.fay),
            Some(json!({"mode": "only", "targets": [{"user": env.kim.id}]})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let again = env.statuses(&env.lee, sent.clone()).await;
    assert_eq!(status_of(&again), ["duplicate"], "{again:?}");
    assert!(again[0].get("passed").is_none(), "{again:?}");
    // Kim still sees it: her own resend keeps its outcome.
    let kims = json!([change(
        "k1",
        "1.0.0",
        "colour",
        json!("red"),
        true,
        now() - 30
    )]);
    env.statuses(&env.kim, kims.clone()).await;
    let again = env.statuses(&env.kim, kims).await;
    assert_eq!(again[0]["passed"], json!(false), "{again:?}");
}
