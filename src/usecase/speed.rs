//! How long does a player wait for the game, how long does a frame take on the real graphics card, what for, and
//! is another build faster?

use std::time::Duration;

use anyhow::Result;
use serde_json::{Value, json};

use crate::{
    domain::{
        script::Action,
        speed::{Speed, compare},
    },
    port::{Game, OpenOptions},
};

/// Trying the causes one by one takes many pictures.
const PATIENCE: Duration = Duration::from_secs(60);
/// How often each of two games is timed.
const READINGS: usize = 5;

/// Times the start, plays `actions`, then times the frame it ended on and looks for what takes the time.
pub fn run(
    open: impl Fn(&OpenOptions) -> Result<Box<dyn Game>>,
    actions: &[Action],
    options: &OpenOptions,
) -> Result<Value> {
    let game = open(&on_the_card(options))?;
    // First, so that a game which is still loading does not count as a slow frame.
    let start = game.start()?;
    let (report, _) = game.play(actions)?;
    let mut found = game.speed(true)?;
    found["start"] = json!(start);
    // A broken game is often a fast one.
    if !report.errors.is_empty() {
        found["errors"] = json!(report.errors);
    }
    Ok(found)
}

/// Plays the same script in two games and times them in turn, so what slows the machine slows both.
pub fn against(
    open: impl Fn(&str, &OpenOptions) -> Result<Box<dyn Game>>,
    (this, other): (&str, &str),
    actions: &[Action],
    options: &OpenOptions,
) -> Result<Value> {
    let options = on_the_card(options);
    let (this, other) = (open(this, &options)?, open(other, &options)?);
    let starts = (this.start()?, other.start()?);
    let errors = (this.play(actions)?.0.errors, other.play(actions)?.0.errors);
    let (mut mine, mut theirs) = (Vec::new(), Vec::new());
    let mut last = (Value::Null, Value::Null);
    for _ in 0..READINGS {
        last = (this.speed(false)?, other.speed(false)?);
        mine.push(serde_json::from_value::<Speed>(last.0.clone())?);
        theirs.push(serde_json::from_value::<Speed>(last.1.clone())?);
    }
    for (reading, errors, start) in [
        (&mut last.0, errors.0, starts.0),
        (&mut last.1, errors.1, starts.1),
    ] {
        reading["start"] = json!(start);
        if !errors.is_empty() {
            reading["errors"] = json!(errors);
        }
    }
    Ok(json!({ "verdict": compare(&mine, &theirs), "this": last.0, "against": last.1 }))
}

fn on_the_card(options: &OpenOptions) -> OpenOptions {
    OpenOptions {
        gpu: true,
        call_timeout: PATIENCE,
        ..options.clone()
    }
}
