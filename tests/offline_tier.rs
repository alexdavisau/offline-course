//! The phone tier of a lesson (Phase 17, Task 1) and the regex subset the
//! phone can check offline.

use std::path::Path;
use trainer::module::{load_module, Lesson, Module};
use trainer::offline::{offline_regex_ok, phone_tier, PhoneTier};

fn tier_module() -> Module {
    load_module(Path::new("tests/fixtures_offline/tier")).unwrap_or_else(|d| panic!("{d:?}"))
}

fn tier_of(m: &Module, key: &str, sandbox_on: bool) -> PhoneTier {
    phone_tier(lesson(m, key), sandbox_on)
}

fn lesson<'a>(m: &'a Module, key: &str) -> &'a Lesson {
    m.lesson(key).unwrap_or_else(|| panic!("no lesson {key}"))
}

#[test]
fn tier_answer_choice_answers_are_offline() {
    let m = tier_module();
    for key in ["exact", "regex_ok", "boxes", "pick"] {
        assert_eq!(tier_of(&m, key, false), PhoneTier::Offline, "{key}");
        assert_eq!(
            tier_of(&m, key, true),
            PhoneTier::Offline,
            "{key} (sandbox)"
        );
    }
}

#[test]
fn tier_tool_and_story_are_online() {
    let m = tier_module();
    assert_eq!(tier_of(&m, "tool", false), PhoneTier::Online);
    let story = load_module(Path::new("tests/fixtures_story/basic")).unwrap();
    assert_eq!(
        phone_tier(story.lessons().next().unwrap(), false),
        PhoneTier::Online
    );
}

#[test]
fn tier_python_editor_online_with_sandbox_computer_without() {
    let m = tier_module();
    assert_eq!(tier_of(&m, "py", true), PhoneTier::Online);
    assert_eq!(tier_of(&m, "py", false), PhoneTier::Computer);
}

#[test]
fn tier_terminal_neovim_command_are_computer() {
    let m = tier_module();
    for key in ["term", "nvim", "cmd"] {
        assert_eq!(tier_of(&m, key, true), PhoneTier::Computer, "{key}");
    }
}

#[test]
fn tier_criteria_of_answers_offline() {
    let m = tier_module();
    assert_eq!(tier_of(&m, "crit", false), PhoneTier::Offline);
}

#[test]
fn tier_regex_outside_subset_is_online() {
    let m = tier_module();
    for key in ["regex_bad", "boxes_bad", "crit_bad"] {
        assert_eq!(tier_of(&m, key, false), PhoneTier::Online, "{key}");
    }
}

#[test]
fn regex_subset() {
    for ok in [
        r"^\d{3}-\d{4}$",
        r"(?i)yes|yeah",
        r"[A-Fa-f0-9]{8}",
        r"colou?r\b",
        r"(?:ab)+?",
        r"a{2,}",
        r"a{2,5}?",
        r"[^\s,]+",
        r"\.\*",
        r"[a\-z]+",
        r"a\/b\{1\}\[x\]",
    ] {
        assert!(offline_regex_ok(ok), "{ok} should be offline");
    }
    for bad in [
        r"(?x) a",
        r"(?i:a)b",
        r"\A",
        r"\z",
        r"[[:alpha:]]",
        r"\p{L}",
        r"[a-z&&[^aeiou]]",
        r"(?P<n>a)",
        r"(?s).",
        r"a(?i)b",
        r"(unclosed",
        r"a)",
        r"*a",
        r"a**",
        r"a{x}",
        r"[]a]",
        r"\n",
        r"\<",
        r"\>",
        r"a\-b",
        r"a}",
        r"a]",
        r"\!",
    ] {
        assert!(!offline_regex_ok(bad), "{bad} should not be offline");
    }
}
