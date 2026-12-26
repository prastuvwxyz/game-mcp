//! What every engine offers: play a script, get a report and pictures.

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    expect::{self, Expect},
    script::Action,
};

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
    fn path(&self, walk: &Walk) -> Result<Paths>;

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

/// The size of who walks, in the units of the game.
#[derive(Debug, Clone, Copy)]
pub struct Walker {
    pub radius: f64,
    pub height: f64,
    /// The highest edge the walker steps onto.
    pub step: f64,
}

impl Default for Walker {
    fn default() -> Self {
        Self {
            radius: 0.4,
            height: 1.8,
            step: 0.4,
        }
    }
}

/// Who walks where. Checked once, here, so every engine can rely on it.
#[derive(Debug, Clone)]
pub struct Walk {
    from: String,
    to: String,
    walker: Walker,
}

impl Walk {
    /// `from` is an `#id` or name of one object; `to` an `#id`, or part of a name: all that match are tried.
    pub fn new(from: &str, to: &str, walker: Walker) -> Result<Self> {
        ensure!(
            !from.is_empty() && !to.is_empty(),
            "path needs an object to start from and one to go to"
        );
        ensure!(
            [walker.radius, walker.height, walker.step]
                .iter()
                .all(|n| (0.01..=1000.0).contains(n)),
            "radius, height and step must be 0.01 to 1000"
        );
        Ok(Self {
            from: from.to_owned(),
            to: to.to_owned(),
            walker,
        })
    }

    pub fn from(&self) -> &str {
        &self.from
    }

    pub fn to(&self) -> &str {
        &self.to
    }

    pub fn walker(&self) -> Walker {
        self.walker
    }
}

/// What a walker can reach, nearest first, and what it cannot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paths {
    pub from: String,
    pub count: String,
    pub reached: Vec<Reached>,
    pub not_reached: Vec<NotReached>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reached {
    pub to: String,
    pub length: f64,
    /// The points where the way turns.
    pub way: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NotReached {
    pub to: String,
    /// How near the walker came.
    pub nearest: String,
    pub missing: String,
}

impl Paths {
    pub fn all_reached(&self) -> bool {
        self.not_reached.is_empty()
    }

    /// Reads the JSON an engine wrote. The game chose the names in it, so every part is capped.
    pub(crate) fn parse(text: &str) -> Result<Self> {
        let paths: Self = serde_json::from_str(text)?;
        Ok(Self {
            from: clip(&paths.from),
            count: clip(&paths.count),
            reached: paths
                .reached
                .into_iter()
                .take(MAX_LIST_ITEMS)
                .map(|it| Reached {
                    to: clip(&it.to),
                    way: clip(&it.way),
                    ..it
                })
                .collect(),
            not_reached: paths
                .not_reached
                .into_iter()
                .take(MAX_LIST_ITEMS)
                .map(|it| NotReached {
                    to: clip(&it.to),
                    nearest: clip(&it.nearest),
                    missing: clip(&it.missing),
                })
                .collect(),
            note: clip(&paths.note),
        })
    }
}

const MAX_MEASURE: u32 = 600;

pub fn measure(game: &dyn Game, steps: u32) -> Result<Value> {
    ensure!(
        (1..=MAX_MEASURE).contains(&steps),
        "steps must be 1 to {MAX_MEASURE}"
    );
    game.measure(steps)
}

/// Steps between two looks of a bot: a tenth of a second, faster than a person.
pub(crate) const BOT_EVERY: u32 = 6;

/// How far a bot came in one call into the game.
#[derive(Deserialize)]
pub(crate) struct BotTurn {
    pub played: u32,
    pub done: bool,
}

/// Calls `turn` with the steps left, and whether it is the first, until the bot is done. Returns the steps played.
pub(crate) fn bot_turns(steps: u32, turn: impl Fn(u32, bool) -> Result<BotTurn>) -> Result<u32> {
    let mut played = 0;
    while played < steps {
        let now = turn(steps - played, played == 0)?;
        played += now.played;
        if now.done {
            break;
        }
        // The game answers this, and could keep us here for ever.
        ensure!(now.played > 0, "the bot does not get any further");
    }
    Ok(played)
}

/// Calls `turn` with the number of steps to play, at 60 steps a second of real time, until it says it is done.
/// Returns the steps played.
pub(crate) fn live_turns(steps: u32, turn: impl Fn(u32, bool) -> Result<bool>) -> Result<u32> {
    let (started, mut played) = (Instant::now(), 0);
    while played < steps {
        let now = BOT_EVERY.min(steps - played);
        let done = turn(now, played == 0)?;
        played += now;
        if done {
            break;
        }
        let due = Duration::from_secs_f64(f64::from(played) / 60.0);
        std::thread::sleep(due.saturating_sub(started.elapsed()));
    }
    Ok(played)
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

#[derive(Debug, Clone)]
pub struct OpenOptions {
    /// How many play together, each in a browser of its own.
    pub players: usize,
    pub seed: u32,
    /// Web only: a Unity screenshot has the size of the Game view.
    pub width: u32,
    pub height: u32,
    /// Web only: the screen can be touched, as on a phone, and `tap` and `click` use a finger.
    pub touch: bool,
    /// Web only: a command that starts the game's own server, for `restart`.
    pub server: Option<String>,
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
            touch: false,
            server: None,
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
    /// How many steps the bot played, when the script has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_steps: Option<u32>,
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
            bot_steps: None,
            watched: Vec::new(),
            passed: 0,
            failed: Vec::new(),
        })
    }

    pub(crate) fn with(self, checks: Checks) -> Self {
        Self {
            bot_steps: checks.bot_steps,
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
    fn a_walk_is_checked_when_it_is_made() {
        assert!(Walk::new("hero", "coin", Walker::default()).is_ok());
        assert!(Walk::new("", "coin", Walker::default()).is_err());
        for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let walker = Walker {
                radius,
                ..Walker::default()
            };
            assert!(Walk::new("hero", "coin", walker).is_err(), "{radius}");
        }
    }

    #[test]
    fn a_huge_state_is_cut() {
        let state = json!({ "text": "x".repeat(MAX_STATE_CHARS) });
        assert_eq!(cut(state)["truncated"], true);
        assert_eq!(cut(json!({ "hp": 3 })), json!({ "hp": 3 }));
    }
}
