//! One browser game, opened in headless Chrome and driven through its `window.game` hook.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    ffi::OsStr,
    path::Path,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail, ensure};
use headless_chrome::{
    Browser, LaunchOptions,
    browser::tab::{Tab, point::Point},
    protocol::cdp::{Emulation, Input, Page, Runtime},
};
use serde::Deserialize;
use serde_json::{Value, json};
use url::Url;

use crate::{
    backend::Backend,
    credits,
    expect::Expect,
    game::{
        BOT_EVERY, BotTurn, Checks, Game, Look, OpenOptions, Paths, REAL_TIME_LIMIT, Report, Shot,
        Walk, bot_turns, clip, cut_text, failed, live_turns, real_time,
    },
    keys::{self, Key},
    models,
    page::PAGE,
    script::{Action, Net, Skill, check_size},
    serve::StaticServer,
    tape::Tape,
};

use Input::{DispatchMouseEventTypeOption as Mouse, DispatchTouchEventTypeOption as Touch};

/// After its own limit Chrome gets this long to say that it stopped the code.
const ANSWER_GRACE: Duration = Duration::from_secs(2);
/// How long the page may take to load.
const LOAD_TIMEOUT: Duration = Duration::from_secs(15);
/// Steps in one call into a game without a hook, so a long script is not one long call.
const STEPS_PER_CALL: u32 = 300;
/// How many steps a drag takes, so the game sees the pointer travel.
const DRAG_STEPS: u32 = 10;
/// An MCP session may sit idle while the agent edits code; after this the browser is dropped.
const IDLE_TIMEOUT: Duration = Duration::from_secs(60 * 60);

/// Collects what the page complains about, from before its first script runs.
const COLLECT_ERRORS: &str = r"(() => {
  const errors = window.__gameMcpErrors = [];
  const add = text => { if (errors.length < 50) errors.push(String(text).slice(0, 500)); };
  addEventListener('error', e => add(e.message || `failed to load ${e.target?.src || e.target?.href || 'a resource'}`), true);
  addEventListener('unhandledrejection', e => add(`unhandled rejection: ${e.reason?.message ?? e.reason}`));
  // A game may get its context back; only one that stays lost is a problem.
  const LOST = 'WebGL context lost';
  addEventListener('webglcontextlost', () => add(LOST), true);
  addEventListener('webglcontextrestored', () => { const at = errors.lastIndexOf(LOST); if (at >= 0) errors.splice(at, 1); }, true);
  const original = console.error;
  console.error = (...args) => { add(args.join(' ')); original.apply(console, args); };
})()";

pub(crate) const NO_BACKEND: &str =
    "nothing to restart; give the command that starts the game's server with --server";

/// Goes before every expression, so the check and the read happen in the same document. A page cannot
/// redefine `location`, and a bare `throw 0` uses nothing it could replace.
const ONLY_LOCAL: &str = "if (location.hostname !== 'localhost' && location.hostname !== '127.0.0.1' && location.hostname !== '[::1]') throw 0; ";

/// Reads the hook. JSON turns NaN and Infinity into null, so their paths are listed on their own.
const READ_REPORT: &str = r"(() => {
  const nonfinite = [], seen = new Set();
  const walk = (value, path) => {
    if (nonfinite.length >= 20) return;
    if (typeof value === 'number' && !Number.isFinite(value)) nonfinite.push(path);
    else if (value && typeof value === 'object' && !seen.has(value)) {
      seen.add(value);
      for (const key of Object.keys(value)) walk(value[key], path ? `${path}.${key}` : key);
    }
  };
  const hooked = __gameMcp.hasHook();
  const state = hooked ? window.game.state : __gameMcp.guess();
  walk(state, '');
  return JSON.stringify({ scene: hooked ? window.game.scene ?? null : null, state: state ?? null,
    note: hooked ? null : 'no window.game: state is the text on the page and the named objects',
    nonfinite, errors: window.__gameMcpErrors ?? [] });
})()";

pub struct WebGame {
    tab: Arc<Tab>,
    call_timeout: Duration,
    /// Keys to let go after the next step. Only for a game without a hook.
    pressed: RefCell<Vec<Key>>,
    /// The fingers that are down, and where.
    fingers: RefCell<BTreeMap<u32, (f64, f64)>>,
    touch: Cell<bool>,
    watching: Cell<bool>,
    tape: Option<Playing>,
    backend: Option<Backend>,
    // Dropping these closes Chrome and the file server.
    _browser: Browser,
    server: Option<StaticServer>,
}

/// A tape and how much of it has been played.
struct Playing {
    tape: Tape,
    played: Cell<u32>,
    /// How many events were looked at for a new size of the window.
    sizes: Cell<usize>,
}

/// What the page found when it compared the game with the tape.
#[derive(Deserialize)]
struct Compared {
    compared: u32,
    different: Option<String>,
}

impl WebGame {
    /// Opens a folder with an `index.html`, or a loopback URL such as a dev server's.
    pub fn open(target: &str, options: &OpenOptions) -> Result<Self> {
        check_size(options.width, options.height)?;
        let backend = options
            .server
            .as_ref()
            .map(|command| Backend::start(command, target))
            .transpose()?;
        Self::open_with(target, options, backend)
    }

    /// `backend` is only for the one that owns it; other players just open its address.
    pub(crate) fn open_with(
        target: &str,
        options: &OpenOptions,
        backend: Option<Backend>,
    ) -> Result<Self> {
        let (server, url) = locate(target)?;
        let url = with_check_options(url, options.seed);
        let game = Self::start(server, &url, options, None)?;
        Ok(Self { backend, ..game })
    }

    /// Opens the game a tape belongs to, as it was when the recording began. From then on every step
    /// plays the tape.
    pub fn open_tape(file: &Path, options: &OpenOptions) -> Result<Self> {
        let (tape, game) = Tape::open(file)?;
        let server = StaticServer::start(&game, 0)?;
        let base = Url::parse(&server.url())?;
        let url = base.join(&tape.path)?;
        ensure!(
            url.origin() == base.origin(),
            "the tape's address leaves the game"
        );
        let options = OpenOptions {
            seed: tape.seed,
            width: tape.width,
            height: tape.height,
            touch: tape.touch,
            ..options.clone()
        };
        check_size(options.width, options.height)?;
        Self::start(Some(server), &url, &options, Some(tape))
    }

    fn start(
        server: Option<StaticServer>,
        url: &Url,
        options: &OpenOptions,
        tape: Option<Tape>,
    ) -> Result<Self> {
        let browser = Browser::new(LaunchOptions {
            window_size: Some((options.width, options.height)),
            ignore_certificate_errors: false,
            idle_browser_timeout: IDLE_TIMEOUT,
            // Software WebGL draws the same picture on every machine.
            args: [
                "--use-gl=angle",
                "--use-angle=swiftshader-webgl",
                "--enable-unsafe-swiftshader",
                "--hide-scrollbars",
            ]
            .map(OsStr::new)
            .to_vec(),
            ..LaunchOptions::default()
        })
        .context("could not start Chrome; install Chrome or Chromium, or set CHROME to its path")?;
        let tab = browser.new_tab()?;
        // One call is stopped by its own timeout; this is for a page that no longer answers at all.
        tab.set_default_timeout(options.call_timeout + Duration::from_secs(5));
        let game = Self {
            tab,
            call_timeout: options.call_timeout,
            pressed: RefCell::default(),
            fingers: RefCell::default(),
            touch: Cell::new(false),
            watching: Cell::new(false),
            tape: tape.map(|tape| Playing {
                tape,
                played: Cell::new(0),
                sizes: Cell::new(0),
            }),
            backend: None,
            _browser: browser,
            server,
        };
        game.resize(options.width, options.height)?;
        if options.touch {
            game.touch_screen()?;
        }
        if let Some(playing) = &game.tape {
            // Not for a frame of another site inside the game.
            let tape = format!(
                "if (window === window.top && location.origin === {}) window.__gameMcpTape = {};",
                json!(url.origin().ascii_serialization()),
                playing.tape.json()
            );
            game.load_driven(url, options.seed, &tape)?;
            return Ok(game);
        }
        let script = game.before_load(&format!("{COLLECT_ERRORS};{PAGE}"))?;
        game.navigate(url)?;
        if !game.wait_until_loaded()? {
            // No hook. Load it again with a clock that only moves when told to.
            game.tab
                .call_method(Page::RemoveScriptToEvaluateOnNewDocument { identifier: script })?;
            game.load_driven(url, options.seed, "")?;
        }
        Ok(game)
    }

    /// Loads the game with a clock that only moves when told to, and plays the first step, so there is
    /// something to see.
    fn load_driven(&self, url: &Url, seed: u32, extra: &str) -> Result<()> {
        self.before_load(&format!(
            "window.__gameMcpDrive = {seed};{extra}{COLLECT_ERRORS};{PAGE}"
        ))?;
        self.navigate(url)?;
        self.wait_until_loaded()?;
        self.step(1)
    }

    fn before_load(&self, source: &str) -> Result<String> {
        Ok(self
            .tab
            .call_method(Page::AddScriptToEvaluateOnNewDocument {
                source: source.to_owned(),
                world_name: None,
                include_command_line_api: None,
                run_immediately: None,
            })?
            .identifier)
    }

    fn navigate(&self, url: &Url) -> Result<()> {
        self.tab
            .navigate_to(url.as_str())
            .with_context(|| format!("could not open {url}"))?;
        Ok(())
    }

    fn resize(&self, width: u32, height: u32) -> Result<()> {
        self.tab.call_method(Emulation::SetDeviceMetricsOverride {
            width,
            height,
            device_scale_factor: 1.0,
            mobile: false,
            scale: None,
            screen_width: None,
            screen_height: None,
            position_x: None,
            position_y: None,
            dont_set_visible_size: None,
            screen_orientation: None,
            viewport: None,
            display_feature: None,
            device_posture: None,
        })?;
        Ok(())
    }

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
                Action::Tap(x, y) => self.tap((*x, *y))?,
                Action::Click(words) => {
                    let at = self.evaluate(&format!("__gameMcp.clickPoint({})", json!(words)))?;
                    self.tap(serde_json::from_value(at)?)?;
                }
                Action::Type(text) => self.write(text)?,
                Action::Touch { finger, at } => {
                    self.touch_screen()?;
                    let new = self.fingers.borrow_mut().insert(*finger, *at).is_none();
                    self.fingers_changed(if new {
                        Touch::TouchStart
                    } else {
                        Touch::TouchMove
                    })?;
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
                    self.pointer(Mouse::MouseWheel, (at(0), at(1)), false, *turn)?;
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
                Action::Shot(name) => shots.push(Shot {
                    name: name.clone(),
                    png: self.screenshot()?,
                }),
                Action::Expect(expect) => checks.add(self.check(expect)?),
            }
        }
        Ok(())
    }

    /// Loads the page again. The scripts that came before the game the first time do so again.
    fn reload(&self, checks: &mut Checks) -> Result<()> {
        ensure!(self.tape.is_none(), "a tape cannot be loaded again halfway");
        // What was watched ends with the page.
        self.end_watch(checks)?;
        let hooked = self.hooked()?;
        self.evaluate("window.__gameMcpOld = true")?;
        self.tab.reload(false, None)?;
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

    pub(crate) fn report(&self) -> Result<Report> {
        self.ensure_local()?;
        let text = self.read();
        self.ensure_local()?;
        Report::parse(&text?)
    }

    /// With a finger on a touch screen, else with the mouse.
    fn tap(&self, at: (f64, f64)) -> Result<()> {
        if !self.touch.get() {
            self.tab.click_point(Point { x: at.0, y: at.1 })?;
            return Ok(());
        }
        // A number no script can use, so a finger that holds a stick stays where it is.
        const TAPPING: u32 = 11;
        self.fingers.borrow_mut().insert(TAPPING, at);
        self.fingers_changed(Touch::TouchStart)?;
        self.lift(TAPPING)
    }

    fn lift(&self, finger: u32) -> Result<()> {
        let at = self.fingers.borrow_mut().remove(&finger).with_context(|| {
            format!("finger {finger} is not down; use touch:{finger},<x>,<y> first")
        })?;
        // Its documentation says otherwise, but Chrome lifts the fingers that are named here.
        self.send_touch(Touch::TouchEnd, &[(finger, at)])
    }

    fn fingers_changed(&self, what: Touch) -> Result<()> {
        let fingers: Vec<_> = self
            .fingers
            .borrow()
            .iter()
            .map(|(finger, at)| (*finger, *at))
            .collect();
        self.send_touch(what, &fingers)
    }

    fn send_touch(&self, what: Touch, fingers: &[(u32, (f64, f64))]) -> Result<()> {
        let touch_points = fingers
            .iter()
            .map(|(finger, (x, y))| Input::TouchPoint {
                x: *x,
                y: *y,
                id: Some(f64::from(*finger)),
                radius_x: None,
                radius_y: None,
                rotation_angle: None,
                force: None,
                tangential_pressure: None,
                tilt_x: None,
                tilt_y: None,
                twist: None,
            })
            .collect();
        self.tab.call_method(Input::DispatchTouchEvent {
            Type: what,
            touch_points,
            modifiers: None,
            timestamp: None,
        })?;
        Ok(())
    }

    fn touch_screen(&self) -> Result<()> {
        if !self.touch.replace(true) {
            self.tab.call_method(Emulation::SetTouchEmulationEnabled {
                enabled: true,
                max_touch_points: Some(5),
            })?;
        }
        Ok(())
    }

    fn write(&self, text: &str) -> Result<()> {
        if self.evaluate("__gameMcp.canType()")? == true {
            self.tab.call_method(Input::InsertText {
                text: text.to_owned(),
            })?;
            return Ok(());
        }
        text.chars().try_for_each(|letter| {
            let key = keys::writes(letter).with_context(|| {
                format!(
                    "no field has the cursor, and no key writes {letter:?}; click a field first"
                )
            })?;
            self.key(&key, true)?;
            self.key(&key, false)
        })
    }

    pub(crate) fn hide(&self, away: bool) -> Result<()> {
        self.evaluate(&format!("__gameMcp.hide({away})"))?;
        Ok(())
    }

    fn hooked(&self) -> Result<bool> {
        Ok(self.evaluate("__gameMcp.hooked()")? == true)
    }

    fn press(&self, code: &str) -> Result<()> {
        if self.hooked()? {
            return self.hook(&format!("press({})", json!(code)));
        }
        let key = keys::find(code)?;
        self.key(&key, true)?;
        self.pressed.borrow_mut().push(key);
        Ok(())
    }

    fn hold(&self, code: &str, down: bool) -> Result<()> {
        if self.hooked()? {
            return self.hook(&format!("hold({}, {down})", json!(code)));
        }
        self.key(&keys::find(code)?, down)
    }

    /// Runs at normal speed until `done`, for `limit` milliseconds at most. Draws only the end.
    fn live(&self, limit: u32, done: impl Fn() -> Result<bool>) -> Result<()> {
        real_time(limit, |steps| self.step_unseen(steps), done)?;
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

    pub(crate) fn redraw(&self) -> Result<()> {
        self.evaluate("__gameMcp.redraw()")?;
        Ok(())
    }

    pub(crate) fn check(&self, expect: &Expect) -> Result<Option<String>> {
        failed(expect, &self.read()?)
    }

    /// What is not as it was on the tape.
    fn differs(&self) -> Result<Option<String>> {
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

    fn move_time(&self, count: u32) -> Result<()> {
        if count == 0 {
            return Ok(());
        }
        if self.hooked()? {
            return in_parts(count, self.most_steps(), |now| {
                self.evaluate(&format!("__gameMcp.advance({now})"))
                    .context("window.game.step failed")?;
                Ok(())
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
            Ok(())
        })
    }

    /// Steps in one call. Watched steps are played one by one, which takes longer.
    fn most_steps(&self) -> u32 {
        if self.watching.get() { 60 } else { u32::MAX }
    }

    /// Returns how many steps it played.
    fn bot(&self, code: &str, skill: Skill, steps: u32) -> Result<u32> {
        let bot = bot_function(code, skill);
        if self.hooked()? {
            let played = bot_turns(steps, |left, first| self.bot_turn(&bot, left, first, left));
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
    fn bot_turn(&self, bot: &str, left: u32, first: bool, now: u32) -> Result<BotTurn> {
        let turn = self
            .evaluate(&format!(
                "__gameMcp.botPlay({bot}, {left}, {BOT_EVERY}, {first}, {now})"
            ))
            .context("the bot failed")?;
        Ok(serde_json::from_value(turn)?)
    }

    fn change_keys(&self, before: &[Key], after: &[Key]) -> Result<()> {
        let missing = |from: &[Key], key: &Key| !from.iter().any(|it| it.code == key.code);
        for key in before.iter().filter(|key| missing(after, key)) {
            self.key(key, false)?;
        }
        for key in after.iter().filter(|key| missing(before, key)) {
            self.key(key, true)?;
        }
        Ok(())
    }

    fn drag(&self, from: (f64, f64), to: (f64, f64)) -> Result<()> {
        self.pointer(Mouse::MouseMoved, from, false, 0.0)?;
        self.pointer(Mouse::MousePressed, from, true, 0.0)?;
        for i in 1..=DRAG_STEPS {
            let part = f64::from(i) / f64::from(DRAG_STEPS);
            let at = (
                from.0 + (to.0 - from.0) * part,
                from.1 + (to.1 - from.1) * part,
            );
            self.pointer(Mouse::MouseMoved, at, true, 0.0)?;
            self.step(1)?;
        }
        self.pointer(Mouse::MouseReleased, to, false, 0.0)
    }

    fn key(&self, key: &Key, down: bool) -> Result<()> {
        // A key that writes a character needs its text, or a text field ignores it.
        let text = (down && key.key.chars().count() == 1).then(|| key.key.clone());
        self.tab.call_method(Input::DispatchKeyEvent {
            Type: match (down, &text) {
                (false, _) => Input::DispatchKeyEventTypeOption::KeyUp,
                (true, Some(_)) => Input::DispatchKeyEventTypeOption::KeyDown,
                (true, None) => Input::DispatchKeyEventTypeOption::RawKeyDown,
            },
            code: Some(key.code.clone()),
            key: Some(key.key.clone()),
            windows_virtual_key_code: Some(key.number),
            native_virtual_key_code: Some(key.number),
            unmodified_text: text.clone(),
            text,
            modifiers: None,
            timestamp: None,
            key_identifier: None,
            auto_repeat: None,
            is_keypad: None,
            is_system_key: None,
            location: None,
            commands: None,
        })?;
        Ok(())
    }

    fn pointer(&self, what: Mouse, at: (f64, f64), down: bool, turn: f64) -> Result<()> {
        let button = match what {
            Mouse::MousePressed | Mouse::MouseReleased => Input::MouseButton::Left,
            _ if down => Input::MouseButton::Left,
            _ => Input::MouseButton::None,
        };
        self.tab.call_method(Input::DispatchMouseEvent {
            Type: what,
            x: at.0,
            y: at.1,
            button: Some(button),
            buttons: Some(u32::from(down)),
            click_count: Some(1),
            delta_x: Some(0.0),
            delta_y: Some(turn),
            modifiers: None,
            timestamp: None,
            force: None,
            tangential_pressure: None,
            tilt_x: None,
            tilt_y: None,
            twist: None,
            pointer_Type: None,
        })?;
        Ok(())
    }

    /// Runs `ask` and returns its text, only while the game is still on this machine.
    fn text(&self, ask: &str) -> Result<String> {
        Ok(cut_text(&self.whole_text(ask)?))
    }

    /// Not cut, so JSON in it can still be read. The caller caps it.
    fn whole_text(&self, ask: &str) -> Result<String> {
        self.ensure_local()?;
        let answer = self.evaluate(ask);
        self.ensure_local()?;
        Ok(answer?
            .as_str()
            .context("the page returned no text")?
            .to_owned())
    }

    /// A redirect or a link can leave the address `open` allowed. Asks the browser, not the page.
    fn ensure_local(&self) -> Result<()> {
        let url = self.tab.get_target_info()?.url;
        ensure!(
            Url::parse(&url).is_ok_and(|url| is_local(&url)),
            // Without the address: another site chose its text.
            "the game left localhost; open it again"
        );
        Ok(())
    }

    fn hook(&self, call: &str) -> Result<()> {
        self.evaluate(&format!("void window.game.{call}"))
            .with_context(|| format!("window.game.{call} failed"))?;
        Ok(())
    }

    fn screenshot(&self) -> Result<Vec<u8>> {
        self.tab
            .capture_screenshot(Page::CaptureScreenshotFormatOption::Png, None, None, true)
    }

    pub(crate) fn read(&self) -> Result<String> {
        let text = self
            .evaluate(READ_REPORT)
            .context("could not read window.game")?;
        Ok(text
            .as_str()
            .context("window.game returned no JSON")?
            .to_owned())
    }

    /// True when the game has a hook, false when it has loaded without one.
    fn wait_until_loaded(&self) -> Result<bool> {
        let started = Instant::now();
        while started.elapsed() < LOAD_TIMEOUT {
            let state = self.evaluate(
                "document.readyState === 'complete' && __gameMcp.hooked() ? 'hook' : __gameMcp.ready() ? 'none' : 'loading'",
            );
            // An error here is a page still navigating; the deadline decides.
            match state.as_ref().ok().and_then(Value::as_str) {
                Some("hook") => return self.ensure_local().map(|()| true),
                Some("none") => return self.ensure_local().map(|()| false),
                _ => std::thread::sleep(Duration::from_millis(50)),
            }
        }
        // Still loading something, but perhaps already playable.
        self.ensure_local().map(|()| false)
    }

    fn evaluate(&self, expression: &str) -> Result<Value> {
        self.evaluate_within(expression, self.call_timeout)
    }

    fn evaluate_within(&self, expression: &str, limit: Duration) -> Result<Value> {
        let ask = Runtime::Evaluate {
            expression: format!("{ONLY_LOCAL}{expression}"),
            return_by_value: Some(true),
            generate_preview: None,
            silent: None,
            await_promise: Some(true),
            include_command_line_api: None,
            user_gesture: Some(true),
            object_group: None,
            context_id: None,
            throw_on_side_effect: None,
            timeout: Some(limit.as_secs_f64() * 1000.0),
            disable_breaks: None,
            repl_mode: None,
            allow_unsafe_eval_blocked_by_csp: None,
            unique_context_id: None,
            serialization_options: None,
        };
        // Chrome stops endless code by itself, but then never answers when the code came after an
        // `await`, and never stops waiting for a promise. So the wait is on a thread that can be left.
        let (sender, answer) = mpsc::channel();
        let tab = Arc::clone(&self.tab);
        // Nobody listens any more when the answer comes too late.
        thread::spawn(move || drop(sender.send(tab.call_method(ask))));
        let Ok(reply) = answer.recv_timeout(limit + ANSWER_GRACE) else {
            self.tab.call_method(Runtime::TerminateExecution(None))?;
            bail!(
                "no answer within {} seconds: an endless loop, a promise that never ends, or too much for one call. Open the game again",
                limit.as_secs()
            );
        };
        let reply = reply?;
        if let Some(details) = reply.exception_details {
            let text = details
                .exception
                .and_then(|e| e.description)
                .unwrap_or(details.text);
            return Err(anyhow!(clip(&text)));
        }
        Ok(reply.result.value.unwrap_or(Value::Null))
    }
}

impl Game for WebGame {
    fn play(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)> {
        let (mut shots, mut checks) = (Vec::new(), Checks::default());
        let ended = self.run(actions, &mut shots, &mut checks);
        // After an error too, or the next script would still be watched.
        let outcome = ended
            .and(self.end_watch(&mut checks))
            .and_then(|()| Ok((self.report()?.with(checks), shots)));
        // Checked before the outcome is used, errors included: their text comes from the page, and
        // a page outside localhost must not get to speak to the agent.
        self.ensure_local()?;
        outcome
    }

    fn inspect(&self, look: &Look) -> Result<String> {
        self.text(&format!(
            "__gameMcp.inspect({}, {}, {})",
            json!(look.find),
            look.depth,
            look.limit
        ))
    }

    fn path(&self, walk: &Walk) -> Result<Paths> {
        let walker = walk.walker();
        Paths::parse(&self.whole_text(&format!(
            "JSON.stringify(__gameMcp.path({}, {}, {}, {}, {}))",
            json!(walk.from()),
            json!(walk.to()),
            walker.radius,
            walker.height,
            walker.step
        ))?)
    }

    fn set(&self, object: &str, property: &str, value: &Value) -> Result<String> {
        self.text(&format!(
            "__gameMcp.set({}, {}, {value})",
            json!(object),
            json!(property)
        ))
    }

    fn measure(&self, steps: u32) -> Result<Value> {
        // Every step is drawn, which is slow without a graphics card.
        let limit = self.call_timeout * steps.div_ceil(STEPS_PER_CALL);
        self.ensure_local()?;
        let answer = self.evaluate_within(
            &format!("__gameMcp.measure({steps}).then(JSON.stringify)"),
            limit,
        );
        self.ensure_local()?;
        let answer = answer?;
        let text = answer.as_str().context("the page returned no text")?;
        Ok(serde_json::from_str(text)?)
    }

    fn eval(&self, code: &str) -> Result<String> {
        let run = |body: &str| {
            self.text(&format!(
                "(async () => {{ const {{ scene, camera, renderer }} = __gameMcp.parts(), game = window.game; \
                 const result = await (async () => {{ {body}\n }})(); __gameMcp.redraw(); \
                 return JSON.stringify(__gameMcp.brief(result, 4)) ?? 'null'; }})()"
            ))
        };
        let expression = format!("return ({code}\n);");
        // Compiled, not run: a SyntaxError while running must not run the code a second time.
        self.tab.enable_runtime()?;
        let compiled = self.tab.call_method(Runtime::CompileScript {
            expression: format!("(async () => {{ {expression} }})"),
            source_url: String::new(),
            persist_script: false,
            execution_context_id: None,
        })?;
        if compiled.exception_details.is_none() {
            run(&expression)
        } else {
            run(code)
        }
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

fn bot_function(code: &str, skill: Skill) -> String {
    let bot = format!("(state, scene, memory) => {{ {code}\n}}");
    match skill {
        Skill::Skilled => bot,
        Skill::Careless => format!("__gameMcp.careless({bot})"),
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

fn locate(target: &str) -> Result<(Option<StaticServer>, Url)> {
    if !target.starts_with("http://") && !target.starts_with("https://") {
        let server = StaticServer::start(Path::new(target), 0)?;
        let url = Url::parse(&server.url())?;
        return Ok((Some(server), url));
    }
    let url = Url::parse(target)?;
    // An agent can be talked into opening a hostile page; games under development are local.
    ensure!(
        is_local(&url),
        "only folders and localhost URLs can be opened, not {target}"
    );
    Ok((None, url))
}

fn is_local(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
}

/// Adds the options the hook contract defines, replacing any already in the address.
fn with_check_options(mut url: Url, seed: u32) -> Url {
    let kept: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(name, _)| name != "manual" && name != "seed")
        .map(|(name, value)| (name.into_owned(), value.into_owned()))
        .collect();
    url.query_pairs_mut()
        .clear()
        .extend_pairs(kept)
        .append_pair("manual", "1")
        .append_pair("seed", &seed.to_string());
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_only_local_targets() {
        for bad in [
            "https://example.com/",
            "http://localhost.example.com/",
            "http://127.0.0.1@example.com/",
            "/no/such/folder",
        ] {
            assert!(locate(bad).is_err(), "{bad} should be refused");
        }
        assert!(locate("http://localhost:5173/").is_ok());
    }

    #[test]
    fn check_options_replace_what_is_there() {
        let url = Url::parse("http://localhost/?seed=9&level=2").unwrap();
        assert_eq!(
            with_check_options(url, 7).as_str(),
            "http://localhost/?level=2&manual=1&seed=7"
        );
    }
}
