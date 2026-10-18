//! Module download (design §3.4): a module folder as one JSON bundle,
//! `{id, version, files: [{path, data_b64}]}`, and installing one into
//! the local app's `{data}/modules/<id>@<version>/`.
//!
//! A bundle comes from a server, so `install` treats it as hostile: every
//! path is a plain relative path (no `..`, no root, no backslash, no
//! dotfile but a solution's `.removed` list, no symlink on the way), no two paths clash (case-insensitively,
//! as on macOS), sizes are capped before and after decoding, files are
//! written owner-writable and never executable, and nothing in it is run.
//! The module is unpacked into a staging folder, loaded and checked
//! statically there, and only then renamed into place.

use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::check::files::safe_join_existing;
use crate::diag::Diagnostic;
use crate::module::{downloads_dir, is_identifier, load_module, parse_version, Module};
use crate::theme::base64;
use crate::validate::REMOVED_FILE;

/// The most file content (decoded) one bundle carries.
pub const MAX_BUNDLE_BYTES: usize = 20 * 1024 * 1024;
/// The largest single file in a bundle.
pub const MAX_FILE_BYTES: usize = 5 * 1024 * 1024;
/// The most files in a bundle.
pub const MAX_FILES: usize = 2000;
/// The longest path in a bundle, in bytes.
pub const MAX_PATH_BYTES: usize = 255;
/// The largest bundle JSON: base64 grows content by 4/3, plus each file's
/// path and JSON punctuation. The local app reads a download with this
/// cap instead of the sync client's usual 4 MB.
pub const MAX_WIRE_BYTES: usize =
    MAX_BUNDLE_BYTES / 3 * 4 + 4 + MAX_FILES * (MAX_PATH_BYTES + 40) + 4096;

// The wire cap covers a full bundle and stays well under 32 MB.
const _: () =
    assert!(MAX_WIRE_BYTES > MAX_BUNDLE_BYTES / 3 * 4 && MAX_WIRE_BYTES < 32 * 1024 * 1024);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bundle {
    pub id: String,
    pub version: String,
    pub files: Vec<BundleFile>,
}

/// One file: its `/`-separated path inside the module folder and its bytes.
/// There is no mode: installed files are never executable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BundleFile {
    pub path: String,
    pub data_b64: String,
}

#[derive(Debug)]
pub enum BuildError {
    /// Over a cap, or a file whose path can't travel in a bundle.
    Refused(String),
    Io(io::Error),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::Refused(m) => f.write_str(m),
            BuildError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for BuildError {}

impl From<io::Error> for BuildError {
    fn from(e: io::Error) -> Self {
        BuildError::Io(e)
    }
}

/// Whether `path` is a lesson solution's `.removed` list
/// (`solutions/<chapter>/<lesson>/.removed`, AUTHORING §9): the one dotfile
/// a bundle carries, because without it a solution that deletes a starter
/// file fails once downloaded. Install checks it as `validate` does
/// (`static_problems`), and it is only ever read.
fn is_solution_removed_list(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() == 4 && parts[0] == "solutions" && parts[3] == REMOVED_FILE
}

/// Why a bundle path is refused, or `None` for a plain relative path.
fn path_problem(path: &str) -> Option<&'static str> {
    if path.is_empty() || path.len() > MAX_PATH_BYTES {
        return Some("is empty or too long");
    }
    if path.contains('\\') {
        return Some("contains a backslash");
    }
    if path.starts_with('/') {
        return Some("is absolute");
    }
    if path.chars().any(char::is_control) || path.contains(':') {
        return Some("contains a character a module path can't");
    }
    let solution_list = is_solution_removed_list(path);
    let parts: Vec<&str> = path.split('/').collect();
    for (i, part) in parts.iter().enumerate() {
        match *part {
            "" => return Some("has an empty part"),
            "." | ".." => return Some("contains `.` or `..`"),
            p if p == REMOVED_FILE && solution_list && i == parts.len() - 1 => {}
            p if p.starts_with('.') => return Some("names a dotfile"),
            "__pycache__" => return Some("names __pycache__"),
            _ => {}
        }
    }
    None
}

/// The files a bundle of `m` carries, as `(path, file, size)` in path
/// order: everything in the module folder except dotfiles (a solution's
/// `.removed` list is the one exception), `__pycache__/`
/// and anything that isn't a plain file or folder (a symlink is never
/// followed).
pub fn files(m: &Module) -> Result<Vec<(String, PathBuf, u64)>, BuildError> {
    let mut out = Vec::new();
    walk(&m.root, "", &mut out)?;
    out.sort();
    Ok(out)
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf, u64)>) -> Result<(), BuildError> {
    for e in fs::read_dir(dir)? {
        let e = e?;
        let name = e.file_name();
        let Some(name) = name.to_str() else {
            return Err(BuildError::Refused(format!(
                "{} has a name that isn't UTF-8",
                e.path().display()
            )));
        };
        let rel = format!("{prefix}{name}");
        // `DirEntry::file_type` doesn't follow links.
        let t = e.file_type()?;
        let kept_dotfile = t.is_file() && is_solution_removed_list(&rel);
        if (name.starts_with('.') && !kept_dotfile) || name == "__pycache__" {
            continue;
        }
        if t.is_dir() {
            walk(&e.path(), &format!("{rel}/"), out)?;
        } else if t.is_file() {
            if let Some(p) = path_problem(&rel) {
                return Err(BuildError::Refused(format!("{rel} {p}")));
            }
            out.push((rel, e.path(), e.metadata()?.len()));
        }
    }
    Ok(())
}

/// The bundle's content size in bytes (what [`MAX_BUNDLE_BYTES`] caps).
pub fn size(m: &Module) -> Result<u64, BuildError> {
    Ok(files(m)?.iter().map(|(_, _, n)| n).sum())
}

/// The bundle of a loaded module, refused over the caps.
pub fn build(m: &Module) -> Result<Bundle, BuildError> {
    let list = files(m)?;
    if list.len() > MAX_FILES {
        return Err(BuildError::Refused(format!(
            "{} has more than {MAX_FILES} files to download",
            m.id
        )));
    }
    let mut total = 0usize;
    let mut out = Vec::with_capacity(list.len());
    for (path, file, _) in list {
        let bytes = fs::read(&file)?;
        if bytes.len() > MAX_FILE_BYTES {
            return Err(BuildError::Refused(format!(
                "{path} is over {} MB, the most a downloaded file can be",
                MAX_FILE_BYTES / (1024 * 1024)
            )));
        }
        total += bytes.len();
        if total > MAX_BUNDLE_BYTES {
            return Err(BuildError::Refused(format!(
                "{} is over {} MB, the most a download can be",
                m.id,
                MAX_BUNDLE_BYTES / (1024 * 1024)
            )));
        }
        out.push(BundleFile {
            path,
            data_b64: base64::encode(&bytes),
        });
    }
    Ok(Bundle {
        id: m.id.clone(),
        version: m.version.clone(),
        files: out,
    })
}

/// The bundle's files decoded and checked, or the problem.
fn decode(b: &Bundle) -> Result<Vec<(String, Vec<u8>)>, String> {
    if b.files.len() > MAX_FILES {
        return Err(format!("the bundle has more than {MAX_FILES} files"));
    }
    let mut seen: HashSet<String> = HashSet::new();
    let mut total = 0usize;
    let mut out = Vec::with_capacity(b.files.len());
    for f in &b.files {
        if let Some(p) = path_problem(&f.path) {
            return Err(format!("the path {:?} {p}", f.path));
        }
        // Case-insensitive, as macOS folders are: `A.md` would overwrite `a.md`.
        if !seen.insert(f.path.to_lowercase()) {
            return Err(format!("the path {:?} is in the bundle twice", f.path));
        }
        // Checked before decoding, so a huge string is never decoded.
        if f.data_b64.len() > MAX_FILE_BYTES.div_ceil(3) * 4 {
            return Err(format!("{} is over the size limit", f.path));
        }
        let bytes =
            base64::decode(&f.data_b64).ok_or_else(|| format!("{} isn't valid base64", f.path))?;
        if bytes.len() > MAX_FILE_BYTES {
            return Err(format!("{} is over the size limit", f.path));
        }
        total += bytes.len();
        if total > MAX_BUNDLE_BYTES {
            return Err(format!(
                "the bundle is over {} MB",
                MAX_BUNDLE_BYTES / (1024 * 1024)
            ));
        }
        out.push((f.path.clone(), bytes));
    }
    // A file can't also be a folder: `a` and `a/b`.
    for (path, _) in &out {
        let lower = path.to_lowercase();
        let mut at = 0;
        while let Some(i) = lower[at..].find('/') {
            if seen.contains(&lower[..at + i]) {
                return Err(format!("{path} is inside a path that is also a file"));
            }
            at += i + 1;
        }
    }
    if !out.iter().any(|(p, _)| p == "module.toml") {
        return Err("the bundle has no module.toml".to_string());
    }
    Ok(out)
}

/// A new folder, owner-writable and not world-writable.
fn make_dir(path: &Path) -> io::Result<()> {
    let mut b = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o755);
    b.create(path)
}

/// Writes a new file (never over an existing one or through a link),
/// readable and never executable.
fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut o = fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o644);
    let mut f = o.open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

/// Unpacks `files` into `staging`, which must be new and empty, creating
/// folders as it goes. Every path is joined with `safe_join_existing` on
/// `staging`, so nothing below it can be a link.
fn unpack(staging: &Path, files: &[(String, Vec<u8>)]) -> Result<(), String> {
    for (path, bytes) in files {
        let mut so_far = String::new();
        let parts: Vec<&str> = path.split('/').collect();
        for dir in &parts[..parts.len() - 1] {
            if !so_far.is_empty() {
                so_far.push('/');
            }
            so_far.push_str(dir);
            let d = safe_join_existing(staging, &so_far)?;
            match fs::symlink_metadata(&d) {
                Ok(m) if m.is_dir() => {}
                Ok(_) => return Err(format!("{so_far} is not a folder")),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    make_dir(&d).map_err(|e| format!("cannot create {so_far}: {e}"))?
                }
                Err(e) => return Err(format!("cannot check {so_far}: {e}")),
            }
        }
        let dest = safe_join_existing(staging, path)?;
        write_new(&dest, bytes).map_err(|e| format!("cannot write {path}: {e}"))?;
    }
    Ok(())
}

/// Installs a bundle into `{data_dir}/modules/<id>@<version>/` and returns
/// that folder. It is unpacked into `{data_dir}/modules/.staging-<uuid>/`,
/// loaded, and checked statically (front matter, starter files present,
/// `CheckSpec::problems`, images and answers solutions); no check,
/// starter, solution or helper script from it is ever run. A bundle that
/// fails is removed again and its problems come back; one already
/// installed at that version is refused, never overwritten. Other
/// versions of the module stay as they are.
pub fn install(data_dir: &Path, b: &Bundle) -> Result<PathBuf, Vec<Diagnostic>> {
    let name = format!("{}@{}", b.id, b.version);
    let refuse = |message: String| {
        vec![Diagnostic {
            file: PathBuf::from(&name),
            line: None,
            message,
        }]
    };
    if !is_identifier(&b.id) {
        return Err(refuse(format!(
            "module id {:?} must use only letters, digits, `_` and `-`",
            b.id
        )));
    }
    if parse_version(&b.version).is_none() {
        return Err(refuse(format!(
            "version {:?} must be MAJOR.MINOR.PATCH",
            b.version
        )));
    }
    let files = decode(b).map_err(refuse)?;

    // `{data}/modules` itself may not be a link; nor may the new folder.
    let root = safe_join_existing(data_dir, "modules").map_err(refuse)?;
    debug_assert_eq!(root, downloads_dir(data_dir));
    match fs::symlink_metadata(&root) {
        Ok(m) if m.is_dir() => {}
        Ok(_) => return Err(refuse(format!("{} is not a folder", root.display()))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            make_dir(&root).map_err(|e| refuse(format!("cannot create {}: {e}", root.display())))?
        }
        Err(e) => return Err(refuse(format!("cannot check {}: {e}", root.display()))),
    }
    let target = safe_join_existing(&root, &name).map_err(refuse)?;
    let taken = || fs::symlink_metadata(&target).is_ok();
    if taken() {
        return Err(refuse(format!("{name} is already installed")));
    }

    let staging = root.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    make_dir(&staging).map_err(|e| refuse(format!("cannot create a staging folder: {e}")))?;
    let cleanup = || {
        let _ = fs::remove_dir_all(&staging);
    };
    let checked = (|| {
        unpack(&staging, &files).map_err(refuse)?;
        let m = load_module(&staging)?;
        if m.id != b.id || m.version != b.version {
            return Err(refuse(format!(
                "the bundle says {name} but its module.toml says {}@{}",
                m.id, m.version
            )));
        }
        let problems = crate::validate::static_problems(&m);
        if !problems.is_empty() {
            return Err(problems);
        }
        Ok(())
    })();
    if let Err(diags) = checked {
        cleanup();
        // Name files by their place in the bundle, not the staging folder.
        return Err(diags
            .into_iter()
            .map(|d| Diagnostic {
                file: d
                    .file
                    .strip_prefix(&staging)
                    .map(|rel| Path::new(&name).join(rel))
                    .unwrap_or(d.file),
                ..d
            })
            .collect());
    }
    // Installed meanwhile by another download: keep that one.
    if taken() {
        cleanup();
        return Err(refuse(format!("{name} is already installed")));
    }
    if let Err(e) = fs::rename(&staging, &target) {
        cleanup();
        return Err(refuse(format!("cannot move {name} into place: {e}")));
    }
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_must_be_plain_and_relative() {
        for bad in [
            "",
            "/etc/passwd",
            "../x",
            "a/../../x",
            "a\\b",
            "a//b",
            "./a",
            ".git/config",
            "a/.hidden",
            "__pycache__/x.pyc",
            "C:x",
            "a\nb",
        ] {
            assert!(path_problem(bad).is_some(), "{bad:?}");
        }
        for good in [
            "module.toml",
            "01-ch/01-l/lesson.md",
            "_lib/check.py",
            "a-b_c.d",
        ] {
            assert_eq!(path_problem(good), None, "{good:?}");
        }
        assert!(path_problem(&"a".repeat(MAX_PATH_BYTES + 1)).is_some());
    }

    #[test]
    fn only_a_solutions_removed_list_may_be_a_dotfile() {
        assert_eq!(path_problem("solutions/02-ch/04-mv/.removed"), None);
        for bad in [
            ".removed",
            "02-ch/04-mv/.removed",
            "solutions/.removed",
            "solutions/02-ch/.removed",
            "solutions/02-ch/04-mv/sub/.removed",
            "solutions/02-ch/04-mv/.removed/x",
            "solutions/02-ch/04-mv/.removed2",
            "solutions/02-ch/04-mv/.Removed",
            "solutions/.git/04-mv/.removed",
        ] {
            assert!(path_problem(bad).is_some(), "{bad:?}");
        }
    }
}
