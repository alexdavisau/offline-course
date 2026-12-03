//! The phone tier of a lesson (PWA design section 3.1): whether a phone can
//! do it offline, needs signal, or should be left for the computer.

use crate::check::{self, AnswerItem, CheckSpec, MatchMode};
use crate::module::{Lesson, WorkArea};
use regex::Regex;
use serde::Serialize;

/// Where a lesson can be done from a phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PhoneTier {
    /// Checked on the phone itself, no signal needed.
    Offline,
    /// Done on the phone, but the server checks it ("Needs signal").
    Online,
    /// Not for a phone ("Do this one on your computer").
    Computer,
}

/// The phone tier of lesson `l`. `sandbox_on` is whether the server runs
/// code in a sandbox, as for [`check::runs_on_server`].
pub fn phone_tier(l: &Lesson, sandbox_on: bool) -> PhoneTier {
    if check::runs_on_server(l, sandbox_on).is_err() {
        PhoneTier::Computer
    } else if offline_ready(l) {
        PhoneTier::Offline
    } else {
        PhoneTier::Online
    }
}

/// An `answer` work area whose check is `answer`, `answers`, `choice`, or
/// `criteria` made only of `answer` checks: the server checks it without
/// running any code. Whatever a later version's regex scanner says, an
/// answer a phone made for such a lesson can be checked here.
pub fn checks_without_code(l: &Lesson) -> bool {
    if l.work_area != WorkArea::Answer {
        return false;
    }
    match &l.check {
        CheckSpec::Choice { .. } | CheckSpec::Answer { .. } | CheckSpec::Answers { .. } => true,
        CheckSpec::Criteria { items } => items
            .iter()
            .all(|i| matches!(i.check, CheckSpec::Answer { .. })),
        _ => false,
    }
}

/// A lesson [`checks_without_code`] with every regex pattern in the
/// browser's subset.
fn offline_ready(l: &Lesson) -> bool {
    if !checks_without_code(l) {
        return false;
    }
    match &l.check {
        CheckSpec::Criteria { items } => items.iter().all(|i| match &i.check {
            CheckSpec::Answer { expected, mode, .. } => pattern_ok(*mode, expected),
            _ => false,
        }),
        CheckSpec::Answer { expected, mode, .. } => pattern_ok(*mode, expected),
        CheckSpec::Answers { items } => items.iter().all(item_ok),
        _ => true,
    }
}

/// Why lesson `l`, checked without running code, still needs signal on a
/// phone: the first of its regex patterns outside the phone's subset,
/// named ([`offline_regex_problem`]). `None` for any other lesson.
pub fn regex_needs_signal(l: &Lesson) -> Option<String> {
    if !checks_without_code(l) {
        return None;
    }
    // A pattern that doesn't compile is already a validation problem.
    let one = |mode: MatchMode, expected: &str| {
        (mode == MatchMode::Regex && Regex::new(expected).is_ok())
            .then(|| offline_regex_problem(expected))
            .flatten()
    };
    match &l.check {
        CheckSpec::Criteria { items } => items.iter().find_map(|i| match &i.check {
            CheckSpec::Answer { expected, mode, .. } => one(*mode, expected),
            _ => None,
        }),
        CheckSpec::Answer { expected, mode, .. } => one(*mode, expected),
        CheckSpec::Answers { items } => items.iter().find_map(|i| one(i.mode, &i.expected)),
        _ => None,
    }
}

fn item_ok(i: &AnswerItem) -> bool {
    pattern_ok(i.mode, &i.expected)
}

fn pattern_ok(mode: MatchMode, expected: &str) -> bool {
    mode != MatchMode::Regex || offline_regex_ok(expected)
}

/// The punctuation a backslash may escape: the same literal in Rust and in
/// JavaScript with the `u` flag.
const SYNTAX_ESCAPES: &str = "^$\\.*+?()[]{}|/";

/// Whether `pattern` means the same to the Rust `regex` crate and to a
/// browser's JavaScript engine, so the phone can check it. A small scanner
/// over a subset: literals and escaped punctuation, `\d \D \w \W \s \S \b
/// \B`, `.`, bracket classes without `[:`, `&&`, `--` or `~~`, `( )` and
/// `(?: )` groups, `|`, quantifiers (`* + ? {n} {n,} {n,m}`, each with a
/// lazy form), `^ $`, and one leading `(?i)`. Anything else is false. Escapes
/// are limited to `^ $ \ . * + ? ( ) [ ] { } | /` (and `-` inside a class);
/// a bare `}` or `]` outside a class is refused, as the `u` flag does.
///
/// The server runs the pattern as `^(?:p)[.!?]*$`. The JS port must use the
/// `u` flag and translate `\d \w \s \b .` to Rust's Unicode meanings (Task 3
/// owns that translation).
pub fn offline_regex_ok(pattern: &str) -> bool {
    offline_regex_problem(pattern).is_none()
}

/// What in `pattern` is outside the phone's subset ([`offline_regex_ok`]),
/// in words for an author: the first such construct, or `None` when the
/// phone can check it.
pub fn offline_regex_problem(pattern: &str) -> Option<String> {
    if Regex::new(pattern).is_err() {
        return Some("a pattern the server can't compile".into());
    }
    let body = pattern.strip_prefix("(?i)").unwrap_or(pattern);
    let c: Vec<char> = body.chars().collect();
    let mut i = 0;
    let mut depth = 0usize;
    // Whether the previous item can take a quantifier.
    let mut atom = false;
    while i < c.len() {
        match c[i] {
            '\\' => {
                i += 1;
                match c.get(i) {
                    Some('d' | 'D' | 'w' | 'W' | 's' | 'S') => atom = true,
                    Some('b' | 'B') => atom = false,
                    Some(ch) if SYNTAX_ESCAPES.contains(*ch) => atom = true,
                    Some(ch) => return Some(format!("the escape `\\{ch}`")),
                    None => return Some("a trailing `\\`".into()),
                }
            }
            '[' => match class_end(&c, i) {
                Ok(end) => {
                    i = end;
                    atom = true;
                }
                Err(why) => return Some(why),
            },
            '(' => {
                if c.get(i + 1) == Some(&'?') {
                    if c.get(i + 2) != Some(&':') {
                        let shown: String = c[i..(i + 3).min(c.len())].iter().collect();
                        return Some(format!("the group or flag `{shown}`"));
                    }
                    i += 2;
                }
                depth += 1;
                atom = false;
            }
            ')' => {
                if depth == 0 {
                    return Some("an unopened `)`".into());
                }
                depth -= 1;
                atom = true;
            }
            '|' => atom = false,
            ch @ ('}' | ']') => return Some(format!("a bare `{ch}` (escape it)")),
            '^' | '$' => atom = false,
            ch @ ('*' | '+' | '?') => {
                if !atom {
                    return Some(format!("a `{ch}` with nothing to repeat"));
                }
                lazy_suffix(&c, &mut i);
                atom = false;
            }
            '{' => match brace_end(&c, i) {
                Some(end) if atom => {
                    i = end;
                    lazy_suffix(&c, &mut i);
                    atom = false;
                }
                _ => return Some("a `{` that isn't a repeat count on something".into()),
            },
            _ => atom = true,
        }
        i += 1;
    }
    (depth != 0).then(|| "an unclosed `(`".into())
}

/// If a `?` follows `c[*i]`, steps onto it (the lazy form).
fn lazy_suffix(c: &[char], i: &mut usize) {
    if c.get(*i + 1) == Some(&'?') {
        *i += 1;
    }
}

/// The index of the `}` closing a `{n}`, `{n,}` or `{n,m}` at `c[start]`.
fn brace_end(c: &[char], start: usize) -> Option<usize> {
    let close = start + c[start..].iter().position(|&ch| ch == '}')?;
    let inner: String = c[start + 1..close].iter().collect();
    let (lo, hi) = inner.split_once(',').unwrap_or((&inner, &inner));
    let digits = |s: &str| s.chars().all(|ch| ch.is_ascii_digit());
    (!lo.is_empty() && digits(lo) && digits(hi)).then_some(close)
}

/// The index of the `]` closing the bracket class opened at `c[start]`,
/// or what in it the phone can't read the same way.
fn class_end(c: &[char], start: usize) -> Result<usize, String> {
    let mut i = start + 1;
    if c.get(i) == Some(&'^') {
        i += 1;
    }
    // A leading `]` is a literal to Rust and the end of an empty class to
    // JavaScript.
    if c.get(i) == Some(&']') {
        return Err("a class starting with `]`".into());
    }
    while i < c.len() {
        match c[i] {
            ']' => return Ok(i),
            '[' => {
                return Err("a `[` inside a class (such as `[:alpha:]` or a nested class)".into())
            }
            '\\' => {
                i += 1;
                match c.get(i) {
                    Some('d' | 'D' | 'w' | 'W' | 's' | 'S') => {}
                    Some(ch) if SYNTAX_ESCAPES.contains(*ch) || *ch == '-' => {}
                    Some(ch) => return Err(format!("the escape `\\{ch}` in a class")),
                    None => return Err("a trailing `\\`".into()),
                }
            }
            '&' | '-' | '~' if c.get(i + 1) == Some(&c[i]) => {
                return Err(format!("the class operator `{0}{0}`", c[i]))
            }
            _ => {}
        }
        i += 1;
    }
    Err("an unclosed class".into())
}
