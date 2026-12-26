//! One Unity game, played in an Editor that is already open, through Unity's own `unity` command line.
//!
//! The project needs two packages: Unity's `com.unity.pipeline`, which answers the command line, and this
//! repository's `unity/` folder, which holds the `GameHook` the game installs itself in.

use std::{
    cell::Cell,
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

use crate::{
    app,
    game::{
        BOT_EVERY, Checks, Game, Look, OpenOptions, Paths, REAL_TIME_LIMIT, Report, Shot, Walk,
        bot_turns, clip, clip_all, cut_text, failed, real_time,
    },
    script::{Action, Skill},
};

/// Compiling and entering Play Mode reload the project's code, which takes a while in a big project.
const RELOAD_TIMEOUT: Duration = Duration::from_secs(120);
/// The largest side of a picture Unity writes.
const MAX_SIDE: i64 = 4096;
/// How long a game that logged an error may still take to install its hook.
const CRASH_GRACE: Duration = Duration::from_secs(3);
/// How long a game may take to install its hook before it counts as one without.
const HOOK_GRACE: Duration = Duration::from_secs(8);
/// Starting Unity itself, which imports the whole project the first time.
const START_TIMEOUT: &str = "600";
/// The `unity/` folder of this repository, as a project names it.
const PACKAGE: &str = "com.prastuvwxyz.game-mcp";
const POLL: Duration = Duration::from_millis(250);

pub struct UnityGame {
    editor: Editor,
    call_timeout: Duration,
    /// Where the console stood when the game was opened, so older errors are not blamed on it.
    console: (i64, String),
    /// The Editor setting to put back on close.
    ticked_before: bool,
    /// The game has no hook: the Editor is paused and advanced frame by frame.
    frames: bool,
    /// The Game view's size before a `size` action, to put back on close.
    size_before: Cell<Option<(i64, i64)>>,
}

impl UnityGame {
    pub fn open(project: &Path, options: &OpenOptions) -> Result<Self> {
        Self::open_with(find_cli(), project, options)
    }

    /// Like [`UnityGame::open`], with the path of the `unity` command line given.
    pub fn open_with(cli: PathBuf, project: &Path, options: &OpenOptions) -> Result<Self> {
        let editor = Editor {
            cli,
            project: project.canonicalize()?,
            started: Cell::new(false),
        };
        let status = match editor.run(&["editor", "status"], &[], options.call_timeout) {
            Ok(status) => status,
            Err(_) if !editor.is_open() => {
                editor.start()?;
                editor.run(&["editor", "status"], &[], options.call_timeout)?
            }
            Err(error) => return Err(error).context("the Editor is open but does not answer"),
        };
        // Someone may be testing by hand; taking over would lose what they were doing.
        ensure!(
            status["playMode"] == "stopped",
            "the Editor is already in Play Mode. If nobody is using it, run `unity command editor.playmode stop --project-path {}`",
            editor.project.display()
        );
        editor.recompile(options.call_timeout)?;
        let console = editor.run(&["console", "status"], &[], options.call_timeout)?;
        editor
            .eval(&arm(options.seed, false), options.call_timeout)
            .context("could not reach GameMcp.GameHook; add the game-mcp package to the project")?;

        // Built before Play Mode starts, so any failure from here on puts the Editor back.
        let mut game = Self {
            editor,
            call_timeout: options.call_timeout,
            console: (
                console["cursor"].as_i64().unwrap_or(-1),
                console["session"].as_str().unwrap_or_default().to_owned(),
            ),
            ticked_before: status["autoTick"] == true,
            frames: false,
            size_before: Cell::new(None),
        };
        // An Editor without focus stops updating; this keeps it going.
        game.command(&["editor", "set_auto_tick"], &["--enabled", "true"])?;
        game.editor
            .run(&["editor.playmode", "start"], &[], RELOAD_TIMEOUT)?;
        if !game.wait_for_hook()? {
            // No hook. Start again, paused from the first frame, so the same seed plays the same.
            game.command(&["editor.playmode", "stop"], &[])?;
            game.eval(&arm(options.seed, true))?;
            game.editor
                .run(&["editor.playmode", "start"], &[], RELOAD_TIMEOUT)?;
            game.wait_for_hook()?;
            game.frames = true;
            game.step(1)?;
        }
        Ok(game)
    }

    /// True when the game has a hook, false when it runs without one.
    fn wait_for_hook(&self) -> Result<bool> {
        let started = Instant::now();
        let mut answered: Option<Instant> = None;
        let mut last = String::from("Play Mode did not start");
        while started.elapsed() < RELOAD_TIMEOUT {
            match self.eval("return GameMcp.GameHook.Manual && GameMcp.GameHook.Current != null;") {
                Ok(Value::Bool(true)) => return Ok(true),
                // Play Mode runs without the game. It may still be loading, unless it broke on the way.
                Ok(_) => {
                    let waited = answered.get_or_insert_with(Instant::now).elapsed();
                    if waited > CRASH_GRACE {
                        let errors = self.errors()?;
                        ensure!(
                            errors.is_empty(),
                            "the game failed before it called GameHook.Install: {}",
                            errors.join("\n")
                        );
                    }
                    if waited > HOOK_GRACE {
                        return Ok(false);
                    }
                }
                // Expected while the code reloads; kept in case it never stops.
                Err(error) => last = format!("{error:#}"),
            }
            std::thread::sleep(POLL);
        }
        bail!(
            "the game was not ready within {} s: {last}",
            RELOAD_TIMEOUT.as_secs()
        )
    }

    fn command(&self, name: &[&str], flags: &[&str]) -> Result<Value> {
        self.editor.run(name, flags, self.call_timeout)
    }

    fn eval(&self, code: &str) -> Result<Value> {
        self.editor.eval(code, self.call_timeout)
    }

    fn screenshot(&self) -> Result<Vec<u8>> {
        // The rules have moved but the picture has not: let two frames begin, so one is complete.
        let view = self.eval(
            "UnityEditor.PlayModeWindow.GetRenderingResolution(out uint width, out uint height); return new { frame = UnityEngine.Time.frameCount, width, height };",
        )?;
        let number = |name: &str| view[name].as_i64().with_context(|| format!("no {name}"));
        // Unity stretches the picture to the size asked for, and caps each side at MAX_SIDE.
        let (width, height) = (number("width")?, number("height")?);
        let longest = width.max(height).max(MAX_SIDE);
        let side = |length: i64| (length * MAX_SIDE / longest).max(1).to_string();
        let condition = json!({
            "member": "UnityEngine.Time.frameCount",
            "op": "greaterThan",
            "value": number("frame")? + 1,
        });
        // A paused Editor draws no new frames by itself; it repaints for the picture.
        let wait = if self.frames {
            json!({ "met": true })
        } else {
            self.command(
                &["job", "wait"],
                &["--condition", &condition.to_string(), "--timeout", "10"],
            )?
        };
        // A frozen Editor still returns its last picture, which would look like proof.
        ensure!(
            wait["met"] == true,
            "Unity is not drawing new frames, so a screenshot would be stale"
        );
        let folder = tempfile::tempdir()?;
        let file = folder.path().join("shot.png");
        let path = file.to_str().context("the temp folder is not UTF-8")?;
        self.command(
            &["capture", "game_view"],
            &[
                "--source",
                "screen",
                "--width",
                &side(width),
                "--height",
                &side(height),
                "--output-path",
                path,
            ],
        )?;
        fs::read(&file).context("Unity saved no screenshot")
    }

    fn read(&self) -> Result<String> {
        let text = self.eval("return GameMcp.GameHook.Report();")?;
        Ok(text
            .as_str()
            .context("the game returned no report")?
            .to_owned())
    }

    /// Errors in the Editor's console since the game was opened.
    fn errors(&self) -> Result<Vec<String>> {
        let (cursor, session) = &self.console;
        let logs = self.command(
            &["console", "get"],
            &[
                "--level",
                "error",
                "--since",
                &cursor.to_string(),
                "--since-session",
                session,
            ],
        )?;
        Ok(clip_all(
            logs["entries"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|entry| entry["message"].as_str().map(str::to_owned))
                .collect(),
        ))
    }
}

impl UnityGame {
    /// Several actions in one call: each call starts a process.
    fn send(&self, part: &[Action]) -> Result<()> {
        let calls: String = part.iter().filter_map(call).collect();
        if calls.is_empty() {
            return Ok(());
        }
        // The limit is per action, as on the web.
        let timeout = self.call_timeout * u32::try_from(part.len())?;
        self.editor
            .eval(
                &format!("var game = GameMcp.GameHook.Current; {calls}"),
                timeout,
            )
            .context("the game failed while playing")?;
        Ok(())
    }

    fn step(&self, count: u32) -> Result<()> {
        self.send(&[Action::Step(count)])
    }

    fn bot(&self, code: &str, steps: u32) -> Result<u32> {
        bot_turns(steps, |left, first| {
            let turn = self
                .eval(&format!(
                    "return GameMcp.Bot.Play((state, scene, memory) => {{ {code}\n }}, {left}, {BOT_EVERY}, {first});"
                ))
                .context("the bot failed")?;
            Ok(serde_json::from_value(turn)?)
        })
    }

    fn size(&self) -> Result<(i64, i64)> {
        let size = self.eval("UnityEditor.PlayModeWindow.GetRenderingResolution(out uint width, out uint height); return new { width, height };")?;
        let side = |name: &str| size[name].as_i64().with_context(|| format!("no {name}"));
        Ok((side("width")?, side("height")?))
    }

    fn resize(&self, width: i64, height: i64) -> Result<()> {
        self.eval(&format!(
            "UnityEditor.PlayModeWindow.SetCustomRenderingResolution({width}, {height}, \"game-mcp\");"
        ))?;
        Ok(())
    }

    fn text(&self, ask: &str) -> Result<String> {
        Ok(cut_text(&self.whole_text(ask)?))
    }

    /// Not cut, so JSON in it can still be read. The caller caps it.
    fn whole_text(&self, ask: &str) -> Result<String> {
        let answer = self.eval(&format!("return {ask};"))?;
        Ok(answer
            .as_str()
            .context("Unity returned no text")?
            .to_owned())
    }
}

/// An action that must be the last of its call, because game-mcp itself does something after it.
fn ends_call(action: &Action) -> bool {
    matches!(
        action,
        Action::Shot(_)
            | Action::Bot { .. }
            | Action::Expect(_)
            | Action::Keep(_)
            | Action::Size(..)
            | Action::Wait(_)
            | Action::Until(_)
    )
}

impl Game for UnityGame {
    fn play(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)> {
        ensure!(
            !actions
                .iter()
                .any(|a| matches!(a, Action::Net(_) | Action::Player(_))),
            "net and player work on the web only; in Unity use its Multiplayer Play Mode and Multiplayer Tools packages"
        );
        ensure!(
            !actions.iter().any(|a| matches!(
                a,
                Action::Move(..)
                    | Action::Drag(..)
                    | Action::Wheel(_)
                    | Action::Click(_)
                    | Action::Type(_)
                    | Action::Touch { .. }
                    | Action::Lift(_)
                    | Action::Away(_)
                    | Action::Layout
                    | Action::Look { .. }
                    | Action::Watch { .. }
                    | Action::WatchEnd
                    | Action::Tape { .. }
                    | Action::Restart(_)
                    | Action::Reload
                    | Action::Bot { live: true, .. }
                    | Action::Bot {
                        skill: Skill::Careless,
                        ..
                    }
            )),
            "move, drag, wheel, click, type, touch, lift, away, layout, watch, look, tape, reload, restart and a live or careless bot work on the web only; in Unity use tap, press and hold"
        );
        let (mut shots, mut checks) = (Vec::new(), Checks::default());
        // A loop, not a map: every part changes the game and may fail.
        for part in actions.split_inclusive(ends_call) {
            self.send(part)?;
            match part.last() {
                Some(Action::Shot(name)) => shots.push(Shot {
                    name: name.clone(),
                    png: self.screenshot()?,
                }),
                Some(Action::Bot {
                    code, steps, skill, ..
                }) => {
                    let code = match skill {
                        Skill::Idle => "return null;",
                        _ => code,
                    };
                    checks.bot_played(self.bot(code, *steps)?);
                }
                Some(Action::Keep(path)) => checks.keep(path, &[self.read()?])?,
                Some(Action::Expect(expect)) => checks.add(failed(expect, &self.read()?)?),
                Some(Action::Wait(time)) => {
                    real_time(*time, |steps| self.step(steps), || Ok(false))?;
                }
                Some(Action::Until(expect)) => {
                    let check = || failed(expect, &self.read()?);
                    real_time(
                        REAL_TIME_LIMIT,
                        |steps| self.step(steps),
                        || Ok(check()?.is_none()),
                    )?;
                    checks.add(check()?);
                }
                Some(Action::Size(width, height)) => {
                    if self.size_before.get().is_none() {
                        self.size_before.set(Some(self.size()?));
                    }
                    self.resize(i64::from(*width), i64::from(*height))?;
                }
                _ => {}
            }
        }
        let mut report = Report::parse(&self.read()?)?.with(checks);
        report.errors = self.errors()?;
        Ok((report, shots))
    }

    fn inspect(&self, look: &Look) -> Result<String> {
        self.text(&format!(
            "GameMcp.Look.Inspect({}, {}, {})",
            json!(look.find),
            look.depth,
            look.limit
        ))
    }

    fn path(&self, walk: &Walk) -> Result<Paths> {
        let walker = walk.walker();
        Paths::parse(&self.whole_text(&format!(
            "GameMcp.Walk.Path({}, {}, {}d, {}d, {}d)",
            json!(walk.from()),
            json!(walk.to()),
            walker.radius,
            walker.height,
            walker.step
        ))?)
    }

    fn set(&self, object: &str, property: &str, value: &Value) -> Result<String> {
        self.text(&format!(
            "GameMcp.Change.Set({}, {}, {})",
            json!(object),
            json!(property),
            literal(value)?
        ))
    }

    fn measure(&self, steps: u32) -> Result<Value> {
        let text = self.text(&format!("GameMcp.Measure.Run({steps})"))?;
        Ok(serde_json::from_str(&text)?)
    }

    fn eval(&self, code: &str) -> Result<String> {
        // An expression gives its value; anything with a `;` is taken as it is.
        let code = code.trim();
        let code = if code.contains(';') {
            code.to_owned()
        } else {
            format!("return {code};")
        };
        Ok(cut_text(&self.eval(&code)?.to_string()))
    }
}

/// A JSON value as C#. JSON and C# write text the same way.
fn literal(value: &Value) -> Result<String> {
    Ok(match value {
        Value::Null | Value::Bool(_) | Value::String(_) => value.to_string(),
        Value::Number(number) => format!("{number}d"),
        Value::Array(items) if items.iter().all(Value::is_number) => {
            let numbers: Vec<String> = items.iter().map(|n| format!("{n}d")).collect();
            format!("new double[] {{ {} }}", numbers.join(", "))
        }
        _ => bail!("give a number, text, true, false or a list of numbers"),
    })
}

fn arm(seed: u32, frames: bool) -> String {
    let frames = if frames { ", true" } else { "" };
    format!("GameMcp.GameHook.Arm(unchecked((int){seed}u){frames});")
}

impl Drop for UnityGame {
    fn drop(&mut self) {
        // Nobody is left to report to; each step is worth trying even if the one before failed.
        let _ = self.command(&["editor.playmode", "stop"], &[]);
        if let Some((width, height)) = self.size_before.get() {
            let _ = self.resize(width, height);
        }
        // If Play Mode never began, the next person to press Play would get a frozen game.
        let _ = self.eval("GameMcp.GameHook.Disarm();");
        if !self.ticked_before {
            let _ = self.command(&["editor", "set_auto_tick"], &["--enabled", "false"]);
        }
        if self.editor.started.get() {
            self.editor.quit();
        }
    }
}

/// Builds the project as a Mac app with Unity's own `unity build`, in an Editor without a window.
pub fn build_app(project: &Path, out: &Path) -> Result<PathBuf> {
    build_app_with(find_cli(), project, out)
}

/// Like [`build_app`], with the path of the `unity` command line given.
pub fn build_app_with(cli: PathBuf, project: &Path, out: &Path) -> Result<PathBuf> {
    let editor = Editor {
        cli,
        project: project.canonicalize()?,
        started: Cell::new(false),
    };
    ensure!(
        !editor.is_open(),
        "Unity opens a project once: close the Editor that has {} open, then try again",
        editor.project.display()
    );
    let name = product_name(&editor.project)?;
    let path = app::bundle_path(out, &name)?;
    let output = path.to_str().context("the path is not UTF-8")?;
    let mut flags = vec!["--target", "StandaloneOSX", "--output", output, "--no-tail"];
    // The package also builds a game that is all code and has no scene; Unity by itself does not.
    if editor.packages()?.contains(PACKAGE) {
        flags.extend(["--execute-method", "GameMcp.AppBuild.Run"]);
    }
    editor.cli(&["build"], &flags)?;
    ensure!(path.exists(), "Unity built nothing at {output}");
    Ok(path)
}

fn product_name(project: &Path) -> Result<String> {
    let settings = fs::read_to_string(project.join("ProjectSettings/ProjectSettings.asset"))
        .context("the project has no ProjectSettings/ProjectSettings.asset")?;
    settings
        .lines()
        .find_map(|line| line.trim().strip_prefix("productName:"))
        .map(|name| name.trim().trim_matches(['"', '\'']).to_owned())
        .context("the project has no product name")
}

/// The C# for one action. Key codes are letters and digits only (see `script`), so they need no escaping.
fn call(action: &Action) -> Option<String> {
    Some(match action {
        Action::Press(code) => format!("game.Press(\"{code}\"); "),
        Action::Hold(code) => format!("game.Hold(\"{code}\", true); "),
        Action::Release(code) => format!("game.Hold(\"{code}\", false); "),
        Action::Tap(x, y) => format!("game.Tap({x}f, {y}f); "),
        Action::Step(count) => format!("game.Step({count}); "),
        _ => return None,
    })
}

struct Editor {
    cli: PathBuf,
    project: PathBuf,
    /// Opened by us, without a window, so it is ours to close.
    started: Cell<bool>,
}

impl Editor {
    /// Unity keeps this file locked in every project that is open, also one that is still starting.
    fn is_open(&self) -> bool {
        let answer = self.cli(&["status"], &[]);
        answer.is_ok_and(|text| {
            serde_json::from_str::<Value>(&text).is_ok_and(|v| v["data"]["count"] != 0)
        })
    }

    fn packages(&self) -> Result<String> {
        fs::read_to_string(self.project.join("Packages/manifest.json"))
            .context("the project has no Packages/manifest.json")
    }

    fn start(&self) -> Result<()> {
        let packages = self.packages()?;
        let project = self.project.display();
        for (package, how) in [
            (
                "com.unity.pipeline",
                format!("run `unity pipeline install --project-path {project}`"),
            ),
            (
                PACKAGE,
                "add it to Packages/manifest.json as in the README of game-mcp".to_owned(),
            ),
        ] {
            ensure!(
                packages.contains(package),
                "the project needs the package {package}: {how}"
            );
        }
        self.cli(
            &["open"],
            &["--batchmode", "--until-ready", "--timeout", START_TIMEOUT],
        )
        .context(
            "Unity did not start; is the project open in another Editor, or a licence missing?",
        )?;
        self.started.set(true);
        Ok(())
    }

    fn quit(&self) {
        let _ = self.cli(&["close"], &[]);
    }

    /// Runs the command line itself, not a command inside the Editor.
    fn cli(&self, name: &[&str], flags: &[&str]) -> Result<String> {
        let mut command = Command::new(&self.cli);
        command.args(name);
        if name == ["status"] {
            command.arg("--project-path");
        }
        let output = command
            .arg(&self.project)
            .args(flags)
            .args(["--non-interactive", "--no-banner", "--format", "json"])
            .output()
            .with_context(|| self.missing())?;
        let text = String::from_utf8_lossy(&output.stdout);
        ensure!(
            output.status.success(),
            "unity {}: {}",
            name.join(" "),
            clip(text.trim())
        );
        Ok(text.into_owned())
    }

    fn missing(&self) -> String {
        format!(
            "could not run {}; install the Unity CLI, or set UNITY_CLI to its path",
            self.cli.display()
        )
    }

    /// Runs one Editor command and returns its result.
    fn run(&self, name: &[&str], flags: &[&str], timeout: Duration) -> Result<Value> {
        let output = Command::new(&self.cli)
            .arg("command")
            .args(name)
            .arg("--project-path")
            .arg(&self.project)
            .args(["--timeout", &timeout.as_secs().max(1).to_string()])
            .args(["--result-only", "--non-interactive", "--no-banner"])
            // Past this fence a flag belongs to the Editor's command, not to the command line's own.
            .arg("--")
            .args(flags)
            .output()
            .with_context(|| self.missing())?;
        let text = String::from_utf8_lossy(&output.stdout);
        if !output.status.success() {
            let details = String::from_utf8_lossy(&output.stderr);
            let details = if details.trim().is_empty() {
                text
            } else {
                details
            };
            bail!("unity {}: {}", name.join(" "), clip(details.trim()));
        }
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(text.trim())
            .with_context(|| format!("unity {} did not answer in JSON", name.join(" ")))
    }

    /// Loads changed scripts. An Editor without focus does not notice them by itself.
    fn recompile(&self, timeout: Duration) -> Result<()> {
        let mut state = self
            .run(&["script", "recompile"], &[], RELOAD_TIMEOUT)
            .context("the project does not compile")?;
        let id = state["operation"]["id"].as_str().map(str::to_owned);
        let started = Instant::now();
        loop {
            ensure!(
                state["failed"] != true && state["status"] != "failed",
                "the project does not compile: {}",
                clip(&state["errors"].to_string())
            );
            if matches!(
                state["status"].as_str(),
                Some("completed" | "up_to_date" | "superseded")
            ) {
                return Ok(());
            }
            ensure!(
                started.elapsed() < RELOAD_TIMEOUT,
                "Unity did not finish compiling within {} s",
                RELOAD_TIMEOUT.as_secs()
            );
            std::thread::sleep(POLL);
            let id = id
                .as_deref()
                .context("Unity named no compile to wait for")?;
            state = self.run(&["script", "recompile_status"], &["--id", id], timeout)?;
        }
    }

    fn eval(&self, code: &str, timeout: Duration) -> Result<Value> {
        // Unity has a limit of its own, 30 s unless told otherwise.
        let limit = timeout.as_secs().max(1).to_string();
        self.run(
            &["script", "eval"],
            &["--timeout", &limit, "--code", code],
            timeout,
        )
    }
}

fn find_cli() -> PathBuf {
    if let Some(path) = env::var_os("UNITY_CLI") {
        return path.into();
    }
    // Unity's installer puts it here and changes PATH only for new shells.
    env::home_dir()
        .map(|home| home.join(".unity/bin/unity"))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| OsString::from("unity").into())
}
