//! What a phone needs to check an offline lesson itself (PWA design section
//! 3.2): the check as JSON for `web/offline/check.js`, and the solution
//! Show answer reveals.

use super::tier::{phone_tier, PhoneTier};
use crate::check::answer::{parse_answers_file, ANSWERS_FILE};
use crate::check::{AnswerItem, CheckSpec, ChoiceItem, MatchMode};
use crate::module::{Lesson, Module};
use serde_json::{json, Value};

/// The check of an offline lesson as JSON, with everything the phone needs
/// to judge it as the server would: `expected`, `match` and `hint` of each
/// answer, the `label` and `optional` of each box or question, and each
/// option's `text`, `correct` and `why`. `None` unless the lesson is
/// [`PhoneTier::Offline`].
pub fn offline_spec(l: &Lesson) -> Option<Value> {
    if !is_offline(l) {
        return None;
    }
    Some(match &l.check {
        CheckSpec::Answers { items } => {
            json!({"type": "answers", "items": items.iter().map(answer_item).collect::<Vec<_>>()})
        }
        CheckSpec::Choice { items } => {
            json!({"type": "choice", "items": items.iter().map(choice_item).collect::<Vec<_>>()})
        }
        CheckSpec::Criteria { items } => json!({
            "type": "criteria",
            "items": items
                .iter()
                .map(|i| json!({"name": i.name, "optional": i.optional, "check": answer(&i.check)}))
                .collect::<Vec<_>>(),
        }),
        check => answer(check),
    })
}

/// What Show answer reveals for an offline lesson, as the learner would
/// give it: one string for an `answer` or `criteria` lesson (its
/// `answer.txt`, trimmed), one per box for `answers` (its `answers.toml`),
/// one per question for `choice` (the correct letters, `"b,d"`). `None`
/// for a lesson that isn't offline or has no solution.
pub fn offline_solution(m: &Module, l: &Lesson) -> Option<Vec<String>> {
    if !is_offline(l) {
        return None;
    }
    if let Some(key) = l.check.choice_key() {
        return Some(key);
    }
    let sol = m
        .root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(&l.lesson_dir);
    match &l.check {
        CheckSpec::Answers { .. } => {
            let text = std::fs::read_to_string(sol.join(ANSWERS_FILE)).ok()?;
            parse_answers_file(&text).ok()
        }
        _ => {
            let text = std::fs::read_to_string(sol.join("answer.txt")).ok()?;
            Some(vec![text.trim().to_string()])
        }
    }
}

/// Offline-ready never depends on the sandbox: only `answer` work areas are.
fn is_offline(l: &Lesson) -> bool {
    phone_tier(l, false) == PhoneTier::Offline
}

fn mode_name(mode: MatchMode) -> &'static str {
    match mode {
        MatchMode::Exact => "exact",
        MatchMode::CaseInsensitive => "case_insensitive",
        MatchMode::Regex => "regex",
        MatchMode::Number => "number",
    }
}

/// A single `answer` check. Offline-ready criteria hold nothing else.
fn answer(check: &CheckSpec) -> Value {
    match check {
        CheckSpec::Answer {
            expected,
            mode,
            hint,
        } => {
            json!({"type": "answer", "expected": expected, "match": mode_name(*mode), "hint": hint})
        }
        _ => unreachable!("an offline lesson's check is made of answer checks"),
    }
}

fn answer_item(i: &AnswerItem) -> Value {
    json!({
        "label": i.label,
        "expected": i.expected,
        "match": mode_name(i.mode),
        "hint": i.hint,
        "optional": i.optional,
    })
}

fn choice_item(i: &ChoiceItem) -> Value {
    json!({
        "label": i.label,
        "hint": i.hint,
        "optional": i.optional,
        "options": i
            .options
            .iter()
            .map(|o| json!({"text": o.text, "correct": o.correct, "why": o.why}))
            .collect::<Vec<_>>(),
    })
}
