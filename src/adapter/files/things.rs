//! Pictures of the things in a bag, and of who wears them.

use std::{fs, path::Path};

use anyhow::{Context, Result};

use super::picture;
use crate::domain::figure::{self, Recipe, Style, Trail};

/// Drawn by examples/models/pictures.sh from the recipes there: each takes seconds, too long for every start.
macro_rules! things {
    ($($name:literal),* $(,)?) => {
        [$((
            $name,
            include_bytes!(concat!("thing/", $name, ".png")),
            include_bytes!(concat!("thing/pixel/", $name, ".png")),
        )),*]
    };
}
const THINGS: [(&str, &[u8], &[u8]); 22] = things!(
    "sword", "axe", "dagger", "staff", "bow", "shield", "helmet", "mail", "glove", "boot", "ring",
    "amulet", "potion", // Of the small game itself.
    "slime", "spider", "golem", "bat", "conifer", "bush", "rock", "lantern", "barrel",
);
const HERO: &str = include_str!("../../../examples/figure/knight-front.json");

/// The knight is of one hand with the icons.
fn style(icon: &str) -> Style {
    match icon {
        "pixel" => Style::Pixel,
        "sticker" => Style::Comic,
        "flat" | "mono" => Style::Flat,
        _ => Style::SemiRealistic,
    }
}

/// Writes `thing-*.png` into `art`, and gives the lines of CSS that show them.
pub fn write(icon: &str, art: &Path) -> Result<String> {
    let mut lines = String::new();
    // A loop: each may fail.
    for (name, fine, pixels) in THINGS {
        let bytes = if icon == "pixel" { pixels } else { fine };
        fs::write(art.join(format!("thing-{name}.png")), bytes)?;
        lines += &format!("--thing-{name}:url(art/thing-{name}.png);");
    }
    Ok(format!(
        ":root{{{lines}--icon-bat:url(art/thing-bat.png);--hero:url(hero.png)}}\n"
    ))
}

/// Your own picture of the hero, read before anything is written.
pub fn own(file: &Path) -> Result<Vec<u8>> {
    let bytes = fs::read(file).with_context(|| format!("could not read {}", file.display()))?;
    picture::size(&bytes).with_context(|| format!("{} is not a .png", file.display()))?;
    Ok(bytes)
}

/// Your own picture of the hero, or a knight until there is one. A picture that is there stays.
pub fn hero(own: Option<Vec<u8>>, icon: &str, folder: &Path) -> Result<()> {
    let file = folder.join("hero.png");
    if let Some(own) = own {
        return Ok(fs::write(file, own)?);
    }
    if file.exists() {
        return Ok(());
    }
    let (drawn, _) = figure::draw(
        &Recipe::read(HERO)?,
        None,
        style(icon),
        480,
        None,
        Trail::None,
    )?;
    picture::save(&drawn, &file)
}
