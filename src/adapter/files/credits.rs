//! Does the game say where its pictures, models, sounds and fonts come from, and under which licence?

use std::{
    fs,
    path::{Path, PathBuf},
};

use super::of_kinds;

/// Any of these, in the game's folder.
const LISTS: [&str; 4] = ["ASSETS.md", "CREDITS.md", "ATTRIBUTION.md", "LICENSES.md"];
const KINDS: [&str; 20] = [
    "glb", "gltf", "fbx", "obj", "png", "jpg", "jpeg", "webp", "avif", "ktx2", "hdr", "exr", "mp3",
    "ogg", "wav", "m4a", "ttf", "otf", "woff", "woff2",
];

/// What is wrong, or nothing. A file counts as listed when its name or its folder stands in the list.
pub(crate) fn missing(game: &Path) -> Option<String> {
    let files = of_kinds(game, &KINDS);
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
