//! Several players in one test, each in a browser of its own, so a login or save is not shared.

use std::cell::Cell;

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

use crate::{
    game::{
        Checks, Game, Look, OpenOptions, Paths, REAL_TIME_LIMIT, Report, Shot, Walk, real_time,
    },
    script::Action,
    web::WebGame,
};

pub const MAX_PLAYERS: usize = 8;
/// Time moves in turns this long, so no player is far ahead of the others.
const TURN: u32 = 6;

pub struct Party {
    players: Vec<WebGame>,
    current: Cell<usize>,
}

impl Party {
    pub fn open(target: &str, options: &OpenOptions, players: usize) -> Result<Self> {
        ensure!(
            (2..=MAX_PLAYERS).contains(&players),
            "players must be 1 to {MAX_PLAYERS}; for more, let bots talk to the server without a browser"
        );
        let players = (0..players)
            .map(|i| {
                let options = OpenOptions {
                    // The same seed would give everyone the same random name or id.
                    seed: options.seed.wrapping_add(u32::try_from(i)?),
                    ..options.clone()
                };
                WebGame::open(target, &options).with_context(|| format!("player {}", i + 1))
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            players,
            current: Cell::new(0),
        })
    }

    fn current(&self) -> &WebGame {
        &self.players[self.current.get()]
    }

    fn step(&self, count: u32) -> Result<()> {
        let mut left = count;
        while left > 0 {
            let turn = left.min(TURN);
            self.players.iter().enumerate().try_for_each(|(i, game)| {
                game.step(turn).with_context(|| format!("player {}", i + 1))
            })?;
            left -= turn;
        }
        Ok(())
    }
}

impl Game for Party {
    fn play(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)> {
        let (mut shots, mut checks) = (Vec::new(), Checks::default());
        // A loop, not a map: each action changes the games and may fail.
        for action in actions {
            let number = self.current.get() + 1;
            match action {
                Action::Player(number) => {
                    ensure!(
                        *number <= self.players.len(),
                        "there is no player {number}; {} are open",
                        self.players.len()
                    );
                    self.current.set(number - 1);
                }
                // It would move time for one player only.
                Action::Bot { .. } => bail!("a bot plays alone; open the game with one player"),
                Action::Step(count) => self.step(*count)?,
                Action::Wait(time) => {
                    real_time(*time, |steps| self.step(steps), || Ok(false))?;
                }
                Action::Until(expect) => {
                    let check = || self.current().check(expect);
                    real_time(
                        REAL_TIME_LIMIT,
                        |steps| self.step(steps),
                        || Ok(check()?.is_none()),
                    )?;
                    checks.add(check()?.map(|what| format!("player {number}: {what}")));
                }
                other => {
                    let (report, taken) = self
                        .current()
                        .play(std::slice::from_ref(other))
                        .with_context(|| format!("player {number}"))?;
                    shots.extend(taken);
                    checks.passed += report.passed;
                    checks.failed.extend(
                        report
                            .failed
                            .iter()
                            .map(|what| format!("player {number}: {what}")),
                    );
                }
            }
        }
        let reports: Vec<Report> = self
            .players
            .iter()
            .map(|game| Ok(game.play(&[])?.0))
            .collect::<Result<_>>()?;
        let named = |pick: fn(&Report) -> &Vec<String>| {
            reports
                .iter()
                .enumerate()
                .flat_map(|(i, report)| {
                    pick(report)
                        .iter()
                        .map(move |text| format!("player {}: {text}", i + 1))
                })
                .collect()
        };
        let state: serde_json::Map<String, Value> = reports
            .iter()
            .enumerate()
            .map(|(i, report)| {
                (
                    format!("player{}", i + 1),
                    json!({ "scene": report.scene, "state": report.state }),
                )
            })
            .collect();
        let current = &reports[self.current.get()];
        Ok((
            Report {
                scene: current.scene.clone(),
                state: Value::Object(state),
                note: current.note.clone(),
                nonfinite: named(|report| &report.nonfinite),
                errors: named(|report| &report.errors),
                bot_steps: None,
                passed: 0,
                failed: Vec::new(),
            }
            .with(checks),
            shots,
        ))
    }

    fn inspect(&self, look: &Look) -> Result<String> {
        self.current().inspect(look)
    }

    fn path(&self, walk: &Walk) -> Result<Paths> {
        self.current().path(walk)
    }

    fn set(&self, object: &str, property: &str, value: &Value) -> Result<String> {
        self.current().set(object, property, value)
    }

    fn measure(&self, steps: u32) -> Result<Value> {
        self.current().measure(steps)
    }

    fn eval(&self, code: &str) -> Result<String> {
        self.current().eval(code)
    }
}
