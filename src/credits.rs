//! Does the game say where its pictures, models, sounds and fonts come from, and under which licence?

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

/// Any of these, in the game's folder.
const LISTS: [&str; 4] = ["ASSETS.md", "CREDITS.md", "ATTRIBUTION.md", "LICENSES.md"];
const KINDS: [&str; 20] = [
    "glb", "gltf", "fbx", "obj", "png", "jpg", "jpeg", "webp", "avif", "ktx2", "hdr", "exr", "mp3",
    "ogg", "wav", "m4a", "ttf", "otf", "woff", "woff2",
];
/// Not the game's own, or made from it.
const PASSED_OVER: [&str; 10] = [
    "android",
    "ios",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "Build",
    "target",
    "shots",
    "tapes",
];
const MOST_FILES: usize = 2000;

/// What is wrong, or nothing. A file counts as listed when its name or its folder stands in the list.
pub(crate) fn missing(game: &Path) -> Option<String> {
    let files = files(game, &KINDS);
    if files.is_empty() {
        return None;
    }
    let list = LISTS
        .iter()
        .find_map(|name| fs::read_to_string(game.join(name)).ok());
    let Some(list) = list else {
        return Some(format!(
            "licence: files that may be of others ({}), and no ASSETS.md that says for each where it comes from, its licence and the date (such as {})",
            files.len(),
            files[0].display()
        ));
    };
    let unlisted: Vec<&PathBuf> = files
        .iter()
        .filter(|file| !is_listed(file, &list))
        .collect();
    let first = unlisted.first()?;
    Some(format!(
        "licence: {} of {} files have no line in the list of assets (such as {}): say where each comes from, its licence and the date",
        unlisted.len(),
        files.len(),
        first.display()
    ))
}

/// The game's own files of these kinds, by their path in the game's folder.
pub(crate) fn files(game: &Path, kinds: &[&str]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect(game, game, kinds, &mut files);
    files
}

fn is_listed(file: &Path, list: &str) -> bool {
    let name = file.file_name().and_then(|name| name.to_str());
    let folders = file
        .ancestors()
        .skip(1)
        .filter_map(Path::to_str)
        .filter(|folder| !folder.is_empty());
    name.is_some_and(|name| list.contains(name))
        || folders
            .map(|folder| format!("{folder}/"))
            .any(|folder| list.contains(&folder))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_needs_a_line() {
        let game = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| {
            let file = game.path().join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        };
        write("main.js", "");
        write("vendor/logo.png", "");
        assert_eq!(missing(game.path()), None);
        write("models/fox.GLB", "");
        write("sounds/kenney/jump.ogg", "");
        assert!(missing(game.path()).unwrap().contains("no ASSETS.md"));
        write(
            "ASSETS.md",
            "| sounds/kenney/ | kenney.nl | CC0 | 2026-12-26 |",
        );
        let told = missing(game.path()).unwrap();
        assert!(
            told.contains("1 of 2") && told.contains("fox.GLB"),
            "{told}"
        );
        write("ASSETS.md", "| fox.GLB | own | - |\n| sounds/ | CC0 |");
        assert_eq!(missing(game.path()), None);
    }
}
