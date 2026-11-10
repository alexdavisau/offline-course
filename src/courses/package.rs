//! Course packages (Plan 2e): a `.zip` (an upload or a GitHub zipball)
//! read in memory into one [`Bundle`] per course folder in it.
//!
//! A package is hostile until proven otherwise. Its entry count is read
//! from its end records (zip64 too) and held to [`MAX_ENTRIES`] before the
//! central directory is parsed, as parsing allocates for every entry. Then
//! every entry is vetted from the central directory before anything is
//! inflated:
//! - only stored and deflate entries, none encrypted;
//! - only plain files and folders: a symbolic link, or any other Unix file
//!   type in the external attributes, refuses the package;
//! - the raw name must be a plain relative path: no leading `/` or `\`, no
//!   backslash, no drive letter (no `:` at all), no `.` or `..` part, no
//!   empty part, no control character, no invisible formatting character
//!   (bidi overrides and isolates, zero-width characters). The crate's
//!   `enclosed_name()` normalises such names instead of refusing them, so
//!   it is only a second guard (an entry it can't enclose is refused);
//! - no path twice, nor two differing only in case (as macOS folders
//!   would merge them), nor a file that is also a folder; and a course
//!   file's path must be ASCII, since macOS also folds Unicode case (İ/i,
//!   ß/SS) and normalises (NFC/NFD), which std can't model, and an ASCII
//!   name can meet another there only by ASCII case;
//! - sizes: the declared sizes of the files kept count against the caps
//!   before anything is read: each file against [`MAX_FILE_BYTES`], each
//!   course against [`MAX_FILES`] and [`MAX_BUNDLE_BYTES`] (the sync
//!   bundle's caps, so every imported course stays syncable), and the whole
//!   package against [`MAX_PACKAGE_FILES`] and [`MAX_PACKAGE_CONTENT_BYTES`],
//!   so a library of many courses fits in one package; each deflated entry may expand at most
//!   [`MAX_RATIO`] times, and every file read must hold exactly its
//!   declared size (the crate doesn't check a deflated entry that ends
//!   short), so the actual sizes count too.
//!
//! The crate's `extract` is never used: files go to disk only through
//! [`crate::courses::layout::stage`] (`safe_join_existing`), from memory.
//!
//! Which files are a course's: one top-level wrapper folder (GitHub's
//! `<owner>-<repo>-<sha>/`, Finder's) is stripped; `__MACOSX/` and
//! `.DS_Store` are skipped; a course folder holds a `module.toml` and sits
//! at the top, in a folder at the top, or in a folder under `modules/`
//! (under `path` for a GitHub source). Files outside every course folder
//! (a repo's `README.md`, `LICENSE`, `.github/`) are skipped, and inside
//! one, dotfiles and `__pycache__/` are skipped as `bundle::files()` skips
//! them, except a solution's `.removed` list (E9). Every skipped file is
//! listed. Diagnostics name paths inside the package.

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};
use std::path::PathBuf;

use serde::Deserialize;
use zip::{CompressionMethod, ZipArchive};

use crate::diag::Diagnostic;
pub use crate::sync::bundle::{MAX_BUNDLE_BYTES, MAX_FILES, MAX_FILE_BYTES};

/// The largest package: an upload's body or a GitHub zipball.
pub const MAX_PACKAGE_BYTES: usize = 25 * 1024 * 1024;
/// The most course files a whole package may hold, over all its courses
/// (each course is also held to [`MAX_FILES`]).
pub const MAX_PACKAGE_FILES: usize = 8000;
/// The most bytes a whole package's course files may come to, over all its
/// courses (each course is also held to [`MAX_BUNDLE_BYTES`]).
pub const MAX_PACKAGE_CONTENT_BYTES: usize = 80 * 1024 * 1024;
/// The most entries (files and folders, skipped ones included) a package's
/// central directory may list.
pub const MAX_ENTRIES: usize = 4 * MAX_PACKAGE_FILES;
/// The longest entry name, wrapper and outside files included (a course's
/// own paths are held to the bundle's 255 bytes).
pub const MAX_NAME_BYTES: usize = 1024;
/// The most a deflated entry may expand: declared size over compressed size.
pub const MAX_RATIO: u64 = 100;
/// Entries this small are exempt from [`MAX_RATIO`]: a short run of
/// repeated text deflates past 100:1 and can't hurt anyone.
pub const RATIO_FLOOR_BYTES: u64 = 64 * 1024;
/// The most diagnostics one refused package reports.
const MAX_DIAGNOSTICS: usize = 50;

/// Unix file types, from `st_mode`.
const S_IFMT: u32 = 0o170000;
const S_IFREG: u32 = 0o100000;
const S_IFDIR: u32 = 0o040000;
const S_IFLNK: u32 = 0o120000;

/// One course found in a package, its files decoded (E28: never
/// base64-encoded just to be decoded again).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bundle {
    /// `id` and `version` from its `module.toml`.
    pub id: String,
    pub version: String,
    /// Its folder in the package, as named there (`""` at the top).
    pub folder: String,
    /// Each file's `/`-separated path in the course folder, and its bytes.
    pub files: Vec<(String, Vec<u8>)>,
    /// Files in the course folder that were left out (dotfiles,
    /// `__pycache__/`), as package paths.
    pub skipped: Vec<String>,
}

/// What a package holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Package {
    pub bundles: Vec<Bundle>,
    /// Files outside every course folder, and Finder's `__MACOSX/` (listed
    /// once) and `.DS_Store` files, as package paths.
    pub skipped: Vec<String>,
}

/// The courses in the zip `bytes` (see the module docs), or every problem
/// found, naming paths in the package.
pub fn read(bytes: &[u8]) -> Result<Package, Vec<Diagnostic>> {
    read_under(bytes, "")
}

/// [`read`], looking for courses under the folder `path` (a GitHub
/// source's `path`, `/`-separated, `""` for the top) once the wrapper
/// folder is stripped. Files outside it are skipped.
pub fn read_under(bytes: &[u8], path: &str) -> Result<Package, Vec<Diagnostic>> {
    let base = path.trim_matches('/');
    if !base.is_empty() && raw_problem(base).is_some() {
        return Err(whole(format!(
            "the folder {path:?} isn't a plain relative path"
        )));
    }
    if bytes.len() > MAX_PACKAGE_BYTES {
        return Err(whole(format!(
            "the package is over {} MB",
            MAX_PACKAGE_BYTES / (1024 * 1024)
        )));
    }
    // Before the crate parses the central directory, which allocates for
    // every entry it lists: the count its end records claim.
    if declared_entries(bytes) > MAX_ENTRIES as u64 {
        return Err(whole(format!(
            "the package has more than {MAX_ENTRIES} entries"
        )));
    }
    let mut ar = ZipArchive::new(Cursor::new(bytes)).map_err(|e| {
        whole(format!(
            "the package isn't a zip file that can be read: {e}"
        ))
    })?;
    if ar.len() > MAX_ENTRIES {
        return Err(whole(format!(
            "the package has more than {MAX_ENTRIES} entries"
        )));
    }
    let entries = entries(&ar)?;
    // Duplicate names (the crate keeps only one of them), local headers
    // that disagree with the central directory, and entries that overlap.
    ar.validate_header_consistency().map_err(|e| {
        let e = e.to_string();
        whole(if e.contains("duplicate") {
            "the package names the same path twice".to_string()
        } else {
            format!("the package's entries are inconsistent: {e}")
        })
    })?;
    let plan = place(&entries, base)?;
    let mut bundles = Vec::new();
    let mut problems = Vec::new();
    for course in plan.courses {
        let mut files = Vec::with_capacity(course.files.len());
        for (rel, index) in course.files {
            match read_entry(&mut ar, &entries[index]) {
                Ok(bytes) => files.push((rel, bytes)),
                Err(d) => problems.push(d),
            }
        }
        bundles.push(Bundle {
            id: String::new(),
            version: String::new(),
            folder: course.folder,
            files,
            skipped: course.skipped,
        });
    }
    if !problems.is_empty() {
        return Err(capped(problems));
    }
    for b in &mut bundles {
        match head(b) {
            Ok((id, version)) => (b.id, b.version) = (id, version),
            Err(d) => problems.push(d),
        }
    }
    let mut ids: HashMap<&str, &str> = HashMap::new();
    for b in &bundles {
        if let Some(other) = ids.insert(&b.id, &b.folder) {
            if !b.id.is_empty() {
                problems.push(at(
                    &b.folder,
                    format!(
                        "{} and {other} both hold the course {}",
                        shown(&b.folder),
                        b.id
                    ),
                ));
            }
        }
    }
    if !problems.is_empty() {
        return Err(capped(problems));
    }
    Ok(Package {
        bundles,
        skipped: plan.skipped,
    })
}

const EOCD_SIG: &[u8; 4] = b"PK\x05\x06";
const EOCD64_SIG: &[u8; 4] = b"PK\x06\x06";
const LOCATOR64_SIG: &[u8; 4] = b"PK\x06\x07";
/// How far from the end an end record may start, at least as far as the
/// crate looks. zip 9.0.5 (`read/zip_archive.rs`) scans
/// `size_of::<Zip32CentralDirectoryEnd>() + 4 + (1 << 16)` bytes, and that
/// struct holds a boxed comment, so it is 32 bytes on 64-bit, not the
/// record's 22 on disk. A window short of the crate's lets an end record it
/// finds go uncounted here (a crafted comment length), so this one is
/// sized for a struct of up to 64 bytes: scanning further is harmless.
const EOCD_WINDOW: usize = 64 + 4 + (1 << 16);

fn le(bytes: &[u8], at: usize, n: usize) -> Option<u64> {
    let b = bytes.get(at..at.checked_add(n)?)?;
    Some(b.iter().rev().fold(0u64, |v, x| (v << 8) | u64::from(*x)))
}

/// The most entries any end-of-central-directory record in `bytes` claims,
/// read as the crate reads them (it tries every end record in the last
/// 64 KiB, and for one that may be zip64 with a locator before it, every
/// zip64 end record between the offset the locator names and the
/// locator), so whichever it picks, it never parses more than this many.
/// Reads only fixed-size fields: nothing is allocated per entry.
fn declared_entries(bytes: &[u8]) -> u64 {
    let start = bytes.len().saturating_sub(EOCD_WINDOW);
    let mut most = 0u64;
    // The union of the locators' search ranges, scanned once.
    let mut zip64: Option<(usize, usize)> = None;
    for at in start..bytes.len().saturating_sub(3) {
        if &bytes[at..at + 4] != EOCD_SIG {
            continue;
        }
        let (Some(disk), Some(total), Some(size), Some(offset)) = (
            le(bytes, at + 8, 2),
            le(bytes, at + 10, 2),
            le(bytes, at + 12, 4),
            le(bytes, at + 16, 4),
        ) else {
            continue;
        };
        let maybe64 = total == 0xFFFF || size == 0xFFFF_FFFF || offset == 0xFFFF_FFFF;
        let locator = at
            .checked_sub(20)
            .filter(|l| maybe64 && bytes.get(*l..*l + 4) == Some(LOCATOR64_SIG.as_slice()));
        match locator {
            Some(l) => {
                // The plain counts are only sentinels here.
                for c in [disk, total] {
                    if c != 0xFFFF {
                        most = most.max(c);
                    }
                }
                let from = le(bytes, l + 8, 8).unwrap_or(0).min(l as u64) as usize;
                zip64 = Some(match zip64 {
                    Some((a, b)) => (a.min(from), b.max(l)),
                    None => (from, l),
                });
            }
            None => most = most.max(disk).max(total),
        }
    }
    if let Some((from, to)) = zip64 {
        for at in from..to {
            if bytes.get(at..at + 4) == Some(EOCD64_SIG.as_slice()) {
                for field in [24, 32] {
                    most = most.max(le(bytes, at + field, 8).unwrap_or(u64::MAX));
                }
            }
        }
    }
    most
}

/// One central-directory entry, vetted.
struct Entry {
    index: usize,
    /// The raw name without a folder's trailing `/`.
    name: String,
    dir: bool,
    size: u64,
    compressed: u64,
    method: CompressionMethod,
}

fn at(path: &str, message: String) -> Diagnostic {
    Diagnostic {
        file: PathBuf::from(if path.is_empty() { "(package)" } else { path }),
        line: None,
        message,
    }
}

/// An entry name for a diagnostic: as written when it is a plain ASCII
/// path, else quoted, `"` and `\` escaped with a backslash and every
/// other character outside printable ASCII written as `\u{…}`, so a
/// hostile name prints no control character and no bidi override can
/// reorder what is shown.
fn quoted(name: &str) -> String {
    let plain = name.trim_end_matches('/');
    let printable = name.bytes().all(|b| b.is_ascii_graphic() || b == b' ');
    if printable && raw_problem(plain).is_none() {
        return name.to_string();
    }
    let mut out = String::from("\"");
    for c in name.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_ascii_graphic() || c == ' ' => out.push(c),
            c => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
        }
    }
    out.push('"');
    out
}

/// Characters that change how text around them is shown without showing
/// themselves: bidi embeddings, overrides and isolates (U+202A–U+202E,
/// U+2066–U+2069), the bidi marks, zero-width characters, the soft hyphen
/// and the byte order mark. A name holding one can show as another name.
fn invisible(c: char) -> bool {
    matches!(
        c,
        '\u{ad}'
            | '\u{61c}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{e0000}'..='\u{e007f}'
    )
}

fn whole(message: String) -> Vec<Diagnostic> {
    vec![at("", message)]
}

fn capped(mut d: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let more = d.len().saturating_sub(MAX_DIAGNOSTICS);
    d.truncate(MAX_DIAGNOSTICS);
    if more > 0 {
        d.push(at("", format!("and {more} more problems")));
    }
    d
}

/// A course folder as the person sees it.
fn shown(folder: &str) -> String {
    if folder.is_empty() {
        "the top of the package".to_string()
    } else {
        format!("{folder}/")
    }
}

/// Why a raw entry name (a folder's trailing `/` removed) isn't a plain
/// relative path, if it isn't.
fn raw_problem(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        return Some("has an empty name");
    }
    if name.len() > MAX_NAME_BYTES {
        return Some("has a name that is too long");
    }
    if name.chars().any(char::is_control) {
        return Some("has a control character in its name");
    }
    if name.chars().any(invisible) {
        return Some("has an invisible formatting character (such as a bidi override) in its name");
    }
    if name.contains('\\') {
        return Some("contains a backslash");
    }
    if name.starts_with('/') {
        return Some("is an absolute path");
    }
    if name.contains(':') {
        return Some("contains `:` (a drive letter or a stream name)");
    }
    for part in name.split('/') {
        match part {
            "" => return Some("has an empty part"),
            "." | ".." => return Some("contains `.` or `..`"),
            _ => {}
        }
    }
    None
}

/// Every entry from the central directory, vetted (names, types,
/// encryption, methods, case clashes) without inflating anything.
fn entries(ar: &ZipArchive<Cursor<&[u8]>>) -> Result<Vec<Entry>, Vec<Diagnostic>> {
    let mut out = Vec::with_capacity(ar.len());
    let mut problems = Vec::new();
    for index in 0..ar.len() {
        let e = match ar.by_index_data(index) {
            Ok(e) => e,
            Err(e) => {
                problems.push(at("", format!("entry {index} can't be read: {e}")));
                continue;
            }
        };
        let raw = match e.name() {
            Ok(n) => n.into_owned(),
            Err(err) => {
                problems.push(at(
                    "",
                    format!("entry {index} has a name that can't be read: {err}"),
                ));
                continue;
            }
        };
        let dir = e.is_dir();
        let name = if dir {
            raw.strip_suffix('/').unwrap_or(&raw).to_string()
        } else {
            raw.clone()
        };
        let mut refuse = |m: &str| problems.push(at(&quoted(&raw), format!("this entry {m}")));
        if let Some(p) = raw_problem(&name) {
            refuse(p);
            continue;
        }
        if e.enclosed_name().is_none() {
            refuse("leaves the package");
            continue;
        }
        match e.unix_mode().map(|m| m & S_IFMT) {
            None | Some(0) => {}
            Some(S_IFLNK) => {
                refuse("is a symbolic link");
                continue;
            }
            Some(S_IFREG) if !dir => {}
            Some(S_IFDIR) if dir => {}
            Some(S_IFREG | S_IFDIR) => {
                refuse("is a file and a folder at once");
                continue;
            }
            Some(_) => {
                refuse("is neither a file nor a folder");
                continue;
            }
        }
        if e.encrypted() {
            refuse("is encrypted");
            continue;
        }
        let method = e.compression();
        if !matches!(
            method,
            CompressionMethod::Stored | CompressionMethod::Deflated
        ) {
            refuse(&format!(
                "uses the compression method {method}; only stored and deflate are accepted"
            ));
            continue;
        }
        if method == CompressionMethod::Stored && !dir && e.size() != e.compressed_size() {
            refuse("is stored but declares two different sizes");
            continue;
        }
        out.push(Entry {
            index,
            name,
            dir,
            size: e.size(),
            compressed: e.compressed_size(),
            method,
        });
    }
    if let Err(clash) = clashes(&out) {
        problems.push(clash);
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(capped(problems))
    }
}

/// A path twice, two paths differing only in case, or a file that is
/// also a folder (`a` and `a/b`). Folders count whether listed or implied
/// by a path below them.
fn clashes(entries: &[Entry]) -> Result<(), Diagnostic> {
    // Lower case -> the path as written, for files and for folders.
    let mut files: HashMap<String, &str> = HashMap::new();
    let mut dirs: HashMap<String, &str> = HashMap::new();
    let clash = |a: &str, b: &str, file_and_dir: bool| {
        at(
            &quoted(a),
            match (a == b, file_and_dir) {
                (true, false) => "this path is in the package twice".to_string(),
                (true, true) => "this path is both a file and a folder".to_string(),
                _ => format!(
                    "this path and {b:?} differ only in case, so they would be one on macOS"
                ),
            },
        )
    };
    for e in entries {
        // Every folder on the way, and the entry itself if it is one.
        let mut ends: Vec<usize> = e.name.match_indices('/').map(|(i, _)| i).collect();
        if e.dir {
            ends.push(e.name.len());
        }
        for end in ends {
            let path = &e.name[..end];
            let lower = path.to_lowercase();
            if let Some(f) = files.get(&lower) {
                return Err(clash(path, f, true));
            }
            match dirs.get(&lower) {
                Some(d) if *d != path => return Err(clash(path, d, false)),
                Some(_) => {}
                None => {
                    dirs.insert(lower, path);
                }
            }
        }
        if !e.dir {
            let lower = e.name.to_lowercase();
            if let Some(other) = files.get(&lower) {
                return Err(clash(&e.name, other, false));
            }
            if let Some(other) = dirs.get(&lower) {
                return Err(clash(&e.name, other, true));
            }
            files.insert(lower, &e.name);
        }
    }
    Ok(())
}

/// One course folder's files, as entry indexes, before reading.
struct CoursePlan {
    folder: String,
    files: Vec<(String, usize)>,
    skipped: Vec<String>,
}

struct Plan {
    courses: Vec<CoursePlan>,
    skipped: Vec<String>,
}

/// Finder's AppleDouble tree, `__MACOSX/` at the top.
fn in_macosx(name: &str) -> bool {
    name == "__MACOSX" || name.starts_with("__MACOSX/")
}

/// Finder's metadata: `__MACOSX/` and `.DS_Store` anywhere.
fn finder_noise(name: &str) -> bool {
    in_macosx(name) || name.rsplit('/').next() == Some(".DS_Store")
}

/// Which entries are which course's files, which are skipped, and the
/// declared-size caps on the files kept.
fn place(entries: &[Entry], base: &str) -> Result<Plan, Vec<Diagnostic>> {
    let mut skipped = Vec::new();
    if entries.iter().any(|e| in_macosx(&e.name)) {
        skipped.push("__MACOSX/".to_string());
    }
    let kept: Vec<&Entry> = entries
        .iter()
        .filter(|e| {
            if finder_noise(&e.name) {
                if !e.dir && !in_macosx(&e.name) {
                    skipped.push(e.name.clone());
                }
                false
            } else {
                true
            }
        })
        .collect();
    // One wrapper folder: every entry under the same top folder, and no
    // `module.toml` at the very top.
    let tops: HashSet<&str> = kept
        .iter()
        .map(|e| e.name.split('/').next().unwrap_or(""))
        .collect();
    let wrapper = match tops.iter().next() {
        Some(top)
            if tops.len() == 1
                && kept
                    .iter()
                    .any(|e| e.name.starts_with(&format!("{top}/")) || e.dir) =>
        {
            Some(top.to_string())
        }
        _ => None,
    };
    // `rel`: the name with the wrapper and `base` taken off, `None` outside them.
    let prefix = match (&wrapper, base) {
        (Some(w), "") => format!("{w}/"),
        (Some(w), b) => format!("{w}/{b}/"),
        (None, "") => String::new(),
        (None, b) => format!("{b}/"),
    };
    let rel = |name: &str| -> Option<String> {
        if prefix.is_empty() {
            Some(name.to_string())
        } else {
            name.strip_prefix(&prefix).map(str::to_string)
        }
    };
    // Course folders, relative: "" (the top), "<x>" or "modules/<x>".
    let mut folders: Vec<String> = Vec::new();
    for e in kept.iter().filter(|e| !e.dir && rel(&e.name).is_some()) {
        let r = rel(&e.name).unwrap_or_default();
        let folder = match r.rsplit_once('/') {
            None if r == "module.toml" => Some(String::new()),
            Some((f, "module.toml")) => {
                let parts: Vec<&str> = f.split('/').collect();
                let hidden = parts.iter().any(|p| p.starts_with('.'));
                match parts.as_slice() {
                    _ if hidden => None,
                    [_] => Some(f.to_string()),
                    ["modules", _] => Some(f.to_string()),
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some(f) = folder {
            folders.push(f);
        }
    }
    // A course at the top is the whole package, and a folder inside a
    // course (`modules/x` when `modules` holds a module.toml) is part of it.
    folders.sort();
    let all = folders.clone();
    folders.retain(|f| {
        !all.iter()
            .any(|g| g != f && (g.is_empty() || f.starts_with(&format!("{g}/"))))
    });
    if folders.is_empty() {
        return Err(whole(format!(
            "the package holds no course: no module.toml at {}, in a folder there, or in a folder under modules/",
            if base.is_empty() {
                "its top".to_string()
            } else {
                format!("{base}/")
            }
        )));
    }
    let mut courses: Vec<CoursePlan> = folders
        .iter()
        .map(|f| CoursePlan {
            folder: format!("{prefix}{f}").trim_end_matches('/').to_string(),
            files: Vec::new(),
            skipped: Vec::new(),
        })
        .collect();
    let mut problems = Vec::new();
    let (mut count, mut total) = (0usize, 0u64);
    // Each course's own count and declared bytes, for the per-course caps.
    let mut per_course = vec![(0usize, 0u64); courses.len()];
    for e in kept.iter().filter(|e| !e.dir) {
        let course = rel(&e.name).and_then(|r| {
            folders
                .iter()
                .position(|f| f.is_empty() || r.starts_with(&format!("{f}/")))
                .map(|i| {
                    let inner = if folders[i].is_empty() {
                        r.clone()
                    } else {
                        r[folders[i].len() + 1..].to_string()
                    };
                    (i, inner)
                })
        });
        let Some((i, inner)) = course else {
            skipped.push(e.name.clone());
            continue;
        };
        let hidden = inner
            .split('/')
            .any(|p| p.starts_with('.') || p == "__pycache__");
        if hidden && !crate::sync::bundle::is_solution_removed_list(&inner) {
            courses[i].skipped.push(e.name.clone());
            continue;
        }
        // macOS folds case (İ/i, ß/SS…) and normalises Unicode (NFC/NFD
        // `é`) when it compares names; ASCII names can only meet there by
        // ASCII case, which `clashes` refuses.
        if !inner.is_ascii() {
            problems.push(at(
                &quoted(&e.name),
                "this course file's path has a character outside ASCII; course file paths must be plain ASCII, so no two of them can be one file on a Mac".to_string(),
            ));
            continue;
        }
        if e.size > MAX_FILE_BYTES as u64 {
            problems.push(at(
                &quoted(&e.name),
                format!(
                    "this file is over {} MB, the most a course file can be",
                    MAX_FILE_BYTES / (1024 * 1024)
                ),
            ));
        }
        if e.method == CompressionMethod::Deflated
            && e.size > RATIO_FLOOR_BYTES
            && e.size > e.compressed.saturating_mul(MAX_RATIO)
        {
            problems.push(at(
                &quoted(&e.name),
                format!(
                    "this file expands more than {MAX_RATIO} times, more than a course file may"
                ),
            ));
        }
        count += 1;
        total = total.saturating_add(e.size);
        per_course[i].0 += 1;
        per_course[i].1 = per_course[i].1.saturating_add(e.size);
        courses[i].files.push((inner, e.index));
    }
    for (c, (n, bytes)) in courses.iter().zip(&per_course) {
        let name = shown(&c.folder);
        if *n > MAX_FILES {
            problems.push(at(
                "",
                format!("{name} has more than {MAX_FILES} course files"),
            ));
        }
        if *bytes > MAX_BUNDLE_BYTES as u64 {
            problems.push(at(
                "",
                format!(
                    "{name}'s course files come to more than {} MB",
                    MAX_BUNDLE_BYTES / (1024 * 1024)
                ),
            ));
        }
    }
    if count > MAX_PACKAGE_FILES {
        problems.push(at(
            "",
            format!("the package has more than {MAX_PACKAGE_FILES} course files"),
        ));
    }
    if total > MAX_PACKAGE_CONTENT_BYTES as u64 {
        problems.push(at(
            "",
            format!(
                "the package's course files come to more than {} MB",
                MAX_PACKAGE_CONTENT_BYTES / (1024 * 1024)
            ),
        ));
    }
    if !problems.is_empty() {
        return Err(capped(problems));
    }
    Ok(Plan { courses, skipped })
}

/// Inflates one entry, refusing it unless it holds exactly its declared
/// size (already held to the caps) and its CRC matches. The crate checks
/// the CRC once an entry is read to its end, and doesn't check a deflated
/// entry that ends short of its declared size: that is checked here.
fn read_entry(ar: &mut ZipArchive<Cursor<&[u8]>>, e: &Entry) -> Result<Vec<u8>, Diagnostic> {
    let fail = |m: String| at(&quoted(&e.name), m);
    let mut f = ar
        .by_index(e.index)
        .map_err(|err| fail(format!("this file can't be read: {err}")))?;
    // Capped one byte past the declared size, so an overrun shows.
    let mut buf = Vec::with_capacity(e.size as usize);
    (&mut f)
        .take(e.size + 1)
        .read_to_end(&mut buf)
        .map_err(|err| fail(format!("this file can't be read: {err}")))?;
    if buf.len() as u64 != e.size {
        return Err(fail(format!(
            "this file holds {} bytes but the package says {}",
            buf.len(),
            e.size
        )));
    }
    Ok(buf)
}

#[derive(Deserialize)]
struct Head {
    id: String,
    version: String,
}

/// The `id` and `version` a course's `module.toml` gives.
fn head(b: &Bundle) -> Result<(String, String), Diagnostic> {
    let path = if b.folder.is_empty() {
        "module.toml".to_string()
    } else {
        format!("{}/module.toml", b.folder)
    };
    let Some((_, bytes)) = b.files.iter().find(|(p, _)| p == "module.toml") else {
        return Err(at(
            &path,
            format!("{} has no module.toml", shown(&b.folder)),
        ));
    };
    let text =
        std::str::from_utf8(bytes).map_err(|_| at(&path, format!("{path} isn't UTF-8 text")))?;
    let h: Head = toml::from_str(text).map_err(|e| {
        at(
            &path,
            format!("{path} has no readable id and version: {}", e.message()),
        )
    })?;
    Ok((h.id, h.version))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_names_must_be_plain_and_relative() {
        for bad in [
            "",
            "/abs.txt",
            "\\abs.txt",
            "C:\\x",
            "C:x",
            "a\\b",
            "../x",
            "a/../../x",
            "a/./b",
            "a//b",
            "a\0b",
            "a\nb",
        ] {
            assert!(raw_problem(bad).is_some(), "{bad:?}");
        }
        for good in [
            "a",
            "a/b.md",
            ".github/x.yml",
            "_lib/check.py",
            "a b/c-d_e.f",
        ] {
            assert_eq!(raw_problem(good), None, "{good:?}");
        }
    }
}
