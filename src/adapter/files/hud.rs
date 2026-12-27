//! A HUD in a folder: its plan, its look, and a page that shows it at work.

use std::{fmt::Write, fs, path::Path};

use anyhow::{Context, Result};
use serde::Serialize;

use crate::domain::hud::{
    look::{Look, looks},
    plan::Plan,
    skin::Skin,
};

/// All under the Open Font License: they may be shipped with a game, together with that text.
macro_rules! fonts {
    ($($name:literal),*) => {
        [$(($name, include_bytes!(concat!("font/", $name, ".woff2")), include_str!(concat!("font/", $name, ".txt")))),*]
    };
}
const FONTS: [(&str, &[u8], &str); 9] = fonts!(
    "nunito", "lilita", "chakra", "barlow", "cinzel", "grotesk", "hand", "pixel", "fredoka"
);
const PREVIEW: &str = include_str!("hud.html");
/// A small game to try bag, skills, quests and shop in.
const DEEP: &str = include_str!("deep.html");

/// How a HUD is dressed.
pub enum Dress {
    Look(Look),
    Framed(Skin),
}

impl Dress {
    fn name(&self) -> String {
        match self {
            Self::Look(look) => look.name.to_owned(),
            Self::Framed(skin) => format!("{:?} {:?}", skin.style, skin.thing),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Made {
    /// What a player would stumble over. Empty means nothing was found.
    pub findings: Vec<String>,
    /// Kept as it was, because somebody may have changed it.
    pub kept: Vec<String>,
    pub elements: usize,
    pub settings: usize,
    pub look: String,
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
pub fn write(plan: &Plan, dress: &Dress, code: &[(&str, String)], folder: &Path) -> Result<Made> {
    let art = folder.join("art");
    fs::create_dir_all(&art).with_context(|| format!("could not make {}", art.display()))?;
    let (icons, keys) = (plan.icons(), plan.keys());
    let (pictures, css, unread) = match dress {
        Dress::Look(look) => {
            let pictures = look.pictures(&icons, &keys, &plan.mains())?;
            let css = look.css(&pictures);
            (pictures, css, look.findings())
        }
        Dress::Framed(skin) => {
            let pictures = skin.pictures(&icons, &keys)?;
            let css = skin.css(&pictures);
            (pictures, css, skin.findings())
        }
    };
    // Loops, not maps: each file may fail.
    for (name, svg) in &pictures {
        fs::write(art.join(format!("{name}.svg")), svg)?;
    }
    fs::write(folder.join("skin.css"), css)?;
    if let Dress::Look(look) = dress {
        let (_, font, licence) = FONTS
            .iter()
            .find(|(name, ..)| *name == look.font)
            .with_context(|| format!("no font {}", look.font))?;
        fs::write(folder.join("font.woff2"), font)?;
        fs::write(folder.join("font-licence.txt"), licence)?;
    }
    let texts = [
        ("plan.json", serde_json::to_string_pretty(plan)?),
        (
            "index.html",
            if plan.is_deep() { DEEP } else { PREVIEW }.to_owned(),
        ),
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
    findings.extend(unread);
    Ok(Made {
        findings,
        kept,
        elements: plan.elements.len(),
        settings: plan.settings.len(),
        look: dress.name(),
        next: format!(
            "look at it: game-mcp play {} step:120 hud layout shot:hud press:Escape shot:settings",
            folder.display()
        ),
    })
}

/// Every look in a folder of its own, those that suit the genre first, and a page that shows them beside each other.
pub fn write_all(
    plan: &Plan,
    genre: &str,
    code: &[(&str, String)],
    folder: &Path,
) -> Result<Vec<Made>> {
    let mut all = looks();
    all.sort_by_key(|it| !it.suits.contains(&genre));
    let (width, height) = plan.screen.size();
    let mut shown = String::new();
    // A loop, not a map: writing may fail.
    let mut made = Vec::new();
    for look in all {
        let _ = writeln!(
            shown,
            "<figure><iframe src='{0}/' loading='lazy' title='{0}'></iframe><figcaption><b>{0}</b> {1}</figcaption></figure>",
            look.name, look.about
        );
        let place = folder.join(look.name);
        made.push(write(plan, &Dress::Look(look), code, &place)?);
    }
    let page = include_str!("looks.html")
        .replace("COLUMN", if width < height { "220" } else { "420" })
        .replace("WIDTH", &width.to_string())
        .replace("HEIGHT", &height.to_string())
        .replace("SHOWN", &shown);
    fs::write(folder.join("index.html"), page)?;
    Ok(made)
}
