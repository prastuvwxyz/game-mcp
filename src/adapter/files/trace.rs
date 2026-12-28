//! Traces a picture on disk.

use std::{fs, path::Path};

use anyhow::{Context, Result, ensure};

use super::picture;
use crate::domain::trace::{self, Sheet, Wish};

/// Writes the shapes of a .png as an .svg, or as a .png `height` pixels high.
pub fn make(from: &Path, file: &Path, wish: &Wish, height: Option<u32>) -> Result<Sheet> {
    let about = || format!("could not read {}", from.display());
    let png = fs::read(from).with_context(about)?;
    let picture = picture::read(&png).with_context(about)?;
    let traced = trace::trace(&picture, wish)?;
    let height = height.unwrap_or(traced.height as u32);
    let ending = file.extension().map(|kind| kind.to_ascii_lowercase());
    let width = if ending.is_some_and(|kind| kind == "svg") {
        fs::write(file, traced.svg())
            .with_context(|| format!("could not write {}", file.display()))?;
        (height as f32 * traced.width / traced.height).round() as u32
    } else {
        let drawn = traced.draw(height)?;
        picture::save(&drawn, file)?;
        drawn.width
    };
    ensure!(width > 0, "the picture has no width");
    Ok(Sheet {
        file: file.display().to_string(),
        width,
        height,
        shapes: traced.count(),
    })
}
