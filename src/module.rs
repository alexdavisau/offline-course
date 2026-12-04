use crate::check::CheckSpec;
use crate::diag::Diagnostic;
use crate::frontmatter::split_front_matter;
use crate::nvim::NvimConfig;
use crate::story::{load_story, Story};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkArea {
    Answer,
    Editor,
    Terminal,
    Neovim,
    Web,
    /// An adventure (Adventure_Design §3.1): scenes and a final question.
    Story,
}

impl WorkArea {
    /// Whether the lesson's one stored file is the learner's `answer.txt`:
    /// an answer lesson's answer, or a story lesson's final answer.
    pub fn keeps_answer(self) -> bool {
        matches!(self, WorkArea::Answer | WorkArea::Story)
    }
}

#[derive(Debug, Clone)]
pub struct Lesson {
    pub key: String,
    pub dir: PathBuf,
    pub file: PathBuf,
    pub chapter_dir: String,
    pub lesson_dir: String,
    pub title: String,
    pub body_md: String,
    /// Line of `lesson.md` that `body_md` starts on, for body diagnostics.
    pub body_line: usize,
    pub revision: u32,
    pub work_area: WorkArea,
    pub editable: Vec<String>,
    pub check: CheckSpec,
    pub check_line: usize,
    /// The Run button's command, if the lesson has one (design §3.7).
    pub run: Option<RunSpec>,
    /// A chapter-ending project (design §3.7). `validate` requires one as
    /// the last lesson of every chapter.
    pub project: bool,
    /// Line of the `project` key, or of the first front-matter line if absent.
    pub project_line: usize,
    /// Keys of earlier lessons in this module that a project draws on; the
    /// lesson screen lists them under "You'll use".
    pub builds_on: Vec<String>,
    /// Line of the `builds_on` key, or of the first front-matter line if absent.
    pub builds_on_line: usize,
    /// Which config a `neovim` lesson's Neovim starts with (`Clean` unless
    /// the lesson says `nvim_config = "lesson"`).
    pub nvim_config: NvimConfig,
    /// The key of the course's setup lesson (design section 3.4): until it
    /// is passed, this lesson shows a notice linking to it. Never locks.
    pub needs_setup: Option<String>,
    /// Line of the `needs_setup` key, or of the first front-matter line if absent.
    pub needs_setup_line: usize,
    /// The scenes and facts of a `story` lesson, loaded with the module.
    pub story: Option<Arc<Story>>,
    /// A terminal lesson's setup: run once in a fresh working copy before
    /// the learner starts, and before `validate` runs the starter and the
    /// solution (AUTHORING section 8.1.1).
    pub setup: Option<SetupSpec>,
    /// Line of the `[setup]` header, or of the first front-matter line if absent.
    pub setup_line: usize,
}

/// The longest a lesson's setup may run, in seconds.
pub const SETUP_MAX_SECS: u64 = 60;

/// A lesson's `[setup]` table: a program and its arguments, run in the
/// working copy as a `command` check runs (the same environment, the same
/// `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` expansion, the same
/// Windows routing), before the learner starts.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupSpec {
    pub run: Vec<String>,
    #[serde(default = "ten")]
    pub timeout_secs: u64,
}

fn ten() -> u64 {
    10
}

/// A lesson's `[run]` table: what the Run button executes in the working
/// copy. Exactly one of `cmd`, `python` and `sql` is set (checked at load).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunSpec {
    /// A program and its arguments (local only).
    #[serde(default)]
    pub cmd: Option<Vec<String>>,
    /// A Python file in the working copy, run with `python3`.
    #[serde(default)]
    pub python: Option<String>,
    /// A SQL file in the working copy, run against `seed`.
    #[serde(default)]
    pub sql: Option<String>,
    /// The SQL loaded first, relative to the lesson folder (as `sql_rows`).
    #[serde(default)]
    pub seed: Option<String>,
    /// Show each statement before its result (the CLI's `.echo on`).
    #[serde(default)]
    pub echo: bool,
    #[serde(default = "five")]
    pub timeout_secs: u64,
}

/// What a `[run]` table runs.
#[derive(Debug, Clone, Copy)]
pub enum RunForm<'a> {
    Cmd(&'a [String]),
    Python(&'a str),
    Sql {
        file: &'a str,
        seed: &'a str,
        echo: bool,
    },
}

impl RunSpec {
    /// The one form this table declares. `None` only for a table that
    /// failed validation at load, which never reaches a loaded lesson.
    pub fn form(&self) -> Option<RunForm<'_>> {
        match (&self.cmd, &self.python, &self.sql, &self.seed) {
            (Some(c), None, None, None) => Some(RunForm::Cmd(c)),
            (None, Some(p), None, None) => Some(RunForm::Python(p)),
            (None, None, Some(f), Some(s)) => Some(RunForm::Sql {
                file: f,
                seed: s,
                echo: self.echo,
            }),
            _ => None,
        }
    }

    /// What's wrong with the table, if anything: the key to point at and
    /// the message.
    fn problem(&self) -> Option<(&'static str, String)> {
        let forms = [
            self.cmd.is_some(),
            self.python.is_some(),
            self.sql.is_some(),
        ];
        match forms.iter().filter(|f| **f).count() {
            0 => {
                return Some((
                    "[run]",
                    "`[run]` needs one of `cmd`, `python` or `sql`".to_string(),
                ))
            }
            1 => {}
            _ => {
                let key = if self.python.is_some() && self.cmd.is_some() {
                    "python"
                } else {
                    "sql"
                };
                return Some((
                    key,
                    "`[run]` takes only one of `cmd`, `python` and `sql`".to_string(),
                ));
            }
        }
        if self.cmd.as_ref().is_some_and(Vec::is_empty) {
            return Some((
                "cmd",
                "`[run] cmd` is empty — name the program to run, e.g. [\"python3\", \"main.py\"]"
                    .to_string(),
            ));
        }
        if self.sql.is_some() && self.seed.is_none() {
            return Some((
                "sql",
                "`[run] sql` needs a `seed`: the SQL file loaded first, relative to the lesson folder"
                    .to_string(),
            ));
        }
        if self.sql.is_none() && self.seed.is_some() {
            return Some(("seed", "`[run] seed` is only for `sql`".to_string()));
        }
        if self.sql.is_none() && self.echo {
            return Some(("echo", "`[run] echo` is only for `sql`".to_string()));
        }
        // The file run is in the working copy, as `editable` entries are.
        for (key, file) in [("python", &self.python), ("sql", &self.sql)] {
            if let Some(f) = file.as_deref().filter(|f| !plain_relative(f)) {
                return Some((
                    key,
                    format!("`[run] {key}` \"{f}\" must be a plain path inside the lesson folder"),
                ));
            }
        }
        None
    }
}

/// A non-empty relative path with no `..`: inside the folder it is
/// relative to.
fn plain_relative(p: &str) -> bool {
    let p = Path::new(p);
    !p.as_os_str().is_empty() && !escapes_folder(p)
}

/// Whether a path from a module's text could reach outside the folder it is
/// joined to: absolute, rooted (`/etc/x`, which Windows calls relative but
/// joins onto the drive's root), drive-prefixed (`C:x`), or with `..`.
fn escapes_folder(p: &Path) -> bool {
    use std::path::Component;
    p.is_absolute()
        || p.has_root()
        || p.components()
            .any(|c| matches!(c, Component::ParentDir | Component::Prefix(_)))
}

fn five() -> u64 {
    5
}

#[derive(Debug, Clone)]
pub struct Chapter {
    pub dir: String,
    pub title: String,
    pub lessons: Vec<Lesson>,
    /// `intro = true` in `_chapter.md`'s front matter: in a module with
    /// routes (`[certificate] complete_when`), a chapter every route starts
    /// with rather than a route of its own (AUTHORING section 3).
    pub intro: bool,
}

/// `_chapter.md`'s optional front matter. Apps before 0.20 read only the
/// file's first `# ` heading, so they carry it and ignore it.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct RawChapter {
    #[serde(default)]
    intro: bool,
}

/// `_chapter.md`'s title and front matter, or what is wrong with them.
fn read_chapter(cfile: &Path, text: &str, diags: &mut Vec<Diagnostic>) -> (Option<String>, bool) {
    let starts_fenced = text.lines().next().is_some_and(|l| l.trim_end() == "+++");
    if !starts_fenced {
        return (first_heading(text), false);
    }
    let fm = match split_front_matter(text) {
        Ok(f) => f,
        Err((line, msg)) => {
            diags.push(diag(cfile, Some(line), msg));
            return (None, false);
        }
    };
    // An app before 0.20 reads the whole file for its first `# ` heading,
    // so a TOML comment there would become its chapter title.
    if let Some(n) = fm
        .toml
        .lines()
        .position(|l| l.trim_start().starts_with('#'))
    {
        diags.push(diag(
            cfile,
            Some(fm.toml_first_line + n),
            "no comments in chapter front matter: apps before 0.20 would show one as the chapter title",
        ));
    }
    let raw = match toml::from_str::<RawChapter>(&fm.toml) {
        Ok(r) => r,
        Err(e) => {
            let (line, msg) = toml_error(&fm.toml, &e, fm.toml_first_line, "chapter front matter");
            diags.push(diag(cfile, Some(line.unwrap_or(fm.toml_first_line)), msg));
            RawChapter::default()
        }
    };
    (first_heading(&fm.body), raw.intro)
}

#[derive(Debug, Clone)]
pub struct Module {
    pub id: String,
    pub version: String,
    pub title: String,
    pub kind: String,
    pub summary: String,
    pub requires: Vec<String>,
    /// Optional card tile overrides (design §3.9): 1–3 characters and `#rrggbb`.
    pub glyph: Option<String>,
    pub accent: Option<String>,
    /// The `[certificate]` table (Certificates_Design sections 2 and 3).
    pub certificate: CertificateSpec,
    pub root: PathBuf,
    pub chapters: Vec<Chapter>,
}

/// A module's `[certificate]` table: how its certificate words the
/// completion, and which lessons complete it. Both optional.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CertificateSpec {
    /// "has <phrase> <title>"; defaults from `kind` ([`crate::certificate::phrase`]).
    #[serde(default)]
    pub phrase: Option<String>,
    /// Lesson keys that must all be done; without it, every lesson.
    #[serde(default)]
    pub complete_when: Option<Vec<String>>,
}

/// The longest certificate phrase, in characters.
pub const MAX_PHRASE_CHARS: usize = 30;

impl Module {
    pub fn lessons(&self) -> impl Iterator<Item = &Lesson> {
        self.chapters.iter().flat_map(|c| c.lessons.iter())
    }

    pub fn lesson(&self, key: &str) -> Option<&Lesson> {
        self.lessons().find(|l| l.key == key)
    }

    pub fn lesson_id(&self, l: &Lesson) -> String {
        format!("{}/{}", self.id, l.key)
    }
}

/// The keys `module.toml` accepts (AUTHORING §2), as [`RawModule`] names
/// them. `module_key_constants_match_serde` ties the two together, and
/// `tests/course_starter.rs` ties §2's table to this list.
pub const MODULE_TOML_KEYS: [&str; 9] = [
    "id",
    "version",
    "title",
    "kind",
    "summary",
    "requires",
    "glyph",
    "accent",
    "certificate",
];

/// The top-level keys of a lesson's front matter (AUTHORING §4), the
/// `[check]` and `[run]` tables included, as [`RawLesson`] names them.
pub const LESSON_FRONT_MATTER_KEYS: [&str; 11] = [
    "key",
    "revision",
    "work_area",
    "editable",
    "check",
    "run",
    "project",
    "builds_on",
    "nvim_config",
    "needs_setup",
    "setup",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawModule {
    id: String,
    version: String,
    title: String,
    kind: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    requires: Vec<String>,
    #[serde(default)]
    glyph: Option<String>,
    #[serde(default)]
    accent: Option<String>,
    #[serde(default)]
    certificate: CertificateSpec,
}

/// A card glyph is 1–3 visible characters.
fn valid_glyph(g: &str) -> bool {
    let n = g.chars().count();
    (1..=3).contains(&n) && !g.trim().is_empty() && !g.chars().any(char::is_control)
}

/// A module accent is `#rrggbb`.
fn valid_accent(a: &str) -> bool {
    a.len() == 7 && a.starts_with('#') && a[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLesson {
    key: Option<String>,
    #[serde(default = "one")]
    revision: u32,
    work_area: WorkArea,
    #[serde(default)]
    editable: Vec<String>,
    check: CheckSpec,
    #[serde(default)]
    run: Option<RunSpec>,
    #[serde(default)]
    project: bool,
    #[serde(default)]
    builds_on: Vec<String>,
    /// Which Neovim config a `neovim` lesson starts with: "clean" (the
    /// default) or "lesson", the working copy's own `config/` (§3.3).
    #[serde(default)]
    nvim_config: Option<String>,
    /// The key of the course's setup lesson (section 3.4 of the design).
    #[serde(default)]
    needs_setup: Option<String>,
    /// A terminal lesson's setup command (AUTHORING section 8.1.1).
    #[serde(default)]
    setup: Option<SetupSpec>,
}

fn one() -> u32 {
    1
}

/// The `work_area` names a lesson may use.
const WORK_AREAS: [&str; 6] = ["answer", "editor", "terminal", "neovim", "web", "story"];

/// The `work_area` a lesson's front matter declares, even when the rest of
/// it doesn't parse.
fn declared_work_area(toml: &str) -> Option<String> {
    let table: toml::Table = toml::from_str(toml).ok()?;
    table.get("work_area")?.as_str().map(str::to_string)
}

fn diag(file: &Path, line: Option<usize>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        file: file.to_path_buf(),
        line,
        message: message.into(),
    }
}

/// Lesson keys and module ids become URL segments and folder names.
pub fn is_identifier(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// 1-based line (offset by `first`) of the first line of `toml` assigning `name`.
pub(crate) fn key_line(toml: &str, name: &str, first: usize) -> usize {
    toml.lines()
        .position(|l| {
            l.trim_start()
                .strip_prefix(name)
                .is_some_and(|rest| rest.trim_start().starts_with('='))
        })
        .map(|i| first + i)
        .unwrap_or(first)
}

/// 1-based line of a byte offset within `text`.
fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
        + 1
}

/// Top-level lesson keys: one of these inside a table was almost certainly
/// meant for the top level and got swallowed by the table header above it.
const LESSON_KEYS: [&str; 8] = [
    "key",
    "revision",
    "work_area",
    "editable",
    "project",
    "builds_on",
    "nvim_config",
    "needs_setup",
];

/// A TOML error as `(line, message)`. `toml` is the TOML text, whose first
/// line is line `first`; `top` names its top level ("lesson front matter").
/// Unknown keys get a plain message naming the table they landed in.
pub(crate) fn toml_error(
    toml: &str,
    e: &toml::de::Error,
    first: usize,
    top: &str,
) -> (Option<usize>, String) {
    let at = e.span().map(|s| line_of(toml, s.start));
    let msg = e.message();
    let Some(name) = msg
        .strip_prefix("unknown field `")
        .and_then(|r| r.split('`').next())
    else {
        return (at.map(|l| first + l - 1), msg.to_string());
    };
    // Spans inside tagged tables (`[check]`) cover only the table's start,
    // and the same key can be valid in another table (`timeout_secs` on a
    // command item, unknown on a file_contains one). The message lists the
    // fields the failing table accepts, so pick the first `name = …` line
    // whose table's other keys all fit that list.
    let lines: Vec<&str> = toml.lines().collect();
    let key_of = |l: &str| -> Option<String> {
        let (k, _) = l.split_once('=')?;
        let k = k.trim();
        (!k.is_empty() && is_identifier(k)).then(|| k.to_string())
    };
    let expected: Vec<&str> = msg
        .split_once("expected")
        .map(|(_, rest)| rest.split('`').skip(1).step_by(2).collect())
        .unwrap_or_default();
    let is_header = |l: &str| l.trim_start().starts_with('[');
    let fits = |i: usize| {
        let top = lines[..i]
            .iter()
            .rposition(|l| is_header(l))
            .map_or(0, |h| h + 1);
        let bottom = lines[i..]
            .iter()
            .position(|l| is_header(l))
            .map_or(lines.len(), |n| i + n);
        lines[top..bottom]
            .iter()
            .filter_map(|l| key_of(l))
            .all(|k| {
                k == name || k == "type" || expected.is_empty() || expected.contains(&k.as_str())
            })
    };
    let candidates: Vec<usize> = (0..lines.len())
        .filter(|&i| key_of(lines[i]).as_deref() == Some(name))
        .collect();
    let from = at.unwrap_or(1).saturating_sub(1);
    let idx = candidates
        .iter()
        .copied()
        .find(|&i| i >= from && fits(i))
        .or_else(|| candidates.iter().copied().find(|&i| fits(i)))
        .or_else(|| candidates.first().copied())
        .unwrap_or(from);
    let table = lines[..idx.min(lines.len())]
        .iter()
        .rev()
        .map(|l| l.trim())
        .find(|l| l.starts_with('['));
    let mut message = format!("unknown key `{name}` in {}", table.unwrap_or(top));
    if table.is_some() && LESSON_KEYS.contains(&name) {
        message.push_str(
            " — keys after a [table] header belong to that table; move it above [check]/[run]",
        );
    }
    (Some(first + idx), message)
}

/// Sorted subdirectories that are candidates for chapters, lessons or modules.
fn sorted_subdirs(dir: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir)? {
        let e = e?;
        if !e.file_type()?.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('_') || name.starts_with('.') {
            continue;
        }
        out.push((name, e.path()));
    }
    out.sort();
    Ok(out)
}

/// An `#` or `##` heading found by the Markdown parser, so headings inside
/// any kind of code fence (```, ~~~, longer fences) are never mistaken for one.
struct Heading {
    level: u8,
    text: String,
    /// Byte range of the heading line(s) in the source.
    start: usize,
    end: usize,
}

fn headings(md: &str) -> Vec<Heading> {
    use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
    let mut out = Vec::new();
    let mut open: Option<Heading> = None;
    for (ev, range) in Parser::new(md).into_offset_iter() {
        match ev {
            Event::Start(Tag::Heading { level, .. })
                if matches!(level, HeadingLevel::H1 | HeadingLevel::H2) =>
            {
                open = Some(Heading {
                    level: if level == HeadingLevel::H1 { 1 } else { 2 },
                    text: String::new(),
                    start: range.start,
                    end: range.end,
                });
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(mut h) = open.take() {
                    h.text = h.text.trim().to_string();
                    out.push(h);
                }
            }
            Event::Text(t) | Event::Code(t) => {
                if let Some(h) = open.as_mut() {
                    h.text.push_str(&t);
                }
            }
            _ => {}
        }
    }
    out
}

/// Text of the first `#` heading.
fn first_heading(md: &str) -> Option<String> {
    first_heading_in(&headings(md))
}

/// `first_heading` over headings already parsed by `headings`.
fn first_heading_in(hs: &[Heading]) -> Option<String> {
    hs.iter().find(|h| h.level == 1).map(|h| h.text.clone())
}

/// Whether there is a `## <text>` heading.
#[cfg(test)]
fn has_heading(md: &str, text: &str) -> bool {
    has_heading_in(&headings(md), text)
}

/// `has_heading` over headings already parsed by `headings`.
fn has_heading_in(hs: &[Heading], text: &str) -> bool {
    hs.iter().any(|h| h.level == 2 && h.text == text)
}

fn load_lesson(
    chapter_dir: &str,
    lesson_dir: &str,
    dir: &Path,
    diags: &mut Vec<Diagnostic>,
) -> Option<Lesson> {
    let file = dir.join("lesson.md");
    let text = match fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) => {
            diags.push(diag(&file, None, format!("cannot read lesson.md: {e}")));
            return None;
        }
    };
    let fm = match split_front_matter(&text) {
        Ok(f) => f,
        Err((line, msg)) => {
            diags.push(diag(&file, Some(line), msg));
            return None;
        }
    };
    let before = diags.len();

    let raw: Option<RawLesson> = match toml::from_str(&fm.toml) {
        Ok(r) => Some(r),
        Err(e) => {
            let (line, msg) = toml_error(&fm.toml, &e, fm.toml_first_line, "lesson front matter");
            let line = line.unwrap_or(fm.toml_first_line);
            diags.push(diag(&file, Some(line), msg));
            None
        }
    };

    let check_line = fm
        .toml
        .lines()
        .position(|l| l.trim_end() == "[check]")
        .map(|i| fm.toml_first_line + i)
        .unwrap_or(fm.toml_first_line);

    let mut nvim_config = NvimConfig::Clean;
    if let Some(r) = raw.as_ref().filter(|r| r.nvim_config.is_some()) {
        let line = Some(key_line(&fm.toml, "nvim_config", fm.toml_first_line));
        match r.nvim_config.as_deref() {
            Some("clean") => {}
            Some("lesson") => nvim_config = NvimConfig::Lesson,
            _ => diags.push(diag(
                &file,
                line,
                "nvim_config must be \"clean\" or \"lesson\"",
            )),
        }
        if r.work_area != WorkArea::Neovim {
            diags.push(diag(&file, line, "nvim_config is only for neovim lessons"));
        }
    }
    let setup_line = fm
        .toml
        .lines()
        .position(|l| l.trim_end() == "[setup]")
        .map(|i| fm.toml_first_line + i)
        .unwrap_or(fm.toml_first_line);
    if let Some((r, setup)) = raw.as_ref().and_then(|r| r.setup.as_ref().map(|s| (r, s))) {
        if r.work_area != WorkArea::Terminal {
            diags.push(diag(
                &file,
                Some(setup_line),
                "[setup] is only for terminal lessons",
            ));
        }
        if setup.run.is_empty() || setup.run[0].trim().is_empty() {
            diags.push(diag(
                &file,
                Some(setup_line),
                "[setup] needs `run`: a program and its arguments",
            ));
        }
        if !(1..=SETUP_MAX_SECS).contains(&setup.timeout_secs) {
            diags.push(diag(
                &file,
                Some(setup_line),
                format!("[setup] timeout_secs must be 1 to {SETUP_MAX_SECS}"),
            ));
        }
    }
    if let Some(r) = raw
        .as_ref()
        .filter(|r| r.run.is_some() && r.work_area != WorkArea::Editor)
    {
        let line = fm
            .toml
            .lines()
            .position(|l| l.trim_end() == "[run]")
            .map(|i| fm.toml_first_line + i);
        diags.push(diag(
            &file,
            line,
            format!(
                "[run] is only for editor lessons; this lesson's work_area is \"{}\"",
                serde_json::to_value(r.work_area)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default()
            ),
        ));
    }
    if let Some((key, message)) = raw
        .as_ref()
        .and_then(|r| r.run.as_ref())
        .and_then(RunSpec::problem)
    {
        let lines: Vec<&str> = fm.toml.lines().collect();
        let run_at = lines
            .iter()
            .position(|l| l.trim_end() == "[run]")
            .unwrap_or(0);
        let line = lines
            .iter()
            .enumerate()
            .skip(run_at)
            .find(|(_, l)| {
                key != "[run]"
                    && l.trim_start()
                        .strip_prefix(key)
                        .is_some_and(|rest| rest.trim_start().starts_with('='))
            })
            .map(|(i, _)| fm.toml_first_line + i)
            .unwrap_or(fm.toml_first_line + run_at);
        diags.push(diag(&file, Some(line), message));
    }

    // One test per type, each naming its own type (choice just below).
    if raw.as_ref().is_some_and(|r| {
        matches!(r.check, CheckSpec::Answers { .. }) && r.work_area != WorkArea::Answer
    }) {
        diags.push(diag(
            &file,
            Some(check_line),
            "an answers check needs work_area = \"answer\"",
        ));
    }
    if raw.as_ref().is_some_and(|r| {
        matches!(r.check, CheckSpec::Choice { .. }) && r.work_area != WorkArea::Answer
    }) {
        diags.push(diag(
            &file,
            Some(check_line),
            "a choice check needs work_area = \"answer\"",
        ));
    }
    if raw.as_ref().is_some_and(|r| {
        matches!(r.check, CheckSpec::Tool { .. }) && r.work_area != WorkArea::Answer
    }) {
        diags.push(diag(
            &file,
            Some(check_line),
            "a tool check needs work_area = \"answer\"",
        ));
    }

    let story = raw.as_ref().is_some_and(|r| r.work_area == WorkArea::Story);
    if story
        && raw
            .as_ref()
            .is_some_and(|r| !matches!(r.check, CheckSpec::Answer { .. }))
    {
        diags.push(diag(
            &file,
            Some(check_line),
            "a story lesson's final question needs an answer check",
        ));
    }

    let body_line = fm.toml_first_line + fm.toml.lines().count() + 1;
    // One Markdown parse serves the title and every required-heading check.
    let body_headings = headings(&fm.body);
    let title = first_heading_in(&body_headings);
    if title.is_none() {
        diags.push(diag(&file, Some(body_line), "missing `# ` title heading"));
    }
    // Without a parsed lesson the front matter still says which headings to
    // expect, and an unrecognised work area is reported once, by name,
    // rather than as every heading a lesson of some other kind would need.
    let declared = declared_work_area(&fm.toml);
    let required: &[&str] = match declared.as_deref() {
        _ if story => &["Brief", "Final question", "Hint"],
        Some("story") => &["Brief", "Final question", "Hint"],
        Some(w) if raw.is_none() && !WORK_AREAS.contains(&w) => &[],
        _ => &["Concept", "Example", "Try it", "Check"],
    };
    for h in required.iter().copied() {
        if !has_heading_in(&body_headings, h) {
            diags.push(diag(
                &file,
                Some(body_line),
                format!("missing `## {h}` heading"),
            ));
        }
    }

    if let Some(r) = &raw {
        for e in &r.editable {
            let p = Path::new(e);
            if escapes_folder(p) {
                let line = fm
                    .toml
                    .lines()
                    .position(|l| l.contains(e.as_str()))
                    .map(|i| fm.toml_first_line + i)
                    .unwrap_or(fm.toml_first_line);
                diags.push(diag(
                    &file,
                    Some(line),
                    format!("editable entry \"{e}\" must be a plain path inside the lesson folder"),
                ));
            }
        }
    }

    let key = raw.as_ref().map(|r| match &r.key {
        Some(k) => (k.clone(), key_line(&fm.toml, "key", fm.toml_first_line)),
        None => (lesson_dir.to_string(), fm.toml_first_line),
    });
    if let Some((k, line)) = &key {
        if !is_identifier(k) {
            diags.push(diag(
                &file,
                Some(*line),
                format!("lesson key \"{k}\" must use only letters, digits, `_` and `-` (set `key` or rename the folder)"),
            ));
        }
    }

    let story_data = if story {
        match load_story(dir) {
            Ok(s) => Some(Arc::new(s)),
            Err(ds) => {
                diags.extend(ds);
                None
            }
        }
    } else {
        None
    };

    if diags.len() > before {
        return None;
    }
    let raw = raw?;
    Some(Lesson {
        key: key?.0,
        dir: dir.to_path_buf(),
        file,
        chapter_dir: chapter_dir.to_string(),
        lesson_dir: lesson_dir.to_string(),
        title: title?,
        body_md: fm.body,
        body_line,
        revision: raw.revision,
        work_area: raw.work_area,
        editable: raw.editable,
        check: raw.check,
        check_line,
        run: raw.run,
        project: raw.project,
        project_line: key_line(&fm.toml, "project", fm.toml_first_line),
        builds_on: raw.builds_on,
        builds_on_line: key_line(&fm.toml, "builds_on", fm.toml_first_line),
        nvim_config,
        needs_setup: raw.needs_setup,
        needs_setup_line: key_line(&fm.toml, "needs_setup", fm.toml_first_line),
        story: story_data,
        setup: raw.setup,
        setup_line,
    })
}

pub fn load_module(root: &Path) -> Result<Module, Vec<Diagnostic>> {
    let mut diags = Vec::new();
    let manifest = root.join("module.toml");
    let raw = match fs::read_to_string(&manifest) {
        Ok(t) => match toml::from_str::<RawModule>(&t) {
            Ok(r) if !is_identifier(&r.id) => {
                diags.push(diag(
                    &manifest,
                    Some(key_line(&t, "id", 1)),
                    format!(
                        "module id \"{}\" must use only letters, digits, `_` and `-`",
                        r.id
                    ),
                ));
                None
            }
            Ok(r) => {
                let mut ok = true;
                if let Some(g) = r.glyph.as_deref().filter(|g| !valid_glyph(g)) {
                    diags.push(diag(
                        &manifest,
                        Some(key_line(&t, "glyph", 1)),
                        format!("`glyph` \"{g}\" must be 1 to 3 visible characters"),
                    ));
                    ok = false;
                }
                if let Some(a) = r.accent.as_deref().filter(|a| !valid_accent(a)) {
                    diags.push(diag(
                        &manifest,
                        Some(key_line(&t, "accent", 1)),
                        format!("`accent` \"{a}\" must be a colour like #7DCFFF"),
                    ));
                    ok = false;
                }
                ok.then(|| (r, t.clone()))
            }
            Err(e) => {
                let (line, msg) = toml_error(&t, &e, 1, "module.toml");
                diags.push(diag(&manifest, line, msg));
                None
            }
        },
        Err(e) => {
            diags.push(diag(
                &manifest,
                None,
                format!("cannot read module.toml: {e}"),
            ));
            None
        }
    };

    let mut chapters = Vec::new();
    // Keys a lesson that failed to load would have had, so `builds_on`
    // naming it can say so instead of "there is no lesson".
    let mut failed: HashSet<String> = HashSet::new();
    match sorted_subdirs(root) {
        Ok(dirs) => {
            for (cname, cpath) in dirs {
                if cname == "solutions" || cname == crate::image::ASSETS_DIR {
                    continue;
                }
                let cfile = cpath.join("_chapter.md");
                let (title, intro) = match fs::read_to_string(&cfile) {
                    Ok(t) => {
                        let (title, intro) = read_chapter(&cfile, &t, &mut diags);
                        let title = title.unwrap_or_else(|| {
                            diags.push(diag(&cfile, None, "missing `# ` chapter title"));
                            cname.clone()
                        });
                        (title, intro)
                    }
                    Err(e) => {
                        diags.push(diag(&cfile, None, format!("cannot read _chapter.md: {e}")));
                        (cname.clone(), false)
                    }
                };
                let mut lessons = Vec::new();
                match sorted_subdirs(&cpath) {
                    Ok(ldirs) => {
                        for (lname, lpath) in ldirs {
                            match load_lesson(&cname, &lname, &lpath, &mut diags) {
                                Some(l) => lessons.push(l),
                                None => failed.extend(failed_lesson_keys(&lname, &lpath)),
                            }
                        }
                    }
                    Err(e) => diags.push(diag(&cpath, None, format!("cannot read chapter: {e}"))),
                }
                chapters.push(Chapter {
                    dir: cname,
                    title,
                    lessons,
                    intro,
                });
            }
        }
        Err(e) => diags.push(diag(root, None, format!("cannot read module: {e}"))),
    }

    let mut seen = HashSet::new();
    for l in chapters.iter().flat_map(|c| c.lessons.iter()) {
        if !seen.insert(l.key.clone()) {
            diags.push(diag(
                &l.file,
                None,
                format!("duplicate lesson key `{}` in this module", l.key),
            ));
        }
    }

    diags.extend(builds_on_errors(&chapters, &failed));
    if let Some((r, _)) = &raw {
        diags.extend(intro_errors(root, &r.certificate, &chapters));
    }
    if let Some((r, text)) = &raw {
        diags.extend(certificate_errors(
            &manifest,
            text,
            &r.certificate,
            &chapters,
            &failed,
        ));
    }

    match raw.map(|(r, _)| r) {
        Some(r) if diags.is_empty() => Ok(Module {
            id: r.id,
            version: r.version,
            title: r.title,
            kind: r.kind,
            summary: r.summary,
            requires: r.requires,
            glyph: r.glyph,
            accent: r.accent,
            certificate: r.certificate,
            root: root.to_path_buf(),
            chapters,
        }),
        _ => Err(diags),
    }
}

/// The keys a lesson that failed to load could have: its folder name (the
/// default key) and any top-level `key = "…"` line in its front matter,
/// read loosely because the front matter itself may be what's broken.
fn failed_lesson_keys(lesson_dir: &str, dir: &Path) -> Vec<String> {
    let mut keys = vec![lesson_dir.to_string()];
    let Ok(text) = fs::read_to_string(dir.join("lesson.md")) else {
        return keys;
    };
    let re = regex::Regex::new(r#"^\s*key\s*=\s*["']([^"']*)["']\s*$"#).expect("valid pattern");
    let explicit = text
        .lines()
        .skip_while(|l| l.trim_end() != "+++")
        .skip(1)
        .take_while(|l| l.trim_end() != "+++" && !l.trim_start().starts_with('['))
        .find_map(|l| re.captures(l).map(|c| c[1].to_string()));
    keys.extend(explicit);
    keys
}

/// A certificate phrase is 1 to [`MAX_PHRASE_CHARS`] characters, not all
/// spaces, with no control characters.
fn valid_phrase(p: &str) -> bool {
    let n = p.chars().count();
    (1..=MAX_PHRASE_CHARS).contains(&n) && !p.trim().is_empty() && !p.chars().any(char::is_control)
}

/// The `[certificate]` table's problems: a phrase out of bounds, and a
/// `complete_when` that is empty, repeats a key or names no lesson here.
fn certificate_errors(
    manifest: &Path,
    toml: &str,
    spec: &CertificateSpec,
    chapters: &[Chapter],
    failed: &HashSet<String>,
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if let Some(p) = spec.phrase.as_deref().filter(|p| !valid_phrase(p)) {
        out.push(diag(
            manifest,
            Some(key_line(toml, "phrase", 1)),
            format!(
                "`phrase` must be 1 to {MAX_PHRASE_CHARS} characters, with no control characters (got {p:?})"
            ),
        ));
    }
    let Some(keys) = &spec.complete_when else {
        return out;
    };
    let line = Some(key_line(toml, "complete_when", 1));
    if keys.is_empty() {
        out.push(diag(
            manifest,
            line,
            "`complete_when` must list at least one lesson key; leave it out to need every lesson",
        ));
    }
    let mut seen = HashSet::new();
    for k in keys {
        if !seen.insert(k) {
            out.push(diag(
                manifest,
                line,
                format!("`complete_when` names \"{k}\" twice"),
            ));
            continue;
        }
        let here = chapters
            .iter()
            .flat_map(|c| c.lessons.iter())
            .any(|l| l.key == *k);
        if here {
            continue;
        }
        let problem = if failed.contains(k) {
            format!("`complete_when` names \"{k}\", which failed to load — fix that lesson's errors first")
        } else {
            format!("`complete_when` names \"{k}\", but there is no lesson \"{k}\" in this module")
        };
        out.push(diag(manifest, line, problem));
    }
    out
}

/// Where `intro = true` may be: only in a module with `complete_when`, on
/// chapters before every route chapter and before the closing part (the
/// chapter holding a `complete_when` lesson, and those after it).
fn intro_errors(root: &Path, spec: &CertificateSpec, chapters: &[Chapter]) -> Vec<Diagnostic> {
    let closing_at = spec.complete_when.as_ref().and_then(|keys| {
        chapters
            .iter()
            .position(|c| c.lessons.iter().any(|l| keys.contains(&l.key)))
    });
    let mut out = Vec::new();
    let mut route_seen = false;
    for (i, c) in chapters.iter().enumerate() {
        let file = root.join(&c.dir).join("_chapter.md");
        let closing = closing_at.is_some_and(|at| i >= at);
        if !c.intro {
            route_seen |= !closing;
            continue;
        }
        let problem = if closing_at.is_none() {
            "`intro` needs routes: `[certificate] complete_when` in module.toml naming the lesson they end on"
        } else if closing {
            "`intro` can't be on the closing part (the chapter holding a `complete_when` lesson, or one after it)"
        } else if route_seen {
            "an `intro` chapter must come before every route chapter"
        } else {
            continue;
        };
        out.push(diag(&file, None, problem));
    }
    out
}

/// `builds_on` may only name lessons that come earlier in this module.
fn builds_on_errors(chapters: &[Chapter], failed: &HashSet<String>) -> Vec<Diagnostic> {
    let order: Vec<&Lesson> = chapters.iter().flat_map(|c| c.lessons.iter()).collect();
    let mut out = Vec::new();
    for (i, l) in order.iter().enumerate() {
        for k in &l.builds_on {
            let problem = if *k == l.key {
                format!("`builds_on` names \"{k}\": a lesson can't build on itself")
            } else {
                match order.iter().position(|o| o.key == *k) {
                    Some(at) if at < i => continue,
                    Some(_) => format!(
                        "`builds_on` names \"{k}\", which comes later in the module — name only earlier lessons"
                    ),
                    None if failed.contains(k) => format!(
                        "`builds_on` names \"{k}\", which failed to load — fix that lesson's errors first"
                    ),
                    None => format!("`builds_on` names \"{k}\", but there is no lesson \"{k}\" in this module"),
                }
            };
            out.push(diag(&l.file, Some(l.builds_on_line), problem));
        }
    }
    out
}

pub fn load_modules(dir: &Path) -> (Vec<Module>, Vec<Diagnostic>) {
    let (mods, diags, _) = load_folder(dir);
    (mods, diags)
}

/// [`load_modules`], and every id a folder there claimed (with one of its
/// folders), duplicates that loaded for neither included.
fn load_folder(dir: &Path) -> (Vec<Module>, Vec<Diagnostic>, HashMap<String, PathBuf>) {
    let mut mods = Vec::new();
    let mut diags = Vec::new();
    match sorted_subdirs(dir) {
        Ok(dirs) => {
            for (_, path) in dirs {
                match load_module(&path) {
                    Ok(m) => mods.push(m),
                    Err(mut d) => diags.append(&mut d),
                }
            }
        }
        Err(e) => diags.push(diag(dir, None, format!("cannot read modules dir: {e}"))),
    }
    let claimed: HashMap<String, PathBuf> = mods
        .iter()
        .map(|m| (m.id.clone(), m.root.clone()))
        .collect();
    // Two folders claiming one id would share progress and URLs; neither wins.
    let mut dupes = HashSet::new();
    for (i, m) in mods.iter().enumerate() {
        if let Some(first) = mods[..i].iter().find(|o| o.id == m.id) {
            dupes.insert(m.id.clone());
            diags.push(diag(
                &m.root.join("module.toml"),
                None,
                format!(
                    "duplicate module id `{}` (also used by {})",
                    m.id,
                    first.root.display()
                ),
            ));
        }
    }
    mods.retain(|m| !dupes.contains(&m.id));
    (mods, diags, claimed)
}

/// Where the local app keeps downloaded modules: `{data}/modules`, one
/// `<id>@<version>` folder each.
pub fn downloads_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("modules")
}

/// A module version, `MAJOR.MINOR.PATCH` compared numerically. Anything
/// else (a pre-release, a missing part, a sign, a leading zero such as
/// `01`, which would make `1.0.1` and `1.0.01` two names for one version)
/// is `None`.
pub fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let mut parts = [0u64; 3];
    let mut it = v.split('.');
    for part in &mut parts {
        let p = it.next()?;
        if p.is_empty()
            || !p.bytes().all(|b| b.is_ascii_digit())
            || (p.len() > 1 && p.starts_with('0'))
        {
            return None;
        }
        *part = p.parse().ok()?;
    }
    it.next()
        .is_none()
        .then_some((parts[0], parts[1], parts[2]))
}

/// What the local app loads (design §3.4): its modules folder, plus the
/// highest version of each downloaded module.
pub struct Library {
    pub modules: Vec<Module>,
    pub errors: Vec<Diagnostic>,
    /// Not problems: each older downloaded version, kept on disk unloaded.
    pub notes: Vec<Diagnostic>,
}

/// One `{data}/modules/<id>@<version>` folder.
struct Download {
    id: String,
    version: String,
    parsed: Option<(u64, u64, u64)>,
    path: PathBuf,
}

/// A staging folder older than this was left by an install that was cut
/// short (a live one takes seconds).
pub const STALE_STAGING: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// Removes `path` if it is a real folder (never a link) last changed more
/// than [`STALE_STAGING`] ago and no live install holds it
/// ([`crate::sync::bundle::is_held`]): a long vetting job's folder is
/// never swept from under it. Best effort: a failure leaves it for next
/// time.
pub(crate) fn sweep_stale_staging(path: &Path) {
    if crate::sync::bundle::is_held(path) {
        return;
    }
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    let old = meta
        .modified()
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age > STALE_STAGING);
    if meta.is_dir() && old {
        // `remove_dir_all` doesn't follow links inside the folder either.
        let _ = fs::remove_dir_all(path);
    }
}

/// The highest version of each module in `dir` (`<id>@<version>` folders).
/// A version that doesn't parse sorts below every parsed one and is
/// reported, never loaded; when the highest fails to load, the next one
/// down is tried. Older versions stay on disk, each noted once.
fn load_downloads(dir: &Path) -> Library {
    let mut lib = Library {
        modules: Vec::new(),
        errors: Vec::new(),
        notes: Vec::new(),
    };
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return lib,
        Err(e) => {
            lib.errors
                .push(diag(dir, None, format!("cannot read downloads: {e}")));
            return lib;
        }
    };
    let mut by_id: HashMap<String, Vec<Download>> = HashMap::new();
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        // `.staging-*`: an install in progress, or one that was cut short.
        if name.starts_with('.') {
            if name.starts_with(".staging-") {
                sweep_stale_staging(&e.path());
            }
            continue;
        }
        let path = e.path();
        // `file_type` doesn't follow links: a link is never loaded.
        match e.file_type() {
            Ok(t) if t.is_dir() => {}
            Ok(t) if t.is_symlink() => {
                lib.errors.push(diag(
                    &path,
                    None,
                    "is a symbolic link; a downloaded module must be a real folder",
                ));
                continue;
            }
            _ => continue,
        }
        let Some((id, version)) = name
            .split_once('@')
            .filter(|(id, v)| is_identifier(id) && !v.is_empty())
        else {
            lib.errors.push(diag(
                &path,
                None,
                "isn't a downloaded module folder (named <id>@<version>)",
            ));
            continue;
        };
        let parsed = parse_version(version);
        if parsed.is_none() {
            lib.errors.push(diag(
                &path,
                None,
                format!("version \"{version}\" isn't MAJOR.MINOR.PATCH, so it isn't loaded"),
            ));
            continue;
        }
        by_id.entry(id.to_string()).or_default().push(Download {
            id: id.to_string(),
            version: version.to_string(),
            parsed,
            path,
        });
    }
    let mut ids: Vec<String> = by_id.keys().cloned().collect();
    ids.sort();
    for id in ids {
        let mut versions = by_id.remove(&id).unwrap_or_default();
        versions.sort_by(|a, b| b.parsed.cmp(&a.parsed));
        let mut loaded: Option<String> = None;
        for d in versions {
            if let Some(newer) = &loaded {
                lib.notes.push(diag(
                    &d.path,
                    None,
                    format!(
                        "{} {} is an older download, kept on disk but not loaded ({newer} is)",
                        d.id, d.version
                    ),
                ));
                continue;
            }
            match load_module(&d.path) {
                Ok(m) if m.id == d.id && m.version == d.version => {
                    loaded = Some(m.version.clone());
                    lib.modules.push(m);
                }
                Ok(m) => lib.errors.push(diag(
                    &d.path.join("module.toml"),
                    None,
                    format!(
                        "the folder says {}@{} but module.toml says {}@{}",
                        d.id, d.version, m.id, m.version
                    ),
                )),
                Err(mut e) => lib.errors.append(&mut e),
            }
        }
    }
    lib
}

/// The local app's library: `modules_dir`, plus the downloads in
/// `{data_dir}/modules` when `data_dir` is given. A module id in both
/// loads from `modules_dir` (an author's folder overrides a download), and
/// the clash is reported once. Two folders in `modules_dir` with one id
/// still load neither, and a download with that id doesn't load either.
pub fn load_library(modules_dir: &Path, data_dir: Option<&Path>) -> Library {
    let (mut modules, mut errors, claimed) = load_folder(modules_dir);
    let mut notes = Vec::new();
    if let Some(data) = data_dir {
        let downloads = load_downloads(&downloads_dir(data));
        errors.extend(downloads.errors);
        notes = downloads.notes;
        for m in downloads.modules {
            match claimed.get(&m.id) {
                Some(folder) => errors.push(diag(
                    &m.root.join("module.toml"),
                    None,
                    format!(
                        "module `{}` is also in {}, which wins over a download",
                        m.id,
                        folder.display()
                    ),
                )),
                None => modules.push(m),
            }
        }
    }
    Library {
        modules,
        errors,
        notes,
    }
}

/// The prefix of a version folder start-up moved aside under
/// `{data}/courses` because no `cm_versions` row names it
/// (`.orphan-<unix>-<id>-<version>`): never loaded, swept or run, and
/// kept until an operator deletes or restores it.
pub const ORPHAN_PREFIX: &str = ".orphan-";

/// Where the server keeps imported courses (Plan 2e): `{data}/courses`,
/// one `<id>/<version>` folder per installed version.
pub fn courses_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("courses")
}

/// The server's imported courses: exactly the version `active` names for
/// each id, from `{courses_dir}/<id>/<version>`. Every other folder on
/// disk (a ready update, an older version, a version folder whose row was
/// never written, an [`ORPHAN_PREFIX`] folder) is ignored, a link is never
/// followed, and `.staging-*` folders older than [`STALE_STAGING`] are
/// swept, as [`load_downloads`] does.
pub fn load_installed(courses_dir: &Path, active: &HashMap<String, String>) -> Library {
    let mut lib = Library {
        modules: Vec::new(),
        errors: Vec::new(),
        notes: Vec::new(),
    };
    // `{data}/courses` itself may not be a link: nothing behind one loads.
    match fs::symlink_metadata(courses_dir) {
        Ok(m) if !m.is_dir() => {
            lib.errors.push(diag(
                courses_dir,
                None,
                "is a symbolic link or not a folder, so no imported course is loaded",
            ));
            return lib;
        }
        _ => {}
    }
    match fs::read_dir(courses_dir) {
        Ok(entries) => {
            for e in entries.flatten() {
                let name = e.file_name();
                if name.to_string_lossy().starts_with(".staging-") {
                    sweep_stale_staging(&e.path());
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => lib
            .errors
            .push(diag(courses_dir, None, format!("cannot read courses: {e}"))),
    }
    let mut ids: Vec<&String> = active.keys().collect();
    ids.sort();
    for id in ids {
        let version = &active[id];
        let path = courses_dir.join(id).join(version);
        if !is_identifier(id) || parse_version(version).is_none() {
            lib.errors.push(diag(
                &path,
                None,
                format!("{id} {version} isn't a valid course id and version, so it isn't loaded"),
            ));
            continue;
        }
        // Neither the id folder nor the version folder may be a link.
        let real = |p: &Path| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
        if !real(&courses_dir.join(id)) || !real(&path) {
            lib.errors.push(diag(
                &path,
                None,
                format!("course {id} {version} is active but its folder is missing or not a real folder"),
            ));
            continue;
        }
        match load_module(&path) {
            Ok(m) if &m.id == id && &m.version == version => lib.modules.push(m),
            Ok(m) => lib.errors.push(diag(
                &path.join("module.toml"),
                None,
                format!(
                    "the folder says {id} {version} but module.toml says {}@{}",
                    m.id, m.version
                ),
            )),
            Err(mut e) => lib.errors.append(&mut e),
        }
    }
    lib
}

/// Every id a folder in `modules_dir` claims, whether or not it loads:
/// the `id` in its `module.toml` when that much parses, else the folder's
/// name. Duplicates are included. These ids are reserved for the server's
/// `--modules` folder: an import may not take one.
fn bundled_claims(modules_dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(dirs) = sorted_subdirs(modules_dir) else {
        return Vec::new();
    };
    dirs.into_iter()
        .map(|(name, path)| {
            let id = fs::read_to_string(path.join("module.toml"))
                .ok()
                .and_then(|t| t.parse::<toml::Table>().ok())
                .and_then(|t| t.get("id").and_then(|v| v.as_str()).map(str::to_string))
                .unwrap_or(name);
            (id, path)
        })
        .collect()
}

/// The ids the server's `--modules` folder claims ([`bundled_claims`]),
/// for the version rules: taken from the folders, not from what loaded.
/// None without the flag: the deployed server has no such folder (Plan
/// 2e.1), so nothing is reserved.
pub fn bundled_ids(modules_dir: Option<&Path>) -> HashSet<String> {
    modules_dir
        .map(bundled_claims)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

/// Why a course from the server's `--modules` folder can't be changed by
/// a course route (409).
pub fn modules_flag_refusal(id: &str) -> String {
    format!("{id} is loaded from the server's --modules folder, so it can't be changed here")
}

/// The server's library (Plan 2e): the `--modules` folder first, when one
/// is given (a developer's or a test's; the deployed server has none,
/// Plan 2e.1), then the active imports ([`load_installed`]). An import
/// whose id a `--modules` folder claims, including a duplicated id that
/// loads for neither, isn't loaded, and the clash is reported once,
/// naming the import: those ids are reserved, so the `--modules` folder
/// wins.
pub fn load_server_library(
    modules_dir: Option<&Path>,
    courses_dir: &Path,
    active: &HashMap<String, String>,
) -> Library {
    let (mut modules, mut errors, mut claimed) = match modules_dir {
        Some(dir) => load_folder(dir),
        None => (Vec::new(), Vec::new(), HashMap::new()),
    };
    // A `--modules` folder that fails to load still reserves its id.
    if let Some(dir) = modules_dir {
        for (id, folder) in bundled_claims(dir) {
            claimed.entry(id).or_insert(folder);
        }
    }
    let imports = load_installed(courses_dir, active);
    errors.extend(imports.errors);
    for m in imports.modules {
        match claimed.get(&m.id) {
            Some(folder) => errors.push(diag(
                &m.root.join("module.toml"),
                None,
                format!(
                    "imported course `{}` {} isn't loaded: {} has that id in the server's --modules folder, and those ids are reserved",
                    m.id,
                    m.version,
                    folder.display()
                ),
            )),
            None => modules.push(m),
        }
    }
    Library {
        modules,
        errors,
        notes: imports.notes,
    }
}

/// What the learner sees of a lesson body (design §3.7): the body without its
/// `## Check` and `## Hint` sections, and the hint's text on its own. A
/// section runs from its heading to the next `#` or `##` heading.
pub fn learner_sections(body: &str) -> (String, Option<String>) {
    let hs = headings(body);
    let mut shown = String::new();
    let mut hint: Option<String> = None;
    // Text before the first heading is always shown.
    shown.push_str(&body[..hs.first().map_or(body.len(), |h| h.start)]);
    for (i, h) in hs.iter().enumerate() {
        let next = hs.get(i + 1).map_or(body.len(), |n| n.start);
        match (h.level, h.text.as_str()) {
            (2, "Check") => {}
            (2, "Hint") => hint
                .get_or_insert_with(String::new)
                .push_str(&body[h.end..next]),
            _ => shown.push_str(&body[h.start..next]),
        }
    }
    (shown, hint.filter(|h| !h.trim().is_empty()))
}

/// A story lesson's body as the player shows it (Adventure_Design §3.2):
/// the shown body without its `## Brief` and `## Final question`, and each
/// of those sections' text on its own (the final question waits for a
/// good ending). Takes what [`learner_sections`] shows.
pub struct StorySections {
    pub rest: String,
    pub brief: Option<String>,
    pub final_question: Option<String>,
}

pub fn story_sections(shown: &str) -> StorySections {
    let hs = headings(shown);
    let mut out = StorySections {
        rest: shown[..hs.first().map_or(shown.len(), |h| h.start)].to_string(),
        brief: None,
        final_question: None,
    };
    for (i, h) in hs.iter().enumerate() {
        let next = hs.get(i + 1).map_or(shown.len(), |n| n.start);
        let slot = match (h.level, h.text.as_str()) {
            (2, "Brief") => &mut out.brief,
            (2, "Final question") => &mut out.final_question,
            _ => {
                out.rest.push_str(&shown[h.start..next]);
                continue;
            }
        };
        slot.get_or_insert_with(String::new)
            .push_str(&shown[h.end..next]);
    }
    out
}

/// The OS names a lesson body's blocks may use (design section 3.4).
pub const OS_NAMES: [&str; 6] = [
    "windows",
    "macos",
    "linux-apt",
    "linux-dnf",
    "linux-pacman",
    "linux-other",
];

/// A lesson body cut at its OS block markers ([`os_blocks`]).
#[derive(Debug, Default)]
pub struct OsBlocks {
    /// The body in order: unmarked text (`None`) and each block's text with
    /// its OS name, markers left out.
    pub segments: Vec<(Option<String>, String)>,
    /// Authoring mistakes, as (0-based line of the body, message).
    pub problems: Vec<(usize, String)>,
}

/// What a marker line is: `<!-- os: <name> -->` opens a block, `<!-- /os
/// -->` closes it. HTML comments, so the markers read as nothing on
/// GitHub and survive the loader's heading rules.
enum Marker<'a> {
    Open(&'a str),
    Close,
}

/// Indented four spaces or more (or by a tab) a line is code in an
/// indented code block, never a marker.
fn marker(line: &str) -> Option<Marker<'_>> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent >= 4 || line.trim_start_matches(' ').starts_with('\t') {
        return None;
    }
    let inner = line
        .trim()
        .strip_prefix("<!--")?
        .strip_suffix("-->")?
        .trim();
    if inner == "/os" {
        return Some(Marker::Close);
    }
    let name = inner.strip_prefix("os:")?.trim();
    (!name.is_empty() && !name.contains(char::is_whitespace)).then_some(Marker::Open(name))
}

/// The fence a line opens or closes: its character and length (``` or ~~~,
/// three or more, indented at most three spaces).
fn fence(line: &str) -> Option<(char, usize)> {
    let t = line.trim_end_matches(['\n', '\r']);
    let indent = t.len() - t.trim_start_matches(' ').len();
    let t = t.trim_start_matches(' ');
    let c = t.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let n = t.chars().take_while(|x| *x == c).count();
    (indent <= 3 && n >= 3).then_some((c, n))
}

/// Cuts `md` at its OS block markers (design section 3.4). A block may
/// not nest or hold a heading; markers inside a code fence are text.
/// Problems: an unknown name, a nested, unclosed or unopened block, a
/// heading inside a block, and a body with blocks that doesn't cover
/// `windows`, `macos` and either `linux-other` or all three other Linux
/// names. However broken, the segments are what the page shows: an
/// unknown name is a block no OS picks, a nested marker is dropped, and an
/// unclosed block runs to the end.
pub fn os_blocks(md: &str) -> OsBlocks {
    let mut out = OsBlocks::default();
    let mut text = String::new();
    // The open block: its name and the line it opened at.
    let mut open: Option<(String, usize)> = None;
    let mut fenced: Option<(char, usize)> = None;
    let mut used = HashSet::new();
    // Each block's opening line and text, in order.
    let mut blocks: Vec<(usize, String)> = Vec::new();
    for (i, line) in md.split_inclusive('\n').enumerate() {
        if let Some((c, n)) = fenced {
            let closes = fence(line).is_some_and(|(c2, n2)| c2 == c && n2 >= n)
                && line.trim().chars().all(|x| x == c);
            if closes {
                fenced = None;
            }
            text.push_str(line);
            continue;
        }
        if let Some(f) = fence(line) {
            fenced = Some(f);
            text.push_str(line);
            continue;
        }
        match marker(line) {
            None => text.push_str(line),
            Some(Marker::Open(name)) => {
                if let Some((outer, at)) = &open {
                    out.problems.push((
                        i,
                        format!(
                            "nested OS block: `<!-- os: {name} -->` is inside the {outer} block opened at body line {} — close that one with `<!-- /os -->` first",
                            at + 1
                        ),
                    ));
                    continue;
                }
                if OS_NAMES.contains(&name) {
                    used.insert(name.to_string());
                } else {
                    out.problems.push((
                        i,
                        format!(
                            "unknown OS `{name}` in an OS block — use {}",
                            OS_NAMES.join(", ")
                        ),
                    ));
                }
                out.segments.push((None, std::mem::take(&mut text)));
                open = Some((name.to_string(), i));
            }
            Some(Marker::Close) => match open.take() {
                Some((name, at)) => {
                    blocks.push((at, text.clone()));
                    out.segments.push((Some(name), std::mem::take(&mut text)));
                }
                None => out.problems.push((
                    i,
                    "`<!-- /os -->` with no open block: each block starts with `<!-- os: <name> -->`".to_string(),
                )),
            },
        }
    }
    match open {
        Some((name, at)) => {
            out.problems.push((
                at,
                format!("the {name} OS block isn't closed: end it with `<!-- /os -->`"),
            ));
            // Its headings are the sections after it, not its own: not reported.
            out.segments.push((Some(name), text));
        }
        None => out.segments.push((None, text)),
    }
    out.segments.retain(|(os, t)| os.is_some() || !t.is_empty());
    for (at, t) in &blocks {
        if headings_any(t) {
            out.problems.push((
                *at,
                "heading inside an OS block: a block holds steps for one OS, never a section — put the heading outside it".to_string(),
            ));
        }
    }
    if !used.is_empty() {
        let mut missing: Vec<&str> = ["windows", "macos"]
            .into_iter()
            .filter(|n| !used.contains(*n))
            .collect();
        let linux = ["linux-apt", "linux-dnf", "linux-pacman"];
        if !used.contains("linux-other") && !linux.iter().all(|n| used.contains(*n)) {
            missing.push("linux-other");
        }
        if !missing.is_empty() {
            out.problems.push((
                0,
                format!(
                    "a body with OS blocks needs windows, macos and either linux-other or all of linux-apt, linux-dnf and linux-pacman; missing: {}",
                    missing.join(", ")
                ),
            ));
        }
    }
    out
}

/// Whether `md` has a heading of any level.
fn headings_any(md: &str) -> bool {
    use pulldown_cmark::{Event, Parser, Tag};
    Parser::new(md).any(|e| matches!(e, Event::Start(Tag::Heading { .. })))
}

#[cfg(test)]
mod tests {
    use super::learner_sections;
    use super::{first_heading, read_chapter};
    use std::path::Path;

    /// Apps before 0.20 read `_chapter.md` with `first_heading` alone: a
    /// chapter with front matter still gives them its title (Plan 22, T2).
    #[test]
    fn chapter_front_matter_keeps_the_title_for_older_apps() {
        let text = "+++\nintro = true\n+++\n# Before you start\n";
        assert_eq!(first_heading(text).as_deref(), Some("Before you start"));
        let mut diags = Vec::new();
        let (title, intro) = read_chapter(Path::new("_chapter.md"), text, &mut diags);
        assert_eq!(title.as_deref(), Some("Before you start"));
        assert!(intro && diags.is_empty(), "{diags:?}");
    }

    /// The fields serde lists for an unknown key in `T`.
    fn serde_fields<T: serde::de::DeserializeOwned>(toml_text: &str) -> Vec<String> {
        let Err(e) = toml::from_str::<T>(toml_text) else {
            panic!("an unknown key was accepted");
        };
        let msg = e.message().to_string();
        let (_, rest) = msg
            .split_once("expected one of")
            .unwrap_or_else(|| panic!("no field list in {msg:?}"));
        rest.split('`')
            .skip(1)
            .step_by(2)
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn module_key_constants_match_serde() {
        let module = serde_fields::<super::RawModule>("zz_unknown = 1\n");
        assert_eq!(module, super::MODULE_TOML_KEYS);
        let lesson = serde_fields::<super::RawLesson>("zz_unknown = 1\n");
        assert_eq!(lesson, super::LESSON_FRONT_MATTER_KEYS);
        // The keys a table header swallows are the top-level ones, not
        // the tables themselves.
        for k in super::LESSON_KEYS {
            assert!(super::LESSON_FRONT_MATTER_KEYS.contains(&k), "{k}");
        }
        assert_eq!(
            super::LESSON_KEYS.len() + 3,
            super::LESSON_FRONT_MATTER_KEYS.len()
        );
    }

    #[test]
    fn hides_check_and_lifts_hint() {
        let body =
            "# T\n\n## Concept\n\nC.\n\n## Hint\n\nH.\n\n## Check\n\nSecret.\n\n## After\n\nA.\n";
        let (shown, hint) = learner_sections(body);
        assert_eq!(shown, "# T\n\n## Concept\n\nC.\n\n## After\n\nA.\n");
        assert_eq!(hint.as_deref(), Some("\nH.\n\n"));
    }

    #[test]
    fn headings_inside_code_fences_are_text() {
        let body = "## Concept\n\n```\n## Check\nnot a heading\n```\n\n## Check\n\nSecret.\n";
        let (shown, hint) = learner_sections(body);
        assert!(shown.contains("not a heading"), "{shown}");
        assert!(!shown.contains("Secret"), "{shown}");
        assert_eq!(hint, None);
    }

    #[test]
    fn tilde_fence_inside_check_does_not_leak() {
        let body = "## Concept\n\nC.\n\n## Check\n\n~~~\n# comment\n~~~\n\nSecret.\n";
        let (shown, _) = learner_sections(body);
        assert_eq!(shown, "## Concept\n\nC.\n\n", "{shown}");
    }

    #[test]
    fn four_backtick_fence_hides_inner_heading() {
        let body = "## Concept\n\n````\n```\n## Check\n```\n````\n\nStill shown.\n";
        let (shown, _) = learner_sections(body);
        assert!(shown.contains("Still shown."), "{shown}");
    }

    #[test]
    fn fenced_heading_does_not_count_as_present() {
        assert!(!super::has_heading("~~~\n## Check\n~~~\n", "Check"));
        assert!(super::has_heading("# T\n\n## Check\n\nx\n", "Check"));
        assert_eq!(
            super::first_heading("~~~\n# Not\n~~~\n\n# Real\n").as_deref(),
            Some("Real")
        );
    }

    #[test]
    fn parsed_once_headings_match_the_per_call_helpers() {
        let docs = [
            "# Title\n\n## Concept\n\nx\n\n## Check\n",
            "## Concept\n\nno title here\n",
            "~~~\n# Not\n## Check\n~~~\n\n```\n# Nor\n```\n\n# Real\n",
            "",
        ];
        for md in docs {
            let hs = super::headings(md);
            assert_eq!(super::first_heading_in(&hs), super::first_heading(md));
            for t in ["Concept", "Check", "Example"] {
                assert_eq!(super::has_heading_in(&hs, t), super::has_heading(md, t));
            }
        }
        assert_eq!(super::first_heading_in(&super::headings(docs[1])), None);
        assert!(!super::has_heading_in(&super::headings(docs[2]), "Check"));
    }

    #[test]
    fn check_subheadings_stay_hidden() {
        let (shown, _) = learner_sections("## Check\n\n### Detail\n\nSecret.\n");
        assert_eq!(shown, "");
    }
}
