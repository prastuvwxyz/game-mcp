use std::{path::PathBuf, process::ExitCode};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use game_mcp::{
    game::{self, OpenOptions},
    mcp, script,
};
use serde_json::json;

/// Run, drive and inspect a web or Unity game, from a shell or over MCP.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Open a game, run a script, and print scene, state and errors as JSON.
    ///
    /// Exits 0 when the game is clean, 1 when the run failed, 3 when it ran but something is
    /// wrong: errors, broken numbers, or a failed expect.
    Play {
        /// Folder of a web game or a Unity project, or a localhost URL.
        target: String,
        /// Actions, for example: press:Enter hold:ArrowRight step:60 shot:run
        script: Vec<String>,
        /// The same seed and script give the same result.
        #[arg(long, default_value_t = OpenOptions::default().seed)]
        seed: u32,
        #[arg(long, default_value_t = OpenOptions::default().width)]
        width: u32,
        #[arg(long, default_value_t = OpenOptions::default().height)]
        height: u32,
        /// Folder for screenshots.
        #[arg(long, default_value = "shots")]
        out: PathBuf,
    },
    /// Serve MCP over stdin and stdout.
    Mcp,
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<ExitCode> {
    let Command::Play {
        target,
        script,
        seed,
        width,
        height,
        out,
    } = Cli::parse().command
    else {
        mcp::serve()?;
        return Ok(ExitCode::SUCCESS);
    };
    let actions = script::parse(&script.join(" "))?;
    let game = game::open(
        &target,
        &OpenOptions {
            seed,
            width,
            height,
            ..OpenOptions::default()
        },
    )?;
    let (report, shots) = game.play(&actions)?;

    if !shots.is_empty() {
        std::fs::create_dir_all(&out)?;
    }
    let mut files = Vec::with_capacity(shots.len());
    // A loop, not a map: each step writes a file and may fail.
    for shot in shots {
        let path = out.join(format!("{}.png", shot.name));
        std::fs::write(&path, shot.png)
            .with_context(|| format!("could not write {}", path.display()))?;
        files.push(path);
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "scene": report.scene,
            "state": report.state,
            "nonfinite": report.nonfinite,
            "errors": report.errors,
            "failed": report.failed,
            "shots": files,
        }))?
    );
    Ok(ExitCode::from(if report.is_clean() { 0 } else { 3 }))
}
