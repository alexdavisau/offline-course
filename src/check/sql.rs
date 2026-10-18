use super::files::safe_join;
use super::{CheckContext, CheckOutcome};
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

fn run_query(conn: &Connection, sql: &str) -> Result<Vec<Vec<String>>, rusqlite::Error> {
    let mut stmt = conn.prepare(sql)?;
    let cols = stmt.column_count();
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let mut r = Vec::with_capacity(cols);
        for i in 0..cols {
            r.push(render_sqlite(row.get_ref(i)?));
        }
        out.push(r);
    }
    Ok(out)
}

pub fn run_sql_rows(
    seed: &str,
    query: &str,
    expected: &[Vec<toml::Value>],
    ordered: bool,
    ctx: &CheckContext,
) -> CheckOutcome {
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
    if query_sql.trim().is_empty() {
        return fail(format!("{query} is empty"));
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
    let actual = match run_query(&conn, &query_sql) {
        Ok(r) => r,
        Err(e) => return fail(format!("your query failed: {}", first_line(&e.to_string()))),
    };

    let want: Vec<Vec<String>> = expected
        .iter()
        .map(|r| r.iter().map(render_toml).collect())
        .collect();

    if actual.len() != want.len() {
        let mut m = format!(
            "query returned {} rows, expected {}",
            actual.len(),
            want.len()
        );
        if actual.len() > want.len() {
            m.push_str(" — did you forget the WHERE clause?");
        }
        return fail(m);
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
    CheckOutcome::from_failures(failures)
}
