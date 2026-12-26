//! The Unity Editor and its command line.

use std::{
    cell::Cell,
    env,
    ffi::OsString,
    fs,
    path::PathBuf,
    process::Command,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

use super::*;
/// Compile errors that are told in full.
const MOST_ERRORS: usize = 10;

pub(super) struct Editor {
    pub(super) cli: PathBuf,
    pub(super) project: PathBuf,
    /// Opened by us, without a window, so it is ours to close.
    pub(super) started: Cell<bool>,
}

impl Editor {
    /// Unity keeps this file locked in every project that is open, also one that is still starting.
    pub(super) fn is_open(&self) -> bool {
        let answer = self.cli(&["status"], &[]);
        answer.is_ok_and(|text| {
            serde_json::from_str::<Value>(&text).is_ok_and(|v| v["data"]["count"] != 0)
        })
    }

    pub(super) fn packages(&self) -> Result<String> {
        fs::read_to_string(self.project.join("Packages/manifest.json"))
            .context("the project has no Packages/manifest.json")
    }

    pub(super) fn start(&self) -> Result<()> {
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
            &[
                "--batchmode",
                "--until-ready",
                "--timeout",
                START_TIMEOUT,
                // Else Unity ends at once when the project does not compile, and nobody says why.
                "--args=-ignorecompilererrors",
            ],
        )
        .context(
            "Unity did not start; is the project open in another Editor, or a licence missing?",
        )?;
        self.started.set(true);
        Ok(())
    }

    pub(super) fn quit(&self) {
        let _ = self.cli(&["close"], &[]);
    }

    /// Runs the command line itself, not a command inside the Editor.
    pub(super) fn cli(&self, name: &[&str], flags: &[&str]) -> Result<String> {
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

    pub(super) fn missing(&self) -> String {
        format!(
            "could not run {}; install the Unity CLI, or set UNITY_CLI to its path",
            self.cli.display()
        )
    }

    /// Runs one Editor command and returns its result.
    pub(super) fn run(&self, name: &[&str], flags: &[&str], timeout: Duration) -> Result<Value> {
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
    pub(super) fn recompile(&self, timeout: Duration) -> Result<()> {
        let mut state = match self.run(&["script", "recompile"], &[], RELOAD_TIMEOUT) {
            Ok(state) => state,
            // A project that was broken already is an unknown error to Unity. Its console knows more.
            Err(error) => {
                let known = self.run(&["console", "get"], &["--level", "error"], timeout);
                let known = compile_errors_in(&known.unwrap_or_default());
                ensure!(
                    known.as_array().is_none_or(Vec::is_empty),
                    "the project does not compile:\n{}",
                    compile_errors(&known)
                );
                return Err(error).context("the project does not compile");
            }
        };
        let id = state["operation"]["id"].as_str().map(str::to_owned);
        let started = Instant::now();
        loop {
            ensure!(
                state["failed"] != true && state["status"] != "failed",
                "the project does not compile:\n{}",
                compile_errors(&state["errors"])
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

    pub(super) fn eval(&self, code: &str, timeout: Duration) -> Result<Value> {
        // Unity has a limit of its own, 30 s unless told otherwise.
        let limit = timeout.as_secs().max(1).to_string();
        self.run(
            &["script", "eval"],
            &["--timeout", &limit, "--code", code],
            timeout,
        )
    }
}

/// The compile errors that the console holds, when the project is broken now.
fn compile_errors_in(console: &Value) -> Value {
    let entries = console["entries"].as_array().into_iter().flatten();
    let messages = entries.filter_map(|it| it["message"].as_str());
    messages
        .filter(|it| console["groundTruth"]["compilationFailed"] == true && it.contains("error CS"))
        .collect()
}

/// One line for each, as `file(line,column): error`. The first ones: later ones often come from them.
fn compile_errors(errors: &Value) -> String {
    let Some(all) = errors.as_array() else {
        return clip(&errors.to_string());
    };
    let shown = all.iter().take(MOST_ERRORS);
    let mut lines: Vec<String> = shown
        .map(|it| clip(it.as_str().unwrap_or(&it.to_string())))
        .collect();
    if all.len() > MOST_ERRORS {
        lines.push(format!("and {} more", all.len() - MOST_ERRORS));
    }
    lines.join("\n")
}

pub(super) fn find_cli() -> PathBuf {
    if let Some(path) = env::var_os("UNITY_CLI") {
        return path.into();
    }
    // Unity's installer puts it here and changes PATH only for new shells.
    env::home_dir()
        .map(|home| home.join(".unity/bin/unity"))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| OsString::from("unity").into())
}
