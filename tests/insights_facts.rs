//! Plan 2g Task 1: Insights facts for courses and people (spec §3.3, §3.4,
//! §3.8 and the acceptance examples in §7), folded by the pure
//! `trainer::insights::facts` from the fixture in `support/insights.rs`.

#[path = "support/zips.rs"]
mod zips;

#[path = "support/insights.rs"]
mod insights;

use insights::*;
use serde_json::json;
use trainer::accounts::UserRole;
use trainer::courses::assign::{due_rule, Status};
use trainer::courses::targets::Target;
use trainer::courses::visibility::{Mode, Visibility};
use trainer::insights::{
    active, identity::identity_sets, median_secs, Anomalies, CourseFacts, EventPlay, Facts, Person,
    PersonCourse, Ratio, RuleTag, ACTIVE_WINDOWS, MIN_PEOPLE, STOPPED_AFTER,
};
use trainer::progress::{EventKind, ProgressStore};

fn person<'a>(f: &'a Facts, name: &str) -> &'a Person {
    f.people
        .iter()
        .find(|p| p.username == name)
        .unwrap_or_else(|| panic!("no person {name}"))
}

fn course_of<'a>(f: &'a Facts, name: &str) -> Option<&'a PersonCourse> {
    person(f, name).courses.get(DEMO)
}

fn demo(f: &Facts) -> &CourseFacts {
    f.courses.iter().find(|c| c.id == DEMO).expect("demo")
}

/// Started and Finished over everyone (no filters: the views add them).
fn started_finished(f: &Facts) -> (usize, usize) {
    let of = |pick: fn(&PersonCourse) -> bool| {
        f.people
            .iter()
            .filter(|p| p.courses.get(DEMO).is_some_and(pick))
            .count()
    };
    (of(|c| c.started), of(|c| c.finished))
}

fn passed(f: &Facts, name: &str, key: &str) -> bool {
    course_of(f, name)
        .and_then(|c| c.lessons.get(key))
        .is_some_and(|l| l.current_pass_at.is_some())
}

/// Example 1: a course update un-finishes, a new pass re-finishes.
#[test]
fn ex1_finished_and_revision() {
    let mut fx = Fx::new();
    fx.learner("ana");
    for (i, k) in LESSONS.iter().enumerate() {
        fx.pass("ana", k, 1, (10 - i as i64) * DAY);
    }
    let f = fx.facts();
    assert_eq!(started_finished(&f), (1, 1));
    let c = course_of(&f, "ana").unwrap();
    // First event 10 days ago, last first pass 8 days ago.
    assert_eq!(c.finish_secs, Some(2 * DAY));
    assert!(!c.stopped);

    fx.revise("L2", 2);
    let f = fx.facts();
    assert_eq!(started_finished(&f), (1, 0));
    assert!(passed(&f, "ana", "L1"));
    assert!(!passed(&f, "ana", "L2"), "L2 needs a pass at revision 2");
    assert_eq!(course_of(&f, "ana").unwrap().finish_secs, None);
    assert_eq!(demo(&f).lessons[1].revision, 2);
    assert_eq!(
        demo(&f).lessons[1].revision_since,
        None,
        "nothing at revision 2 yet"
    );

    fx.pass("ana", "L2", 2, DAY);
    let f = fx.facts();
    assert_eq!(started_finished(&f), (1, 1));
    assert!(passed(&f, "ana", "L2"));
    assert_eq!(demo(&f).lessons[1].revision_since, Some(NOW - DAY));
    assert_eq!(course_of(&f, "ana").unwrap().finish_secs, Some(9 * DAY));
}

/// Example 2: a local profile linked to `ben` is Ben.
#[test]
fn ex2_linked_identity_is_one_person() {
    let mut fx = Fx::new();
    fx.learner("ben");
    fx.link("local-ben", "ben");
    fx.pass("local-ben", "L1", 1, 3 * DAY);
    fx.pass("ben", "L2", 1, 2 * DAY);
    let f = fx.facts();
    assert_eq!(started_finished(&f), (1, 0));
    assert_eq!(f.people.len(), 1);
    let c = course_of(&f, "ben").unwrap();
    assert!(c.started && !c.finished && !c.stopped);
    assert!(passed(&f, "ben", "L1") && passed(&f, "ben", "L2"));
    assert!(!passed(&f, "ben", "L3"));
    assert_eq!(person(&f, "ben").last_active, Some(NOW - 2 * DAY));
    assert_eq!(f.anomalies, Anomalies::default());
}

/// Example 3: a table's play is event play only, never a person's.
#[test]
fn ex3_team_play_counts_only_as_event_play() {
    let mut fx = Fx::new();
    fx.learner("cara");
    fx.learner("dev");
    let t = fx.table("event-1", false);
    fx.seat("cara", &t);
    fx.seat("dev", &t);
    for k in LESSONS {
        fx.pass(&t, k, 1, DAY);
    }
    let f = fx.facts();
    assert_eq!(started_finished(&f), (0, 0));
    assert!(course_of(&f, "cara").is_none() && course_of(&f, "dev").is_none());
    assert_eq!(person(&f, "cara").last_active, None);
    assert_eq!(
        demo(&f).event_play,
        EventPlay {
            tables: 1,
            events: 1
        }
    );
    assert_eq!(f.anomalies, Anomalies::default(), "a table is no anomaly");

    fx.pass("cara", "L1", 1, 3600);
    let f = fx.facts();
    assert_eq!(started_finished(&f), (1, 0));
    assert!(course_of(&f, "dev").is_none());
    assert_eq!(demo(&f).event_play.tables, 1);
}

/// Event play counts distinct tables and their distinct events.
#[test]
fn event_play_counts_tables_and_events() {
    let mut fx = Fx::new();
    let a = fx.table("event-1", false);
    let b = fx.table("event-1", false);
    let c = fx.table("event-2", false);
    let quiet = fx.table("event-3", false);
    fx.attempt(&a, "L1", Fail, DAY);
    fx.attempt(&a, "L2", Fail, DAY);
    fx.hinted(&b, "L1", DAY);
    fx.attempt(&c, "L3", Fail, DAY);
    // Another course's play is not demo's.
    fx.attempt(&quiet, "elsewhere/x", Fail, DAY);
    let f = fx.facts();
    assert_eq!(
        demo(&f).event_play,
        EventPlay {
            tables: 3,
            events: 2
        }
    );
}

/// Example 4: a test event's tables count nowhere.
#[test]
fn ex4_test_event_counts_nowhere() {
    let mut fx = Fx::new();
    fx.learner("cara");
    fx.learner("dev");
    let t = fx.table("event-test", true);
    for k in LESSONS {
        fx.pass(&t, k, 1, DAY);
    }
    fx.revise("L1", 2);
    fx.pass(&t, "L1", 2, 3600);
    // A removed course with only test-table events isn't counted either.
    fx.attempt(&t, "old/x", Fail, DAY);
    fx.remove_course("old");
    let f = fx.facts();
    assert_eq!(started_finished(&f), (0, 0));
    assert_eq!(demo(&f).event_play, EventPlay::default());
    assert_eq!(f.removed_with_events, 0);
    assert_eq!(
        demo(&f).lessons[0].revision_since,
        None,
        "a test table's pass says nothing"
    );
    assert!(course_of(&f, "cara").is_none());
}

/// Example 6: Stopped is 14 × 86 400 s without activity, for an
/// unfinished starter.
#[test]
fn ex6_stopped_boundaries() {
    let mut fx = Fx::new();
    for (name, ago) in [
        ("hal", 15 * DAY),
        ("jo", 13 * DAY),
        ("kit", STOPPED_AFTER),
        ("lou", STOPPED_AFTER - 1),
    ] {
        fx.learner(name);
        fx.attempt(name, "L1", Fail, ago);
    }
    fx.learner("ivy");
    for k in LESSONS {
        fx.pass("ivy", k, 1, 20 * DAY);
    }
    let f = fx.facts();
    let stopped = |n: &str| course_of(&f, n).unwrap().stopped;
    assert!(stopped("hal"));
    assert!(!stopped("jo"));
    assert!(stopped("kit"), "exactly 14 days is Stopped");
    assert!(!stopped("lou"));
    assert!(!stopped("ivy"), "a finisher is never Stopped");
    assert!(course_of(&f, "ivy").unwrap().finished);
    assert_eq!(
        f.people
            .iter()
            .filter(|p| p.courses.get(DEMO).is_some_and(|c| c.stopped))
            .count(),
        2
    );
}

/// An open counts as activity: it holds off Stopped and sets Last active.
#[test]
fn opens_are_activity() {
    let mut fx = Fx::new();
    fx.learner("hal");
    fx.attempt("hal", "L1", Fail, 20 * DAY);
    fx.open("hal", "L2", DAY);
    // An open of another course is not demo's.
    fx.open("hal", "demox/L1", 3600);
    let f = fx.facts();
    let c = course_of(&f, "hal").unwrap();
    assert!(c.started && !c.stopped);
    assert_eq!(c.last_at, Some(NOW - DAY));
    assert_eq!(person(&f, "hal").last_active, Some(NOW - DAY));
    assert!(c.lessons.contains_key("L2"));

    // An open alone is activity, not a start.
    let mut fx = Fx::new();
    fx.learner("ora");
    fx.open("ora", "L1", 60);
    let f = fx.facts();
    let c = course_of(&f, "ora").unwrap();
    assert!(!c.started && !c.stopped);
    assert_eq!(c.last_at, Some(NOW - 60));
}

/// Example 7 (facts half): a disabled user is kept, flagged.
#[test]
fn ex7_disabled_flag_is_kept() {
    let mut fx = Fx::new();
    fx.learner("sync-smoke");
    fx.link("smoke-local", "sync-smoke");
    fx.pass("smoke-local", "L1", 1, 2 * DAY);
    fx.disable("sync-smoke");
    let f = fx.facts();
    let p = person(&f, "sync-smoke");
    assert!(p.disabled && !p.staff);
    assert!(p.courses[DEMO].started);
    assert!(passed(&f, "sync-smoke", "L1"));
}

/// Staff is anyone holding admin or facilitator, whatever else they hold.
#[test]
fn staff_is_admin_or_facilitator() {
    let mut fx = Fx::new();
    fx.user("ann", &[UserRole::Learner]);
    fx.user("deploy-admin", &[UserRole::Admin]);
    fx.user("fay", &[UserRole::Facilitator, UserRole::Learner]);
    let f = fx.facts();
    assert!(!person(&f, "ann").staff);
    assert!(person(&f, "deploy-admin").staff);
    assert!(person(&f, "fay").staff);
    assert_eq!(person(&f, "fay").display_name, "Fay");
}

/// Example 10 (facts half): a hidden course is listed with full facts; a
/// removed course with events is counted, and its events count nowhere.
#[test]
fn ex10_hidden_listed_removed_counted() {
    let mut fx = Fx::new();
    fx.learner("max");
    fx.learner("ned");
    let rule = Visibility {
        mode: Mode::Only(vec![Target::Group("g1".into())]),
    };
    fx.hide(DEMO, Some(rule.clone()));
    fx.pass("max", "L1", 1, DAY);
    // `old` is removed and has events; `gone` is removed and has none.
    fx.attempt("ned", "old/x", Fail, 3600);
    fx.remove_course("old");
    fx.remove_course("gone");
    // `elsewhere` is a course this server doesn't host.
    fx.attempt("ned", "elsewhere/y", Fail, 60);
    let f = fx.facts();
    assert_eq!(demo(&f).visibility, Some(RuleTag::Rule(rule)));
    assert_eq!(started_finished(&f), (1, 0));
    assert_eq!(f.removed_with_events, 1);
    assert_eq!(
        f.courses.len(),
        1,
        "removed and unhosted courses aren't listed"
    );
    let ned = person(&f, "ned");
    assert!(ned.courses.is_empty());
    assert_eq!(
        ned.last_active, None,
        "removed courses' events count nowhere"
    );
}

/// A removed id that is loaded again (a bundled module shadowing it) is
/// a listed course, not a removed one.
#[test]
fn loaded_course_is_never_counted_removed() {
    let mut fx = Fx::new();
    fx.learner("max");
    fx.attempt("max", "L1", Fail, DAY);
    fx.removed.insert(DEMO.into());
    let f = fx.facts();
    assert_eq!(f.removed_with_events, 0);
    assert_eq!(f.courses.len(), 1);
    assert!(course_of(&f, "max").unwrap().started);
}

/// A rule that can't be read is shown as such (ruling S8); `All` is no tag.
#[test]
fn unreadable_rule_is_tagged() {
    let mut fx = Fx::new();
    fx.hide(DEMO, None);
    assert_eq!(demo(&fx.facts()).visibility, Some(RuleTag::Unreadable));
    fx.hide(DEMO, Some(Visibility::ALL));
    assert_eq!(demo(&fx.facts()).visibility, None);
}

/// The course's own facts: lessons in order, titles, goals, version.
#[test]
fn course_facts_describe_the_active_version() {
    let mut fx = Fx::new();
    fx.active_since.insert(DEMO.into(), NOW - 40 * DAY);
    fx.rows_read_extra = 2;
    fx.skipped_rows = 2;
    fx.learner("ann");
    fx.attempt("ann", "L1", Fail, DAY);
    let f = fx.facts();
    let c = demo(&f);
    assert_eq!(c.title, DEMO_TITLE);
    assert_eq!(c.version, DEMO_VERSION);
    assert_eq!(c.active_since, Some(NOW - 40 * DAY));
    let keys: Vec<&str> = c.lessons.iter().map(|l| l.key.as_str()).collect();
    assert_eq!(keys, LESSONS);
    assert_eq!(c.lessons[0].title, "Lesson L1");
    assert!(c.lessons.iter().all(|l| l.chapter_title == CHAPTER_TITLE));
    assert!(c.lessons[0].goals.is_empty());
    assert_eq!(c.lessons[2].goals, L3_GOALS);
    assert_eq!(f.computed_at, NOW);
    assert_eq!((f.rows_read, f.skipped_rows), (3, 2));
}

/// `revision_since` is the first event recording the current revision.
#[test]
fn revision_since_is_the_first_event_at_the_revision() {
    let mut fx = Fx::new();
    fx.learner("ann");
    fx.learner("bob");
    fx.pass("ann", "L3", 1, 9 * DAY);
    fx.revise("L3", 3);
    fx.hinted("bob", "L3", 5 * DAY); // at revision 3
    fx.pass("ann", "L3", 3, 2 * DAY);
    // A pass at a later revision than loaded doesn't record the current one.
    fx.pass_only("ann", "L1", 2, 7 * DAY);
    // An attempt carrying a revision counts; a string revision doesn't.
    fx.revise("L2", 2);
    fx.event(
        "bob",
        "L2",
        EventKind::Attempt,
        json!({"passed": false, "revision": "2"}),
        8 * DAY,
    );
    fx.event(
        "bob",
        "L2",
        EventKind::Attempt,
        json!({"passed": false, "revision": 2}),
        6 * DAY,
    );
    let f = fx.facts();
    let c = demo(&f);
    assert_eq!(c.lessons[0].revision_since, None, "revision 1");
    assert_eq!(c.lessons[1].revision_since, Some(NOW - 6 * DAY));
    assert_eq!(c.lessons[2].revision_since, Some(NOW - 5 * DAY));
}

/// `older_version`: an activity event recorded against another version.
#[test]
fn older_version_is_flagged() {
    let mut fx = Fx::new();
    fx.learner("ann");
    fx.learner("bob");
    fx.event_version = "0.9.0".into();
    fx.attempt("ann", "L1", Fail, 5 * DAY);
    fx.event_version = DEMO_VERSION.into();
    fx.attempt("ann", "L1", Fail, DAY);
    fx.attempt("bob", "L1", Fail, DAY);
    let f = fx.facts();
    assert!(course_of(&f, "ann").unwrap().older_version);
    assert!(!course_of(&f, "bob").unwrap().older_version);
}

/// Started needs an attempt (any key, any outcome); hints and reveals
/// alone don't start a course. Keys the active version lacks still
/// count as activity, but no fact is keyed by them (ruling S19).
#[test]
fn started_needs_an_attempt() {
    let mut fx = Fx::new();
    for n in ["ann", "bob", "cy", "dot"] {
        fx.learner(n);
    }
    fx.hinted("ann", "L1", DAY);
    fx.revealed("ann", "L2", DAY);
    fx.attempt("bob", "L1", Blank, DAY);
    fx.attempt("cy", "L1", Fault, DAY);
    fx.attempt("dot", "demo/ZEBRA-7731", Fail, 3600);
    let f = fx.facts();
    assert!(!course_of(&f, "ann").unwrap().started);
    assert!(course_of(&f, "bob").unwrap().started);
    assert!(course_of(&f, "cy").unwrap().started);
    let dot = course_of(&f, "dot").unwrap();
    assert!(dot.started);
    assert_eq!(dot.last_at, Some(NOW - 3600));
    assert!(dot.lessons.is_empty());
    let all = serde_json::to_string(&f).unwrap();
    assert!(!all.contains("ZEBRA"), "{all}");

    // Nor from a device id, a version or an unloaded course id.
    let mut fx = Fx::new();
    fx.learner("dot");
    let mut e = fx.attempt("dot", "L1", Fail, 3600);
    e.device_id = "ZEBRA-dev".into();
    e.module_version = "ZEBRA-1.0".into();
    *fx.events.last_mut().unwrap() = e;
    fx.attempt("dot", "ZEBRA-course/x", Fail, 60);
    fx.open("dot", "ZEBRA-course/x", 30);
    let f = fx.facts();
    assert!(course_of(&f, "dot").unwrap().older_version);
    let all = format!("{} {f:?}", serde_json::to_string(&f).unwrap());
    assert!(!all.contains("ZEBRA"), "{all}");

    // Synced passes on every lesson, with no attempt: not Started, so not
    // Finished either.
    let mut fx = Fx::new();
    fx.learner("eve");
    for k in LESSONS {
        fx.pass_only("eve", k, 1, DAY);
    }
    let f = fx.facts();
    let eve = course_of(&f, "eve").unwrap();
    assert!(!eve.started && !eve.finished && eve.finish_secs.is_none());
    assert!(passed(&f, "eve", "L3"));
}

/// Identity sets agree with `ProgressStore::identity_set`, for everyone
/// at once, including chains, a refused `team:` link and a set shared by
/// two users.
#[test]
fn identity_sets_match_identity_set() {
    let mut fx = Fx::new();
    for n in ["ann", "bob", "cat", "dan"] {
        fx.learner(n);
    }
    // A chain: laptop-1 → ann ← laptop-2, and laptop-3 → laptop-2.
    fx.link("laptop-1", "ann");
    fx.link("laptop-2", "ann");
    fx.link("laptop-3", "laptop-2");
    // A table never joins a set, either way round.
    fx.link("team:t9", "bob");
    fx.link("bob-phone", "team:t9");
    // Two users sharing a local id (claim_link prevents it; it's an anomaly).
    fx.link("shared", "bob");
    fx.link("shared", "cat");
    // Not string ids: no link.
    fx.event(
        "odd",
        "",
        EventKind::LearnerLinked,
        json!({"local_id": "odd", "server_id": 7}),
        DAY,
    );
    fx.event(
        "dan-tab",
        "",
        EventKind::LearnerLinked,
        json!({"local_id": "dan-tab"}),
        DAY,
    );
    fx.attempt("laptop-3", "L1", Fail, DAY);
    fx.attempt("stray", "L1", Fail, DAY);
    fx.attempt("team:t9", "L1", Fail, DAY);

    let (sets, anomalies) = identity_sets(&fx.events, &fx.users);
    let dir = tempfile::tempdir().unwrap();
    let store = ProgressStore::open(&dir.path().join("p.db")).unwrap();
    store.append_all(&fx.events).unwrap();
    for u in &fx.users {
        assert_eq!(
            sets[&u.id],
            store.identity_set(&u.id).unwrap(),
            "{}",
            u.username
        );
    }
    assert_eq!(sets.len(), fx.users.len());
    assert_eq!(sets[&user_id("ann")].len(), 4);
    assert_eq!(
        anomalies,
        Anomalies {
            shared_sets: 1,
            // stray, odd, dan-tab and bob-phone; never team:t9.
            unlinked_ids: 4,
        }
    );
    // The shared set's events count for both users.
    fx.attempt("shared", "L2", Fail, 3600);
    let f = fx.facts();
    assert!(course_of(&f, "bob").unwrap().started);
    assert!(course_of(&f, "cat").unwrap().started);
    assert!(course_of(&f, "ann").unwrap().started, "through laptop-3");
    assert_eq!(f.anomalies.shared_sets, 1);
}

/// Review Focus 3: rolling back to a lower revision keeps finishers.
#[test]
fn rollback_keeps_finishers() {
    let mut fx = Fx::new();
    fx.learner("ana");
    for k in LESSONS {
        fx.revise(k, 2);
    }
    for k in LESSONS {
        fx.pass("ana", k, 2, 2 * DAY);
    }
    assert_eq!(started_finished(&fx.facts()), (1, 1));
    for k in LESSONS {
        fx.revise(k, 1);
    }
    let f = fx.facts();
    assert_eq!(started_finished(&f), (1, 1));
    assert_eq!(course_of(&f, "ana").unwrap().finish_secs, Some(0));
}

/// Ruling S18: after a rollback, a pass whose attempts all carry the
/// higher revision has no counted attempt. It is left out of the median
/// and the first-time share, and the figure is approximate.
#[test]
fn rollback_leaves_uncounted_passes_out_of_the_median() {
    use trainer::insights::{views::lesson_view, Filter};
    let mut fx = Fx::new();
    fx.learner("bo");
    fx.revise("L1", 2);
    fx.attempt_rev("bo", "L1", Pass, json!(2), 2 * DAY);
    fx.pass_only("bo", "L1", 2, 2 * DAY);
    fx.revise("L1", 1);
    let f = fx.facts();
    let l = &course_of(&f, "bo").unwrap().lessons["L1"];
    assert!(l.current_pass_at.is_some());
    assert_eq!(l.attempts_before_pass, None);
    assert!(l.abp_approximate);
    let v = lesson_view(&f, DEMO, "L1", &Filter::default()).unwrap();
    assert_eq!(v.attempts_median, None);
    assert_eq!(v.first_time, Ratio::new(0, 0));
    assert!(v.abp_approximate);
    assert_eq!(v.pass_rate, Ratio::new(1, 1));
}

/// Windows are durations back from `now`, and future times are clamped.
#[test]
fn windows_are_durations() {
    let week = ACTIVE_WINDOWS[0];
    assert_eq!(week, 7 * DAY);
    assert_eq!(ACTIVE_WINDOWS[1], 30 * DAY);
    assert!(active(Some(NOW - (week - 1)), NOW, week));
    assert!(!active(Some(NOW - week), NOW, week));
    assert!(!active(None, NOW, week));

    let mut fx = Fx::new();
    fx.learner("zed");
    fx.attempt("zed", "L1", Fail, -300);
    let f = fx.facts();
    let c = course_of(&f, "zed").unwrap();
    assert_eq!(c.last_at, Some(NOW + 300));
    assert!(active(c.last_at, NOW, week));
    assert!(!c.stopped);

    // Passes recorded under another module id (lesson ids still match)
    // finish the course before its first course event, 300 s ahead.
    let mut fx = Fx::new();
    fx.learner("zed");
    fx.attempt("zed", "L1", Fail, -300);
    for k in LESSONS {
        let mut e = fx.event("zed", k, EventKind::Passed, json!({"revision": 1}), 100);
        e.module_id = "renamed".into();
        *fx.events.last_mut().unwrap() = e;
    }
    let f = fx.facts();
    let c = course_of(&f, "zed").unwrap();
    assert!(c.finished);
    assert_eq!(c.finish_secs, Some(0));
}

#[test]
fn ratio_and_median_rules() {
    assert_eq!(MIN_PEOPLE, 5);
    assert_eq!(Ratio::new(2, 3).pct, None);
    assert_eq!(Ratio::new(1, 8).pct, Some(13));
    assert_eq!(Ratio::new(0, 0).pct, None);
    assert_eq!(Ratio::new(1, 5).pct, Some(20));
    assert_eq!(Ratio::new(1, 200).pct, Some(1), "0.5 rounds half up");
    assert_eq!(Ratio::new(1, 201).pct, Some(0));
    assert_eq!(Ratio::new(5, 5).pct, Some(100));
    assert_eq!(median_secs(&mut [4, 1, 3, 2]), Some(2));
    assert_eq!(median_secs(&mut [3, 1, 2]), Some(2));
    assert_eq!(median_secs(&mut [7]), Some(7));
    assert_eq!(median_secs(&mut [1, 4]), Some(2));
    assert_eq!(median_secs(&mut []), None);
}

/// Assignment facts follow `assign`'s rules over the person's identity
/// set (ruling S10: one due rule).
#[test]
fn assignment_facts_follow_assign_rules() {
    let mut fx = Fx::new();
    for n in ["ann", "bob", "cy", "dot"] {
        fx.learner(n);
    }
    fx.link("ann-laptop", "ann");
    fx.pass("ann-laptop", "L1", 1, 3 * DAY);
    fx.pass("ann", "L2", 1, 2 * DAY);
    for k in LESSONS {
        fx.pass("cy", k, 1, DAY);
    }
    let whole = fx.assign(DEMO, None, &["ann", "bob", "cy"], Some("2026-11-01"));
    let missing = fx.assign(DEMO, Some(&["01-start", "99-gone"]), &["ann"], None);
    let removed = fx.assign("old", None, &["ann"], Some("2026-11-01"));
    let f = fx.facts();

    let a = &person(&f, "ann").assignments;
    assert_eq!(a.len(), 2, "the unloaded course's assignment is left out");
    assert!(a.iter().all(|x| x.assignment_id != removed));
    let w = a.iter().find(|x| x.assignment_id == whole).unwrap();
    assert_eq!(w.course, DEMO);
    assert_eq!(
        (w.done, w.total, w.status, w.due_on.as_deref(), w.due),
        (2, 3, Status::InProgress, Some("2026-11-01"), true)
    );
    let m = a.iter().find(|x| x.assignment_id == missing).unwrap();
    assert_eq!(
        (m.done, m.total, m.status, m.due),
        (2, 3, Status::ChaptersMissing, false)
    );

    let b = &person(&f, "bob").assignments[0];
    assert_eq!((b.done, b.status, b.due), (0, Status::NotStarted, true));
    let c = &person(&f, "cy").assignments[0];
    assert_eq!((c.done, c.status, c.due), (3, Status::Done, false));
    assert!(person(&f, "dot").assignments.is_empty());

    for p in &f.people {
        for x in &p.assignments {
            assert_eq!(
                x.due,
                due_rule(x.due_on.as_deref(), x.done, x.total, x.status)
            );
        }
    }
}

/// The demo course is a real package: it validates clean, so a later
/// task can import it.
#[test]
fn demo_package_validates_clean() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join(DEMO);
    write_course(&root, &demo_files([1, 2, 1]));
    let r = trainer::validate::validate_module(&root);
    assert!(r.diagnostics.is_empty(), "{:#?}", r.diagnostics);
    assert!(!demo_zip([1, 1, 1]).is_empty());
}
