//! SQL in the sandbox (Plan 2c Task 5): `sql_rows` checks and the SQL Run
//! button on the server, run by SQLite inside our CPython WASI runtime.
//!
//! Each run is `python -I /runner/sqlrun.py rows|run [--echo] --secs N`
//! with the runner (`sqlrun.py`, embedded here) mounted read-only at
//! `/runner` and the run's seed and query at `/job`. Nothing else is
//! mounted: not `/work`, not `/module`. The runner hardens its connection
//! as the local app does (`check::sql::harden`), stops at its own deadline
//! and row cap, and prints one JSON line per item, flushed as it goes, then
//! an end line (its docstring has the format). So when the sandbox's own
//! deadline (the backstop) stops it first, the lines it printed are kept.
//!
//! The decoding here is where the two engines are made to agree:
//! - a `sql_rows` cell becomes the [`SqlValue`] that `value_of_sqlite`
//!   makes of rusqlite's value, from the exact value the runner sent (an
//!   integer's digits, a real's bit pattern, a text's or a blob's bytes), so
//!   the rows the comparer sees are exactly what the local app would have
//!   produced;
//! - a Run's real is formatted by the local app's own SQLite
//!   (`sqlrun::real_text`), so Run shows it as the local app does;
//! - errors are worded by the same functions the native code uses.
//!
//! Fail closed: an output that is cut short, lost, or not a well-formed
//! reply in whole lines is a failure with a learner-readable reason, never
//! rows. Only a run the backstop stopped may lack its end line, and it then
//! reads as timed out (with what it printed, for Run).

use std::time::Duration;

use serde_json::{Map, Value};

use super::{Job, Mount, SandboxExec, JOB, OUTPUT_CAP, RUNNER};
use crate::check::command::ProcessOutput;
use crate::check::exec::{SqlFailure, SqlResult, SqlValue};
use crate::check::sql::{
    first_line, render_real, render_text, wrong_parameters, MULTIPLE_STATEMENTS, SQL_DEADLINE,
    TOO_MANY_ROWS,
};
use crate::check::sqlrun::{
    dot_command, real_text, seed_failed, seed_too_long, too_long, Cell, Item, ResultSet, RunError,
    SqlRunOutput,
};

/// The runner, mounted read-only at `/runner/sqlrun.py`.
const RUNNER_PY: &str = include_str!("sqlrun.py");

/// How much longer than the runner's own deadline the sandbox gives the run:
/// the interpreter's start-up and the reply. The runner's deadline is what
/// normally stops a query; the sandbox's is the backstop.
const START_GRACE: Duration = Duration::from_secs(2);

#[derive(Clone, Copy)]
enum Mode {
    Rows,
    Run { echo: bool },
}

fn job(mode: Mode, seed: &str, query: &str, secs: u64) -> Job {
    let mut argv: Vec<String> = ["python", "-I", "/runner/sqlrun.py"]
        .into_iter()
        .map(String::from)
        .collect();
    match mode {
        Mode::Rows => argv.push("rows".into()),
        Mode::Run { echo } => {
            argv.push("run".into());
            if echo {
                argv.push("--echo".into());
            }
        }
    }
    argv.extend(["--secs".to_string(), secs.to_string()]);
    let file = |name: &str, text: &str| (name.to_string(), text.as_bytes().to_vec());
    Job {
        argv,
        env: Vec::new(),
        mounts: vec![
            Mount {
                guest: RUNNER,
                files: vec![file("sqlrun.py", RUNNER_PY)],
                writable: false,
            },
            Mount {
                guest: JOB,
                files: vec![file("seed.sql", seed), file("query.sql", query)],
                writable: false,
            },
        ],
        deadline: Duration::from_secs(secs) + START_GRACE,
    }
}

/// Why a run gave no reply to read: its output was cut short, lost or
/// unreadable. The reason is for the learner.
struct Lost(String);

fn lost(detail: &str) -> Lost {
    Lost(format!("the server couldn't run the SQL: {detail}"))
}

fn unreadable() -> Lost {
    lost("its SQL runner sent back something unreadable")
}

/// A value exactly as the runner sent it.
enum Wire {
    Null,
    Int(i64),
    Real(f64),
    Text(Vec<u8>),
    /// Rows mode only: a blob's bytes (`{"x": base64}`).
    Blob(Vec<u8>),
}

/// One item of the reply: an echoed chunk or a statement's result.
enum Part {
    Echo(String),
    Set {
        columns: Vec<String>,
        rows: Vec<Vec<Wire>>,
    },
}

/// The runner's reply.
struct Reply {
    parts: Vec<Part>,
    /// The last statement it began (0: the seed).
    started: Option<usize>,
    /// It printed its end line; otherwise the sandbox's own deadline
    /// stopped it, and `parts` is what it printed before.
    finished: bool,
    /// When it stopped early.
    failure: Option<Failure>,
}

struct Failure {
    seed: bool,
    kind: String,
    msg: String,
    statement: usize,
}

/// What a run printed, every line in full: the items, then the end line.
/// Only a run the sandbox's deadline stopped may lack the end line (a
/// last, unfinished line is then dropped); anything else that isn't a
/// whole, well-formed reply is [`Lost`].
fn reply(out: &ProcessOutput) -> Result<Reply, Lost> {
    if out.truncated {
        return Err(lost(&format!(
            "its result was too large to send back (more than {} MiB)",
            OUTPUT_CAP / (1024 * 1024)
        )));
    }
    if out.output_lost || (!out.timed_out && out.exit_code != Some(0)) {
        let last = out.stderr.lines().rev().find(|l| !l.trim().is_empty());
        return Err(lost(last.unwrap_or("it ended without a result")));
    }
    let mut lines: Vec<&str> = out.stdout.split('\n').collect();
    // What follows the last newline: nothing, or an unfinished line.
    let rest = lines.pop().unwrap_or("");
    if !rest.is_empty() && !out.timed_out {
        return Err(unreadable());
    }
    let mut r = Reply {
        parts: Vec::new(),
        started: None,
        finished: false,
        failure: None,
    };
    for line in lines {
        if r.finished {
            return Err(unreadable());
        }
        let v: Value = serde_json::from_str(line).map_err(|_| unreadable())?;
        let o = v.as_object().ok_or_else(unreadable)?;
        if o.contains_key("ok") {
            r.failure = parse_end(o).ok_or_else(unreadable)?;
            r.finished = true;
        } else if let Some(n) = o.get("start") {
            let n = n.as_u64().and_then(|n| usize::try_from(n).ok());
            match n {
                Some(n) if o.len() == 1 && r.started.is_none_or(|s| n > s) => r.started = Some(n),
                _ => return Err(unreadable()),
            }
        } else {
            r.parts.push(parse_part(&v).ok_or_else(unreadable)?);
        }
    }
    if !r.finished && !out.timed_out {
        return Err(unreadable());
    }
    Ok(r)
}

/// The end line: `Some(None)` for a run that finished, `Some(Some(_))` for
/// one that stopped at a failure.
fn parse_end(o: &Map<String, Value>) -> Option<Option<Failure>> {
    match o.get("ok")?.as_bool()? {
        true if o.len() == 1 => Some(None),
        false if o.len() == 5 => Some(Some(Failure {
            seed: match o.get("stage")?.as_str()? {
                "seed" => true,
                "query" => false,
                _ => return None,
            },
            kind: o.get("kind")?.as_str()?.to_string(),
            msg: o.get("msg")?.as_str()?.to_string(),
            statement: usize::try_from(o.get("statement")?.as_u64()?).ok()?,
        })),
        _ => None,
    }
}

fn parse_part(v: &Value) -> Option<Part> {
    let o = v.as_object()?;
    if let Some(echo) = o.get("echo") {
        return (o.len() == 1).then(|| echo.as_str().map(|s| Part::Echo(s.to_string())))?;
    }
    if o.len() != 2 {
        return None;
    }
    let columns = o
        .get("columns")?
        .as_array()?
        .iter()
        .map(|c| c.as_str().map(String::from))
        .collect::<Option<Vec<_>>>()?;
    let rows = o
        .get("rows")?
        .as_array()?
        .iter()
        .map(|r| {
            let cells = r.as_array()?;
            (cells.len() == columns.len()).then_some(())?;
            cells.iter().map(parse_cell).collect::<Option<Vec<_>>>()
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Part::Set { columns, rows })
}

fn parse_cell(v: &Value) -> Option<Wire> {
    if v.is_null() {
        return Some(Wire::Null);
    }
    let o: &Map<String, Value> = v.as_object()?;
    let (key, val) = o.iter().next().filter(|_| o.len() == 1)?;
    match key.as_str() {
        "i" => val.as_str()?.parse().ok().map(Wire::Int),
        "r" => val
            .as_str()?
            .parse::<u64>()
            .ok()
            .map(|b| Wire::Real(f64::from_bits(b))),
        "t" => base64_decode(val.as_str()?).map(Wire::Text),
        "x" => base64_decode(val.as_str()?).map(Wire::Blob),
        _ => None,
    }
}

/// Standard base64 with padding, as Python's `base64.b64encode` writes it.
fn base64_decode(s: &str) -> Option<Vec<u8>> {
    fn sextet(c: u8) -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    }
    let b = s.as_bytes();
    if !b.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(b.len() / 4 * 3);
    for (i, q) in b.chunks(4).enumerate() {
        let last = i == b.len() / 4 - 1;
        let pad = q.iter().rev().take_while(|&&c| c == b'=').count();
        if pad > 2 || (pad > 0 && !last) {
            return None;
        }
        let mut n = 0u32;
        for &c in &q[..4 - pad] {
            n = (n << 6) | sextet(c)?;
        }
        n <<= 6 * pad as u32;
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..3 - pad]);
    }
    Some(out)
}

/// A failed statement's message, as the local app words it.
fn message(kind: &str, msg: &str) -> Option<String> {
    Some(match kind {
        "input" | "other" => first_line(msg).to_string(),
        "multiple" => MULTIPLE_STATEMENTS.to_string(),
        "params" => wrong_parameters(msg),
        _ => return None,
    })
}

/// [`super::SandboxExec`]'s `sql`: `native_rows` in the sandbox.
pub(super) fn rows(exec: &SandboxExec, seed: &str, query: &str) -> Result<SqlResult, SqlFailure> {
    let job = job(Mode::Rows, seed, query, SQL_DEADLINE.as_secs());
    let out = exec
        .run_job(job)
        .map_err(|e| SqlFailure::Unavailable(e.to_string()))?;
    let bad = |Lost(m)| SqlFailure::Unavailable(m);
    let r = reply(&out).map_err(bad)?;
    if !r.finished {
        return Err(SqlFailure::TooLong);
    }
    if let Some(f) = r.failure {
        return Err(match f.kind.as_str() {
            "too_long" => SqlFailure::TooLong,
            "too_many_rows" => SqlFailure::TooManyRows,
            _ if f.seed => SqlFailure::Seed(first_line(&f.msg).to_string()),
            kind => SqlFailure::Query(message(kind, &f.msg).ok_or_else(|| bad(unreadable()))?),
        });
    }
    let mut parts = r.parts.into_iter();
    let (Some(Part::Set { columns, rows }), None) = (parts.next(), parts.next()) else {
        return Err(bad(unreadable()));
    };
    let render = |w: Wire| match w {
        Wire::Null => SqlValue::Null,
        Wire::Int(i) => SqlValue::Scalar(i.to_string()),
        Wire::Real(r) => SqlValue::Scalar(render_real(r)),
        Wire::Text(t) => SqlValue::Scalar(render_text(&t)),
        Wire::Blob(b) => SqlValue::Blob(b),
    };
    Ok(SqlResult {
        columns,
        rows: rows
            .into_iter()
            .map(|r| r.into_iter().map(render).collect())
            .collect(),
    })
}

/// [`super::SandboxExec`]'s `sql_run`: `native_run` in the sandbox, for at
/// most `timeout_secs` capped by the sandbox's `max_run_secs`. When the
/// sandbox's own deadline stops the runner before its deadline does, what
/// it printed is kept and the statement it was running is named, as
/// natively.
pub(super) fn run(
    exec: &SandboxExec,
    seed: &str,
    script: &str,
    echo: bool,
    timeout_secs: u64,
) -> Result<SqlRunOutput, String> {
    let secs = timeout_secs.min(exec.sandbox().config().max_run_secs);
    let out = exec
        .run_job(job(Mode::Run { echo }, seed, script, secs))
        .map_err(|e| e.to_string())?;
    let r = reply(&out).map_err(|Lost(m)| m)?;
    let unreadable = || unreadable().0;
    let seed_late = || SqlRunOutput {
        items: Vec::new(),
        error: Some(RunError {
            statement: 0,
            message: seed_too_long(secs),
            timed_out: true,
        }),
    };
    let mut items = Vec::with_capacity(r.parts.len());
    for part in r.parts {
        items.push(match part {
            Part::Echo(text) => Item::Echo(text),
            Part::Set { columns, rows } => {
                let mut cells = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut r = Vec::with_capacity(row.len());
                    for w in row {
                        r.push(match w {
                            Wire::Null => Cell::Null,
                            Wire::Int(i) => Cell::Number(i.to_string()),
                            Wire::Real(v) => Cell::Number(real_text(v)?),
                            Wire::Text(t) => Cell::Text(String::from_utf8_lossy(&t).into_owned()),
                            // Run is sent a blob's bytes, as text.
                            Wire::Blob(_) => return Err(unreadable()),
                        });
                    }
                    cells.push(r);
                }
                Item::Set(ResultSet {
                    columns,
                    rows: cells,
                })
            }
        });
    }
    if !r.finished {
        // Stopped by the sandbox's deadline, in the seed or in a statement.
        return Ok(match r.started {
            None | Some(0) => seed_late(),
            Some(n) => SqlRunOutput {
                items,
                error: Some(too_long(n, secs)),
            },
        });
    }
    let error = match r.failure {
        None => None,
        Some(f) if f.seed => {
            if f.kind == "too_long" {
                return Ok(seed_late());
            }
            return Err(seed_failed(first_line(&f.msg)));
        }
        Some(f) => Some(match f.kind.as_str() {
            "too_long" => too_long(f.statement, secs),
            kind => RunError {
                statement: f.statement,
                message: match kind {
                    "too_many_rows" => TOO_MANY_ROWS.to_string(),
                    "dot" => dot_command(&f.msg),
                    _ => message(kind, &f.msg).ok_or_else(unreadable)?,
                },
                timed_out: false,
            },
        }),
    };
    Ok(SqlRunOutput { items, error })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trips_pythons_encoding() {
        // Python: base64.b64encode(b"") / b"f" / b"fo" / b"foo" / b"\xff\x00".
        let cases: [(&str, &[u8]); 5] = [
            ("", b""),
            ("Zg==", b"f"),
            ("Zm8=", b"fo"),
            ("Zm9v", b"foo"),
            ("/wA=", b"\xff\x00"),
        ];
        for (text, bytes) in cases {
            assert_eq!(base64_decode(text).as_deref(), Some(bytes), "{text}");
        }
        for bad in ["Zg=", "Z===", "Zg==Zm9v", "Zm9!", "Zm 9"] {
            assert_eq!(base64_decode(bad), None, "{bad}");
        }
    }

    fn out(stdout: &str) -> ProcessOutput {
        ProcessOutput {
            stdout: stdout.to_string(),
            stderr: String::new(),
            exit_code: Some(0),
            timed_out: false,
            truncated: false,
            output_lost: false,
        }
    }

    const START: &str = "{\"start\":0}\n{\"start\":1}\n";
    const SET: &str = r#"{"columns":["a"],"rows":[[{"i":"1"}]]}"#;

    #[test]
    fn only_a_whole_reply_is_read() {
        let good = format!("{START}{SET}\n{{\"ok\":true}}\n");
        let r = reply(&out(&good)).ok().unwrap();
        assert!(r.finished && r.failure.is_none() && r.parts.len() == 1);
        let bad = [
            String::new(),
            format!("{START}{SET}\n"),
            format!("{START}{SET}\n{{\"ok\":true}}"),
            format!("{good}{{\"ok\":true}}\n"),
            format!("{good}{SET}\n"),
            "{\"start\":1}\n{\"start\":1}\n{\"ok\":true}\n".to_string(),
            "{\"start\":-1}\n{\"ok\":true}\n".to_string(),
            "{\"start\":0,\"x\":1}\n{\"ok\":true}\n".to_string(),
            r#"{"columns":["a"],"rows":[[{"i":"x"}]]}"#.to_string() + "\n{\"ok\":true}\n",
            r#"{"columns":["a"],"rows":[[]]}"#.to_string() + "\n{\"ok\":true}\n",
            r#"{"columns":["a"],"rows":[[{"b":false}]]}"#.to_string() + "\n{\"ok\":true}\n",
            // The old blob marker (D5): a runner that sends no bytes is refused.
            r#"{"columns":["a"],"rows":[[{"b":true}]]}"#.to_string() + "\n{\"ok\":true}\n",
            r#"{"columns":["a"],"rows":[[{"x":"Zg="}]]}"#.to_string() + "\n{\"ok\":true}\n",
            r#"{"columns":["a"],"rows":[[{"x":true}]]}"#.to_string() + "\n{\"ok\":true}\n",
            "{\"ok\":true,\"extra\":1}\n".to_string(),
            "{\"ok\":false}\n".to_string(),
        ];
        for text in bad {
            assert!(reply(&out(&text)).is_err(), "{text:?}");
        }
        let mut cut = out(&good);
        cut.truncated = true;
        assert!(matches!(reply(&cut), Err(Lost(m)) if m.contains("too large")));
        let mut died = out("");
        died.exit_code = Some(1);
        died.stderr = "Traceback …\nMemoryError\n".into();
        assert!(matches!(reply(&died), Err(Lost(m)) if m.ends_with("MemoryError")));
    }

    #[test]
    fn a_stopped_run_keeps_its_whole_lines() {
        // Stopped by the sandbox in statement 2, half-way through a line.
        let mut stopped = out(&format!("{START}{SET}\n{{\"start\":2}}\n{{\"colu"));
        stopped.timed_out = true;
        stopped.exit_code = None;
        let r = reply(&stopped).ok().unwrap();
        assert!(!r.finished);
        assert_eq!(r.started, Some(2));
        assert_eq!(r.parts.len(), 1);
        // A whole line that isn't a reply line still fails closed.
        let mut bad = out("{\"start\":0}\nnot json\n");
        bad.timed_out = true;
        assert!(reply(&bad).is_err());
    }
}
