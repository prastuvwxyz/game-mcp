//! Runs the actions of a script on one web game.

use std::{
    thread,
    time::{Duration, Instant},
};

use super::WebGame;
use super::{
    LOAD_TIMEOUT, NO_BACKEND,
    clock::live_bots,
    input::{Mouse, Touch},
};
use crate::{
    adapter::{
        files::{credits, models, picture},
        pace::REAL_TIME_LIMIT,
    },
    domain::{
        report::{Checks, Format, Shot, clip},
        script::{Action, Net, Pad, file_name},
    },
};
use anyhow::{Context, Result, ensure};
use base64::{Engine, prelude::BASE64_STANDARD};
use headless_chrome::protocol::cdp::Page;
use serde::Deserialize;
use serde_json::{Value, json};

/// What the page found when it compared the game with the tape.
#[derive(Deserialize)]
struct Compared {
    compared: u32,
    different: Option<String>,
}

/// What a sheet can be at most. The game runs in the same page and could put anything in its place.
const MOST_PICTURES: usize = 6;
const MOST_SIDE: u32 = 1500;
/// A picture of that size in Base64, even when nothing of it can be packed.
const MOST_TEXT: usize = MOST_SIDE as usize * MOST_SIDE as usize * 4 / 3 * 4 + 100_000;

/// Every thing of the game alone.
#[derive(Deserialize)]
struct Sheet {
    pictures: Vec<Picture>,
    saw: Vec<String>,
}

#[derive(Deserialize)]
struct Picture {
    name: String,
    /// PNG in Base64.
    data: String,
}

impl Picture {
    /// The name becomes a file name, and the picture goes to the agent.
    fn into_shot(self) -> Result<Shot> {
        const WRONG: &str = "the page gave something else than a sheet";
        ensure!(self.data.len() <= MOST_TEXT, WRONG);
        let bytes = BASE64_STANDARD.decode(self.data).context(WRONG)?;
        let (width, height) = picture::size(&bytes).context(WRONG)?;
        ensure!(width <= MOST_SIDE && height <= MOST_SIDE, WRONG);
        Ok(Shot {
            name: file_name(&self.name)?,
            format: Format::Png,
            bytes,
        })
    }
}

impl WebGame {
    /// Runs the actions, without a report and without an end to what is watched.
    pub(crate) fn run(
        &self,
        actions: &[Action],
        shots: &mut Vec<Shot>,
        checks: &mut Checks,
    ) -> Result<()> {
        // A loop, not a map: each action changes the game and may fail.
        for action in actions {
            self.ensure_local()?;
            match action {
                Action::Press(code) => self.press(code)?,
                Action::Hold(code) => self.hold(code, true)?,
                Action::Release(code) => self.hold(code, false)?,
                Action::Step(count) => self.step(*count)?,
                Action::Bot {
                    code,
                    steps,
                    live: true,
                    skill,
                } => checks.bot_played(live_bots(&[self], code, *skill, *steps)?),
                Action::Bot {
                    code, steps, skill, ..
                } => checks.bot_played(self.bot(code, *skill, *steps)?),
                Action::Monkey {
                    hands,
                    steps,
                    habit,
                } => {
                    checks.monkey = Some(self.monkey(*hands, *steps, *habit)?);
                }
                Action::Tap(x, y) => self.tap((*x, *y))?,
                Action::Click(words) => {
                    let at = self.evaluate(&format!("__gameMcp.clickPoint({})", json!(words)))?;
                    self.tap(serde_json::from_value(at)?)?;
                }
                Action::Type(text) => self.write(text)?,
                Action::Touch { finger, at } => {
                    self.touch_screen()?;
                    let before = self.fingers.borrow_mut().insert(*finger, *at);
                    match before {
                        None => self.fingers_changed(Touch::TouchStart)?,
                        Some(before) if before != *at => self.fingers_changed(Touch::TouchMove)?,
                        Some(_) => {} // it lies still, and Chrome says nothing about that
                    }
                }
                Action::Lift(finger) => self.lift(*finger)?,
                Action::Away(time) => {
                    self.hide(true)?;
                    thread::sleep(Duration::from_millis((*time).into()));
                    self.hide(false)?;
                }
                Action::Layout => {
                    let wrong: Vec<String> =
                        serde_json::from_value(self.evaluate("__gameMcp.layout()")?)?;
                    checks.add_all("layout", wrong);
                }
                Action::Watch { picture, except } => self.watch(*picture, except)?,
                Action::Look { hero, except } => {
                    let ask = format!(
                        "JSON.stringify(__gameMcp.look({}, {}))",
                        json!(hero),
                        json!(except)
                    );
                    let looked = serde_json::from_str(&self.whole_text(&ask)?)?;
                    let folder = |kind: &str| {
                        let server = self.server.as_ref()?;
                        (!except.iter().any(|it| it == kind)).then(|| server.root())
                    };
                    let licence = folder("licence").and_then(credits::missing);
                    let broken = folder("file").map(models::broken).unwrap_or_default();
                    checks.add_looked(looked, licence, broken);
                }
                Action::Sheet(name) => {
                    let ask = format!("JSON.stringify(__gameMcp.sheet({}))", json!(name));
                    let sheet: Sheet = serde_json::from_str(&self.whole_text(&ask)?)?;
                    ensure!(
                        sheet.pictures.len() <= MOST_PICTURES,
                        "the page gave too many pictures"
                    );
                    checks.watched.extend(sheet.saw);
                    for picture in sheet.pictures {
                        shots.push(picture.into_shot()?);
                    }
                }
                Action::Tape { mark, free } => {
                    let playing = self.tape.as_ref().context(
                        "no tape is open; open the tape's file instead of the game (guide: tape)",
                    )?;
                    let until = playing.tape.until(*mark)?;
                    self.step(until.saturating_sub(playing.played.get()))?;
                    if !free {
                        checks.add(self.differs()?);
                    }
                }
                Action::Reload => self.reload(checks)?,
                Action::Keep(path) => checks.keep(path, &[self.read()?])?,
                Action::Restart(time) => {
                    let backend = self.backend.as_ref().context(NO_BACKEND)?;
                    backend.stop()?;
                    self.live(*time, || Ok(false))?;
                    backend.start_again()?;
                }
                Action::WatchEnd => {
                    ensure!(self.watching.get(), "nothing is watched; use watch first");
                    self.end_watch(checks)?;
                }
                Action::Move(x, y) => self.pointer(Mouse::MouseMoved, (*x, *y), false, 0.0)?,
                Action::Drag(from, to) => self.drag(*from, *to)?,
                Action::Wheel(turn) => {
                    let middle = self.evaluate("[innerWidth / 2, innerHeight / 2]")?;
                    let at = |i: usize| middle[i].as_f64().unwrap_or_default();
                    self.until_seen("wheel", || {
                        self.pointer(Mouse::MouseWheel, (at(0), at(1)), false, *turn)
                    })?;
                }
                Action::Pad(button, how) => {
                    let how = match how {
                        Pad::Press => "press",
                        Pad::Down => "down",
                        Pad::Up => "up",
                    };
                    self.evaluate(&format!("__gameMcp.pad({button}, '{how}')"))?;
                }
                Action::Stick(side, (x, y)) => {
                    self.evaluate(&format!("__gameMcp.stick({side}, {x}, {y})"))?;
                }
                Action::Size(width, height) => {
                    self.resize(*width, *height)?;
                    self.evaluate("__gameMcp.settle()")?;
                }
                Action::Wait(time) => {
                    self.live(*time, || Ok(false))?;
                }
                Action::Until(expect) => {
                    self.live(REAL_TIME_LIMIT, || Ok(self.check(expect)?.is_none()))?;
                    checks.add(self.check(expect)?);
                }
                Action::Player(number) => ensure!(
                    *number == 1,
                    "one player is open; open the game with more players"
                ),
                Action::Net(net) => {
                    let (lag, offline) = match net {
                        Net::Lag(lag) => (*lag, false),
                        Net::Offline => (0, true),
                    };
                    self.evaluate(&format!("__gameMcp.network({lag}, {offline})"))?;
                }
                Action::Shot(name) => {
                    self.evaluate("__gameMcp.panelsAtRest()")?;
                    shots.push(Shot {
                        name: name.clone(),
                        format: Format::Png,
                        bytes: self.screenshot()?,
                    });
                }
                Action::Video(name) => self.start_video(name)?,
                Action::VideoEnd => {
                    let video = self.end_video()?;
                    shots.push(
                        video.context("no video is being taken; start it with video:<name>")?,
                    );
                }
                Action::Expect(expect) => checks.add(self.check(expect)?),
            }
        }
        Ok(())
    }

    /// Loads the page again. The scripts that came before the game the first time do so again.
    pub(super) fn reload(&self, checks: &mut Checks) -> Result<()> {
        ensure!(self.tape.is_none(), "a tape cannot be loaded again halfway");
        // What was watched ends with the page.
        self.end_watch(checks)?;
        let hooked = self.hooked()?;
        self.evaluate("window.__gameMcpOld = true")?;
        self.page.call(Page::Reload {
            loader_id: None,
            ignore_cache: Some(false),
            script_to_evaluate_on_load: None,
        })?;
        let started = Instant::now();
        while !matches!(
            self.evaluate("window.__gameMcpOld !== true"),
            Ok(Value::Bool(true))
        ) {
            ensure!(
                started.elapsed() < LOAD_TIMEOUT,
                "the page did not load again"
            );
            thread::sleep(Duration::from_millis(20));
        }
        ensure!(
            self.wait_until_loaded()? == hooked,
            "after loading again the game has no window.game"
        );
        if hooked { Ok(()) } else { self.step(1) }
    }

    pub(crate) fn watch(&self, picture: bool, except: &[String]) -> Result<()> {
        let except = serde_json::to_string(except)?;
        self.evaluate(&format!("__gameMcp.watchMotion({picture}, {except})"))?;
        self.watching.set(true);
        Ok(())
    }

    /// Says what was wrong with the movement, when it was watched.
    pub(crate) fn end_watch(&self, checks: &mut Checks) -> Result<()> {
        if self.watching.take() {
            let watched = self.whole_text("JSON.stringify(__gameMcp.endMotion())")?;
            checks.add_watched(serde_json::from_str(&watched)?);
        }
        Ok(())
    }

    /// What is not as it was on the tape.
    pub(super) fn differs(&self) -> Result<Option<String>> {
        let found = self.evaluate("__gameMcp.tapeResult()")?;
        let found: Compared = serde_json::from_value(found)?;
        Ok(found
            .different
            .map(|what| format!("not as on the tape {}", clip(&what)))
            .or_else(|| {
                (found.compared == 0).then(|| {
                    "nothing could be compared with the tape: the game shows no state, or fewer than 60 steps were played".to_owned()
                })
            }))
    }
}
