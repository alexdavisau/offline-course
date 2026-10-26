//! The adventure story format (Adventure_Design §3.2): a story lesson's
//! `facts.toml` and `scenes/<id>.md`, loaded into plain types the engine,
//! validator and player build on. This module only reads and shapes the
//! files; whether the story makes sense (reachable scenes, sound `needs`)
//! is the validator's job, so a half-written story still loads.

pub mod check;
pub mod engine;

use crate::diag::Diagnostic;
use crate::frontmatter::split_front_matter;
use crate::module::{is_identifier, key_line, toml_error};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// A story: the notebook's facts and every scene by id. `start` is the
/// first scene.
#[derive(Debug, Clone)]
pub struct Story {
    pub facts: Vec<Fact>,
    pub scenes: BTreeMap<String, Scene>,
}

/// One notebook line, learned on arriving at a scene that `reveals` it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Scene {
    pub id: String,
    pub file: PathBuf,
    /// The story text under the front matter.
    pub text_md: String,
    /// The prompt above the choices.
    pub question: Option<String>,
    /// Fact ids added to the notebook on arrival.
    pub reveals: Vec<String>,
    pub choices: Vec<Choice>,
    pub ending: Option<Ending>,
    /// On a fatal ending: the scene whose choice sealed it.
    pub decisive: Option<String>,
    /// On a fatal ending: the better move, in Markdown.
    pub better_md: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Choice {
    pub text: String,
    /// The scene id this choice leads to.
    pub to: String,
    /// Fact ids that must all be known before the choice shows.
    pub needs: Vec<String>,
    /// One line for the path review when this choice is a detour.
    pub cost: Option<String>,
    /// Line of the choice's `[[choices]]` header in the scene file.
    pub line: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ending {
    Fatal,
    Good,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFacts {
    #[serde(default)]
    facts: Vec<Fact>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawScene {
    id: String,
    #[serde(default)]
    question: Option<String>,
    #[serde(default)]
    reveals: Vec<String>,
    #[serde(default)]
    choices: Vec<RawChoice>,
    #[serde(default)]
    ending: Option<Ending>,
    #[serde(default)]
    decisive: Option<String>,
    #[serde(default)]
    better: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawChoice {
    text: String,
    to: String,
    #[serde(default)]
    needs: Vec<String>,
    #[serde(default)]
    cost: Option<String>,
}

fn diag(file: &Path, line: Option<usize>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        file: file.to_path_buf(),
        line,
        message: message.into(),
    }
}

/// A TOML error as a diagnostic. Unknown keys read `unknown key "foo"`;
/// the other messages are the parser's own.
fn toml_diag(file: &Path, toml: &str, first: usize, top: &str, e: &toml::de::Error) -> Diagnostic {
    let (line, message) = toml_error(toml, e, first, top);
    let message = match e
        .message()
        .strip_prefix("unknown field `")
        .and_then(|r| r.split('`').next())
    {
        Some(name) => format!("unknown key \"{name}\""),
        None => message,
    };
    diag(file, Some(line.unwrap_or(first)), message)
}

/// Load a story lesson's `facts.toml` and `scenes/*.md`. Every problem found
/// is returned, each pinned to its file and line.
pub fn load_story(lesson_dir: &Path) -> Result<Story, Vec<Diagnostic>> {
    let mut diags = Vec::new();
    let facts = load_facts(&lesson_dir.join("facts.toml"), &mut diags);
    let scenes = load_scenes(&lesson_dir.join("scenes"), &mut diags);
    if diags.is_empty() {
        Ok(Story { facts, scenes })
    } else {
        Err(diags)
    }
}

fn load_facts(file: &Path, diags: &mut Vec<Diagnostic>) -> Vec<Fact> {
    let text = match fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            diags.push(diag(file, None, format!("cannot read facts.toml: {e}")));
            return Vec::new();
        }
    };
    match toml::from_str::<RawFacts>(&text) {
        Ok(r) => r.facts,
        Err(e) => {
            diags.push(toml_diag(file, &text, 1, "facts.toml", &e));
            Vec::new()
        }
    }
}

fn load_scenes(dir: &Path, diags: &mut Vec<Diagnostic>) -> BTreeMap<String, Scene> {
    let mut scenes = BTreeMap::new();
    let mut files: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "md"))
            .collect(),
        Err(e) => {
            diags.push(diag(dir, None, format!("cannot read scenes folder: {e}")));
            return scenes;
        }
    };
    files.sort();
    for file in files {
        if let Some(scene) = load_scene(&file, diags) {
            scenes.insert(scene.id.clone(), scene);
        }
    }
    scenes
}

fn load_scene(file: &Path, diags: &mut Vec<Diagnostic>) -> Option<Scene> {
    let text = match fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            diags.push(diag(file, None, format!("cannot read scene: {e}")));
            return None;
        }
    };
    let fm = match split_front_matter(&text) {
        Ok(f) => f,
        Err((line, msg)) => {
            diags.push(diag(file, Some(line), msg));
            return None;
        }
    };
    let raw: RawScene = match toml::from_str(&fm.toml) {
        Ok(r) => r,
        Err(e) => {
            diags.push(toml_diag(
                file,
                &fm.toml,
                fm.toml_first_line,
                "scene front matter",
                &e,
            ));
            return None;
        }
    };
    let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if raw.id != stem || !is_identifier(stem) {
        diags.push(diag(
            file,
            Some(key_line(&fm.toml, "id", fm.toml_first_line)),
            format!(
                "scene id \"{}\" must match the file name \"{stem}\" (letters, digits, `_` and `-` only)",
                raw.id
            ),
        ));
        return None;
    }
    // Each `[[choices]]` header's line, in order; a choice written inline
    // falls back to the `choices` key.
    let headers: Vec<usize> = fm
        .toml
        .lines()
        .enumerate()
        .filter(|(_, l)| l.trim_end() == "[[choices]]")
        .map(|(i, _)| fm.toml_first_line + i)
        .collect();
    let fallback = key_line(&fm.toml, "choices", fm.toml_first_line);
    let choices = raw
        .choices
        .into_iter()
        .enumerate()
        .map(|(i, c)| Choice {
            text: c.text,
            to: c.to,
            needs: c.needs,
            cost: c.cost,
            line: headers.get(i).copied().unwrap_or(fallback),
        })
        .collect();
    Some(Scene {
        id: raw.id,
        file: file.to_path_buf(),
        text_md: fm.body.trim().to_string(),
        question: raw.question,
        reveals: raw.reveals,
        choices,
        ending: raw.ending,
        decisive: raw.decisive,
        better_md: raw.better,
    })
}
