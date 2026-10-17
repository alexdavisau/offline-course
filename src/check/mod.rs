use serde::{Deserialize, Serialize};
use std::path::Path;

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
    pub check: CheckSpec,
}

pub struct CheckContext<'a> {
    pub module_dir: &'a Path,
    pub lesson_dir: &'a Path,
    pub work_dir: &'a Path,
    pub answer: Option<&'a str>,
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

impl CheckSpec {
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
                items.iter().flat_map(|i| i.check.problems()).collect()
            }
            _ => Vec::new(),
        }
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
    }
}

fn run_criteria(items: &[Criterion], ctx: &CheckContext) -> CheckOutcome {
    let mut results = Vec::with_capacity(items.len());
    let mut failures = Vec::new();
    for item in items {
        let outcome = run_check(&item.check, ctx);
        failures.extend(
            outcome
                .failures
                .iter()
                .map(|f| format!("{}: {f}", item.name)),
        );
        results.push(CriterionResult {
            name: item.name.clone(),
            passed: outcome.passed,
            failures: outcome.failures,
        });
    }
    CheckOutcome {
        passed: results.iter().all(|r| r.passed),
        failures,
        criteria: Some(results),
    }
}
