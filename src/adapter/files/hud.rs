//! A HUD in a folder: its plan, its look, and a page that shows it at work.

use std::{fs, path::Path};

use anyhow::{Context, Result};
use serde::Serialize;

use crate::domain::hud::{plan::Plan, skin::Skin};

/// Nunito, under the Open Font License: it may be shipped with a game, together with that text.
const FONT: &[u8] = include_bytes!("font/nunito.woff2");
const FONT_LICENCE: &str = include_str!("font/OFL.txt");
const PREVIEW: &str = include_str!("hud.html");

#[derive(Debug, Serialize)]
pub struct Made {
    /// What a player would stumble over. Empty means nothing was found.
    pub findings: Vec<String>,
    /// Kept as it was, because somebody may have changed it.
    pub kept: Vec<String>,
    pub elements: usize,
    pub settings: usize,
    pub style: String,
    pub thing: String,
    pub next: String,
}

/// The plan of the folder, when one is there: it may have been changed by hand.
pub fn plan_in(folder: &Path) -> Result<Option<Plan>> {
    let file = folder.join("plan.json");
    if !file.is_file() {
        return Ok(None);
    }
    read(&file).map(Some)
}

pub fn read(file: &Path) -> Result<Plan> {
    let text =
        fs::read_to_string(file).with_context(|| format!("could not read {}", file.display()))?;
    Plan::read(&text).with_context(|| file.display().to_string())
}

/// `code` are the files of the kit. The look is written anew each time; a plan or code that is there stays.
pub fn write(plan: &Plan, skin: &Skin, code: &[(&str, String)], folder: &Path) -> Result<Made> {
    let art = folder.join("art");
    fs::create_dir_all(&art).with_context(|| format!("could not make {}", art.display()))?;
    let pictures = skin.pictures(&plan.icons(), &plan.keys())?;
    // Loops, not maps: each file may fail.
    for (name, svg) in &pictures {
        fs::write(art.join(format!("{name}.svg")), svg)?;
    }
    fs::write(folder.join("skin.css"), skin.css(&pictures))?;
    if skin.thing.is_soft() && !folder.join("font.woff2").exists() {
        fs::write(folder.join("font.woff2"), FONT)?;
        fs::write(folder.join("font-licence.txt"), FONT_LICENCE)?;
    }
    let texts = [
        ("plan.json", serde_json::to_string_pretty(plan)?),
        ("index.html", PREVIEW.to_owned()),
    ];
    let mut kept = Vec::new();
    for (name, text) in texts.iter().chain(code) {
        let file = folder.join(name);
        if !file.exists() {
            fs::write(file, text)?;
        } else if fs::read_to_string(&file)? != *text {
            kept.push((*name).to_owned());
        }
    }
    let mut findings = plan.findings();
    findings.extend(skin.findings());
    Ok(Made {
        findings,
        kept,
        elements: plan.elements.len(),
        settings: plan.settings.len(),
        style: format!("{:?}", skin.style),
        thing: format!("{:?}", skin.thing),
        next: format!(
            "look at it: game-mcp play {} step:120 hud layout shot:hud press:Escape shot:settings",
            folder.display()
        ),
    })
}
