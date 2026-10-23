//! Plan 2g Task 2: lesson metrics, the four views and their filters (spec
//! §3.2, §3.3 and acceptance examples 5, 15, 16 and 18), from the pure
//! `trainer::insights` core over the fixture in `support/insights.rs`.

#[path = "support/zips.rs"]
mod zips;

#[path = "support/insights.rs"]
mod insights;

use insights::*;
use serde_json::{json, Value};
use trainer::accounts::UserRole;
use trainer::courses::targets::Target;
use trainer::courses::visibility::{Mode, Visibility};
use trainer::insights::views::{
    courses_view, funnel_view, lesson_view, people_view, CourseRow, FunnelRow, FunnelView,
    LessonView, StuckOn,
};
use trainer::insights::{median_f64, Facts, Filter, PersonLesson, Ratio, TimeFrom};
use trainer::progress::{attempt_revision, Event, EventKind};

fn lesson<'a>(f: &'a Facts, name: &str, key: &str) -> &'a PersonLesson {
    f.people
        .iter()
        .find(|p| p.username == name)
        .and_then(|p| p.courses.get(DEMO))
        .and_then(|c| c.lessons.get(key))
        .unwrap_or_else(|| panic!("no {name} on {key}"))
}

fn stuck(f: &Facts, name: &str, key: &str) -> bool {
    lesson(f, name, key).stuck_since.is_some()
}

fn funnel(f: &Facts) -> FunnelView {
    funnel_view(f, DEMO, &Filter::default()).expect("demo is loaded")
}

fn row<'a>(v: &'a FunnelView, key: &str) -> &'a FunnelRow {
    v.rows.iter().find(|r| r.key == key).expect("a lesson row")
}

fn detail(f: &Facts, key: &str) -> LessonView {
    lesson_view(f, DEMO, key, &Filter::default()).expect("a demo lesson")
}

fn demo_row(f: &Facts, filter: &Filter) -> CourseRow {
    courses_view(f, filter)
        .courses
        .into_iter()
        .find(|c| c.id == DEMO)
        .expect("demo row")
}

fn stuck_names(v: &LessonView) -> Vec<&str> {
    v.stuck.iter().map(|s| s.username.as_str()).collect()
}

/// Example 5: who is Stuck, and who isn't.
#[test]
fn ex5_stuck_rules() {
    let mut fx = Fx::new();
    for n in ["eve", "fay", "gus", "hana", "ian"] {
        fx.learner(n);
    }
    for ago in [3, 2, 1] {
        fx.attempt("eve", "L2", Fail, ago * DAY);
    }
    fx.attempt("fay", "L2", Fail, 3 * DAY);
    fx.attempt("fay", "L2", Fail, 2 * DAY);
    fx.attempt("fay", "L2", Fault, DAY);
    fx.revealed("gus", "L3", DAY);
    fx.revealed("hana", "L3", 2 * DAY);
    fx.pass("hana", "L3", 1, DAY);
    for ago in [17, 16, 15] {
        fx.attempt("ian", "L2", Fail, ago * DAY);
    }
    let f = fx.facts();

    assert!(stuck(&f, "eve", "L2"));
    assert_eq!(lesson(&f, "eve", "L2").failed, 3);
    assert_eq!(
        lesson(&f, "eve", "L2").stuck_since,
        Some(NOW - DAY),
        "the third failed attempt"
    );
    assert!(!stuck(&f, "fay", "L2"), "a fault is not a failure");
    assert_eq!(lesson(&f, "fay", "L2").failed, 2);
    assert!(stuck(&f, "gus", "L3"));
    assert_eq!(lesson(&f, "gus", "L3").stuck_since, Some(NOW - DAY));
    assert!(!stuck(&f, "hana", "L3"));
    assert!(lesson(&f, "hana", "L3").needed_answer);
    assert!(lesson(&f, "ian", "L2").failed == 3 && !stuck(&f, "ian", "L2"));

    let v = funnel(&f);
    assert_eq!(
        (
            row(&v, "L1").stuck,
            row(&v, "L2").stuck,
            row(&v, "L3").stuck
        ),
        (0, 1, 1)
    );
    assert_eq!(stuck_names(&detail(&f, "L2")), ["eve"]);
    let l3 = detail(&f, "L3");
    assert_eq!(stuck_names(&l3), ["gus"]);
    assert_eq!(l3.stuck[0].since, NOW - DAY);
    assert_eq!(l3.needed_answer, Ratio::new(1, 1));
    assert_eq!(l3.needed_answer.n, 1);

    let people = people_view(&f, &Filter::default()).people;
    let p = |n: &str| people.iter().find(|p| p.username == n).unwrap();
    assert_eq!(
        p("eve").stuck_on,
        [StuckOn {
            course: DEMO.into(),
            key: "L2".into(),
            title: "Lesson L2".into()
        }]
    );
    assert_eq!(p("ian").stopped, [DEMO]);
    assert!(p("ian").stuck_on.is_empty(), "Stopped, never also Stuck");
    assert!(p("fay").stuck_on.is_empty() && p("hana").stuck_on.is_empty());
}

/// Plan 5 Task 1: a struggle before a pass at an older revision does not
/// re-stick the person once the lesson is revised; only what came after
/// that pass counts toward Stuck.
#[test]
fn revision_bump_does_not_restick_a_past_struggle() {
    let mut fx = Fx::new();
    fx.learner("ana");
    for ago in [10, 9, 8] {
        fx.attempt("ana", "L2", Fail, ago * DAY);
    }
    fx.pass("ana", "L2", 1, 7 * DAY);
    fx.attempt("ana", "L3", Fail, DAY);
    fx.revise("L2", 2);
    let f = fx.facts();
    let l = lesson(&f, "ana", "L2");
    assert_eq!(l.stuck_since, None);
    assert_eq!(l.failed, 3, "failures are still counted");
    assert!(detail(&f, "L2").stuck.is_empty());
    let people = people_view(&f, &Filter::default()).people;
    let ana = people.iter().find(|p| p.username == "ana").unwrap();
    assert!(ana.stuck_on.iter().all(|s| s.key != "L2"));
    assert!(ana.stopped.is_empty());

    for ago in [3, 2, 1] {
        fx.attempt("ana", "L2", Fail, ago * DAY);
    }
    let f = fx.facts();
    assert_eq!(lesson(&f, "ana", "L2").stuck_since, Some(NOW - DAY));
    assert_eq!(stuck_names(&detail(&f, "L2")), ["ana"]);
}

/// With two revision bumps, only failures after the latest older-revision
/// pass count.
#[test]
fn two_bumps_count_from_the_latest_old_pass() {
    let mut fx = Fx::new();
    fx.learner("ana");
    fx.pass("ana", "L2", 1, 20 * DAY);
    for ago in [15, 14, 13] {
        fx.attempt("ana", "L2", Fail, ago * DAY);
    }
    fx.pass("ana", "L2", 2, 12 * DAY);
    fx.attempt("ana", "L2", Fail, 2 * DAY);
    fx.attempt("ana", "L3", Fail, DAY);
    fx.revise("L2", 3);
    assert!(!stuck(&fx.facts(), "ana", "L2"));

    fx.attempt("ana", "L2", Fail, DAY);
    fx.attempt("ana", "L2", Fail, DAY);
    let f = fx.facts();
    assert!(stuck(&f, "ana", "L2"));
    assert_eq!(lesson(&f, "ana", "L2").stuck_since, Some(NOW - DAY));
}

/// A reveal before an older-revision pass is forgiven; one after it sticks.
#[test]
fn reveal_after_an_old_pass_is_stuck() {
    let mut fx = Fx::new();
    fx.learner("ana");
    fx.revealed("ana", "L2", 9 * DAY);
    fx.pass("ana", "L2", 1, 8 * DAY);
    fx.attempt("ana", "L3", Fail, DAY);
    fx.revise("L2", 2);
    let f = fx.facts();
    assert!(!stuck(&f, "ana", "L2"));
    assert!(lesson(&f, "ana", "L2").revealed_any);

    fx.revealed("ana", "L2", 2 * DAY);
    let f = fx.facts();
    assert_eq!(lesson(&f, "ana", "L2").stuck_since, Some(NOW - 2 * DAY));
}

/// Example 18: blank attempts (nothing typed) never make anyone Stuck.
#[test]
fn ex18_blank_attempts_never_stick() {
    let mut fx = Fx::new();
    fx.learner("bo");
    for ago in [3, 2, 1] {
        fx.attempt("bo", "L1", Blank, ago * 3600);
    }
    let f = fx.facts();
    let l = lesson(&f, "bo", "L1");
    assert!(l.attempted);
    assert_eq!(l.failed, 0);
    assert!(l.stuck_since.is_none());
    assert_eq!(row(&funnel(&f), "L1").stuck, 0);
    assert_eq!(
        demo_row(&f, &Filter::default()).started,
        1,
        "still activity"
    );
}

/// Example 15, the compute half: lesson time runs from the first open.
#[test]
fn ex15_lesson_time_from_open() {
    let mut fx = Fx::new();
    for (i, n) in ["kim", "lee", "max"].iter().enumerate() {
        fx.learner(n);
        let ago = 10_000 + i as i64 * 100;
        fx.open(n, "L1", ago);
        fx.open(n, "L1", ago - 600); // a later open changes nothing
        fx.pass(n, "L1", 1, ago - 2400);
    }
    let f = fx.facts();
    assert_eq!(lesson(&f, "kim", "L1").time, Some((2400, TimeFrom::Open)));
    let v = detail(&f, "L1");
    assert_eq!(v.median_time_secs, Some(2400));
    assert_eq!((v.timed_from_open, v.timed_from_first_event), (3, 0));

    // Without an open at or before the pass, time runs from the first
    // attempt, hint or reveal; an open after the pass doesn't count.
    fx.learner("ned");
    fx.hinted("ned", "L1", 5000);
    fx.attempt("ned", "L1", Fail, 4000);
    fx.pass("ned", "L1", 1, 3000);
    fx.open("ned", "L1", 2000);
    let f = fx.facts();
    assert_eq!(
        lesson(&f, "ned", "L1").time,
        Some((2000, TimeFrom::FirstEvent))
    );
    let v = detail(&f, "L1");
    assert_eq!((v.timed_from_open, v.timed_from_first_event), (3, 1));
    assert_eq!(v.median_time_secs, Some(2400), "2000, 2400, 2400, 2400");
}

/// Under three people timed there is no median time.
#[test]
fn median_time_needs_three_people() {
    let mut fx = Fx::new();
    for n in ["kim", "lee"] {
        fx.learner(n);
        fx.open(n, "L1", 5000);
        fx.pass(n, "L1", 1, 1000);
    }
    let v = detail(&fx.facts(), "L1");
    assert_eq!(v.median_time_secs, None);
    assert_eq!(v.timed_from_open, 2);
}

/// Example 16, the compute half: "approximate" while any counted attempt
/// has no revision, and not once all do.
#[test]
fn ex16_approximate_label() {
    let mut fx = Fx::new();
    fx.revise("L1", 2);
    fx.learner("bo");
    // An attempt at the old revision isn't counted.
    fx.attempt_rev("bo", "L1", Fail, json!(1), 4 * DAY);
    fx.attempt_rev("bo", "L1", Fail, json!(2), 3 * DAY);
    fx.attempt_rev("bo", "L1", Pass, json!(2), 2 * DAY);
    fx.pass_only("bo", "L1", 2, 2 * DAY);
    let f = fx.facts();
    let l = lesson(&f, "bo", "L1");
    assert_eq!(l.attempts_before_pass, Some(2));
    assert!(!l.abp_approximate);
    let v = detail(&f, "L1");
    assert!(!v.abp_approximate);
    assert_eq!(v.attempts_median, Some(2.0));

    fx.learner("cy");
    fx.attempt("cy", "L1", Fail, 3 * DAY); // an older app: no revision
    fx.attempt_rev("cy", "L1", Pass, json!(2), DAY);
    fx.pass_only("cy", "L1", 2, DAY);
    let f = fx.facts();
    let l = lesson(&f, "cy", "L1");
    assert_eq!(l.attempts_before_pass, Some(2));
    assert!(l.abp_approximate);
    let v = detail(&f, "L1");
    assert!(v.abp_approximate, "one revision-less attempt contributes");
    assert_eq!(v.attempts_median, Some(2.0));
}

/// Review Focus 2: a revision that isn't an unsigned integer is absent,
/// never revision 0 and never a parse failure.
#[test]
fn malformed_attempt_revision_is_absent() {
    let mut fx = Fx::new();
    fx.learner("bo");
    let at = |fx: &mut Fx, v: Value| fx.attempt_rev("bo", "L1", Fail, v, DAY);
    for bad in [json!("2"), json!(-1), json!(2.5), Value::Null] {
        let e: Event = at(&mut fx, bad.clone());
        assert_eq!(attempt_revision(&e), None, "{bad}");
    }
    assert_eq!(attempt_revision(&at(&mut fx, json!(2))), Some(2));
    assert_eq!(attempt_revision(&fx.attempt("bo", "L1", Fail, DAY)), None);

    // At revision 2: the four malformed attempts and the bare one are
    // counted (approximate); the one at revision 2 is counted exactly.
    let mut fx = Fx::new();
    fx.revise("L1", 2);
    fx.learner("bo");
    for bad in [json!("2"), json!(-1), json!(2.5), Value::Null] {
        fx.attempt_rev("bo", "L1", Fail, bad, 2 * DAY);
    }
    fx.attempt_rev("bo", "L1", Pass, json!(2), DAY);
    fx.pass_only("bo", "L1", 2, DAY);
    let f = fx.facts();
    let l = lesson(&f, "bo", "L1");
    assert_eq!(l.failed, 4);
    assert_eq!(l.attempts_before_pass, Some(5));
    assert!(l.abp_approximate);
}

/// Review Focus 5: failing after a pass isn't Stuck, and leaves
/// attempts-before-pass alone; the failures still count.
#[test]
fn fail_after_pass_is_not_stuck() {
    let mut fx = Fx::new();
    fx.learner("bo");
    fx.pass("bo", "L2", 1, 5 * DAY);
    for ago in [4, 3, 2] {
        fx.attempt("bo", "L2", Fail, ago * DAY);
    }
    let f = fx.facts();
    let l = lesson(&f, "bo", "L2");
    assert!(l.stuck_since.is_none());
    assert_eq!(l.failed, 3);
    assert_eq!(l.attempts_before_pass, Some(1));
    let v = detail(&f, "L2");
    assert_eq!(v.attempts_median, Some(1.0));
    assert_eq!(v.first_time, Ratio::new(1, 1));
    assert!(v.stuck.is_empty());
    // M17: the later failures still count in failure reasons.
    assert_eq!(
        l.reasons.iter().collect::<Vec<_>>(),
        [(&(None, trainer::insights::Reason::Other), &3)]
    );
    let rows: Vec<(&str, u32, usize)> = v
        .reasons
        .iter()
        .map(|r| (r.label.as_str(), r.attempts, r.people))
        .collect();
    assert_eq!(rows, [("Other (check message)", 3, 1)]);
}

/// Pass, hint and reveal rates are over the lesson's attempters; hints
/// and reveals count at the current revision only.
#[test]
fn lesson_rates_are_over_attempters() {
    let mut fx = Fx::new();
    fx.revise("L1", 2);
    for n in ["a", "b", "c", "d", "e", "f"] {
        fx.learner(n);
    }
    for n in ["a", "b", "c", "d", "e"] {
        fx.attempt(n, "L1", Fail, 3 * DAY);
    }
    fx.pass("a", "L1", 2, DAY);
    fx.pass("b", "L1", 2, DAY);
    fx.pass("c", "L1", 1, DAY); // an old revision's pass isn't current
    fx.hinted("a", "L1", 2 * DAY);
    fx.event(
        "b",
        "L1",
        EventKind::Hinted,
        json!({"revision": 1}),
        2 * DAY,
    );
    fx.revealed("d", "L1", 2 * DAY);
    // A reveal by someone who never attempted the lesson: not in the rates.
    fx.revealed("f", "L1", 2 * DAY);
    let f = fx.facts();
    let v = detail(&f, "L1");
    assert_eq!(v.pass_rate, Ratio::new(2, 5));
    assert_eq!(v.hint_rate, Ratio::new(1, 5));
    assert_eq!(v.reveal_rate, Ratio::new(1, 5));
    assert_eq!(v.needed_answer, Ratio::new(0, 2));
    assert!(!lesson(&f, "b", "L1").hinted_current);
    assert!(lesson(&f, "f", "L1").revealed_any && !lesson(&f, "f", "L1").attempted);
    assert_eq!(v.revision, 2);
    assert_eq!(v.title, "Lesson L1");
    assert_eq!(stuck_names(&v), ["d", "f"]);
}

/// Stall flags: a drop of 15 points, or a fifth of attempters Stuck,
/// with at least five starters.
#[test]
fn stall_flags() {
    let names: Vec<String> = (0..10).map(|i| format!("p{i}")).collect();
    let flags = |v: &FunnelView| -> Vec<bool> { v.rows.iter().map(|r| r.stall).collect() };

    // Six starters: 6, 5 and 3 passes (100%, 83%, 50%).
    let mut fx = Fx::new();
    for (i, n) in names.iter().take(6).enumerate() {
        fx.learner(n);
        fx.pass(n, "L1", 1, 3 * DAY);
        if i < 5 {
            fx.pass(n, "L2", 1, 2 * DAY);
        }
        if i < 3 {
            fx.pass(n, "L3", 1, DAY);
        }
    }
    let v = funnel(&fx.facts());
    assert_eq!(v.starters, 6);
    assert_eq!(row(&v, "L2").passed.pct, Some(83));
    assert_eq!(flags(&v), [false, true, true]);
    assert_eq!(v.stall_points, ["L2", "L3"]);

    // Ten starters at 10, 9 and 9 (drops of 10 and 0): nothing.
    let mut fx = Fx::new();
    for (i, n) in names.iter().enumerate() {
        fx.learner(n);
        fx.pass(n, "L1", 1, 3 * DAY);
        if i < 9 {
            fx.pass(n, "L2", 1, 2 * DAY);
            fx.pass(n, "L3", 1, DAY);
        }
    }
    let v = funnel(&fx.facts());
    assert_eq!(flags(&v), [false, false, false]);
    assert!(v.stall_points.is_empty());

    // A drop of exactly 15 points flags: twenty starters, 20 then 17.
    let mut fx = Fx::new();
    for i in 0..20 {
        let n = format!("q{i}");
        fx.learner(&n);
        fx.pass(&n, "L1", 1, 3 * DAY);
        if i < 17 {
            fx.pass(&n, "L2", 1, 2 * DAY);
            fx.pass(&n, "L3", 1, DAY);
        }
    }
    let v = funnel(&fx.facts());
    assert_eq!(row(&v, "L2").passed.pct, Some(85));
    assert_eq!(flags(&v), [false, true, false]);

    // Four starters, however steep: nothing.
    let mut fx = Fx::new();
    for n in names.iter().take(4) {
        fx.learner(n);
        fx.pass(n, "L1", 1, 3 * DAY);
    }
    assert_eq!(flags(&funnel(&fx.facts())), [false, false, false]);

    // D9: the first row's previous is 100, so ten starters with L1
    // passed by 8 (80%) flag L1.
    let mut fx = Fx::new();
    for (i, n) in names.iter().enumerate() {
        fx.learner(n);
        if i < 8 {
            fx.pass(n, "L1", 1, 3 * DAY);
        } else {
            fx.attempt(n, "L1", Fail, 3 * DAY);
        }
    }
    let v = funnel(&fx.facts());
    assert_eq!(row(&v, "L1").passed.pct, Some(80));
    assert!(row(&v, "L1").stall);

    // Stuck share: ten starters all pass L1; nine pass L2 (90%, a drop of
    // 10), only `attempters - 1` of them by an attempt (the rest synced a
    // pass alone), and one more is Stuck on L2.
    let stuck_share = |attempters: usize| {
        let mut fx = Fx::new();
        for (i, n) in names.iter().enumerate() {
            fx.learner(n);
            fx.pass(n, "L1", 1, 3 * DAY);
            if i < attempters - 1 {
                fx.pass(n, "L2", 1, 2 * DAY);
            } else if i < 9 {
                fx.pass_only(n, "L2", 1, 2 * DAY);
            } else {
                for ago in [3, 2, 1] {
                    fx.attempt(n, "L2", Fail, ago * 3600);
                }
            }
        }
        let v = funnel(&fx.facts());
        assert_eq!(row(&v, "L2").passed.pct, Some(90));
        assert_eq!(row(&v, "L2").stuck, 1);
        row(&v, "L2").stall
    };
    assert!(stuck_share(5), "1 of 5 attempters Stuck is 20%");
    assert!(!stuck_share(4), "under five attempters, no share");
}

/// Disabled people and staff drop out before anything is counted.
#[test]
fn filters_drop_people_before_counting() {
    let mut fx = Fx::new();
    fx.learner("ana");
    fx.learner("dis");
    fx.disable("dis");
    fx.user("fac", &[UserRole::Learner, UserRole::Facilitator]);
    fx.learner("idle");
    fx.learner("opener");
    fx.learner("asg");
    for n in ["ana", "dis", "fac"] {
        fx.attempt(n, "L1", Fail, DAY);
    }
    fx.open("opener", "L1", DAY);
    fx.assign(DEMO, None, &["asg"], None);
    let f = fx.facts();

    let with = |include_disabled, include_staff| Filter {
        include_disabled,
        include_staff,
        course: None,
    };
    let started = |fl: &Filter| demo_row(&f, fl).started;
    assert_eq!(started(&with(false, false)), 1);
    assert_eq!(started(&with(true, false)), 2);
    assert_eq!(started(&with(false, true)), 2);
    assert_eq!(started(&with(true, true)), 3);
    assert_eq!(
        funnel_view(&f, DEMO, &with(true, true)).unwrap().starters,
        3
    );
    assert_eq!(
        lesson_view(&f, DEMO, "L1", &with(false, true))
            .unwrap()
            .pass_rate,
        Ratio::new(0, 2)
    );

    let names = |fl: &Filter| -> Vec<String> {
        people_view(&f, fl)
            .people
            .into_iter()
            .map(|p| p.username)
            .collect()
    };
    assert_eq!(names(&with(false, false)), ["ana", "asg", "idle", "opener"]);
    assert_eq!(names(&with(true, true)).len(), 6);
    let demo_only = Filter {
        course: Some(DEMO.into()),
        ..Filter::default()
    };
    assert_eq!(names(&demo_only), ["ana", "asg"], "starters and assignees");
    let all_demo = Filter {
        course: Some(DEMO.into()),
        ..with(true, true)
    };
    assert_eq!(names(&all_demo), ["ana", "asg", "dis", "fac"]);
}

/// Small numbers: under five people, counts only and no stall flags.
#[test]
fn small_numbers_hide_percentages() {
    let mut fx = Fx::new();
    for n in ["a", "b", "c"] {
        fx.learner(n);
        for k in LESSONS {
            fx.pass(n, k, 1, DAY);
        }
    }
    fx.learner("d");
    fx.attempt("d", "L1", Fail, DAY);
    let f = fx.facts();
    let c = demo_row(&f, &Filter::default());
    assert_eq!(c.completion, Ratio::new(3, 4));
    assert_eq!(c.completion.pct, None);
    let v = funnel(&f);
    assert!(v.rows.iter().all(|r| !r.stall && r.passed.pct.is_none()));
    assert!(v.stall_points.is_empty());
}

/// The Courses row: counts, median finish time, windows and the tag.
#[test]
fn courses_view_rows() {
    let mut fx = Fx::new();
    for (n, days) in [("a", 1), ("b", 2), ("c", 3)] {
        fx.learner(n);
        fx.attempt(n, "L1", Fail, (days + 10) * DAY);
        for k in LESSONS {
            fx.pass(n, k, 1, 10 * DAY);
        }
    }
    fx.learner("d");
    fx.attempt("d", "L1", Fail, 20 * DAY);
    fx.learner("e");
    fx.attempt("e", "L1", Fail, DAY);
    fx.hide(
        DEMO,
        Some(Visibility {
            mode: Mode::Only(vec![Target::Group("g1".into())]),
        }),
    );
    fx.remove_course("old");
    fx.attempt("e", "old/x", Fail, DAY);
    fx.skipped_rows = 2;
    let f = fx.facts();
    let v = courses_view(&f, &Filter::default());
    assert_eq!(v.removed_courses, 1);
    assert_eq!(v.meta.skipped_rows, 2);
    assert_eq!(v.meta.computed_at, NOW);
    assert_eq!(v.meta.rows_read, fx.events.len());
    let c = &v.courses[0];
    assert_eq!((c.id.as_str(), c.title.as_str()), (DEMO, DEMO_TITLE));
    assert_eq!(c.visibility.as_deref(), Some("only 1 group"));
    assert_eq!((c.started, c.finished), (5, 3));
    assert_eq!(c.completion, Ratio::new(3, 5));
    assert_eq!(c.median_finish_secs, Some(2 * DAY));
    assert_eq!((c.active_7d, c.active_30d, c.stopped), (1, 5, 1));

    // Under three finishers there is no median.
    let mut fx = Fx::new();
    for n in ["a", "b"] {
        fx.learner(n);
        for k in LESSONS {
            fx.pass(n, k, 1, DAY);
        }
    }
    fx.hide(DEMO, None);
    let c = demo_row(&fx.facts(), &Filter::default());
    assert_eq!(c.median_finish_secs, None);
    assert_eq!(c.visibility.as_deref(), Some("hidden (unreadable rule)"));
}

/// Every view carries the same meta block, and unknown ids give `None`.
#[test]
fn views_share_meta_and_refuse_unknown_ids() {
    let mut fx = Fx::new();
    fx.learner("a");
    fx.attempt("a", "L1", Fail, DAY);
    fx.skipped_rows = 1;
    let f = fx.facts();
    let fl = Filter::default();
    let metas = [
        serde_json::to_value(courses_view(&f, &fl)).unwrap(),
        serde_json::to_value(funnel_view(&f, DEMO, &fl).unwrap()).unwrap(),
        serde_json::to_value(lesson_view(&f, DEMO, "L1", &fl).unwrap()).unwrap(),
        serde_json::to_value(people_view(&f, &fl)).unwrap(),
    ];
    for m in &metas {
        assert_eq!(
            m["meta"],
            json!({"computed_at": NOW, "rows_read": 1, "skipped_rows": 1,
                   "anomalies": {"shared_sets": 0, "unlinked_ids": 0}})
        );
    }
    assert!(funnel_view(&f, "nope", &fl).is_none());
    assert!(lesson_view(&f, DEMO, "L9", &fl).is_none());
    assert!(lesson_view(&f, "nope", "L1", &fl).is_none());
    let v = funnel_view(&f, DEMO, &fl).unwrap();
    assert_eq!(v.course.version, DEMO_VERSION);
    assert_eq!(row(&v, "L1").chapter_title, CHAPTER_TITLE);
    // Task 3 fills reasons: the fixture's "wrong" is no known shape.
    let reasons = detail(&f, "L1").reasons;
    assert_eq!(reasons.len(), 1);
    assert_eq!(
        (
            reasons[0].label.as_str(),
            reasons[0].attempts,
            reasons[0].people
        ),
        ("Other (check message)", 1, 1)
    );
}

/// The funnel counts starters with events at an older version.
#[test]
fn funnel_counts_older_version_people() {
    let mut fx = Fx::new();
    fx.learner("a");
    fx.learner("b");
    fx.event_version = "0.9.0".into();
    fx.attempt("a", "L1", Fail, 2 * DAY);
    fx.event_version = DEMO_VERSION.into();
    fx.attempt("b", "L1", Fail, DAY);
    assert_eq!(funnel(&fx.facts()).older_version_people, 1);
}

/// People rows are sorted by display name, then username.
#[test]
fn people_sorted_by_name() {
    let mut fx = Fx::new();
    for n in ["zed", "amy", "bob"] {
        fx.learner(n);
    }
    fx.pass("bob", "L1", 1, DAY);
    let people = people_view(&fx.facts(), &Filter::default()).people;
    let order: Vec<&str> = people.iter().map(|p| p.username.as_str()).collect();
    assert_eq!(order, ["amy", "bob", "zed"]);
    assert_eq!(people[1].started, 1);
    assert_eq!(people[1].last_active, Some(NOW - DAY));
}

#[test]
fn median_f64_rule() {
    assert_eq!(median_f64(&mut [4, 1, 3, 2]), Some(2.5));
    assert_eq!(median_f64(&mut [3, 1, 2]), Some(2.0));
    assert_eq!(median_f64(&mut []), None);
}

/// Needed the answer: a current pass at or after the reveal, the same
/// second included; a pass only before it doesn't count.
#[test]
fn needed_answer_is_a_pass_at_or_after_the_reveal() {
    let mut fx = Fx::new();
    fx.learner("same");
    fx.revealed("same", "L1", DAY);
    fx.pass("same", "L1", 1, DAY);
    fx.learner("early");
    fx.pass("early", "L1", 1, 2 * DAY);
    fx.revealed("early", "L1", DAY);
    let f = fx.facts();
    assert!(lesson(&f, "same", "L1").needed_answer);
    assert!(!lesson(&f, "early", "L1").needed_answer);
    assert!(lesson(&f, "early", "L1").stuck_since.is_none(), "passed");
    assert_eq!(detail(&f, "L1").needed_answer, Ratio::new(1, 2));
}

/// Fix round 1: attempts before pass leave out faults and blanks.
#[test]
fn faults_and_blanks_are_not_tries() {
    let mut fx = Fx::new();
    fx.learner("bo");
    fx.attempt("bo", "L1", Fault, 3 * DAY);
    fx.attempt("bo", "L1", Blank, 2 * DAY);
    fx.pass("bo", "L1", 1, DAY);
    let f = fx.facts();
    assert_eq!(lesson(&f, "bo", "L1").attempts_before_pass, Some(1));
    let v = detail(&f, "L1");
    assert_eq!(v.attempts_median, Some(1.0));
    assert_eq!(v.first_time, Ratio::new(1, 1));
}

/// Fix round 1: the stall share is of attempters, and counts only Stuck
/// attempters; the row's Stuck count still shows everyone Stuck.
#[test]
fn stall_share_counts_stuck_attempters_only() {
    let mut fx = Fx::new();
    for i in 0..10 {
        let n = format!("p{i}");
        fx.learner(&n);
        fx.pass(&n, "L1", 1, 3 * DAY);
        match i {
            0..=3 => fx.pass(&n, "L2", 1, 2 * DAY),
            4..=8 => fx.pass_only(&n, "L2", 1, 2 * DAY),
            _ => {
                fx.attempt(&n, "L2", Fail, DAY);
            }
        }
    }
    // Stuck by Show answer alone, never attempting: not a starter, not an
    // attempter.
    fx.learner("rev");
    fx.revealed("rev", "L2", DAY);
    let v = funnel(&fx.facts());
    let l2 = row(&v, "L2");
    assert_eq!((v.starters, l2.passed.pct, l2.stuck), (10, Some(90), 1));
    assert!(!l2.stall, "0 of 5 attempters Stuck");
}

/// Stuck since is the earlier of the third failure and the first reveal;
/// a failure at an older revision doesn't count toward Stuck.
#[test]
fn stuck_since_and_older_failures() {
    let mut fx = Fx::new();
    fx.learner("early");
    fx.learner("late");
    for n in ["early", "late"] {
        for ago in [5, 4, 3] {
            fx.attempt(n, "L1", Fail, ago * DAY);
        }
    }
    fx.revealed("early", "L1", 4 * DAY);
    fx.revealed("late", "L1", DAY);
    let f = fx.facts();
    assert_eq!(lesson(&f, "early", "L1").stuck_since, Some(NOW - 4 * DAY));
    assert_eq!(lesson(&f, "late", "L1").stuck_since, Some(NOW - 3 * DAY));

    let mut fx = Fx::new();
    fx.revise("L1", 2);
    fx.learner("bo");
    fx.attempt_rev("bo", "L1", Fail, json!(1), 3 * DAY);
    fx.attempt_rev("bo", "L1", Fail, json!(2), 2 * DAY);
    fx.attempt("bo", "L1", Fail, DAY);
    let f = fx.facts();
    assert_eq!(lesson(&f, "bo", "L1").failed, 2);
    assert!(lesson(&f, "bo", "L1").stuck_since.is_none());
}

/// Facts with reasons filled serialise, as enum names and goal indices
/// only; the view labels them with the lesson's own goal text.
#[test]
fn reasons_serialise_without_text() {
    use trainer::insights::{GoalLabel, Reason, SqlClass};
    let mut fx = Fx::new();
    fx.learner("bo");
    fx.attempt("bo", "L3", Fail, DAY);
    let mut f = fx.facts();
    let l = f.people[0]
        .courses
        .get_mut(DEMO)
        .unwrap()
        .lessons
        .get_mut("L3")
        .unwrap();
    // Task 3 buckets the fixture's "wrong" as Other; this test sets its own.
    l.reasons.clear();
    l.reasons
        .insert((Some(GoalLabel(0)), Reason::WrongAnswer), 2);
    l.reasons
        .insert((None, Reason::SqlError(SqlClass::NoSuchColumn)), 1);
    let v = serde_json::to_value(&f).expect("facts serialise");
    assert_eq!(
        v["people"][0]["courses"][DEMO]["lessons"]["L3"]["reasons"],
        json!([
            {"goal": null, "reason": {"SqlError": "NoSuchColumn"}, "attempts": 1},
            {"goal": 0, "reason": "WrongAnswer", "attempts": 2}
        ])
    );
    let rows = detail(&f, "L3").reasons;
    let labels: Vec<(&str, u32, usize)> = rows
        .iter()
        .map(|r| (r.label.as_str(), r.attempts, r.people))
        .collect();
    assert_eq!(
        labels,
        [
            ("First: Wrong answer", 2, 1),
            ("SQL error: no such column", 1, 1)
        ]
    );
}

/// An `only` rule naming nobody hides the course from every learner.
#[test]
fn only_nobody_is_hidden_from_everyone() {
    let mut fx = Fx::new();
    fx.hide(
        DEMO,
        Some(Visibility {
            mode: Mode::Only(vec![]),
        }),
    );
    let c = demo_row(&fx.facts(), &Filter::default());
    assert_eq!(c.visibility.as_deref(), Some("hidden from everyone"));
}

/// An `except` rule naming nobody: everyone can see the course, as the
/// course editor says, so no tag.
#[test]
fn except_nobody_has_no_tag() {
    let mut fx = Fx::new();
    fx.hide(
        DEMO,
        Some(Visibility {
            mode: Mode::Except(vec![]),
        }),
    );
    let c = demo_row(&fx.facts(), &Filter::default());
    assert_eq!(c.visibility, None);
}
