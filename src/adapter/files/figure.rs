//! Draws a 2D figure from a recipe on disk.

use std::{fs, path::Path};

use anyhow::{Context, Result};

use super::picture;
use crate::domain::figure::{self, Move, Recipe, Sheet, Style, Trail};

/// Writes one .png with all frames, and says how to show it.
pub fn make(
    recipe: &Path,
    file: &Path,
    action: Option<Move>,
    style: Style,
    height: u32,
    frames: Option<u32>,
    trail: Trail,
) -> Result<Sheet> {
    let about = || format!("could not read {}", recipe.display());
    let text = fs::read_to_string(recipe).with_context(about)?;
    let recipe = Recipe::read(&text).with_context(about)?;
    let (drawn, sheet) = figure::draw(&recipe, action, style, height, frames, trail)?;
    picture::save(&drawn, file)?;
    Ok(Sheet {
        file: file.display().to_string(),
        ..sheet
    })
}
