use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand, ValueEnum};
use game_mcp::{
    app,
    effect::{Kind, Recipe},
    engine,
    game::{self, Game, Look, OpenOptions, Walk, Walker},
    guide, mcp,
    model::{Budget, Check},
    script::{self, Action},
    serve::StaticServer,
    sweep,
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
        #[command(flatten)]
        game: GameArgs,
        /// Folder for screenshots.
        #[arg(long, default_value = "shots")]
        out: PathBuf,
        /// Play the script with this many seeds, starting at --seed, and print how they differ.
        #[arg(long, conflicts_with = "players")]
        seeds: Option<u32>,
    },
    /// Run a script, then print the scene as a tree, or the object that --find names.
    Inspect {
        #[command(flatten)]
        game: GameArgs,
        /// An #id, or part of a name or type.
        #[arg(long, default_value = "")]
        find: String,
        #[arg(long, default_value_t = Look::default().depth)]
        depth: u32,
        #[arg(long, default_value_t = Look::default().limit)]
        limit: u32,
    },
    /// Run a script, then play --steps more and print time, draw calls, traffic, growth and findings.
    Measure {
        #[command(flatten)]
        game: GameArgs,
        #[arg(long, default_value_t = 120)]
        steps: u32,
    },
    /// Run a script, then say which objects a walker can reach, by which way, and where it gets stuck.
    ///
    /// Exits 3 when one cannot be reached.
    Path {
        #[command(flatten)]
        game: GameArgs,
        /// The walker, by #id or name.
        #[arg(long)]
        from: String,
        /// Where to: an #id, or part of a name for all that match.
        #[arg(long)]
        to: String,
        #[arg(long, default_value_t = Walker::default().radius)]
        radius: f64,
        /// How tall the walker is (`--height` is the height of the window).
        #[arg(long, default_value_t = Walker::default().height)]
        tall: f64,
        /// The highest edge it steps onto.
        #[arg(long, default_value_t = Walker::default().step)]
        step: f64,
    },
    /// Serve a web game's folder on this computer, so a person can play it in a browser.
    Serve {
        folder: PathBuf,
        #[arg(long, default_value_t = 8000)]
        port: u16,
    },
    /// Work on 3D models (.glb, .gltf), before they are in a game.
    #[command(subcommand)]
    Model(ModelCommand),
    /// Draw an effect as a sheet of frames: one .png for any engine. Prints how to show it.
    Effect {
        kind: Kind,
        /// The .png to write.
        file: PathBuf,
        /// From the hot middle to the edge: '#ffffff,#40c0ff,#2040e0'.
        #[arg(long, value_delimiter = ',')]
        colours: Vec<String>,
        #[arg(long)]
        frames: Option<u32>,
        /// Side of one frame, in pixels.
        #[arg(long)]
        size: Option<u32>,
        #[arg(long)]
        seconds: Option<f32>,
        /// Another number gives another shape.
        #[arg(long)]
        seed: Option<u64>,
    },
    /// Make a web or Unity game an app that starts with a double click, and open it. On a Mac only.
    App {
        folder: PathBuf,
        /// Where the app goes; by default in `Build` in the game's folder.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Only make it.
        #[arg(long)]
        no_open: bool,
    },
    /// Print a short how-to; without a topic, the list of topics.
    Guide {
        #[arg(default_value = "")]
        topic: String,
        /// Put the code file (kit/...) in this folder instead of printing it.
        #[arg(long)]
        copy_to: Option<PathBuf>,
    },
    /// Serve MCP over stdin and stdout.
    Mcp,
}

#[derive(Subcommand)]
enum ModelCommand {
    /// Say what is in a model and what to repair: holes, bones, weights, textures, budget.
    ///
    /// Several files are the parts of one character: body, hair, armour. They share the triangle
    /// budget and must share the skeleton. Exits 3 when something needs repair.
    Check {
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Whose budget to use.
        #[arg(long = "for", value_enum, default_value_t = Target::Web)]
        target: Target,
        /// Most triangles, all files together.
        #[arg(long)]
        triangles: Option<usize>,
        /// Most materials in one file.
        #[arg(long)]
        materials: Option<usize>,
        /// Longest side of a texture, in pixels.
        #[arg(long)]
        texture: Option<u32>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Target {
    Web,
    Unity,
}

#[derive(Args)]
struct GameArgs {
    /// Folder of a web game or a Unity project, or a localhost URL.
    target: String,
    /// Actions, for example: press:Enter hold:ArrowRight step:60 shot:run
    script: Vec<String>,
    /// A file with the code that plays at `bot:<steps>` in the script; see `guide bot`.
    #[arg(long)]
    bot: Option<PathBuf>,
    /// The same seed and script give the same result.
    #[arg(long, default_value_t = OpenOptions::default().seed)]
    seed: u32,
    #[arg(long, default_value_t = OpenOptions::default().width)]
    width: u32,
    #[arg(long, default_value_t = OpenOptions::default().height)]
    height: u32,
    /// How many play together, web only.
    #[arg(long, default_value_t = OpenOptions::default().players)]
    players: usize,
    /// A touch screen, as on a phone, web only.
    #[arg(long)]
    touch: bool,
}

impl GameArgs {
    fn actions(&self) -> Result<Vec<Action>> {
        let bot = self
            .bot
            .as_ref()
            .map(|file| {
                fs::read_to_string(file)
                    .with_context(|| format!("could not read the bot {}", file.display()))
            })
            .transpose()?;
        script::parse_with_bot(&self.script.join(" "), bot.as_deref())
    }

    fn options(&self) -> OpenOptions {
        OpenOptions {
            seed: self.seed,
            width: self.width,
            height: self.height,
            players: self.players,
            touch: self.touch,
            ..OpenOptions::default()
        }
    }

    fn open(&self) -> Result<Box<dyn Game>> {
        engine::open(&self.target, &self.options())
    }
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
    // This program is also what runs inside the apps it makes.
    #[cfg(target_os = "macos")]
    if let Some(game) = app::bundled_game() {
        game_mcp::window::show(&game)?;
        return Ok(ExitCode::SUCCESS);
    }
    match Cli::parse().command {
        Command::Play {
            game,
            seeds: Some(seeds),
            ..
        } => {
            let sweep = sweep::run(
                |options| engine::open(&game.target, options),
                engine::at_once(&game.target),
                &game.actions()?,
                &game.options(),
                seeds,
            )?;
            println!("{}", serde_json::to_string_pretty(&sweep)?);
            return Ok(clean(sweep.clean == sweep.runs));
        }
        Command::Play { game, out, .. } => return play(&game, &out),
        Command::Inspect {
            game,
            find,
            depth,
            limit,
        } => {
            let actions = game.actions()?;
            let game = game.open()?;
            game.play(&actions)?;
            println!("{}", game.inspect(&Look { find, depth, limit })?);
        }
        Command::Measure { game, steps } => {
            let actions = game.actions()?;
            let game = game.open()?;
            game.play(&actions)?;
            let measured = game::measure(game.as_ref(), steps)?;
            println!("{}", serde_json::to_string_pretty(&measured)?);
        }
        Command::Path {
            game,
            from,
            to,
            radius,
            tall,
            step,
        } => {
            let walker = Walker {
                radius,
                height: tall,
                step,
            };
            let walk = Walk::new(&from, &to, walker)?;
            let actions = game.actions()?;
            let game = game.open()?;
            game.play(&actions)?;
            let found = game.path(&walk)?;
            println!("{}", serde_json::to_string_pretty(&found)?);
            return Ok(clean(found.all_reached()));
        }
        Command::Effect {
            kind,
            file,
            colours,
            frames,
            size,
            seconds,
            seed,
        } => {
            let default = Recipe::new(kind);
            let recipe = Recipe {
                colours: Some(colours)
                    .filter(|all| !all.is_empty())
                    .unwrap_or(default.colours),
                frames: frames.unwrap_or(default.frames),
                size: size.unwrap_or(default.size),
                seconds: seconds.unwrap_or(default.seconds),
                seed: seed.unwrap_or(default.seed),
                kind,
            };
            println!("{}", serde_json::to_string_pretty(&recipe.save(&file)?)?);
        }
        Command::Serve { folder, port } => {
            let server = StaticServer::start(&folder, port)?;
            println!("{}  (Ctrl+C stops it)", server.url());
            loop {
                std::thread::park();
            }
        }
        Command::App {
            folder,
            out,
            no_open,
        } => {
            let folder = folder.to_str().context("the path is not UTF-8")?;
            let made = engine::app(folder, out.as_deref())?;
            if !no_open {
                app::launch(&made)?;
            }
            println!("{}", made.display());
        }
        Command::Guide {
            topic,
            copy_to: None,
        } => println!("{}", guide::read(&topic)?),
        Command::Guide {
            topic,
            copy_to: Some(folder),
        } => println!("{}", guide::copy(&topic, &folder)?),
        Command::Model(ModelCommand::Check {
            files,
            target,
            triangles,
            materials,
            texture,
        }) => {
            let default = match target {
                Target::Web => Budget::WEB,
                Target::Unity => Budget::UNITY,
            };
            let budget = Budget {
                triangles: triangles.unwrap_or(default.triangles),
                materials: materials.unwrap_or(default.materials),
                texture: texture.unwrap_or(default.texture),
            };
            let checked = Check::new(files, budget)?.run()?;
            println!("{}", serde_json::to_string_pretty(&checked)?);
            return Ok(clean(checked.is_clean()));
        }
        Command::Mcp => mcp::serve()?,
    }
    Ok(ExitCode::SUCCESS)
}

fn clean(yes: bool) -> ExitCode {
    ExitCode::from(if yes { 0 } else { 3 })
}

fn play(game: &GameArgs, out: &Path) -> Result<ExitCode> {
    let actions = game.actions()?;
    let (report, shots) = game.open()?.play(&actions)?;
    if !shots.is_empty() {
        std::fs::create_dir_all(out)?;
    }
    let mut files = Vec::with_capacity(shots.len());
    // A loop, not a map: each step writes a file and may fail.
    for shot in shots {
        let path = out.join(format!("{}.png", shot.name));
        std::fs::write(&path, shot.png)
            .with_context(|| format!("could not write {}", path.display()))?;
        files.push(path);
    }
    let mut printed = serde_json::to_value(&report)?;
    printed["shots"] = json!(files);
    println!("{}", serde_json::to_string_pretty(&printed)?);
    Ok(clean(report.is_clean()))
}
