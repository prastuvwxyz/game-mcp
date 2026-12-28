//! Moves a traced picture, from a recipe on disk.

use std::{fs, path::Path};

use anyhow::{Context, Result, ensure};
use serde::Serialize;

use super::{beside, picture};
use crate::domain::{
    effect::Drawn,
    trace::puppet::{self, Live, Recipe, Sheet},
};

/// Writes one .png with all parts, and beside it a .json that says how `kit/web/puppet.js` moves them.
pub fn live(recipe: &Path, file: &Path, height: u32) -> Result<Told> {
    let data = file.with_extension("json");
    ensure!(data != recipe, "{} is the recipe itself", data.display());
    let (picture, read) = load(recipe)?;
    let (drawn, live) = puppet::live(&picture, &read, height)?;
    let name = file.file_name().context("the .png to write has no name")?;
    let live = Live {
        picture: name.to_string_lossy().into_owned(),
        ..live
    };
    picture::save(&drawn, file)?;
    fs::write(&data, serde_json::to_string(&live)?)
        .with_context(|| format!("could not write {}", data.display()))?;
    Ok(Told {
        file: file.display().to_string(),
        data: data.display().to_string(),
        width: live.width,
        height: live.height,
        foot: live.foot,
        seconds: live.seconds,
        parts: live.parts.into_iter().map(|part| part.name).collect(),
    })
}

/// What was written, for the one who asked.
#[derive(Debug, Serialize)]
pub struct Told {
    pub file: String,
    pub data: String,
    pub width: u32,
    pub height: u32,
    /// The place that stands on the ground.
    pub foot: [u32; 2],
    pub seconds: f32,
    pub parts: Vec<String>,
}

fn load(recipe: &Path) -> Result<(Drawn, Recipe)> {
    let about = || format!("could not read {}", recipe.display());
    let text = fs::read_to_string(recipe).with_context(about)?;
    let read = Recipe::read(&text).with_context(about)?;
    let folder = recipe
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let from = beside(&read.picture.file, folder)?;
    let about = || format!("could not read {}", from.display());
    let png = fs::read(&from).with_context(about)?;
    let picture = picture::read(&png).with_context(about)?;
    Ok((picture, read))
}

/// Writes one .png with all frames, or with each part alone, and says how to show it.
pub fn make(
    recipe: &Path,
    file: &Path,
    height: u32,
    frames: Option<u32>,
    ground: Option<&str>,
) -> Result<Sheet> {
    let (picture, read) = load(recipe)?;
    let (drawn, sheet) = puppet::puppet(&picture, &read, height, frames)?;
    let drawn = match ground {
        Some(ground) => drawn.on(ground)?,
        None => drawn,
    };
    picture::save(&drawn, file)?;
    Ok(Sheet {
        file: file.display().to_string(),
        ..sheet
    })
}
