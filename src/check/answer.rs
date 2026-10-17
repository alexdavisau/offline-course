use super::{
    all_optional, goals_outcome, AnswerItem, CheckContext, CheckOutcome, CriterionResult, MatchMode,
};
use regex::Regex;
use serde::{Deserialize, Serialize};

/// The file an `answers` lesson's boxes live in: the learner's working copy
/// (so a reload keeps them) and `solutions/…/answers.toml`.
pub const ANSWERS_FILE: &str = "answers.toml";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswersFile {
    answers: Vec<String>,
}

/// `answers = ["…", …]`, as written to `answers.toml`.
pub fn answers_file(answers: &[String]) -> String {
    toml::to_string(&AnswersFile {
        answers: answers.to_vec(),
    })
    .expect("a list of strings always serialises")
}

/// A malformed `answers.toml`: the 1-based line, if known, and a one-line reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswersFileError {
    pub line: Option<usize>,
    pub reason: String,
}

impl std::fmt::Display for AnswersFileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(n) => write!(f, "{ANSWERS_FILE}:{n}: {}", self.reason),
            None => write!(f, "{ANSWERS_FILE}: {}", self.reason),
        }
    }
}

/// Reads `answers.toml`.
pub fn parse_answers_file(text: &str) -> Result<Vec<String>, AnswersFileError> {
    toml::from_str::<AnswersFile>(text)
        .map(|f| f.answers)
        .map_err(|e| {
            let line = e.span().map(|s| {
                let end = s.start.min(text.len());
                text.as_bytes()[..end]
                    .iter()
                    .filter(|b| **b == b'\n')
                    .count()
                    + 1
            });
            let cause = e.message().lines().next().unwrap_or("").trim().to_string();
            AnswersFileError {
                line,
                reason: format!("write `answers = [\"…\", \"…\"]`, one string per box ({cause})"),
            }
        })
}

/// The last non-blank line of a regex error: the first is only "regex parse error:".
fn regex_cause(e: &regex::Error) -> String {
    let text = e.to_string();
    text.lines()
        .rfind(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
        .to_string()
}

/// Authoring mistakes in an `answers` check (reported by `validate`).
pub fn problems(items: &[AnswerItem]) -> Vec<String> {
    let mut out = Vec::new();
    if items.is_empty() {
        out.push("an answers check needs at least one [[check.items]] box".to_string());
    } else if items.iter().all(|i| i.optional) {
        out.push(all_optional("every answer box is optional"));
    }
    for (n, i) in items.iter().enumerate() {
        if i.label.trim().is_empty() {
            out.push(format!(
                "answer box {} has an empty `label` — learners need to know what to type",
                n + 1
            ));
        }
        if i.mode == MatchMode::Regex {
            if let Err(e) = Regex::new(&format!("^(?:{})$", i.expected)) {
                out.push(format!(
                    "answer box \"{}\": `expected` is not a valid pattern: {}",
                    i.label,
                    regex_cause(&e)
                ));
            }
        }
    }
    out
}

/// Runs each box of an `answers` check as its own goal. Answers come from
/// the context or, failing that, the working copy's `answers.toml`.
pub fn check_answers(items: &[AnswerItem], ctx: &CheckContext) -> CheckOutcome {
    let from_file;
    let answers: &[String] = match ctx.answers {
        Some(a) => a,
        None => {
            let path = ctx.work_dir.join(ANSWERS_FILE);
            from_file = match std::fs::read_to_string(&path) {
                Ok(text) => match parse_answers_file(&text) {
                    Ok(v) => v,
                    Err(e) => return CheckOutcome::from_failures(vec![e.to_string()]),
                },
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
                Err(e) => {
                    return CheckOutcome::from_failures(vec![format!(
                        "cannot read {ANSWERS_FILE}: {e}"
                    )])
                }
            };
            &from_file
        }
    };
    goals_outcome(
        items
            .iter()
            .enumerate()
            .map(|(n, item)| {
                let given = answers.get(n).map(String::as_str).unwrap_or("");
                // An empty stretch box is open, not wrong: no message.
                let outcome = if item.optional && given.trim().is_empty() {
                    CheckOutcome {
                        passed: false,
                        failures: vec![],
                        criteria: None,
                    }
                } else {
                    check_answer(&item.expected, item.mode, item.hint.as_deref(), Some(given))
                };
                CriterionResult {
                    name: item.label.clone(),
                    passed: outcome.passed,
                    failures: outcome.failures,
                    optional: item.optional,
                }
            })
            .collect(),
    )
}

pub fn check_answer(
    expected: &str,
    mode: MatchMode,
    hint: Option<&str>,
    answer: Option<&str>,
) -> CheckOutcome {
    let a = answer.unwrap_or("").trim();
    if a.is_empty() {
        return CheckOutcome::from_failures(vec!["type an answer first".to_string()]);
    }
    let ok = match mode {
        MatchMode::Exact => a == expected,
        MatchMode::CaseInsensitive => a.to_lowercase() == expected.to_lowercase(),
        MatchMode::Regex => match Regex::new(&format!("^(?:{expected})$")) {
            Ok(re) => re.is_match(a),
            Err(e) => {
                return CheckOutcome::from_failures(vec![format!(
                    "this lesson's check has an invalid pattern: {}",
                    regex_cause(&e)
                )]);
            }
        },
        MatchMode::Number => match (a.parse::<f64>(), expected.trim().parse::<f64>()) {
            (Ok(x), Ok(y)) => (x - y).abs() <= 1e-9,
            _ => false,
        },
    };
    if ok {
        return CheckOutcome::from_failures(vec![]);
    }
    let mut msg = format!("you answered \"{a}\", which isn't right");
    if let Some(h) = hint {
        msg.push_str(" — ");
        msg.push_str(h);
    }
    CheckOutcome::from_failures(vec![msg])
}
