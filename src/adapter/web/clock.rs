//! How time moves in a web game: by steps, at the speed of a clock, and under a bot.

use std::cell::{Cell, RefCell};

use anyhow::{Context, Result, ensure};

use super::WebGame;
use super::keys::{self, Key};
use super::video::EVERY;
use crate::{
    adapter::pace::{BOT_EVERY, BotTurn, bot_turns, live_turns, real_time},
    domain::script::Skill,
};

impl WebGame {
    /// Runs at normal speed until `done`, for `limit` milliseconds at most. Draws only the end.
    pub(super) fn live(&self, limit: u32, done: impl Fn() -> Result<bool>) -> Result<()> {
        let step = |steps| {
            self.step_unseen(steps)?;
            self.film(steps)
        };
        real_time(limit, step, done)?;
        self.redraw()
    }

    /// Call `redraw` before anyone looks.
    pub(crate) fn step_unseen(&self, count: u32) -> Result<()> {
        if !self.hooked()? {
            return self.step(count);
        }
        self.evaluate(&format!("__gameMcp.stepUnseen({count})"))
            .context("window.game.step failed")?;
        Ok(())
    }

    /// Every step with a tape in it plays the tape. A new size of the window comes from outside the page.
    pub(crate) fn step(&self, count: u32) -> Result<()> {
        let Some(playing) = &self.tape else {
            return self.move_time(count);
        };
        let end = playing.played.get() + count;
        // A loop, not a map: each part changes the game and may fail.
        while let Some((i, at, (width, height))) = playing.tape.next_size(playing.sizes.get())
            && at < end
        {
            self.move_time(at.saturating_sub(playing.played.get()))?;
            playing.played.set(playing.played.get().max(at));
            playing.sizes.set(i + 1);
            self.resize(width, height)?;
            self.evaluate("__gameMcp.settle()")?;
        }
        self.move_time(end - playing.played.get())?;
        playing.played.set(end);
        Ok(())
    }

    pub(super) fn move_time(&self, count: u32) -> Result<()> {
        if count == 0 {
            return Ok(());
        }
        if self.hooked()? {
            return in_parts(count, self.most_steps(), |now| {
                self.evaluate(&format!("__gameMcp.advance({now})"))
                    .context("window.game.step failed")?;
                self.film(now)
            });
        }
        let mut left = count;
        let released = self.pressed.take();
        if !released.is_empty() {
            self.evaluate("__gameMcp.step(1)")?;
            for key in &released {
                self.key(key, false)?;
            }
            left -= 1;
        }
        in_parts(left, self.most_steps().min(STEPS_PER_CALL), |now| {
            self.evaluate(&format!("__gameMcp.step({now})"))
                .context("the game did not finish its steps")?;
            self.film(now)
        })
    }

    /// Steps in one call. Watched steps are played one by one, which takes longer.
    pub(super) fn most_steps(&self) -> u32 {
        if self.video.borrow().is_some() {
            EVERY
        } else if self.watching.get() {
            60
        } else {
            u32::MAX
        }
    }

    /// Returns how many steps it played.
    pub(super) fn bot(&self, code: &str, skill: Skill, steps: u32) -> Result<u32> {
        let bot = bot_function(code, skill);
        if self.hooked()? {
            let played = bot_turns(steps, |left, first| {
                let turn = self.bot_turn(&bot, left, first, left.min(self.most_steps()))?;
                self.film(turn.played)?;
                Ok(turn)
            });
            if played.is_err() {
                self.evaluate("__gameMcp.botStop()")?;
            }
            return played;
        }
        // Real keys, which only Chrome can send. Without a hook there is no scene that could end it.
        let mut down: Vec<Key> = Vec::new();
        let mut left = steps;
        while left > 0 {
            let codes = self
                .evaluate(&format!("__gameMcp.botKeys({bot})"))
                .context("the bot failed")?;
            let codes: Vec<String> = serde_json::from_value(codes)?;
            let keys: Vec<Key> = codes
                .iter()
                .map(|code| keys::find(code))
                .collect::<Result<_>>()?;
            self.change_keys(&down, &keys)?;
            down = keys;
            let now = left.min(BOT_EVERY);
            self.step(now)?;
            left -= now;
        }
        self.change_keys(&down, &[])?;
        Ok(steps)
    }

    /// Lets the bot play at most `now` of the `left` steps.
    pub(super) fn bot_turn(&self, bot: &str, left: u32, first: bool, now: u32) -> Result<BotTurn> {
        let turn = self
            .evaluate(&format!(
                "__gameMcp.botPlay({bot}, {left}, {BOT_EVERY}, {first}, {now})"
            ))
            .context("the bot failed")?;
        Ok(serde_json::from_value(turn)?)
    }
}

fn in_parts(mut left: u32, most: u32, play: impl Fn(u32) -> Result<()>) -> Result<()> {
    while left > 0 {
        let now = left.min(most);
        play(now)?;
        left -= now;
    }
    Ok(())
}

pub(super) fn bot_function(code: &str, skill: Skill) -> String {
    let bot = format!("(state, scene, memory) => {{ {code}\n}}");
    match skill {
        Skill::Skilled => bot,
        Skill::Careless => format!("__gameMcp.careless({bot})"),
        Skill::Hasty => format!("__gameMcp.hasty({bot})"),
        Skill::Idle => "() => []".to_owned(),
    }
}

/// Everyone plays the same code, together and at normal speed, as a server needs it. Ends when the scene
/// of all has changed; who is done earlier stands still but stays connected. Returns the steps played.
pub(crate) fn live_bots(games: &[&WebGame], code: &str, skill: Skill, steps: u32) -> Result<u32> {
    for game in games {
        ensure!(
            game.hooked()?,
            "bots that play live need a window.game hook (guide: hook)"
        );
    }
    let (bot, left) = (bot_function(code, skill), Cell::new(steps));
    let done = RefCell::new(vec![false; games.len()]);
    let played = live_turns(steps, |now, first| {
        for (i, game) in games.iter().enumerate() {
            let named = || format!("player {}", i + 1);
            if done.borrow()[i] {
                game.step_unseen(now).with_context(named)?;
                continue;
            }
            let turn = game
                .bot_turn(&bot, left.get(), first, now)
                .with_context(named)?;
            done.borrow_mut()[i] = turn.done;
        }
        left.set(left.get() - now);
        Ok(done.borrow().iter().all(|done| *done))
    });
    // After an error too, so no key stays down.
    for game in games {
        game.evaluate("__gameMcp.botStop(), __gameMcp.redraw()")?;
    }
    played
}

/// Steps in one call into a game without a hook, so a long script is not one long call.
pub(super) const STEPS_PER_CALL: u32 = 300;
