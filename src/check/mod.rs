use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::module::{Lesson, WorkArea};

pub mod answer;
pub mod command;
pub mod files;
pub mod sql;

fn five() -> u64 {
    5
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
    },
    Criteria {
        items: Vec<Criterion>,
    },
    /// Several labelled answer boxes in one `answer` lesson, each checked on
    /// its own and shown as a goal (design §3.7, phones).
    Answers {
        items: Vec<AnswerItem>,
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
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckOutcome {
    pub passed: bool,
    pub failures: Vec<String>,
    pub criteria: Option<Vec<CriterionResult>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CriterionResult {
    pub name: String,
    pub passed: bool,
    pub failures: Vec<String>,
    /// A stretch goal: its result never affects `CheckOutcome::passed`.
    pub optional: bool,
}

impl CheckOutcome {
    pub fn from_failures(failures: Vec<String>) -> Self {
        CheckOutcome {
            passed: failures.is_empty(),
            failures,
            criteria: None,
        }
    }
}

pub(crate) fn all_optional(what: &str) -> String {
    format!("{what} — at least one must be required, or nothing can be checked")
}

impl CheckSpec {
    /// Whether the check runs anything: `command`, `sql_rows`, or criteria
    /// holding either. Answers and file comparisons only read.
    pub fn runs_code(&self) -> bool {
        match self {
            CheckSpec::Command { .. } | CheckSpec::SqlRows { .. } => true,
            CheckSpec::Criteria { items } => items.iter().any(|i| i.check.runs_code()),
            CheckSpec::Answer { .. }
            | CheckSpec::Answers { .. }
            | CheckSpec::FileEquals { .. }
            | CheckSpec::FileContains { .. } => false,
        }
    }

    /// Authoring mistakes visible without running anything (reported by `validate`).
    pub fn problems(&self) -> Vec<String> {
        match self {
            CheckSpec::SqlRows {
                expected,
                columns: Some(cols),
                ..
            } => {
                let mut out = Vec::new();
                if let Some(w) = expected.first().map(Vec::len) {
                    if cols.len() != w {
                        out.push(format!(
                            "sql_rows `columns` lists {} but each expected row has {}",
                            cols.len(),
                            w
                        ));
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
                    out.extend(i.check.problems());
                }
                out
            }
            CheckSpec::Answers { items } => answer::problems(items),
            _ => Vec::new(),
        }
    }
}

/// Whether a lesson can be done in the server role, which never runs learner
/// code (design §3.6): only an `answer` work area whose check is `answer`,
/// `answers`, or `criteria` made only of `answer` checks. The lesson alone
/// decides: its module's `requires` doesn't. The error is the reason the
/// lesson card gives for sending the learner to the local app.
pub fn runs_on_server(l: &Lesson) -> Result<(), &'static str> {
    match l.work_area {
        WorkArea::Answer => {}
        WorkArea::Terminal | WorkArea::Neovim => {
            return Err("this lesson uses a terminal on your computer")
        }
        _ => return Err("this lesson runs code on your computer"),
    }
    let answers_only = match &l.check {
        CheckSpec::Answer { .. } | CheckSpec::Answers { .. } => true,
        CheckSpec::Criteria { items } => items
            .iter()
            .all(|i| matches!(i.check, CheckSpec::Answer { .. })),
        _ => false,
    };
    if answers_only {
        Ok(())
    } else {
        Err("this lesson runs code on your computer")
    }
}

pub fn run_check(spec: &CheckSpec, ctx: &CheckContext) -> CheckOutcome {
    match spec {
        CheckSpec::Answer {
            expected,
            mode,
            hint,
        } => answer::check_answer(expected, *mode, hint.as_deref(), ctx.answer),
        CheckSpec::FileEquals { file, expected } => {
            files::check_file_equals(ctx.work_dir, file, expected)
        }
        CheckSpec::FileContains { file, needles } => {
            files::check_file_contains(ctx.work_dir, file, needles)
        }
        #[cfg(not(feature = "local"))]
        CheckSpec::SqlRows { .. } => {
            CheckOutcome::from_failures(vec![crate::process::LOCAL_ONLY.to_string()])
        }
        #[cfg(feature = "local")]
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
        CheckSpec::Command { run, timeout_secs } => command::run_command(run, *timeout_secs, ctx),
        CheckSpec::Criteria { items } => run_criteria(items, ctx),
        CheckSpec::Answers { items } => answer::check_answers(items, ctx),
    }
}

fn run_criteria(items: &[Criterion], ctx: &CheckContext) -> CheckOutcome {
    goals_outcome(
        items
            .iter()
            .map(|item| {
                let outcome = run_check(&item.check, ctx);
                CriterionResult {
                    name: item.name.clone(),
                    passed: outcome.passed,
                    failures: outcome.failures,
                    optional: item.optional,
                }
            })
            .collect(),
    )
}

/// A goals outcome: it passes when every required goal passes. Stretch goals
/// keep their messages under their own row but stay out of the top-level
/// `failures`, so `passed` is still "no failures".
pub(crate) fn goals_outcome(results: Vec<CriterionResult>) -> CheckOutcome {
    let failures = results
        .iter()
        .filter(|r| !r.optional)
        .flat_map(|r| r.failures.iter().map(|f| format!("{}: {f}", r.name)))
        .collect();
    CheckOutcome {
        passed: results.iter().all(|r| r.passed || r.optional),
        failures,
        criteria: Some(results),
    }
}
