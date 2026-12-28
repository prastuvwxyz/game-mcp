//! The same game in Safari, through Apple's own `safaridriver`. Most iPhones and many Macs play in this engine.
//!
//! Safari shows a window and runs one session at a time. Nothing can be put into a page before it loads, so our
//! server puts the page's code in front, as for a recording. For a folder with a `window.game` hook.

use std::{
    cell::Cell,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde_json::{Value, json};
use url::Url;

use super::{
    COLLECT_ERRORS, LOAD_TIMEOUT, ONLY_LOCAL, READ_REPORT, clock::bot_function, is_local,
    leash::Leash, page::PAGE, server::StaticServer, with_check_options,
};
use crate::{
    adapter::pace::{BOT_EVERY, REAL_TIME_LIMIT, bot_turns, real_time},
    domain::{
        report::{Checks, Format, Report, Shot, clip, cut_text, failed},
        script::{Action, Pad, check_size},
        walk::{Paths, Walk},
    },
    port::{Game, Look, OpenOptions},
};

const START_TIMEOUT: Duration = Duration::from_secs(10);

pub struct SafariGame {
    driver: Driver,
    call_timeout: Duration,
    watching: Cell<bool>,
    _server: StaticServer,
}

impl SafariGame {
    pub fn open(folder: &str, options: &OpenOptions) -> Result<Self> {
        ensure!(cfg!(target_os = "macos"), "Safari is on a Mac only");
        ensure!(
            Path::new(folder).is_dir(),
            "for Safari give the game's folder, not {folder}"
        );
        check_size(options.width, options.height)?;
        let front = format!("{COLLECT_ERRORS};{PAGE}");
        let server = StaticServer::with_script(Path::new(folder), front)?;
        let game = Self {
            driver: Driver::start(options.call_timeout)?,
            call_timeout: options.call_timeout,
            watching: Cell::new(false),
            _server: server,
        };
        let url = with_check_options(Url::parse(&game._server.url())?, options.seed, true);
        game.driver.ask("url", &json!({ "url": url.as_str() }))?;
        let started = Instant::now();
        while game.evaluate("!!window.__gameMcp?.hooked()")? != true {
            if started.elapsed() > LOAD_TIMEOUT {
                let errors = game.evaluate("(window.__gameMcpErrors ?? []).join('; ')")?;
                bail!(
                    "no window.game after {} s, and in Safari a game needs that hook (guide: hook). The page says: {}",
                    LOAD_TIMEOUT.as_secs(),
                    errors
                        .as_str()
                        .filter(|it| !it.is_empty())
                        .unwrap_or("nothing")
                );
            }
            thread::sleep(Duration::from_millis(50));
        }
        game.resize(options.width, options.height)?;
        Ok(game)
    }

    /// The window is larger than the page in it.
    fn resize(&self, width: u32, height: u32) -> Result<()> {
        let mut found = Value::Null;
        for _ in 0..2 {
            found = self.evaluate("[innerWidth, innerHeight, outerWidth, outerHeight]")?;
            let side = |i: usize| found[i].as_i64().unwrap_or_default();
            if (side(0), side(1)) == (width.into(), height.into()) {
                return Ok(());
            }
            let rect = json!({ "width": i64::from(width) + side(2) - side(0), "height": i64::from(height) + side(3) - side(1) });
            self.driver.ask("window/rect", &rect)?;
            self.evaluate("__gameMcp.settle()")?;
        }
        found = self.evaluate("[innerWidth, innerHeight]").unwrap_or(found);
        ensure!(
            found == json!([width, height]),
            "Safari's window gives the page {found}, not {width}x{height}: choose a size that fits on this screen, and at least about 575 wide"
        );
        Ok(())
    }

    fn evaluate(&self, expression: &str) -> Result<Value> {
        let script = format!("{ONLY_LOCAL}return ({expression});");
        self.at_home(|| {
            self.driver
                .ask("execute/sync", &json!({ "script": script, "args": [] }))
        })
    }

    /// Does this only while the game is on this computer, and drops the answer when it has left meanwhile,
    /// errors included: a page elsewhere must not get to speak to the agent. Asks the browser, not the page.
    fn at_home<T>(&self, act: impl FnOnce() -> Result<T>) -> Result<T> {
        self.ensure_local()?;
        let answer = act();
        self.ensure_local()?;
        answer
    }

    fn ensure_local(&self) -> Result<()> {
        let url = self.driver.get("url")?;
        let url = url.as_str().and_then(|it| Url::parse(it).ok());
        ensure!(
            url.is_some_and(|it| is_local(&it)),
            "the game left this computer, so it is not played on"
        );
        Ok(())
    }

    fn whole_text(&self, ask: &str) -> Result<String> {
        let answer = self.evaluate(ask)?;
        Ok(answer
            .as_str()
            .context("the page returned no text")?
            .to_owned())
    }

    fn check(&self, expect: &crate::domain::expect::Expect) -> Result<Option<String>> {
        failed(expect, &self.whole_text(READ_REPORT)?)
    }

    fn live(&self, limit: u32, done: impl Fn() -> Result<bool>) -> Result<()> {
        let step = |steps| {
            self.evaluate(&format!("__gameMcp.stepUnseen({steps})"))
                .map(drop)
        };
        real_time(limit, step, done)?;
        self.evaluate("__gameMcp.redraw()").map(drop)
    }

    fn tap(&self, x: f64, y: f64) -> Result<()> {
        let act = |kind: &str| json!({ "type": kind, "button": 0 });
        let acts = json!({ "actions": [{ "type": "pointer", "id": "mouse", "actions": [
            { "type": "pointerMove", "duration": 0, "x": x.round(), "y": y.round() }, act("pointerDown"), act("pointerUp")
        ] }] });
        self.at_home(|| self.driver.ask("actions", &acts)).map(drop)
    }

    fn end_watch(&self, checks: &mut Checks) -> Result<()> {
        if self.watching.take() {
            let watched = self.whole_text("JSON.stringify(__gameMcp.endMotion())")?;
            checks.add_watched(serde_json::from_str(&watched)?);
        }
        Ok(())
    }

    fn run(&self, action: &Action, shots: &mut Vec<Shot>, checks: &mut Checks) -> Result<()> {
        let say = |ask: String| self.evaluate(&ask).map(drop);
        match action {
            Action::Press(code) => say(format!("window.game.press({})", json!(code)))?,
            Action::Hold(code) => say(format!("window.game.hold({}, true)", json!(code)))?,
            Action::Release(code) => say(format!("window.game.hold({}, false)", json!(code)))?,
            Action::Step(count) => say(format!("__gameMcp.advance({count})"))?,
            Action::Tap(x, y) => self.tap(*x, *y)?,
            Action::Click(words) => {
                let at = self.evaluate(&format!("__gameMcp.clickPoint({})", json!(words)))?;
                let (x, y) = serde_json::from_value(at)?;
                self.tap(x, y)?;
            }
            Action::Pad(button, how) => {
                let how = match how {
                    Pad::Press => "press",
                    Pad::Down => "down",
                    Pad::Up => "up",
                };
                say(format!("__gameMcp.pad({button}, '{how}')"))?;
            }
            Action::Stick(side, (x, y)) => say(format!("__gameMcp.stick({side}, {x}, {y})"))?,
            Action::Bot {
                code,
                steps,
                skill,
                live: false,
            } => {
                let bot = bot_function(code, *skill);
                checks.bot_played(bot_turns(*steps, |left, first| {
                    let turn = self
                        .evaluate(&format!(
                            "__gameMcp.botPlay({bot}, {left}, {BOT_EVERY}, {first}, {left})"
                        ))
                        .context("the bot failed")?;
                    Ok(serde_json::from_value(turn)?)
                })?);
            }
            Action::Wait(time) => self.live(*time, || Ok(false))?,
            Action::Until(expect) => {
                self.live(REAL_TIME_LIMIT, || Ok(self.check(expect)?.is_none()))?;
                checks.add(self.check(expect)?);
            }
            Action::Expect(expect) => checks.add(self.check(expect)?),
            Action::Keep(path) => checks.keep(path, &[self.whole_text(READ_REPORT)?])?,
            Action::Size(width, height) => self.resize(*width, *height)?,
            Action::Layout => {
                let wrong = self.evaluate("__gameMcp.layout()")?;
                checks.add_all("layout", serde_json::from_value(wrong)?);
            }
            Action::Watch { picture, except } => {
                say(format!(
                    "__gameMcp.watchMotion({picture}, {})",
                    json!(except)
                ))?;
                self.watching.set(true);
            }
            Action::WatchEnd => {
                ensure!(self.watching.get(), "nothing is watched; use watch first");
                self.end_watch(checks)?;
            }
            Action::Look { hero, except } => {
                let looked = self.whole_text(&format!(
                    "JSON.stringify(__gameMcp.look({}, {}))",
                    json!(hero),
                    json!(except)
                ))?;
                checks.add_looked(serde_json::from_str(&looked)?, None, Vec::new());
            }
            Action::Shot(name) => {
                let picture = self.at_home(|| self.driver.get("screenshot"))?;
                let picture = picture.as_str().context("Safari gave no picture")?;
                shots.push(Shot {
                    name: name.clone(),
                    format: Format::Png,
                    bytes: BASE64_STANDARD.decode(picture)?,
                });
            }
            _ => bail!(
                "in Safari use press, hold, release, tap, click, pad, stick, size, step, bot, wait, until, keep, layout, watch, look, shot and expect; the rest works in Chrome"
            ),
        }
        Ok(())
    }

    fn text(&self, ask: &str) -> Result<String> {
        Ok(cut_text(&self.whole_text(ask)?))
    }
}

impl Game for SafariGame {
    fn play(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)> {
        let (mut shots, mut checks) = (Vec::new(), Checks::default());
        let ended = actions
            .iter()
            .try_for_each(|action| self.run(action, &mut shots, &mut checks));
        // After an error too, or the next script would still be watched.
        ended.and(self.end_watch(&mut checks))?;
        let report = Report::parse(&self.whole_text(READ_REPORT)?)?;
        Ok((report.with(checks), shots))
    }

    fn inspect(&self, look: &Look) -> Result<String> {
        self.text(&format!(
            "__gameMcp.inspect({}, {}, {})",
            json!(look.find),
            look.depth,
            look.limit
        ))
    }

    fn path(&self, _walk: &Walk) -> Result<Paths> {
        bail!("path is the same in every browser; ask Chrome")
    }

    fn set(&self, object: &str, property: &str, value: &Value) -> Result<String> {
        self.text(&format!(
            "__gameMcp.set({}, {}, {value})",
            json!(object),
            json!(property)
        ))
    }

    fn measure(&self, steps: u32) -> Result<Value> {
        let limit = self.call_timeout.as_secs();
        let text = self
            .whole_text(&format!("__gameMcp.measure({steps}).then(JSON.stringify)"))
            .with_context(|| format!("fewer steps may fit into {limit} s"))?;
        Ok(serde_json::from_str(&text)?)
    }

    fn speed(&self, _causes: bool) -> Result<Value> {
        bail!("speed works in Chrome only")
    }

    fn eval(&self, code: &str) -> Result<String> {
        self.text(&format!(
            "(async () => JSON.stringify(__gameMcp.brief(await (async () => {{ {code}\n }})(), 4)) ?? 'null')()"
        ))
    }
}

/// `safaridriver` and the one session in it.
struct Driver {
    port: u16,
    session: String,
    timeout: Duration,
    // The leash first, so the program is not ended twice.
    _leash: Leash,
    process: Child,
}

impl Driver {
    fn start(timeout: Duration) -> Result<Self> {
        let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        let process = Command::new("safaridriver")
            .args(["-p", &port.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("could not start safaridriver")?;
        let mut driver = Self {
            port,
            session: String::new(),
            timeout,
            _leash: Leash::on(process.id()),
            process,
        };
        let started = Instant::now();
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            ensure!(
                driver.process.try_wait()?.is_none() && started.elapsed() < START_TIMEOUT,
                "safaridriver did not start"
            );
            thread::sleep(Duration::from_millis(50));
        }
        let wanted = json!({ "capabilities": { "alwaysMatch": { "browserName": "safari" } } });
        let made = driver.send("POST", "/session", Some(&wanted)).context(
            "Safari cannot be driven: allow it once with `safaridriver --enable`, and close other driven windows",
        )?;
        made["sessionId"]
            .as_str()
            .context("safaridriver gave no session")?
            .clone_into(&mut driver.session);
        let limit = u64::try_from(timeout.as_millis())?;
        driver.ask("timeouts", &json!({ "script": limit }))?;
        Ok(driver)
    }

    fn ask(&self, what: &str, body: &Value) -> Result<Value> {
        self.send(
            "POST",
            &format!("/session/{}/{what}", self.session),
            Some(body),
        )
    }

    fn get(&self, what: &str) -> Result<Value> {
        self.send("GET", &format!("/session/{}/{what}", self.session), None)
    }

    /// One request of the WebDriver protocol. The other side is a program of this computer.
    fn send(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value> {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port))?;
        // Its own limit comes first and says more.
        stream.set_read_timeout(Some(self.timeout + Duration::from_secs(20)))?;
        let body = body.map(Value::to_string).unwrap_or_default();
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.port,
            body.len()
        )?;
        let mut answer = Vec::new();
        stream
            .read_to_end(&mut answer)
            .context("Safari does not answer")?;
        let end = answer
            .windows(4)
            .position(|it| it == b"\r\n\r\n")
            .context("safaridriver broke off")?;
        let mut answer: Value = serde_json::from_slice(&answer[end + 4..])
            .context("safaridriver did not answer in JSON")?;
        let mut value = answer["value"].take();
        if value["error"].is_string() {
            let why = value["message"].take();
            let why = why.as_str().unwrap_or("Safari refused");
            let why = why.trim_start_matches("A JavaScript exception occured: ");
            bail!("{}", clip(why.trim_end()));
        }
        Ok(value)
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        // Closes the window.
        if !self.session.is_empty() {
            drop(self.send("DELETE", &format!("/session/{}", self.session), None));
        }
        drop(self.process.kill());
        drop(self.process.wait());
    }
}
