//! Writes a terrain into a folder: its tiles, and the numbers a game stands on.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::json;

use super::picture;
use crate::domain::make::{Land, Terrain};

#[derive(Debug, Serialize)]
pub struct Written {
    pub folder: PathBuf,
    pub picture: PathBuf,
    pub tiles: usize,
    /// The heaviest tile, for a limit.
    pub triangles_in_a_tile: usize,
    pub bytes_in_a_tile: usize,
    /// All files together.
    pub bytes: usize,
    pub findings: Vec<Finding>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Finding {
    pub problem: String,
    pub fix: &'static str,
}

pub fn make(recipe: &Path, folder: &Path) -> Result<Written> {
    let text = fs::read_to_string(recipe)
        .with_context(|| format!("could not read {}", recipe.display()))?;
    let land = Land::read(&text)?;
    let terrain = Terrain::new(&land)?;
    clear(folder)?;
    let write = |name: &str, bytes: &[u8]| {
        let file = folder.join(name);
        fs::write(&file, bytes).with_context(|| format!("could not write {}", file.display()))
    };

    let numbers = terrain.bytes();
    write("terrain.bin", &numbers)?;
    let (mut heaviest, mut most, mut all) = (0, 0, numbers.len());
    let mut tiles = serde_json::Map::new();
    // A loop: each step writes.
    for [x, z] in terrain.names() {
        let (near, far) = (terrain.near([x, z]), terrain.far([x, z]));
        let bytes = [near.glb()?, far.glb()?];
        write(&format!("{x}_{z}.glb"), &bytes[0])?;
        write(&format!("{x}_{z}.far.glb"), &bytes[1])?;
        let sizes = bytes.map(|bytes| bytes.len());
        tiles.insert(
            format!("{x}_{z}"),
            json!({ "bytes": sizes[0], "far": sizes[1] }),
        );
        heaviest = heaviest.max(near.about().triangles);
        most = most.max(sizes[0]);
        all += sizes[0] + sizes[1];
    }
    let count = tiles.len();
    let mut data = serde_json::to_value(terrain.data(&land))?;
    data["tiles"] = tiles.into();
    write("terrain.json", &serde_json::to_vec(&data)?)?;
    let preview = folder.join("preview.png");
    picture::save(&terrain.picture(), &preview)?;

    let flooded = terrain.flooded(&land).into_iter().map(|name| Finding {
        problem: format!("{name} is under water"),
        fix: "give it a `height` above `water`, or move it",
    });
    let cut_off = terrain.cut_off(&land).into_iter().map(|name| Finding {
        problem: format!("nobody can walk from {} to {name}", land.flats[0].name),
        fix: "lead a path there, or make `open` larger",
    });
    let findings = flooded.chain(cut_off).collect();
    Ok(Written {
        folder: folder.to_owned(),
        picture: preview,
        tiles: count,
        triangles_in_a_tile: heaviest,
        bytes_in_a_tile: most,
        bytes: all,
        findings,
    })
}

/// A new or empty folder, or one with a terrain in it, whose tiles go: a smaller one would leave old tiles behind.
fn clear(folder: &Path) -> Result<()> {
    fs::create_dir_all(folder)
        .with_context(|| format!("could not make the folder {}", folder.display()))?;
    let files: Vec<_> = fs::read_dir(folder)?
        .map(|entry| Ok(entry?.path()))
        .collect::<Result<_>>()?;
    ensure!(
        files.is_empty() || folder.join("terrain.json").is_file(),
        "{} holds other things: name a new folder for the terrain",
        folder.display()
    );
    for file in files.iter().filter(|file| is_tile(file)) {
        fs::remove_file(file).with_context(|| format!("could not replace {}", file.display()))?;
    }
    Ok(())
}

/// `-1_0.glb` or `-1_0.far.glb`.
fn is_tile(file: &Path) -> bool {
    file.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(".glb"))
        .map(|name| name.strip_suffix(".far").unwrap_or(name))
        .and_then(|name| name.split_once('_'))
        .is_some_and(|(x, z)| x.parse::<i32>().is_ok() && z.parse::<i32>().is_ok())
}
