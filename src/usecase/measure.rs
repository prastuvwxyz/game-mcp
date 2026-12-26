//! How fast is the game, and what grows?

use anyhow::{Result, ensure};
use serde_json::Value;

use crate::port::Game;

const MAX_MEASURE: u32 = 600;

pub fn run(game: &dyn Game, steps: u32) -> Result<Value> {
    ensure!(
        (1..=MAX_MEASURE).contains(&steps),
        "steps must be 1 to {MAX_MEASURE}"
    );
    game.measure(steps)
}
