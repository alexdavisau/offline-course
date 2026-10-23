//! The Insights tables as CSV (Analytics_Design §3.2 "CSV export", §3.10).
//!
//! The same rows and columns as the screens, with the views' filters
//! already applied, and:
//! - numbers unformatted; durations in seconds;
//! - a [`Ratio`] as three columns, `<name>_n`, `<name>_d` and
//!   `<name>_pct` (ruling M13), all empty when there is no ratio (nobody
//!   to count, the screen's "—"), and `_pct` empty under small numbers;
//! - times as ISO 8601 in UTC ([`iso_utc`]), never a local time, so a file
//!   means the same wherever it is opened; `due_on` as stored;
//! - every text cell through [`cell`] (the formula guard, then RFC 4180
//!   quoting), because names and titles are user- or author-controlled;
//! - a header row, and CRLF line endings;
//! - one rectangular table per file: a lesson's figures, reasons and
//!   stuck list are three files ([`LessonPart`]).
//!
//! The People CSV has `due_on` and `due` but no "overdue" column (D2):
//! overdue depends on which calendar day it is, which needs a time zone
//! the server doesn't have. The screen works it out in the browser.
//!
//! Pure: no clock, no I/O, no time zone.

use super::views::{CoursesView, FunnelView, LessonView, PeopleView};
use super::Ratio;
use crate::courses::assign::Status;
use crate::game::civil;

/// `unix` as `YYYY-MM-DDTHH:MM:SSZ`, in UTC.
pub fn iso_utc(unix: i64) -> String {
    let (y, m, d) = civil(unix.div_euclid(86_400));
    let s = unix.rem_euclid(86_400);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        s / 3600,
        s % 3600 / 60,
        s % 60
    )
}

/// One text cell: a leading `'` when `s` starts with `=`, `+`, `-`, `@`, a
/// tab or a CR (so a spreadsheet shows a formula as text), then RFC 4180
/// quoting when it holds a comma, a quote, a CR or an LF (quotes doubled).
pub fn cell(s: &str) -> String {
    let guarded = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{s}")
    } else {
        s.to_string()
    };
    if guarded.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", guarded.replace('"', "\"\""))
    } else {
        guarded
    }
}

/// A CSV and how many data records it has (headers and blank separator
/// lines aren't counted): the export log's `rows`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Csv {
    pub text: String,
    pub rows: usize,
}

impl Csv {
    fn new() -> Csv {
        Csv {
            text: String::new(),
            rows: 0,
        }
    }

    fn line(&mut self, cells: &[String]) {
        self.text.push_str(&cells.join(","));
        self.text.push_str("\r\n");
    }

    fn header(&mut self, names: &[String]) {
        let cells: Vec<String> = names.iter().map(|n| cell(n)).collect();
        self.line(&cells);
    }

    fn row(&mut self, cells: &[String]) {
        self.line(cells);
        self.rows += 1;
    }
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// `<name>_n`, `<name>_d`, `<name>_pct`.
fn ratio_names(name: &str) -> [String; 3] {
    [
        format!("{name}_n"),
        format!("{name}_d"),
        format!("{name}_pct"),
    ]
}

fn ratio(r: &Ratio) -> [String; 3] {
    if r.d == 0 {
        return [String::new(), String::new(), String::new()];
    }
    [r.n.to_string(), r.d.to_string(), opt(r.pct)]
}

fn opt<T: ToString>(v: Option<T>) -> String {
    v.map_or_else(String::new, |x| x.to_string())
}

fn time(v: Option<i64>) -> String {
    v.map_or_else(String::new, iso_utc)
}

/// An assignment status as the JSON names it (`not_started`).
fn status_name(s: Status) -> &'static str {
    match s {
        Status::NotStarted => "not_started",
        Status::InProgress => "in_progress",
        Status::Done => "done",
        Status::ChaptersMissing => "chapters_missing",
    }
}

/// The Courses table: one row per loaded course.
pub fn courses_table(v: &CoursesView) -> Csv {
    let mut out = Csv::new();
    let mut header = names(&["id", "title", "visibility", "started", "finished"]);
    header.extend(ratio_names("completion"));
    header.extend(names(&[
        "median_finish_secs",
        "active_7d",
        "active_30d",
        "stopped",
        "event_play_tables",
        "event_play_events",
    ]));
    out.header(&header);
    for c in &v.courses {
        let mut row = vec![
            cell(&c.id),
            cell(&c.title),
            cell(c.visibility.as_deref().unwrap_or("")),
            c.started.to_string(),
            c.finished.to_string(),
        ];
        row.extend(ratio(&c.completion));
        row.extend([
            opt(c.median_finish_secs),
            c.active_7d.to_string(),
            c.active_30d.to_string(),
            c.stopped.to_string(),
            c.event_play.tables.to_string(),
            c.event_play.events.to_string(),
        ]);
        out.row(&row);
    }
    out
}

/// A course's funnel: one row per lesson of the active version, in course
/// order.
pub fn funnel_table(v: &FunnelView) -> Csv {
    let mut out = Csv::new();
    let mut header = names(&["chapter_title", "key", "title"]);
    header.extend(ratio_names("passed"));
    header.extend(names(&["stuck", "stall"]));
    out.header(&header);
    for r in &v.rows {
        let mut row = vec![cell(&r.chapter_title), cell(&r.key), cell(&r.title)];
        row.extend(ratio(&r.passed));
        row.extend([r.stuck.to_string(), r.stall.to_string()]);
        out.row(&row);
    }
    out
}

/// One of a lesson's three tables (ruling on concern 1: one rectangular
/// table per file, as the screen shows three).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LessonPart {
    /// The figures: one row.
    Figures,
    /// The top failure reasons.
    Reasons,
    /// The people Stuck here.
    Stuck,
}

impl LessonPart {
    pub const ALL: [LessonPart; 3] = [LessonPart::Figures, LessonPart::Reasons, LessonPart::Stuck];

    /// `figures`, `reasons` or `stuck`.
    pub fn parse(s: &str) -> Option<LessonPart> {
        LessonPart::ALL.into_iter().find(|p| p.as_str() == s)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            LessonPart::Figures => "figures",
            LessonPart::Reasons => "reasons",
            LessonPart::Stuck => "stuck",
        }
    }
}

/// One of a lesson's tables: the figures (one row), the top failure
/// reasons (labels only), or the people Stuck here.
pub fn lesson_table(v: &LessonView, part: LessonPart) -> Csv {
    match part {
        LessonPart::Figures => lesson_figures(v),
        LessonPart::Reasons => {
            let mut out = Csv::new();
            out.header(&names(&["reason", "attempts", "people"]));
            for r in &v.reasons {
                out.row(&[cell(&r.label), r.attempts.to_string(), r.people.to_string()]);
            }
            out
        }
        LessonPart::Stuck => {
            let mut out = Csv::new();
            out.header(&names(&["display_name", "username", "since"]));
            for s in &v.stuck {
                out.row(&[cell(&s.display_name), cell(&s.username), iso_utc(s.since)]);
            }
            out
        }
    }
}

fn lesson_figures(v: &LessonView) -> Csv {
    let mut out = Csv::new();
    let mut header = names(&["course_id", "key", "title", "revision", "revision_since"]);
    header.extend(ratio_names("pass_rate"));
    header.push(if v.abp_approximate {
        "attempts_before_pass_median (approximate)".to_string()
    } else {
        "attempts_before_pass_median".to_string()
    });
    for r in ["first_time", "hint_rate", "reveal_rate", "needed_answer"] {
        header.extend(ratio_names(r));
    }
    header.extend(names(&[
        "median_time_secs",
        "timed_from_open",
        "timed_from_first_event",
    ]));
    out.header(&header);
    let mut row = vec![
        cell(&v.course_id),
        cell(&v.key),
        cell(&v.title),
        v.revision.to_string(),
        time(v.revision_since),
    ];
    row.extend(ratio(&v.pass_rate));
    row.push(opt(v.attempts_median));
    for r in [
        &v.first_time,
        &v.hint_rate,
        &v.reveal_rate,
        &v.needed_answer,
    ] {
        row.extend(ratio(r));
    }
    row.extend([
        opt(v.median_time_secs),
        v.timed_from_open.to_string(),
        v.timed_from_first_event.to_string(),
    ]);
    out.row(&row);
    out
}

/// The People table, in long format (ruling on concern 2, accepted): one
/// row per person × live assignment, so each cell
/// holds one value. A person with no assignment has one row, its
/// assignment columns empty; one with two has two rows, the person's
/// columns repeated. Stopped courses and Stuck lessons (`course/key`) are
/// listed in one cell each, separated by `"; "`.
pub fn people_table(v: &PeopleView) -> Csv {
    let mut out = Csv::new();
    out.header(&names(&[
        "display_name",
        "username",
        "started",
        "finished",
        "stopped",
        "last_active",
        "stuck_on",
        "assignment_course",
        "assignment_status",
        "assignment_done",
        "assignment_total",
        "due_on",
        "due",
    ]));
    for p in &v.people {
        let stuck: Vec<String> = p
            .stuck_on
            .iter()
            .map(|s| format!("{}/{}", s.course, s.key))
            .collect();
        let person = [
            cell(&p.display_name),
            cell(&p.username),
            p.started.to_string(),
            p.finished.to_string(),
            cell(&p.stopped.join("; ")),
            time(p.last_active),
            cell(&stuck.join("; ")),
        ];
        if p.assignments.is_empty() {
            let mut row = person.to_vec();
            row.extend(std::iter::repeat_n(String::new(), 6));
            out.row(&row);
        }
        for a in &p.assignments {
            let mut row = person.to_vec();
            row.extend([
                cell(&a.course),
                status_name(a.status).to_string(),
                a.done.to_string(),
                a.total.to_string(),
                cell(a.due_on.as_deref().unwrap_or("")),
                a.due.to_string(),
            ]);
            out.row(&row);
        }
    }
    out
}

/// [`courses_table`]'s text.
pub fn courses_csv(v: &CoursesView) -> String {
    courses_table(v).text
}

/// [`funnel_table`]'s text.
pub fn funnel_csv(v: &FunnelView) -> String {
    funnel_table(v).text
}

/// [`lesson_table`]'s figures, as text.
pub fn lesson_csv(v: &LessonView) -> String {
    lesson_table(v, LessonPart::Figures).text
}

/// [`people_table`]'s text.
pub fn people_csv(v: &PeopleView) -> String {
    people_table(v).text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_utc_is_utc() {
        assert_eq!(iso_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_utc(1_800_000_000), "2027-01-15T08:00:00Z");
        assert_eq!(iso_utc(1_761_190_320), "2025-10-23T03:32:00Z");
        // A leap day, and the second before midnight.
        assert_eq!(iso_utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso_utc(86_399), "1970-01-01T23:59:59Z");
        assert_eq!(iso_utc(-1), "1969-12-31T23:59:59Z");
    }

    #[test]
    fn cell_guards_formulas_and_quotes() {
        assert_eq!(cell("Ana"), "Ana");
        assert_eq!(cell(""), "");
        assert_eq!(cell(r#"=HYPERLINK("x")"#), r#""'=HYPERLINK(""x"")""#);
        for lead in ["=1", "+1", "-1", "@1", "\t1"] {
            assert_eq!(cell(lead), format!("'{lead}"), "{lead:?}");
        }
        assert_eq!(cell("\r1"), "\"'\r1\"");
        assert_eq!(cell("a,b"), "\"a,b\"");
        assert_eq!(cell("a\nb"), "\"a\nb\"");
        assert_eq!(cell(r#"say "hi""#), r#""say ""hi""""#);
        // Only a leading character is guarded.
        assert_eq!(cell("a=b"), "a=b");
        assert_eq!(cell("1-2"), "1-2");
    }

    /// The CSV names a status exactly as the JSON does.
    #[test]
    fn status_names_match_the_json() {
        for s in [
            Status::NotStarted,
            Status::InProgress,
            Status::Done,
            Status::ChaptersMissing,
        ] {
            assert_eq!(serde_json::to_value(s).unwrap(), status_name(s));
        }
    }

    #[test]
    fn a_ratio_is_three_cells() {
        assert_eq!(ratio(&Ratio::new(2, 3)), ["2", "3", ""]);
        assert_eq!(ratio(&Ratio::new(4, 6)), ["4", "6", "67"]);
        assert_eq!(ratio(&Ratio::new(0, 0)), ["", "", ""]);
    }
}
