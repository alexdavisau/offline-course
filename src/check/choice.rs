//! The multiple-choice check (`type = "choice"`, design section 3): each
//! question a goal, its key in the lesson's front matter, the learner's
//! picks stored in `answers.toml` as letters (`"b"`, `"b,d"`, `""`).

use super::answer::given_answers;
use super::{goals_outcome, CheckContext, CheckOutcome, ChoiceItem, ChoiceWhy, CriterionResult};
use std::collections::BTreeSet;

/// The most options a question may have: letters a to h.
const MAX_OPTIONS: usize = 8;

/// The letter of the option at `i` (0-based): `0` is `a`.
pub fn letter(i: usize) -> char {
    match i {
        0..=7 => char::from(b'a' + i as u8),
        _ => '?',
    }
}

/// The options a stored string picks, as 0-based indexes. Empty or blank is
/// no pick. Otherwise comma-separated parts, each (trimmed) one lowercase
/// letter of an option there is, none repeated; anything else is refused.
#[allow(clippy::result_unit_err)] // the only error is "not picks"
pub fn parse_picks(given: &str, options: usize) -> Result<BTreeSet<usize>, ()> {
    let mut picks = BTreeSet::new();
    if given.trim().is_empty() {
        return Ok(picks);
    }
    for part in given.split(',') {
        let mut chars = part.trim().chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return Err(());
        };
        if !c.is_ascii_lowercase() {
            return Err(());
        }
        let i = usize::from(c as u8 - b'a');
        if i >= options || !picks.insert(i) {
            return Err(());
        }
    }
    Ok(picks)
}

/// Authoring mistakes in a `choice` check (reported by `validate`).
pub fn problems(items: &[ChoiceItem]) -> Vec<String> {
    let mut out = Vec::new();
    if items.is_empty() {
        out.push("a choice check needs at least one question".to_string());
    } else if items.iter().all(|i| i.optional) {
        out.push("every question in a choice check is optional".to_string());
    }
    for i in items {
        let label = &i.label;
        if label.trim().is_empty() {
            out.push("a choice question needs a label".to_string());
        }
        if i.question.trim().is_empty() {
            out.push(format!("{label}: needs question text"));
        }
        let n = i.options.len();
        if !(2..=MAX_OPTIONS).contains(&n) {
            out.push(format!("{label}: needs 2 to {MAX_OPTIONS} options"));
        }
        // With fewer than two options the count says it all.
        if n >= 2 {
            if i.choose() == 0 {
                out.push(format!("{label}: needs at least one correct option"));
            } else if i.choose() == n {
                out.push(format!("{label}: can't have every option correct"));
            }
        }
        // Repeated text, after trimming and ignoring case: reported once,
        // in the first spelling.
        let same = |a: &str, b: &str| a.trim().to_lowercase() == b.trim().to_lowercase();
        let mut reported: Vec<&str> = Vec::new();
        for (k, o) in i.options.iter().enumerate() {
            let first = i.options[..k].iter().find(|p| same(&p.text, &o.text));
            if let Some(first) = first.map(|p| p.text.trim()) {
                if !reported.iter().any(|r| same(r, first)) {
                    out.push(format!("{label}: option \"{first}\" appears twice"));
                    reported.push(first);
                }
            }
        }
    }
    out
}

/// Runs each question of a `choice` check as its own goal: it passes on
/// exactly the correct set of picks, in any order. Picks come from the
/// context or, failing that, the working copy's `answers.toml`. A failure
/// never says which picks were wrong (no passing by elimination).
pub fn check_choice(items: &[ChoiceItem], ctx: &CheckContext) -> CheckOutcome {
    let answers = match given_answers(ctx) {
        Ok(a) => a,
        Err(failed) => return failed,
    };
    goals_outcome(
        items
            .iter()
            .enumerate()
            .map(|(n, item)| {
                let given = answers.get(n).map(String::as_str).unwrap_or("");
                let (outcome, why) = check_item(item, given);
                CriterionResult {
                    why,
                    ..CriterionResult::of(&item.label, item.optional, outcome)
                }
            })
            .collect(),
    )
}

/// One question's outcome, with its options' `why` lines when it passed.
fn check_item(item: &ChoiceItem, given: &str) -> (CheckOutcome, Option<Vec<ChoiceWhy>>) {
    let fail = |msg: &str| CheckOutcome::from_failures(vec![msg.to_string()]);
    let picks = match parse_picks(given, item.options.len()) {
        Ok(p) => p,
        Err(()) => return (fail("that isn't one of the options"), None),
    };
    if picks.is_empty() {
        // An empty stretch question is open, not wrong: no message.
        let outcome = if item.optional {
            CheckOutcome {
                passed: false,
                failures: vec![],
                criteria: None,
                unhinted: None,
            }
        } else {
            fail("pick an answer first")
        };
        return (outcome, None);
    }
    let correct: BTreeSet<usize> = item
        .options
        .iter()
        .enumerate()
        .filter(|(_, o)| o.correct)
        .map(|(i, _)| i)
        .collect();
    if picks == correct {
        let why: Vec<ChoiceWhy> = item
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| {
                o.why.as_ref().map(|w| ChoiceWhy {
                    letter: letter(i),
                    why: w.clone(),
                })
            })
            .collect();
        let passed = CheckOutcome::from_failures(vec![]);
        return (passed, (!why.is_empty()).then_some(why));
    }
    // The hint text is kept apart too, so an event can withhold it.
    let msg = "that isn't right";
    let outcome = match &item.hint {
        Some(h) => CheckOutcome {
            unhinted: Some(vec![msg.to_string()]),
            ..CheckOutcome::from_failures(vec![format!("{msg} — {h}")])
        },
        None => fail(msg),
    };
    (outcome, None)
}

#[cfg(test)]
mod letter_tests {
    use super::letter;

    #[test]
    fn letter_is_total() {
        assert_eq!(letter(0), 'a');
        assert_eq!(letter(7), 'h');
        assert_eq!(letter(8), '?');
        assert_eq!(letter(300), '?');
        assert_eq!(letter(usize::MAX), '?');
    }
}
