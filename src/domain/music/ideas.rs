//! Directions for the music of a game, far apart from each other, each with a beginning that already sounds.
//!
//! Whoever writes music without a direction writes the same: C major, four chords, a scale up and down. So styles are
//! dealt by what the game feels like, the next one as far as can be from those before, and one from another world.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

#[cfg(test)]
use super::song::Song;
use super::{song::Hall, theory::moved};
use crate::domain::random::{Dice, mix};

const STYLES: &str = include_str!("styles.json");
pub const MOST: usize = 8;

/// Words for a feeling, as people use them when they tell of a game.
const FEELS: [(&str, &[&str]); 10] = [
    (
        "calm",
        &[
            "calm", "cosy", "cozy", "relax", "farm", "fish", "garden", "idle", "zen", "sleep",
            "tea", "santai", "tenang",
        ],
    ),
    (
        "cheerful",
        &[
            "cosy", "cozy", "cheer", "happy", "fun", "casual", "party", "kid", "cute", "cook",
            "shop", "ceria", "lucu",
        ],
    ),
    (
        "sad",
        &["sad", "loss", "lonely", "memory", "farewell", "sedih"],
    ),
    (
        "dark",
        &[
            "dark", "night", "crime", "noir", "dungeon", "vampire", "cyber", "gelap", "malam",
        ],
    ),
    (
        "frightening",
        &[
            "horror", "ghost", "haunt", "fear", "scary", "monster", "zombie", "hide", "horor",
            "hantu", "takut",
        ],
    ),
    (
        "tense",
        &[
            "tense", "stealth", "sneak", "spy", "heist", "duel", "survival", "escape", "danger",
            "tegang", "bahaya",
        ],
    ),
    (
        "heroic",
        &[
            "hero", "epic", "war", "battle", "knight", "boss", "moba", "arena", "quest", "rpg",
            "perang",
        ],
    ),
    (
        "fast",
        &[
            "fast", "race", "racing", "chase", "shoot", "action", "runner", "arcade", "cepat",
            "balap",
        ],
    ),
    (
        "strange",
        &[
            "strange", "dream", "puzzle", "alien", "space", "surreal", "robot", "aneh", "mimpi",
        ],
    ),
    (
        "elegant",
        &[
            "elegant", "chess", "card", "court", "castle", "city", "museum", "fashion", "anggun",
        ],
    ),
];

/// Who wants the first is not served with the others.
const AGAINST: [(&str, &[&str]); 6] = [
    ("calm", &["tense", "frightening", "fast"]),
    ("cheerful", &["sad", "dark", "frightening"]),
    ("sad", &["cheerful", "fast"]),
    ("frightening", &["cheerful", "heroic"]),
    ("heroic", &["calm"]),
    ("elegant", &["frightening"]),
];

/// Rhythms of a tune in one bar: `N` is a new note. By beats in a bar, and for a slow song.
const FOUR: [&str; 6] = [
    "N . . N N - N .",
    ". N N - N - - .",
    "N N . N . N - -",
    ". . N - N - N -",
    "N - - N - - N -",
    "N - . N . N N .",
];
const SLOW: [&str; 4] = [
    "N - - - - - N -",
    ". . N - - - N -",
    "N - - - N - - -",
    ". . . . N - N -",
];
const THREE: [&str; 4] = ["N - - N N -", "N N N - N -", ". N N N - -", "N - N - - N"];
const FOUR_ENDS: [&str; 3] = ["N - - - - . . .", "N - - . . . . .", "- - N - - - . ."];
const THREE_ENDS: [&str; 2] = ["N - - - . .", "N - - . . ."];

#[derive(Debug, Deserialize)]
struct Style {
    name: String,
    feels: Vec<String>,
    family: String,
    bpm: [f32; 2],
    #[serde(default = "four")]
    beats: u32,
    swing: Option<f32>,
    swings: Option<u32>,
    level: Option<f32>,
    scales: Vec<String>,
    /// As if the key began on C.
    chords: Vec<String>,
    room: Hall,
    players: BTreeMap<String, Value>,
    play: BTreeMap<String, String>,
    layers: BTreeMap<String, Vec<String>>,
    /// Who plays the tune.
    tune: String,
    about: String,
    avoid: String,
}

fn four() -> u32 {
    4
}

static ALL: LazyLock<Vec<Style>> =
    LazyLock::new(|| serde_json::from_str(STYLES).expect("the styles are ours, and tested"));

/// One direction.
#[derive(Debug, Clone, PartialEq)]
pub struct Idea {
    pub name: &'static str,
    pub about: &'static str,
    pub avoid: &'static str,
    /// From another world than the game: the one nobody expects.
    pub is_odd: bool,
    /// Folders of recordings, by the names of `kit/music/instruments.sh`.
    pub needs: Vec<String>,
    /// A recipe with one part, to be changed and continued.
    pub start: String,
}

impl Idea {
    /// Its name as that of a file, without an ending.
    pub fn file(&self) -> String {
        self.name.replace(' ', "-")
    }
}

/// The names of the feelings, for `--feel`.
pub fn feels() -> impl Iterator<Item = &'static str> {
    FEELS.iter().map(|it| it.0)
}

/// The names of the styles, for `--style`.
pub fn styles() -> impl Iterator<Item = &'static str> {
    ALL.iter().map(|it| it.name.as_str())
}

/// What a game feels like, from the words about it.
fn felt(about: &str) -> Vec<&'static str> {
    let about = about.to_lowercase();
    let told = about
        .split(|sign: char| !sign.is_alphanumeric())
        .collect::<Vec<_>>();
    // `fish` is in `fishing`, but there is no war in `warm` and no night in `knight`.
    let is_told = |word: &str| {
        told.iter()
            .filter_map(|it| it.strip_prefix(word))
            .any(|rest| word.len() > 3 || ["", "s"].contains(&rest))
    };
    FEELS
        .iter()
        .filter(|(_, words)| words.iter().any(|it| is_told(it)))
        .map(|it| it.0)
        .collect()
}

/// `many` directions for a game. Every third one is from another world. The same seed gives the same.
/// `folder` is where the recordings are, seen from the recipe.
pub fn ideas(
    about: &str,
    feels: &[String],
    many: usize,
    folder: &str,
    seed: u64,
) -> Result<Vec<Idea>> {
    ensure!((1..=MOST).contains(&many), "many must be 1 to {MOST}");
    let wanted = if feels.is_empty() {
        felt(about)
    } else {
        feels
            .iter()
            .map(|it| {
                let known = FEELS.iter().find(|known| known.0 == it).map(|it| it.0);
                known.with_context(|| {
                    let all = self::feels().collect::<Vec<_>>().join(", ");
                    format!("there is no feeling `{it}`. There are: {all}")
                })
            })
            .collect::<Result<Vec<_>>>()?
    };
    let mut dice = Dice::new(
        seed,
        about.bytes().fold(3, |sum, it| mix(sum ^ u64::from(it))),
    );
    let fits = |it: &Style| {
        let same = it.feels.iter().filter(|it| wanted.contains(&it.as_str()));
        same.count()
    };
    let clashes = |it: &Style| {
        let against = AGAINST.iter().filter(|it| wanted.contains(&it.0));
        let against = against.flat_map(|it| it.1).collect::<BTreeSet<_>>();
        let known = it.feels.iter().filter(|it| against.contains(&it.as_str()));
        known.count()
    };
    let mut dealt = Vec::<(&Style, bool)>::new();
    // A loop, not a map: each choice looks at those before it.
    for place in 0..many {
        let is_odd = place % 3 == 2 && !wanted.is_empty();
        let best = ALL
            .iter()
            .filter(|it| !dealt.iter().any(|other| other.0.name == it.name))
            .filter(|it| wanted.is_empty() || (fits(it) == 0) == is_odd)
            .map(|it| {
                let far = dealt
                    .iter()
                    .map(|other| apart(it, other.0))
                    .fold(3.0, f32::min);
                let clash = if is_odd { 0 } else { clashes(it) };
                let fit = fits(it) as f32 - 3.0 * clash as f32;
                (far + fit + dice.between(0.0, 1.5), it)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        // All that fit may be dealt already.
        dealt.extend(best.map(|it| (it.1, is_odd)));
    }
    let folder = beside(folder);
    let ideas = dealt
        .into_iter()
        .map(|(style, is_odd)| style.idea(is_odd, &folder, seed));
    Ok(ideas.collect())
}

/// One style by its name, in another key, speed and tune with each seed.
pub fn idea(name: &str, folder: &str, seed: u64) -> Result<Idea> {
    let style = ALL.iter().find(|it| it.name == name).with_context(|| {
        let all = styles().collect::<Vec<_>>().join(", ");
        format!("there is no style `{name}`. There are: {all}")
    })?;
    Ok(style.idea(false, &beside(folder), seed))
}

/// As the beginning of a name: `music/` for `music`.
fn beside(folder: &str) -> String {
    match folder.trim_end_matches('/') {
        "" | "." => String::new(),
        it => format!("{it}/"),
    }
}

/// How different two styles feel.
fn apart(a: &Style, b: &Style) -> f32 {
    let speed = (a.bpm[0] / b.bpm[0]).log2().abs().min(1.0);
    let family = f32::from(a.family != b.family);
    let beats = f32::from(a.beats != b.beats);
    let scale = f32::from(a.scales[0] != b.scales[0]);
    1.5 * family + speed + 0.5 * beats + 0.5 * scale
}

fn one<'a, T: ?Sized>(from: &[&'a T], dice: &mut Dice) -> &'a T {
    from[dice.below(from.len())]
}

impl Style {
    fn idea(&'static self, is_odd: bool, folder: &str, seed: u64) -> Idea {
        // Its name counts, or all styles would get the same key.
        let name = self
            .name
            .bytes()
            .fold(7, |sum, it| mix(sum ^ u64::from(it)));
        let dice = &mut Dice::new(seed, name);
        Idea {
            name: &self.name,
            about: &self.about,
            avoid: &self.avoid,
            is_odd,
            needs: self.needs(),
            start: self.start(folder, dice),
        }
    }

    fn needs(&self) -> Vec<String> {
        let from = self
            .players
            .values()
            .filter_map(|it| it.get("from")?.as_str());
        let folders = from.filter_map(|it| it.split('/').next());
        folders
            .map(str::to_owned)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// The recipe as text, a line for each player: it is read and changed by hand.
    fn start(&self, folder: &str, dice: &mut Dice) -> String {
        let up = dice.below(12) as i32;
        let key = moved("C", up);
        let scale = &self.scales[dice.below(self.scales.len())];
        let bpm = dice.between(self.bpm[0], self.bpm[1]).round();
        let chords = &self.chords[dice.below(self.chords.len())];
        let chords = chords
            .split(' ')
            .map(|it| moved(it, up))
            .collect::<Vec<_>>()
            .join(" ");
        let tune = tune(self.beats, bpm < 70.0, dice);
        let mut head = format!(
            "\"bpm\": {bpm}, \"beats\": {}, \"key\": \"{key} {scale}\"",
            self.beats
        );
        for (name, value) in [
            ("swing", self.swing),
            ("swings", self.swings.map(|it| it as f32)),
            ("level", self.level),
        ] {
            head += &value.map_or(String::new(), |it| format!(", \"{name}\": {it}"));
        }
        let lines = |all: Vec<String>, deep: &str| all.join(&format!(",\n{deep}"));
        let players = self.players.iter().map(|(name, it)| {
            let mut it = it.clone();
            if let Some(from) = it.get_mut("from") {
                *from = format!("{folder}{}", from.as_str().unwrap_or_default()).into();
            }
            format!("\"{name}\": {it}")
        });
        let layers = self
            .layers
            .iter()
            .map(|(name, it)| format!("\"{name}\": {}", list(it)));
        let play = self
            .play
            .iter()
            .map(|(name, it)| (name, it.as_str()))
            .chain([(&self.tune, tune.as_str())])
            .map(|(name, it)| format!("\"{name}\": \"{it}\""));
        let chords = if chords.is_empty() {
            String::new()
        } else {
            format!(" \"chords\": \"{chords}\",")
        };
        format!(
            "{{ {head},\n  \"room\": {{ \"long\": {}, \"dark\": {} }}, \"order\": [\"start\"],\n  \"players\": {{\n    {} }},\n  \"layers\": {{ {} }},\n  \"parts\": {{\n    \"start\": {{ \"bars\": 8,{chords} \"play\": {{\n      {} }} }} }} }}\n",
            self.room.long,
            self.room.dark,
            lines(players.collect(), "    "),
            layers.collect::<Vec<_>>().join(", "),
            lines(play.collect(), "      "),
        )
    }
}

fn list(names: &[String]) -> String {
    let all = names.iter().map(|it| format!("\"{it}\""));
    format!("[{}]", all.collect::<Vec<_>>().join(", "))
}

/// A question of two bars and its answer: the same rhythm, another end. In degrees, so that it follows the chords.
fn tune(beats: u32, is_slow: bool, dice: &mut Dice) -> String {
    let (rhythms, ends): (&[&str], &[&str]) = match beats {
        3 => (&THREE, &THREE_ENDS),
        _ if is_slow => (&SLOW, &FOUR_ENDS),
        _ => (&FOUR, &FOUR_ENDS),
    };
    let rhythm = one(rhythms, dice);
    let count = rhythm.matches('N').count();
    // It begins anywhere but at home, goes by steps, and jumps once.
    let mut notes = vec![[3, 5, 6, 7, 9][dice.below(5)]];
    let jump = 1 + dice.below(count.max(2) - 1);
    for i in 1..=count {
        let last = notes[i - 1];
        let step = if i == jump {
            [4, 5, -4][dice.below(3)]
        } else {
            [1, 2, -1, -2][dice.below(4)]
        };
        let next = last + step;
        notes.push(if (2..=12).contains(&next) {
            next
        } else {
            last - step
        });
    }
    let bar = |rhythm: &str, notes: &mut dyn Iterator<Item = i32>| {
        let signs = rhythm.split(' ').map(|it| match it {
            "N" => notes.next().unwrap_or(5).to_string(),
            _ => it.to_owned(),
        });
        signs.collect::<Vec<_>>().join(" ")
    };
    let (first, last) = (notes[..count].to_vec(), notes[count]);
    let (open, close) = (one(ends, dice), one(ends, dice));
    let home = [1, 3, 5][dice.below(3)] + if last > 6 { 7 } else { 0 };
    [
        bar(rhythm, &mut first.iter().copied()),
        bar(open, &mut std::iter::once(last)),
        bar(rhythm, &mut first.iter().copied()),
        bar(close, &mut std::iter::once(home)),
    ]
    .join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_gives_a_recipe_that_can_be_played() {
        for name in styles() {
            for seed in 0..12 {
                let idea = idea(name, "takes", seed).unwrap();
                let song = Song::read(&idea.start)
                    .unwrap_or_else(|error| panic!("{name} {seed}: {error:#}\n{}", idea.start));
                let script = include_str!("../../../kit/music/instruments.sh");
                for it in &idea.needs {
                    assert!(
                        script.contains(&format!("\n{it}|")),
                        "{name}: nobody can get {it}"
                    );
                    assert!(
                        idea.start.contains(&format!("\"takes/{it}")),
                        "{name}: {it}"
                    );
                }
                let part = song.part("start").unwrap();
                for player in part.players() {
                    let events = song.events(&part, player).unwrap();
                    assert!(!events.is_empty(), "{name}: {player} plays nothing");
                }
                let all = song.all_layers();
                assert!(
                    all.keys()
                        .all(|it| ["low", "drums", "chords", "tune"].contains(it)),
                    "{name}: {all:?}"
                );
            }
        }
    }

    #[test]
    fn two_fit_the_game_and_the_third_does_not() {
        for seed in 0..20 {
            let dealt = ideas("a cosy fishing game", &[], 3, "", seed).unwrap();
            let fits = |it: &Idea| {
                let style = ALL.iter().find(|style| style.name == it.name).unwrap();
                style.feels.contains(&"calm".to_owned())
            };
            assert_eq!(
                dealt.iter().map(fits).collect::<Vec<_>>(),
                [true, true, false]
            );
            assert_eq!(
                dealt.iter().map(|it| it.is_odd).collect::<Vec<_>>(),
                [false, false, true]
            );
        }
    }

    #[test]
    fn a_feeling_is_a_word_and_not_some_letters() {
        assert_eq!(felt("a warm team of knights"), ["heroic"]);
        assert_eq!(felt("Fishing, by night"), ["calm", "dark"]);
        assert_eq!(felt("the wars"), ["heroic"]);
    }

    #[test]
    fn nobody_mourns_in_a_cosy_game() {
        for seed in 0..30 {
            for it in ideas("a cosy fishing game", &[], 3, "", seed).unwrap() {
                let sad = ["lament", "night jazz", "held breath", "desert duel"];
                assert!(it.is_odd || !sad.contains(&it.name), "{seed}: {}", it.name);
            }
        }
    }

    #[test]
    fn another_seed_gives_others_and_the_same_seed_the_same() {
        let names = |seed| {
            let all = ideas("hide from a ghost", &[], 3, "", seed).unwrap();
            all.iter().map(|it| it.name).collect::<Vec<_>>()
        };
        assert_eq!(names(4), names(4));
        assert!((0..20).map(names).collect::<BTreeSet<_>>().len() > 6);
        let starts = (0..8).map(|seed| idea("dub", "", seed).unwrap().start);
        assert_eq!(starts.collect::<BTreeSet<_>>().len(), 8);
    }

    #[test]
    fn more_than_there_are_is_no_trouble_and_wrong_names_are_told() {
        assert_eq!(ideas("", &[], MOST, "", 1).unwrap().len(), MOST);
        let error = ideas("", &["blue".to_owned()], 3, "", 1)
            .unwrap_err()
            .to_string();
        assert!(error.contains("frightening"), "{error}");
        assert!(
            idea("polka", "", 1)
                .unwrap_err()
                .to_string()
                .contains("dub")
        );
    }
}
