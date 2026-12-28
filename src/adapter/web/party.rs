//! Several players in one test, each in a browser of its own, so a login or save is not shared.

use std::{cell::Cell, thread};

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

use super::{NO_BACKEND, WebGame, backend::Backend, clock::live_bots};
use crate::{
    adapter::pace::{REAL_TIME_LIMIT, real_time},
    domain::{
        report::{Checks, Report, Shot},
        script::Action,
        walk::{Paths, Walk},
    },
    port::{Game, Look, OpenOptions},
};

pub const MAX_PLAYERS: usize = 8;
/// Time moves in turns this long, so no player is far ahead of the others.
const TURN: u32 = 6;

pub struct Party {
    players: Vec<WebGame>,
    current: Cell<usize>,
    backend: Option<Backend>,
}

impl Party {
    pub fn open(target: &str, options: &OpenOptions, players: usize) -> Result<Self> {
        ensure!(
            (2..=MAX_PLAYERS).contains(&players),
            "players must be 1 to {MAX_PLAYERS}; for more, let bots talk to the server without a browser"
        );
        let backend = options
            .server
            .as_ref()
            .map(|command| Backend::start(command, target))
            .transpose()?;
        // At the same time: each waits mostly for its own browser.
        let players = thread::scope(|all| {
            let opening: Vec<_> = (0..players)
                .map(|i| {
                    all.spawn(move || {
                        let options = OpenOptions {
                            // The same seed would give everyone the same random name or id.
                            seed: options.seed.wrapping_add(u32::try_from(i)?),
                            ..options.clone()
                        };
                        WebGame::open_with(target, &options, None)
                            .with_context(|| format!("player {}", i + 1))
                    })
                })
                .collect();
            opening
                .into_iter()
                .map(|player| match player.join() {
                    Ok(player) => player,
                    Err(panic) => std::panic::resume_unwind(panic),
                })
                .collect::<Result<_>>()
        })?;
        Ok(Self {
            players,
            current: Cell::new(0),
            backend,
        })
    }

    fn current(&self) -> &WebGame {
        &self.players[self.current.get()]
    }

    /// Everyone runs at normal speed until `done`, but the one who is `away`. Draws only the end.
    fn live(&self, limit: u32, away: Option<usize>, done: impl Fn() -> Result<bool>) -> Result<()> {
        let here = || {
            self.players
                .iter()
                .enumerate()
                .filter(move |(i, _)| Some(*i) != away)
        };
        real_time(
            limit,
            |steps| {
                here().try_for_each(|(i, game)| {
                    game.step_unseen(steps)
                        .with_context(|| format!("player {}", i + 1))
                })
            },
            done,
        )?;
        here().try_for_each(|(_, game)| game.redraw())
    }

    fn end_watch(&self, checks: &mut Checks) -> Result<()> {
        self.players.iter().enumerate().try_for_each(|(i, game)| {
            let mut own = Checks::default();
            game.end_watch(&mut own)?;
            checks.add_player(i + 1, own);
            Ok(())
        })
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
                // Players share a server, so bots always play at its speed.
                Action::Bot {
                    code, steps, skill, ..
                } => {
                    let games: Vec<&WebGame> = self.players.iter().collect();
                    checks.bot_played(live_bots(&games, code, *skill, *steps)?);
                }
                // The others play on.
                Action::Away(time) => {
                    let away = self.current.get();
                    self.current().hide(true)?;
                    self.live(*time, Some(away), || Ok(false))?;
                    self.current().hide(false)?;
                }
                Action::Restart(time) => {
                    let backend = self.backend.as_ref().context(NO_BACKEND)?;
                    backend.stop()?;
                    self.live(*time, None, || Ok(false))?;
                    backend.start_again()?;
                }
                Action::Step(count) => self.step(*count)?,
                Action::Keep(path) => {
                    let texts: Vec<String> = self
                        .players
                        .iter()
                        .map(WebGame::read)
                        .collect::<Result<_>>()?;
                    checks.keep(path, &texts)?;
                }
                Action::Wait(time) => {
                    self.live(*time, None, || Ok(false))?;
                }
                Action::Until(expect) => {
                    let check = || self.current().check(expect);
                    self.live(REAL_TIME_LIMIT, None, || Ok(check()?.is_none()))?;
                    checks.add(check()?.map(|what| format!("player {number}: {what}")));
                }
                Action::Watch { picture, except } => {
                    self.players
                        .iter()
                        .try_for_each(|game| game.watch(*picture, except))?;
                }
                Action::Video(_) | Action::VideoEnd => {
                    bail!("a video is of a game with one player")
                }
                Action::WatchEnd => self.end_watch(&mut checks)?,
                other => {
                    let mut own = Checks::default();
                    self.current()
                        .run(std::slice::from_ref(other), &mut shots, &mut own)
                        .with_context(|| format!("player {number}"))?;
                    checks.add_player(number, own);
                }
            }
        }
        self.end_watch(&mut checks)?;
        let reports: Vec<Report> = self
            .players
            .iter()
            .map(WebGame::report)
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
                monkey: None,
                watched: Vec::new(),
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

    fn speed(&self, causes: bool) -> Result<Value> {
        self.current().speed(causes)
    }

    fn eval(&self, code: &str) -> Result<String> {
        self.current().eval(code)
    }
}
