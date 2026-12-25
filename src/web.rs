//! One browser game, opened in headless Chrome and driven through its `window.game` hook.

use std::{
    cell::RefCell,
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
use serde_json::{Value, json};
use url::Url;

use crate::{
    expect::Expect,
    game::{
        BOT_EVERY, Checks, Game, Look, OpenOptions, Paths, REAL_TIME_LIMIT, Report, Shot, Walk,
        bot_turns, clip, cut_text, failed, real_time,
    },
    keys::{self, Key},
    script::{Action, Net, check_size},
    serve::StaticServer,
};

use Input::DispatchMouseEventTypeOption as Mouse;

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
  addEventListener('webglcontextlost', () => add('WebGL context lost'), true);
  const original = console.error;
  console.error = (...args) => { add(args.join(' ')); original.apply(console, args); };
})()";

/// Finds the scene, reads it, and moves time for a game without a hook.
const PAGE: &str = concat!(
    "(() => {\n",
    include_str!("walk.js"),
    include_str!("page.js"),
    "})();"
);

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
  const hooked = __gameMcp.hooked();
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
    // Dropping these closes Chrome and the file server.
    _browser: Browser,
    _server: Option<StaticServer>,
}

impl WebGame {
    /// Opens a folder with an `index.html`, or a loopback URL such as a dev server's.
    pub fn open(target: &str, options: &OpenOptions) -> Result<Self> {
        check_size(options.width, options.height)?;
        let (server, url) = locate(target)?;
        let url = with_check_options(url, options.seed);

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
            _browser: browser,
            _server: server,
        };
        game.resize(options.width, options.height)?;
        let script = game.before_load(&format!("{COLLECT_ERRORS};{PAGE}"))?;
        game.navigate(&url)?;
        if !game.wait_until_loaded()? {
            // No hook. Load it again with a clock that only moves when told to.
            game.tab
                .call_method(Page::RemoveScriptToEvaluateOnNewDocument { identifier: script })?;
            let seed = options.seed;
            game.before_load(&format!(
                "window.__gameMcpDrive = {seed};{COLLECT_ERRORS};{PAGE}"
            ))?;
            game.navigate(&url)?;
            game.wait_until_loaded()?;
            // The first frame, so there is something to see.
            game.step(1)?;
        }
        Ok(game)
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

    fn run(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)> {
        let (mut shots, mut checks) = (Vec::new(), Checks::default());
        // A loop, not a map: each action changes the game and may fail.
        for action in actions {
            self.ensure_local()?;
            match action {
                Action::Press(code) => self.press(code)?,
                Action::Hold(code) => self.hold(code, true)?,
                Action::Release(code) => self.hold(code, false)?,
                Action::Step(count) => self.step(*count)?,
                Action::Bot { code, steps } => checks.bot_played(self.bot(code, *steps)?),
                Action::Tap(x, y) => {
                    self.tab.click_point(Point { x: *x, y: *y })?;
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
                    real_time(*time, |steps| self.step(steps), || Ok(false))?;
                }
                Action::Until(expect) => {
                    real_time(
                        REAL_TIME_LIMIT,
                        |steps| self.step(steps),
                        || Ok(self.check(expect)?.is_none()),
                    )?;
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
        Ok((Report::parse(&self.read()?)?.with(checks), shots))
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

    pub(crate) fn check(&self, expect: &Expect) -> Result<Option<String>> {
        failed(expect, &self.read()?)
    }

    pub(crate) fn step(&self, count: u32) -> Result<()> {
        if self.hooked()? {
            return self.hook(&format!("step({count})"));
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
        while left > 0 {
            let now = left.min(STEPS_PER_CALL);
            self.evaluate(&format!("__gameMcp.step({now})"))
                .context("the game did not finish its steps")?;
            left -= now;
        }
        Ok(())
    }

    /// Returns how many steps it played.
    fn bot(&self, code: &str, steps: u32) -> Result<u32> {
        let bot = format!("(state, scene, memory) => {{ {code}\n}}");
        if self.hooked()? {
            let played = bot_turns(steps, |left, first| {
                let turn = self
                    .evaluate(&format!(
                        "__gameMcp.botPlay({bot}, {left}, {BOT_EVERY}, {first})"
                    ))
                    .context("the bot failed")?;
                Ok(serde_json::from_value(turn)?)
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

    fn read(&self) -> Result<String> {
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
        let outcome = self.run(actions);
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
