//! A HUD in a folder: its plan, its look, and a page that shows it at work.

use std::{fmt::Write, fs, path::Path};

use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;

use super::things;
use crate::domain::hud::{
    look::{Look, looks},
    plan::{Kind, Plan},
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
/// Three more, each with a world and screens of its own.
const FEAR: &str = include_str!("fright.html");
const CRIME: &str = include_str!("joyride.html");
const WAR: &str = include_str!("front.html");
/// They are drawn with three.js r188, in one small file: `esbuild build/three.module.js --bundle --minify --format=esm`.
const THREE: [(&str, &str); 2] = [
    ("three.min.js", include_str!("three/three.min.js")),
    ("three-licence.txt", include_str!("three/LICENSE")),
];

/// What the page of `--look all` says of itself, so that no other page is ever replaced.
const SHEET: &str = "<!-- looks of game-mcp hud -->";

/// The files of each place that the screens of a game with loot can be in.
const PLACES: [(&str, &[&str]); 4] = [
    (
        "camp",
        &[
            "camp.js",
            "camp.css",
            "campfire.js",
            "campthings.js",
            "merchant.js",
        ],
    ),
    ("arena", &["arena.js", "arena.css", "arena-phone.css"]),
    ("hangar", &["hangar.js", "hangar.css", "hangar-phone.css"]),
    (
        "sketch",
        &["sketch.js", "sketch.css", "sketch-phone.css", "desk.js"],
    ),
];
/// The small game itself needs these of the camp in any place.
const ALWAYS: [&str; 2] = ["campfire.js", "merchant.js"];

/// The place of that name, for another one than the look has.
pub fn place(name: &str) -> Result<&'static str> {
    let names = PLACES.map(|(it, _)| it);
    names
        .into_iter()
        .find(|it| *it == name)
        .with_context(|| format!("no place {name}; there are {}", names.join(", ")))
}

/// `place.js` and `place.css`, which name the files of a place.
fn ways_to(place: &str) -> [(&'static str, String); 2] {
    let imports = PLACES
        .iter()
        .filter(|(name, _)| *name == place)
        .flat_map(|(_, files)| files.iter())
        .filter(|file| file.ends_with(".css"))
        .map(|file| format!("@import url({file});\n"))
        .collect();
    [
        ("place.js", format!("export * from './{place}.js';\n")),
        ("place.css", imports),
    ]
}

/// How a HUD is dressed.
pub enum Dress {
    Look(Look),
    Framed(Skin),
}

impl Dress {
    /// How its icons are drawn.
    fn icon(&self) -> &'static str {
        match self {
            Self::Look(look) => look.icon(),
            Self::Framed(_) => "gloss",
        }
    }

    fn place(&self) -> &'static str {
        match self {
            Self::Look(look) => look.place,
            Self::Framed(_) => "camp",
        }
    }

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
pub fn write(
    plan: &Plan,
    dress: &Dress,
    code: &[(&str, String)],
    hero: Option<&Path>,
    folder: &Path,
) -> Result<Made> {
    let kind = plan.kind();
    ensure!(
        hero.is_none() || kind == Kind::Loot,
        "--hero is for a game with a bag: action rpg, looter or mmorpg"
    );
    let hero = hero.map(things::own).transpose()?;
    if !folder.join("plan.json").exists() {
        // Made anew each time later on; but the first time they can only be somebody's own.
        let mut ours = vec!["skin.css", "font.woff2", "font-licence.txt", "art"];
        if kind == Kind::Loot {
            ours.extend(["place.js", "place.css"]);
        }
        let is_other = |it: &Vec<u8>| fs::read(folder.join("hero.png")).is_ok_and(|now| now != *it);
        if hero.as_ref().is_some_and(is_other) {
            ours.push("hero.png");
        }
        let theirs = ours.iter().find(|it| folder.join(it).exists());
        if let Some(theirs) = theirs {
            bail!(
                "{} is there already and is not of a HUD: choose a new folder, such as {}",
                folder.join(theirs).display(),
                folder.join("hud").display()
            );
        }
    }
    let art = folder.join("art");
    fs::create_dir_all(&art).with_context(|| format!("could not make {}", art.display()))?;
    // First of all: it says whose folder this is, also when something below goes wrong.
    let own_plan = folder.join("plan.json");
    if !own_plan.exists() {
        fs::write(&own_plan, serde_json::to_string_pretty(plan)?)?;
    }
    let mut kept = Vec::new();
    let (icons, keys) = (plan.icons(), plan.keys());
    let (pictures, mut css, unread) = match dress {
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
    if kind == Kind::Loot {
        let icon = dress.icon();
        css += &things::write(icon, &art)?;
        // Made anew with the look, as skin.css is: another look may be in another place. One of your own stays.
        for (i, (name, text)) in ways_to(dress.place()).into_iter().enumerate() {
            let file = folder.join(name);
            let now = fs::read_to_string(&file).unwrap_or_default();
            let is_ours = now.is_empty() || PLACES.iter().any(|(it, _)| ways_to(it)[i].1 == now);
            if is_ours {
                fs::write(file, text)?;
            } else {
                kept.push(name.to_owned());
            }
        }
        things::hero(hero, icon, folder)?;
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
            match kind {
                Kind::Plain => PREVIEW,
                Kind::Loot => DEEP,
                Kind::Fear => FEAR,
                Kind::Crime => CRIME,
                Kind::War => WAR,
            }
            .to_owned(),
        ),
    ];
    let elsewhere: Vec<&str> = PLACES
        .iter()
        .filter(|(place, _)| *place != dress.place())
        .flat_map(|(_, files)| files.iter().copied())
        .filter(|file| !ALWAYS.contains(file))
        .collect();
    for (name, text) in texts.iter().chain(code) {
        if elsewhere.contains(name) {
            continue;
        }
        let file = folder.join(name);
        if !file.exists() {
            fs::write(file, text)?;
        } else if fs::read_to_string(&file)? != *text {
            kept.push((*name).to_owned());
        }
    }
    if matches!(kind, Kind::Fear | Kind::Crime | Kind::War) {
        for (name, text) in THREE {
            let file = folder.join(name);
            if !file.exists() {
                fs::write(file, text)?;
            } else if fs::read_to_string(&file)? != text {
                kept.push(name.to_owned());
            }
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
            "look at it: game-mcp play {} step:120 hud layout shot:hud press:Escape shot:settings; and add a setting for the keys of each action (guide: settings)",
            folder.display()
        ),
    })
}

/// Every look in a folder of its own, those that suit the genre first, and a page that shows them beside each other.
pub fn write_all(
    plan: &Plan,
    genre: &str,
    code: &[(&str, String)],
    hero: Option<&Path>,
    folder: &Path,
) -> Result<Vec<Made>> {
    let index = folder.join("index.html");
    if index.exists() && !fs::read_to_string(&index)?.contains(SHEET) {
        bail!(
            "{} is there already and is not a sheet of looks: choose a new folder",
            index.display()
        );
    }
    let mut all = looks();
    all.sort_by_key(|it| !it.suits.contains(&genre));
    let (width, height) = plan.screen.size();
    let mut shown = String::new();
    // A loop, not a map: writing may fail.
    let mut made = Vec::new();
    for look in all {
        let _ = writeln!(
            shown,
            "<figure><iframe data-src='{0}/' title='{0}'></iframe><figcaption><b>{0}</b> {1}</figcaption></figure>",
            look.name, look.about
        );
        let place = folder.join(look.name);
        made.push(write(plan, &Dress::Look(look), code, hero, &place)?);
    }
    let page = include_str!("looks.html")
        .replace("COLUMN", if width < height { "220" } else { "420" })
        .replace("WIDTH", &width.to_string())
        .replace("HEIGHT", &height.to_string())
        .replace("SHOWN", &shown);
    fs::write(index, page)?;
    Ok(made)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapter::guide;

    #[test]
    fn every_look_is_in_a_place_and_every_place_is_whole() {
        let code = guide::hud_code(Kind::Loot).unwrap();
        for (place, files) in PLACES {
            assert!(looks().iter().any(|it| it.place == place), "{place}");
            for file in files {
                assert!(code.iter().any(|(name, _)| name == file), "{file}");
            }
        }
        for look in looks() {
            assert!(
                PLACES.iter().any(|(place, _)| *place == look.place),
                "{}",
                look.name
            );
        }
    }
}
