//! What a script found: the report of a game, and the checks on the way.

use std::{collections::BTreeMap, time::Duration};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    expect::{self, Expect},
    hud::judge::Judged,
    monkey::Walked,
};

/// A state larger than this is cut, to protect the agent's context.
const MAX_STATE_CHARS: usize = 20_000;
/// The page controls these too, so they are capped here and not only in the page's script.
const MAX_TEXT_CHARS: usize = 500;
pub(super) const MAX_LIST_ITEMS: usize = 50;

/// What the game looks like from the inside after a script.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub scene: Value,
    pub state: Value,
    /// Set when the game has no hook, so scene and state are only what can be seen from outside.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Paths in `state` that hold NaN or Infinity.
    pub nonfinite: Vec<String>,
    /// Page errors, console errors and failed loads since the game was opened.
    pub errors: Vec<String>,
    /// How many steps the bot played, when the script has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_steps: Option<u32>,
    /// How far a monkey came.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monkey: Option<Walked>,
    /// What `watch` and `look` saw. A note is a place to look at, not a mistake.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub watched: Vec<String>,
    /// How many `expect`s of the script held.
    pub passed: usize,
    /// Every `expect` of the script that did not hold, with the real value.
    pub failed: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Shot {
    pub name: String,
    pub format: Format,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    /// A video.
    WebP,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::WebP => "webp",
        }
    }
}

/// What one check of `game-mcp.toml` found.
#[derive(Debug, Default)]
pub struct Outcome {
    pub name: String,
    pub took: Duration,
    /// Almost surely mistakes. Without any the check has passed.
    pub problems: Vec<String>,
    /// Places to look at.
    pub notes: Vec<String>,
    pub shots: Vec<Shot>,
    /// Shots that are not as agreed, by name.
    pub changed: BTreeMap<String, Pair>,
}

/// The agreed picture, and the new one with what differs in red. A picture of another size has no such.
#[derive(Debug)]
pub struct Pair {
    pub before: Vec<u8>,
    pub marked: Option<Vec<u8>>,
}

impl Outcome {
    pub fn is_clean(&self) -> bool {
        self.problems.is_empty()
    }
}

impl Report {
    /// Nothing is wrong: no errors, no broken numbers, no failed `expect`.
    pub fn is_clean(&self) -> bool {
        self.errors.is_empty() && self.nonfinite.is_empty() && self.failed.is_empty()
    }

    /// Reads the JSON a game's hook wrote. The game controls that text, so every part is capped.
    pub(crate) fn parse(text: &str) -> Result<Self> {
        let mut report: Value = serde_json::from_str(text)?;
        let list = |value: Value| -> Result<Vec<String>> {
            let items: Option<Vec<String>> = serde_json::from_value(value)?;
            Ok(clip_all(items.unwrap_or_default()))
        };
        Ok(Self {
            scene: match report["scene"].take() {
                Value::String(scene) => clip(&scene).into(),
                other => cut(other),
            },
            state: cut(report["state"].take()),
            note: report["note"].as_str().map(clip),
            nonfinite: list(report["nonfinite"].take())?,
            errors: list(report["errors"].take())?,
            bot_steps: None,
            monkey: None,
            watched: Vec::new(),
            passed: 0,
            failed: Vec::new(),
        })
    }

    pub(crate) fn with(self, checks: Checks) -> Self {
        Self {
            bot_steps: checks.bot_steps,
            monkey: checks.monkey,
            watched: clip_all(checks.watched),
            passed: checks.passed,
            failed: clip_all(checks.failed),
            ..self
        }
    }
}

/// What a script found so far.
#[derive(Debug, Default)]
pub(crate) struct Checks {
    /// What `keep` remembers, by path.
    kept: BTreeMap<String, Value>,
    pub bot_steps: Option<u32>,
    pub monkey: Option<Walked>,
    pub watched: Vec<String>,
    pub passed: usize,
    pub failed: Vec<String>,
}

/// What the picture checks say.
#[derive(Deserialize)]
pub(crate) struct Looked {
    saw: String,
    /// Almost surely mistakes.
    faults: Vec<String>,
    /// Places to look at.
    notes: Vec<String>,
}

/// What a game says after it was watched.
#[derive(Deserialize)]
pub(crate) struct Watched {
    watched: String,
    findings: Vec<String>,
}

impl Checks {
    /// Everything one kind of check found; nothing wrong counts as one check that held.
    pub fn add_all(&mut self, kind: &str, wrong: Vec<String>) {
        if wrong.is_empty() {
            self.passed += 1;
        }
        self.failed
            .extend(wrong.iter().map(|what| format!("{kind}: {what}")));
    }

    pub fn add_watched(&mut self, watched: Watched) {
        self.watched.push(watched.watched);
        self.add_all("motion", watched.findings);
    }

    /// `licence` is what the list of assets lacks, `broken` the model files that are not whole.
    pub fn add_looked(&mut self, mut looked: Looked, licence: Option<String>, broken: Vec<String>) {
        looked.faults.extend(broken);
        looked.notes.extend(licence);
        self.watched.push(format!("look: {}", looked.saw));
        self.watched
            .extend(looked.notes.iter().map(|note| format!("note, {note}")));
        self.add_all("look", looked.faults);
    }

    pub fn add_hud(&mut self, judged: Judged) {
        self.watched.push(format!("hud: {}", judged.saw));
        self.watched
            .extend(judged.notes.iter().map(|note| format!("note, {note}")));
        self.add_all("hud", judged.faults);
    }

    /// Takes over what one of several players found.
    pub fn add_player(&mut self, number: usize, other: Self) {
        let named = |text: String| format!("player {number}: {text}");
        self.passed += other.passed;
        self.failed.extend(other.failed.into_iter().map(named));
        self.watched.extend(other.watched.into_iter().map(named));
    }

    /// Remembers the value at `path`, or compares it with what was remembered. `texts` is the JSON of every
    /// player's hook; numbers of several players are added up.
    pub fn keep(&mut self, path: &str, texts: &[String]) -> Result<()> {
        let values: Vec<Value> = texts
            .iter()
            .map(|text| {
                let report: Value = serde_json::from_str(text)?;
                expect::find(&report["scene"], &report["state"], path)
                    .with_context(|| format!("keep:{path}: there is no {path}"))
            })
            .collect::<Result<_>>()?;
        let numbers: Option<Vec<f64>> = values.iter().map(Value::as_f64).collect();
        let now = match (numbers, values.as_slice()) {
            (_, [one]) => one.clone(),
            (Some(numbers), _) => json!(numbers.iter().sum::<f64>()),
            (None, _) => values.into(),
        };
        let Some(before) = self.kept.get(path) else {
            self.kept.insert(path.to_owned(), now);
            return Ok(());
        };
        let same = match (before.as_f64(), now.as_f64()) {
            (Some(a), Some(b)) => (a - b).abs() <= 1e-9 * a.abs().max(1.0),
            _ => *before == now,
        };
        let wrong = (!same).then(|| {
            clip(&format!(
                "keep:{path}: it was {}, and is {}",
                short(before),
                short(&now)
            ))
        });
        self.add(wrong);
        Ok(())
    }

    pub fn bot_played(&mut self, steps: u32) {
        *self.bot_steps.get_or_insert(0) += steps;
    }

    /// `wrong` says what did not hold; nothing means it held.
    pub fn add(&mut self, wrong: Option<String>) {
        match wrong {
            Some(what) => self.failed.push(what),
            None => self.passed += 1,
        }
    }
}

/// Checks the whole state, before `Report` cuts it. `text` is the JSON a game's hook wrote.
pub(crate) fn failed(expect: &Expect, text: &str) -> Result<Option<String>> {
    let report: Value = serde_json::from_str(text)?;
    Ok(expect.check(&report["scene"], &report["state"]))
}

pub(crate) fn clip_all(items: Vec<String>) -> Vec<String> {
    items
        .iter()
        .take(MAX_LIST_ITEMS)
        .map(|text| clip(text))
        .collect()
}

fn short(value: &Value) -> String {
    value.to_string().chars().take(120).collect()
}

pub(crate) fn clip(text: &str) -> String {
    text.chars().take(MAX_TEXT_CHARS).collect()
}

/// Text the game wrote, short enough for an agent.
pub(crate) fn cut_text(text: &str) -> String {
    match text.char_indices().nth(MAX_STATE_CHARS) {
        Some((end, _)) => format!("{}\n... cut", &text[..end]),
        None => text.to_owned(),
    }
}

fn cut(state: Value) -> Value {
    let text = state.to_string();
    if text.chars().count() <= MAX_STATE_CHARS {
        return state;
    }
    let head: String = text.chars().take(MAX_STATE_CHARS).collect();
    json!({ "truncated": true, "json_start": head })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_huge_state_is_cut() {
        let state = json!({ "text": "x".repeat(MAX_STATE_CHARS) });
        assert_eq!(cut(state)["truncated"], true);
        assert_eq!(cut(json!({ "hp": 3 })), json!({ "hp": 3 }));
    }
}
