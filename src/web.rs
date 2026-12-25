//! One browser game, opened in headless Chrome and driven through its `window.game` hook.

use std::{
    ffi::OsStr,
    path::Path,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail, ensure};
use headless_chrome::{
    Browser, LaunchOptions,
    browser::tab::{Tab, point::Point},
    protocol::cdp::{Page, Runtime},
};
use serde::Serialize;
use serde_json::{Value, json};
use std::sync::Arc;
use url::Url;

use crate::{script::Action, serve::StaticServer};

/// How long the page may take to install its hook.
const HOOK_TIMEOUT: Duration = Duration::from_secs(15);
/// An MCP session may sit idle while the agent edits code; after this the browser is dropped.
const IDLE_TIMEOUT: Duration = Duration::from_secs(60 * 60);
/// A state larger than this is cut, to protect the agent's context.
const MAX_STATE_CHARS: usize = 20_000;
/// The page controls these too, so they are capped here and not only in the page's script.
const MAX_TEXT_CHARS: usize = 500;
const MAX_LIST_ITEMS: usize = 50;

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
  walk(window.game.state, '');
  return JSON.stringify({ scene: window.game.scene ?? null, state: window.game.state ?? null,
    nonfinite, errors: window.__gameMcpErrors ?? [] });
})()";

#[derive(Debug, Clone)]
pub struct OpenOptions {
    pub seed: u32,
    pub width: u32,
    pub height: u32,
    /// How long one call into the game may run, so an endless loop in the game ends as an error.
    pub call_timeout: Duration,
}

impl Default for OpenOptions {
    fn default() -> Self {
        Self {
            seed: 1,
            width: 1280,
            height: 720,
            call_timeout: Duration::from_secs(20),
        }
    }
}

/// What the game looks like from the inside after a script.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub scene: Value,
    pub state: Value,
    /// Paths in `state` that hold NaN or Infinity.
    pub nonfinite: Vec<String>,
    /// Page errors, console errors and failed loads since the game was opened.
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Shot {
    pub name: String,
    pub png: Vec<u8>,
}

pub struct WebGame {
    tab: Arc<Tab>,
    call_timeout: Duration,
    // Dropping these closes Chrome and the file server.
    _browser: Browser,
    _server: Option<StaticServer>,
}

impl WebGame {
    /// Opens a folder with an `index.html`, or a loopback URL such as a dev server's.
    pub fn open(target: &str, options: &OpenOptions) -> Result<Self> {
        ensure!(
            (64..=4096).contains(&options.width) && (64..=4096).contains(&options.height),
            "width and height must be 64 to 4096"
        );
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
        tab.call_method(
            headless_chrome::protocol::cdp::Emulation::SetDeviceMetricsOverride {
                width: options.width,
                height: options.height,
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
            },
        )?;
        tab.call_method(Page::AddScriptToEvaluateOnNewDocument {
            source: COLLECT_ERRORS.to_owned(),
            world_name: None,
            include_command_line_api: None,
            run_immediately: None,
        })?;
        tab.navigate_to(url.as_str())
            .with_context(|| format!("could not open {url}"))?;

        let game = Self {
            tab,
            call_timeout: options.call_timeout,
            _browser: browser,
            _server: server,
        };
        game.wait_for_hook()?;
        Ok(game)
    }

    /// Runs the actions in order, then reads the game. Stops at the first action that fails.
    pub fn play(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)> {
        let outcome = self.run(actions);
        // Checked before the outcome is used, errors included: their text comes from the page, and
        // a page outside localhost must not get to speak to the agent.
        self.ensure_local()?;
        outcome
    }

    fn run(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)> {
        let mut shots = Vec::new();
        // A loop, not a map: each action changes the game and may fail.
        for action in actions {
            self.ensure_local()?;
            match action {
                Action::Press(code) => self.hook(&format!("press({})", json!(code)))?,
                Action::Hold(code) => self.hook(&format!("hold({}, true)", json!(code)))?,
                Action::Release(code) => self.hook(&format!("hold({}, false)", json!(code)))?,
                Action::Step(count) => self.hook(&format!("step({count})"))?,
                Action::Tap(x, y) => {
                    self.tab.click_point(Point { x: *x, y: *y })?;
                }
                Action::Shot(name) => shots.push(Shot {
                    name: name.clone(),
                    png: self.screenshot()?,
                }),
            }
        }
        Ok((self.report()?, shots))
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

    fn report(&self) -> Result<Report> {
        let text = self
            .evaluate(READ_REPORT)
            .context("could not read window.game")?;
        let mut report: Value =
            serde_json::from_str(text.as_str().context("window.game returned no JSON")?)?;
        let list = |value: Value| -> Result<Vec<String>> {
            let items: Vec<String> = serde_json::from_value(value)?;
            Ok(items
                .iter()
                .take(MAX_LIST_ITEMS)
                .map(|text| clip(text))
                .collect())
        };
        Ok(Report {
            scene: match report["scene"].take() {
                Value::String(scene) => clip(&scene).into(),
                other => cut(other),
            },
            state: cut(report["state"].take()),
            nonfinite: list(report["nonfinite"].take())?,
            errors: list(report["errors"].take())?,
        })
    }

    fn wait_for_hook(&self) -> Result<()> {
        let started = Instant::now();
        while started.elapsed() < HOOK_TIMEOUT {
            let ready = self.evaluate(
                "document.readyState === 'complete' && ['press', 'hold', 'step'].every(name => typeof window.game?.[name] === 'function')",
            );
            // An error here is a page still navigating; the deadline decides.
            if matches!(ready, Ok(Value::Bool(true))) {
                return self.ensure_local();
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let errors = self
            .evaluate("(window.__gameMcpErrors ?? []).join('; ')")
            .ok()
            .and_then(|v| v.as_str().map(clip))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| "none".to_owned());
        self.ensure_local()?;
        bail!(
            "the page did not install window.game with press, hold and step within {} s. Page errors: {errors}",
            HOOK_TIMEOUT.as_secs()
        )
    }

    fn evaluate(&self, expression: &str) -> Result<Value> {
        let reply = self.tab.call_method(Runtime::Evaluate {
            expression: format!("{ONLY_LOCAL}{expression}"),
            return_by_value: Some(true),
            generate_preview: None,
            silent: None,
            await_promise: Some(false),
            include_command_line_api: None,
            user_gesture: Some(true),
            object_group: None,
            context_id: None,
            throw_on_side_effect: None,
            timeout: Some(self.call_timeout.as_secs_f64() * 1000.0),
            disable_breaks: None,
            repl_mode: None,
            allow_unsafe_eval_blocked_by_csp: None,
            unique_context_id: None,
            serialization_options: None,
        })?;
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

fn locate(target: &str) -> Result<(Option<StaticServer>, Url)> {
    if !target.starts_with("http://") && !target.starts_with("https://") {
        let server = StaticServer::start(Path::new(target))?;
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

fn clip(text: &str) -> String {
    text.chars().take(MAX_TEXT_CHARS).collect()
}

fn cut(state: Value) -> Value {
    let text = state.to_string();
    if text.chars().count() <= MAX_STATE_CHARS {
        return state;
    }
    let head: String = text.chars().take(MAX_STATE_CHARS).collect();
    json!({ "truncated": true, "json_start": head })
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

    #[test]
    fn a_huge_state_is_cut() {
        let state = json!({ "text": "x".repeat(MAX_STATE_CHARS) });
        assert_eq!(cut(state)["truncated"], true);
        assert_eq!(cut(json!({ "hp": 3 })), json!({ "hp": 3 }));
    }
}
