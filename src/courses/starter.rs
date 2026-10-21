//! The starter module (Plan 2e Task 9): a small neutral course,
//! `example-course`, kept in `docs/AUTHORING.md` §14 and nowhere else.
//! Each of its files is a fenced block there, on the line after a
//! `<!-- starter: <path> -->` marker, so the download
//! (`GET /api/manage/starter.zip`) is always exactly what the reference
//! shows, and `tests/course_starter.rs` holds both to `validate`, import
//! vetting and the sandbox.

use std::collections::HashSet;
use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

/// The authoring reference, as built into the binary.
pub const AUTHORING: &str = include_str!("../../docs/AUTHORING.md");

/// The starter's folder in its zip, and its course id.
pub const FOLDER: &str = "example-course";

/// The one file the starter carries that AUTHORING doesn't show: the
/// Python module's check library, which its Python lesson's check uses
/// (AUTHORING §10: a new Python module copies it into its `_lib/`).
pub const CHECKKIT: (&str, &[u8]) = (
    "_lib/checkkit.py",
    include_bytes!("../../modules/python/_lib/checkkit.py"),
);

/// Every entry's timestamp, 1980-01-01 00:00 (DOS time's first day), so
/// the zip is the same bytes in every build and on every request, whatever
/// zip's features.
pub const ZIP_TIME: DateTime = DateTime::DEFAULT;

const MARKER_START: &str = "<!-- starter:";
const MARKER_END: &str = "-->";

/// The path of a marker line, `<!-- starter: <path> -->`, trimmed.
pub fn marker(line: &str) -> Option<&str> {
    line.trim()
        .strip_prefix(MARKER_START)?
        .strip_suffix(MARKER_END)
        .map(str::trim)
}

/// An opening code fence (CommonMark: up to three spaces, then three or
/// more backticks or tildes; a backtick fence's info has no backtick):
/// its indent, character and length.
fn opening_fence(line: &str) -> Option<(usize, char, usize)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let c = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let n = rest.len() - rest.trim_start_matches(c).len();
    if n < 3 || (c == '`' && rest[n..].contains('`')) {
        return None;
    }
    Some((indent, c, n))
}

/// Whether `line` closes a fence of `n` `c`s.
fn closes(line: &str, c: char, n: usize) -> bool {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return false;
    }
    let rest = &line[indent..];
    let run = rest.len() - rest.trim_start_matches(c).len();
    run >= n && rest[run..].trim().is_empty()
}

/// Whether `path` is a plain relative ASCII path inside a course folder.
fn plain(path: &str) -> bool {
    !path.is_empty()
        && path.is_ascii()
        && !path.contains(['\\', ':'])
        && !path.chars().any(|c| c.is_ascii_control())
        && path
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
}

/// The starter blocks of `doc`: each marker's path and the content of the
/// fenced block on the very next line (unindented), byte for byte, with a
/// final newline. A marker inside another fence is text. A marker with no
/// block straight after it, an unclosed block, a path that isn't plain or
/// one given twice (in any case) is an error naming its line.
pub fn blocks(doc: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let lines: Vec<&str> = doc.lines().collect();
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    let mut seen = HashSet::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some((_, c, n)) = opening_fence(line) {
            // Another fence: skip to its end (or the end of the doc).
            i += 1;
            while i < lines.len() && !closes(lines[i], c, n) {
                i += 1;
            }
            i += 1;
            continue;
        }
        let Some(path) = marker(line) else {
            i += 1;
            continue;
        };
        let at = i + 1;
        if !plain(path) {
            return Err(format!(
                "line {at}: the starter path {path:?} isn't a plain relative path"
            ));
        }
        if !seen.insert(path.to_ascii_lowercase()) {
            return Err(format!("line {at}: the starter path {path} is given twice"));
        }
        let Some((0, c, n)) = lines.get(i + 1).and_then(|l| opening_fence(l)) else {
            return Err(format!(
                "line {at}: the starter marker for {path} needs a fenced block on the next line"
            ));
        };
        let mut content = String::new();
        let mut j = i + 2;
        loop {
            let Some(l) = lines.get(j) else {
                return Err(format!(
                    "line {at}: the starter block for {path} is never closed"
                ));
            };
            if closes(l, c, n) {
                break;
            }
            content.push_str(l);
            content.push('\n');
            j += 1;
        }
        out.push((path.to_string(), content.into_bytes()));
        i = j + 1;
    }
    Ok(out)
}

/// `doc` without its starter marker lines, for reading: a marker-shaped
/// line inside a code fence is text and stays.
pub fn without_markers(doc: &str) -> String {
    let mut out = String::with_capacity(doc.len());
    let mut fence: Option<(char, usize)> = None;
    for line in doc.lines() {
        match fence {
            Some((c, n)) => {
                if closes(line, c, n) {
                    fence = None;
                }
            }
            None => {
                if let Some((_, c, n)) = opening_fence(line) {
                    fence = Some((c, n));
                } else if marker(line).is_some() {
                    continue;
                }
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The starter's files, paths relative to its folder: the blocks of
/// AUTHORING §14, then [`CHECKKIT`].
pub fn files() -> Vec<(String, Vec<u8>)> {
    let mut files = blocks(AUTHORING)
        .expect("docs/AUTHORING.md's starter blocks are well formed (tests/course_starter.rs)");
    files.push((CHECKKIT.0.to_string(), CHECKKIT.1.to_vec()));
    files
}

/// The starter as a zip: each file at `example-course/<path>`, deflated.
pub fn zip() -> Vec<u8> {
    write_zip(
        files()
            .into_iter()
            .map(|(path, bytes)| (format!("{FOLDER}/{path}"), bytes)),
    )
}

/// A deterministic zip of `entries` (package path, bytes), in the order
/// given: each deflated, mode 0644, dated [`ZIP_TIME`], so the same files
/// are the same bytes in every build. The starter and `trainer pack`
/// ([`super::pack`]) both write their packages with it.
pub fn write_zip(entries: impl IntoIterator<Item = (String, Vec<u8>)>) -> Vec<u8> {
    let opts = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o644)
        .last_modified_time(ZIP_TIME);
    let mut w = ZipWriter::new(Cursor::new(Vec::new()));
    // Writing to memory fails only on a bug, never on input.
    for (path, bytes) in entries {
        w.start_file(path, opts).expect("a zip entry starts");
        w.write_all(&bytes).expect("a zip entry writes");
    }
    w.finish().expect("the zip finishes").into_inner()
}
