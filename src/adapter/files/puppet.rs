//! Moves a traced picture, from a recipe on disk.

use std::{fs, path::Path};

use anyhow::{Context, Result};

use super::{beside, picture};
use crate::domain::trace::puppet::{self, Recipe, Sheet};

/// Writes one .png with all frames, or with each part alone, and says how to show it.
pub fn make(
    recipe: &Path,
    file: &Path,
    height: u32,
    frames: Option<u32>,
    ground: Option<&str>,
) -> Result<Sheet> {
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
