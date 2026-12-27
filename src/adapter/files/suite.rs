//! Reads `game-mcp.toml` and what it names: bots, tapes, models.

use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use anyhow::{Context, Result, ensure};

use super::{
    TAPES,
    model::{Budget, Check as ModelCheck},
    of_kinds, own_folder, write_own,
};
use crate::{
    domain::{
        report::Outcome,
        script::parse_with_bot,
        suite::{Check, Models, Play, Suite, first},
    },
    port::{Case, OpenOptions},
};

const FILE: &str = "game-mcp.toml";

/// What there is to check.
pub struct Checks {
    pub cases: Vec<Case>,
    /// Checks that cannot run beside each other: they talk to the same server.
    pub one_by_one: bool,
    /// The folder of the game, or its address.
    pub target: String,
    pub percent: f64,
    folder: PathBuf,
    models: Option<Models>,
}

/// Writes a first file for a team that has none.
pub fn start(folder: &Path) -> Result<PathBuf> {
    let file = folder.join(FILE);
    ensure!(!file.exists(), "{} is there already", file.display());
    write_own(folder, Path::new(FILE), first().as_bytes())
}

/// Reads the file in this folder. `only`: just the checks with these words in their name.
pub fn open(folder: &Path, only: &str) -> Result<Checks> {
    let file = folder.join(FILE);
    let text = fs::read_to_string(&file).with_context(|| {
        format!(
            "no {FILE} in {}; --start writes a first one (guide: team)",
            folder.display()
        )
    })?;
    let suite = Suite::parse(&text).with_context(|| format!("in {}", file.display()))?;
    let game = folder.join(suite.game.folder.as_deref().unwrap_or("."));
    let target = match &suite.game.url {
        Some(url) => url.clone(),
        None => path_text(&game)?,
    };
    let mut cases = suite
        .checks
        .iter()
        .map(|check| {
            let play = check.play.or(&suite.game.play);
            Ok(Case {
                name: check.name.clone(),
                target: target.clone(),
                actions: script(folder, &check.script, &play)
                    .with_context(|| format!("in the check `{}`", check.name))?,
                options: OpenOptions {
                    server: suite.game.server.clone(),
                    players: check.players.unwrap_or(1),
                    ..options(&play)
                },
                seeds: check.seeds,
                win: check.win.clone(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let safari: Vec<&Check> = suite.checks.iter().filter(|it| it.safari).collect();
    let has_safari = !safari.is_empty() && cfg!(target_os = "macos");
    for check in safari.into_iter().filter(|_| has_safari) {
        let play = check.play.or(&suite.game.play);
        cases.push(Case {
            name: format!("{} in Safari", check.name),
            target: target.clone(),
            actions: script(folder, &check.script, &play)?,
            options: OpenOptions {
                safari: true,
                ..options(&play)
            },
            seeds: check.seeds,
            win: check.win.clone(),
        });
    }
    // A tape knows its own size and seed.
    let actions = script(folder, &suite.tapes.script, &Play::default()).context("in [tapes]")?;
    for tape in tapes(&game)? {
        let name = tape.file_stem().unwrap_or_default().to_string_lossy();
        cases.push(Case {
            name: format!("Tape {name}"),
            target: path_text(&tape)?,
            actions: actions.clone(),
            options: OpenOptions::default(),
            seeds: None,
            win: None,
        });
    }
    let all = cases.len();
    let wanted = only.to_lowercase();
    cases.retain(|case| case.name.to_lowercase().contains(&wanted));
    ensure!(
        !cases.is_empty() || suite.models.is_some() && only.is_empty(),
        "nothing to check: {all} checks, none of them has `{only}` in its name"
    );
    Ok(Checks {
        cases,
        one_by_one: suite.game.url.is_some() || has_safari,
        target,
        percent: suite.snapshots.percent,
        folder: game,
        models: suite.models.filter(|_| only.is_empty()),
    })
}

impl Checks {
    /// Is every model of the game whole and within the budget?
    pub fn models(&self) -> Option<Outcome> {
        let models = self.models.as_ref()?;
        let started = Instant::now();
        let default = Budget::WEB;
        let budget = Budget {
            triangles: models.triangles.unwrap_or(default.triangles),
            materials: models.materials.unwrap_or(default.materials),
            texture: models.texture.unwrap_or(default.texture),
        };
        let files = of_kinds(&self.folder, &["glb", "gltf"]);
        let problems = files
            .iter()
            .flat_map(|file| {
                let found = ModelCheck::new(vec![self.folder.join(file)], budget)
                    .and_then(|check| check.run());
                let name = file.display();
                match found {
                    Ok(found) => found
                        .findings
                        .iter()
                        .map(|it| format!("{name}: {}; {}", it.problem, it.fix))
                        .collect(),
                    Err(error) => vec![format!("{name}: {error:#}")],
                }
            })
            .collect();
        Some(Outcome {
            name: "Models".to_owned(),
            took: started.elapsed(),
            problems,
            notes: vec![format!("{} models", files.len())],
            ..Outcome::default()
        })
    }
}

fn script(folder: &Path, script: &str, play: &Play) -> Result<Vec<crate::domain::script::Action>> {
    // The game's common bot is not for a check whose script has none.
    let wanted = script
        .split_whitespace()
        .any(|word| word.starts_with("bot:"));
    let bot = play
        .bot
        .as_ref()
        .filter(|_| wanted)
        .map(|file| {
            fs::read_to_string(folder.join(file))
                .with_context(|| format!("could not read the bot {file}"))
        })
        .transpose()?;
    parse_with_bot(script, bot.as_deref())
}

fn options(play: &Play) -> OpenOptions {
    let default = OpenOptions::default();
    OpenOptions {
        seed: play.seed.unwrap_or(default.seed),
        width: play.width.unwrap_or(default.width),
        height: play.height.unwrap_or(default.height),
        touch: play.touch.unwrap_or(default.touch),
        ..default
    }
}

fn tapes(game: &Path) -> Result<Vec<PathBuf>> {
    let Ok(entries) = fs::read_dir(own_folder(game, TAPES)?) else {
        return Ok(Vec::new());
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
        .collect();
    files.sort_unstable();
    Ok(files)
}

fn path_text(path: &Path) -> Result<String> {
    Ok(path.to_str().context("the path is not UTF-8")?.to_owned())
}
