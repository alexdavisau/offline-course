//! The SQL Run button (Plan 2c): a lesson's SQL file run against its seed,
//! printed as `sqlite3 -header -column -nullvalue NULL` prints it, so the
//! local app no longer needs the `sqlite3` CLI and the server can show the
//! same output.
//!
//! The script is cut into chunks as the CLI reads its input
//! ([`chunks`]), each chunk's statements run in turn, and the results are
//! laid out by [`format_column_mode`]. Successful output is golden-tested
//! against `/usr/bin/sqlite3` 3.54.0 (`tests/sql_run_format.rs`). The one
//! deliberate difference is an error: the CLI prints `Parse error near line
//! N: …` and carries on with the next chunk; Run prints `Error in statement
//! N: <SQLite's message>` and stops.

use super::command::{ProcessOutput, OUTPUT_CAP};

/// One value of a result row, as the CLI prints it.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// Shown as `NULL`, left-aligned.
    Null,
    /// An integer or real, in SQLite's own text form; right-aligned.
    Number(String),
    /// Text, or a blob's bytes (lossy UTF-8); left-aligned.
    Text(String),
}

/// One statement's result: its column names and rows.
#[derive(Debug, Clone, PartialEq)]
pub struct ResultSet {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
}

/// What Run prints, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    /// An input chunk, shown before it runs (`echo = true`).
    Echo(String),
    /// A statement's rows (none are printed for a set with no rows).
    Set(ResultSet),
}

/// Why the script stopped early.
#[derive(Debug, Clone, PartialEq)]
pub struct RunError {
    /// 1-based, counting the script's statements; 0 when the lesson's seed
    /// stopped before the script began.
    pub statement: usize,
    pub message: String,
    /// The deadline stopped it.
    pub timed_out: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SqlRunOutput {
    pub items: Vec<Item>,
    pub error: Option<RunError>,
}

/// What a chunk of input is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChunkKind {
    /// Whitespace, comments or a `#` line: echoed, nothing runs.
    Blank,
    /// SQL: one or more statements.
    Sql,
    /// A CLI dot-command (`.tables`), which Run doesn't have.
    Dot,
}

/// A piece of the script as the CLI reads it: a blank line, a dot-command,
/// or the lines up to a complete SQL statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    /// The text the CLI echoes (and, for SQL, runs).
    pub text: String,
    pub kind: ChunkKind,
}

/// The CLI's `IsSpace`.
fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// The CLI's `_all_whitespace`: only whitespace and complete comments.
fn all_whitespace(z: &str) -> bool {
    let b = z.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if is_space(b[i]) {
            i += 1;
        } else if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
            i += 2;
            while i < b.len() && !(b[i] == b'*' && b.get(i + 1) == Some(&b'/')) {
                i += 1;
            }
            if i >= b.len() {
                return false;
            }
            i += 2;
        } else if b[i] == b'-' && b.get(i + 1) == Some(&b'-') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else {
            return false;
        }
    }
    true
}

/// SQLite's own `sqlite3_complete`: whether `sql` ends with a complete
/// statement.
fn complete(sql: &str) -> bool {
    let Ok(c) = std::ffi::CString::new(sql) else {
        return false;
    };
    // SAFETY: `c` is a valid NUL-terminated string that outlives the call;
    // sqlite3_complete only reads it.
    unsafe { rusqlite::ffi::sqlite3_complete(c.as_ptr()) != 0 }
}

/// Cuts a script into chunks exactly as the `sqlite3` CLI's `process_input`
/// reads its input, line by line:
/// - with nothing pending, a line of only whitespace and comments, or one
///   starting `#`, is its own blank chunk; one starting `.` is a dot-command;
/// - otherwise the line is added to the pending SQL (the first one without
///   its leading whitespace), which becomes a chunk once SQLite calls it
///   complete; what's left at the end is a last chunk.
pub fn chunks(script: &str) -> Vec<Chunk> {
    let mut out = Vec::new();
    let mut pending = String::new();
    let mut lines: Vec<&str> = script.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    for line in lines {
        if pending.is_empty() {
            if all_whitespace(line) || line.starts_with('#') {
                out.push(Chunk {
                    text: line.to_string(),
                    kind: ChunkKind::Blank,
                });
                continue;
            }
            if line.starts_with('.') {
                out.push(Chunk {
                    text: line.to_string(),
                    kind: ChunkKind::Dot,
                });
                continue;
            }
            pending.push_str(line.trim_start_matches(|c: char| c.is_ascii() && is_space(c as u8)));
        } else {
            pending.push('\n');
            pending.push_str(line);
        }
        if line.contains(';') && complete(&pending) {
            out.push(Chunk {
                text: std::mem::take(&mut pending),
                kind: ChunkKind::Sql,
            });
        }
    }
    if !pending.is_empty() && !all_whitespace(&pending) {
        out.push(Chunk {
            text: pending,
            kind: ChunkKind::Sql,
        });
    }
    out
}

/// The display width the CLI gives a character: 0 for combining marks and
/// zero-width characters, 2 for East Asian wide ones (not emoji, which the
/// 3.54 CLI counts as 1), 1 otherwise. Measured against `/usr/bin/sqlite3`.
fn char_width(c: char) -> usize {
    let u = c as u32;
    let zero = matches!(u,
        0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05BD | 0x0610..=0x061A
        | 0x064B..=0x065F | 0x0E31 | 0x0E34..=0x0E3A | 0x0E47..=0x0E4E
        | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x200B..=0x200F | 0x2028..=0x202E
        | 0x2060..=0x2064 | 0x20D0..=0x20FF | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F
        | 0xFEFF);
    let wide = matches!(u,
        0x1100..=0x115F | 0x2329 | 0x232A | 0x2E80..=0x303E | 0x3040..=0xA4CF
        | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE10..=0xFE19 | 0xFE30..=0xFE6F
        | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x20000..=0x2FFFD | 0x30000..=0x3FFFD);
    if zero {
        0
    } else if wide {
        2
    } else {
        1
    }
}

fn width(s: &str) -> usize {
    s.chars().map(char_width).sum()
}

/// A value as the CLI shows it: one string per line; tabs expanded to the
/// next multiple of 8 within the line, and other control characters in
/// caret form (`^A`).
fn shown(raw: &str) -> Vec<String> {
    raw.split('\n')
        .map(|line| {
            let mut o = String::new();
            let mut col = 0;
            for c in line.chars() {
                match c {
                    '\t' => {
                        let n = 8 - col % 8;
                        o.extend(std::iter::repeat_n(' ', n));
                        col += n;
                    }
                    c if (c as u32) < 0x20 => {
                        o.push('^');
                        o.push(char::from(c as u8 + 0x40));
                        col += 2;
                    }
                    c => {
                        o.push(c);
                        col += char_width(c);
                    }
                }
            }
            o
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Align {
    Left,
    Right,
    Centre,
}

fn pad(s: &str, w: usize, align: Align) -> String {
    let room = w.saturating_sub(width(s));
    let (left, right) = match align {
        Align::Left => (0, room),
        Align::Right => (room, 0),
        Align::Centre => (room / 2, room - room / 2),
    };
    format!("{}{s}{}", " ".repeat(left), " ".repeat(right))
}

/// Prints one row (each cell possibly several lines) as the CLI does: cells
/// padded to the column width, two spaces apart, trailing spaces dropped.
fn emit(cells: &[(Vec<String>, Align)], widths: &[usize], out: &mut String) {
    let height = cells.iter().map(|(l, _)| l.len()).max().unwrap_or(1);
    for i in 0..height {
        let line: Vec<String> = cells
            .iter()
            .zip(widths)
            .map(|((lines, align), w)| pad(lines.get(i).map_or("", String::as_str), *w, *align))
            .collect();
        out.push_str(line.join("  ").trim_end_matches(' '));
        out.push('\n');
    }
}

fn format_set(set: &ResultSet, out: &mut String) {
    if set.rows.is_empty() || set.columns.is_empty() {
        return;
    }
    let header: Vec<(Vec<String>, Align)> = set
        .columns
        .iter()
        .map(|c| (shown(c), Align::Centre))
        .collect();
    let rows: Vec<Vec<(Vec<String>, Align)>> = set
        .rows
        .iter()
        .map(|r| {
            r.iter()
                .map(|c| match c {
                    Cell::Null => (vec!["NULL".to_string()], Align::Left),
                    Cell::Number(n) => (shown(n), Align::Right),
                    Cell::Text(t) => (shown(t), Align::Left),
                })
                .collect()
        })
        .collect();
    let widths: Vec<usize> = (0..set.columns.len())
        .map(|i| {
            std::iter::once(&header)
                .chain(rows.iter())
                .filter_map(|r| r.get(i))
                .flat_map(|(lines, _)| lines.iter().map(|l| width(l)))
                .max()
                .unwrap_or(0)
        })
        .collect();
    emit(&header, &widths, out);
    let rule: Vec<String> = widths.iter().map(|w| "-".repeat(*w)).collect();
    out.push_str(&rule.join("  "));
    out.push('\n');
    for r in &rows {
        emit(r, &widths, out);
    }
}

/// The echoed chunks and result sets, without the error line.
fn results(out: &SqlRunOutput) -> String {
    let mut s = String::new();
    for item in &out.items {
        match item {
            Item::Echo(t) => {
                s.push_str(t);
                s.push('\n');
            }
            Item::Set(set) => format_set(set, &mut s),
        }
    }
    s
}

fn error_line(e: &RunError) -> String {
    if e.statement == 0 {
        // Before the script's first statement: the seed.
        return format!("{}\n", e.message);
    }
    format!("Error in statement {}: {}\n", e.statement, e.message)
}

/// The whole of what Run shows, in the `sqlite3 -header -column -nullvalue
/// NULL` layout:
/// - a column is as wide as its widest value or header; numbers are
///   right-aligned, text and `NULL` left-aligned, headers centred;
/// - columns are two spaces apart, and lines have no trailing spaces;
/// - the header is underlined with dashes; a statement with no rows prints
///   nothing, and result sets follow each other with no blank line between
///   (as the 3.54 CLI prints them);
/// - with `echo`, each input chunk is printed before its results;
/// - an error prints `Error in statement N: <message>` and stops.
pub fn format_column_mode(out: &SqlRunOutput) -> String {
    let mut s = results(out);
    if let Some(e) = &out.error {
        s.push_str(&error_line(e));
    }
    s
}

/// Cuts `s` to at most `OUTPUT_CAP` bytes on a character boundary.
fn capped(mut s: String) -> (String, bool) {
    if s.len() <= OUTPUT_CAP {
        return (s, false);
    }
    let mut end = OUTPUT_CAP;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s.truncate(end);
    (s, true)
}

/// Run's output for the page: the results on stdout and the error line on
/// stderr (where the CLI puts its errors), exit code 1 after an error, and
/// `timed_out` when the deadline stopped it.
pub fn to_process_output(out: &SqlRunOutput) -> ProcessOutput {
    let (stdout, cut) = capped(results(out));
    let stderr = out.error.as_ref().map(error_line).unwrap_or_default();
    let timed_out = out.error.as_ref().is_some_and(|e| e.timed_out);
    ProcessOutput {
        stdout,
        stderr,
        exit_code: match &out.error {
            None => Some(0),
            Some(_) if timed_out => None,
            Some(_) => Some(1),
        },
        timed_out,
        truncated: cut,
        output_lost: false,
    }
}

/// A Run that couldn't start for a reason the learner can fix (a missing
/// file), shown on stderr.
pub fn learner_error(why: String) -> ProcessOutput {
    ProcessOutput {
        stdout: String::new(),
        stderr: format!("{why}\n"),
        exit_code: Some(1),
        timed_out: false,
        truncated: false,
        output_lost: false,
    }
}

/// A seed that ran into Run's deadline (a timed-out Run, not a broken lesson).
#[cfg(any(feature = "local", feature = "sandbox"))]
pub(crate) fn seed_too_long(secs: u64) -> String {
    format!("the lesson's data took longer than {secs} s to load")
}

/// A seed that failed: the lesson is broken.
#[cfg(any(feature = "local", feature = "sandbox"))]
pub(crate) fn seed_failed(msg: &str) -> String {
    format!("the lesson's seed failed to load: {msg}")
}

/// A statement that ran into Run's deadline.
#[cfg(any(feature = "local", feature = "sandbox"))]
pub(crate) fn too_long(statement: usize, secs: u64) -> RunError {
    RunError {
        statement,
        message: format!("it took longer than {secs} s — does a recursive query never stop?"),
        timed_out: true,
    }
}

/// A CLI dot-command (`word` is its first word, `.tables`).
#[cfg(any(feature = "local", feature = "sandbox"))]
pub(crate) fn dot_command(word: &str) -> String {
    format!("{word} is a sqlite3 command, not SQL — Run takes SQL only")
}

/// SQLite's own text for a real, as `sqlite3_column_text` gives the CLI.
/// The local app's SQLite (rusqlite's bundled one) makes it in both roles:
/// on the server the SQL runs in the sandbox, which sends the double back
/// exactly, so Run shows a real the same way wherever its SQL ran.
#[cfg(any(feature = "local", feature = "sandbox"))]
pub(crate) fn real_text(r: f64) -> Result<String, String> {
    thread_local! {
        static CONN: rusqlite::Result<rusqlite::Connection> =
            rusqlite::Connection::open_in_memory();
    }
    CONN.with(|conn| {
        let conn = conn
            .as_ref()
            .map_err(|e| format!("couldn't open the SQL engine: {e}"))?;
        conn.prepare_cached("SELECT CAST(?1 AS TEXT)")
            .and_then(|mut s| s.query_row([r], |row| row.get(0)))
            .map_err(|e| super::sql::first_line(&e.to_string()).to_string())
    })
}

/// [`super::exec::NativeExec`]'s `sql_run`: the seed into a fresh, hardened
/// in-memory database (`sql::harden`), then each chunk's statements in turn,
/// stopping at the first error, after `sql::ROW_CAP` rows from one
/// statement, or after `timeout_secs`.
#[cfg(feature = "local")]
pub(crate) fn native_run(
    seed_sql: &str,
    script: &str,
    echo: bool,
    timeout_secs: u64,
) -> Result<SqlRunOutput, String> {
    use super::sql::{harden, sqlite_message, Deadline, ROW_CAP, TOO_MANY_ROWS};
    use rusqlite::types::ValueRef;
    use rusqlite::{Batch, Connection};

    let conn =
        Connection::open_in_memory().map_err(|e| format!("couldn't open the SQL engine: {e}"))?;
    harden(&conn);
    let deadline = Deadline::start(&conn, std::time::Duration::from_secs(timeout_secs));
    if let Err(e) = conn.execute_batch(seed_sql) {
        // The deadline covers the seed too, and running into it is a
        // timed-out Run like any other, not a broken lesson.
        if deadline.fired() {
            return Ok(SqlRunOutput {
                items: Vec::new(),
                error: Some(RunError {
                    statement: 0,
                    message: seed_too_long(timeout_secs),
                    timed_out: true,
                }),
            });
        }
        return Err(seed_failed(&sqlite_message(&e)));
    }
    let late = |n: usize| too_long(n, timeout_secs);
    let mut out = SqlRunOutput::default();
    let mut n = 0;
    for chunk in chunks(script) {
        if echo {
            out.items.push(Item::Echo(chunk.text.clone()));
        }
        match chunk.kind {
            ChunkKind::Blank => continue,
            ChunkKind::Dot => {
                let word = chunk.text.split_whitespace().next().unwrap_or(".");
                out.error = Some(RunError {
                    statement: n + 1,
                    message: dot_command(word),
                    timed_out: false,
                });
                return Ok(out);
            }
            ChunkKind::Sql => {}
        }
        let mut batch = Batch::new(&conn, &chunk.text);
        loop {
            let mut stmt = match batch.next() {
                Ok(Some(s)) => s,
                Ok(None) => break,
                Err(e) => {
                    out.error = Some(if deadline.fired() {
                        late(n + 1)
                    } else {
                        RunError {
                            statement: n + 1,
                            message: sqlite_message(&e),
                            timed_out: false,
                        }
                    });
                    return Ok(out);
                }
            };
            n += 1;
            let columns: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
            let count = columns.len();
            let mut set = ResultSet {
                columns,
                rows: Vec::new(),
            };
            let step = (|| -> Result<(), RunError> {
                let fail = |e: rusqlite::Error| RunError {
                    statement: n,
                    message: sqlite_message(&e),
                    timed_out: false,
                };
                let mut rows = stmt.query([]).map_err(fail)?;
                while let Some(row) = rows.next().map_err(fail)? {
                    if set.rows.len() == ROW_CAP {
                        return Err(RunError {
                            statement: n,
                            message: TOO_MANY_ROWS.to_string(),
                            timed_out: false,
                        });
                    }
                    let mut r = Vec::with_capacity(count);
                    for i in 0..count {
                        r.push(match row.get_ref(i).map_err(fail)? {
                            ValueRef::Null => Cell::Null,
                            ValueRef::Integer(v) => Cell::Number(v.to_string()),
                            ValueRef::Real(v) => {
                                Cell::Number(real_text(v).map_err(|message| RunError {
                                    statement: n,
                                    message,
                                    timed_out: false,
                                })?)
                            }
                            ValueRef::Text(t) | ValueRef::Blob(t) => {
                                Cell::Text(String::from_utf8_lossy(t).into_owned())
                            }
                        });
                    }
                    set.rows.push(r);
                }
                Ok(())
            })();
            // Like the CLI's column mode, a statement that fails part-way
            // prints none of its rows.
            if let Err(e) = step {
                out.error = Some(if deadline.fired() { late(n) } else { e });
                return Ok(out);
            }
            out.items.push(Item::Set(set));
        }
    }
    drop(deadline);
    Ok(out)
}
