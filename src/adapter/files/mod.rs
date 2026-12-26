//! The folder of a game: which files are its own, and are they whole and credited?

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Result, ensure};

pub(crate) mod credits;
mod gltf;
pub mod model;
pub(crate) mod models;
pub mod picture;
pub mod report;
pub mod snapshots;
pub mod suite;
pub mod terrain;

/// The apps we make.
pub(crate) const BUILD: &str = "Build";
/// What people played.
pub(crate) const TAPES: &str = "tapes";
/// Pictures a team has agreed on.
pub(crate) const SNAPSHOTS: &str = "snapshots";
/// What `game-mcp test` found.
pub(crate) const REPORT: &str = "report";
/// Not the game's own, or made from it.
const PASSED_OVER: [&str; 12] = [
    "android",
    "ios",
    "node_modules",
    "vendor",
    "dist",
    "build",
    BUILD,
    "target",
    "shots",
    TAPES,
    SNAPSHOTS,
    REPORT,
];
const MOST_FILES: usize = 2000;

/// A folder of ours inside the game's. Refuses a link to somewhere else.
pub(crate) fn own_folder(game: &Path, name: &str) -> Result<PathBuf> {
    let folder = game.join(name);
    ensure!(
        !folder.is_symlink(),
        "{} is a link to another folder",
        folder.display()
    );
    Ok(folder)
}

/// The game's own files of these kinds, by their path in the game's folder.
pub(crate) fn of_kinds(game: &Path, kinds: &[&str]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect(game, game, kinds, &mut files);
    files
}

fn collect(game: &Path, folder: &Path, kinds: &[&str], files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    // Sorted, so the same folder gives the same words.
    let entries: BTreeSet<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    for path in entries {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if files.len() >= MOST_FILES || name.starts_with('.') || path.is_symlink() {
            continue;
        }
        if path.is_dir() {
            if !PASSED_OVER.contains(&name) {
                collect(game, &path, kinds, files);
            }
            continue;
        }
        let kind = path.extension().and_then(|kind| kind.to_str());
        if kind.is_some_and(|kind| kinds.contains(&kind.to_ascii_lowercase().as_str()))
            && let Ok(inside) = path.strip_prefix(game)
        {
            files.push(inside.to_owned());
        }
    }
}
