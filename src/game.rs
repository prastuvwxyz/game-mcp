//! What every engine offers: play a script, get a report and pictures.

use std::{path::Path, time::Duration};

use anyhow::Result;
use serde::Serialize;
use serde_json::{Value, json};

use crate::{expect::Expect, script::Action, unity::UnityGame, web::WebGame};

/// A state larger than this is cut, to protect the agent's context.
const MAX_STATE_CHARS: usize = 20_000;
/// The page controls these too, so they are capped here and not only in the page's script.
const MAX_TEXT_CHARS: usize = 500;
const MAX_LIST_ITEMS: usize = 50;

/// An open game. Dropping it closes what `open` started.
pub trait Game: Send {
    /// Runs the actions in order, then reads the game. Stops at the first action that fails.
    fn play(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)>;
}

/// Opens a Unity project, a web game's folder, or a localhost URL.
pub fn open(target: &str, options: &OpenOptions) -> Result<Box<dyn Game>> {
    let folder = Path::new(target);
    Ok(
        if folder.join("ProjectSettings/ProjectVersion.txt").is_file() {
            Box::new(UnityGame::open(folder, options)?)
        } else {
            Box::new(WebGame::open(target, options)?)
        },
    )
}

#[derive(Debug, Clone)]
pub struct OpenOptions {
    pub seed: u32,
    /// Web only: a Unity screenshot has the size of the Game view.
    pub width: u32,
    pub height: u32,
    /// How long one call into the game may run, so an endless loop in the game ends as an error.
    pub call_timeout: Duration,
}

impl Default for OpenOptions {
    fn default() -> Self {
        Self {
            seed: 1,
            width: 1280,
            height: 720,
            call_timeout: Duration::from_secs(20),
        }
    }
}

/// What the game looks like from the inside after a script.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub scene: Value,
    pub state: Value,
    /// Paths in `state` that hold NaN or Infinity.
    pub nonfinite: Vec<String>,
    /// Page errors, console errors and failed loads since the game was opened.
    pub errors: Vec<String>,
    /// Every `expect` of the script that did not hold, with the real value.
    pub failed: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Shot {
    pub name: String,
    pub png: Vec<u8>,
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
            nonfinite: list(report["nonfinite"].take())?,
            errors: list(report["errors"].take())?,
            failed: Vec::new(),
        })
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

pub(crate) fn clip(text: &str) -> String {
    text.chars().take(MAX_TEXT_CHARS).collect()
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
