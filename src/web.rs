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
use serde_json::{Value, json};
use std::sync::Arc;
use url::Url;

use crate::{
    game::{Game, OpenOptions, Report, Shot, clip, clip_all, failed},
    script::Action,
    serve::StaticServer,
};

/// How long the page may take to install its hook.
const HOOK_TIMEOUT: Duration = Duration::from_secs(15);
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

    fn run(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)> {
        let (mut shots, mut wrong) = (Vec::new(), Vec::new());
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
                Action::Expect(expect) => wrong.extend(failed(expect, &self.read()?)?),
            }
        }
        let mut report = Report::parse(&self.read()?)?;
        report.failed = clip_all(wrong);
        Ok((report, shots))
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

impl Game for WebGame {
    fn play(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)> {
        let outcome = self.run(actions);
        // Checked before the outcome is used, errors included: their text comes from the page, and
        // a page outside localhost must not get to speak to the agent.
        self.ensure_local()?;
        outcome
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
