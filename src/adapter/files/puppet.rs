//! Moves pictures of a figure, from a recipe on disk.

use std::{collections::BTreeMap, fs, path::Path};

use anyhow::{Context, Result, ensure};
use serde::Serialize;

use super::{beside, picture};
use crate::domain::{
    effect::Drawn,
    figure::Move,
    trace::{
        cutout::{self, Figure},
        puppet,
        show::{Live, Sheet},
    },
};

/// What to show in one .png.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    /// All frames of a move.
    Move(Move, Option<u32>),
    /// The figure as it is put together, without a move.
    Still,
    /// Each part alone.
    Parts,
}

/// One picture of the whole figure, or a picture for each of its pieces.
enum Read {
    Whole(Box<(Drawn, puppet::Recipe)>),
    Pieces(Box<Figure>),
}

/// Writes one .png with all parts, and beside it a .json that says how `kit/web/puppet.js` moves them.
pub fn live(recipe: &Path, file: &Path, height: u32) -> Result<Told> {
    let data = file.with_extension("json");
    ensure!(data != recipe, "{} is the recipe itself", data.display());
    let (drawn, live) = match read(recipe)? {
        Read::Whole(own) => puppet::live(&own.0, &own.1, height)?,
        Read::Pieces(figure) => figure.live(height)?,
    };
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
        moves: live.moves.into_iter().map(|own| own.name).collect(),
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
    pub foot: [f32; 2],
    pub moves: Vec<String>,
    pub parts: Vec<String>,
}

fn read(recipe: &Path) -> Result<Read> {
    let about = || format!("could not read {}", recipe.display());
    let text = fs::read_to_string(recipe).with_context(about)?;
    let folder = recipe
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let load = |name: &str| {
        let from = beside(name, folder)?;
        let about = || format!("could not read {}", from.display());
        let png = fs::read(&from).with_context(about)?;
        picture::read(&png).with_context(about)
    };
    let written: serde_json::Value = serde_json::from_str(&text).with_context(about)?;
    if written.get("pieces").is_none() {
        let own = puppet::Recipe::read(&text).with_context(about)?;
        return Ok(Read::Whole(Box::new((load(&own.picture.file)?, own))));
    }
    let own = cutout::Recipe::read(&text).with_context(about)?;
    let pictures = own
        .files()
        .map(str::to_owned)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|name| load(&name).map(|picture| (name, picture)))
        .collect::<Result<BTreeMap<_, _>>>()?;
    let figure = cutout::cutout(&own, &pictures).with_context(about)?;
    Ok(Read::Pieces(Box::new(figure)))
}

/// Writes one .png with all frames, or with each part alone, and says how to show it.
pub fn make(
    recipe: &Path,
    file: &Path,
    height: u32,
    wanted: Wanted,
    ground: Option<&str>,
) -> Result<Sheet> {
    let (drawn, sheet) = match (read(recipe)?, wanted) {
        (Read::Whole(own), Wanted::Parts) => puppet::puppet(&own.0, &own.1, height, None)?,
        (Read::Whole(own), Wanted::Move(Move::Idle, frames)) => {
            puppet::puppet(&own.0, &own.1, height, Some(frames.unwrap_or(24)))?
        }
        (Read::Whole(_), _) => anyhow::bail!(
            "one picture of a whole figure only stands and breathes: other moves need a picture for each part"
        ),
        (Read::Pieces(figure), Wanted::Move(action, frames)) => {
            figure.sheet(action, frames, height)?
        }
        (Read::Pieces(figure), still) => figure.still(still == Wanted::Parts, height)?,
    };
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
