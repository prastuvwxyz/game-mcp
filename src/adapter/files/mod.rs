//! The folder of a game: which files are its own, and are they whole and credited?

use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
    thread,
};

use anyhow::{Context, Result, bail, ensure};

pub mod audio;
pub(crate) mod credits;
pub mod figure;
pub(crate) mod gltf;
pub mod hud;
pub mod model;
pub(crate) mod models;
pub mod music;
pub mod picture;
pub mod puppet;
pub mod report;
pub mod snapshots;
pub mod sound;
pub mod suite;
pub mod terrain;
mod things;
pub mod trace;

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

/// Does the same with each, on all processors. The order stays.
fn shared<A: Sync, B: Send>(all: &[A], one: impl Fn(&A) -> Result<B> + Sync) -> Result<Vec<B>> {
    let threads = thread::available_parallelism().map_or(1, |it| it.get());
    let parts = all.chunks(all.len().div_ceil(threads).max(1));
    let one = &one;
    thread::scope(|scope| {
        let working = parts
            .map(|part| scope.spawn(move || part.iter().map(one).collect::<Result<Vec<_>>>()))
            .collect::<Vec<_>>();
        working
            .into_iter()
            .map(|it| it.join().expect("a sound does not panic"))
            .collect::<Result<Vec<_>>>()
    })
    .map(|parts| parts.into_iter().flatten().collect())
}

/// Others may read it, as any file: a web server runs as somebody else.
fn readable<'a, 'b>() -> tempfile::Builder<'a, 'b> {
    let mut new = tempfile::Builder::new();
    #[cfg(unix)]
    new.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o666));
    new
}

/// Writes a file of ours, `inside` the game's folder, and makes the folders to it. A link on the way, or in
/// the place of the file, is not followed: a game from a stranger must not write elsewhere.
pub(crate) fn write_own(game: &Path, inside: &Path, bytes: &[u8]) -> Result<PathBuf> {
    let mut folder = game.to_owned();
    // A loop, not a fold: each folder may be a link, or may fail to be made.
    for part in inside.parent().into_iter().flat_map(Path::components) {
        let Component::Normal(name) = part else {
            bail!("{} leaves the folder", inside.display());
        };
        folder.push(name);
        ensure!(
            !folder.is_symlink(),
            "{} is a link to another folder",
            folder.display()
        );
    }
    let about = || format!("could not write {}", game.join(inside).display());
    fs::create_dir_all(&folder).with_context(about)?;
    let file = folder.join(inside.file_name().with_context(about)?);
    // Renaming replaces a link; writing would follow it.
    let mut new = readable().tempfile_in(&folder).with_context(about)?;
    new.write_all(bytes).with_context(about)?;
    new.persist(&file).with_context(about)?;
    Ok(file)
}

/// By its words alone: no way up, and not from the root.
pub(crate) fn is_inside(name: &str) -> bool {
    Path::new(name)
        .components()
        .all(|it| matches!(it, Component::Normal(_)))
}

/// The file of this name in a folder. A recipe from a stranger must not read elsewhere, by its words or through a link.
pub(crate) fn beside(name: &str, folder: &Path) -> Result<PathBuf> {
    let outside = || format!("{name} is not a file in the folder of the recipe");
    ensure!(is_inside(name), outside());
    let file = folder.join(name).canonicalize().with_context(outside)?;
    ensure!(
        file.starts_with(folder.canonicalize()?) && file.is_file(),
        outside()
    );
    Ok(file)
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

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;

    #[test]
    fn a_link_is_not_followed() {
        let (game, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let write = |inside: &str| write_own(game.path(), Path::new(inside), b"ours");
        write("a/b/new.png").unwrap();
        let theirs = other.path().join("theirs");
        fs::write(&theirs, "theirs").unwrap();
        symlink(&theirs, game.path().join("a/b/link.png")).unwrap();
        symlink(other.path(), game.path().join("a/out")).unwrap();
        let file = write("a/b/link.png").unwrap();
        assert_eq!(fs::read(file).unwrap(), b"ours");
        assert_eq!(fs::read(&theirs).unwrap(), b"theirs");
        assert!(write("a/out/x.png").is_err() && write("../x.png").is_err());
    }
}
