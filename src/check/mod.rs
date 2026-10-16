use serde::Deserialize;

fn five() -> u64 {
    5
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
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
pub enum MatchMode {
    #[default]
    Exact,
    CaseInsensitive,
    Regex,
    Number,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Criterion {
    pub name: String,
    pub check: CheckSpec,
}
