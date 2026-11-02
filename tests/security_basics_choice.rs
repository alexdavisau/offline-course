//! Security Basics part 2, chapter 10: the practice lessons use `choice`
//! (design section 3.8), with the same key the old solution files recorded.

use std::path::Path;
use trainer::check::CheckSpec;
use trainer::module::load_module;

const CHAPTER: &str = "10-ready-for-the-exam";

/// The keys, recorded from the old `solutions/…` files and the lessons'
/// letter regexes before those were deleted.
fn old_keys() -> [(&'static str, Vec<&'static str>); 4] {
    [
        ("03-read-the-question", vec!["b"]),
        ("04-after-you-pass", vec!["b"]),
        (
            "05-practice-round",
            vec!["c", "d", "a", "b", "c", "d", "a", "b"],
        ),
        (
            "06-final-practice",
            vec![
                "b", "c", "a", "d", "a", "b", "c", "d", "b", "a", "d", "c", "c",
            ],
        ),
    ]
}

/// The hints the letter boxes had, which each item keeps.
fn old_hints(lesson: &str) -> Vec<&'static str> {
    match lesson {
        "03-read-the-question" => {
            vec!["FIRST: what stops the exposure right now, at your own level?"]
        }
        "04-after-you-pass" => vec!["two things are needed, and one of them is learning."],
        "05-practice-round" => vec![
            "the doses are wrong, not seen or missing.",
            "the feature is gone, so the risky activity has stopped.",
            "it acts after the damage, to put things back.",
            "the attack comes through a phone call.",
            "this is about how long the system may be down, not how much data is lost.",
            "she got far more than her job needs.",
            "count the kinds of factor: know, have, are.",
            "the decision uses several attributes, not just a role.",
        ],
        "06-final-practice" => vec![
            "the data is used for a purpose people weren't told about.",
            "finding the weakness was one half; this is the other.",
            "mandatory and specific, but not step by step.",
            "ransomware reaches everything connected.",
            "what makes the next person report quickly, too?",
            "one person shouldn't complete a risky task alone.",
            "the contract ended: which event in a person's time at a company is that?",
            "look for the old, unencrypted remote login service.",
            "some things are the customer's whatever the service model.",
            "a fake access point with a familiar name.",
            "it's done before anything goes wrong.",
            "if it can't be fixed or replaced, limit what can reach it.",
            "TCP and UDP deliver data between programs.",
        ],
        _ => unreachable!(),
    }
}

#[test]
fn chapter_10_keys_match_the_old_solutions() {
    let root = Path::new("modules/security-basics-2");
    let m = load_module(root).unwrap();
    for (dir, key) in old_keys() {
        let l = m
            .lessons()
            .find(|l| l.chapter_dir == CHAPTER && l.lesson_dir == dir)
            .unwrap_or_else(|| panic!("{dir} missing"));
        assert_eq!(l.revision, 2, "{dir}");
        let CheckSpec::Choice { items } = &l.check else {
            panic!("{dir} isn't a choice lesson");
        };
        assert_eq!(l.check.choice_key().unwrap(), key, "{dir}");

        let hints: Vec<_> = items.iter().map(|i| i.hint.as_deref()).collect();
        let want: Vec<_> = old_hints(dir).into_iter().map(Some).collect();
        assert_eq!(hints, want, "{dir}: hints");

        for (n, item) in items.iter().enumerate() {
            let last_of_06 = dir == "06-final-practice" && n == 12;
            let label = match (dir, last_of_06) {
                ("03-read-the-question" | "04-after-you-pass", _) => "Your answer".to_string(),
                (_, true) => "Stretch: item 13".to_string(),
                _ => format!("Item {}", n + 1),
            };
            assert_eq!(item.label, label, "{dir}");
            assert_eq!(item.optional, last_of_06, "{dir} item {}", n + 1);
            assert!(!item.question.trim().is_empty(), "{dir} item {}", n + 1);
            for o in item.options.iter().filter(|o| o.correct) {
                let why = o.why.as_deref().unwrap_or("");
                assert!(!why.trim().is_empty(), "{dir} item {}: no why", n + 1);
            }
        }

        // The key lives only in the lesson now.
        let sol = root.join("solutions").join(CHAPTER).join(dir);
        assert!(!sol.exists(), "{} still exists", sol.display());
    }
}
