//! What a HUD shows, where, and which settings and screens belong to the game. A plan can be made for a genre, or
//! somebody's own plan looked at.

use std::{
    collections::BTreeSet,
    fmt::{self, Write},
};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use super::skin::{Thing, icon_names};
use crate::domain::random::mix;

const ELEMENTS: &str = include_str!("elements.txt");
const GENRES: &str = include_str!("genres.txt");
const SETTINGS: &str = include_str!("settings.txt");
const SCREENS: &str = include_str!("screens.txt");
const WAYS: &str = include_str!("ways.txt");

/// More large things than this at once: no study gives a number, but the fullest games that are read well (Dota 2,
/// Fortnite) stay at it.
const MOST_ALWAYS: usize = 8;
const MOST_ALWAYS_PHONE: usize = 6;
/// Fortnite's guideline for phones is 5 to 6.
const MOST_BUTTONS: usize = 6;
const MOST_IN_ONE_PLACE: usize = 4;
/// What the page to try is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Only the HUD, over a picture.
    Plain,
    /// A bag, skills, quests and a shop, in one of the places.
    Loot,
    /// A house in the dark, a case where things must fit, a plan, notes.
    Fear,
    /// A city at night, the police, a phone, a wheel of tools.
    Crime,
    /// Three nations, a machine of parts, a table with the land, an exchange.
    War,
}

/// Genres whose page to try is a small game with screens of its own.
const KINDS: [(&str, Kind); 6] = [
    ("action rpg", Kind::Loot),
    ("looter", Kind::Loot),
    ("mmorpg", Kind::Loot),
    ("horror", Kind::Fear),
    ("open world crime", Kind::Crime),
    ("faction war", Kind::War),
];
impl Kind {
    /// The icons of its screens.
    const fn icons(self) -> &'static [&'static str] {
        match self {
            Self::Plain => &[],
            Self::Loot => &THINGS,
            Self::Fear => &["bag", "pin", "book"],
            Self::Crime => &[
                "phone", "pin", "speech", "car", "coin", "gear", "wheel", "flag", "star",
            ],
            Self::War => &[
                "helmet", "flag", "cart", "coin", "target", "shield", "burst", "heart", "arrow",
            ],
        }
    }
}

/// The icons of the screens of a game with loot.
const THINGS: [&str; 31] = [
    "sword", "bow", "staff", "dagger", "axe", "shield", "helmet", "mail", "glove", "boot", "ring",
    "amulet", "potion", "ore", "gem", "book", "bag", "scroll", "cart", "spark", "lock", "check",
    "flag", "coin", "person", "flame", "snow", "burst", "heart", "wind", "drop",
];
/// What may lie in the middle, where the player looks.
const MIDDLE: [&str; 6] = [
    "crosshair",
    "hit-mark",
    "hurt-from",
    "prompt",
    "lane",
    "board",
];

/// What the game is played on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Screen {
    /// A computer.
    Wide,
    /// A phone held upright.
    Phone,
    /// A phone held sideways, with two thumbs.
    Sideways,
    /// A television, seen from the sofa.
    Tv,
}

impl Screen {
    /// Width and height of a usual one, in the pixels of a page.
    pub fn size(self) -> (u32, u32) {
        match self {
            Self::Wide => (1280, 720),
            Self::Phone => (390, 844),
            Self::Sideways => (844, 390),
            Self::Tv => (1920, 1080),
        }
    }

    fn is_touched(self) -> bool {
        matches!(self, Self::Phone | Self::Sideways)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Id,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Element {
    pub id: String,
    pub label: String,
    /// Row and column: t, m, b and l, c, r. `world`: at the thing itself.
    pub place: String,
    pub form: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// `always`, `changed`: only for a while after something happened to it, `needed`: the game says when.
    pub when: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    /// The button that is pressed most.
    #[serde(default, skip_serializing_if = "is_not")]
    pub first: bool,
    /// Without a frame, with an outline.
    #[serde(default, skip_serializing_if = "is_not")]
    pub bare: bool,
    /// Hatched, so two bars differ without their colour.
    #[serde(default, skip_serializing_if = "is_not")]
    pub second: bool,
    /// From this share on it warns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low: Option<f32>,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde asks for a reference"
)]
fn is_not(it: &bool) -> bool {
    !it
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    pub id: String,
    pub group: String,
    pub name: String,
    #[serde(default)]
    pub about: String,
    pub form: String,
    pub value: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub genre: String,
    pub screen: Screen,
    #[serde(default)]
    pub language: Language,
    /// What is in the game and decides about its settings, such as speech, online or shake.
    pub has: Vec<String>,
    pub elements: Vec<Element>,
    pub settings: Vec<Setting>,
    pub screens: Vec<String>,
}

/// A line of `elements.txt`.
pub struct Known {
    pub id: &'static str,
    names: [&'static str; 2],
    form: &'static str,
    icon: Option<&'static str>,
    pub tells: &'static str,
    /// How it is most often done wrong.
    pub mistake: &'static str,
    pub seen_in: &'static str,
}

/// A line of `settings.txt`.
pub struct Option_ {
    pub id: &'static str,
    groups: [&'static str; 2],
    names: [&'static str; 2],
    form: &'static str,
    value: &'static str,
    /// Any of these in the game asks for it; empty: every game.
    pub when: Vec<&'static str>,
    pub need: &'static str,
    abouts: [&'static str; 2],
    /// For who builds it, with the source.
    pub how: &'static str,
}

/// A line of `screens.txt`.
pub struct Around {
    pub id: &'static str,
    when: Vec<&'static str>,
    pub holds: &'static str,
    pub mistake: &'static str,
}

/// A line of `ways.txt`: a value shown by something of the game's world.
pub struct Way {
    /// Which elements it can stand for.
    values: Vec<&'static str>,
    pub how: &'static str,
    pub fails: &'static str,
    pub seen_in: &'static str,
}

impl fmt::Display for Known {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({}): {}. Not: {} (seen in {})",
            self.id, self.form, self.tells, self.mistake, self.seen_in
        )
    }
}

impl fmt::Display for Option_ {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let when = if self.when.is_empty() {
            "every game".to_owned()
        } else {
            self.when.join(", ")
        };
        write!(
            f,
            "{}: {} [{}; {}; {when}] {}, first {}. {}",
            self.groups[0], self.id, self.names[0], self.need, self.form, self.value, self.how
        )
    }
}

impl fmt::Display for Around {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}. Not: {}", self.id, self.holds, self.mistake)
    }
}

impl fmt::Display for Way {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {}. Fails when {} (seen in {})",
            self.values.join(", "),
            self.how,
            self.fails,
            self.seen_in
        )
    }
}

pub fn ways() -> Vec<Way> {
    lines(WAYS)
        .map(|line| {
            let mut next = fields(line);
            Way {
                values: list(next()),
                how: next(),
                fails: next(),
                seen_in: next(),
            }
        })
        .collect()
}

/// Three ways to show something of this plan without a bar or a number. Another seed gives others.
pub fn ways_told(plan: &Plan, seed: u64) -> String {
    let shown = |way: &Way| {
        way.values
            .iter()
            .any(|it| plan.elements.iter().any(|own| own.id == *it))
    };
    let mut fit: Vec<Way> = ways().into_iter().filter(shown).collect();
    fit.sort_by_key(|it| mix(seed ^ it.how.bytes().fold(7, |n, byte| mix(n ^ u64::from(byte)))));
    let told: Vec<String> = fit.iter().take(3).map(|it| format!("  {it}")).collect();
    format!(
        "One value may be shown by the world itself instead (another seed gives others):\n{}",
        told.join("\n")
    )
}

struct Genre {
    names: Vec<&'static str>,
    has: Vec<&'static str>,
    things: Vec<&'static str>,
    /// Id, place on a wide screen, place on a phone, when, marks.
    rows: Vec<[&'static str; 5]>,
}

fn lines(text: &'static str) -> impl Iterator<Item = &'static str> {
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

fn fields(line: &'static str) -> impl FnMut() -> &'static str {
    let mut fields = line.split('|');
    move || fields.next().unwrap_or_default().trim()
}

fn both(text: &'static str) -> [&'static str; 2] {
    let (en, id) = match text {
        "/" => ("", ""),
        _ => text.split_once(" / ").unwrap_or((text, text)),
    };
    [en, id]
}

fn list(text: &'static str) -> Vec<&'static str> {
    text.split_whitespace().collect()
}

pub fn elements() -> Vec<Known> {
    lines(ELEMENTS)
        .map(|line| {
            let mut next = fields(line);
            Known {
                id: next(),
                names: both(next()),
                form: next(),
                icon: Some(next()).filter(|it| !it.is_empty() && *it != "-"),
                tells: next(),
                mistake: next(),
                seen_in: next(),
            }
        })
        .collect()
}

pub fn settings() -> Vec<Option_> {
    let mut all: Vec<Option_> = lines(SETTINGS)
        .map(|line| {
            let mut next = fields(line);
            Option_ {
                id: next(),
                groups: both(next()),
                names: both(next()),
                form: next(),
                value: next(),
                when: list(next()),
                need: next(),
                abouts: both(next()),
                how: next(),
            }
        })
        .collect();
    // Groups stand in the order they are first named; within one, what a player cannot do without comes first.
    let groups: Vec<&str> = all.iter().map(|it| it.groups[0]).collect();
    all.sort_by_key(|it| {
        (
            groups.iter().position(|name| *name == it.groups[0]),
            it.need != "must",
        )
    });
    all
}

pub fn screens() -> Vec<Around> {
    lines(SCREENS)
        .map(|line| {
            let mut next = fields(line);
            Around {
                id: next(),
                when: list(next()),
                holds: next(),
                mistake: next(),
            }
        })
        .collect()
}

fn genres() -> Vec<Genre> {
    let mut all: Vec<Genre> = Vec::new();
    // A loop, not a map: the rows of a genre stand under its head.
    for line in lines(GENRES) {
        if let Some(head) = line.strip_prefix('[') {
            let mut next = fields(head.trim_end_matches(']'));
            all.push(Genre {
                names: next().split(',').map(str::trim).collect(),
                has: list(next()),
                things: list(next()),
                rows: Vec::new(),
            });
        } else if let Some(genre) = all.last_mut() {
            let mut words = line.split_whitespace();
            let mut next = || words.next().unwrap_or_default();
            genre.rows.push([next(), next(), next(), next(), next()]);
        }
    }
    all
}

/// The first name of each genre, then its other names.
pub fn genre_names() -> Vec<String> {
    genres().iter().map(|it| it.names.join(", ")).collect()
}

fn genre(name: &str) -> Result<Genre> {
    let wanted = name.to_lowercase().replace(['-', '_'], " ");
    genres()
        .into_iter()
        .find(|it| it.names.contains(&wanted.trim()))
        .with_context(|| {
            format!(
                "no genre {name}; there are {}. Take the nearest, then change the plan",
                genre_names().join("; ")
            )
        })
}

/// Frames that suit the world of a genre; which of them, the seed decides.
pub fn thing_for(name: &str, seed: u64) -> Result<Thing> {
    let things = genre(name)?.things;
    let at = usize::try_from(seed.saturating_sub(1))? % things.len().max(1);
    let thing = things.get(at).context("a genre without things")?;
    Thing::from_str(thing, true).map_err(anyhow::Error::msg)
}

fn known_words() -> BTreeSet<&'static str> {
    settings()
        .iter()
        .flat_map(|it| it.when.clone())
        .chain(screens().iter().flat_map(|it| it.when.clone()))
        .collect()
}

fn asked(when: &[&str], has: &[String]) -> bool {
    when.is_empty() || when.iter().any(|it| has.iter().any(|own| own == it))
}

impl Plan {
    /// `more` is what this game has beside what its genre has; `-word` takes away.
    pub fn of(name: &str, screen: Screen, more: &[String], language: Language) -> Result<Self> {
        let genre = genre(name)?;
        let words = known_words();
        for word in more {
            let word = word.trim_start_matches('-');
            ensure!(
                words.contains(word),
                "{word} decides about no setting; use {}",
                words.iter().copied().collect::<Vec<_>>().join(", ")
            );
        }
        let by_screen: &[&str] = match screen {
            Screen::Wide => &["keys", "pad"],
            Screen::Tv => &["pad", "tv"],
            Screen::Phone | Screen::Sideways => &["touch", "phone"],
        };
        let has_stick = screen.is_touched() && genre.rows.iter().any(|row| row[0] == "stick");
        let without = |word: &str| more.iter().any(|it| it.strip_prefix('-') == Some(word));
        let has: BTreeSet<String> = genre
            .has
            .iter()
            .chain(by_screen)
            .copied()
            .chain(has_stick.then_some("touch-stick"))
            .map(str::to_owned)
            .chain(more.iter().filter(|it| !it.starts_with('-')).cloned())
            .filter(|it| !without(it))
            .collect();
        let has: Vec<String> = has.into_iter().collect();
        let all = elements();
        let tongue = usize::from(language == Language::Id);
        let elements = genre
            .rows
            .iter()
            // A button on the screen is for a finger; `-` stands for not there.
            .filter_map(|[id, wide, upright, when, marks]| {
                let place = match screen {
                    Screen::Wide | Screen::Tv => wide,
                    Screen::Phone => upright,
                    Screen::Sideways if *upright == "-" => upright,
                    Screen::Sideways if marks.contains("button") || *id == "stick" => upright,
                    // On a computer much stands at the bottom; here the thumbs are there.
                    Screen::Sideways if wide.starts_with('b') || *wide == "mr" => upright,
                    Screen::Sideways => wide,
                };
                (*place != "-").then_some((id, place, when, marks))
            })
            .map(|(id, place, when, marks)| {
                let known = all
                    .iter()
                    .find(|it| it.id == *id)
                    .with_context(|| format!("{id} is not in elements.txt"))?;
                let marked = |word: &str| marks.split(',').any(|it| it == word);
                Ok(Element {
                    id: known.id.to_owned(),
                    label: known.names[tongue].to_owned(),
                    place: (*place).to_owned(),
                    form: if marked("button") {
                        "button"
                    } else {
                        known.form
                    }
                    .to_owned(),
                    icon: known.icon.map(str::to_owned),
                    when: (*when).to_owned(),
                    size: ["large", "small"]
                        .iter()
                        .find(|it| marked(it))
                        .map(|it| (*it).to_owned()),
                    first: marked("first"),
                    bare: marked("bare"),
                    second: marked("second"),
                    low: marked("low").then_some(0.25),
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            genre: genre.names[0].to_owned(),
            screen,
            language,
            elements,
            settings: settings()
                .iter()
                .filter(|it| it.need != "nice" && asked(&it.when, &has))
                // Only the game knows its actions: a row for each is added by hand (guide: settings).
                .filter(|it| it.form != "keys")
                .map(|it| it.setting(tongue))
                .collect::<Result<_>>()?,
            screens: screens()
                .iter()
                .filter(|it| asked(&it.when, &has))
                .map(|it| it.id.to_owned())
                .collect(),
            has,
        })
    }

    pub fn read(text: &str) -> Result<Self> {
        serde_json::from_str(text).context("not a plan as `game-mcp hud <genre>` writes it")
    }

    /// Icons on buttons, in the colour of their words.
    pub fn keys(&self) -> Vec<&str> {
        let buttons = self.elements.iter().filter(|it| it.form == "button");
        let all: BTreeSet<&str> = buttons.filter_map(|it| it.icon.as_deref()).collect();
        all.into_iter().collect()
    }

    /// What its page to try is: in some games the screens are as much work as the HUD.
    pub fn kind(&self) -> Kind {
        KINDS
            .iter()
            .find(|(genre, _)| *genre == self.genre)
            .map_or(Kind::Plain, |(_, kind)| *kind)
    }

    /// The icons of its main buttons: they lie on another colour.
    pub fn mains(&self) -> Vec<&str> {
        let mains = self.elements.iter().filter(|it| it.first);
        mains.filter_map(|it| it.icon.as_deref()).collect()
    }

    /// Icons that its page needs, with those of the menus around.
    pub fn icons(&self) -> Vec<&str> {
        let shown = self.elements.iter().filter(|it| it.form != "button");
        let own = shown.filter_map(|it| it.icon.as_deref());
        let all: BTreeSet<&str> = own
            .chain(["pin", "arrow", "pause", "gear", "close"])
            .chain(self.kind().icons().iter().copied())
            .collect();
        all.into_iter().collect()
    }

    /// What a player would stumble over. Empty means nothing was found.
    pub fn findings(&self) -> Vec<String> {
        let mut found = Vec::new();
        let touched = self.screen.is_touched();
        let names = |all: &[&Element]| {
            let all: Vec<_> = all.iter().map(|it| it.id.as_str()).collect();
            all.join(", ")
        };
        let icons = icon_names();
        for it in &self.elements {
            if it.place != "world" && !PLACES.contains(&it.place.as_str()) {
                found.push(format!(
                    "{}: no place {}; use world or {}",
                    it.id,
                    it.place,
                    PLACES.join(", ")
                ));
            }
            if let Some(icon) = it.icon.as_deref().filter(|it| !icons.contains(it)) {
                found.push(format!(
                    "{}: no icon {icon}; `--list icons` shows them",
                    it.id
                ));
            }
            if it.place == "mc" && !MIDDLE.contains(&it.id.as_str()) {
                found.push(format!(
                    "{} lies in the middle, where the player looks: move it to an edge",
                    it.id
                ));
            }
            if it.form == "bar" && it.icon.is_none() {
                found.push(format!(
                    "{}: a bar without an icon is told by its colour alone",
                    it.id
                ));
            }
            if touched
                && it.form == "button"
                && !["bl", "br", "bc"].contains(&it.place.as_str())
                && it.size.as_deref() != Some("small")
            {
                found.push(format!(
                    "{} is a button away from the thumbs: to the bottom",
                    it.id
                ));
            }
        }
        let always: Vec<&Element> = self
            .elements
            .iter()
            .filter(|it| it.when == "always" && it.place != "world")
            .filter(|it| !["button", "stick", "board"].contains(&it.form.as_str()))
            .filter(|it| it.size.as_deref() != Some("small") && it.id != "crosshair")
            .collect();
        let most = if touched {
            MOST_ALWAYS_PHONE
        } else {
            MOST_ALWAYS
        };
        if always.len() > most {
            found.push(format!(
                "{} things are always there ({}); at most {most} are read while playing: `changed` for what matters only when it moves",
                always.len(), names(&always)
            ));
        }
        let buttons: Vec<&Element> = self
            .elements
            .iter()
            // A small one in a corner opens a menu; no thumb waits on it.
            .filter(|it| it.form == "button" && it.size.as_deref() != Some("small"))
            .collect();
        if touched && buttons.len() > MOST_BUTTONS {
            found.push(format!("{} buttons on a phone ({}); at most {MOST_BUTTONS}: show the rest only when they can be used", buttons.len(), names(&buttons)));
        }
        for place in PLACES {
            let here: Vec<&Element> = self
                .elements
                .iter()
                .filter(|it| {
                    it.place == place
                        && !["button", "stick"].contains(&it.form.as_str())
                        && it.when != "needed"
                })
                .collect();
            if here.len() > MOST_IN_ONE_PLACE {
                found.push(format!(
                    "{} things at {place} ({}): spread them",
                    here.len(),
                    names(&here)
                ));
            }
        }
        let mut signs: Vec<(&str, &str)> = self
            .elements
            .iter()
            .filter_map(|it| Some((it.icon.as_deref()?, it.id.as_str())))
            .collect();
        signs.sort_unstable();
        for pair in signs.windows(2) {
            if pair[0].0 == pair[1].0 {
                found.push(format!(
                    "{} and {} have one icon, {}: one sign, one meaning",
                    pair[0].1, pair[1].1, pair[0].0
                ));
            }
        }
        found.extend(self.missing());
        found
    }

    fn missing(&self) -> Vec<String> {
        let mut found: Vec<String> = settings()
            .iter()
            .filter(|it| it.need == "must" && asked(&it.when, &self.has))
            .filter(|it| !self.settings.iter().any(|own| own.id == it.id))
            // The rows for keys are made by hand: see `Plan::of`.
            .filter(|it| it.form != "keys")
            .map(|it| {
                let why = if it.when.is_empty() {
                    String::new()
                } else {
                    format!(
                        ", the game has {}",
                        it.when
                            .iter()
                            .filter(|word| self.has.iter().any(|own| own == *word))
                            .copied()
                            .collect::<Vec<_>>()
                            .join(" and ")
                    )
                };
                format!("no setting {}{why}: {}", it.id, it.how)
            })
            .collect();
        found.extend(
            ["pause", "settings"]
                .iter()
                .filter(|it| !self.screens.iter().any(|own| own == *it))
                .map(|it| format!("no screen {it}")),
        );
        if let Ok(genre) = genre(&self.genre) {
            let expected = genre.rows.iter().filter(|[id, wide, upright, when, _]| {
                let place = if self.screen.is_touched() {
                    upright
                } else {
                    wide
                };
                *when == "always" && *place != "-" && !self.elements.iter().any(|own| own.id == *id)
            });
            let ids: Vec<&str> = expected.map(|row| row[0]).collect();
            if !ids.is_empty() {
                found.push(format!(
                    "a player of {} looks for {}: shown in another way, or forgotten?",
                    self.genre,
                    ids.join(", ")
                ));
            }
        }
        found
    }

    /// To read before building: each thing with what goes wrong with it most often.
    pub fn told(&self) -> String {
        let mut text = format!(
            "{} on {}; it has {}\n\nOver the game:\n",
            self.genre,
            format!("{:?}", self.screen).to_lowercase(),
            self.has.join(", ")
        );
        let all = elements();
        for it in &self.elements {
            let mistake = all
                .iter()
                .find(|known| known.id == it.id)
                .map_or("", |known| known.mistake);
            let _ = writeln!(
                text,
                "  {} {} ({}, {}): {mistake}",
                it.place, it.id, it.form, it.when
            );
        }
        text += "\nSettings:\n";
        let known = settings();
        let mut group = "";
        for it in &self.settings {
            if it.group != group {
                group = &it.group;
                let _ = write!(
                    text,
                    "{}  {group}: ",
                    if text.ends_with(":\n") { "" } else { "\n" }
                );
            } else {
                text += ", ";
            }
            let must = known
                .iter()
                .any(|one| one.id == it.id && one.need == "must");
            let _ = write!(text, "{}{}", it.id, if must { "*" } else { "" });
        }
        text += "\n  (* a player cannot do without it)\n\nScreens around it:\n";
        for it in screens()
            .iter()
            .filter(|it| self.screens.iter().any(|own| own == it.id))
        {
            let _ = writeln!(text, "  {}: {}. Not: {}", it.id, it.holds, it.mistake);
        }
        text
    }
}

const PLACES: [&str; 9] = ["tl", "tc", "tr", "ml", "mc", "mr", "bl", "bc", "br"];

impl Option_ {
    fn setting(&self, tongue: usize) -> Result<Setting> {
        let mut parts = self.form.splitn(2, ' ');
        let (form, rest) = (
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
        );
        let numbers: Vec<f32> = if form == "slider" {
            rest.split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()?
        } else {
            vec![]
        };
        let options: Vec<String> = if form == "choice" {
            rest.split(',').map(|it| it.trim().to_owned()).collect()
        } else {
            vec![]
        };
        let value = match form {
            "switch" => (self.value == "on").into(),
            "slider" => serde_json::from_str(self.value)?,
            "choice" => self.value.into(),
            "keys" => serde_json::json!([]),
            _ => serde_json::Value::Null,
        };
        Ok(Setting {
            id: self.id.to_owned(),
            group: self.groups[tongue].to_owned(),
            name: self.names[tongue].to_owned(),
            about: self.abouts[tongue].to_owned(),
            form: form.to_owned(),
            value,
            from: numbers.first().copied(),
            to: numbers.get(1).copied(),
            step: numbers.get(2).copied(),
            options,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY: [Screen; 4] = [Screen::Wide, Screen::Phone, Screen::Sideways, Screen::Tv];

    fn plan(genre: &str, screen: Screen) -> Plan {
        Plan::of(genre, screen, &[], Language::En).unwrap()
    }

    #[test]
    fn every_line_is_whole() {
        let icons = icon_names();
        let all = elements();
        let ids: BTreeSet<_> = all.iter().map(|it| it.id).collect();
        assert_eq!(ids.len(), all.len(), "an element stands there twice");
        for it in &all {
            assert!(it.icon.is_none_or(|icon| icons.contains(&icon)), "{it}");
            assert!(
                !it.tells.is_empty() && !it.mistake.is_empty() && !it.seen_in.is_empty(),
                "{it}"
            );
        }
        let options = settings();
        let ids: BTreeSet<_> = options.iter().map(|it| it.id).collect();
        assert_eq!(ids.len(), options.len(), "a setting stands there twice");
        for it in &options {
            assert!(["must", "should", "nice"].contains(&it.need), "{it}");
            let made = it.setting(0).unwrap();
            match made.form.as_str() {
                "slider" => {
                    let (now, from, to) = (
                        made.value.as_f64().unwrap(),
                        made.from.unwrap(),
                        made.to.unwrap(),
                    );
                    assert!(
                        (f64::from(from)..=f64::from(to)).contains(&now) && made.step.is_some(),
                        "{it}"
                    );
                }
                "choice" => assert!(made.options.iter().any(|one| made.value == *one), "{it}"),
                form => assert!(["switch", "keys", "action"].contains(&form), "{it}"),
            }
        }
        for way in ways() {
            assert!(!way.seen_in.is_empty(), "{way}");
            for value in &way.values {
                assert!(
                    all.iter().any(|it| it.id == *value),
                    "{value} is no element"
                );
            }
        }
    }

    #[test]
    fn the_plan_of_every_genre_passes_its_own_check_on_every_screen() {
        let (mut used, mut wrong) = (BTreeSet::new(), Vec::new());
        for genre in genres() {
            for screen in EVERY {
                let plan = plan(genre.names[0], screen);
                let named = |it| format!("{} on {screen:?}: {it}", genre.names[0]);
                wrong.extend(plan.findings().into_iter().map(named));
                assert!(plan.elements.len() >= 3, "{} on {screen:?}", genre.names[0]);
                used.extend(plan.elements.into_iter().map(|it| it.id));
            }
            for thing in &genre.things {
                assert!(Thing::from_str(thing, true).is_ok(), "{thing}");
            }
        }
        assert_eq!(wrong, [""; 0]);
        assert!(used.len() > 90, "{} elements are used", used.len());
    }

    #[test]
    fn what_is_in_the_game_decides_about_its_settings() {
        let ids = |plan: &Plan| {
            plan.settings
                .iter()
                .map(|it| it.id.clone())
                .collect::<Vec<_>>()
        };
        let has = |more: &[&str]| {
            let more: Vec<String> = more.iter().map(|it| (*it).to_owned()).collect();
            ids(&Plan::of("match 3", Screen::Phone, &more, Language::Id).unwrap())
        };
        assert!(has(&[]).contains(&"restore".to_owned()));
        assert!(!has(&["-shop"]).contains(&"restore".to_owned()));
        assert!(!has(&[]).contains(&"subtitles".to_owned()));
        assert!(has(&["speech"]).contains(&"subtitles".to_owned()));
        assert!(
            Plan::of(
                "match 3",
                Screen::Phone,
                &["sppech".to_owned()],
                Language::En
            )
            .is_err()
        );
        assert!(Plan::of("golf with dragons", Screen::Phone, &[], Language::En).is_err());
        assert_eq!(plan("Tower-Defence", Screen::Wide).genre, "tower defense");
    }

    #[test]
    fn a_plan_with_mistakes_is_told_what_they_are() {
        let mut plan = plan("fighting", Screen::Phone);
        plan.settings
            .retain(|it| it.id != "shake" && it.id != "volume");
        plan.elements.retain(|it| it.id != "time");
        let change = |plan: &mut Plan, id: &str, change: fn(&mut Element)| {
            change(plan.elements.iter_mut().find(|it| it.id == id).unwrap());
        };
        change(&mut plan, "attack", |it| it.place = "tr".to_owned());
        change(&mut plan, "combo", |it| it.place = "mc".to_owned());
        change(&mut plan, "health", |it| it.icon = None);
        change(&mut plan, "super", |it| it.icon = Some("shield".to_owned()));
        let told = plan.findings().join("\n");
        for part in [
            "no setting shake, the game has shake",
            "no setting volume:",
            "attack is a button away from the thumbs",
            "combo lies in the middle",
            "health: a bar without an icon",
            "have one icon, shield",
            "looks for time",
        ] {
            assert!(told.contains(part), "{part} missing from:\n{told}");
        }
        let text = serde_json::to_string(&plan).unwrap();
        assert_eq!(Plan::read(&text).unwrap(), plan);
        assert!(Plan::read("{}").is_err());
    }
}
