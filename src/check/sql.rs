use super::files::safe_join;
use super::{CheckContext, CheckOutcome, ColumnOrder};
use rusqlite::types::ValueRef;
use rusqlite::Connection;
use std::collections::HashMap;
use std::path::PathBuf;

fn render_sqlite(v: ValueRef) -> String {
    match v {
        ValueRef::Null => "NULL".to_string(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(r) => r.to_string(),
        ValueRef::Text(t) => String::from_utf8_lossy(t).into_owned(),
        ValueRef::Blob(_) => "<blob>".to_string(),
    }
}

fn render_toml(v: &toml::Value) -> String {
    match v {
        toml::Value::String(s) if s == "NULL" => "NULL".to_string(),
        toml::Value::String(s) => s.clone(),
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

fn fail(msg: String) -> CheckOutcome {
    CheckOutcome::from_failures(vec![msg])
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

/// Do `actual` and `want` agree, as an ordered list or as a multiset?
fn rows_match(actual: &[Vec<String>], want: &[Vec<String>], ordered: bool) -> bool {
    if ordered {
        return actual == want;
    }
    let mut a: Vec<&Vec<String>> = actual.iter().collect();
    let mut w: Vec<&Vec<String>> = want.iter().collect();
    a.sort();
    w.sort();
    a == w
}

fn permute(rows: &[Vec<String>], perm: &[usize]) -> Rows {
    rows.iter()
        .map(|r| perm.iter().map(|&i| r[i].clone()).collect())
        .collect()
}

/// Find an arrangement of the learner's columns under which the rows match.
///
/// Expected columns are filled left to right. A learner column is only tried
/// where its sorted values equal the expected column's (cheap signature), and
/// each step checks that the rows built so far still match the expected rows'
/// same-width prefix, so wrong pairings die early instead of being enumerated.
fn find_permutation(actual: &[Vec<String>], want: &[Vec<String>], ordered: bool) -> Option<Rows> {
    let n = want.first().map_or(0, Vec::len);
    if n == 0 || actual.first().map_or(0, Vec::len) != n || want.iter().any(|r| r.len() != n) {
        return None;
    }
    let sig = |rows: &[Vec<String>], c: usize| -> Vec<String> {
        let mut v: Vec<String> = rows.iter().map(|r| r[c].clone()).collect();
        v.sort();
        v
    };
    let a_sig: Vec<Vec<String>> = (0..n).map(|c| sig(actual, c)).collect();
    let w_sig: Vec<Vec<String>> = (0..n).map(|c| sig(want, c)).collect();
    let cands: Vec<Vec<usize>> = (0..n)
        .map(|j| (0..n).filter(|&i| a_sig[i] == w_sig[j]).collect())
        .collect();
    if cands.iter().any(Vec::is_empty) {
        return None;
    }
    fn go(
        perm: &mut Vec<usize>,
        used: &mut [bool],
        cands: &[Vec<usize>],
        actual: &[Vec<String>],
        want: &[Vec<String>],
        ordered: bool,
    ) -> bool {
        let k = perm.len();
        if k == cands.len() {
            return true;
        }
        for &i in &cands[k] {
            if used[i] {
                continue;
            }
            used[i] = true;
            perm.push(i);
            let part = permute(actual, perm);
            let want_part: Rows = want.iter().map(|r| r[..=k].to_vec()).collect();
            if rows_match(&part, &want_part, ordered)
                && go(perm, used, cands, actual, want, ordered)
            {
                return true;
            }
            perm.pop();
            used[i] = false;
        }
        false
    }
    let mut perm = Vec::new();
    go(
        &mut perm,
        &mut vec![false; n],
        &cands,
        actual,
        want,
        ordered,
    )
    .then(|| permute(actual, &perm))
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
    if let Err(e) = conn.execute_batch(&seed_sql) {
        return fail(format!(
            "seed {seed} failed to load: {}",
            first_line(&e.to_string())
        ));
    }
    let (names, mut actual) = match run_query(&conn, &query_sql) {
        Ok(r) => r,
        Err(e) => return fail(format!("your query failed: {}", first_line(&e.to_string()))),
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
        if let Some(p) = find_permutation(&actual, &want, ordered) {
            actual = p;
        }
    }

    let mut failures = Vec::new();
    if ordered {
        for (i, (a, e)) in actual.iter().zip(&want).enumerate() {
            if a != e {
                failures.push(format!(
                    "row {} is {} but expected {}",
                    i + 1,
                    show(a),
                    show(e)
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
        for e in &want {
            if let Some(n) = counts.get_mut(e) {
                if *n > 0 {
                    *n -= 1;
                    failures.push(format!("missing row {}", show(e)));
                }
            }
        }
        for a in unexpected {
            failures.push(format!("unexpected row {}", show(a)));
        }
    }
    if !failures.is_empty()
        && column_order == ColumnOrder::Exact
        && !by_name
        && find_permutation(&actual, &want, ordered).is_some()
    {
        failures = vec![
            "right values, columns in the wrong order — check the order in your SELECT".to_string(),
        ];
    }
    CheckOutcome::from_failures(failures)
}
