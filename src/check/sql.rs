use super::files::safe_join;
use super::{CheckContext, CheckOutcome, ColumnOrder};
use rusqlite::types::ValueRef;
use rusqlite::Connection;
use std::collections::HashMap;
use std::path::PathBuf;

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

fn render_sqlite(v: ValueRef) -> String {
    match v {
        ValueRef::Null => "NULL".to_string(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(r) => r.to_string(),
        ValueRef::Text(t) => {
            let s = String::from_utf8_lossy(t);
            decimal_text(&s).unwrap_or_else(|| s.into_owned())
        }
        ValueRef::Blob(_) => "<blob>".to_string(),
    }
}

fn render_toml(v: &toml::Value) -> String {
    match v {
        toml::Value::String(s) if s == "NULL" => "NULL".to_string(),
        toml::Value::String(s) => decimal_text(s).unwrap_or_else(|| s.clone()),
        toml::Value::Float(f) => f.to_string(),
        other => other.to_string(),
    }
}

fn show(row: &[String]) -> String {
    format!("({})", row.join(", "))
}

/// Resolve `seed` relative to the lesson dir, requiring the result to stay inside the module dir.
fn resolve_seed(seed: &str, ctx: &CheckContext) -> Result<PathBuf, String> {
    let rel = ctx
        .lesson_dir
        .strip_prefix(ctx.module_dir)
        .map_err(|_| "lesson folder is outside its module".to_string())?;
    let combined = rel.join(seed);
    safe_join(ctx.module_dir, &combined.to_string_lossy())
        .map_err(|_| format!("seed {seed} is outside the module folder"))
}

fn first_line(s: &str) -> &str {
    s.lines().next().unwrap_or(s)
}

/// SQLite's own message, one line, without rusqlite's " in <sql> at offset N" tail (which
/// echoes the learner's whole query), plus a nudge for the classic aggregate-in-WHERE slip.
/// SQLite says "misuse of aggregate" for a nested aggregate (`SUM(COUNT(*))`) too, so the
/// nudge is only added when the query, comments aside, has a WHERE.
fn sqlite_message(e: &rusqlite::Error, sql: &str) -> String {
    let msg = match e {
        rusqlite::Error::SqlInputError { msg, .. } => msg.clone(),
        other => other.to_string(),
    };
    let msg = first_line(&msg);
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

type Rows = Vec<Vec<String>>;

fn permute(rows: &[Vec<String>], perm: &[usize]) -> Rows {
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
fn find_permutation(
    actual: &[Vec<String>],
    want: &[Vec<String>],
    ordered: bool,
    budget: usize,
) -> Perm {
    let n = want.first().map_or(0, Vec::len);
    if n == 0 || actual.first().map_or(0, Vec::len) != n || want.iter().any(|r| r.len() != n) {
        return Perm::NoMatch;
    }
    let rows = want.len();
    let mut ids: HashMap<String, u32> = HashMap::new();
    let mut intern = |v: &str| -> u32 {
        if let Some(&i) = ids.get(v) {
            return i;
        }
        let i = ids.len() as u32;
        ids.insert(v.to_string(), i);
        i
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

fn run_query(conn: &Connection, sql: &str) -> Result<(Vec<String>, Rows), rusqlite::Error> {
    let mut stmt = conn.prepare(sql)?;
    let cols = stmt.column_count();
    let names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let mut r = Vec::with_capacity(cols);
        for i in 0..cols {
            r.push(render_sqlite(row.get_ref(i)?));
        }
        out.push(r);
    }
    Ok((names, out))
}

/// Neither the seed nor the learner's query may reach a file: with no room
/// for an attached database, `ATTACH` (and `VACUUM INTO`, which attaches
/// its target) fails, so the check only ever touches its in-memory one.
fn no_attached_databases(conn: &Connection) {
    conn.set_limit(rusqlite::limits::Limit::SQLITE_LIMIT_ATTACHED, 0);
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
    let query_path = match safe_join(ctx.work_dir, query) {
        Ok(p) => p,
        Err(m) => return fail(m),
    };
    let query_sql = match std::fs::read_to_string(&query_path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return fail(format!("{query} doesn't exist yet"))
        }
        Err(e) => return fail(format!("{query} couldn't be read: {e}")),
    };
    if is_blank_sql(&query_sql) {
        return fail("write a query first".to_string());
    }

    let conn = match Connection::open_in_memory() {
        Ok(c) => c,
        Err(e) => return fail(format!("couldn't open the SQL engine: {e}")),
    };
    no_attached_databases(&conn);
    if let Err(e) = conn.execute_batch(&seed_sql) {
        return fail(format!(
            "seed {seed} failed to load: {}",
            first_line(&e.to_string())
        ));
    }
    let (names, mut actual) = match run_query(&conn, &query_sql) {
        Ok(r) => r,
        Err(e) => {
            return fail(format!(
                "your query failed: {}",
                sqlite_message(&e, &query_sql)
            ))
        }
    };

    let want: Vec<Vec<String>> = expected
        .iter()
        .map(|r| r.iter().map(render_toml).collect())
        .collect();

    // A different number of columns can't be fixed row by row: say so once.
    let width = want.first().map(Vec::len).or(columns.map(<[String]>::len));
    if let Some(w) = width {
        if names.len() != w {
            let named = columns
                .map(|c| format!(" ({})", c.join(", ")))
                .unwrap_or_default();
            return fail(format!(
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
            return fail(format!(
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
            return fail(format!(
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
        return fail(m);
    }

    if column_order == ColumnOrder::Any && !by_name {
        match find_permutation(&actual, &want, ordered, budget) {
            Perm::Found(p) => actual = p,
            Perm::NoMatch => {}
            Perm::OutOfBudget => {
                return fail(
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
        let mut counts: HashMap<&Vec<String>, i64> = HashMap::new();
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
            "right values, columns in the wrong order — check the order in your SELECT".to_string(),
        ];
    }
    CheckOutcome::from_failures(failures)
}
