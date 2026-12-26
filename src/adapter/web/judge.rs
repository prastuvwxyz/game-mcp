//! What is wrong with movement that another engine wrote down. One judge for all: the code of the page.

use std::{fs, path::Path};

use anyhow::Result;
use serde_json::json;

use super::WebGame;
use crate::{domain::report::Watched, port::OpenOptions};

/// The file with the steps, in the folder given to [`judge_steps`].
pub(crate) const STEPS: &str = "steps.json";
const PAGE: &str = "<!doctype html><link rel=icon href='data:,'><script>window.game = { press() {}, hold() {}, step() {} }</script>";

/// `folder` is a temporary one of ours. `except` holds names of what may move as it likes.
pub(crate) fn judge_steps(folder: &Path, except: &[String]) -> Result<Watched> {
    fs::write(folder.join("index.html"), PAGE)?;
    let target = folder.to_string_lossy();
    let page = WebGame::open(&target, &OpenOptions::default())?;
    let said = page.whole_text(&format!(
        "fetch('{STEPS}').then(it => it.json()).then(it => JSON.stringify(__gameMcp.judgeSteps(it, {})))",
        json!(except)
    ))?;
    Ok(serde_json::from_str(&said)?)
}
