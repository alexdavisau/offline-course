use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::module::{Lesson, RunForm, RunSpec, WorkArea};

pub mod answer;
pub mod choice;
pub mod command;
pub mod exec;
pub mod files;
#[cfg(all(feature = "local", feature = "sandbox"))]
pub mod local_exec;
pub mod sql;
pub mod sqlrun;
pub mod tool;

/// The whole time a `criteria` check (a lesson's goals) may take, across
/// every goal: well under the 100 s a tunnel waits for a response. Once it
/// runs out, the goal that was running stops and it and every later goal
/// fail with the timeout message for this budget. A single check keeps its
/// own `timeout_secs`.
pub const CHECK_BUDGET: Duration = Duration::from_secs(20);

fn five() -> u64 {
    5
}

fn fifteen() -> u64 {
    15
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum CheckSpec {
    Answer {
        expected: String,
        #[serde(default, rename = "match")]
        mode: MatchMode,
        #[serde(default)]
        hint: Option<String>,
    },
    FileEquals {
        file: String,
        expected: String,
    },
    FileContains {
        file: String,
        needles: Vec<String>,
    },
    SqlRows {
        seed: String,
        query: String,
        expected: Vec<Vec<toml::Value>>,
        #[serde(default)]
        ordered: bool,
        #[serde(default)]
        column_order: ColumnOrder,
        #[serde(default)]
        where_hint: bool,
        #[serde(default)]
        columns: Option<Vec<String>>,
    },
    Command {
        run: Vec<String>,
        #[serde(default = "five")]
        timeout_secs: u64,
        /// Extra variables for the program. Values may use `$LESSON_DIR`,
        /// `$MODULE_DIR` and `$WORK_DIR` (expanded by the framework, no
        /// shell). Keys are `[A-Z_][A-Z0-9_]*` and none the framework sets
        /// itself ([`reserved_env_key`]).
        #[serde(default)]
        env: BTreeMap<String, String>,
    },
    /// A Python check script, run with the `command` fail-line protocol.
    /// `script` is relative to the lesson folder and stays inside the
    /// module, outside `solutions/`.
    Python {
        script: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default = "fifteen")]
        timeout_secs: u64,
    },
    Criteria {
        items: Vec<Criterion>,
    },
    /// Several labelled answer boxes in one `answer` lesson, each checked on
    /// its own and shown as a goal (design §3.7, phones).
    Answers {
        items: Vec<AnswerItem>,
    },
    /// Multiple-choice questions in one `answer` lesson (design section 3),
    /// each a goal; the key is the options marked `correct`.
    Choice {
        items: Vec<ChoiceItem>,
    },
    /// A program's version (design section 3.4), read from what `command`
    /// prints: pasted by the learner, or run directly by the local app.
    /// `version` is a regular expression with one capture group around the
    /// version number; `min_version` the oldest that passes, dotted.
    Tool {
        /// The program as the learner knows it, such as "Neovim".
        name: String,
        command: Vec<String>,
        version: String,
        min_version: String,
        /// What the learner types on one OS family (`windows`, `macos`,
        /// `linux`) when it isn't `command` as written, for the page's
        /// "Run … and paste" line: `{ windows = "py --version" }`. Only
        /// shown; the check reads the output the same way.
        #[serde(default)]
        display: BTreeMap<String, String>,
    },
}

/// One box of an `answers` check: what the learner sees and what it accepts.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerItem {
    pub label: String,
    pub expected: String,
    /// `match`, as on the single `answer` check; `mode` is accepted too.
    #[serde(default, rename = "match", alias = "mode")]
    pub mode: MatchMode,
    #[serde(default)]
    pub hint: Option<String>,
    /// A stretch goal: shown and counted, but never blocks a pass.
    #[serde(default)]
    pub optional: bool,
}

/// One question of a `choice` check. One correct option makes it pick one,
/// several make it "Choose N".
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceItem {
    pub label: String,
    /// Markdown, shown above the options.
    pub question: String,
    #[serde(default)]
    pub hint: Option<String>,
    /// A stretch goal: shown and counted, but never blocks a pass.
    #[serde(default)]
    pub optional: bool,
    /// Lettered a, b, c… in the order written.
    pub options: Vec<ChoiceOption>,
}

/// One option of a choice question.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceOption {
    /// Inline Markdown.
    pub text: String,
    #[serde(default)]
    pub correct: bool,
    /// Shown under the option once the question is passed.
    #[serde(default)]
    pub why: Option<String>,
}

impl ChoiceItem {
    /// How many options are correct: the N of "Choose N".
    pub fn choose(&self) -> usize {
        self.options.iter().filter(|o| o.correct).count()
    }

    /// The correct letters as stored in `answers.toml`: `"b"`, `"b,d"`.
    pub fn key(&self) -> String {
        self.options
            .iter()
            .enumerate()
            .filter(|(_, o)| o.correct)
            .map(|(i, _)| choice::letter(i).to_string())
            .collect::<Vec<_>>()
            .join(",")
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnOrder {
    #[default]
    Exact,
    Any,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchMode {
    #[default]
    Exact,
    CaseInsensitive,
    Regex,
    Number,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub name: String,
    /// A stretch goal: shown and counted, but never blocks a pass.
    #[serde(default)]
    pub optional: bool,
    pub check: CheckSpec,
}

pub struct CheckContext<'a> {
    pub module_dir: &'a Path,
    pub lesson_dir: &'a Path,
    pub work_dir: &'a Path,
    pub answer: Option<&'a str>,
    /// The boxes of an `answers` check, in item order. `None` reads them
    /// from `answers.toml` in the working copy.
    pub answers: Option<&'a [String]>,
    /// A `nvim_config = "lesson"` lesson: its processes get the Neovim
    /// sandbox (`crate::nvim::lesson_env`) on top of the allowlist, so an
    /// `nvim` a check runs loads the lesson's config, never the learner's.
    pub nvim_lesson: bool,
    /// How Python and SQL run (`exec::default_exec()` locally).
    pub exec: &'a dyn exec::Exec,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckOutcome {
    pub passed: bool,
    pub failures: Vec<String>,
    pub criteria: Option<Vec<CriterionResult>>,
    /// `failures` as they read with every `answer` check's `hint` text
    /// left off, when any was added (P6): an event withholds it until the
    /// lesson's hint unlocks ([`CheckOutcome::without_check_hints`]).
    /// Never serialised: the local app's messages are unchanged.
    #[serde(skip)]
    pub unhinted: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CriterionResult {
    pub name: String,
    pub passed: bool,
    pub failures: Vec<String>,
    /// A stretch goal: its result never affects `CheckOutcome::passed`.
    pub optional: bool,
    /// `failures` without the check's `hint` text, as on [`CheckOutcome`].
    #[serde(skip)]
    pub unhinted: Option<Vec<String>>,
    /// A passed `choice` question's `why` lines, for the options that have
    /// one; `None` otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<Vec<ChoiceWhy>>,
}

/// An option's `why` (raw Markdown) by its letter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChoiceWhy {
    pub letter: char,
    pub why: String,
}

impl CriterionResult {
    /// One goal's result from its check's outcome.
    pub fn of(name: &str, optional: bool, outcome: CheckOutcome) -> Self {
        CriterionResult {
            name: name.to_string(),
            passed: outcome.passed,
            failures: outcome.failures,
            optional,
            unhinted: outcome.unhinted,
            why: None,
        }
    }
}

/// How many goals a check met (P19): `right` of the `of` required goals,
/// and `optional_met` stretch goals. A check without goals is one goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    pub right: usize,
    pub of: usize,
    pub optional_met: usize,
}

impl CheckOutcome {
    pub fn from_failures(failures: Vec<String>) -> Self {
        CheckOutcome {
            passed: failures.is_empty(),
            failures,
            criteria: None,
            unhinted: None,
        }
    }

    /// This outcome with every `answer` check's `hint` text left off its
    /// messages; the verdict is unchanged.
    pub fn without_check_hints(mut self) -> Self {
        if let Some(u) = self.unhinted.take() {
            self.failures = u;
        }
        for c in self.criteria.iter_mut().flatten() {
            if let Some(u) = c.unhinted.take() {
                c.failures = u;
            }
        }
        self
    }

    /// The goals this outcome of a `spec` check met. An outcome with no
    /// goals of a check that has them (an answers file that doesn't read)
    /// met none of the check's required goals, out of all of them (M5).
    pub fn tally_for(&self, spec: &CheckSpec) -> Tally {
        let required = match spec {
            CheckSpec::Answers { items } => Some(items.iter().filter(|i| !i.optional).count()),
            CheckSpec::Choice { items } => Some(items.iter().filter(|i| !i.optional).count()),
            CheckSpec::Criteria { items } => Some(items.iter().filter(|i| !i.optional).count()),
            _ => None,
        };
        match (&self.criteria, required) {
            (None, Some(of)) => Tally {
                right: 0,
                of,
                optional_met: 0,
            },
            _ => self.tally(),
        }
    }

    /// The goals this outcome met.
    pub fn tally(&self) -> Tally {
        match &self.criteria {
            Some(goals) => {
                let (required, stretch): (Vec<_>, Vec<_>) = goals.iter().partition(|g| !g.optional);
                Tally {
                    right: required.iter().filter(|g| g.passed).count(),
                    of: required.len(),
                    optional_met: stretch.iter().filter(|g| g.passed).count(),
                }
            }
            None => Tally {
                right: usize::from(self.passed),
                of: 1,
                optional_met: 0,
            },
        }
    }
}

pub(crate) fn all_optional(what: &str) -> String {
    format!("{what} — at least one must be required, or nothing can be checked")
}

/// Variables the framework sets for a command check or Run (the allowlist
/// kept from the app's own environment, `TERM`, `PATH`, the three folders,
/// and the Neovim sandbox's six XDG variables) plus the variables Windows
/// programs need ([`crate::platform::WINDOWS_KEPT_ENV`], compared ignoring
/// case, so the two can't drift). `LC_*` is
/// reserved as a prefix. `NVIM_LOG_FILE` is deliberately not here: a check
/// may point it elsewhere.
const RESERVED_ENV: &[&str] = &[
    "HOME",
    "USER",
    "LOGNAME",
    "LANG",
    "TMPDIR",
    "TERM",
    "PATH",
    "MODULE_DIR",
    "LESSON_DIR",
    "WORK_DIR",
    "XDG_CONFIG_DIRS",
    "XDG_DATA_DIRS",
    "WSLENV",
];

/// Whether the framework sets `key` itself (see [`RESERVED_ENV`]).
pub fn reserved_env_key(key: &str) -> bool {
    key.starts_with("LC_")
        || RESERVED_ENV.contains(&key)
        || crate::platform::WINDOWS_KEPT_ENV
            .iter()
            .any(|k| k.eq_ignore_ascii_case(key))
        || crate::nvim::SANDBOX.iter().any(|(var, _)| *var == key)
}

fn env_key_problem(key: &str) -> Option<String> {
    let mut chars = key.chars();
    let shaped = chars
        .next()
        .is_some_and(|c| c.is_ascii_uppercase() || c == '_')
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    if !shaped {
        Some(format!(
            "command `env` key \"{key}\" must be capitals, digits and underscores, not starting with a digit"
        ))
    } else if reserved_env_key(key) {
        Some(format!(
            "command `env` key \"{key}\" is set by the framework, so a check can't set it"
        ))
    } else {
        None
    }
}

impl CheckSpec {
    /// Whether the check runs anything: `command`, `python`, `sql_rows`, or
    /// criteria holding one. Answers and file comparisons only read.
    pub fn runs_code(&self) -> bool {
        match self {
            CheckSpec::Command { .. } | CheckSpec::Python { .. } | CheckSpec::SqlRows { .. } => {
                true
            }
            CheckSpec::Criteria { items } => items.iter().any(|i| i.check.runs_code()),
            CheckSpec::Answer { .. }
            | CheckSpec::Answers { .. }
            | CheckSpec::Choice { .. }
            | CheckSpec::FileEquals { .. }
            | CheckSpec::FileContains { .. }
            | CheckSpec::Tool { .. } => false,
        }
    }

    /// Whether the learner's work is `answers.toml`, one string per item:
    /// an `answers` or `choice` check.
    pub fn stores_answers(&self) -> bool {
        matches!(self, CheckSpec::Answers { .. } | CheckSpec::Choice { .. })
    }

    /// Each item's label and whether it is a stretch goal, for a check that
    /// [stores answers](Self::stores_answers).
    pub fn answer_labels(&self) -> Option<Vec<(&str, bool)>> {
        match self {
            CheckSpec::Answers { items } => Some(
                items
                    .iter()
                    .map(|i| (i.label.as_str(), i.optional))
                    .collect(),
            ),
            CheckSpec::Choice { items } => Some(
                items
                    .iter()
                    .map(|i| (i.label.as_str(), i.optional))
                    .collect(),
            ),
            _ => None,
        }
    }

    /// A `choice` check's correct answers as `answers.toml` would hold them,
    /// one per item, stretch items included: its solution.
    pub fn choice_key(&self) -> Option<Vec<String>> {
        match self {
            CheckSpec::Choice { items } => Some(items.iter().map(ChoiceItem::key).collect()),
            _ => None,
        }
    }

    /// Whether checking runs a `python` check script: this check, or one of
    /// its goals.
    pub fn runs_python(&self) -> bool {
        match self {
            CheckSpec::Python { .. } => true,
            CheckSpec::Criteria { items } => items.iter().any(|i| i.check.runs_python()),
            _ => false,
        }
    }

    /// Authoring mistakes visible without running anything (reported by `validate`).
    pub fn problems(&self) -> Vec<String> {
        match self {
            CheckSpec::SqlRows {
                expected, columns, ..
            } => {
                let mut out = Vec::new();
                if let (Some(cols), Some(w)) = (columns, expected.first().map(Vec::len)) {
                    if cols.len() != w {
                        out.push(format!(
                            "sql_rows `columns` lists {} but each expected row has {}",
                            cols.len(),
                            w
                        ));
                    }
                }
                for (r, row) in expected.iter().enumerate() {
                    for (c, v) in row.iter().enumerate() {
                        if let Err(why) = sql::expected_value(v) {
                            out.push(format!(
                                "sql_rows expected row {}, column {}: {why}",
                                r + 1,
                                c + 1
                            ));
                        }
                    }
                }
                out
            }
            CheckSpec::Criteria { items } => {
                let mut out = Vec::new();
                if !items.is_empty() && items.iter().all(|i| i.optional) {
                    out.push(all_optional("every criteria goal is optional"));
                }
                for i in items {
                    if matches!(i.check, CheckSpec::Answers { .. }) {
                        out.push(format!(
                            "goal \"{}\": an answers check can't sit inside criteria — make it the lesson's own check",
                            i.name
                        ));
                    }
                    if matches!(i.check, CheckSpec::Choice { .. }) {
                        out.push(format!(
                            "goal \"{}\": a choice check can't sit inside criteria — make it the lesson's own check",
                            i.name
                        ));
                    }
                    if matches!(i.check, CheckSpec::Tool { .. }) {
                        out.push(format!(
                            "goal \"{}\": a tool check can't sit inside criteria — make it the lesson's own check",
                            i.name
                        ));
                    }
                    out.extend(i.check.problems());
                }
                out
            }
            CheckSpec::Answers { items } => answer::problems(items),
            CheckSpec::Choice { items } => choice::problems(items),
            CheckSpec::Tool {
                name,
                command,
                version,
                min_version,
                display,
            } => tool::problems(name, command, version, min_version, display),
            CheckSpec::Command { env, .. } => {
                env.keys().filter_map(|k| env_key_problem(k)).collect()
            }
            CheckSpec::Python { script, .. } if script.trim().is_empty() => {
                vec!["a python check needs a `script`: the check file, relative to the lesson folder".to_string()]
            }
            _ => Vec::new(),
        }
    }
}

/// Why a lesson that uses a terminal or Neovim stays in the local app.
pub const TERMINAL_REASON: &str = "this lesson uses a terminal on your computer";
/// Why a lesson that runs code stays in the local app.
pub const CODE_REASON: &str = "this lesson runs code on your computer";

/// Whether a lesson can be done in the server role (design §3.6, Plan 2c
/// Q4). The lesson alone decides: its module's `requires` doesn't. The
/// error is the reason the lesson card gives for sending the learner to the
/// local app.
/// - `terminal` and `neovim` work areas: never.
/// - An `answer` work area whose check is `answer`, `answers`, `choice`, `tool`
///   (pasted output only: the direct run is the local app's), or
///   `criteria` made only of `answer` checks: always, sandbox or not.
/// - An `editor` whose check is `python`, `sql_rows`, or `criteria` made
///   only of `python`, `sql_rows` and `answer` checks, and whose Run is
///   absent, `[run] python` or `[run] sql`: only when `sandbox_on`.
/// - Anything else (a `command` or `file_*` check, a `[run] cmd`, the `web`
///   work area): never. A `command` check, or a `[run] cmd`, runs a host
///   program, which the server never does.
pub fn runs_on_server(l: &Lesson, sandbox_on: bool) -> Result<(), &'static str> {
    match l.work_area {
        WorkArea::Terminal | WorkArea::Neovim => Err(TERMINAL_REASON),
        WorkArea::Answer | WorkArea::Story => {
            let answers_only = match &l.check {
                CheckSpec::Answer { .. }
                | CheckSpec::Answers { .. }
                | CheckSpec::Choice { .. }
                | CheckSpec::Tool { .. } => true,
                CheckSpec::Criteria { items } => items
                    .iter()
                    .all(|i| matches!(i.check, CheckSpec::Answer { .. })),
                _ => false,
            };
            answers_only.then_some(()).ok_or(CODE_REASON)
        }
        WorkArea::Editor => {
            let check = match &l.check {
                CheckSpec::Python { .. } | CheckSpec::SqlRows { .. } => true,
                CheckSpec::Criteria { items } => items.iter().all(|i| {
                    matches!(
                        i.check,
                        CheckSpec::Python { .. }
                            | CheckSpec::SqlRows { .. }
                            | CheckSpec::Answer { .. }
                    )
                }),
                _ => false,
            };
            let run = match l.run.as_ref().map(RunSpec::form) {
                None => true,
                Some(Some(RunForm::Python(_) | RunForm::Sql { .. })) => true,
                Some(_) => false,
            };
            (check && run && sandbox_on)
                .then_some(())
                .ok_or(CODE_REASON)
        }
        WorkArea::Web => Err(CODE_REASON),
    }
}

/// Whether the lesson's Run button works in the server role: the lesson
/// runs there ([`runs_on_server`]), it has a Run, and that Run is `[run]
/// python` or `[run] sql` in a sandbox. The error is why not.
pub fn run_runs_on_server(l: &Lesson, sandbox_on: bool) -> Result<(), &'static str> {
    runs_on_server(l, sandbox_on)?;
    match l.run.as_ref().and_then(RunSpec::form) {
        Some(RunForm::Python(_) | RunForm::Sql { .. }) if sandbox_on => Ok(()),
        Some(_) => Err(CODE_REASON),
        None => Err("this lesson has nothing to run"),
    }
}

pub fn run_check(spec: &CheckSpec, ctx: &CheckContext) -> CheckOutcome {
    match spec {
        CheckSpec::Answer {
            expected,
            mode,
            hint,
        } => answer::check_answer(expected, *mode, hint.as_deref(), ctx.answer),
        CheckSpec::FileEquals { file, expected } => files::check_file_equals(ctx, file, expected),
        CheckSpec::FileContains { file, needles } => files::check_file_contains(ctx, file, needles),
        CheckSpec::SqlRows {
            seed,
            query,
            expected,
            ordered,
            column_order,
            where_hint,
            columns,
        } => sql::run_sql_rows(
            sql::RowsSpec {
                seed,
                query,
                expected,
                ordered: *ordered,
                column_order: *column_order,
                where_hint: *where_hint,
                columns: columns.as_deref(),
            },
            ctx,
        ),
        CheckSpec::Command {
            run,
            timeout_secs,
            env,
        } => command::run_command(run, env, *timeout_secs, ctx),
        CheckSpec::Python {
            script,
            args,
            timeout_secs,
        } => command::run_python(script, args, *timeout_secs, ctx),
        CheckSpec::Criteria { items } => run_criteria(items, ctx),
        CheckSpec::Answers { items } => answer::check_answers(items, ctx),
        CheckSpec::Choice { items } => choice::check_choice(items, ctx),
        CheckSpec::Tool { .. } => tool::check_tool_output(spec, ctx.answer.unwrap_or("")),
    }
}

/// Runs each goal in turn under one [`CHECK_BUDGET`] for them all. The
/// executor is told the deadline, so the server's sandbox stops the run
/// that reaches it (and gives back its slot); a goal that ends past it, and
/// every goal after, fails with the budget's timeout message without
/// running, in both roles.
fn run_criteria(items: &[Criterion], ctx: &CheckContext) -> CheckOutcome {
    let ours = Instant::now() + CHECK_BUDGET;
    let outer = ctx.exec.set_deadline(Some(ours));
    // A goals check inside another keeps the outer one's deadline too.
    let deadline = outer.map_or(ours, |o| o.min(ours));
    if outer.is_some() {
        ctx.exec.set_deadline(Some(deadline));
    }
    let mut over = false;
    let results = items
        .iter()
        .map(|item| {
            let ran = (!over).then(|| run_check(&item.check, ctx));
            over = over || Instant::now() >= deadline;
            let outcome = match ran {
                Some(o) if !over => o,
                _ => CheckOutcome::from_failures(vec![command::timeout_message(
                    CHECK_BUDGET.as_secs(),
                )]),
            };
            CriterionResult::of(&item.name, item.optional, outcome)
        })
        .collect();
    ctx.exec.set_deadline(outer);
    goals_outcome(results)
}

/// A goals outcome: it passes when every required goal passes. Stretch goals
/// keep their messages under their own row but stay out of the top-level
/// `failures`, so `passed` is still "no failures".
pub(crate) fn goals_outcome(results: Vec<CriterionResult>) -> CheckOutcome {
    let required = || results.iter().filter(|r| !r.optional);
    let failures = required()
        .flat_map(|r| r.failures.iter().map(|f| format!("{}: {f}", r.name)))
        .collect();
    let unhinted = results.iter().any(|r| r.unhinted.is_some()).then(|| {
        required()
            .flat_map(|r| {
                let fs = r.unhinted.as_ref().unwrap_or(&r.failures);
                fs.iter().map(|f| format!("{}: {f}", r.name))
            })
            .collect()
    });
    CheckOutcome {
        passed: results.iter().all(|r| r.passed || r.optional),
        failures,
        unhinted,
        criteria: Some(results),
    }
}

/// A path a lesson names relative to its own folder (a `python` check's
/// `script`, a seed): it must stay inside the module and outside
/// `solutions/` (in any case), which the learner must never reach through
/// a check.
pub fn module_path(module_dir: &Path, lesson_dir: &Path, rel: &str) -> Result<PathBuf, String> {
    let lesson = lesson_dir
        .strip_prefix(module_dir)
        .map_err(|_| "lesson folder is outside its module".to_string())?;
    let joined = files::safe_join(module_dir, &lesson.join(rel).to_string_lossy())
        .map_err(|_| format!("{rel} is outside the module folder"))?;
    let inside = joined.strip_prefix(module_dir).unwrap_or(&joined);
    // Any case: on a case-insensitive filesystem `Solutions/` is the same
    // folder.
    let first = inside.components().next();
    if first.is_some_and(|c| c.as_os_str().eq_ignore_ascii_case("solutions")) {
        return Err(format!("{rel} is in the module's solutions folder"));
    }
    Ok(joined)
}

/// The Run button (design §3.7): runs the lesson's `[run]` table in the
/// working copy. `cmd` runs a program (local only); `python` a file of the
/// working copy through `ctx.exec` ([`exec::Exec::python_run`]); `sql` the working copy's SQL file
/// against the seed, laid out as the `sqlite3` CLI would
/// ([`sqlrun::format_column_mode`]). The error is for a broken lesson or a
/// refused executor; the learner's own mistakes come back as output.
pub fn run_button(spec: &RunSpec, ctx: &CheckContext) -> Result<command::ProcessOutput, String> {
    let timeout = spec.timeout_secs;
    match spec.form() {
        None => Err("this lesson's [run] table is broken".to_string()),
        Some(RunForm::Cmd(cmd)) => command::run_process(cmd, timeout, ctx),
        Some(RunForm::Python(file)) => ctx.exec.python_run(ctx, file, timeout),
        Some(RunForm::Sql { file, seed, echo }) => {
            let seed_path = module_path(ctx.module_dir, ctx.lesson_dir, seed)?;
            let seed_sql = std::fs::read_to_string(&seed_path)
                .map_err(|e| format!("seed {seed} couldn't be read: {e}"))?;
            let script = match run_script_text(ctx, file) {
                Ok(s) => s,
                Err(why) => return Ok(sqlrun::learner_error(why)),
            };
            let out = ctx.exec.sql_run(ctx, &seed_sql, &script, echo, timeout)?;
            Ok(sqlrun::to_process_output(&out))
        }
    }
}

/// The SQL Run's file: from the files the executor holds when it holds them
/// ([`exec::Exec::work_files`], the server), otherwise from the working copy,
/// never through a link (it could point out of it). The error is the
/// learner's to fix.
fn run_script_text(ctx: &CheckContext, file: &str) -> Result<String, String> {
    if let Some(held) = ctx.exec.work_files() {
        return files::held_text(held, file)?.ok_or_else(|| format!("{file} doesn't exist yet"));
    }
    let path = files::safe_join_existing(ctx.work_dir, file)?;
    std::fs::read_to_string(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            format!("{file} doesn't exist yet")
        } else {
            format!("{file} couldn't be read: {e}")
        }
    })
}
