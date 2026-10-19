//! SQL in the sandbox (Plan 2c Task 5): `sql_rows` checks and the SQL Run
//! button on the server, run by SQLite inside our CPython WASI runtime.
//!
//! Each run is `python -I /runner/sqlrun.py rows|run [--echo] --secs N`
//! with the runner (`sqlrun.py`, embedded here) mounted read-only at
//! `/runner` and the run's seed and query at `/job`. Nothing else is
//! mounted: not `/work`, not `/module`. The runner hardens its connection
//! as the local app does (`check::sql::harden`), stops at its own deadline
//! and row cap, and prints one JSON line (its docstring has the format).
//!
//! The decoding here is where the two engines are made to agree:
//! - a `sql_rows` cell is rendered as `render_sqlite` renders rusqlite's
//!   value, from the exact value the runner sent (an integer's digits, a
//!   real's bit pattern, a text's bytes), so the rows the comparer sees are
//!   byte for byte what the local app would have produced;
//! - a Run's real is formatted by the local app's own SQLite
//!   (`sqlrun::real_text`), so Run shows it as the local app does;
//! - errors are worded by the same functions the native code uses.
//!
//! Fail closed: an output that is cut short, lost, or not exactly one
//! well-formed reply is a failure with a learner-readable reason, never rows.

use std::time::Duration;

use serde_json::{Map, Value};

use super::{Job, Mount, Sandbox, JOB, OUTPUT_CAP, RUNNER};
use crate::check::command::ProcessOutput;
use crate::check::exec::{SqlFailure, SqlResult};
use crate::check::sql::{
    first_line, render_real, render_text, wrong_parameters, BLOB, MULTIPLE_STATEMENTS, NULL,
    SQL_DEADLINE, TOO_MANY_ROWS,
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

/// Why a run gave no reply to read.
enum Stopped {
    /// The sandbox's own deadline stopped it.
    TimedOut,
    /// Its output was cut short, lost or unreadable: the reason, for the
    /// learner.
    Lost(String),
}

fn lost(detail: &str) -> Stopped {
    Stopped::Lost(format!("the server couldn't run the SQL: {detail}"))
}

fn unreadable() -> Stopped {
    lost("its SQL runner sent back something unreadable")
}

/// A value exactly as the runner sent it.
enum Wire {
    Null,
    Int(i64),
    Real(f64),
    Text(Vec<u8>),
    Blob,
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
    /// When it stopped early.
    failure: Option<Failure>,
}

struct Failure {
    seed: bool,
    kind: String,
    msg: String,
    statement: usize,
}

/// The one JSON line a finished run printed, in full.
fn reply(out: &ProcessOutput) -> Result<Reply, Stopped> {
    if out.timed_out {
        return Err(Stopped::TimedOut);
    }
    if out.truncated {
        return Err(lost(&format!(
            "its result was too large to send back (more than {} MiB)",
            OUTPUT_CAP / (1024 * 1024)
        )));
    }
    if out.output_lost || out.exit_code != Some(0) {
        let last = out.stderr.lines().rev().find(|l| !l.trim().is_empty());
        return Err(lost(last.unwrap_or("it ended without a result")));
    }
    let line = out
        .stdout
        .strip_suffix('\n')
        .filter(|l| !l.contains('\n'))
        .ok_or_else(unreadable)?;
    let v: Value = serde_json::from_str(line).map_err(|_| unreadable())?;
    parse_reply(&v).ok_or_else(unreadable)
}

fn parse_reply(v: &Value) -> Option<Reply> {
    let o = v.as_object()?;
    let parts = o
        .get("sets")?
        .as_array()?
        .iter()
        .map(parse_part)
        .collect::<Option<Vec<_>>>()?;
    let failure = match o.get("ok")?.as_bool()? {
        true if o.len() == 2 => None,
        false if o.len() == 6 => Some(Failure {
            seed: match o.get("stage")?.as_str()? {
                "seed" => true,
                "query" => false,
                _ => return None,
            },
            kind: o.get("kind")?.as_str()?.to_string(),
            msg: o.get("msg")?.as_str()?.to_string(),
            statement: usize::try_from(o.get("statement")?.as_u64()?).ok()?,
        }),
        _ => return None,
    };
    Some(Reply { parts, failure })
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
        "b" => val.as_bool()?.then_some(Wire::Blob),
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
pub(super) fn rows(sb: &Sandbox, seed: &str, query: &str) -> Result<SqlResult, SqlFailure> {
    let job = job(Mode::Rows, seed, query, SQL_DEADLINE.as_secs());
    let out = sb
        .run_blocking(job)
        .map_err(|e| SqlFailure::Unavailable(e.to_string()))?;
    let r = match reply(&out) {
        Ok(r) => r,
        Err(Stopped::TimedOut) => return Err(SqlFailure::TooLong),
        Err(Stopped::Lost(m)) => return Err(SqlFailure::Unavailable(m)),
    };
    let bad_reply = || match unreadable() {
        Stopped::Lost(m) => SqlFailure::Unavailable(m),
        Stopped::TimedOut => SqlFailure::TooLong,
    };
    if let Some(f) = r.failure {
        return Err(match f.kind.as_str() {
            "too_long" => SqlFailure::TooLong,
            "too_many_rows" => SqlFailure::TooManyRows,
            _ if f.seed => SqlFailure::Seed(first_line(&f.msg).to_string()),
            kind => SqlFailure::Query(message(kind, &f.msg).ok_or_else(bad_reply)?),
        });
    }
    let mut parts = r.parts.into_iter();
    let (Some(Part::Set { columns, rows }), None) = (parts.next(), parts.next()) else {
        return Err(bad_reply());
    };
    let render = |w: Wire| match w {
        Wire::Null => NULL.to_string(),
        Wire::Int(i) => i.to_string(),
        Wire::Real(r) => render_real(r),
        Wire::Text(t) => render_text(&t),
        Wire::Blob => BLOB.to_string(),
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
/// most `timeout_secs` capped by the sandbox's `max_run_secs`.
pub(super) fn run(
    sb: &Sandbox,
    seed: &str,
    script: &str,
    echo: bool,
    timeout_secs: u64,
) -> Result<SqlRunOutput, String> {
    let secs = timeout_secs.min(sb.config().max_run_secs);
    let out = sb
        .run_blocking(job(Mode::Run { echo }, seed, script, secs))
        .map_err(|e| e.to_string())?;
    let stopped = |s: Stopped| match s {
        Stopped::TimedOut => Ok(SqlRunOutput {
            items: Vec::new(),
            error: Some(too_long(0, secs)),
        }),
        Stopped::Lost(m) => Err(m),
    };
    let r = match reply(&out) {
        Ok(r) => r,
        Err(s) => return stopped(s),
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
                            Wire::Blob => return stopped(unreadable()),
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
    let error = match r.failure {
        None => None,
        Some(f) if f.seed => {
            if f.kind == "too_long" {
                return Ok(SqlRunOutput {
                    items: Vec::new(),
                    error: Some(RunError {
                        statement: 0,
                        message: seed_too_long(secs),
                        timed_out: true,
                    }),
                });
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
                    _ => match message(kind, &f.msg) {
                        Some(m) => m,
                        None => return stopped(unreadable()),
                    },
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

    #[test]
    fn only_a_whole_reply_is_read() {
        let out = |stdout: &str| ProcessOutput {
            stdout: stdout.to_string(),
            stderr: String::new(),
            exit_code: Some(0),
            timed_out: false,
            truncated: false,
            output_lost: false,
        };
        let good = r#"{"ok":true,"sets":[{"columns":["a"],"rows":[[{"i":"1"}]]}]}"#;
        assert!(reply(&out(&format!("{good}\n"))).is_ok());
        let bad = [
            String::new(),
            good.to_string(),
            format!("{good}\n{good}\n"),
            r#"{"ok":true,"sets":[{"columns":["a"],"rows":[[{"i":"x"}]]}]}"#.to_string() + "\n",
            r#"{"ok":true,"sets":[{"columns":["a"],"rows":[[]]}]}"#.to_string() + "\n",
            r#"{"ok":true,"sets":[{"columns":["a"],"rows":[[{"b":false}]]}]}"#.to_string() + "\n",
            r#"{"ok":true,"sets":[],"extra":1}"#.to_string() + "\n",
            r#"{"ok":false,"sets":[]}"#.to_string() + "\n",
        ];
        for text in bad {
            assert!(
                matches!(reply(&out(&text)), Err(Stopped::Lost(_))),
                "{text:?}"
            );
        }
        let mut cut = out(&format!("{good}\n"));
        cut.truncated = true;
        assert!(matches!(reply(&cut), Err(Stopped::Lost(m)) if m.contains("too large")));
        let mut died = out("");
        died.exit_code = Some(1);
        died.stderr = "Traceback …\nMemoryError\n".into();
        assert!(matches!(reply(&died), Err(Stopped::Lost(m)) if m.ends_with("MemoryError")));
    }
}
