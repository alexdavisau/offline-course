use super::CheckOutcome;
use std::path::{Component, Path, PathBuf};

/// Join `rel` onto `base`, rejecting absolute paths and any `..` that leaves `base`.
pub fn safe_join(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel_path = Path::new(rel);
    let mut depth: usize = 0;
    let mut out = base.to_path_buf();
    for c in rel_path.components() {
        match c {
            Component::Normal(p) => {
                depth += 1;
                out.push(p);
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if depth == 0 {
                    return Err(format!("{rel} is outside the working folder"));
                }
                depth -= 1;
                out.pop();
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(format!("{rel} must be a relative path"));
            }
        }
    }
    Ok(out)
}

fn normalise(s: &str) -> Vec<String> {
    let mut lines: Vec<String> = s
        .replace("\r\n", "\n")
        .split('\n')
        .map(|l| l.trim_end().to_string())
        .collect();
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines
}

fn read_text(base: &Path, file: &str) -> Result<String, String> {
    let path = safe_join(base, file)?;
    match std::fs::read(&path) {
        Ok(bytes) => String::from_utf8(bytes)
            .map_err(|_| format!("{file} isn't readable text (is it saved as UTF-8?)")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("{file} doesn't exist yet"))
        }
        Err(e) => Err(format!("{file} couldn't be read: {e}")),
    }
}

pub fn check_file_equals(base: &Path, file: &str, expected: &str) -> CheckOutcome {
    let text = match read_text(base, file) {
        Ok(t) => t,
        Err(m) => return CheckOutcome::from_failures(vec![m]),
    };
    let actual = normalise(&text);
    let want = normalise(expected);
    for (i, (a, e)) in actual.iter().zip(want.iter()).enumerate() {
        if a != e {
            return CheckOutcome::from_failures(vec![format!(
                "{file} line {} should be \"{e}\" but is \"{a}\"",
                i + 1
            )]);
        }
    }
    if actual.len() != want.len() {
        return CheckOutcome::from_failures(vec![format!(
            "{file} has {} lines, expected {}",
            actual.len(),
            want.len()
        )]);
    }
    CheckOutcome::from_failures(vec![])
}

pub fn check_file_contains(base: &Path, file: &str, needles: &[String]) -> CheckOutcome {
    let text = match read_text(base, file) {
        Ok(t) => t,
        Err(m) => return CheckOutcome::from_failures(vec![m]),
    };
    let failures = needles
        .iter()
        .filter(|n| !text.contains(n.as_str()))
        .map(|n| format!("{file} is missing: {n}"))
        .collect();
    CheckOutcome::from_failures(failures)
}
