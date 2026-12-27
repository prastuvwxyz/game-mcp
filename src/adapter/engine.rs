//! Which engine plays a target. The only place that knows them all.

use std::{
    path::{Path, PathBuf},
    thread,
};

use anyhow::{Result, ensure};

use super::{
    app,
    unity::{self, UnityGame},
    web::{Party, WebGame, safari::SafariGame},
};
use crate::port::{Game, OpenOptions};

/// Each web game is a browser drawing in software, busy with about two cores: more at once are not faster.
const MOST_BROWSERS: usize = 4;

/// Opens a Unity project, a web game's folder, a localhost URL, or a tape.
pub fn open(target: &str, options: &OpenOptions) -> Result<Box<dyn Game>> {
    ensure!(
        options.players == 1 || !is_unity(target),
        "several players work on the web only; in Unity use its Multiplayer Play Mode package"
    );
    ensure!(
        !options.own_loop
            || (options.players == 1
                && !options.safari
                && !target.ends_with(".json")
                && !is_unity(target)),
        "the game's own loop is played by one player of a web game, in Chrome"
    );
    if options.safari {
        ensure!(
            options.players == 1
                && !options.touch
                && !options.gpu
                && options.server.is_none()
                && !target.ends_with(".json")
                && !is_unity(target),
            "in Safari one player plays a web game's folder, without touch, gpu, server or tape"
        );
        return Ok(Box::new(SafariGame::open(target, options)?));
    }
    if target.ends_with(".json") {
        ensure!(options.players == 1, "a tape is of one player");
        ensure!(
            options.server.is_none(),
            "a tape is of a game without a server"
        );
        let file = Path::new(target);
        return Ok(if unity::project_of(file).is_some() {
            Box::new(UnityGame::open_tape(file, options)?)
        } else {
            Box::new(WebGame::open_tape(file, options)?)
        });
    }
    Ok(if options.players != 1 {
        Box::new(Party::open(target, options, options.players)?)
    } else if is_unity(target) {
        Box::new(UnityGame::open(Path::new(target), options)?)
    } else {
        Box::new(WebGame::open(target, options)?)
    })
}

/// How many games of this target can run side by side: a Unity Editor plays one, and so does Safari.
pub fn at_once(target: &str, options: &OpenOptions) -> usize {
    if is_unity(target) || options.safari {
        1
    } else {
        let cores = thread::available_parallelism().map_or(2, usize::from);
        (cores / 2).clamp(1, MOST_BROWSERS)
    }
}

/// Makes the game an app that a person starts with a double click, and returns its path.
/// Without `out` it goes to `Build` in the game's folder.
pub fn app(target: &str, out: Option<&Path>) -> Result<PathBuf> {
    ensure!(cfg!(target_os = "macos"), "apps are made on a Mac only");
    let game = Path::new(target);
    ensure!(game.is_dir(), "{target} is not a folder with a game");
    let out = match out {
        Some(out) => out.to_owned(),
        None => app::default_folder(game)?,
    };
    if is_unity(target) {
        unity::build_app(game, &out)
    } else {
        app::pack(game, &out)
    }
}

fn is_unity(target: &str) -> bool {
    Path::new(target)
        .join("ProjectSettings/ProjectVersion.txt")
        .is_file()
}
