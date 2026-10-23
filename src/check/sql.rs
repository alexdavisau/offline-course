use super::exec::{SqlFailure, SqlResult, SqlValue};
use super::files::{held_text, safe_join};
use super::{CheckContext, CheckOutcome, ColumnOrder};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
#[cfg(feature = "local")]
use {
    rusqlite::types::ValueRef,
    rusqlite::Connection,
    std::sync::atomic::{AtomicBool, Ordering},
    std::sync::{mpsc, Arc},
    std::thread::JoinHandle,
};

/// How long a `sql_rows` query (with its seed) may run.
pub const SQL_DEADLINE: Duration = Duration::from_secs(5);
/// The most rows a query may return.
pub const ROW_CAP: usize = 10_000;
/// `SQLITE_LIMIT_LENGTH`: the longest string or blob a value may be.
pub const LENGTH_LIMIT: i32 = 1 << 20;
/// `SQLITE_LIMIT_SQL_LENGTH`: the longest SQL text one prepare may take.
pub const SQL_LENGTH_LIMIT: i32 = 256 * 1024;
/// What a query stopped by the deadline reports.
pub const TOO_LONG: &str = "your query took too long — does a recursive query never stop?";
/// What a query over [`ROW_CAP`] reports.
pub const TOO_MANY_ROWS: &str =
    "your query returned more than 10,000 rows — is a join missing its ON?";

/// Text that is plainly a decimal number (`^-?\d+\.\d+$`, such as `printf('%.1f', ...)`
/// output) compares as that number, so `'20.0'` equals `20`. Text without a decimal point
/// stays text, so postcodes like `'0800'` keep their leading zero.
fn decimal_text(s: &str) -> Option<String> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    let (whole, frac) = digits.split_once('.')?;
    let all_digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    if all_digits(whole) && all_digits(frac) {
        s.parse::<f64>().ok().map(|f| f.to_string())
    } else {
        None
    }
}

/// A real, as `sql_rows` compares it: Rust's own formatting of the double,
/// so it depends on the value alone, never on the SQLite that made it.
pub(crate) fn render_real(r: f64) -> String {
    r.to_string()
}

/// Text, as `sql_rows` compares it: its bytes as lossy UTF-8, and the
/// decimal-text rule.
pub(crate) fn render_text(t: &[u8]) -> String {
    let s = String::from_utf8_lossy(t);
    decimal_text(&s).unwrap_or_else(|| s.into_owned())
}

/// What a failing `sql_rows` check adds when the learner's result holds the
/// text `'NULL'` and the answer holds a real NULL.
pub const TEXT_NULL_NUDGE: &str = "that's the text 'NULL', not a missing value: leave a missing value as NULL (no COALESCE or IFNULL to 'NULL')";

/// What a check whose `expected` holds a value [`expected_value`] refuses
/// says (`validate` names the cell).
pub const BAD_EXPECTED: &str =
    "this lesson's check has an expected value sql_rows can't compare; the author needs to fix `expected`";

#[cfg(feature = "local")]
fn value_of_sqlite(v: ValueRef) -> SqlValue {
    match v {
        ValueRef::Null => SqlValue::Null,
        ValueRef::Integer(i) => SqlValue::Scalar(i.to_string()),
        ValueRef::Real(r) => SqlValue::Scalar(render_real(r)),
        ValueRef::Text(t) => SqlValue::Scalar(render_text(t)),
        ValueRef::Blob(b) => SqlValue::Blob(b.to_vec()),
    }
}

/// The words for a TOML value's kind, with its article.
fn toml_kind(v: &toml::Value) -> &'static str {
    match v {
        toml::Value::String(_) => "a string",
        toml::Value::Integer(_) => "an integer",
        toml::Value::Float(_) => "a float",
        toml::Value::Boolean(_) => "a boolean",
        toml::Value::Datetime(_) => "a datetime",
        toml::Value::Array(_) => "an array",
        toml::Value::Table(_) => "a table",
    }
}

/// An author's string, cut to 16 characters for a message.
fn short(s: &str) -> String {
    match s.char_indices().nth(16) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

/// Hex digits (an even number of them, either case) as bytes.
fn hex_bytes(s: &str) -> Option<Vec<u8>> {
    let b = s.as_bytes();
    if !b.len().is_multiple_of(2) {
        return None;
    }
    b.chunks(2)
        .map(|p| {
            let d = |c: u8| (c as char).to_digit(16);
            Some((d(p[0])? * 16 + d(p[1])?) as u8)
        })
        .collect()
}

/// One cell of a `sql_rows` check's `expected`, as it is compared (R4):
/// `"NULL"` is a NULL, any other string is text (with the decimal-text
/// rule), a number is its rendered value, and the inline tables
/// `{text = "…"}`, `{null = true}` and `{blob = "hex"}` say exactly which.
/// The error says why the value can't be compared.
pub fn expected_value(v: &toml::Value) -> Result<SqlValue, String> {
    const FORMS: &str =
        "write a number, a string, \"NULL\", {text = \"…\"}, {null = true} or {blob = \"hex\"}";
    let other = || Err(format!("{} isn't a SQL value: {FORMS}", toml_kind(v)));
    match v {
        toml::Value::String(s) if s == "NULL" => Ok(SqlValue::Null),
        toml::Value::String(s) => Ok(SqlValue::Scalar(render_text(s.as_bytes()))),
        toml::Value::Integer(i) => Ok(SqlValue::Scalar(i.to_string())),
        toml::Value::Float(f) => Ok(SqlValue::Scalar(render_real(*f))),
        toml::Value::Boolean(b) => Err(format!(
            "{b} is a TOML boolean, which isn't a SQL value: write 1 or 0, or the text as \"{b}\""
        )),
        toml::Value::Table(t) if t.len() == 1 => match t.iter().next() {
            Some((k, toml::Value::String(s))) if k == "text" => {
                Ok(SqlValue::Scalar(render_text(s.as_bytes())))
            }
            Some((k, _)) if k == "text" => Err(
                "{text = …} takes a string, such as {text = \"NULL\"}: quote the value".to_string(),
            ),
            Some((k, toml::Value::Boolean(true))) if k == "null" => Ok(SqlValue::Null),
            Some((k, _)) if k == "null" => {
                Err("{null = …} takes only true: write {null = true}".to_string())
            }
            Some((k, toml::Value::String(h))) if k == "blob" => match hex_bytes(h) {
                Some(b) => Ok(SqlValue::Blob(b)),
                None => Err(format!(
                    "{{blob = \"{}\"}} isn't hex bytes: write an even number of hex digits, such as {{blob = \"00ff\"}}",
                    short(h)
                )),
            },
            Some((k, _)) if k == "blob" => Err(
                "{blob = …} takes a string of hex digits, such as {blob = \"00ff\"}".to_string(),
            ),
            _ => other(),
        },
        toml::Value::Table(t)
            if !t.is_empty() && t.keys().all(|k| ["text", "null", "blob"].contains(&k.as_str())) =>
        {
            Err(format!(
                "a value takes one of text, null or blob, not {}: {FORMS}",
                t.keys().map(String::as_str).collect::<Vec<_>>().join(" and ")
            ))
        }
        _ => other(),
    }
}

/// A cell in a failure message: NULL as `NULL`, the text `'NULL'` quoted
/// so the two can be told apart, a blob as `x'…'` (its first 16 bytes),
/// and anything else as it is compared.
pub fn show_value(v: &SqlValue) -> String {
    match v {
        SqlValue::Null => "NULL".to_string(),
        SqlValue::Scalar(s) if s == "NULL" => "'NULL'".to_string(),
        SqlValue::Scalar(s) => s.clone(),
        SqlValue::Blob(b) => {
            let hex: String = b.iter().take(16).map(|x| format!("{x:02x}")).collect();
            let more = if b.len() > 16 { "…" } else { "" };
            format!("x'{hex}{more}'")
        }
    }
}

fn show(row: &[SqlValue]) -> String {
    let cells: Vec<String> = row.iter().map(show_value).collect();
    format!("({})", cells.join(", "))
}

/// Resolve `seed` relative to the lesson dir, requiring the result to stay inside the
/// module dir and outside `solutions/` ([`super::module_path`]).
fn resolve_seed(seed: &str, ctx: &CheckContext) -> Result<PathBuf, String> {
    super::module_path(ctx.module_dir, ctx.lesson_dir, seed).map_err(|e| {
        if e.starts_with(seed) {
            format!("seed {e}")
        } else {
            e
        }
    })
}

#[cfg(any(feature = "local", feature = "sandbox"))]
pub(crate) fn first_line(s: &str) -> &str {
    s.lines().next().unwrap_or(s)
}

/// rusqlite's words (`Error::InvalidParameterCount`) for a statement that
/// needs `needed` parameters, which a check never gives.
#[cfg(feature = "sandbox")]
pub(crate) fn wrong_parameters(needed: &str) -> String {
    format!("Wrong number of parameters passed to query. Got 0, needed {needed}")
}

/// rusqlite's words (`Error::MultipleStatement`) for more than one statement.
#[cfg(feature = "sandbox")]
pub(crate) const MULTIPLE_STATEMENTS: &str = "Multiple statements provided";

/// SQLite's own message, one line, without rusqlite's " in <sql> at offset N" tail (which
/// echoes the learner's whole query).
#[cfg(feature = "local")]
pub(crate) fn sqlite_message(e: &rusqlite::Error) -> String {
    let msg = match e {
        rusqlite::Error::SqlInputError { msg, .. } => msg.clone(),
        other => other.to_string(),
    };
    first_line(&msg).to_string()
}

/// A query's failure as the learner sees it, plus a nudge for the classic
/// aggregate-in-WHERE slip. SQLite says "misuse of aggregate" for a nested
/// aggregate (`SUM(COUNT(*))`) too, so the nudge is only added when the
/// query, comments aside, has a WHERE.
fn with_nudge(msg: &str, sql: &str) -> String {
    if msg.starts_with("misuse of aggregate") && has_where(sql) {
        format!("{msg} — aggregates go in HAVING, not WHERE")
    } else {
        msg.to_string()
    }
}

fn fail(msg: String) -> CheckOutcome {
    CheckOutcome::from_failures(vec![msg])
}

/// The query with its `--` and `/* */` comments replaced by spaces.
fn strip_comments(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let mut it = sql.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '-' if it.peek() == Some(&'-') => {
                for n in it.by_ref() {
                    if n == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            '/' if it.peek() == Some(&'*') => {
                it.next();
                let mut prev = ' ';
                for n in it.by_ref() {
                    if prev == '*' && n == '/' {
                        break;
                    }
                    prev = n;
                }
                out.push(' ');
            }
            c => out.push(c),
        }
    }
    out
}

fn has_where(sql: &str) -> bool {
    strip_comments(sql)
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|w| w.eq_ignore_ascii_case("where"))
}

/// True when the text holds nothing but whitespace, `;` and SQL comments.
fn is_blank_sql(sql: &str) -> bool {
    let mut it = sql.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            c if c.is_whitespace() || c == ';' => {}
            '-' if it.peek() == Some(&'-') => {
                for n in it.by_ref() {
                    if n == '\n' {
                        break;
                    }
                }
            }
            '/' if it.peek() == Some(&'*') => {
                it.next();
                let mut prev = ' ';
                for n in it.by_ref() {
                    if prev == '*' && n == '/' {
                        break;
                    }
                    prev = n;
                }
            }
            _ => return false,
        }
    }
    true
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

type Rows = Vec<Vec<SqlValue>>;

fn permute(rows: &[Vec<SqlValue>], perm: &[usize]) -> Rows {
    rows.iter()
        .map(|r| perm.iter().map(|&i| r[i].clone()).collect())
        .collect()
}

const NODE_BUDGET: usize = 20_000;

enum Perm {
    Found(Rows),
    NoMatch,
    OutOfBudget,
}

/// Find an arrangement of the learner's columns under which the rows match.
///
/// Expected columns are filled left to right, tracking each row's prefix as a
/// small integer class (hashed, updated one column at a time). A learner column
/// is only tried where the prefix classes still line up with the expected
/// rows'. Interchangeable columns (identical value vectors) are tried in index
/// order only, and the whole search has a node budget, so it can't hang.
fn find_permutation<'a>(
    actual: &'a [Vec<SqlValue>],
    want: &'a [Vec<SqlValue>],
    ordered: bool,
    budget: usize,
) -> Perm {
    let n = want.first().map_or(0, Vec::len);
    if n == 0 || actual.first().map_or(0, Vec::len) != n || want.iter().any(|r| r.len() != n) {
        return Perm::NoMatch;
    }
    let rows = want.len();
    let mut ids: HashMap<&SqlValue, u32> = HashMap::new();
    let mut intern = |v: &'a SqlValue| -> u32 {
        let next = ids.len() as u32;
        *ids.entry(v).or_insert(next)
    };
    let a_col: Vec<Vec<u32>> = (0..n)
        .map(|c| (0..rows).map(|r| intern(&actual[r][c])).collect())
        .collect();
    let w_col: Vec<Vec<u32>> = (0..n)
        .map(|c| (0..rows).map(|r| intern(&want[r][c])).collect())
        .collect();
    // Lowest index of each column's identical twin.
    let first_same = |cols: &[Vec<u32>]| -> Vec<usize> {
        (0..n)
            .map(|i| (0..=i).find(|&k| cols[k] == cols[i]).unwrap())
            .collect()
    };
    let a_twin = first_same(&a_col);
    let w_twin = first_same(&w_col);
    // Expected-side class ids per level (shared by actual rows at that level).
    let mut w_gid: Vec<Vec<u32>> = vec![vec![0; rows]];
    let mut maps: Vec<HashMap<(u32, u32), u32>> = Vec::new();
    for k in 0..n {
        let mut m: HashMap<(u32, u32), u32> = HashMap::new();
        let prev = &w_gid[k];
        let next: Vec<u32> = (0..rows)
            .map(|r| {
                let l = m.len() as u32;
                *m.entry((prev[r], w_col[k][r])).or_insert(l)
            })
            .collect();
        maps.push(m);
        w_gid.push(next);
    }
    let w_counts: Vec<Vec<u32>> = (1..=n)
        .map(|k| {
            let mut c = vec![0u32; maps[k - 1].len()];
            for &g in &w_gid[k] {
                c[g as usize] += 1;
            }
            c
        })
        .collect();

    struct St<'a> {
        n: usize,
        ordered: bool,
        a_col: &'a [Vec<u32>],
        a_twin: &'a [usize],
        w_twin: &'a [usize],
        maps: &'a [HashMap<(u32, u32), u32>],
        w_gid: &'a [Vec<u32>],
        w_counts: &'a [Vec<u32>],
        nodes: usize,
        budget: usize,
    }
    // Ok(Some(perm)) found, Ok(None) dead end, Err(()) out of budget.
    fn go(st: &mut St, perm: &mut Vec<usize>, used: &mut [bool], gid: &[u32]) -> Result<bool, ()> {
        let k = perm.len();
        if k == st.n {
            return Ok(true);
        }
        for i in 0..st.n {
            if used[i] {
                continue;
            }
            // Identical learner columns: only the lowest unused twin.
            if (st.a_twin[i]..i).any(|t| st.a_twin[t] == st.a_twin[i] && !used[t]) {
                continue;
            }
            // Identical expected columns take learner columns in index order.
            let wt = st.w_twin[k];
            if wt < k && perm[wt] > i {
                continue;
            }
            st.nodes += 1;
            if st.nodes > st.budget {
                return Err(());
            }
            let rows = gid.len();
            let mut next = Vec::with_capacity(rows);
            let mut counts = vec![0u32; st.w_counts[k].len()];
            let mut ok = true;
            for (r, &gr) in gid.iter().enumerate() {
                match st.maps[k].get(&(gr, st.a_col[i][r])) {
                    Some(&g) => {
                        counts[g as usize] += 1;
                        if st.ordered && st.w_gid[k + 1][r] != g {
                            ok = false;
                            break;
                        }
                        next.push(g);
                    }
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
            if !ok || (!st.ordered && counts != st.w_counts[k]) {
                continue;
            }
            used[i] = true;
            perm.push(i);
            if go(st, perm, used, &next)? {
                return Ok(true);
            }
            perm.pop();
            used[i] = false;
        }
        Ok(false)
    }
    let mut st = St {
        n,
        ordered,
        a_col: &a_col,
        a_twin: &a_twin,
        w_twin: &w_twin,
        maps: &maps,
        w_gid: &w_gid,
        w_counts: &w_counts,
        nodes: 0,
        budget,
    };
    let mut perm = Vec::new();
    match go(&mut st, &mut perm, &mut vec![false; n], &vec![0; rows]) {
        Ok(true) => Perm::Found(permute(actual, &perm)),
        Ok(false) => Perm::NoMatch,
        Err(()) => Perm::OutOfBudget,
    }
}

/// Why [`run_query`] stopped.
#[cfg(feature = "local")]
enum QueryError {
    Sqlite(rusqlite::Error),
    TooManyRows,
}

#[cfg(feature = "local")]
impl From<rusqlite::Error> for QueryError {
    fn from(e: rusqlite::Error) -> Self {
        QueryError::Sqlite(e)
    }
}

#[cfg(feature = "local")]
fn run_query(conn: &Connection, sql: &str) -> Result<SqlResult, QueryError> {
    let mut stmt = conn.prepare(sql)?;
    let cols = stmt.column_count();
    let names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        if out.len() == ROW_CAP {
            return Err(QueryError::TooManyRows);
        }
        let mut r = Vec::with_capacity(cols);
        for i in 0..cols {
            r.push(value_of_sqlite(row.get_ref(i)?));
        }
        out.push(r);
    }
    Ok(SqlResult {
        columns: names,
        rows: out,
    })
}

/// The hardening every native SQL connection gets (Plan 2c, Q2). With no
/// room for an attached database, `ATTACH` (and `VACUUM INTO`, which
/// attaches its target) fails, so SQL only ever touches its in-memory
/// database. Values are capped at 1 MiB and one prepare's SQL at 256 KiB.
#[cfg(feature = "local")]
pub(crate) fn harden(conn: &Connection) {
    use rusqlite::limits::Limit;
    conn.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0);
    conn.set_limit(Limit::SQLITE_LIMIT_LENGTH, LENGTH_LIMIT);
    conn.set_limit(Limit::SQLITE_LIMIT_SQL_LENGTH, SQL_LENGTH_LIMIT);
}

/// Interrupts a connection's SQL once `after` has passed, until dropped.
/// Declare it after the connection, so it is dropped first.
#[cfg(feature = "local")]
pub(crate) struct Deadline {
    stop: Option<mpsc::Sender<()>>,
    fired: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

#[cfg(feature = "local")]
impl Deadline {
    pub(crate) fn start(conn: &Connection, after: Duration) -> Deadline {
        let handle = conn.get_interrupt_handle();
        let (tx, rx) = mpsc::channel::<()>();
        let fired = Arc::new(AtomicBool::new(false));
        let flag = fired.clone();
        let thread = std::thread::spawn(move || {
            if let Err(mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(after) {
                flag.store(true, Ordering::SeqCst);
                handle.interrupt();
            }
        });
        Deadline {
            stop: Some(tx),
            fired,
            thread: Some(thread),
        }
    }

    /// Whether the deadline passed and interrupted the connection.
    pub(crate) fn fired(&self) -> bool {
        self.fired.load(Ordering::SeqCst)
    }
}

#[cfg(feature = "local")]
impl Drop for Deadline {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// [`super::exec::NativeExec`]'s `sql`: the seed into a fresh, hardened
/// in-memory database, then the query, under [`SQL_DEADLINE`].
#[cfg(feature = "local")]
pub(crate) fn native_rows(seed_sql: &str, query_sql: &str) -> Result<SqlResult, SqlFailure> {
    let conn = Connection::open_in_memory().map_err(|e| SqlFailure::Engine(e.to_string()))?;
    harden(&conn);
    let deadline = Deadline::start(&conn, SQL_DEADLINE);
    if let Err(e) = conn.execute_batch(seed_sql) {
        if deadline.fired() {
            return Err(SqlFailure::TooLong);
        }
        return Err(SqlFailure::Seed(first_line(&e.to_string()).to_string()));
    }
    run_query(&conn, query_sql).map_err(|e| match e {
        _ if deadline.fired() => SqlFailure::TooLong,
        QueryError::TooManyRows => SqlFailure::TooManyRows,
        QueryError::Sqlite(e) => SqlFailure::Query(sqlite_message(&e)),
    })
}

/// The learner's file `query`: from the files the executor holds when it
/// holds them (the server's sandbox, whose `ctx.work_dir` is the lesson
/// folder), otherwise from `ctx.work_dir`. The error is the failure to show.
fn learner_text(ctx: &CheckContext, query: &str) -> Result<String, String> {
    if let Some(files) = ctx.exec.work_files() {
        return held_text(files, query)?.ok_or_else(|| format!("{query} doesn't exist yet"));
    }
    let query_path = safe_join(ctx.work_dir, query)?;
    match std::fs::read_to_string(&query_path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("{query} doesn't exist yet"))
        }
        Err(e) => Err(format!("{query} couldn't be read: {e}")),
    }
}

pub struct RowsSpec<'a> {
    pub seed: &'a str,
    pub query: &'a str,
    pub expected: &'a [Vec<toml::Value>],
    pub ordered: bool,
    pub column_order: ColumnOrder,
    pub where_hint: bool,
    pub columns: Option<&'a [String]>,
}

pub fn run_sql_rows(spec: RowsSpec, ctx: &CheckContext) -> CheckOutcome {
    run_sql_rows_budget(spec, ctx, NODE_BUDGET)
}

/// `run_sql_rows` with an explicit column-matching node budget (for tests).
#[doc(hidden)]
pub fn run_sql_rows_budget(spec: RowsSpec, ctx: &CheckContext, budget: usize) -> CheckOutcome {
    let RowsSpec {
        seed,
        query,
        expected,
        ordered,
        column_order,
        where_hint,
        columns,
    } = spec;
    let seed_path = match resolve_seed(seed, ctx) {
        Ok(p) => p,
        Err(m) => return fail(m),
    };
    let seed_sql = match std::fs::read_to_string(&seed_path) {
        Ok(s) => s,
        Err(e) => return fail(format!("seed {seed} couldn't be read: {e}")),
    };
    let query_sql = match learner_text(ctx, query) {
        Ok(s) => s,
        Err(m) => return fail(m),
    };
    if is_blank_sql(&query_sql) {
        return fail("write a query first".to_string());
    }
    let Ok(want) = expected
        .iter()
        .map(|r| r.iter().map(expected_value).collect())
        .collect::<Result<Rows, String>>()
    else {
        return fail(BAD_EXPECTED.to_string());
    };

    let SqlResult {
        columns: names,
        rows: mut actual,
    } = match ctx.exec.sql(ctx, &seed_sql, &query_sql) {
        Ok(r) => r,
        Err(SqlFailure::Unavailable(m)) => return fail(m),
        Err(SqlFailure::Engine(e)) => return fail(format!("couldn't open the SQL engine: {e}")),
        Err(SqlFailure::Seed(e)) => return fail(format!("seed {seed} failed to load: {e}")),
        Err(SqlFailure::Query(e)) => {
            return fail(format!("your query failed: {}", with_nudge(&e, &query_sql)))
        }
        Err(SqlFailure::TooLong) => return fail(TOO_LONG.to_string()),
        Err(SqlFailure::TooManyRows) => return fail(TOO_MANY_ROWS.to_string()),
    };

    // The text 'NULL' where the answer has a real NULL: say so once,
    // whatever else is wrong. Text 'NULL' the answer itself asks for
    // (`{text = "NULL"}`) doesn't count.
    let text_nulls = |rows: &Rows| {
        let t = SqlValue::Scalar("NULL".into());
        rows.iter().flatten().filter(|v| **v == t).count()
    };
    let text_null = text_nulls(&actual) > text_nulls(&want)
        && want.iter().flatten().any(|v| *v == SqlValue::Null);
    let mut out = 'cmp: {
        // A different number of columns can't be fixed row by row: say so once.
        let width = want.first().map(Vec::len).or(columns.map(<[String]>::len));
        if let Some(w) = width {
            if names.len() != w {
                let named = columns
                    .map(|c| format!(" ({})", c.join(", ")))
                    .unwrap_or_default();
                break 'cmp fail(format!(
                    "your query returns {} ({}); the answer has {}{named}. Check which columns you chose",
                    plural(names.len(), "column"),
                    names.join(", "),
                    plural(w, "column")
                ));
            }
        }

        // With `columns`, headers must match by name; Any lets us reorder by name.
        let mut by_name = false;
        if let Some(cols) = columns {
            if cols.len() != names.len() {
                break 'cmp fail(format!(
                    "this lesson's check lists {} for {}; the author needs to fix `columns`",
                    plural(cols.len(), "column name"),
                    plural(names.len(), "result column")
                ));
            }
            let lower = |s: &String| s.to_lowercase();
            let mut order = Vec::new();
            let mut used = vec![false; names.len()];
            let found = cols.iter().all(|c| {
                let pos = if column_order == ColumnOrder::Any {
                    (0..names.len()).find(|&i| !used[i] && lower(&names[i]) == lower(c))
                } else {
                    let i = order.len();
                    names.get(i).filter(|n| lower(n) == lower(c)).map(|_| i)
                };
                pos.is_some_and(|i| {
                    used[i] = true;
                    order.push(i);
                    true
                })
            });
            if !found {
                break 'cmp fail(format!(
                    "your columns are named ({}); the question asks for ({}). Check your aliases (AS ...)",
                    names.join(", "),
                    cols.join(", ")
                ));
            }
            actual = permute(&actual, &order);
            by_name = true;
        }

        if actual.len() != want.len() {
            let mut m = format!(
                "query returned {} rows, expected {}",
                actual.len(),
                want.len()
            );
            if where_hint && actual.len() > want.len() {
                m.push_str(" — did you forget the WHERE clause?");
            }
            break 'cmp fail(m);
        }

        if column_order == ColumnOrder::Any && !by_name {
            match find_permutation(&actual, &want, ordered, budget) {
                Perm::Found(p) => actual = p,
                Perm::NoMatch => {}
                Perm::OutOfBudget => {
                    break 'cmp fail(
                        "couldn't match your columns automatically — list them in the order the question gives"
                            .to_string(),
                    )
                }
            }
        }

        let mut failures = Vec::new();
        if ordered {
            for (i, (a, e)) in actual.iter().zip(&want).enumerate() {
                if a != e {
                    failures.push(format!(
                        "row {} is {}, which isn't the row that belongs there — check the ORDER BY and the values",
                        i + 1,
                        show(a)
                    ));
                    break;
                }
            }
        } else {
            let mut counts: HashMap<&Vec<SqlValue>, i64> = HashMap::new();
            for e in &want {
                *counts.entry(e).or_insert(0) += 1;
            }
            let mut unexpected = Vec::new();
            for a in &actual {
                match counts.get_mut(a) {
                    Some(n) if *n > 0 => *n -= 1,
                    _ => unexpected.push(a),
                }
            }
            // Never show an expected row: that would hand over the answer.
            // The learner's own surplus rows are fair game; the missing ones
            // are only counted.
            let missing: i64 = counts.values().sum();
            for a in unexpected {
                failures.push(format!("unexpected row {}", show(a)));
            }
            match missing {
                0 => {}
                1 => failures.push("1 expected row is missing".to_string()),
                n => failures.push(format!("{n} expected rows are missing")),
            }
        }
        if !failures.is_empty()
            && column_order == ColumnOrder::Exact
            && !by_name
            && matches!(
                find_permutation(&actual, &want, ordered, budget),
                Perm::Found(_)
            )
        {
            failures = vec![
                "right values, columns in the wrong order — check the order in your SELECT"
                    .to_string(),
            ];
        }
        CheckOutcome::from_failures(failures)
    };
    if text_null && !out.passed {
        out.failures.push(TEXT_NULL_NUDGE.to_string());
    }
    out
}
