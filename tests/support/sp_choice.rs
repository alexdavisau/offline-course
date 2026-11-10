//! What the Security practitioner answer tests share: loading a part,
//! grading a typed answer or one box of a project with the lesson's real
//! check (one answer, or lists that must pass and fail), and the three
//! choice guards (course plan section 26; the controller's length rulings):
//! keys pinned and spread within one of even in each chapter and over the
//! part, the right option never strictly the longest (in part 4, never
//! tied for it either), and strictly the shortest in at most a third of
//! each chapter's items (and, for chapters built to it, each set's).
//!
//! The including test names it `sp_choice`
//! (`#[path = "support/sp_choice.rs"] mod sp_choice;`).
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;
use trainer::check::{run_check, CheckContext, CheckSpec, ChoiceOption};
use trainer::module::{load_module, Lesson, Module};

pub fn module(id: &str) -> Module {
    load_module(Path::new("modules").join(id).as_path())
        .unwrap_or_else(|e| panic!("{id} loads: {e:?}"))
}

pub fn lesson<'a>(m: &'a Module, dir: &str) -> &'a Lesson {
    m.lessons()
        .find(|l| l.lesson_dir == dir)
        .unwrap_or_else(|| panic!("{dir} missing"))
}

/// Grades `input` in `dir` (an `answer` check), or in box `item` of an
/// `answers` check with every other box empty.
pub fn passes(m: &Module, dir: &str, item: Option<usize>, input: &str) -> bool {
    let l = lesson(m, dir);
    let tmp = tempfile::tempdir().unwrap();
    let boxes = match (item, &l.check) {
        (None, _) => None,
        (Some(i), CheckSpec::Answers { items }) => {
            let mut boxes = vec![String::new(); items.len()];
            boxes[i] = input.to_string();
            Some(boxes)
        }
        (Some(_), _) => panic!("{dir} isn't an answers lesson"),
    };
    let ctx = CheckContext {
        module_dir: &m.root,
        lesson_dir: &l.dir,
        work_dir: tmp.path(),
        answer: if boxes.is_none() { Some(input) } else { None },
        answers: boxes.as_deref(),
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    };
    let out = run_check(&l.check, &ctx);
    match item {
        None => out.passed,
        Some(i) => out.criteria.unwrap()[i].passed,
    }
}

/// Asserts that every answer in `pass` passes `dir`'s `answer` check and
/// every one in `fail` fails it.
pub fn trial(m: &Module, dir: &str, pass: &[&str], fail: &[&str]) {
    for a in pass {
        assert!(passes(m, dir, None, a), "{dir}: {a:?} should pass");
    }
    for a in fail {
        assert!(!passes(m, dir, None, a), "{dir}: {a:?} should fail");
    }
}

/// The same for box `item` (from 0) of `dir`'s `answers` check, every other
/// box empty; messages number the boxes from 1.
pub fn box_trial(m: &Module, dir: &str, item: usize, pass: &[&str], fail: &[&str]) {
    for a in pass {
        assert!(
            passes(m, dir, Some(item), a),
            "{dir} box {}: {a:?} should pass",
            item + 1
        );
    }
    for a in fail {
        assert!(
            !passes(m, dir, Some(item), a),
            "{dir} box {}: {a:?} should fail",
            item + 1
        );
    }
}

/// Every choice item in the part, in module order, against `want` (one row
/// per lesson, one entry per item; "b,c" is a "Choose 2" item). Each
/// chapter's letters, and the part's, are within one of even, counting both
/// of a "Choose 2" item's letters. Returns the part's count per letter.
pub fn assert_choice_keys(m: &Module, want: &[(&str, &[&str])]) -> BTreeMap<String, usize> {
    let keys: Vec<(String, String, Vec<String>)> = m
        .lessons()
        .filter_map(|l| {
            l.check
                .choice_key()
                .map(|k| (l.chapter_dir.clone(), l.lesson_dir.clone(), k))
        })
        .collect();
    let got: Vec<(&str, Vec<&str>)> = keys
        .iter()
        .map(|(_, d, k)| (d.as_str(), k.iter().map(String::as_str).collect()))
        .collect();
    let want: Vec<(&str, Vec<&str>)> = want.iter().map(|(d, k)| (*d, k.to_vec())).collect();
    assert_eq!(got, want);

    let mut part: BTreeMap<String, usize> = BTreeMap::new();
    let mut chapters: BTreeMap<&str, BTreeMap<String, usize>> = BTreeMap::new();
    for (chapter, _, k) in &keys {
        let ch = chapters.entry(chapter.as_str()).or_insert_with(|| {
            ["a", "b", "c", "d"]
                .iter()
                .map(|l| (l.to_string(), 0))
                .collect()
        });
        for letter in k.iter().flat_map(|k| k.split(',')) {
            *part.entry(letter.to_string()).or_insert(0) += 1;
            *ch.entry(letter.to_string()).or_insert(0) += 1;
        }
    }
    for (chapter, counts) in &chapters {
        let (lo, hi) = (
            counts.values().min().unwrap(),
            counts.values().max().unwrap(),
        );
        assert!(
            hi - lo <= 1,
            "{chapter}: letters not within one of even: {counts:?}"
        );
    }
    assert_eq!(
        part.keys().map(String::as_str).collect::<Vec<_>>(),
        ["a", "b", "c", "d"]
    );
    let (lo, hi) = (part.values().min().unwrap(), part.values().max().unwrap());
    assert!(hi - lo <= 1, "letters not within one of even: {part:?}");
    part
}

/// No choice item's right option is strictly its longest, by characters.
/// For a "Choose 2" item, some wrong option is at least as long as each
/// right one. `items` is how many choice items the part has.
pub fn assert_never_longest(m: &Module, items: usize) {
    let mut seen = 0;
    for l in m.lessons() {
        let CheckSpec::Choice { items } = &l.check else {
            continue;
        };
        for (i, item) in items.iter().enumerate() {
            let len = |want: bool| {
                item.options
                    .iter()
                    .filter(|o| o.correct == want)
                    .map(|o| o.text.chars().count())
                    .max()
                    .unwrap()
            };
            assert!(
                len(false) >= len(true),
                "{} item {}: the correct option is the longest ({} against {})",
                l.lesson_dir,
                i + 1,
                len(true),
                len(false)
            );
            seen += 1;
        }
    }
    assert_eq!(seen, items);
}

/// The stricter form part 4 uses: no choice item's right option is even
/// tied for its longest, so some wrong option is strictly longer than each
/// right one. `items` is how many choice items the part has.
pub fn assert_shorter_than_longest(m: &Module, items: usize) {
    let mut seen = 0;
    for l in m.lessons() {
        let CheckSpec::Choice { items } = &l.check else {
            continue;
        };
        for (i, item) in items.iter().enumerate() {
            let len = |want: bool| {
                item.options
                    .iter()
                    .filter(|o| o.correct == want)
                    .map(|o| o.text.chars().count())
                    .max()
                    .unwrap()
            };
            assert!(
                len(false) > len(true),
                "{} item {}: the correct option is the longest or tied for it ({} against {})",
                l.lesson_dir,
                i + 1,
                len(true),
                len(false)
            );
            seen += 1;
        }
    }
    assert_eq!(seen, items);
}

/// The opposite tell: in each chapter the right option is strictly the
/// shortest in at most a third of its choice items (rounded down).
/// `chapters` is how many chapters have choice items.
pub fn assert_rarely_shortest(m: &Module, chapters: usize) {
    let mut per_chapter: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for l in m.lessons() {
        let CheckSpec::Choice { items } = &l.check else {
            continue;
        };
        let e = per_chapter.entry(l.chapter_dir.clone()).or_default();
        for item in items {
            let len = |o: &&ChoiceOption| o.text.chars().count();
            let right = item
                .options
                .iter()
                .filter(|o| o.correct)
                .map(|o| len(&o))
                .max();
            let wrong = item
                .options
                .iter()
                .filter(|o| !o.correct)
                .map(|o| len(&o))
                .min();
            e.0 += 1;
            if right < wrong {
                e.1 += 1;
            }
        }
    }
    assert_eq!(per_chapter.len(), chapters);
    for (chapter, (items, shortest)) in per_chapter {
        assert!(
            shortest <= items / 3,
            "{chapter}: the right option is the shortest in {shortest} of {items} items (at most {})",
            items / 3
        );
    }
}

/// The same rule set by set: in each choice lesson of `chapter`, the right
/// option is strictly the shortest in at most a third of its items (rounded
/// down). Used where every lesson is a practice set built to that limit.
/// `lessons` is how many choice lessons the chapter has.
pub fn assert_rarely_shortest_per_lesson(m: &Module, chapter: &str, lessons: usize) {
    let mut seen = 0;
    for l in m.lessons().filter(|l| l.chapter_dir == chapter) {
        let CheckSpec::Choice { items } = &l.check else {
            continue;
        };
        let shortest = items
            .iter()
            .filter(|item| {
                let len = |o: &&ChoiceOption| o.text.chars().count();
                let right = item
                    .options
                    .iter()
                    .filter(|o| o.correct)
                    .map(|o| len(&o))
                    .max();
                let wrong = item
                    .options
                    .iter()
                    .filter(|o| !o.correct)
                    .map(|o| len(&o))
                    .min();
                right < wrong
            })
            .count();
        assert!(
            shortest <= items.len() / 3,
            "{}: the right option is the shortest in {shortest} of {} items (at most {})",
            l.lesson_dir,
            items.len(),
            items.len() / 3
        );
        seen += 1;
    }
    assert_eq!(seen, lessons);
}
