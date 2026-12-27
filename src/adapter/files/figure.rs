//! Draws a 2D figure from a recipe on disk.

use std::{fs, path::Path};

use anyhow::{Context, Result};

use super::picture;
use crate::domain::figure::{self, Move, Recipe, Sheet, Style, Trail};

/// What to draw of a recipe.
pub struct Wish<'a> {
    pub action: Option<Move>,
    pub style: Style,
    pub height: u32,
    pub frames: Option<u32>,
    pub trail: Trail,
    /// A colour behind it, only to look at it.
    pub ground: Option<&'a str>,
}

/// Writes one .png with all frames, and says how to show it.
pub fn make(recipe: &Path, file: &Path, wish: &Wish) -> Result<Sheet> {
    let about = || format!("could not read {}", recipe.display());
    let text = fs::read_to_string(recipe).with_context(about)?;
    let recipe = Recipe::read(&text).with_context(about)?;
    let (drawn, sheet) = figure::draw(
        &recipe,
        wish.action,
        wish.style,
        wish.height,
        wish.frames,
        wish.trail,
    )?;
    let drawn = match wish.ground {
        Some(ground) => drawn.on(ground)?,
        None => drawn,
    };
    picture::save(&drawn, file)?;
    Ok(Sheet {
        file: file.display().to_string(),
        ..sheet
    })
}
