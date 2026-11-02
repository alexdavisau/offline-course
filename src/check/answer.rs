use super::{
    all_optional, goals_outcome, AnswerItem, CheckContext, CheckOutcome, CriterionResult, MatchMode,
};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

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
            if let Err(e) = Regex::new(&answer_pattern(&i.expected)) {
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
                // An empty stretch box is open, not wrong: no message.
                let outcome = if item.optional && given.trim().is_empty() {
                    CheckOutcome {
                        passed: false,
                        failures: vec![],
                        criteria: None,
                        unhinted: None,
                    }
                } else {
                    check_answer(&item.expected, item.mode, item.hint.as_deref(), Some(given))
                };
                CriterionResult::of(&item.label, item.optional, outcome)
            })
            .collect(),
    )
}

/// The strings an answers-style check (`answers`, `choice`) checks, in item
/// order: from the context or, failing that, the working copy's
/// `answers.toml` (none when it doesn't exist). The error is the failed
/// outcome for a file that can't be read.
pub(crate) fn given_answers<'a>(ctx: &CheckContext<'a>) -> Result<Cow<'a, [String]>, CheckOutcome> {
    if let Some(a) = ctx.answers {
        return Ok(Cow::Borrowed(a));
    }
    match std::fs::read_to_string(ctx.work_dir.join(ANSWERS_FILE)) {
        Ok(text) => parse_answers_file(&text)
            .map(Cow::Owned)
            .map_err(|e| CheckOutcome::from_failures(vec![e.to_string()])),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Cow::Owned(Vec::new())),
        Err(e) => Err(CheckOutcome::from_failures(vec![format!(
            "cannot read {ANSWERS_FILE}: {e}"
        )])),
    }
}

/// The full-match pattern a `regex` answer is tested against: the author's
/// pattern, then any trailing sentence punctuation (`Two modes.`).
fn answer_pattern(expected: &str) -> String {
    format!("^(?:{expected})[.!?]*$")
}

/// Trailing sentence punctuation (`.`, `!`, `?`) and one pair of wrapping
/// quotes removed, so `"True."` reads as `True`. Used by every mode except
/// `exact`. `regex` tries the answer as typed first, then loosened, so a
/// pattern that spells out its own quotes still matches them.
fn loosen(a: &str) -> &str {
    fn strip(s: &str) -> &str {
        s.trim_end_matches(['.', '!', '?']).trim()
    }
    let a = strip(a);
    let unquoted = [('"', '"'), ('\'', '\''), ('`', '`'), ('“', '”'), ('‘', '’')]
        .iter()
        .find_map(|&(open, close)| a.strip_prefix(open).and_then(|r| r.strip_suffix(close)));
    match unquoted {
        Some(inner) => strip(inner),
        None => a,
    }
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
        MatchMode::CaseInsensitive => {
            loosen(a).to_lowercase() == loosen(expected.trim()).to_lowercase()
        }
        MatchMode::Regex => match Regex::new(&answer_pattern(expected)) {
            Ok(re) => re.is_match(a) || re.is_match(loosen(a)),
            Err(e) => {
                return CheckOutcome::from_failures(vec![format!(
                    "this lesson's check has an invalid pattern: {}",
                    regex_cause(&e)
                )]);
            }
        },
        MatchMode::Number => match (number_answer(loosen(a)), expected.trim().parse::<f64>()) {
            (Some(x), Ok(y)) => (x - y).abs() <= 1e-9,
            _ => false,
        },
    };
    if ok {
        return CheckOutcome::from_failures(vec![]);
    }
    // The hint text is kept apart too, so an event can withhold it (P6).
    let msg = format!("you answered \"{a}\", which isn't right");
    match hint {
        Some(h) => CheckOutcome {
            unhinted: Some(vec![msg.clone()]),
            ..CheckOutcome::from_failures(vec![format!("{msg} — {h}")])
        },
        None => CheckOutcome::from_failures(vec![msg]),
    }
}

/// The value of a `number` answer: a number (`5`, `5.0`) or English number
/// words up to one thousand (`five`, `forty-five`, `one hundred and five`).
///
/// - It may start with one hedge word from `HEDGES` (`about 752`).
/// - A number may carry one leading `$` and one trailing `%` (`$4.50`, `75.5%`,
///   also spaced: `$ 20`, `75 %`), thousands commas (`1,000`), or a letter unit
///   glued to its digits (`36h`, `3days`).
/// - It may be followed by `of [the] <number>` (`752 of the 3075`): the first
///   number is the value.
/// - Then at most three words of letters (`5 customers`), which may be
///   hyphenated (`16 give-ups`). No part of a trailing word may be a number
///   word or one of `JOINERS`, so `5 or 6`, `five or six` and
///   `752 and-a-half` have no value.
fn number_answer(a: &str) -> Option<f64> {
    let mut tokens = join_symbols(a.split_whitespace().map(str::to_lowercase).collect());
    if tokens.len() > 1 && HEDGES.contains(&tokens[0].as_str()) {
        tokens.remove(0);
    }
    (1..=tokens.len()).rev().find_map(|k| {
        let (num, rest) = tokens.split_at(k);
        if !trailing_ok(rest) {
            return None;
        }
        if k == 1 {
            if let Some(x) = numeral(&num[0]) {
                return Some(x);
            }
        }
        number_words(num).map(f64::from)
    })
}

/// A lone `%` joined onto the token before it (`75 %` reads as `75%`), and a
/// lone `$` onto the token after it (`$ 20` reads as `$20`). A symbol with
/// nothing on its side is left alone, and fails as a number.
fn join_symbols(tokens: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(tokens.len());
    let mut dollar = false;
    for t in tokens {
        if t == "%" && !dollar {
            if let Some(prev) = out.last_mut() {
                prev.push('%');
                continue;
            }
        }
        let t = if dollar { format!("${t}") } else { t };
        dollar = t == "$";
        if !dollar {
            out.push(t);
        }
    }
    if dollar {
        out.push("$".to_string());
    }
    out
}

/// `1,000` or `-12,345.50` with its thousands commas removed; `None` for any
/// other use of a comma (`1,00`, `10,5`, `1,0000`), which is ambiguous.
fn without_thousands(t: &str) -> Option<String> {
    let (sign, body) = t.strip_prefix('-').map_or(("", t), |b| ("-", b));
    let (whole, frac) = match body.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (body, None),
    };
    let digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
    let groups: Vec<&str> = whole.split(',').collect();
    let ok = groups.len() > 1
        && (1..=3).contains(&groups[0].len())
        && groups.iter().all(|g| digits(g))
        && groups[1..].iter().all(|g| g.len() == 3)
        && frac.is_none_or(|f| !f.is_empty() && digits(f));
    ok.then(|| {
        let mut n = format!("{sign}{}", groups.concat());
        if let Some(f) = frac {
            n.push('.');
            n.push_str(f);
        }
        n
    })
}

/// Words allowed once before the number. Not `almost` or `nearly`: they
/// change the value.
const HEDGES: [&str; 7] = [
    "about",
    "around",
    "roughly",
    "approximately",
    "exactly",
    "only",
    "just",
];

/// Words that join or split a number, so they never count as a trailing word
/// (or part of a hyphenated one): `752 and-a-half`, `752 give-or-take-ten`.
const JOINERS: [&str; 4] = ["and", "or", "half", "quarter"];

/// A number written in digits: `5`, `-3`, `2.5`, `1,000`, with one optional
/// leading `$` and trailing `%`, or a letter unit glued on (`36h`, `44hrs`).
fn numeral(t: &str) -> Option<f64> {
    let finite = |s: &str| s.parse::<f64>().ok().filter(|x| x.is_finite());
    let bare = t.strip_prefix('$').unwrap_or(t);
    let bare = bare.strip_suffix('%').unwrap_or(bare);
    if let Some(x) = finite(bare) {
        return Some(x);
    }
    if let Some(x) = without_thousands(bare).and_then(|n| finite(&n)) {
        return Some(x);
    }
    let split = t.find(|c: char| c.is_alphabetic())?;
    let (digits, unit) = t.split_at(split);
    let unit_ok = unit.chars().all(char::is_alphabetic) && !is_number_part(unit);
    if unit_ok && digits.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
        finite(digits)
    } else {
        None
    }
}

fn is_number_part(w: &str) -> bool {
    JOINERS.contains(&w) || number_words(&[w.to_string()]).is_some()
}

/// What may follow the number: an optional `of [the] <number>`, then at most
/// three words made of letters (hyphens allowed between them), none of whose
/// parts is a number word or a joiner.
fn trailing_ok(rest: &[String]) -> bool {
    let mut rest = rest;
    if rest.first().is_some_and(|w| w == "of") {
        let after = if rest.get(1).is_some_and(|w| w == "the") {
            2
        } else {
            1
        };
        if let Some(total) = rest.get(after) {
            if numeral(total).is_some() || number_words(std::slice::from_ref(total)).is_some() {
                rest = &rest[after + 1..];
            }
        }
    }
    rest.len() <= 3
        && rest.iter().all(|w| {
            w.split('-').all(|part| {
                !part.is_empty() && part.chars().all(char::is_alphabetic) && !is_number_part(part)
            })
        })
}

fn small_word(w: &str) -> Option<u32> {
    const ONES: [&str; 20] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    ONES.iter().position(|o| *o == w).map(|n| n as u32)
}

fn tens_word(w: &str) -> Option<u32> {
    const TENS: [&str; 8] = [
        "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    TENS.iter()
        .position(|t| *t == w)
        .map(|n| 20 + 10 * n as u32)
}

/// English number words from zero to one thousand, as whitespace tokens
/// (hyphens split too: `forty-five`). `None` for anything else.
fn number_words(tokens: &[String]) -> Option<u32> {
    let mut words = Vec::new();
    for t in tokens {
        for w in t.split('-') {
            if w.is_empty() {
                return None;
            }
            words.push(w);
        }
    }
    // below 100: a word under 20, or a tens word with an optional unit 1-9
    fn below_100(w: &[&str], i: &mut usize) -> Option<u32> {
        let first = *w.get(*i)?;
        if let Some(v) = small_word(first) {
            *i += 1;
            return Some(v);
        }
        let t = tens_word(first)?;
        *i += 1;
        if let Some(u) = w
            .get(*i)
            .and_then(|x| small_word(x))
            .filter(|u| (1..=9).contains(u))
        {
            *i += 1;
            return Some(t + u);
        }
        Some(t)
    }
    let mut i = 0;
    let mut v = below_100(&words, &mut i)?;
    if words.get(i) == Some(&"hundred") {
        if v == 0 || v > 9 {
            return None;
        }
        v *= 100;
        i += 1;
        let had_and = words.get(i) == Some(&"and");
        if had_and {
            i += 1;
        }
        if i < words.len() && words[i] != "thousand" {
            let rest = below_100(&words, &mut i)?;
            if rest == 0 {
                return None;
            }
            v += rest;
        } else if had_and {
            return None;
        }
    } else if words.get(i) == Some(&"thousand") {
        if v != 1 {
            return None;
        }
        v = 1000;
        i += 1;
    }
    (i == words.len()).then_some(v)
}
