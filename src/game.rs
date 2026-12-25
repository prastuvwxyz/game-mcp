//! What every engine offers: play a script, get a report and pictures.

use std::{
    path::Path,
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{expect::Expect, party::Party, script::Action, unity::UnityGame, web::WebGame};

/// A state larger than this is cut, to protect the agent's context.
const MAX_STATE_CHARS: usize = 20_000;
/// The page controls these too, so they are capped here and not only in the page's script.
const MAX_TEXT_CHARS: usize = 500;
const MAX_LIST_ITEMS: usize = 50;

/// An open game. Dropping it closes what `open` started.
pub trait Game: Send {
    /// Runs the actions in order, then reads the game. Stops at the first action that fails.
    fn play(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)>;

    /// The tree of objects, or the one(s) `look.find` names, as short text.
    fn inspect(&self, look: &Look) -> Result<String>;

    /// Can a walker get from one object to others, and how? What it cannot reach, and where it got stuck.
    fn path(&self, walk: &Walk) -> Result<Value>;

    /// Changes a property in the running game only. Says what it was and what it is.
    fn set(&self, object: &str, property: &str, value: &Value) -> Result<String>;

    /// Plays `steps` steps and reports time, draw calls, growth and what looks wrong.
    fn measure(&self, steps: u32) -> Result<Value>;

    /// Runs code inside the game: JavaScript on the web, C# in Unity.
    fn eval(&self, code: &str) -> Result<String>;
}

/// What to inspect.
#[derive(Debug, Clone)]
pub struct Look {
    /// An `#id`, or part of a name or type. Empty shows the tree.
    pub find: String,
    pub depth: u32,
    /// The most objects to list.
    pub limit: u32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            find: String::new(),
            depth: 4,
            limit: 60,
        }
    }
}

/// Who walks where, in the units of the game.
#[derive(Debug, Clone)]
pub struct Walk {
    /// An `#id` or name of one object.
    pub from: String,
    /// An `#id`, or part of a name: every object that matches is tried.
    pub to: String,
    pub radius: f64,
    pub height: f64,
    /// The highest edge the walker steps onto.
    pub step: f64,
}

impl Default for Walk {
    fn default() -> Self {
        Self {
            from: String::new(),
            to: String::new(),
            radius: 0.4,
            height: 1.8,
            step: 0.4,
        }
    }
}

pub fn path(game: &dyn Game, walk: &Walk) -> Result<Value> {
    ensure!(
        !walk.from.is_empty() && !walk.to.is_empty(),
        "path needs an object to start from and one to go to"
    );
    ensure!(
        [walk.radius, walk.height, walk.step]
            .iter()
            .all(|n| n.is_finite() && (0.01..=1000.0).contains(n)),
        "radius, height and step must be 0.01 to 1000"
    );
    game.path(walk)
}

const MAX_MEASURE: u32 = 600;

pub fn measure(game: &dyn Game, steps: u32) -> Result<Value> {
    ensure!(
        (1..=MAX_MEASURE).contains(&steps),
        "steps must be 1 to {MAX_MEASURE}"
    );
    game.measure(steps)
}

/// Opens a Unity project, a web game's folder, or a localhost URL.
pub fn open(target: &str, options: &OpenOptions) -> Result<Box<dyn Game>> {
    ensure!(
        options.players == 1 || !is_unity(target),
        "several players work on the web only; in Unity use its Multiplayer Play Mode package"
    );
    Ok(if options.players != 1 {
        Box::new(Party::open(target, options, options.players)?)
    } else if is_unity(target) {
        Box::new(UnityGame::open(Path::new(target), options)?)
    } else {
        Box::new(WebGame::open(target, options)?)
    })
}

/// The longest `until` waits, in milliseconds.
pub(crate) const REAL_TIME_LIMIT: u32 = 10_000;

/// Runs a game at 60 steps a second of real time, until `done` or for `limit` milliseconds.
pub(crate) fn real_time(
    limit: u32,
    step: impl Fn(u32) -> Result<()>,
    done: impl Fn() -> Result<bool>,
) -> Result<()> {
    let (started, mut stepped) = (Instant::now(), 0);
    loop {
        if done()? {
            return Ok(());
        }
        let passed = u32::try_from(started.elapsed().as_millis())
            .unwrap_or(limit)
            .min(limit);
        let due = passed * 60 / 1000;
        if due > stepped {
            step(due - stepped)?;
            stepped = due;
        }
        if passed == limit {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Unity plays one game at a time in its Editor; each web game has a browser of its own.
pub(crate) fn is_unity(target: &str) -> bool {
    Path::new(target)
        .join("ProjectSettings/ProjectVersion.txt")
        .is_file()
}

#[derive(Debug, Clone)]
pub struct OpenOptions {
    /// How many play together, each in a browser of its own.
    pub players: usize,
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
            players: 1,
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
    /// Set when the game has no hook, so scene and state are only what can be seen from outside.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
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
            note: report["note"].as_str().map(clip),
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
