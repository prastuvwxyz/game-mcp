//! One browser game, opened in headless Chrome and driven through its `window.game` hook.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    env,
    ffi::OsStr,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail, ensure};
use base64::{Engine, prelude::BASE64_STANDARD};
use headless_chrome::{
    Browser, LaunchOptions,
    protocol::cdp::{Emulation, Page, Runtime, Target},
};
use serde_json::{Value, json};
use url::Url;

use crate::{
    domain::{
        expect::Expect,
        report::{Checks, Report, Shot, clip, cut_text, failed},
        script::{Action, check_size},
        speed::Start,
        walk::{Paths, Walk},
    },
    port::{Game, Look, OpenOptions},
};
use backend::Backend;
use connection::{Connection, NoAnswer};
use keys::Key;
use leash::Leash;
use page::PAGE;
use server::StaticServer;
use tape::Tape;
use video::Video;

mod backend;
mod clock;
mod connection;
mod input;
pub mod keep;
mod keys;
mod leash;
mod monkey;
mod page;
mod party;
pub mod phone;
mod play;
pub mod safari;
pub mod server;
pub mod tape;
mod video;

mod judge;
pub(crate) use judge::{STEPS, judge_steps};
pub use party::Party;

/// After its own limit Chrome gets this long to say that it stopped the code.
const ANSWER_GRACE: Duration = Duration::from_secs(2);
/// A page that is elsewhere for this long has left; before that it may still be on its way.
const ARRIVE_GRACE: Duration = Duration::from_secs(2);
/// How long the page may take to load, or as long as one call when that is more.
const LOAD_TIMEOUT: Duration = Duration::from_secs(15);
/// An MCP session may sit idle while the agent edits code; after this the browser is dropped.
const IDLE_TIMEOUT: Duration = Duration::from_secs(60 * 60);

/// The smallest window, whatever the size of the page.
const WINDOW: (u32, u32) = (800, 600);

/// Software WebGL draws the same picture on every machine.
const SAME_PICTURE: &[&str] = &[
    "--use-gl=angle",
    "--use-angle=swiftshader-webgl",
    "--enable-unsafe-swiftshader",
    "--hide-scrollbars",
];
/// The graphics card of this machine. Without one Chrome draws in software, and the page can tell.
const REAL_CARD: &[&str] = &[
    #[cfg(target_os = "macos")]
    "--use-angle=metal",
    "--ignore-gpu-blocklist",
    "--enable-unsafe-webgpu",
    "--enable-unsafe-swiftshader",
    "--hide-scrollbars",
];

/// Chrome without the part for windows, when it is installed and nobody chose another with CHROME. The same
/// pictures, a quicker start, and on a Mac no icon that comes and goes in the Dock.
fn without_window() -> Option<PathBuf> {
    if env::var_os("CHROME").is_some() {
        return None;
    }
    env::split_paths(&env::var_os("PATH")?)
        .map(|folder| folder.join("chrome-headless-shell"))
        .find(|file| file.is_file())
        // Its own files are beside the program, not beside a link to it.
        .and_then(|file| file.canonicalize().ok())
}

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
    note: hooked ? __gameMcp.botNote() : 'no window.game: state is the text on the page and the named objects',
    nonfinite, errors: window.__gameMcpErrors ?? [] });
})()";

pub struct WebGame {
    page: Connection,
    seed: u32,
    call_timeout: Duration,
    /// Keys to let go after the next step. Only for a game without a hook.
    pressed: RefCell<Vec<Key>>,
    /// The fingers that are down, and where.
    fingers: RefCell<BTreeMap<u32, (f64, f64)>>,
    touch: Cell<bool>,
    watching: Cell<bool>,
    video: RefCell<Option<Video>>,
    tape: Option<Playing>,
    backend: Option<Backend>,
    // Before the browser, so it is not ended twice.
    _leash: Option<Leash>,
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
        let url = with_check_options(url, options.seed, !options.own_loop);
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
            path: without_window(),
            // Chrome makes no window smaller than about 500 pixels. With a smaller one asked for, a page that
            // stands still now and then gave no picture. `resize` sets the size the page sees.
            window_size: Some((options.width.max(WINDOW.0), options.height.max(WINDOW.1))),
            ignore_certificate_errors: false,
            idle_browser_timeout: IDLE_TIMEOUT,
            enable_gpu: options.gpu,
            args: if options.gpu { REAL_CARD } else { SAME_PICTURE }
                .iter()
                .map(OsStr::new)
                .collect(),
            ..LaunchOptions::default()
        })
        .context("could not start Chrome; install Chrome or Chromium, or set CHROME to its path")?;
        let leash = browser.get_process_id().map(Leash::on);
        // One call is stopped by its own timeout; this is for a page that no longer answers at all.
        let page = Connection::open(&browser, options.call_timeout + Duration::from_secs(5))?;
        page.call(Page::Enable {
            enable_file_chooser_opened_event: None,
        })?;
        let game = Self {
            page,
            seed: options.seed,
            call_timeout: options.call_timeout,
            pressed: RefCell::default(),
            fingers: RefCell::default(),
            touch: Cell::new(false),
            watching: Cell::new(false),
            video: RefCell::default(),
            tape: tape.map(|tape| Playing {
                tape,
                played: Cell::new(0),
                sizes: Cell::new(0),
            }),
            backend: None,
            _leash: leash,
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
        if options.own_loop {
            game.load_driven(url, options.seed, "window.__gameMcpOwn = true;")?;
            return Ok(game);
        }
        let script = game.before_load(&format!("{COLLECT_ERRORS};{PAGE}"))?;
        game.navigate(url)?;
        if !game.wait_until_loaded()? {
            // No hook. Load it again with a clock that only moves when told to.
            game.page
                .call(Page::RemoveScriptToEvaluateOnNewDocument { identifier: script })?;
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
            .page
            .call(Page::AddScriptToEvaluateOnNewDocument {
                source: source.to_owned(),
                world_name: None,
                include_command_line_api: None,
                run_immediately: None,
            })?
            .identifier)
    }

    fn navigate(&self, url: &Url) -> Result<()> {
        let went = self.page.call(Page::Navigate {
            url: url.to_string(),
            referrer: None,
            transition_Type: None,
            frame_id: None,
            referrer_policy: None,
        })?;
        if let Some(error) = went.error_text {
            bail!("could not open {url}: {error}");
        }
        Ok(())
    }

    fn resize(&self, width: u32, height: u32) -> Result<()> {
        self.page.call(Emulation::SetDeviceMetricsOverride {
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

    pub(crate) fn report(&self) -> Result<Report> {
        self.ensure_local()?;
        let text = self.read();
        self.ensure_local()?;
        Report::parse(&text?)
    }

    pub(crate) fn hide(&self, away: bool) -> Result<()> {
        self.evaluate(&format!("__gameMcp.hide({away})"))?;
        Ok(())
    }

    fn hooked(&self) -> Result<bool> {
        Ok(self.evaluate("__gameMcp.hooked()")? == true)
    }

    pub(crate) fn redraw(&self) -> Result<()> {
        self.evaluate("__gameMcp.redraw()")?;
        Ok(())
    }

    pub(crate) fn check(&self, expect: &Expect) -> Result<Option<String>> {
        failed(expect, &self.read()?)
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
        let url = self
            .page
            .call(Target::GetTargetInfo { target_id: None })?
            .target_info
            .url;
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
        let picture = self.page.call(Page::CaptureScreenshot {
            format: Some(Page::CaptureScreenshotFormatOption::Png),
            quality: None,
            clip: None,
            from_surface: Some(true),
            capture_beyond_viewport: None,
            optimize_for_speed: None,
        })?;
        Ok(BASE64_STANDARD.decode(picture.data)?)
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
        let (started, mut last_here) = (Instant::now(), Instant::now());
        while started.elapsed() < LOAD_TIMEOUT.max(self.call_timeout) {
            match self.ensure_local() {
                Ok(()) => last_here = Instant::now(),
                Err(left) if last_here.elapsed() > ARRIVE_GRACE => return Err(left),
                Err(_) => {}
            }
            let state = self.evaluate(
                "document.readyState === 'complete' && __gameMcp.hooked() ? 'hook' : __gameMcp.ready() ? 'none' : 'loading'",
            );
            // An error here is a page still navigating; the deadline decides.
            match state.as_ref().ok().and_then(Value::as_str) {
                Some(found @ ("hook" | "none")) => {
                    self.ensure_local()?;
                    self.forget_pages_before()?;
                    return Ok(found == "hook");
                }
                _ => std::thread::sleep(Duration::from_millis(10)),
            }
        }
        // Still loading something, but perhaps already playable.
        self.ensure_local().map(|()| false)
    }

    /// In Chrome on Linux a finger that moves to the right goes back a page, and the game would be gone.
    fn forget_pages_before(&self) -> Result<()> {
        self.page.call(Page::ResetNavigationHistory(None))?;
        Ok(())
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
        // `await`, and never stops waiting for a promise. So the wait ends here too.
        let started = Instant::now();
        let reply = match self.page.call_within(ask, limit + ANSWER_GRACE) {
            // Code that Chrome stopped itself comes back as no more than "Internal error".
            Err(error) if error.is::<NoAnswer>() || started.elapsed() >= limit => {
                if error.is::<NoAnswer>() {
                    self.page.call(Runtime::TerminateExecution(None))?;
                }
                bail!(
                    "no answer within {} seconds: an endless loop, a promise that never ends, or too much for one call, such as a heavy scene drawn without the graphics card (gpu). Open the game again",
                    limit.as_secs()
                );
            }
            reply => reply?,
        };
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
        // After an error too, or the next script would still be filmed and watched.
        let video = self.end_video();
        let outcome = ended.and(self.end_watch(&mut checks)).and_then(|()| {
            shots.extend(video?);
            Ok((self.report()?.with(checks), shots))
        });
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
        let limit = self.call_timeout * steps.div_ceil(clock::STEPS_PER_CALL);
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

    fn speed(&self, causes: bool) -> Result<Value> {
        let text = self.whole_text(&format!("__gameMcp.speed({causes}).then(JSON.stringify)"))?;
        Ok(serde_json::from_str(&text)?)
    }

    fn start(&self) -> Result<Option<Start>> {
        let text = self.whole_text("__gameMcp.start().then(JSON.stringify)")?;
        Ok(Some(serde_json::from_str::<Start>(&text)?.judged()))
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
        self.page.call(Runtime::Enable(None))?;
        let compiled = self.page.call(Runtime::CompileScript {
            expression: format!("(async () => {{ {expression} }})"),
            source_url: String::new(),
            persist_script: false,
            execution_context_id: None,
        });
        // Else Chrome sends every line of the console, and nobody reads it.
        self.page.call(Runtime::Disable(None))?;
        if compiled?.exception_details.is_none() {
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
fn with_check_options(mut url: Url, seed: u32, is_manual: bool) -> Url {
    let kept: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(name, _)| name != "manual" && name != "seed")
        .map(|(name, value)| (name.into_owned(), value.into_owned()))
        .collect();
    // Whoever plays the game's own loop comes without a seed, as a person does.
    let manual = is_manual.then_some(("manual", "1"));
    let seed = is_manual.then(|| ("seed", seed.to_string()));
    url.query_pairs_mut()
        .clear()
        .extend_pairs(kept)
        .extend_pairs(manual)
        .extend_pairs(seed);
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
            with_check_options(url.clone(), 7, true).as_str(),
            "http://localhost/?level=2&manual=1&seed=7"
        );
        assert_eq!(
            with_check_options(url, 7, false).as_str(),
            "http://localhost/?level=2"
        );
    }
}
