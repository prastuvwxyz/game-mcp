//! One Unity game, played in an Editor that is already open, through Unity's own `unity` command line.
//!
//! The project needs two packages: Unity's `com.unity.pipeline`, which answers the command line, and this
//! repository's `unity/` folder, which holds the `GameHook` the game installs itself in.

use std::{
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
    game::{Game, OpenOptions, Report, Shot, clip, clip_all},
    script::Action,
};

/// Entering Play Mode reloads the project's code, which takes a while in a big project.
const PLAY_MODE_TIMEOUT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_millis(250);

pub struct UnityGame {
    editor: Editor,
    call_timeout: Duration,
    /// Where the console stood when the game was opened, so older errors are not blamed on it.
    console: (i64, String),
    /// The Editor setting to put back on close.
    ticked_before: bool,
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
        };
        let status = editor
            .run(&["editor", "status"], &[], options.call_timeout)
            .with_context(|| {
                format!(
                    "no Editor answers for {0}. Install the Pipeline package with `unity pipeline install --project-path {0}` and open the project with `unity open {0}`",
                    editor.project.display()
                )
            })?;
        // Someone may be testing by hand; taking over would lose what they were doing.
        ensure!(
            status["playMode"] == "stopped",
            "the Editor is already in Play Mode; stop it first"
        );
        let console = editor.run(&["console", "status"], &[], options.call_timeout)?;
        editor
            .eval(
                &format!("GameMcp.GameHook.Arm(unchecked((int){}u));", options.seed),
                options.call_timeout,
            )
            .context("could not reach GameMcp.GameHook; add the game-mcp package to the project")?;

        // Built before Play Mode starts, so any failure from here on puts the Editor back.
        let game = Self {
            editor,
            call_timeout: options.call_timeout,
            console: (
                console["cursor"].as_i64().unwrap_or(-1),
                console["session"].as_str().unwrap_or_default().to_owned(),
            ),
            ticked_before: status["autoTick"] == true,
        };
        // An Editor without focus stops updating; this keeps it going.
        game.command(&["editor", "set_auto_tick"], &["--enabled", "true"])?;
        game.editor
            .run(&["editor.playmode", "start"], &[], PLAY_MODE_TIMEOUT)?;
        game.wait_for_hook()?;
        Ok(game)
    }

    fn wait_for_hook(&self) -> Result<()> {
        let started = Instant::now();
        let mut last = String::from("no game called GameHook.Install");
        while started.elapsed() < PLAY_MODE_TIMEOUT {
            match self.eval("return GameMcp.GameHook.Manual && GameMcp.GameHook.Current != null;") {
                Ok(Value::Bool(true)) => return Ok(()),
                Ok(_) => {}
                // Expected while the code reloads; kept in case it never stops.
                Err(error) => last = format!("{error:#}"),
            }
            std::thread::sleep(POLL);
        }
        bail!(
            "the game was not ready within {} s: {last}",
            PLAY_MODE_TIMEOUT.as_secs()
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
        let frame = self
            .eval("return UnityEngine.Time.frameCount;")?
            .as_i64()
            .context("no frame count")?;
        let condition = json!({
            "member": "UnityEngine.Time.frameCount",
            "op": "greaterThan",
            "value": frame + 1,
        });
        let wait = self.command(
            &["job", "wait"],
            &["--condition", &condition.to_string(), "--timeout", "10"],
        )?;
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
            &["--source", "screen", "--output-path", path],
        )?;
        fs::read(&file).context("Unity saved no screenshot")
    }

    fn report(&self) -> Result<Report> {
        let text = self.eval("return GameMcp.GameHook.Report();")?;
        let mut report = Report::parse(text.as_str().context("the game returned no report")?)?;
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
        report.errors = clip_all(
            logs["entries"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|entry| entry["message"].as_str().map(str::to_owned))
                .collect(),
        );
        Ok(report)
    }
}

impl Game for UnityGame {
    fn play(&self, actions: &[Action]) -> Result<(Report, Vec<Shot>)> {
        let mut shots = Vec::new();
        // Each call starts a process, so everything between two screenshots goes in one. A loop, not a
        // map: every part changes the game and may fail.
        for part in actions.split_inclusive(|action| matches!(action, Action::Shot(_))) {
            let calls: String = part.iter().filter_map(call).collect();
            if !calls.is_empty() {
                self.eval(&format!("var game = GameMcp.GameHook.Current; {calls}"))
                    .context("the game failed while playing")?;
            }
            if let Some(Action::Shot(name)) = part.last() {
                shots.push(Shot {
                    name: name.clone(),
                    png: self.screenshot()?,
                });
            }
        }
        Ok((self.report()?, shots))
    }
}

impl Drop for UnityGame {
    fn drop(&mut self) {
        // Nobody is left to report to; each step is worth trying even if the one before failed.
        let _ = self.command(&["editor.playmode", "stop"], &[]);
        if !self.ticked_before {
            let _ = self.command(&["editor", "set_auto_tick"], &["--enabled", "false"]);
        }
    }
}

/// The C# for one action. Key codes are letters and digits only (see `script`), so they need no escaping.
fn call(action: &Action) -> Option<String> {
    Some(match action {
        Action::Press(code) => format!("game.Press(\"{code}\"); "),
        Action::Hold(code) => format!("game.Hold(\"{code}\", true); "),
        Action::Release(code) => format!("game.Hold(\"{code}\", false); "),
        Action::Tap(x, y) => format!("game.Tap({x}f, {y}f); "),
        Action::Step(count) => format!("game.Step({count}); "),
        Action::Shot(_) => return None,
    })
}

struct Editor {
    cli: PathBuf,
    project: PathBuf,
}

impl Editor {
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
            .with_context(|| {
                format!(
                    "could not run {}; install the Unity CLI, or set UNITY_CLI to its path",
                    self.cli.display()
                )
            })?;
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

    fn eval(&self, code: &str, timeout: Duration) -> Result<Value> {
        self.run(&["script", "eval"], &["--code", code], timeout)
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
