//! How time moves in a game that is played: in turns, or at the speed of a clock.

use std::time::{Duration, Instant};

use anyhow::{Result, ensure};
use serde::Deserialize;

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
