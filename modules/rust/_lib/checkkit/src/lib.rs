//! The Rust course's check helpers. Every lesson's `check.rs` is a small Rust
//! program that uses this library; `main.rs` (the launcher) builds and runs it.
//!
//! A check never builds in the learner's working copy. It copies
//! `src/main.rs` into a scratch crate under the shared target folder
//! (`<work>/../.rust-target/trainer/`), so the working copy gets no
//! `Cargo.lock` or `target/` from a Check, and hidden tests can be added to
//! the learner's code without the learner seeing them.
//!
//! Problems are reported with [`fail`], one `{"fail": "..."}` line each, in
//! plain words. A check that printed no fail line passes.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

static FAILED: AtomicBool = AtomicBool::new(false);
static SLOT: AtomicUsize = AtomicUsize::new(0);

/// How long the learner's program may run before the check stops it.
pub const RUN_SECS: u64 = 4;
/// How long a build may take.
pub const BUILD_SECS: u64 = 50;
/// How long the hidden tests may run, all together.
pub const TEST_SECS: u64 = 6;

/// Escapes text for a JSON string.
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' | '\r' | '\t' => out.push(' '),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

/// Reports one problem to the learner.
pub fn fail(msg: &str) {
    FAILED.store(true, Ordering::SeqCst);
    println!("{{\"fail\": \"{}\"}}", json_escape(msg));
}

/// True once any problem was reported.
pub fn failed() -> bool {
    FAILED.load(Ordering::SeqCst)
}

/// The goal this run checks: the check's first argument, or "" without one.
pub fn goal() -> String {
    std::env::args().nth(1).unwrap_or_default()
}

/// Cuts text to `n` characters for a message, adding "…" when it was longer.
pub fn short(s: &str, n: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let cut: String = s.chars().take(n).collect();
        format!("{cut}…")
    }
}

// ---------------------------------------------------------------- source text

/// The source with comments and the insides of string and char literals
/// blanked out (each replaced by spaces, so positions and lines stay the
/// same). Use it to look for code: `.clone()` in a comment doesn't count.
pub fn code_only(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out: Vec<char> = b.clone();
    let mut i = 0;
    let blank = |out: &mut Vec<char>, j: usize| {
        if out[j] != '\n' {
            out[j] = ' ';
        }
    };
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < b.len() && b[i] != '\n' {
                blank(&mut out, i);
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    blank(&mut out, i);
                    blank(&mut out, i + 1);
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    blank(&mut out, i);
                    blank(&mut out, i + 1);
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    blank(&mut out, i);
                    i += 1;
                }
            }
        } else if c == 'r' && (next == Some('"') || next == Some('#')) && !ident_before(&b, i) {
            // A raw string: r"..." or r#"..."#.
            let mut j = i + 1;
            let mut hashes = 0;
            while j < b.len() && b[j] == '#' {
                hashes += 1;
                j += 1;
            }
            if j < b.len() && b[j] == '"' {
                j += 1;
                while j < b.len() {
                    if b[j] == '"' && (0..hashes).all(|h| b.get(j + 1 + h) == Some(&'#')) {
                        j += 1 + hashes;
                        break;
                    }
                    blank(&mut out, j);
                    j += 1;
                }
                i = j;
            } else {
                i += 1;
            }
        } else if c == '"' {
            i += 1;
            while i < b.len() && b[i] != '"' {
                if b[i] == '\\' && i + 1 < b.len() {
                    blank(&mut out, i);
                    i += 1;
                }
                blank(&mut out, i);
                i += 1;
            }
            i += 1;
        } else if c == '\'' {
            // A char literal ('a', '\n') or a lifetime ('a): only blank a
            // literal, which closes within a few characters.
            let close = if next == Some('\\') {
                (i + 3..(i + 12).min(b.len())).find(|&j| b[j] == '\'')
            } else if b.get(i + 2) == Some(&'\'') {
                Some(i + 2)
            } else {
                None
            };
            match close {
                Some(end) => {
                    for j in i + 1..end {
                        blank(&mut out, j);
                    }
                    i = end + 1;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    // A blanked character becomes as many spaces as it had bytes, so a byte
    // position in the result is the same position in `src`.
    b.iter()
        .zip(out)
        .map(|(&orig, o)| {
            if o == ' ' && orig != ' ' {
                " ".repeat(orig.len_utf8())
            } else {
                o.to_string()
            }
        })
        .collect()
}

fn ident_before(b: &[char], i: usize) -> bool {
    i > 0 && (b[i - 1].is_alphanumeric() || b[i - 1] == '_')
}

/// True when `needle` appears in the code, outside comments and strings.
pub fn has_code(src: &str, needle: &str) -> bool {
    code_only(src).contains(needle)
}

/// How many times `needle` appears in the code, outside comments and strings.
pub fn count_code(src: &str, needle: &str) -> usize {
    code_only(src).matches(needle).count()
}

/// Gives `let NAME = …;` a new value: the first line that declares `name`
/// with `let` (or `let mut`, with or without a type) has everything between
/// its `=` and its `;` replaced by `value`. `None` when there is no such line.
/// The line count never changes, so a compiler error keeps its line number.
pub fn set_let(src: &str, name: &str, value: &str) -> Option<String> {
    let code = code_only(src);
    let mut offset = 0;
    for (line, code_line) in src.split_inclusive('\n').zip(code.split_inclusive('\n')) {
        if let Some((eq, semi)) = let_value_span(code_line, name) {
            let mut out = String::with_capacity(src.len() + value.len());
            out.push_str(&src[..offset + eq + 1]);
            out.push(' ');
            out.push_str(value);
            out.push_str(&src[offset + semi..]);
            return Some(out);
        }
        offset += line.len();
    }
    None
}

/// The byte positions of `=` and of the `;` after it, in a code line that
/// declares `name` with `let` (anywhere on the line).
fn let_value_span(code_line: &str, name: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(found) = code_line[from..].find("let ") {
        let at = from + found;
        from = at + 4;
        let before = code_line[..at].chars().next_back();
        if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let rest = code_line[at + 4..].trim_start();
        let rest = rest
            .strip_prefix("mut ")
            .map(str::trim_start)
            .unwrap_or(rest);
        let Some(after) = rest.strip_prefix(name) else {
            continue;
        };
        if after.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let pos = code_line.len() - after.len();
        let Some(eq) = code_line[pos..].find('=').map(|e| e + pos) else {
            continue;
        };
        if code_line[eq + 1..].starts_with('=') {
            continue;
        }
        let Some(semi) = code_line[eq..].find(';').map(|e| e + eq) else {
            continue;
        };
        return Some((eq, semi));
    }
    None
}

// ---------------------------------------------------------------- running

/// What a program printed, and how it ended.
pub struct Ran {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
    /// The exit code, when the program ended by itself with one.
    pub code: Option<i32>,
    pub timed_out: bool,
    /// It printed more than [`OUTPUT_CAP`] bytes and was stopped.
    pub overflowed: bool,
}

impl Ran {
    /// The printed lines, with spaces at the ends of lines dropped and
    /// blank lines at the end left out.
    pub fn lines(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .stdout
            .lines()
            .map(|l| l.trim_end().to_string())
            .collect();
        while v.last().is_some_and(|l| l.is_empty()) {
            v.pop();
        }
        v
    }
}

/// The most a program may print on stdout or on stderr: past it, the check
/// stops the program and reports it ([`Ran::overflowed`]).
pub const OUTPUT_CAP: usize = 1 << 20;

/// Reads a pipe to its end, keeping the first [`OUTPUT_CAP`] bytes. It goes
/// on reading (and dropping) past the cap, so the program never meets a
/// closed pipe and dies of it before the check stops it; `over` is set once
/// the cap is passed.
fn read_capped(mut r: impl Read, over: &AtomicBool) -> Vec<u8> {
    let mut kept = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        match r.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let room = OUTPUT_CAP.saturating_sub(kept.len());
                kept.extend_from_slice(&buf[..n.min(room)]);
                if n > room {
                    over.store(true, Ordering::SeqCst);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    kept
}

/// Like [`read_capped`], but past the cap keeps the first and the last half
/// of [`OUTPUT_CAP`], joined by a line saying output was left out: a build's
/// last lines (cargo's `Executable` line, a late error) matter as much as
/// its first.
fn read_head_and_tail(mut r: impl Read, over: &AtomicBool) -> Vec<u8> {
    let half = OUTPUT_CAP / 2;
    let mut head = Vec::new();
    let mut tail: std::collections::VecDeque<u8> = std::collections::VecDeque::new();
    let mut buf = [0u8; 8192];
    loop {
        match r.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let mut chunk = &buf[..n];
                if head.len() < half {
                    let take = chunk.len().min(half - head.len());
                    head.extend_from_slice(&chunk[..take]);
                    chunk = &chunk[take..];
                }
                tail.extend(chunk.iter().copied());
                if tail.len() > half {
                    over.store(true, Ordering::SeqCst);
                    let extra = tail.len() - half;
                    tail.drain(..extra);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    if over.load(Ordering::SeqCst) {
        head.extend_from_slice(b"\n[output left out]\n");
    }
    head.extend(tail);
    head
}

/// Runs a program with empty stdin, stopping it after `secs` seconds, or
/// as soon as it has printed more than [`OUTPUT_CAP`] bytes.
pub fn run_limited(cmd: Command, secs: u64) -> std::io::Result<Ran> {
    run_capped(cmd, secs, true)
}

/// [`run_limited`], with `stop_when_over`: whether printing past
/// [`OUTPUT_CAP`] stops the program. A build isn't stopped: a compiler that
/// prints a flood of warnings may still succeed, and only the first
/// [`OUTPUT_CAP`] bytes are kept either way.
fn run_capped(mut cmd: Command, secs: u64, stop_when_over: bool) -> std::io::Result<Ran> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    let out = child.stdout.take().expect("piped stdout");
    let err = child.stderr.take().expect("piped stderr");
    let over = std::sync::Arc::new(AtomicBool::new(false));
    let (o1, o2) = (over.clone(), over.clone());
    let (t_out, t_err) = if stop_when_over {
        (
            std::thread::spawn(move || read_capped(out, &o1)),
            std::thread::spawn(move || read_capped(err, &o2)),
        )
    } else {
        (
            std::thread::spawn(move || read_head_and_tail(out, &o1)),
            std::thread::spawn(move || read_head_and_tail(err, &o2)),
        )
    };
    let start = Instant::now();
    let mut timed_out = false;
    let mut overflowed = false;
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break Some(s);
        }
        if stop_when_over && over.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            overflowed = true;
            break None;
        }
        if start.elapsed() > Duration::from_secs(secs) {
            let _ = child.kill();
            let _ = child.wait();
            timed_out = true;
            break None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let stdout = String::from_utf8_lossy(&t_out.join().unwrap_or_default()).into_owned();
    let stderr = String::from_utf8_lossy(&t_err.join().unwrap_or_default()).into_owned();
    Ok(Ran {
        stdout,
        stderr,
        success: status.is_some_and(|s| s.success()),
        code: status.and_then(|s| s.code()),
        timed_out,
        // A program that printed past the cap and then ended by itself
        // still printed too much.
        overflowed: overflowed || over.load(Ordering::SeqCst),
    })
}

/// The `[profile.dev]` every crate a Check builds uses, the launcher's
/// included (`_lib/checkkit/Cargo.toml` says the same), so the checkkit
/// library is built once for all of them. Without debug information or
/// incremental caches, a Check of every editor lesson leaves 72 MB in the
/// shared target folder instead of 563 MB (measured with cargo 1.90); the
/// course's crates are small enough that a rebuild stays about a second.
pub const PROFILE: &str = "[profile.dev]\ndebug = 0\nincremental = false\n";

/// What a check says about a program that printed past [`OUTPUT_CAP`].
pub const OVERFLOW_MESSAGE: &str =
    "your program printed more than 1 MB: is there a loop that never ends?";

/// The shared target folder: this program is `<target>/debug/<name>`.
pub fn target_root() -> PathBuf {
    let exe = std::env::current_exe().expect("the check knows where it is");
    exe.parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .expect("the check runs from a target folder")
}

/// The `cargo` that started this check (cargo sets `CARGO`), else `cargo`.
pub fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// Writes a file only when its text differs, so cargo's cache stays fresh.
pub fn write_if_changed(path: &Path, text: &str) -> std::io::Result<()> {
    if fs::read_to_string(path).ok().as_deref() == Some(text) {
        return Ok(());
    }
    if let Some(p) = path.parent() {
        fs::create_dir_all(p)?;
    }
    fs::write(path, text)
}

// ---------------------------------------------------------------- one at a time

/// How long a Check waits for another Check of the same lesson to finish.
pub const LOCK_WAIT_SECS: u64 = 45;
/// A lock older than this is left over from a Check that was stopped (the
/// app stops a Check after 60 s at most), so it is cleared.
pub const LOCK_STALE_SECS: u64 = 90;

/// Holds a lesson's lock file: while it lives, no other Check of the same
/// lesson runs, because the two would share the same scratch crates and
/// programs. The file is removed when the lock is dropped.
#[derive(Debug)]
pub struct LessonLock {
    path: PathBuf,
    /// What this holder wrote in the file, so it removes only its own lock.
    token: String,
}

impl LessonLock {
    /// Takes the lock at `path`, waiting up to `wait` for another holder
    /// and clearing a lock file older than `stale`. `Err` says why not.
    pub fn take(path: &Path, wait: Duration, stale: Duration) -> Result<LessonLock, String> {
        if let Some(p) = path.parent() {
            fs::create_dir_all(p)
                .map_err(|e| format!("the check couldn't set up its scratch folder: {e}"))?;
        }
        let start = Instant::now();
        loop {
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
            {
                Ok(mut f) => {
                    use std::io::Write;
                    let nanos = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_nanos());
                    let token = format!("{} {nanos}\n", std::process::id());
                    let _ = f.write_all(token.as_bytes());
                    return Ok(LessonLock {
                        path: path.to_path_buf(),
                        token,
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if is_stale(path, stale) && clear_stale(path, stale) {
                        continue;
                    }
                }
                // Windows refuses to open a file that is being deleted.
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {}
                Err(e) => return Err(format!("the check couldn't set up its scratch folder: {e}")),
            }
            if start.elapsed() >= wait {
                return Err(
                    "another Check of this lesson is still running: wait for it to finish, then press Check again"
                        .to_string(),
                );
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// Whether the file at `path` is older than `stale`. A file dated in the
/// future (the clock moved back) counts as stale too, or it would block
/// for ever. A file that is gone isn't stale.
fn is_stale(path: &Path, stale: Duration) -> bool {
    let modified = fs::metadata(path).and_then(|m| m.modified()).ok();
    modified.is_some_and(|t| t.elapsed().map_or(true, |a| a >= stale))
}

/// How long a stale lock's clearing may take before its guard file is
/// itself left over (a Check stopped while clearing).
const BREAKER_STALE: Duration = Duration::from_secs(10);

/// Clears the stale lock at `path`; true once it is gone. Two waiters can
/// both see the same stale lock: without a guard, the second could remove
/// the lock the first has just taken, and both would run. So the clearing
/// is done only while holding a guard file beside it, and the lock is
/// checked for staleness again under the guard. A gap remains between that
/// check and the removal (std has no file locks before Rust 1.89, and the
/// course supports cargo 1.70); closing it would take three Checks of one
/// lesson at the same moment.
fn clear_stale(path: &Path, stale: Duration) -> bool {
    let guard = path.with_extension("clearing");
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&guard)
    {
        Ok(_) => {
            if is_stale(path, stale) {
                let _ = fs::remove_file(path);
            }
            let gone = !path.exists();
            let _ = fs::remove_file(&guard);
            gone
        }
        Err(_) => {
            if is_stale(&guard, BREAKER_STALE) {
                let _ = fs::remove_file(&guard);
            }
            false
        }
    }
}

impl Drop for LessonLock {
    /// Removes the lock only if it is still this holder's: a Check that ran
    /// past the stale time may have had its lock cleared and taken by
    /// another, and must not remove that one.
    fn drop(&mut self) {
        if fs::read_to_string(&self.path).is_ok_and(|t| t == self.token) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// A TOML basic string holding a path, with `/` separators.
pub fn toml_path(p: &Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/");
    format!("\"{}\"", s.replace('"', "\\\""))
}

/// The first compiler error in cargo's output, as (line in src/main.rs,
/// message). Line 0 means the error points at no line there. Errors read
///
/// ```text
/// error[E0384]: cannot assign twice to immutable variable `x`
///  --> src/main.rs:3:5
/// ```
pub fn first_error(stderr: &str) -> Option<(usize, String)> {
    let lines: Vec<&str> = stderr.lines().collect();
    for (i, l) in lines.iter().enumerate() {
        let Some(msg) = l.strip_prefix("error") else {
            continue;
        };
        let m = tidy_error(msg);
        if m.starts_with("could not compile") || m.starts_with("aborting") {
            continue;
        }
        let line = lines
            .get(i + 1)
            .and_then(|n| n.split("--> ").nth(1))
            .and_then(|loc| {
                let loc = loc.trim().replace('\\', "/");
                loc.strip_prefix("src/main.rs:")
                    .and_then(|r| r.split(':').next())
                    .and_then(|n| n.parse().ok())
            })
            .unwrap_or(0);
        return Some((line, m));
    }
    None
}

/// True when cargo's output says the build failed for want of a linker (the
/// program that joins compiled code into a program file): `cc` on Linux and
/// macOS, Microsoft's `link.exe` on Windows. That's the computer's set-up,
/// not the learner's code.
pub fn linker_problem(stderr: &str) -> bool {
    stderr.lines().any(|l| {
        let l = l.trim();
        (l.starts_with("error: linker `") && l.contains("not found"))
            || (l.starts_with("error: linking with `link.exe`") && l.contains("failed"))
            || l.contains("link.exe` not found")
    })
}

/// What a check says when [`linker_problem`] is true.
pub const LINKER_MESSAGE: &str = "Rust can't find a linker on this computer: go back to Install Rust and follow its steps for your system";

/// "[E0384]: cannot assign …" becomes "cannot assign … (E0384)".
fn tidy_error(msg: &str) -> String {
    let msg = msg.trim();
    if let Some(rest) = msg.strip_prefix('[') {
        if let Some((code, text)) = rest.split_once("]:") {
            return format!("{} ({code})", text.trim());
        }
    }
    msg.trim_start_matches(':').trim().to_string()
}

/// The message and line of a panic in `stderr`, in either of the two forms
/// Rust has printed (`panicked at src/main.rs:4:5:\nmsg` since 1.73, and
/// `panicked at 'msg', src/main.rs:4:5` before).
pub fn panic_message(stderr: &str) -> Option<(String, usize)> {
    let lines: Vec<&str> = stderr.lines().collect();
    for (i, l) in lines.iter().enumerate() {
        let Some(at) = l.find("panicked at ") else {
            continue;
        };
        let rest = &l[at + "panicked at ".len()..];
        // Windows prints `src\main.rs`.
        let line_of = |s: &str| -> usize {
            s.find("src/main.rs:")
                .or_else(|| s.find("src\\main.rs:"))
                .and_then(|p| s[p + 12..].split(':').next())
                .and_then(|n| n.trim().parse().ok())
                .unwrap_or(0)
        };
        if let Some(q) = rest.strip_prefix('\'') {
            if let Some(end) = q.rfind("', ") {
                return Some((q[..end].to_string(), line_of(&q[end..])));
            }
        }
        let msg = lines
            .get(i + 1)
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        return Some((msg, line_of(rest)));
    }
    None
}

/// The test program cargo built, from the `Executable unittests src/main.rs
/// (<path>)` line `cargo test --no-run` prints. The path runs from the first
/// ` (` (the label before it holds none) to the line's last `)`, so a folder
/// such as `C:\Users\Alex (Work)` is kept whole. A relative path is taken
/// from `dir`, where cargo ran.
pub fn test_executable(stderr: &str, dir: &Path) -> Option<PathBuf> {
    for l in stderr.lines() {
        let l = l.trim();
        if !l.starts_with("Executable") {
            continue;
        }
        let (_, rest) = l.split_once(" (")?;
        let path = rest.strip_suffix(')')?;
        let p = PathBuf::from(path);
        return Some(if p.is_absolute() { p } else { dir.join(p) });
    }
    None
}

/// The learner's code, and the scratch crates the check builds it in.
pub struct Lesson {
    /// The learner's `src/main.rs`.
    pub source: String,
    /// What to say when the check's own code can't call the learner's
    /// (a function renamed, or its first line changed).
    pub keep_hint: String,
    lines: usize,
    id: String,
    root: PathBuf,
    module: PathBuf,
}

impl Lesson {
    /// Reads `src/main.rs` from the working copy. Without one, reports it and
    /// stops the check.
    pub fn open() -> Lesson {
        let work = std::env::var("WORK_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."));
        let source = match fs::read_to_string(work.join("src").join("main.rs")) {
            Ok(s) => s,
            Err(_) => {
                fail("src/main.rs is missing: press Reset to get the starting file back");
                std::process::exit(0);
            }
        };
        let lesson_dir = PathBuf::from(std::env::var("LESSON_DIR").unwrap_or_default());
        let name = |p: Option<&Path>| {
            p.and_then(Path::file_name)
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        let id = format!("{}-{}", name(lesson_dir.parent()), name(Some(&lesson_dir)));
        let id: String = id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        Lesson {
            lines: source.lines().count(),
            source,
            keep_hint: "keep the names and first lines of the functions as the lesson gives them"
                .to_string(),
            id,
            root: target_root(),
            module: PathBuf::from(std::env::var("MODULE_DIR").unwrap_or_default()),
        }
    }

    /// Sets up a scratch crate holding `source` and returns its folder.
    /// Each call in a check gets its own slot (`s0`, `s1`, …), the same on
    /// every Check, so cargo's cache is reused between Checks.
    fn crate_for(&self, source: &str) -> std::io::Result<(PathBuf, String)> {
        let slot = SLOT.fetch_add(1, Ordering::SeqCst);
        let pkg = format!("l-{}-s{slot}", self.id);
        let dir = self.root.join("trainer").join("work").join(&pkg);
        let lib = self.module.join("_lib").join("checkkit");
        let manifest = format!(
            "[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n\n\
             [dependencies]\n\n[dev-dependencies]\ncheckkit = {{ path = {} }}\n\n{PROFILE}",
            toml_path(&lib)
        );
        write_if_changed(&dir.join("Cargo.toml"), &manifest)?;
        write_if_changed(&dir.join("src").join("main.rs"), source)?;
        Ok((dir, pkg))
    }

    fn cargo_in(&self, dir: &Path, args: &[&str]) -> Command {
        let mut c = Command::new(cargo());
        c.args(args)
            .arg("--offline")
            .arg("--manifest-path")
            .arg(dir.join("Cargo.toml"))
            .arg("--target-dir")
            .arg(&self.root)
            .current_dir(dir);
        c
    }

    /// Builds `source`; on a compiler error reports it and returns `None`.
    fn build(&self, dir: &Path, source: &str, args: &[&str]) -> Option<Ran> {
        let ran = match run_capped(self.cargo_in(dir, args), BUILD_SECS, false) {
            Ok(r) => r,
            Err(e) => {
                fail(&format!("couldn't start cargo to build your code: {e}"));
                return None;
            }
        };
        if ran.timed_out {
            fail(&format!("building your code took longer than {BUILD_SECS} s: press Check again (the first build of a lesson is the slowest)"));
            return None;
        }
        if ran.success {
            return Some(ran);
        }
        if linker_problem(&ran.stderr) {
            fail(LINKER_MESSAGE);
            return None;
        }
        let lines = source.lines().count().min(self.lines);
        match first_error(&ran.stderr) {
            Some((line, msg)) if line > lines => fail(&format!(
                "your code compiles, but the check couldn't use it: {}. The compiler said: {}",
                self.keep_hint,
                short(&msg, 160)
            )),
            Some((0, msg)) => fail(&format!(
                "your code doesn't compile yet: {}. Press Run to see the compiler's full message",
                short(&msg, 160)
            )),
            Some((line, msg)) => fail(&format!(
                "your code doesn't compile yet. The first error is on line {line}: {}. Press Run to see the compiler's full message",
                short(&msg, 160)
            )),
            None => fail("your code doesn't compile yet. Press Run to see the compiler's message"),
        }
        None
    }

    /// Builds and runs `source` (the learner's code, or a variant of it).
    /// A compiler error, a panic or a program that never ends is reported
    /// and gives `None`.
    pub fn run(&self, source: &str) -> Option<Ran> {
        self.run_with(source, &[])
    }

    /// As [`Lesson::run`], with `args` given to the program on its command
    /// line (what `std::env::args` sees after the program's own name).
    pub fn run_with(&self, source: &str, args: &[&str]) -> Option<Ran> {
        let ran = self.run_raw_with(source, args)?;
        if ran.overflowed {
            fail(OVERFLOW_MESSAGE);
            return None;
        }
        if ran.timed_out {
            fail(&format!("your program was still running after {RUN_SECS} s: is there a loop that never ends?"));
            return None;
        }
        if !ran.success {
            match panic_message(&ran.stderr) {
                Some((msg, line)) if line > 0 => fail(&format!(
                    "your program stopped with an error (a panic) on line {line}: {}",
                    short(&msg, 160)
                )),
                Some((msg, _)) => fail(&format!(
                    "your program stopped with an error (a panic): {}",
                    short(&msg, 160)
                )),
                None => fail("your program stopped with an error: press Run to see it"),
            }
            return None;
        }
        Some(ran)
    }

    /// Builds and runs `source` without judging how it ended. `None` only
    /// when it didn't compile (reported).
    pub fn run_raw(&self, source: &str) -> Option<Ran> {
        self.run_raw_with(source, &[])
    }

    /// As [`Lesson::run_raw`], with `args` on the program's command line.
    /// Use it to look at an exit code ([`Ran::code`]) or at `stderr`: a
    /// program that ends with `std::process::exit(1)` isn't a failure here.
    pub fn run_raw_with(&self, source: &str, args: &[&str]) -> Option<Ran> {
        let (dir, pkg) = match self.crate_for(source) {
            Ok(d) => d,
            Err(e) => {
                fail(&format!(
                    "the check couldn't set up its scratch folder: {e}"
                ));
                return None;
            }
        };
        self.build(&dir, source, &["build", "-q"])?;
        let exe = self
            .root
            .join("debug")
            .join(format!("{pkg}{}", std::env::consts::EXE_SUFFIX));
        let mut cmd = Command::new(exe);
        cmd.args(args)
            .current_dir(std::env::var("WORK_DIR").unwrap_or_else(|_| ".".into()));
        match run_limited(cmd, RUN_SECS) {
            Ok(r) => Some(r),
            Err(e) => {
                fail(&format!("the check couldn't start your program: {e}"));
                None
            }
        }
    }

    /// Runs the learner's own code.
    pub fn run_main(&self) -> Option<Ran> {
        self.run(&self.source.clone())
    }

    /// Adds `tests` (Rust code: `#[test]` functions that call the learner's
    /// functions and report with [`fail`] or the `check_*` helpers) to
    /// `source` in a hidden module, and runs the tests whose names contain
    /// `filter` ("" runs them all). Returns true when nothing failed.
    pub fn test(&self, source: &str, tests: &str, filter: &str) -> bool {
        let before = failed();
        FAILED.store(false, Ordering::SeqCst);
        let ok = self.test_inner(source, tests, filter);
        let now = failed();
        FAILED.store(before || now || !ok, Ordering::SeqCst);
        ok && !now
    }

    fn test_inner(&self, source: &str, tests: &str, filter: &str) -> bool {
        // Report the learner's own compiler errors first, in their own words.
        let plain = match self.crate_for(source) {
            Ok(d) => d,
            Err(e) => {
                fail(&format!(
                    "the check couldn't set up its scratch folder: {e}"
                ));
                return false;
            }
        };
        if self.build(&plain.0, source, &["build", "-q"]).is_none() {
            return false;
        }
        let full = with_tests(source, tests);
        let (dir, _) = match self.crate_for(&full) {
            Ok(d) => d,
            Err(e) => {
                fail(&format!(
                    "the check couldn't set up its scratch folder: {e}"
                ));
                return false;
            }
        };
        // Build the tests, then run the test program itself (not through
        // cargo), so a loop that never ends is stopped with the program.
        let Some(built) = self.build(&dir, &full, &["test", "--no-run"]) else {
            return false;
        };
        let Some(exe) = test_executable(&built.stderr, &dir) else {
            fail("the check couldn't find the tests it built: press Check again");
            return false;
        };
        let mut cmd = Command::new(exe);
        cmd.args(["--nocapture", "--test-threads=1"])
            .current_dir(std::env::var("WORK_DIR").unwrap_or_else(|_| ".".into()));
        if !filter.is_empty() {
            cmd.arg(filter);
        }
        let ran = match run_limited(cmd, TEST_SECS) {
            Ok(r) => r,
            Err(e) => {
                fail(&format!("the check couldn't start the tests it built: {e}"));
                return false;
            }
        };
        let mut reported = false;
        // The test program prints `test name ... ` before a test's output,
        // so a fail line can start part-way along a line.
        for l in ran.stdout.lines() {
            if let Some(at) = l.find("{\"fail\"") {
                println!("{}", &l[at..]);
                reported = true;
            }
        }
        if reported {
            FAILED.store(true, Ordering::SeqCst);
            return false;
        }
        if ran.overflowed {
            fail("the check's calls to your code printed more than 1 MB: is there a loop that never ends?");
            return false;
        }
        if ran.timed_out {
            fail(&format!("the check's calls to your code were still running after {TEST_SECS} s: is there a loop that never ends?"));
            return false;
        }
        if !ran.success {
            match panic_message(&ran.stderr) {
                Some((msg, line)) if line > 0 && line <= self.lines => fail(&format!(
                    "your code stopped with an error (a panic) on line {line} when the check called it: {}",
                    short(&msg, 160)
                )),
                Some((msg, _)) => fail(&format!(
                    "your code stopped with an error (a panic) when the check called it: {}",
                    short(&msg, 160)
                )),
                None => fail("the check's calls to your code didn't finish: press Run to look for an error"),
            }
            return false;
        }
        true
    }
}

impl Lesson {
    /// Builds `source` as it is with `cargo test` and runs its own `#[test]`
    /// functions (the learner's tests), one at a time, stopping them after
    /// [`TEST_SECS`]. `args` go to the test program: a name filter, or
    /// `--skip name`. A compiler error, the tests' included, is reported and
    /// gives `None`. The result isn't judged: read it with [`test_results`]
    /// and [`test_panic`]. (Hidden tests from [`Lesson::test`] sit in the
    /// module `trainer_check`; pass the filter `trainer_check` there, so a
    /// failing test of the learner's isn't reported as a panic.)
    pub fn run_tests(&self, source: &str, args: &[&str]) -> Option<Ran> {
        let (dir, _) = match self.crate_for(source) {
            Ok(d) => d,
            Err(e) => {
                fail(&format!(
                    "the check couldn't set up its scratch folder: {e}"
                ));
                return None;
            }
        };
        let built = self.build(&dir, source, &["test", "--no-run"])?;
        let Some(exe) = test_executable(&built.stderr, &dir) else {
            fail("the check couldn't find the tests it built: press Check again");
            return None;
        };
        let mut cmd = Command::new(exe);
        cmd.arg("--test-threads=1")
            .args(args)
            .current_dir(std::env::var("WORK_DIR").unwrap_or_else(|_| ".".into()));
        match run_limited(cmd, TEST_SECS) {
            Ok(r) => Some(r),
            Err(e) => {
                fail(&format!("the check couldn't start the tests it built: {e}"));
                None
            }
        }
    }

    /// A scratch folder for this lesson's data files, under the shared
    /// target folder (never the working copy), made if missing. `None`
    /// (reported) when it can't be made.
    pub fn scratch_dir(&self) -> Option<PathBuf> {
        let dir = self
            .root
            .join("trainer")
            .join("work")
            .join(format!("files-{}", self.id));
        match fs::create_dir_all(&dir) {
            Ok(()) => Some(dir),
            Err(e) => {
                fail(&format!(
                    "the check couldn't set up its scratch folder: {e}"
                ));
                None
            }
        }
    }

    /// Writes `text` to the file `name` in [`Lesson::scratch_dir`] and gives
    /// its full path, for a program that reads a file the check chooses.
    pub fn scratch_file(&self, name: &str, text: &str) -> Option<PathBuf> {
        let path = self.scratch_dir()?.join(name);
        match fs::write(&path, text) {
            Ok(()) => Some(path),
            Err(e) => {
                fail(&format!("the check couldn't write its test file: {e}"));
                None
            }
        }
    }
}

/// The tests a test program ran, from its `test <name> ... ok` lines, as
/// (name, passed), in the order they ran. Ignored tests are left out.
pub fn test_results(stdout: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for l in stdout.lines() {
        let Some(rest) = l.strip_prefix("test ") else {
            continue;
        };
        let Some((name, verdict)) = rest.rsplit_once(" ... ") else {
            continue;
        };
        match verdict.trim() {
            "ok" => out.push((name.trim().to_string(), true)),
            "FAILED" => out.push((name.trim().to_string(), false)),
            _ => {}
        }
    }
    out
}

/// Why the test `name` failed: the panic message and its line in
/// src/main.rs (0 when not there), from the test program's
/// `---- <name> stdout ----` section.
pub fn test_panic(stdout: &str, name: &str) -> Option<(String, usize)> {
    let head = format!("---- {name} stdout ----");
    let at = stdout.find(&head)?;
    let rest = &stdout[at + head.len()..];
    let end = rest.find("\n---- ").unwrap_or(rest.len());
    let (msg, line) = panic_message(&rest[..end])?;
    // assert_eq! puts the two values on the lines after its message.
    let section = &rest[..end];
    let mut text = msg;
    for l in section.lines() {
        let t = l.trim();
        if t.starts_with("left:") || t.starts_with("right:") {
            text.push(' ');
            text.push_str(t);
        }
    }
    Some((text, line))
}

/// `source` with its `fn main()` renamed (on the same line, so line numbers
/// stay) and `new_main`, which defines a new `fn main`, added at the end:
/// a check calls the learner's functions with other data, so output typed
/// into `main` fails. `fn main`, `(` and `)` may have spaces between them,
/// on one line. `None` when there is no `fn main()`.
pub fn swap_main(source: &str, new_main: &str) -> Option<String> {
    let code = code_only(source);
    let mut from = 0;
    let (at, end) = loop {
        let at = from + code[from..].find("fn main")?;
        from = at + 7;
        if code[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
        {
            continue;
        }
        let rest = &code[from..];
        let open = rest.len() - rest.trim_start_matches([' ', '\t']).len();
        if !rest[open..].starts_with('(') {
            continue;
        }
        let inner = &rest[open + 1..];
        let close = inner.len() - inner.trim_start_matches([' ', '\t']).len();
        if inner[close..].starts_with(')') {
            break (at, from + open + 1 + close + 1);
        }
    };
    let mut out = String::with_capacity(source.len() + new_main.len() + 40);
    out.push_str(&source[..at]);
    out.push_str("#[allow(dead_code)] fn trainer_old_main()");
    out.push_str(&source[end..]);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(new_main);
    Some(out)
}

/// `source` with `tests` added after it in a hidden module `trainer_check`.
/// Every line of `source` is kept, blank lines at its end too, so the hidden
/// code starts after the learner's last line and a compiler error in it is
/// never reported as an error on one of the learner's lines.
pub fn with_tests(source: &str, tests: &str) -> String {
    format!(
        "{}\n#[cfg(test)]\n#[allow(unused_imports, dead_code)]\nmod trainer_check {{\n    use super::*;\n    use checkkit::*;\n{}\n}}\n",
        source.strip_suffix('\n').unwrap_or(source),
        tests
    )
}

// ---------------------------------------------------------------- comparing

/// Compares what the program printed with the lines expected. `what` names
/// the run in messages ("for the starting values", "with celsius = 25.0").
/// Reports the first difference only. True when they match.
pub fn expect_lines(ran: &Ran, expected: &[&str], what: &str) -> bool {
    let got = ran.lines();
    let what = if what.is_empty() {
        String::new()
    } else {
        format!(" {what}")
    };
    for (i, want) in expected.iter().enumerate() {
        match got.get(i) {
            None => {
                if got.is_empty() {
                    fail(&format!(
                        "your program printed nothing{what}: it should print {} line{}",
                        expected.len(),
                        if expected.len() == 1 { "" } else { "s" }
                    ));
                } else {
                    fail(&format!(
                        "your program printed {} line{}{what}, but it should print {}: line {} should be `{}`",
                        got.len(),
                        if got.len() == 1 { "" } else { "s" },
                        expected.len(),
                        i + 1,
                        want
                    ));
                }
                return false;
            }
            Some(line) if line != want.trim_end() => {
                fail(&format!(
                    "line {} of the output{what} should be `{}` but is `{}`",
                    i + 1,
                    want,
                    short(line, 80)
                ));
                return false;
            }
            _ => {}
        }
    }
    if got.len() > expected.len() {
        fail(&format!(
            "your program printed {} lines{what}, but it should print only {}: line {} is extra (`{}`)",
            got.len(),
            expected.len(),
            expected.len() + 1,
            short(&got[expected.len()], 60)
        ));
        return false;
    }
    true
}

/// In hidden tests: `got` must equal `want`. `call` is the call as the
/// learner would write it (`to_fahrenheit(100.0)`).
pub fn check_eq<T: PartialEq + std::fmt::Debug>(got: T, want: T, call: &str) -> bool {
    if got == want {
        true
    } else {
        fail(&format!("{call} should give {want:?}, but gives {got:?}"));
        false
    }
}

/// In hidden tests: `got` must be within 0.001 of `want`.
pub fn check_close(got: f64, want: f64, call: &str) -> bool {
    if (got - want).abs() < 0.001 {
        true
    } else {
        fail(&format!("{call} should give {want}, but gives {got}"));
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_only_blanks_comments_and_strings() {
        let src = "let a = 1; // .clone()\nlet s = \"x.clone()\";\n/* .clone() */ let c = 'a';\n";
        let c = code_only(src);
        assert!(!c.contains("clone"));
        assert_eq!(c.lines().count(), 3);
        assert!(c.contains("let c ="));
        assert!(has_code("let b = a.clone();", ".clone()"));
        assert!(has_code(
            "fn f<'a>(x: &'a str) -> &'a str { x.clone() }",
            ".clone()"
        ));
        assert!(!has_code("let r = r#\"a.clone()\"#;", "clone"));
    }

    #[test]
    fn set_let_replaces_the_value() {
        let src = "fn main() {\n    let mut count: i32 = 3; // note\n    let counter = 1;\n}\n";
        assert_eq!(
            set_let(src, "count", "9").unwrap(),
            "fn main() {\n    let mut count: i32 = 9; // note\n    let counter = 1;\n}\n"
        );
        assert_eq!(
            set_let(src, "counter", "5").unwrap(),
            "fn main() {\n    let mut count: i32 = 3; // note\n    let counter = 5;\n}\n"
        );
        assert!(set_let(src, "missing", "1").is_none());
        assert!(set_let("// let x = 1;\n", "x", "2").is_none());
        assert_eq!(
            set_let("let s = \"a;b\";\n", "s", "\"c\"").unwrap(),
            "let s = \"c\";\n"
        );
        assert_eq!(
            set_let("fn main() { let n = 3; f(n); }\n", "n", "7").unwrap(),
            "fn main() { let n = 7; f(n); }\n"
        );
        assert!(set_let("let outlet n = 3;\n", "n", "7").is_none());
    }

    #[test]
    fn errors_and_panics_are_read() {
        let e = "warning: unused\n --> src/main.rs:2:9\nerror[E0384]: cannot assign twice to immutable variable `x`\n --> src/main.rs:4:5\n  |\nerror: could not compile `p`\n";
        assert_eq!(
            first_error(e),
            Some((
                4,
                "cannot assign twice to immutable variable `x` (E0384)".to_string()
            ))
        );
        assert_eq!(first_error("error: could not compile `p`\n"), None);
        let new = "\nthread 'main' panicked at src/main.rs:3:13:\nattempt to divide by zero\nnote: run with";
        assert_eq!(
            panic_message(new),
            Some(("attempt to divide by zero".to_string(), 3))
        );
        let old = "thread 'main' panicked at 'boom', src/main.rs:7:5\n";
        assert_eq!(panic_message(old), Some(("boom".to_string(), 7)));
    }

    #[test]
    fn hidden_tests_start_after_the_last_line() {
        for src in [
            "fn main() {}\n\n\n",
            "fn main() {}\n\n\n\r\n",
            "fn main() {}",
        ] {
            let full = with_tests(src, "    // tests");
            let at = full.lines().position(|l| l == "#[cfg(test)]").unwrap();
            assert_eq!(at, src.lines().count(), "{src:?}");
            assert!(full.starts_with(src.trim_end_matches('\n')));
        }
    }

    #[test]
    fn windows_panics_are_read() {
        let new = "thread 'main' panicked at src\\main.rs:9:5:\nboom\n";
        assert_eq!(panic_message(new), Some(("boom".to_string(), 9)));
        let old = "thread 'main' panicked at 'boom', src\\main.rs:7:5\n";
        assert_eq!(panic_message(old), Some(("boom".to_string(), 7)));
    }

    #[test]
    fn test_executable_keeps_brackets_and_spaces() {
        let dir = Path::new("/scratch");
        let unix = "   Compiling l-x v0.1.0\n    Finished `test` profile\n  Executable unittests src/main.rs (/home/a b/Alex (Work)/.rust-target/debug/deps/l_x-1a2b)\n";
        assert_eq!(
            test_executable(unix, dir),
            Some(PathBuf::from(
                "/home/a b/Alex (Work)/.rust-target/debug/deps/l_x-1a2b"
            ))
        );
        let win = "  Executable unittests src\\main.rs (C:\\Users\\Alex (Work)\\AppData\\work\\rust\\.rust-target\\debug\\deps\\l_x-1a2b.exe)\n";
        let got = test_executable(win, dir).unwrap();
        assert!(got.to_string_lossy().ends_with(
            "C:\\Users\\Alex (Work)\\AppData\\work\\rust\\.rust-target\\debug\\deps\\l_x-1a2b.exe"
        ));
        assert_eq!(test_executable("no such line\n", dir), None);
    }

    #[test]
    fn a_missing_linker_is_recognised() {
        let cc = "   Compiling p v0.1.0\nerror: linker `cc` not found\n  |\n  = note: No such file or directory (os error 2)\n\nerror: could not compile `p` (bin \"p\") due to 1 previous error\n";
        assert!(linker_problem(cc));
        let msvc = "error: linker `link.exe` not found\n  |\n  = note: program not found\n";
        assert!(linker_problem(msvc));
        let failed = "error: linking with `link.exe` failed: exit code: 1181\n";
        assert!(linker_problem(failed));
        let code =
            "error[E0384]: cannot assign twice to immutable variable `x`\n --> src/main.rs:4:5\n";
        assert!(!linker_problem(code));
        // A learner's string mentioning a linker is not cargo's message.
        assert!(!linker_problem("warning: unused variable: `linker`\n"));
    }

    #[cfg(unix)]
    #[test]
    fn endless_output_is_stopped_not_broken() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "while :; do echo 'endless line of output'; done"]);
        let start = Instant::now();
        let ran = run_limited(cmd, 20).unwrap();
        assert!(ran.overflowed);
        assert!(!ran.timed_out);
        assert_eq!(ran.stdout.len(), OUTPUT_CAP);
        assert!(start.elapsed() < Duration::from_secs(10));

        let mut cmd = Command::new("sh");
        cmd.args(["-c", "echo hi; echo oops >&2"]);
        let ran = run_limited(cmd, 5).unwrap();
        assert!(!ran.overflowed && ran.success);
        assert_eq!(
            (ran.stdout.as_str(), ran.stderr.as_str()),
            ("hi\n", "oops\n")
        );
    }

    #[test]
    fn read_capped_reads_past_the_cap() {
        let data = vec![b'x'; OUTPUT_CAP + 5000];
        let over = AtomicBool::new(false);
        let mut cursor = std::io::Cursor::new(&data);
        let kept = read_capped(&mut cursor, &over);
        assert_eq!(kept.len(), OUTPUT_CAP);
        assert!(over.load(Ordering::SeqCst));
        // Everything was read, so the writer never met a closed pipe.
        assert_eq!(cursor.position() as usize, data.len());
    }

    #[test]
    fn one_check_of_a_lesson_at_a_time() {
        let dir = std::env::temp_dir().join(format!("checkkit-lock-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("locks").join("check-x.lock");
        let long = Duration::from_secs(60);
        let first = LessonLock::take(&path, long, long).unwrap();
        assert!(path.exists());
        let start = Instant::now();
        let second = LessonLock::take(&path, Duration::from_millis(300), long);
        assert!(second.unwrap_err().contains("another Check of this lesson"));
        assert!(start.elapsed() >= Duration::from_millis(300));

        // A waiting Check goes ahead once the first is done.
        let waiter = {
            let path = path.clone();
            std::thread::spawn(move || LessonLock::take(&path, long, long).is_ok())
        };
        std::thread::sleep(Duration::from_millis(250));
        drop(first);
        assert!(waiter.join().unwrap());
        // The waiter's lock was dropped with its thread.
        assert!(!path.exists());

        // A lock left over from a stopped Check is cleared when stale.
        fs::write(&path, "1\n").unwrap();
        std::thread::sleep(Duration::from_millis(50));
        let third = LessonLock::take(&path, Duration::from_millis(200), Duration::from_millis(10));
        assert!(third.is_ok());
        drop(third);
        assert!(!path.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn code_only_keeps_byte_positions() {
        let src = "// café — note\nlet s = \"é\"; fn main() {}\n";
        let c = code_only(src);
        assert_eq!(c.len(), src.len());
        assert_eq!(c.find("fn main"), src.find("fn main"));
        assert_eq!(
            set_let("let s = \"é\"; // ü\nlet n = 1;\n", "n", "2").unwrap(),
            "let s = \"é\"; // ü\nlet n = 2;\n"
        );
    }

    #[test]
    fn swap_main_renames_and_appends() {
        let src = "// Ünïcode first\nfn report() {}\n\nfn main () {\n    report();\n}\n";
        let out = swap_main(src, "fn main() { report(); report(); }\n").unwrap();
        assert_eq!(out.lines().count(), src.lines().count() + 1);
        assert!(out.contains("#[allow(dead_code)] fn trainer_old_main() {"));
        assert!(out.ends_with("fn main() { report(); report(); }\n"));
        // `fn main` in a comment, a string or another name doesn't count.
        assert!(swap_main("// fn main()\nfn domain() {}\n", "").is_none());
        assert!(swap_main("fn mains() {}\n", "").is_none());
        let s = swap_main("let t = \"fn main()\";\nfn main(){}", "fn main() {}\n").unwrap();
        assert!(s.starts_with("let t = \"fn main()\";\n#[allow"));
    }

    #[test]
    fn test_results_and_panics_are_read() {
        let out = "\nrunning 3 tests\ntest tests::good_line ... ok\ntest tests::bad_level ... FAILED\ntest tests::slow ... ignored\n\nfailures:\n\n---- tests::bad_level stdout ----\n\nthread 'tests::bad_level' panicked at src/main.rs:41:9:\nassertion `left == right` failed\n  left: 3\n right: 4\nnote: run with `RUST_BACKTRACE=1`\n\n\nfailures:\n    tests::bad_level\n\ntest result: FAILED. 1 passed; 1 failed; 1 ignored\n";
        assert_eq!(
            test_results(out),
            vec![
                ("tests::good_line".to_string(), true),
                ("tests::bad_level".to_string(), false)
            ]
        );
        assert_eq!(
            test_panic(out, "tests::bad_level"),
            Some((
                "assertion `left == right` failed left: 3 right: 4".to_string(),
                41
            ))
        );
        assert_eq!(test_panic(out, "tests::good_line"), None);
    }

    #[test]
    fn a_stale_lock_is_cleared_only_under_its_guard() {
        let dir = std::env::temp_dir().join(format!("checkkit-guard-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("check-y.lock");
        let guard = path.with_extension("clearing");
        let tiny = Duration::from_millis(10);
        fs::write(&path, "1\n").unwrap();
        std::thread::sleep(Duration::from_millis(50));
        // Another waiter is clearing it: this one leaves the lock alone.
        fs::write(&guard, "").unwrap();
        assert!(!clear_stale(&path, tiny));
        assert!(path.exists());
        let held = LessonLock::take(&path, Duration::from_millis(200), tiny);
        assert!(held.is_err(), "took a lock another waiter was clearing");
        // Once the guard is gone, the stale lock is cleared.
        fs::remove_file(&guard).unwrap();
        assert!(clear_stale(&path, tiny));
        assert!(!path.exists() && !guard.exists());
        // A fresh lock, taken meanwhile by the first waiter, is never cleared
        // by a second that saw the old one stale.
        let fresh =
            LessonLock::take(&path, Duration::from_millis(200), Duration::from_secs(60)).unwrap();
        assert!(!clear_stale(&path, Duration::from_secs(60)));
        assert!(path.exists());
        drop(fresh);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_holder_removes_only_its_own_lock() {
        let dir = std::env::temp_dir().join(format!("checkkit-own-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("check-z.lock");
        let slow =
            LessonLock::take(&path, Duration::from_secs(1), Duration::from_secs(60)).unwrap();
        // Its lock went stale and another Check cleared it and took its own.
        fs::remove_file(&path).unwrap();
        let next =
            LessonLock::take(&path, Duration::from_secs(1), Duration::from_secs(60)).unwrap();
        drop(slow);
        assert!(
            path.exists(),
            "the slow holder removed the new holder's lock"
        );
        drop(next);
        assert!(!path.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_build_that_prints_past_the_cap_is_not_stopped() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "i=0; while [ $i -lt 60000 ]; do echo 'warning: a line of compiler output'; i=$((i+1)); done; echo 'Executable unittests src/main.rs (target/x)'; exit 0"]);
        let ran = run_capped(cmd, 60, false).unwrap();
        assert!(ran.success, "the build ran to its end");
        assert!(ran.overflowed);
        assert!(ran.stdout.len() <= OUTPUT_CAP + 32);
        // Its last line is kept.
        assert!(ran
            .stdout
            .trim_end()
            .ends_with("Executable unittests src/main.rs (target/x)"));
    }

    #[test]
    fn json_is_escaped() {
        assert_eq!(json_escape("a \"b\" \\ c\nd"), "a \\\"b\\\" \\\\ c d");
    }
}
