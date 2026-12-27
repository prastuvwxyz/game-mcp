//! Keeps a thing that a web game makes with code as a model file.

use std::{fs, path::Path, time::Duration};

use anyhow::{Context, Result, ensure};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::WebGame;
use crate::{
    adapter::files::gltf::Gltf,
    domain::{
        report::{clip, clip_all},
        script::Action,
    },
    port::{Game, OpenOptions},
};

/// Takes triangles away. From meshoptimizer; loaded into the page only for this.
const SIMPLIFIER: &str = include_str!("page/vendor/meshopt_simplifier.module.js");
/// A larger model is no use in a browser. In Base64.
const MOST_TEXT: usize = 200 * 1024 * 1024;
/// A house in a million triangles takes a while.
const PATIENCE: Duration = Duration::from_secs(120);

/// What to keep, and how light.
#[derive(Debug, Clone)]
pub struct Keep {
    /// A name in `window.game.things`, an #id or a name in the scene.
    pub thing: String,
    /// It never moves: one mesh for each material.
    pub still: bool,
    /// So much of the triangles is enough, from 0 to 1.
    pub share: f64,
    /// But the surface moves by no more than this, in the units of the game.
    pub error: f64,
}

/// What the page made.
#[derive(Deserialize)]
struct Made {
    data: String,
    before: u64,
    after: u64,
    notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Kept {
    pub file: String,
    pub bytes: usize,
    pub triangles_before: u64,
    pub triangles: u64,
    /// What the file does not hold.
    pub notes: Vec<String>,
}

/// Plays the script, then writes the thing to `file`.
pub fn keep(
    target: &str,
    actions: &[Action],
    options: &OpenOptions,
    keep: &Keep,
    file: &Path,
) -> Result<Kept> {
    ensure!(
        file.extension()
            .is_some_and(|kind| kind.eq_ignore_ascii_case("glb")),
        "a model is a .glb file, not {}",
        file.display()
    );
    ensure!(
        keep.share > 0.0 && keep.share <= 1.0 && keep.error >= 0.0 && keep.error.is_finite(),
        "--share is more than 0 and at most 1, --error at least 0"
    );
    let options = OpenOptions {
        call_timeout: PATIENCE,
        ..options.clone()
    };
    let game = WebGame::open(target, &options)?;
    game.play(actions)?;
    let ask = format!(
        "import(URL.createObjectURL(new Blob([{}], {{ type: 'text/javascript' }}))).then(it => __gameMcp.keep(it.MeshoptSimplifier, {}, {})).then(JSON.stringify)",
        json!(SIMPLIFIER),
        json!(keep.thing),
        json!({ "still": keep.still, "share": keep.share, "error": keep.error })
    );
    let text = game.whole_text(&ask)?;
    ensure!(text.len() <= MOST_TEXT, "the model is too large to keep");
    let made: Made = serde_json::from_str(&text)?;
    let bytes = BASE64_STANDARD
        .decode(made.data)
        .context("the page gave something else than a model")?;
    ensure!(
        bytes.starts_with(b"glTF"),
        "the page gave something else than a model"
    );
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, &bytes).with_context(|| format!("could not write {}", file.display()))?;
    // It came from a page: is it whole?
    Gltf::read(file)?.placed()?;
    Ok(Kept {
        file: clip(&file.display().to_string()),
        bytes: bytes.len(),
        triangles_before: made.before,
        triangles: made.after,
        notes: clip_all(made.notes),
    })
}
