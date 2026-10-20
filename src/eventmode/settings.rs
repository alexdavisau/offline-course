//! Event settings (Plan 2d): team mode, the play and gated chapters, the
//! accusation, scoring numbers and the hint rule, and their validation
//! against a module.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::runs_in_event;
use crate::module::{Lesson, Module};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TeamMode {
    /// The facilitator seats everyone (the default: it needs nothing from the room).
    #[default]
    Assigned,
    /// Members pick their own table until the event starts running.
    SelfSelect,
}

/// Who gets a lesson's first, second and third bonuses (Task 5b, Alex):
/// the first tables to solve it, or the fastest. Base points never change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BonusMode {
    /// By the time of the solve (the default).
    #[default]
    First,
    /// By the split: the running time since the table's previous solve in
    /// the play scope, or since the event started running.
    Fastest,
}

/// The highest value of any [`Points`] number.
pub const MAX_POINTS: u32 = 1000;
/// The highest `hint_unlock_after`.
pub const MAX_HINT_UNLOCK_AFTER: u8 = 10;

/// Scoring numbers (Task 5's rules table). Each is 0–[`MAX_POINTS`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Points {
    pub clue: u32,
    pub clue_bonus: [u32; 3],
    pub accusation: u32,
    pub accusation_bonus: [u32; 3],
    pub optional_goal: u32,
    pub debrief: u32,
}

impl Default for Points {
    fn default() -> Self {
        Points {
            clue: 100,
            clue_bonus: [50, 30, 20],
            accusation: 300,
            accusation_bonus: [300, 200, 100],
            optional_goal: 50,
            debrief: 150,
        }
    }
}

impl Points {
    fn named(&self) -> Vec<(String, u32)> {
        let mut out = vec![
            ("clue".to_string(), self.clue),
            ("accusation".to_string(), self.accusation),
            ("optional_goal".to_string(), self.optional_goal),
            ("debrief".to_string(), self.debrief),
        ];
        for (i, v) in self.clue_bonus.iter().enumerate() {
            out.push((format!("clue_bonus[{i}]"), *v));
        }
        for (i, v) in self.accusation_bonus.iter().enumerate() {
            out.push((format!("accusation_bonus[{i}]"), *v));
        }
        out
    }
}

/// An event's settings. Show answer (off), accusation feedback (count
/// only) and leaderboard visibility (from `revealed`, never in a `test`
/// event) are fixed event rules, not settings. Unknown keys are rejected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EventSettings {
    pub team_mode: TeamMode,
    /// Chapter directories (`02-without-sql`) played for points.
    pub play_chapters: Vec<String>,
    /// Chapter directories hidden until the reveal (the debrief).
    pub gated_chapters: Vec<String>,
    /// The accusation's lesson key; `None` means the play chapters' one
    /// `project` lesson.
    pub accusation: Option<String>,
    pub points: Points,
    /// Who gets the solve bonuses.
    pub bonus_mode: BonusMode,
    /// Wrong answers on a lesson before its hint unlocks (0–10).
    pub hint_unlock_after: u8,
    /// Shown to the room; nothing enforces it.
    pub duration_min: Option<u16>,
    /// A test event (Plan 2d.1): it runs exactly as a real one, but its
    /// members never see a score, a rank or the leaderboard (facilitators
    /// still see everything), it is marked as a test wherever it is
    /// listed, and it can be deleted in draft or once closed. Set on
    /// create, or in draft or lobby like every setting. Absent in a row
    /// written before 2d.1: a real event.
    pub test: bool,
}

impl Default for EventSettings {
    fn default() -> Self {
        EventSettings {
            team_mode: TeamMode::Assigned,
            play_chapters: Vec::new(),
            gated_chapters: Vec::new(),
            accusation: None,
            points: Points::default(),
            bonus_mode: BonusMode::First,
            hint_unlock_after: 2,
            duration_min: Some(20),
            test: false,
        }
    }
}

impl EventSettings {
    /// Reads settings stored in `em_events`, ignoring keys this binary
    /// doesn't know, so a row written by a newer binary still lists. Request
    /// bodies are parsed strictly instead (unknown keys are refused). The
    /// ignored keys stay in the row: `EventStore::update` writes changes
    /// over the stored JSON rather than replacing it.
    pub fn from_stored(json: &str) -> serde_json::Result<EventSettings> {
        let mut v: serde_json::Value = serde_json::from_str(json)?;
        let known = serde_json::to_value(EventSettings::default())?;
        keep_known(&mut v, &known);
        serde_json::from_value(v)
    }

    /// These settings with `patch` laid over them: each key of `patch`
    /// replaces this one's, except that objects (`points`) are merged key
    /// by key. Strict, like a request body: an unknown key or a value of
    /// the wrong shape is refused. Validation is the caller's next step.
    pub fn patched(&self, patch: &serde_json::Value) -> Result<EventSettings, Vec<String>> {
        if !patch.is_object() {
            return Err(vec!["The settings are an object".into()]);
        }
        let current = serde_json::to_value(self).map_err(|e| vec![e.to_string()])?;
        serde_json::from_value(merged(&current, patch))
            .map_err(|e| vec![format!("The settings don't fit: {e}")])
    }

    /// The defaults for `m`: the module's first chapter whose scope can all
    /// be played on this server, and its last chapter, gated. Validation
    /// still decides; a module with no playable chapter gets its first.
    pub fn default_for(m: &Module, sandbox_on: bool) -> EventSettings {
        let Some((last, rest)) = m.chapters.split_last() else {
            return EventSettings::default();
        };
        let candidate = |c: &str| EventSettings {
            play_chapters: vec![c.to_string()],
            gated_chapters: vec![last.dir.clone()],
            ..EventSettings::default()
        };
        rest.iter()
            .map(|c| candidate(&c.dir))
            .find(|s| s.validate(m, sandbox_on).is_ok())
            .unwrap_or_else(|| candidate(&m.chapters[0].dir))
    }

    fn in_chapters<'a>(chapters: &'a [String]) -> impl Fn(&Lesson) -> bool + 'a {
        move |l| chapters.contains(&l.chapter_dir)
    }

    /// The lessons an event plays (P5): the play chapters' lessons, then
    /// every lesson they `builds_on` that isn't in a gated chapter, in
    /// module order. The gate, the module view, the scorer and the board
    /// all use this.
    pub fn play_scope<'a>(&self, m: &'a Module) -> Vec<&'a Lesson> {
        let in_play = Self::in_chapters(&self.play_chapters);
        let in_gated = Self::in_chapters(&self.gated_chapters);
        let built_on: HashSet<&str> = m
            .lessons()
            .filter(|l| in_play(l))
            .flat_map(|l| l.builds_on.iter().map(String::as_str))
            .collect();
        m.lessons()
            .filter(|l| in_play(l) || (built_on.contains(l.key.as_str()) && !in_gated(l)))
            .collect()
    }

    /// The gated chapters' lessons, in module order.
    pub fn gated_lessons<'a>(&self, m: &'a Module) -> Vec<&'a Lesson> {
        let in_gated = Self::in_chapters(&self.gated_chapters);
        m.lessons().filter(|l| in_gated(l)).collect()
    }

    /// The accusation: the lesson `accusation` names, or the play
    /// chapters' one `project` lesson. `None` when that isn't exactly one.
    pub fn accusation_lesson<'a>(&self, m: &'a Module) -> Option<&'a Lesson> {
        let in_play = Self::in_chapters(&self.play_chapters);
        let mut play = m.lessons().filter(|l| in_play(l));
        match &self.accusation {
            Some(key) => play.find(|l| l.key == *key),
            None => {
                let projects: Vec<&Lesson> = play.filter(|l| l.project).collect();
                (projects.len() == 1).then(|| projects[0])
            }
        }
    }

    /// Whether these settings can run `m` on this server (P7: the web layer
    /// passes whether the sandbox is on). Every problem is listed.
    pub fn validate(&self, m: &Module, sandbox_on: bool) -> Result<(), Vec<String>> {
        let mut errs = Vec::new();
        let chapters: HashSet<&str> = m.chapters.iter().map(|c| c.dir.as_str()).collect();
        for (list, name) in [
            (&self.play_chapters, "play_chapters"),
            (&self.gated_chapters, "gated_chapters"),
        ] {
            if list.is_empty() {
                errs.push(format!("The setting {name} needs at least one chapter"));
            }
            let mut seen = HashSet::new();
            for c in list {
                if !chapters.contains(c.as_str()) {
                    errs.push(format!(
                        "In {name}, there is no chapter \"{c}\" in {}",
                        m.id
                    ));
                }
                if !seen.insert(c) {
                    errs.push(format!("The setting {name} lists \"{c}\" twice"));
                }
            }
        }
        for c in &self.play_chapters {
            if self.gated_chapters.contains(c) {
                errs.push(format!(
                    "The chapter \"{c}\" is in both play_chapters and gated_chapters; a chapter is one or the other"
                ));
            }
        }

        let mut lessons = self.play_scope(m);
        lessons.extend(self.gated_lessons(m));
        for l in lessons {
            if let Err(why) = runs_in_event(l, sandbox_on) {
                errs.push(format!(
                    "The lesson \"{}\" ({}) can't be in an event: it {}",
                    l.key,
                    l.chapter_dir,
                    why.strip_prefix("this lesson ").unwrap_or(why)
                ));
            }
        }

        if !self.play_chapters.is_empty() && self.accusation_lesson(m).is_none() {
            errs.push(match &self.accusation {
                Some(k) => {
                    format!("For accusation, there is no lesson \"{k}\" in the play chapters")
                }
                None => "The play chapters need exactly one accusation (a project lesson); \
                         with more than one, choose it with accusation"
                    .to_string(),
            });
        }

        if self.hint_unlock_after > MAX_HINT_UNLOCK_AFTER {
            errs.push(format!(
                "The setting hint_unlock_after is 0 to {MAX_HINT_UNLOCK_AFTER} (got {})",
                self.hint_unlock_after
            ));
        }
        for (name, v) in self.points.named() {
            if v > MAX_POINTS {
                errs.push(format!(
                    "The setting points.{name} is 0 to {MAX_POINTS} (got {v})"
                ));
            }
        }
        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }
}

/// Drops every key of `v` that `known` (the same shape) lacks, at every
/// level where both are objects.
fn keep_known(v: &mut serde_json::Value, known: &serde_json::Value) {
    if let (Some(obj), Some(known)) = (v.as_object_mut(), known.as_object()) {
        obj.retain(|k, _| known.contains_key(k));
        for (k, child) in obj.iter_mut() {
            keep_known(child, &known[k]);
        }
    }
}

/// `patch` laid over `base`: objects merge key by key, anything else in
/// `patch` replaces what `base` has.
pub fn merged(base: &serde_json::Value, patch: &serde_json::Value) -> serde_json::Value {
    match (base, patch) {
        (serde_json::Value::Object(b), serde_json::Value::Object(p)) => {
            let mut out = b.clone();
            for (k, v) in p {
                let next = match out.get(k) {
                    Some(old) => merged(old, v),
                    None => v.clone(),
                };
                out.insert(k.clone(), next);
            }
            serde_json::Value::Object(out)
        }
        _ => patch.clone(),
    }
}
