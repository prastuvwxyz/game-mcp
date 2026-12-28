//! The looks without frames: each a line of `looks.txt` that names its ground, bar, button, signs, font and colours.
//! What a ground or a button is, stands in `look.css`; so a new look is a line, and a new form is a few rules.

use std::{collections::BTreeMap, fmt::Write};

use anyhow::{Context, Result, ensure};

use super::{
    judge::{luminance, ratio},
    shape::{Paint, Shape},
    skin::{Colour, Colours, colour, escaped, hex, icon, icon_names, mixed, pixels},
};

const LOOKS: &str = include_str!("looks.txt");
const RULES: &str = include_str!("look.css");

/// One line of `looks.txt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    pub name: &'static str,
    pub seen_in: &'static str,
    /// First names of genres.
    pub suits: Vec<&'static str>,
    ground: &'static str,
    bar: &'static str,
    button: &'static str,
    signs: &'static str,
    pub font: &'static str,
    paper: Colour,
    ink: Colour,
    accent: Colour,
    second: Colour,
    /// Of the buttons that are not the main one.
    key: Colour,
    /// What the page to look at shows behind it.
    scene: &'static str,
    /// Where its bag, skills, quests and shop are: a file of the kit.
    pub place: &'static str,
    pub about: &'static str,
}

impl std::fmt::Display for Look {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: {}. As in {}. For {}",
            self.name,
            self.about,
            self.seen_in,
            self.suits.join(", ")
        )
    }
}

fn parsed(line: &'static str) -> Option<Look> {
    let mut parts = line.split(" | ");
    let mut next = || parts.next();
    let (name, seen_in, suits) = (next()?, next()?, next()?);
    let mut form = next()?.split(' ');
    let mut colours = next()?.split(' ').map(colour);
    let mut tone = || colours.next().flatten();
    Some(Look {
        name,
        seen_in,
        suits: suits.split(", ").collect(),
        ground: form.next()?,
        bar: form.next()?,
        button: form.next()?,
        signs: form.next()?,
        font: form.next()?,
        paper: tone()?,
        ink: tone()?,
        accent: tone()?,
        second: tone()?,
        key: tone()?,
        scene: next()?,
        place: next()?,
        about: next()?,
    })
}

pub fn looks() -> Vec<Look> {
    LOOKS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(parsed)
        .collect()
}

pub fn look(name: &str) -> Result<Look> {
    let all = looks();
    let names = all.iter().map(|it| it.name).collect::<Vec<_>>().join(", ");
    all.into_iter()
        .find(|it| it.name == name)
        .with_context(|| format!("no look {name}; there are {names}, and all"))
}

/// A look that suits the genre with this first name; another seed, another one.
pub fn look_for(genre: &str, seed: u64) -> Result<Look> {
    let mut fit: Vec<Look> = looks()
        .into_iter()
        .filter(|it| it.suits.contains(&genre))
        .collect();
    ensure!(!fit.is_empty(), "no look suits {genre}");
    let at = usize::try_from(seed.saturating_sub(1))? % fit.len();
    Ok(fit.swap_remove(at))
}

impl Look {
    /// How its icons are drawn: gloss, flat, mono, sticker or pixel.
    pub fn icon(&self) -> &'static str {
        self.signs
    }

    /// With other colours: paper, ink, accent, second.
    pub fn with_colours(mut self, colours: &[String]) -> Result<Self> {
        ensure!(colours.len() <= 4, "colours are paper, ink, accent, second");
        let given: Vec<Colour> = colours
            .iter()
            .map(|it| colour(it).with_context(|| format!("{it} is no colour such as #ffb020")))
            .collect::<Result<_>>()?;
        let places = [
            &mut self.paper,
            &mut self.ink,
            &mut self.accent,
            &mut self.second,
        ];
        let is_changed = !given.is_empty();
        for (place, colour) in places.into_iter().zip(given) {
            *place = colour;
        }
        if is_changed {
            self.key = self.dark();
        }
        Ok(self)
    }

    fn dark(&self) -> Colour {
        if luminance(self.paper) < luminance(self.ink) {
            self.paper
        } else {
            self.ink
        }
    }

    /// What cannot be read in these colours.
    pub fn findings(&self) -> Vec<String> {
        [
            ("words on their ground", self.paper, self.ink, 4.5),
            ("the main button", self.accent, on(self.accent), 3.0),
            ("the other buttons", self.key, on(self.key), 3.0),
        ]
        .into_iter()
        .filter_map(|(what, a, b, needs)| {
            let has = ratio(luminance(a), luminance(b));
            (has < needs).then(|| {
                format!("{what}: {has:.1} to 1, and needs {needs}: choose --colours farther apart")
            })
        })
        .collect()
    }

    /// Icons for values, for buttons and for main buttons, each an SVG by name.
    pub fn pictures(
        &self,
        icons: &[&str],
        keys: &[&str],
        mains: &[&str],
    ) -> Result<BTreeMap<String, String>> {
        let mut all = BTreeMap::new();
        // Loops, not maps: a name may be unknown.
        for name in icons {
            all.insert(format!("icon-{name}"), self.sign(name)?);
        }
        for (kind, names, ground) in [("key", keys, self.key), ("main", mains, self.accent)] {
            for name in names {
                all.insert(format!("{kind}-{name}"), self.glyph(name, ground)?);
            }
        }
        Ok(all)
    }

    fn sign(&self, name: &str) -> Result<String> {
        let own = tint(name);
        match self.signs {
            "gloss" => soft_icon(name, own),
            "sticker" => sticker(name, own),
            "pixel" => pixel_icon(name, own, mixed(self.dark(), [0; 3], 0.6)),
            "mono" => drawn_flat(
                name,
                &hex(self.ink),
                &hex(mixed(self.ink, self.accent, 0.55)),
            ),
            // On a light ground a light sign is lost.
            _ if luminance(self.paper) > 0.5 => drawn_flat(
                name,
                &hex(mixed(own, [20, 10, 40], 0.22)),
                &hex(mixed(own, [255; 3], 0.6)),
            ),
            _ => drawn_flat(
                name,
                &hex(mixed(own, [255; 3], 0.25)),
                &hex(mixed(own, [255; 3], 0.75)),
            ),
        }
    }

    fn glyph(&self, name: &str, ground: Colour) -> Result<String> {
        let own = on(ground);
        match self.signs {
            // A thing in its colours, on a light tile.
            "gloss" if self.button == "tile" && luminance(ground) > 0.5 => {
                soft_icon(name, tint(name))
            }
            "pixel" => pixel_icon(name, own, mixed(ground, [0; 3], 0.55)),
            _ => drawn_flat(name, &hex(own), &hex(mixed(own, ground, 0.35))),
        }
    }

    /// One file for a page, after `kit/web/hud.css`.
    pub fn css(&self, pictures: &BTreeMap<String, String>) -> String {
        let is_drawn = self.ground == "sketch";
        // Words right on the picture: white with a dark edge, on a drawing the other way round.
        let (over, line) = if is_drawn {
            (self.ink, self.paper)
        } else {
            ([255; 3], mixed(self.dark(), [6, 6, 14], 0.6))
        };
        let (page, key) = match self.ground {
            "pixel" => ("0", "0"),
            "cut" | "tab" | "fade" | "slant" => (".3em", ".25em"),
            "plaque" => (".25em", ".2em"),
            "card" | "soft" | "lip" | "block" | "frost" | "glow" => ("1em", ".7em"),
            _ => ("1.5em", "99px"),
        };
        let solid = if luminance(self.paper) < 0.05 { 66 } else { 95 };
        let mut css = format!(
            "/* {}: {} */\n:where(:root) {{\n  --paper: {}; --ink: {}; --accent: {}; --on-accent: {}; --second: {}; --key: {}; --on-key: {}; --over: {}; --line: {};\n  --solid: {solid}%; --round-page: {page}; --round-key: {key}; --font: {}; --scene: {};\n",
            self.name,
            self.about,
            hex(self.paper),
            hex(self.ink),
            hex(self.accent),
            hex(on(self.accent)),
            hex(self.second),
            hex(self.key),
            hex(on(self.key)),
            hex(over),
            hex(line),
            family(self.font),
            self.scene,
        );
        for (name, svg) in pictures {
            let _ = writeln!(
                css,
                "  --{name}: url(\"data:image/svg+xml,{}\");",
                escaped(svg)
            );
        }
        css += "}\n";
        for name in icon_names() {
            let _ = writeln!(css, "[data-icon={name}] {{ --tint: {}; }}", hex(tint(name)));
        }
        let mut parts = RULES.split("/*= ");
        css += parts.next().unwrap_or_default();
        css += ":root:not([data-contrast=high]){\n";
        let wanted = [
            format!("ground {}", self.ground),
            // A ring has its sign in the middle.
            (if self.bar == "ring" { "" } else { "medal yes" }).to_owned(),
            format!("bar {}", self.bar),
            format!("button {}", self.button),
        ];
        for part in parts {
            if let Some((name, rules)) = part.split_once(" */")
                && wanted.iter().any(|it| it == name)
            {
                css += rules.trim_start();
            }
        }
        css + "}\n"
    }
}

/// White where it can be seen, else nearly black.
fn on(ground: Colour) -> Colour {
    const INK: Colour = [22, 18, 30];
    if ratio(luminance([255; 3]), luminance(ground)) >= 4.5 {
        [255; 3]
    } else {
        INK
    }
}

/// The font that lies beside the look, then what most machines have.
fn family(font: &str) -> &'static str {
    match font {
        "barlow" => "'HudFont', 'Barlow Condensed', 'Arial Narrow', sans-serif",
        "cinzel" => "'HudFont', 'Cinzel', 'Palatino', serif",
        "chakra" | "grotesk" => "'HudFont', system-ui, sans-serif",
        "pixel" => "'HudFont', 'Courier New', monospace",
        "hand" => "'HudFont', 'Chalkboard SE', 'Comic Neue', cursive",
        _ => "'HudFont', ui-rounded, 'SF Pro Rounded', 'Nunito', system-ui, sans-serif",
    }
}

/// The colour a thing has in most games, so that it is known before it is read.
fn tint(icon: &str) -> Colour {
    match icon {
        "pin" | "heart" | "target" | "horns" | "flag" => [255, 84, 104],
        "coin" | "star" | "crown" | "trophy" | "key" | "chest" | "bolt" => [255, 190, 38],
        "boot" | "hourglass" | "flame" | "bomb" | "horn" | "hammer" | "bullet" | "burst"
        | "food" => [255, 132, 46],
        "clock" | "eye" | "drop" | "snow" | "shield" | "signal" | "person" | "people" => {
            [58, 160, 255]
        }
        "gem" | "potion" | "spark" | "note" | "magnet" | "skull" => [176, 104, 255],
        "leaf" | "wind" | "battery" | "check" | "play" | "plus" => [66, 201, 112],
        _ => [150, 170, 205],
    }
}

/// Which part of an icon is taken away, as a mask.
fn mask(shapes: &[Shape], grow: f32) -> String {
    shapes.iter().fold(String::new(), |all, it| {
        let cut = it.paint == Paint::Cut;
        all + &it.svg(
            if cut { "#000" } else { "#fff" },
            if cut { 0.0 } else { grow },
        )
    })
}

/// Round, with light from above and an edge of its own colour, so it stands on any ground.
fn soft_icon(name: &str, main: Colour) -> Result<String> {
    let shapes = icon(name)?;
    let solid: Vec<&Shape> = shapes.iter().filter(|it| it.paint != Paint::Cut).collect();
    let edge = hex(mixed(main, [24, 16, 48], 0.62));
    let around: String = solid.iter().map(|it| it.svg(&edge, 2.0)).collect();
    let inside: String = solid
        .iter()
        .map(|it| {
            let ground = if it.paint == Paint::Second {
                "url(#s)"
            } else {
                "url(#g)"
            };
            it.svg(ground, if it.paint == Paint::Second { 0.0 } else { 0.7 })
        })
        .collect();
    let ramp = |id: &str, from: Colour, to: Colour| {
        format!(
            "<linearGradient id='{id}' gradientUnits='userSpaceOnUse' x1='0' y1='2' x2='0' y2='22'><stop stop-color='{}'/><stop offset='1' stop-color='{}'/></linearGradient>",
            hex(from),
            hex(to)
        )
    };
    Ok(format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-2.5 -2.5 29 29'>{}{}<mask id='m'>{}</mask>{around}<g mask='url(#m)'>{inside}<ellipse cx='10' cy='4' rx='13' ry='6.5' fill='#fff' opacity='.26'/></g></svg>",
        ramp(
            "g",
            mixed(main, [255; 3], 0.22),
            mixed(main, [120, 20, 60], 0.14)
        ),
        ramp(
            "s",
            mixed(main, [255; 3], 0.72),
            mixed(main, [255; 3], 0.45)
        ),
        mask(&shapes, 0.7)
    ))
}

/// Two colours, no line.
fn drawn_flat(name: &str, main: &str, other: &str) -> Result<String> {
    let shapes = icon(name)?;
    let body: String = shapes
        .iter()
        .filter(|it| it.paint != Paint::Cut)
        .map(|it| {
            let second = it.paint == Paint::Second;
            it.svg(
                if second { other } else { main },
                if second { 0.0 } else { 0.5 },
            )
        })
        .collect();
    Ok(format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-1 -1 26 26'><mask id='m'>{}</mask><g mask='url(#m)'>{body}</g></svg>",
        mask(&shapes, 0.5)
    ))
}

/// A white edge outside a dark one, like something to stick on.
fn sticker(name: &str, main: Colour) -> Result<String> {
    let shapes = icon(name)?;
    let solid: Vec<&Shape> = shapes.iter().filter(|it| it.paint != Paint::Cut).collect();
    let all = |colour: &str, grow: f32| -> String {
        solid.iter().map(|it| it.svg(colour, grow)).collect()
    };
    let inside: String = solid
        .iter()
        .map(|it| {
            let second = it.paint == Paint::Second;
            let colour = if second {
                mixed(main, [255; 3], 0.7)
            } else {
                main
            };
            it.svg(&hex(colour), if second { 0.0 } else { 0.4 })
        })
        .collect();
    Ok(format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-4 -4 32 32'><mask id='m'>{}</mask>{}{}<g mask='url(#m)'>{inside}</g></svg>",
        mask(&shapes, 0.4),
        all("#0f0c1c", 3.6),
        all("#fff", 2.4) + &all("#0f0c1c", 1.3),
    ))
}

fn pixel_icon(name: &str, main: Colour, line: Colour) -> Result<String> {
    let colours = Colours {
        main: hex(main),
        second: hex(mixed(main, [255; 3], 0.6)),
        light: hex(mixed(main, [255; 3], 0.35)),
        dark: hex(mixed(main, [0; 3], 0.35)),
        line: hex(line),
    };
    Ok(pixels(&icon(name)?, 24.0, 1.5, &colours, false, false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::hud::plan::genre_names;

    #[test]
    fn every_line_is_a_look_and_no_two_are_alike() {
        let lines = LOOKS.lines().filter(|it| !it.starts_with('#')).count();
        let all = looks();
        assert_eq!(all.len(), lines);
        assert!(all.len() >= 30);
        for (i, a) in all.iter().enumerate() {
            assert_eq!(a.findings(), [""; 0], "{}", a.name);
            for (kind, part) in [("ground", a.ground), ("bar", a.bar), ("button", a.button)] {
                let rules = format!("/*= {kind} {part} */");
                assert!(RULES.contains(&rules), "{}: no {rules}", a.name);
            }
            for b in &all[i + 1..] {
                let form = |it: &Look| (it.ground, it.bar, it.button, it.font, it.paper);
                assert_ne!(form(a), form(b), "{} and {}", a.name, b.name);
            }
        }
    }

    #[test]
    fn every_genre_has_looks_and_every_look_a_genre() {
        let genres: Vec<String> = genre_names()
            .iter()
            .filter_map(|it| Some(it.split(", ").next()?.to_owned()))
            .collect();
        for genre in &genres {
            look_for(genre, 1).unwrap();
        }
        for look in looks() {
            for genre in look.suits {
                assert!(
                    genres.iter().any(|it| it == genre),
                    "{}: {genre}",
                    look.name
                );
            }
        }
        assert_ne!(
            look_for("racing", 1).unwrap(),
            look_for("racing", 2).unwrap()
        );
    }

    #[test]
    fn only_the_rules_of_the_look_are_written() {
        let glass = look("glass").unwrap();
        let css = glass.css(&glass.pictures(&["heart"], &["boot"], &["sword"]).unwrap());
        assert!(css.contains("--main-sword") && css.contains("--key-boot"));
        assert!(!css.contains("/*=") && !css.contains("skewX"));
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert!(look("grey").is_err());
    }

    #[test]
    fn colours_that_cannot_be_read_are_told() {
        let grey = ["#808080", "#8a8a8a"].map(str::to_owned);
        let look = look("cream").unwrap().with_colours(&grey).unwrap();
        assert!(look.findings()[0].starts_with("words on their ground: 1."));
    }
}
