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
pub(crate) fn is_solution_removed_list(path: &str) -> bool {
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

/// Checks one file's path against the bundle's path rules and the paths
/// seen so far (case-insensitively, as macOS folders are: `A.md` would
/// overwrite `a.md`).
fn check_path(seen: &mut HashSet<String>, path: &str) -> Result<(), String> {
    if let Some(p) = path_problem(path) {
        return Err(format!("the path {path:?} {p}"));
    }
    if !seen.insert(path.to_lowercase()) {
        return Err(format!("the path {path:?} is in the bundle twice"));
    }
    Ok(())
}

/// Counts one decoded file against the per-file and total caps.
fn check_size(total: &mut usize, path: &str, len: usize) -> Result<(), String> {
    if len > MAX_FILE_BYTES {
        return Err(format!("{path} is over the size limit"));
    }
    *total += len;
    if *total > MAX_BUNDLE_BYTES {
        return Err(format!(
            "the bundle is over {} MB",
            MAX_BUNDLE_BYTES / (1024 * 1024)
        ));
    }
    Ok(())
}

/// The checks on the whole set of paths: a file can't also be a folder
/// (`a` and `a/b`), and there is a `module.toml`.
fn check_layout<'a>(
    seen: &HashSet<String>,
    paths: impl Iterator<Item = &'a str>,
) -> Result<(), String> {
    let mut has_toml = false;
    for path in paths {
        has_toml |= path == "module.toml";
        let lower = path.to_lowercase();
        let mut at = 0;
        while let Some(i) = lower[at..].find('/') {
            if seen.contains(&lower[..at + i]) {
                return Err(format!("{path} is inside a path that is also a file"));
            }
            at += i + 1;
        }
    }
    if !has_toml {
        return Err("the bundle has no module.toml".to_string());
    }
    Ok(())
}

/// The checks [`decode`] makes, on files that are already decoded: the
/// file count, every path, case clashes, the size caps and `module.toml`.
pub(crate) fn check_files(files: &[(String, Vec<u8>)]) -> Result<(), String> {
    if files.len() > MAX_FILES {
        return Err(format!("the bundle has more than {MAX_FILES} files"));
    }
    let mut seen: HashSet<String> = HashSet::new();
    let mut total = 0usize;
    for (path, bytes) in files {
        check_path(&mut seen, path)?;
        check_size(&mut total, path, bytes.len())?;
    }
    check_layout(&seen, files.iter().map(|(p, _)| p.as_str()))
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
        check_path(&mut seen, &f.path)?;
        // Checked before decoding, so a huge string is never decoded.
        if f.data_b64.len() > MAX_FILE_BYTES.div_ceil(3) * 4 {
            return Err(format!("{} is over the size limit", f.path));
        }
        let bytes =
            base64::decode(&f.data_b64).ok_or_else(|| format!("{} isn't valid base64", f.path))?;
        check_size(&mut total, &f.path, bytes.len())?;
        out.push((f.path.clone(), bytes));
    }
    check_layout(&seen, out.iter().map(|(p, _)| p.as_str()))?;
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

/// One diagnostic about the module `name` (`<id>@<version>`) as a whole.
fn refusal(name: &str, message: String) -> Vec<Diagnostic> {
    vec![Diagnostic {
        file: PathBuf::from(name),
        line: None,
        message,
    }]
}

/// Why `id` and `version` can't name an installed module, if they can't.
fn name_problem(id: &str, version: &str) -> Option<String> {
    if !is_identifier(id) {
        return Some(format!(
            "module id {id:?} must use only letters, digits, `_` and `-`"
        ));
    }
    if parse_version(version).is_none() {
        return Some(format!("version {version:?} must be MAJOR.MINOR.PATCH"));
    }
    None
}

/// Makes `root` a real folder with `mode` if it isn't one yet (never
/// through a link: the caller joined it with `safe_join_existing`).
pub(crate) fn ensure_dir(root: &Path, mode: u32) -> Result<(), String> {
    match fs::symlink_metadata(root) {
        Ok(m) if m.is_dir() => Ok(()),
        Ok(_) => Err(format!("{} is not a folder", root.display())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let mut b = fs::DirBuilder::new();
            #[cfg(unix)]
            std::os::unix::fs::DirBuilderExt::mode(&mut b, mode);
            #[cfg(not(unix))]
            let _ = mode;
            b.create(root)
                .map_err(|e| format!("cannot create {}: {e}", root.display()))
        }
        Err(e) => Err(format!("cannot check {}: {e}", root.display())),
    }
}

/// A module unpacked into a staging folder, loaded and checked statically,
/// and not yet anywhere the app loads from. [`commit`](Self::commit) moves
/// it into place; dropping it removes the folder, so a failed or abandoned
/// install leaves nothing behind (a crash leaves a `.staging-*` folder,
/// swept once it is [`crate::module::STALE_STAGING`] old).
#[derive(Debug)]
pub struct Staged {
    /// `<id>@<version>`, for diagnostics.
    name: String,
    path: PathBuf,
    module: Module,
    committed: bool,
    /// Keeps the sweep off the folder while this lives (dropped after
    /// [`Drop`] has removed it, or once [`Staged::commit`] has moved it).
    _held: Held,
}

/// The `.staging-*` folders an install in this process holds, by name
/// (each has its own UUID): [`crate::module::sweep_stale_staging`] never
/// removes one, however long its vetting takes.
static HELD: std::sync::Mutex<Vec<std::ffi::OsString>> = std::sync::Mutex::new(Vec::new());

fn held() -> std::sync::MutexGuard<'static, Vec<std::ffi::OsString>> {
    HELD.lock().unwrap_or_else(|e| e.into_inner())
}

/// One folder in [`HELD`], for as long as this lives.
#[derive(Debug)]
struct Held(std::ffi::OsString);

impl Held {
    fn new(path: &Path) -> Self {
        let name = path.file_name().unwrap_or_default().to_os_string();
        held().push(name.clone());
        Held(name)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut h = held();
        if let Some(i) = h.iter().position(|n| *n == self.0) {
            h.swap_remove(i);
        }
    }
}

/// Whether a live install holds the staging folder `path`.
pub(crate) fn is_held(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|n| held().iter().any(|h| h == n))
}

impl Staged {
    /// The staging folder: what vetting checks.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The module as loaded from the staging folder.
    pub fn module(&self) -> &Module {
        &self.module
    }

    /// Renames the staging folder to `target`, which must not exist (a
    /// version is never overwritten), and returns `target`. On failure the
    /// staging folder is removed.
    pub fn commit(mut self, target: &Path) -> Result<PathBuf, Vec<Diagnostic>> {
        if fs::symlink_metadata(target).is_ok() {
            return Err(refusal(
                &self.name,
                format!("{} is already installed", self.name),
            ));
        }
        fs::rename(&self.path, target).map_err(|e| {
            refusal(
                &self.name,
                format!("cannot move {} into place: {e}", self.name),
            )
        })?;
        self.committed = true;
        Ok(target.to_path_buf())
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        if !self.committed {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

/// Stages `id@version` from already-decoded `files` under `root`, which
/// must be an existing real folder: the checks [`decode`] makes (paths,
/// case clashes, caps, `module.toml`), then an unpack into
/// `root/.staging-<uuid>/` through `safe_join_existing`, a load, the id and
/// version check, and `static_problems` (front matter, starter files
/// present, `CheckSpec::problems`, images and answers solutions). No
/// check, starter, solution or helper script is run. On failure the folder
/// is removed again and the problems come back, naming files by their
/// place in the module (`<id>@<version>/<path>`).
pub fn stage_into(
    root: &Path,
    id: &str,
    version: &str,
    files: &[(String, Vec<u8>)],
) -> Result<Staged, Vec<Diagnostic>> {
    let name = format!("{id}@{version}");
    if let Some(why) = name_problem(id, version) {
        return Err(refusal(&name, why));
    }
    check_files(files).map_err(|m| refusal(&name, m))?;
    stage_checked(root, id, version, files)
}

/// [`stage_into`] for `files` that already passed its name and file
/// checks (`install` made them while decoding).
fn stage_checked(
    root: &Path,
    id: &str,
    version: &str,
    files: &[(String, Vec<u8>)],
) -> Result<Staged, Vec<Diagnostic>> {
    let name = format!("{id}@{version}");
    let refuse = |message: String| refusal(&name, message);
    let path = root.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    // Held before it exists, so no sweep ever sees it unheld.
    let hold = Held::new(&path);
    make_dir(&path).map_err(|e| refuse(format!("cannot create a staging folder: {e}")))?;
    let checked = (|| {
        unpack(&path, files).map_err(refuse)?;
        let m = load_module(&path)?;
        if m.id != id || m.version != version {
            return Err(refuse(format!(
                "the bundle says {name} but its module.toml says {}@{}",
                m.id, m.version
            )));
        }
        let problems = crate::validate::static_problems(&m);
        if !problems.is_empty() {
            return Err(problems);
        }
        Ok(m)
    })();
    match checked {
        Ok(module) => Ok(Staged {
            name,
            path,
            module,
            committed: false,
            _held: hold,
        }),
        Err(diags) => {
            let _ = fs::remove_dir_all(&path);
            // Name files by their place in the bundle, not the staging folder.
            Err(diags
                .into_iter()
                .map(|d| Diagnostic {
                    file: d
                        .file
                        .strip_prefix(&path)
                        .map(|rel| Path::new(&name).join(rel))
                        .unwrap_or(d.file),
                    ..d
                })
                .collect())
        }
    }
}

/// Installs a bundle into `{data_dir}/modules/<id>@<version>/` and returns
/// that folder: [`stage_into`] `{data_dir}/modules`, then
/// [`Staged::commit`]. No check, starter, solution or helper script from
/// it is ever run. A bundle that fails is removed again and its problems
/// come back; one already installed at that version is refused, never
/// overwritten. Other versions of the module stay as they are.
pub fn install(data_dir: &Path, b: &Bundle) -> Result<PathBuf, Vec<Diagnostic>> {
    let name = format!("{}@{}", b.id, b.version);
    let refuse = |message: String| refusal(&name, message);
    if let Some(why) = name_problem(&b.id, &b.version) {
        return Err(refuse(why));
    }
    let files = decode(b).map_err(refuse)?;

    // `{data}/modules` itself may not be a link; nor may the new folder.
    let root = safe_join_existing(data_dir, "modules").map_err(refuse)?;
    debug_assert_eq!(root, downloads_dir(data_dir));
    ensure_dir(&root, 0o755).map_err(refuse)?;
    let target = safe_join_existing(&root, &name).map_err(refuse)?;
    if fs::symlink_metadata(&target).is_ok() {
        return Err(refuse(format!("{name} is already installed")));
    }
    // Installed meanwhile by another download: `commit` keeps that one.
    stage_checked(&root, &b.id, &b.version, &files)?.commit(&target)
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
