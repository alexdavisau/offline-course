//! The parity oracle's mistake variants (Plan 2c Q8), generated
//! deterministically from a lesson's solution file:
//! - each of the first 3 numeric literals, plus one and minus one;
//! - a syntax error: for SQL in the first statement itself (its first
//!   `SELECT` misspelt), since a `sql_rows` check runs only the first
//!   statement; for Python a broken line at the end;
//! - the file emptied;
//! - for SQL, `ORDER BY` dropped or reversed, `WHERE` dropped, and the
//!   first two result columns swapped.
//!
//! The typical mistakes of the case modules are in `case_mistakes.rs`.
//! Nothing here runs anything: each variant is just the file's new text.
#![allow(dead_code)]

use regex::Regex;

/// How many numeric literals a lesson's variants change.
pub const MAX_NUMBERS: usize = 3;

/// One mistake variant: its name (`number1+1`, `where-dropped`, …) and
/// the file's new text.
pub type Mutant = (String, String);

/// Every mistake variant of the solution file `name` holding `text`, in a
/// fixed order. A variant that would leave the text unchanged is left out.
pub fn mutants(name: &str, text: &str) -> Vec<Mutant> {
    let sql = name.ends_with(".sql");
    let mut out: Vec<Mutant> = Vec::new();
    for (i, (start, end)) in number_spans(text, sql)
        .into_iter()
        .take(MAX_NUMBERS)
        .enumerate()
    {
        for delta in [1i64, -1] {
            if let Some(t) = shift_number(text, start, end, delta) {
                let sign = if delta > 0 { "+" } else { "-" };
                out.push((format!("number{}{sign}1", i + 1), t));
            }
        }
    }
    let syntax = if sql {
        sql_syntax_error(text)
    } else {
        format!("{text}\nthis is not valid (\n")
    };
    out.push(("syntax".into(), syntax));
    out.push(("emptied".into(), String::new()));
    if sql {
        let sql_variants = [
            ("order-dropped", order_dropped(text)),
            ("order-reversed", order_reversed(text)),
            ("where-dropped", where_dropped(text)),
            ("columns-swapped", columns_swapped(text)),
        ];
        for (kind, t) in sql_variants {
            if let Some(t) = t.filter(|t| t != text) {
                out.push((kind.into(), t));
            }
        }
    }
    out.retain(|(_, t)| t != text);
    out
}

/// The SQL with its first statement broken: the first `SELECT` in code
/// misspelt `SELEC`, or, with no `SELECT`, a broken statement put first.
pub fn sql_syntax_error(text: &str) -> String {
    let code = code_only(text, true);
    match Regex::new(r"(?i)\bselect\b").unwrap().find(&code) {
        Some(m) => format!("{}SELEC{}", &text[..m.start()], &text[m.end()..]),
        None => format!("SELEC oops FROM;\n{text}"),
    }
}

/// `text` with comments and the insides of string literals blanked to
/// spaces (byte for byte, so offsets carry over), for finding keywords and
/// numbers in code only. SQL: `--` and `/* */` comments, `'…'` and `"…"`.
/// Python: `#` comments, `'…'` and `"…"` (triple quotes included).
pub fn code_only(text: &str, sql: bool) -> String {
    let b = text.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    let blank = |out: &mut Vec<u8>, from: usize, to: usize| {
        for c in &mut out[from..to] {
            if *c != b'\n' {
                *c = b' ';
            }
        }
    };
    while i < b.len() {
        let rest = &b[i..];
        let line_comment = if sql {
            rest.starts_with(b"--")
        } else {
            rest[0] == b'#'
        };
        if line_comment {
            let end = rest
                .iter()
                .position(|&c| c == b'\n')
                .map_or(b.len(), |p| i + p);
            blank(&mut out, i, end);
            i = end;
        } else if sql && rest.starts_with(b"/*") {
            let end = find(b, i + 2, b"*/").map_or(b.len(), |p| p + 2);
            blank(&mut out, i, end);
            i = end;
        } else if rest[0] == b'\'' || rest[0] == b'"' {
            let q = rest[0];
            let triple = !sql && rest.len() >= 3 && rest[1] == q && rest[2] == q;
            let (open, close): (usize, Vec<u8>) = if triple {
                (3, vec![q, q, q])
            } else {
                (1, vec![q])
            };
            let mut j = i + open;
            let (inner_end, end) = loop {
                if j >= b.len() {
                    break (b.len(), b.len());
                }
                if !sql && b[j] == b'\\' {
                    j += 2;
                    continue;
                }
                if b[j..].starts_with(&close) {
                    // SQL doubles a quote to escape it.
                    if sql && b.get(j + 1) == Some(&q) {
                        j += 2;
                        continue;
                    }
                    break (j, j + close.len());
                }
                if !triple && !sql && b[j] == b'\n' {
                    break (j, j);
                }
                j += 1;
            };
            // Keep the quotes, blank what's between them.
            let inner_end = inner_end.min(b.len());
            blank(&mut out, (i + open).min(inner_end), inner_end);
            i = end.max(i + 1);
        } else {
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_string())
}

fn find(hay: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    hay.get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|p| from + p)
}

/// The byte spans of the numeric literals in code (not in comments or
/// strings), in order. A decimal like `1.5` is one literal; a digit inside
/// a name (`v2`, `_1`) is not one.
fn number_spans(text: &str, sql: bool) -> Vec<(usize, usize)> {
    let code = code_only(text, sql);
    let re = Regex::new(r"\b\d+(?:\.\d+)?\b").unwrap();
    re.find_iter(&code)
        .filter(|m| {
            let before = code[..m.start()].chars().next_back();
            !before.is_some_and(|c| c == '_' || c == '.' || c.is_alphanumeric())
        })
        .map(|m| (m.start(), m.end()))
        .collect()
}

/// `text` with the literal at `start..end` changed by `delta` in its whole
/// part, keeping a leading zero's width (`05` → `06`).
fn shift_number(text: &str, start: usize, end: usize, delta: i64) -> Option<String> {
    let lit = &text[start..end];
    let (whole, frac) = match lit.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (lit, None),
    };
    let n: i64 = whole.parse().ok()?;
    let shifted = n.checked_add(delta)?;
    let mut s = if whole.len() > 1 && whole.starts_with('0') && shifted >= 0 {
        format!("{shifted:0width$}", width = whole.len())
    } else {
        shifted.to_string()
    };
    if let Some(f) = frac {
        s.push('.');
        s.push_str(f);
    }
    Some(format!("{}{s}{}", &text[..start], &text[end..]))
}

/// The paren depth at each byte of `code`.
fn depths(code: &str) -> Vec<i32> {
    let mut d = 0;
    code.bytes()
        .map(|c| {
            let here = d;
            match c {
                b'(' => d += 1,
                b')' => d -= 1,
                _ => {}
            }
            here
        })
        .collect()
}

/// Where the keyword phrase `re` first occurs at the shallowest paren
/// depth it occurs at: (start, end of the phrase, depth).
fn shallowest(code: &str, re: &Regex) -> Option<(usize, usize, i32)> {
    let d = depths(code);
    re.find_iter(code)
        .map(|m| (m.start(), m.end(), d[m.start()]))
        .min_by_key(|&(s, _, depth)| (depth, s))
}

/// Where a clause that starts at `from` (at `depth`) ends: before a `;`,
/// a closing paren or one of `stops` at the same depth, or at the end.
fn clause_end(code: &str, from: usize, depth: i32, stops: &Regex) -> usize {
    let d = depths(code);
    let b = code.as_bytes();
    let mut i = from;
    while i < b.len() {
        if d[i] == depth {
            if b[i] == b';' || b[i] == b')' {
                return i;
            }
            if let Some(m) = stops.find_at(code, i) {
                if m.start() == i {
                    return i;
                }
            }
        }
        if d[i] < depth {
            return i;
        }
        i += 1;
    }
    b.len()
}

/// `text` less the clause at `start..end` and the whitespace before it;
/// the whitespace after it stays, so what follows keeps its separator.
fn cut(text: &str, start: usize, end: usize) -> String {
    let lead = text[..start].trim_end().len();
    let tail = start + text[start..end].trim_end().len();
    format!("{}{}", &text[..lead], &text[tail..])
}

fn order_by() -> Regex {
    Regex::new(r"(?i)\border\s+by\b").unwrap()
}

/// The clause keywords that end an `ORDER BY` or a `WHERE`.
fn clause_stops() -> Regex {
    Regex::new(r"(?i)\b(?:limit|offset|group\s+by|having|order\s+by|window|union|intersect|except|returning)\b")
        .unwrap()
}

/// The outermost `ORDER BY` clause: (start of the keyword, start of its
/// terms, end).
fn order_clause(text: &str) -> Option<(usize, usize, usize)> {
    let code = code_only(text, true);
    let (start, after, depth) = shallowest(&code, &order_by())?;
    let end = clause_end(&code, after, depth, &clause_stops());
    Some((start, after, end))
}

/// The outermost `ORDER BY` dropped.
pub fn order_dropped(text: &str) -> Option<String> {
    let (start, _, end) = order_clause(text)?;
    Some(cut(text, start, end))
}

/// The outermost `ORDER BY`'s every term reversed: `DESC` dropped, `ASC`
/// made `DESC`, and `DESC` added to a term with neither.
pub fn order_reversed(text: &str) -> Option<String> {
    let (_, after, end) = order_clause(text)?;
    let code = code_only(text, true);
    let terms = split_top_level(&code, after, end);
    let desc = Regex::new(r"(?i)\s+desc\s*$").unwrap();
    let asc = Regex::new(r"(?i)\s+asc\s*$").unwrap();
    let mut out = String::new();
    let mut prev = after;
    for (s, e) in terms {
        out.push_str(&text[prev..s]);
        let term = &text[s..e];
        let core = term.trim_end();
        let tail = &term[core.len()..];
        let code_term = &code[s..s + core.len()];
        let flipped = if let Some(m) = desc.find(code_term) {
            core[..m.start()].to_string()
        } else if let Some(m) = asc.find(code_term) {
            format!("{} DESC", &core[..m.start()])
        } else {
            format!("{core} DESC")
        };
        out.push_str(&flipped);
        out.push_str(tail);
        prev = e;
    }
    Some(format!("{}{out}{}", &text[..after], &text[prev..]))
}

/// The spans of the comma-separated items of `code[from..to]` at its own
/// paren depth, each trimmed of leading whitespace.
fn split_top_level(code: &str, from: usize, to: usize) -> Vec<(usize, usize)> {
    let d = depths(code);
    let base = d.get(from).copied().unwrap_or(0);
    let mut out = Vec::new();
    let mut start = from;
    for (i, (&c, &depth)) in code.as_bytes()[from..to]
        .iter()
        .zip(&d[from..to])
        .enumerate()
    {
        let i = from + i;
        if c == b',' && depth == base {
            out.push((start, i));
            start = i + 1;
        }
    }
    out.push((start, to));
    out.into_iter()
        .map(|(s, e)| {
            let lead = code[s..e].len() - code[s..e].trim_start().len();
            (s + lead, e)
        })
        .filter(|(s, e)| s < e)
        .collect()
}

/// The outermost `WHERE` and its condition dropped.
pub fn where_dropped(text: &str) -> Option<String> {
    let code = code_only(text, true);
    let re = Regex::new(r"(?i)\bwhere\b").unwrap();
    let (start, after, depth) = shallowest(&code, &re)?;
    let end = clause_end(&code, after, depth, &clause_stops());
    Some(cut(text, start, end))
}

/// The first `SELECT`'s first two result columns swapped.
pub fn columns_swapped(text: &str) -> Option<String> {
    let code = code_only(text, true);
    let select = Regex::new(r"(?i)\bselect(?:\s+(?:distinct|all)\b)?").unwrap();
    let m = select.find(&code)?;
    let depth = depths(&code)[m.start()];
    let from = Regex::new(r"(?i)\b(?:from|where|group\s+by|order\s+by|limit|union)\b").unwrap();
    let end = clause_end(&code, m.end(), depth, &from);
    let cols = split_top_level(&code, m.end(), end);
    if cols.len() < 2 {
        return None;
    }
    let trim = |(s, e): (usize, usize)| (s, s + text[s..e].trim_end().len());
    let (a, b) = (trim(cols[0]), trim(cols[1]));
    Some(format!(
        "{}{}{}{}{}",
        &text[..a.0],
        &text[b.0..b.1],
        &text[a.1..b.0],
        &text[a.0..a.1],
        &text[b.1..]
    ))
}
