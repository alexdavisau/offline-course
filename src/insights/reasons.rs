//! Failure reasons as fixed labels, never raw text (Analytics_Design §3.5).
//!
//! A failed attempt's `detail.failures` strings hold learner text (typed
//! answers, file lines, SQL rows, crash lines), so none is ever kept. Each
//! is turned into a closed [`Reason`] and, when its `"{goal}: "` prefix is
//! one of the loaded lesson's own goals, that goal's index ([`GoalLabel`]).
//!
//! Plan 2g Task 2 declares the types (ruling B3); Task 3 adds the
//! allow-list ([`bucket`]) that turns a failure string into them. Every
//! shape is anchored at both ends, and nothing of the string survives the
//! match: only the [`Reason`] and the goal's index leave this module.

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

use crate::check::command::timeout_message;
use crate::check::sql::{TEXT_NULL_NUDGE, TOO_LONG, TOO_MANY_ROWS};

/// Why a check failed, by the shape of its message. Each variant has one
/// fixed label ([`Reason::label`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum Reason {
    WrongAnswer,
    NoAnswer,
    LineDiffers,
    LineCount,
    TextMissing,
    FileMissing,
    NotText,
    ExtraRows,
    RowsMissing,
    RowCount,
    RowOrder,
    ColumnOrder,
    ColumnCount,
    ColumnNames,
    TextNull,
    SqlError(SqlClass),
    Crashed,
    TimedOut,
    Other,
}

/// The class of an SQLite error, with its quoted part dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum SqlClass {
    NoSuchColumn,
    NoSuchTable,
    NoSuchFunction,
    SyntaxError,
    AmbiguousColumn,
    AggregateInWhere,
    IncompleteInput,
    Other,
}

/// A verified goal: an index into the lesson's goals
/// ([`super::LessonMeta::goals`]), never a copied string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct GoalLabel(pub u16);

impl SqlClass {
    /// The class as the label shows it.
    pub fn label(self) -> &'static str {
        match self {
            SqlClass::NoSuchColumn => "no such column",
            SqlClass::NoSuchTable => "no such table",
            SqlClass::NoSuchFunction => "no such function",
            SqlClass::SyntaxError => "syntax error",
            SqlClass::AmbiguousColumn => "ambiguous column name",
            SqlClass::AggregateInWhere => "aggregate in WHERE",
            SqlClass::IncompleteInput => "incomplete input",
            SqlClass::Other => "other",
        }
    }
}

impl Reason {
    /// The fixed label shown for this reason.
    pub fn label(self) -> String {
        let fixed = match self {
            Reason::WrongAnswer => "Wrong answer",
            Reason::NoAnswer => "No answer typed",
            Reason::LineDiffers => "A line differs from the expected file",
            Reason::LineCount => "Wrong number of lines",
            Reason::TextMissing => "Expected text missing",
            Reason::FileMissing => "File not there yet",
            Reason::NotText => "File isn't readable text",
            Reason::ExtraRows => "Extra or wrong rows",
            Reason::RowsMissing => "Rows missing",
            Reason::RowCount => "Wrong number of rows",
            Reason::RowOrder => "Rows in the wrong order or wrong",
            Reason::ColumnOrder => "Columns in the wrong order",
            Reason::ColumnCount => "Wrong columns chosen",
            Reason::ColumnNames => "Column names differ",
            Reason::TextNull => "The text 'NULL', not a missing value",
            // The spec's own wording for this one (ruling M20).
            Reason::SqlError(SqlClass::AggregateInWhere) => "SQL: aggregate in WHERE",
            Reason::SqlError(class) => return format!("SQL error: {}", class.label()),
            Reason::Crashed => "Code crashed",
            Reason::TimedOut => "Timed out",
            Reason::Other => "Other (check message)",
        };
        fixed.to_string()
    }

    /// The label for this reason under `goal`, one of `goals` (the
    /// lesson's own goal text): `"{goal}: {label}"`. A goal index outside
    /// `goals` shows no goal.
    pub fn label_under(self, goal: Option<GoalLabel>, goals: &[String]) -> String {
        match goal.and_then(|g| goals.get(usize::from(g.0))) {
            Some(text) => format!("{text}: {}", self.label()),
            None => self.label(),
        }
    }
}

/// What every SQL error a `sql_rows` check reports starts with
/// (`check::sql::run_sql_rows_budget`).
const SQL_FAILED: &str = "your query failed: ";

/// What `check::sql::with_nudge` adds to a "misuse of aggregate" error
/// when the query has a WHERE.
const AGGREGATE_NUDGE: &str = " — aggregates go in HAVING, not WHERE";

/// `failure`'s bucket: a verified goal, when its `"{goal}: "` prefix is one
/// of `goal_labels` (the lesson's criteria names or answer-box labels, in
/// check order; the longest such goal wins), then the [`Reason`] of the
/// rest. A prefix that isn't one of `goal_labels` is not split off, so a
/// synced device can't invent a goal: the whole string is matched, and
/// with an unknown goal in front it reads as [`Reason::Other`].
pub fn bucket(failure: &str, goal_labels: &[&str]) -> (Option<GoalLabel>, Reason) {
    let goal = goal_labels
        .iter()
        .enumerate()
        .filter(|(_, g)| {
            failure
                .strip_prefix(**g)
                .is_some_and(|rest| rest.starts_with(": "))
        })
        .max_by_key(|(i, g)| (g.len(), std::cmp::Reverse(*i)))
        .and_then(|(i, g)| Some((GoalLabel(u16::try_from(i).ok()?), g.len() + 2)));
    match goal {
        Some((label, cut)) => (Some(label), reason(&failure[cut..])),
        None => (None, reason(failure)),
    }
}

/// The reason for one failure message, with no goal prefix.
fn reason(msg: &str) -> Reason {
    if let Some(e) = msg.strip_prefix(SQL_FAILED) {
        return Reason::SqlError(sql_class(e));
    }
    if msg == TEXT_NULL_NUDGE {
        return Reason::TextNull;
    }
    if [
        "type an answer first",
        "write a query first",
        "pick an answer first",
    ]
    .contains(&msg)
    {
        return Reason::NoAnswer;
    }
    if msg == TOO_LONG {
        return Reason::TimedOut;
    }
    if msg == TOO_MANY_ROWS {
        return Reason::RowCount;
    }
    shapes()
        .iter()
        .find(|(re, _)| re.is_match(msg))
        .map_or(Reason::Other, |&(_, r)| r)
}

/// The class of an SQLite message (after [`SQL_FAILED`]), by its fixed
/// words only.
fn sql_class(e: &str) -> SqlClass {
    let starts = |p: &str| e.starts_with(p);
    if starts("no such column: ") {
        SqlClass::NoSuchColumn
    } else if starts("no such table: ") {
        SqlClass::NoSuchTable
    } else if starts("no such function: ") {
        SqlClass::NoSuchFunction
    } else if starts("ambiguous column name: ") {
        SqlClass::AmbiguousColumn
    } else if starts("misuse of aggregate") && e.ends_with(AGGREGATE_NUDGE) {
        // Only with the check's nudge, which it adds when the query has a
        // WHERE: a nested aggregate (`SUM(COUNT(*))`) has none (review fix).
        SqlClass::AggregateInWhere
    } else if e == "incomplete input" {
        SqlClass::IncompleteInput
    } else if syntax_error().is_match(e) {
        SqlClass::SyntaxError
    } else {
        SqlClass::Other
    }
}

fn syntax_error() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?s)\Anear ".*": syntax error\z"#).expect("a valid pattern"))
}

/// The anchored shapes, in order, compiled once. `{file}` is one word (no
/// whitespace): lesson file names have none, and it keeps author messages
/// such as "your output is missing: a header" out of the file shapes.
fn shapes() -> &'static [(Regex, Reason)] {
    static SHAPES: OnceLock<Vec<(Regex, Reason)>> = OnceLock::new();
    SHAPES.get_or_init(|| {
        // `timeout_message(n)` around its number, so the two can't drift.
        let t = timeout_message(7);
        let (before, after) = t.split_once('7').expect("the message names its seconds");
        let timeout = format!(r"{}\d+{}", regex::escape(before), regex::escape(after));
        let file = r"\S+";
        [
            (timeout, Reason::TimedOut),
            (r"it took longer than \d+ s — .*".into(), Reason::TimedOut),
            (r#"you answered ".*", which isn't right(?: — .*)?"#.into(), Reason::WrongAnswer),
            // A `choice` question (`check::choice`): a wrong set, with or
            // without its hint, or a pick that isn't an option.
            (r"that isn't right(?: — .*)?".into(), Reason::WrongAnswer),
            (r"that isn't one of the options".into(), Reason::WrongAnswer),
            // A setup lesson's `tool` check (`check::tool`): the program's
            // name and the versions, never kept.
            (r"found .+ \S+; this course needs \S+ or later".into(), Reason::WrongAnswer),
            (
                r"no version found in that output: run .+ and paste everything it prints".into(),
                Reason::NoAnswer,
            ),
            // The same from the local app's direct run, which shows no paste box.
            (
                r"no version found in what .+ printed: run it in a terminal to see what it prints".into(),
                Reason::NoAnswer,
            ),
            (r"the check script crashed: .*".into(), Reason::Crashed),
            (r"unexpected row \(.*\)".into(), Reason::ExtraRows),
            (r"1 expected row is missing|[0-9]+ expected rows are missing".into(), Reason::RowsMissing),
            (
                r"query returned \d+ rows, expected \d+(?: — did you forget the WHERE clause\?)?".into(),
                Reason::RowCount,
            ),
            (
                r"row \d+ is \(.*\), which isn't the row that belongs there — check the ORDER BY and the values".into(),
                Reason::RowOrder,
            ),
            (
                r"right values, columns in the wrong order — check the order in your SELECT|couldn't match your columns automatically — list them in the order the question gives".into(),
                Reason::ColumnOrder,
            ),
            (
                r"your query returns \d+ columns? \(.*\); the answer has \d+ columns?(?: \(.*\))?\. Check which columns you chose".into(),
                Reason::ColumnCount,
            ),
            (
                r"your columns are named \(.*\); the question asks for \(.*\)\. Check your aliases \(AS \.\.\.\)".into(),
                Reason::ColumnNames,
            ),
            (format!(r#"{file} line \d+ should be ".*" but is ".*""#), Reason::LineDiffers),
            (format!(r"{file} has \d+ lines, expected \d+"), Reason::LineCount),
            (format!(r"{file} isn't readable text \(is it saved as UTF-8\?\)"), Reason::NotText),
            (
                format!(r"{file} couldn't be read: stream did not contain valid UTF-8"),
                Reason::NotText,
            ),
            (format!(r"{file} doesn't exist yet"), Reason::FileMissing),
            (format!(r"{file} is missing: .*"), Reason::TextMissing),
        ]
        .into_iter()
        .map(|(p, r): (String, Reason)| {
            let re = Regex::new(&format!(r"(?s)\A(?:{p})\z")).expect("a valid pattern");
            (re, r)
        })
        .collect()
    })
}

/// One real example of every shape [`bucket`] knows, with its reason: the
/// pinned list the shape tests walk (`tests/insights_reasons.rs`).
#[doc(hidden)]
pub const KNOWN_SHAPES: &[(&str, Reason)] = &[
    ("you answered \"blue\", which isn't right", Reason::WrongAnswer),
    ("you answered \"blue\", which isn't right — it's a colour", Reason::WrongAnswer),
    ("type an answer first", Reason::NoAnswer),
    ("pick an answer first", Reason::NoAnswer),
    ("that isn't right", Reason::WrongAnswer),
    ("that isn't right — the doses were changed", Reason::WrongAnswer),
    ("that isn't one of the options", Reason::WrongAnswer),
    ("found Neovim 0.9.5; this course needs 0.10 or later", Reason::WrongAnswer),
    (
        "no version found in that output: run nvim --version and paste everything it prints",
        Reason::NoAnswer,
    ),
    (
        "no version found in what py --version printed: run it in a terminal to see what it prints",
        Reason::NoAnswer,
    ),
    ("write a query first", Reason::NoAnswer),
    ("practice.txt line 2 should be \"b\" but is \"c\"", Reason::LineDiffers),
    ("practice.txt has 3 lines, expected 2", Reason::LineCount),
    ("notes.txt is missing: done", Reason::TextMissing),
    ("practice.txt doesn't exist yet", Reason::FileMissing),
    ("query.sql doesn't exist yet", Reason::FileMissing),
    ("practice.txt isn't readable text (is it saved as UTF-8?)", Reason::NotText),
    (
        "query.sql couldn't be read: stream did not contain valid UTF-8",
        Reason::NotText,
    ),
    ("unexpected row (1, bun)", Reason::ExtraRows),
    ("1 expected row is missing", Reason::RowsMissing),
    ("2 expected rows are missing", Reason::RowsMissing),
    ("query returned 3 rows, expected 1", Reason::RowCount),
    ("query returned 3 rows, expected 1 — did you forget the WHERE clause?", Reason::RowCount),
    (TOO_MANY_ROWS, Reason::RowCount),
    (
        "row 1 is (3, pie), which isn't the row that belongs there — check the ORDER BY and the values",
        Reason::RowOrder,
    ),
    ("right values, columns in the wrong order — check the order in your SELECT", Reason::ColumnOrder),
    (
        "couldn't match your columns automatically — list them in the order the question gives",
        Reason::ColumnOrder,
    ),
    (
        "your query returns 1 column (id); the answer has 2 columns. Check which columns you chose",
        Reason::ColumnCount,
    ),
    (
        "your query returns 2 columns (id, name); the answer has 1 column (id). Check which columns you chose",
        Reason::ColumnCount,
    ),
    (
        "your columns are named (id, nm); the question asks for (id, name). Check your aliases (AS ...)",
        Reason::ColumnNames,
    ),
    (TEXT_NULL_NUDGE, Reason::TextNull),
    ("your query failed: no such column: nm", Reason::SqlError(SqlClass::NoSuchColumn)),
    ("your query failed: no such table: tt", Reason::SqlError(SqlClass::NoSuchTable)),
    ("your query failed: no such function: SUMM", Reason::SqlError(SqlClass::NoSuchFunction)),
    ("your query failed: near \"SELEC\": syntax error", Reason::SqlError(SqlClass::SyntaxError)),
    ("your query failed: ambiguous column name: id", Reason::SqlError(SqlClass::AmbiguousColumn)),
    (
        "your query failed: misuse of aggregate: COUNT() — aggregates go in HAVING, not WHERE",
        Reason::SqlError(SqlClass::AggregateInWhere),
    ),
    (
        "your query failed: misuse of aggregate function COUNT()",
        Reason::SqlError(SqlClass::Other),
    ),
    ("your query failed: incomplete input", Reason::SqlError(SqlClass::IncompleteInput)),
    ("your query failed: unrecognized token: \"'x\"", Reason::SqlError(SqlClass::Other)),
    ("your query failed: Multiple statements provided", Reason::SqlError(SqlClass::Other)),
    ("the check script crashed: ZeroDivisionError: division by zero", Reason::Crashed),
    ("the check script crashed: it ended without calling done()", Reason::Crashed),
    ("the check took longer than 10 s — is there an infinite loop?", Reason::TimedOut),
    (TOO_LONG, Reason::TimedOut),
    ("it took longer than 5 s — does a recursive query never stop?", Reason::TimedOut),
    ("your output is missing a header", Reason::Other),
    ("the check script printed a malformed fail line: {\"fail\" oops", Reason::Other),
    ("the check script's output couldn't be read", Reason::Other),
];
