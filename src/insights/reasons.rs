//! Failure reasons as fixed labels, never raw text (Analytics_Design §3.5).
//!
//! A failed attempt's `detail.failures` strings hold learner text (typed
//! answers, file lines, SQL rows, crash lines), so none is ever kept. Each
//! is turned into a closed [`Reason`] and, when its `"{goal}: "` prefix is
//! one of the loaded lesson's own goals, that goal's index ([`GoalLabel`]).
//!
//! Plan 2g Task 2 declares the types (ruling B3); Task 3 adds the
//! allow-list that buckets a failure string into them.

use serde::Serialize;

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
