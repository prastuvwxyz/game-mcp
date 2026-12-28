//! The hands of a monkey: what it decides, as real keys and fingers.

use anyhow::{Context, Result, ensure};
use serde_json::from_str;

use super::{WebGame, input::Touch, keys};
use crate::domain::monkey::{Act, Habit, Hands, Monkey, Seen, Track, Walked};

const FINGER: u32 = 1;

/// Steps after each act in the first scene, when games are compared.
const START_TURN: u32 = 30;

impl WebGame {
    pub(super) fn monkey(&self, hands: Hands, steps: u32, habit: Habit) -> Result<Walked> {
        ensure!(
            self.evaluate("__gameMcp.isOwn")? == true,
            "a monkey plays the game's own loop; open it with --own-loop"
        );
        if hands == Hands::Fingers {
            self.touch_screen()?;
        }
        let seed = match habit {
            Habit::SameEachGame(seed) => seed,
            _ => self.seed,
        };
        let (mut monkey, mut track) = (Monkey::new(hands, seed), Track::new(hands));
        let mut place = (0, true);
        let mut done = 0;
        // A loop, not a map: what it does next depends on what came of the last act.
        loop {
            let seen: Seen = from_str(&self.whole_text("JSON.stringify(__gameMcp.monkeySees())")?)
                .context("the page told nothing a monkey can use")?;
            if !track.sees(&seen, done) || done >= steps {
                return Ok(track.end());
            }
            if matches!(habit, Habit::SameEachGame(_)) {
                // Again from the first press, on coming to the start and on leaving it.
                let now = (track.games(), track.is_at_start());
                if now.0 > 2 {
                    return Ok(track.end());
                }
                if now != place {
                    monkey = Monkey::new(hands, seed);
                    place = now;
                }
            }
            let (act, turn) = monkey.next(&seen);
            // Each game is to begin at the same distance from the press that began it.
            let is_even = matches!(habit, Habit::SameEachGame(_)) && track.is_at_start();
            let turn = if is_even { START_TURN } else { turn }.min(steps - done);
            let rests = matches!(habit, Habit::RestsFrom(from) if done >= from);
            self.act(if rests { &Act::Nothing } else { &act }, turn)?;
            done += turn;
        }
    }

    /// Does it, and lets the game run for `steps`.
    fn act(&self, act: &Act, steps: u32) -> Result<()> {
        match act {
            Act::Press(code) => {
                self.press(code)?;
                self.step(steps)
            }
            Act::Hold(code) => {
                let key = keys::find(code)?;
                self.key(&key, true)?;
                self.step(steps)?;
                self.key(&key, false)
            }
            Act::Tap(at) => {
                self.tap(*at)?;
                self.step(steps)
            }
            Act::Rest(at) => self.rest(*at, *at, steps),
            Act::Drag(from, to) => self.rest(*from, *to, steps),
            Act::Nothing => self.step(steps),
        }
    }

    /// A finger goes down at `from`, is at `to` after half of the steps, and is lifted at the end.
    fn rest(&self, from: (f64, f64), to: (f64, f64), steps: u32) -> Result<()> {
        self.fingers.borrow_mut().insert(FINGER, from);
        self.fingers_changed(Touch::TouchStart)?;
        self.step(steps / 2)?;
        if from != to {
            self.fingers.borrow_mut().insert(FINGER, to);
            self.fingers_changed(Touch::TouchMove)?;
        }
        self.step(steps - steps / 2)?;
        self.lift(FINGER)
    }
}
