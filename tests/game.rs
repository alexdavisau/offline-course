use serde_json::json;
use trainer::game::{level_for, summarise};
use trainer::module::{load_modules, Module};
use trainer::progress::{Event, EventKind};

const HELLO: &str = "mini/01-hello";
const FILE: &str = "mini/02-file";
/// 2026-10-17T13:30:00Z: 18 Oct in Sydney (+660), 17 Oct in UTC.
const T: i64 = 1_792_243_800;

fn mini() -> Vec<Module> {
    let (modules, errors) = load_modules(std::path::Path::new("tests/fixtures"));
    assert!(errors.is_empty(), "{errors:?}");
    modules
}

fn ev(lesson: &str, kind: EventKind, at: i64, revision: u32) -> Event {
    Event {
        event_id: format!("{lesson}-{kind:?}-{at}"),
        learner_id: "l".into(),
        device_id: "d".into(),
        module_id: lesson.split('/').next().unwrap().into(),
        module_version: "0.1.0".into(),
        lesson_id: lesson.into(),
        kind,
        detail: json!({"revision": revision}),
        at,
    }
}

fn pass(lesson: &str, at: i64) -> Event {
    ev(lesson, EventKind::Passed, at, 1)
}

/// `file` as a plain editor lesson (50 XP) instead of a project (150).
fn with_plain_editor() -> Vec<Module> {
    let mut m = mini();
    m[0].chapters[0].lessons[1].project = false;
    m
}

#[test]
fn xp_by_kind_and_penalties() {
    let plain = with_plain_editor();
    let project = mini();
    assert_eq!(summarise(&[pass(HELLO, T)], &plain, 0, T).xp, 20);
    assert_eq!(summarise(&[pass(FILE, T)], &plain, 0, T).xp, 50);
    assert_eq!(summarise(&[pass(FILE, T)], &project, 0, T).xp, 150);

    let hint = |l| ev(l, EventKind::Hinted, T - 5, 1);
    let reveal = |l| ev(l, EventKind::Revealed, T - 5, 1);
    assert_eq!(
        summarise(&[hint(HELLO), pass(HELLO, T)], &plain, 0, T).xp,
        10
    );
    assert_eq!(summarise(&[hint(FILE), pass(FILE, T)], &plain, 0, T).xp, 25);
    assert_eq!(
        summarise(&[hint(FILE), pass(FILE, T)], &project, 0, T).xp,
        75
    );
    assert_eq!(
        summarise(&[reveal(HELLO), pass(HELLO, T)], &plain, 0, T).xp,
        0
    );
    // A hint or reveal after the pass changes nothing.
    let late = ev(HELLO, EventKind::Hinted, T + 5, 1);
    assert_eq!(summarise(&[pass(HELLO, T), late], &plain, 0, T + 10).xp, 20);
}

#[test]
fn first_pass_only_and_revision_bump_reawards() {
    let mut modules = mini();
    let twice = [pass(HELLO, T), pass(HELLO, T + 60)];
    assert_eq!(summarise(&twice, &modules, 0, T + 60).xp, 20);

    // The lesson moves to revision 2: the old pass no longer counts, a new one does.
    modules[0].chapters[0].lessons[0].revision = 2;
    assert_eq!(summarise(&twice, &modules, 0, T + 60).xp, 0);
    let again = [pass(HELLO, T), ev(HELLO, EventKind::Passed, T + 120, 2)];
    let s = summarise(&again, &modules, 0, T + 120);
    assert_eq!(s.xp, 20);
    // A revision-1 hint does not penalise the revision-2 pass.
    let old_hint = [ev(HELLO, EventKind::Hinted, T, 1), again[1].clone()];
    assert_eq!(summarise(&old_hint, &modules, 0, T + 120).xp, 20);
}

#[test]
fn xp_for_new_pass_matches_summary() {
    use trainer::game::xp_for_new_pass;
    let modules = mini();
    let (m, l) = (&modules[0], &modules[0].chapters[0].lessons[0]);
    assert_eq!(xp_for_new_pass(&[], m, l), 20);
    let hinted = [ev(HELLO, EventKind::Hinted, T, 1)];
    assert_eq!(xp_for_new_pass(&hinted, m, l), 10);
    assert_eq!(xp_for_new_pass(&[pass(HELLO, T)], m, l), 0);
}

#[test]
fn levels_thresholds() {
    assert_eq!(level_for(0), (1, 0, 200));
    assert_eq!(level_for(199), (1, 0, 200));
    assert_eq!(level_for(200), (2, 200, 500));
    assert_eq!(level_for(499).0, 2);
    assert_eq!(level_for(500), (3, 500, 900));
    assert_eq!(level_for(900).0, 4);
    assert_eq!(level_for(1400).0, 5);
    // 20 + 150 = 170 XP from the fixture: still level 1.
    let s = summarise(&[pass(HELLO, T), pass(FILE, T)], &mini(), 0, T);
    assert_eq!(
        (s.xp, s.level, s.level_floor, s.next_level_at),
        (170, 1, 0, 200)
    );
}

#[test]
fn streak_counts_local_days_across_midnight() {
    // 2026-10-17 23:59 and 2026-10-18 00:01, Sydney time (UTC+11).
    let local_midnight_utc = T - 30 * 60; // 2026-10-17T13:00Z = 18 Oct 00:00 Sydney
    let events = [
        pass(HELLO, local_midnight_utc - 60),
        pass(FILE, local_midnight_utc + 60),
    ];
    let s = summarise(&events, &mini(), 660, local_midnight_utc + 120);
    assert_eq!((s.streak, s.best_streak), (2, 2));
    // In UTC both are the same day.
    let s = summarise(&events, &mini(), 0, local_midnight_utc + 120);
    assert_eq!((s.streak, s.best_streak), (1, 1));
}

#[test]
fn streak_uses_learner_timezone() {
    let events = [pass(HELLO, T)];
    let modules = mini();
    // Sydney: the pass is on 18 Oct. "Now" is the following day in Sydney: yesterday counts.
    let sydney = summarise(&events, &modules, 660, T + 20 * 3600);
    assert_eq!(sydney.streak, 1);
    // UTC: pass on 17 Oct, now 18 Oct 09:30Z: yesterday, alive.
    assert_eq!(summarise(&events, &modules, 0, T + 20 * 3600).streak, 1);
    // Two days on in UTC the streak has lapsed...
    assert_eq!(summarise(&events, &modules, 0, T + 2 * 86_400).streak, 0);
    // ...but best_streak remembers it.
    assert_eq!(
        summarise(&events, &modules, 0, T + 2 * 86_400).best_streak,
        1
    );
    // The heat map places the pass on the learner's local date.
    let on = |tz| {
        summarise(&events, &modules, tz, T)
            .heat
            .into_iter()
            .find(|d| d.count > 0)
            .unwrap()
            .date
    };
    assert_eq!(on(660), "2026-10-18");
    assert_eq!(on(0), "2026-10-17");
}

#[test]
fn heat_and_week_shape() {
    let s = summarise(&[pass(HELLO, T)], &mini(), 0, T);
    assert_eq!(s.heat.len(), 112);
    // T is Saturday 17 Oct 2026; the week ends Sunday 18 Oct.
    assert_eq!(s.heat.last().unwrap().date, "2026-10-18");
    assert_eq!(s.heat[0].date, "2026-06-29");
    assert_eq!(s.week, [false, false, false, false, false, true, false]);
}

#[test]
fn mastery_buckets() {
    let mut modules = mini();
    // Two passed lessons: one clean, one hinted; then a third revealed one.
    let extra = modules[0].chapters[0].lessons[0].clone();
    let mut third = extra.clone();
    third.key = "03-third".into();
    modules[0].chapters[0].lessons.push(third);
    let events = [
        pass(HELLO, T),
        ev(FILE, EventKind::Hinted, T, 1),
        pass(FILE, T + 1),
        ev("mini/03-third", EventKind::Revealed, T + 2, 1),
        pass("mini/03-third", T + 3),
    ];
    let m = summarise(&events, &modules, 0, T + 3).mastery;
    assert_eq!((m.mastered, m.learning, m.again), (1, 1, 1));
}

#[test]
fn orphaned_events_ignored() {
    let events = [
        pass("gone/01-x", T),
        pass("mini/99-missing", T),
        ev("mini/99-missing", EventKind::Attempt, T + 1, 1),
        pass(HELLO, T + 2),
    ];
    let s = summarise(&events, &mini(), 0, T + 2);
    assert_eq!(s.xp, 20);
    assert_eq!(s.recent.len(), 1);
    assert_eq!(s.recent[0].key, "01-hello");
    // The latest attempt is an orphan, so "continue" falls back on a real event.
    assert_eq!(s.continue_.unwrap().key, "02-file");
}

#[test]
fn empty_learner_summary() {
    let s = summarise(&[], &mini(), 0, T);
    assert_eq!(
        (s.xp, s.level, s.level_floor, s.next_level_at),
        (0, 1, 0, 200)
    );
    assert_eq!((s.streak, s.best_streak), (0, 0));
    assert_eq!(s.week, [false; 7]);
    assert_eq!(
        (s.mastery.mastered, s.mastery.learning, s.mastery.again),
        (0, 0, 0)
    );
    assert_eq!(s.heat.len(), 112);
    assert!(s.heat.iter().all(|d| d.count == 0));
    assert!(s.recent.is_empty());
    assert!(s.continue_.is_none());
    assert_eq!(s.modules.len(), 1);
    let m = &s.modules[0];
    assert_eq!((m.id.as_str(), m.done, m.total), ("mini", 0, 2));
    assert_eq!(m.chapters[0].total, 2);
    let title = &mini()[0].chapters[0].lessons[1].title;
    assert_eq!(m.chapters[0].project.as_ref(), Some(title));
    let v = serde_json::to_value(&s).unwrap();
    assert!(v.get("continue").is_some() && v["continue"].is_null());
}

#[test]
fn continue_picks_next_undone() {
    let modules = mini();
    // Mid-lesson: an attempt on the first lesson, not passed.
    let s = summarise(&[ev(HELLO, EventKind::Attempt, T, 1)], &modules, 0, T);
    let c = s.continue_.unwrap();
    assert_eq!((c.key.as_str(), c.position, c.of), ("01-hello", 1, 2));
    assert_eq!(c.module_id, "mini");
    assert!(!c.chapter.is_empty());

    // The latest lesson is done: move to the next undone one.
    let s = summarise(&[pass(HELLO, T)], &modules, 0, T);
    let c = s.continue_.unwrap();
    assert_eq!((c.key.as_str(), c.position), ("02-file", 2));

    // Everything done: nothing left.
    let s = summarise(&[pass(FILE, T), pass(HELLO, T + 1)], &modules, 0, T + 1);
    assert!(s.continue_.is_none());
}

#[test]
fn recent_lists_newest_first_with_xp() {
    let events = [
        pass(HELLO, T),
        ev(FILE, EventKind::Revealed, T + 1, 1),
        pass(FILE, T + 2),
        pass(HELLO, T + 3),
    ];
    let s = summarise(&events, &mini(), 0, T + 3);
    let got: Vec<_> = s
        .recent
        .iter()
        .map(|r| (r.key.as_str(), r.kind, r.xp))
        .collect();
    assert_eq!(
        got,
        [
            ("01-hello", "passed", 0),
            ("02-file", "passed", 0),
            ("02-file", "revealed", 0),
            ("01-hello", "passed", 20),
        ]
    );
}

#[test]
fn negative_timezone_puts_early_utc_pass_on_previous_local_day() {
    // 2026-10-18T03:00Z is Saturday 17 Oct 22:00 at UTC-5.
    let sun_0300z = T + 48_600;
    let now = sun_0300z + 17 * 3600; // Sunday 20:00Z, 15:00 local
    let s = summarise(&[pass(HELLO, sun_0300z)], &mini(), -300, now);
    let day = s.heat.iter().find(|d| d.count > 0).unwrap();
    assert_eq!(day.date, "2026-10-17");
    // Week is Mon 12 .. Sun 18: Saturday is set, Sunday is not.
    assert_eq!(s.week, [false, false, false, false, false, true, false]);
    // Yesterday's pass keeps the streak alive.
    assert_eq!(s.streak, 1);
}

#[test]
fn week_is_right_for_sunday_now_and_monday_boundary() {
    let sun_pass = T + 24 * 3600 + 3600; // Sun 18 Oct 14:30Z
    let events = [pass(HELLO, sun_pass)];
    // Sunday evening at UTC-5: the last slot of the week.
    let sunday = summarise(&events, &mini(), -300, sun_pass + 3600);
    assert_eq!(
        sunday.week,
        [false, false, false, false, false, false, true]
    );
    // Monday 19 Oct 03:00Z is still Sunday 22:00 at UTC-5: same week.
    let mon_0300z = 1_792_378_800; // 2026-10-19T03:00:00Z
    let still = summarise(&events, &mini(), -300, mon_0300z);
    assert_eq!(still.week, [false, false, false, false, false, false, true]);
    // In UTC it is already Monday: a fresh, empty week; the streak is alive.
    let fresh = summarise(&events, &mini(), 0, mon_0300z);
    assert_eq!(fresh.week, [false; 7]);
    assert_eq!(fresh.streak, 1);
}

#[test]
fn local_day_floors_before_the_epoch() {
    // 01:00Z on 1 Jan 1970 at UTC-5 is 31 Dec 1969 20:00: day -1, not day 0.
    let events = [pass(HELLO, 3600), pass(FILE, 90_000)];
    let s = summarise(&events, &mini(), -300, 90_000);
    assert_eq!((s.streak, s.best_streak), (2, 2));
    assert!(s
        .heat
        .iter()
        .any(|d| d.date == "1969-12-31" && d.count == 1));
}

#[test]
fn potential_xp_is_what_a_pass_would_be_worth() {
    use trainer::game::potential_xp;
    let mods = mini();
    let m = &mods[0];
    let file = m.lesson("02-file").unwrap();
    assert_eq!(potential_xp(m, file, &[]), 150);
    let hinted = [ev(FILE, EventKind::Hinted, T, 1)];
    assert_eq!(potential_xp(m, file, &hinted), 75);
    let revealed = [ev(FILE, EventKind::Revealed, T, 1)];
    assert_eq!(potential_xp(m, file, &revealed), 0);
    // Aids for another lesson, or an older revision, don't count.
    assert_eq!(
        potential_xp(m, file, &[ev(HELLO, EventKind::Hinted, T, 1)]),
        150
    );
    assert_eq!(
        potential_xp(m, file, &[ev(FILE, EventKind::Hinted, T, 0)]),
        150
    );
}

#[test]
fn recent_carries_aid_and_project() {
    let mut modules = mini();
    let mut third = modules[0].chapters[0].lessons[0].clone();
    third.key = "03-third".into();
    modules[0].chapters[0].lessons.push(third);
    let events = [
        // Clean pass of a plain lesson; a hint from an old revision is ignored.
        ev(HELLO, EventKind::Hinted, T - 1, 0),
        pass(HELLO, T),
        // Project passed after a hint.
        ev(FILE, EventKind::Hinted, T + 1, 1),
        pass(FILE, T + 2),
        // Answer shown, then passed.
        ev("mini/03-third", EventKind::Revealed, T + 4, 1),
        pass("mini/03-third", T + 5),
    ];
    let s = summarise(&events, &modules, 0, T + 5);
    let got: Vec<_> = s
        .recent
        .iter()
        .map(|r| (r.key.as_str(), r.kind, r.aid, r.project))
        .collect();
    assert_eq!(
        got,
        [
            ("03-third", "passed", Some("reveal"), false),
            ("03-third", "revealed", Some("reveal"), false),
            ("02-file", "passed", Some("hint"), true),
            ("01-hello", "passed", None, false),
        ]
    );
}
