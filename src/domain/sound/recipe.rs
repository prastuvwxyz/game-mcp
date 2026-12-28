//! What a person or an agent writes down.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

pub(super) const MOST_SECONDS: f32 = 10.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    /// A name for each thing, and its recordings next to the recipe: a file, several, or a name with a star, `takes/spark-*.wav`.
    /// Each version takes the next one.
    #[serde(default)]
    pub things: BTreeMap<String, Files>,
    pub sounds: BTreeMap<String, Sound>,
    /// Another number gives other versions.
    #[serde(default)]
    pub seed: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Files {
    One(String),
    Many(Vec<String>),
}

impl Files {
    pub fn all(&self) -> &[String] {
        match self {
            Self::One(file) => std::slice::from_ref(file),
            Self::Many(files) => files,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sound {
    pub layers: Vec<Layer>,
    /// A frequent sound needs 3 to 5.
    #[serde(default = "once")]
    pub versions: u32,
    /// 0 to 1: how hard it is pressed together. Louder and rougher.
    #[serde(default)]
    pub push: f32,
    pub inside: Option<Inside>,
    pub room: Option<Room>,
    /// How loud it is to the ear, in dB below full, instead of by its highest moment: makes all versions alike.
    /// Steps -22, voices -18, wind and rain -26.
    pub level: Option<f32>,
    /// How loud it is next to the others: a step is 0.3 of a blow.
    #[serde(default = "one")]
    pub loud: f32,
}

/// The place it happens in.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Room {
    /// Seconds until it is quiet: 0.3 a hut, 1 a hall, 3 a cave.
    pub long: f32,
    #[serde(default = "third")]
    pub loud: f32,
}

/// It sounds as if it happened inside a thing, instead of in a room.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inside {
    pub from: String,
    #[serde(default = "one")]
    pub size: f32,
    #[serde(default = "third")]
    pub loud: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Way {
    /// Hit it: its own tones, and nothing of the recording itself.
    Strike,
    /// Drag something over it: from a whoosh to a groan.
    Rub,
    /// The recording as it is.
    Play,
    /// Noise through an opening: wind, a swing, the roar of fire.
    Air,
    /// Many tiny breaks: embers, ice, gravel, sparks.
    Crackle,
    /// Bubbles in water.
    Bubble,
    /// The ring of magic; lightning when it wobbles.
    Glow,
}

impl Way {
    /// It needs no recording.
    pub(super) fn is_made(self) -> bool {
        !matches!(self, Self::Strike | Self::Rub | Self::Play)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub way: Way,
    #[serde(default)]
    pub from: String,
    /// For what is made: the height in hertz, and where it slides to.
    #[serde(default = "middle")]
    pub tone: f32,
    pub to: Option<f32>,
    /// 0 is one clear tone, 1 a wide noise.
    #[serde(default = "half")]
    pub wide: f32,
    /// How much it flickers.
    #[serde(default)]
    pub flutter: f32,
    /// For `glow`: how far it jumps about, in octaves by two.
    #[serde(default)]
    pub wobble: f32,
    /// For `glow`: 2 is sweet, 1.41 or 2.76 metal, 0.5 dark.
    #[serde(default = "two")]
    pub ratio: f32,
    /// For `crackle` and `bubble`: how many in a second.
    #[serde(default = "many")]
    pub density: f32,
    /// The second it begins.
    #[serde(default)]
    pub at: f32,
    /// The second at which it is loudest, instead of `at`: puts the blows of several recordings on one moment.
    pub lands: Option<f32>,
    /// The second at which it becomes loud, instead of `lands`: for a low thud, which is loudest only later and would
    /// begin before the crack it belongs to.
    pub hits: Option<f32>,
    /// Seconds. A strike ends by itself when this is missing.
    pub long: Option<f32>,
    #[serde(default = "one")]
    pub loud: f32,
    /// 2 is a thing twice as large: deeper, and it rings longer.
    #[serde(default = "one")]
    pub size: f32,
    /// 0 rings freely, 1 is a hand on it.
    #[serde(default)]
    pub damp: f32,
    /// 0 a soft mallet, 1 a hammer.
    #[serde(default = "half")]
    pub hard: f32,
    /// Semitones it slides by, from its beginning to its end.
    #[serde(default)]
    pub bend: f32,
    /// For `rub`: where it is loudest, as a share of its length.
    #[serde(default = "half")]
    pub swell: f32,
    /// For `play`: the second of the recording to begin with.
    #[serde(default)]
    pub start: f32,
    #[serde(default)]
    pub backwards: bool,
    /// Again and again: a thing that bounces.
    #[serde(default = "once")]
    pub count: u32,
    #[serde(default = "tenth")]
    pub gap: f32,
    /// Each gap is this much of the one before: 0.8 gets quicker.
    #[serde(default = "one")]
    pub faster: f32,
    /// Each blow is this loud, compared with the one before.
    #[serde(default = "most")]
    pub less: f32,
}

fn middle() -> f32 {
    1000.0
}
fn two() -> f32 {
    2.0
}
fn many() -> f32 {
    60.0
}
fn once() -> u32 {
    1
}
fn one() -> f32 {
    1.0
}
fn half() -> f32 {
    0.5
}
fn third() -> f32 {
    0.3
}
fn tenth() -> f32 {
    0.1
}
fn most() -> f32 {
    0.85
}

impl Recipe {
    pub fn read(text: &str) -> Result<Self> {
        let recipe: Self = serde_json::from_str(text)?;
        ensure!(!recipe.sounds.is_empty(), "the recipe has no sounds");
        if let Some((name, _)) = recipe.things.iter().find(|(_, it)| it.all().is_empty()) {
            anyhow::bail!("`{name}` in `things` has no file");
        }
        let mut names = std::collections::BTreeSet::new();
        for (name, sound) in &recipe.sounds {
            // On a Mac and on Windows `Hit` and `hit` are the same file.
            ensure!(
                names.insert(name.to_ascii_lowercase()),
                "two sounds are called `{name}`"
            );
            ensure!(
                !name.is_empty()
                    && name
                        .chars()
                        .all(|it| it.is_ascii_alphanumeric() || "-_".contains(it)),
                "the name of a sound becomes a file, so only letters, digits, - and _: `{name}`"
            );
            sound
                .check(&recipe.things)
                .with_context(|| format!("sound `{name}`"))?;
        }
        Ok(recipe)
    }
}

impl Sound {
    /// Which recordings one version is made of: the thing, and which of its recordings. `counts`: how many each has.
    pub fn recordings<'a>(
        &'a self,
        counts: &BTreeMap<String, usize>,
        version: u32,
    ) -> Vec<(&'a str, usize)> {
        let layers = self
            .layers
            .iter()
            .enumerate()
            .filter(|(_, layer)| !layer.way.is_made())
            .map(|(place, layer)| (layer.from.as_str(), place));
        let inside = self.inside.iter().map(|it| (it.from.as_str(), 0));
        layers
            .chain(inside)
            .filter_map(|(name, place)| {
                let count = counts.get(name).copied().filter(|&it| it > 0)?;
                Some((name, turn(count, version, place)))
            })
            .collect()
    }

    fn check(&self, things: &BTreeMap<String, Files>) -> Result<()> {
        ensure!(
            (1..=20).contains(&self.layers.len()),
            "needs 1 to 20 layers"
        );
        ensure!(
            (1..=64).contains(&self.versions),
            "versions must be 1 to 64"
        );
        within("push", self.push, 0.0, 1.0)?;
        within("loud", self.loud, 0.0, 1.0)?;
        within("level", self.level.unwrap_or(-20.0), -60.0, -6.0)?;
        if let Some(room) = &self.room {
            within("long", room.long, 0.05, 6.0)?;
            within("loud", room.loud, 0.0, 2.0)?;
        }
        let known = |from: &str| things.contains_key(from);
        if let Some(inside) = &self.inside {
            ensure!(known(&inside.from), "`things` has no `{}`", inside.from);
            within("size", inside.size, 0.1, 10.0)?;
            within("loud", inside.loud, 0.0, 4.0)?;
        }
        // A loop, not a fold: the first mistake ends it.
        for (i, layer) in self.layers.iter().enumerate() {
            if !layer.way.is_made() {
                ensure!(
                    !layer.from.is_empty(),
                    "needs `from`, the name of a recording"
                );
                ensure!(known(&layer.from), "`things` has no `{}`", layer.from);
            }
            layer.check().with_context(|| format!("layer {}", i + 1))?;
        }
        Ok(())
    }
}

/// Each version takes the next recording. When all were used, every layer starts one further on, so that two
/// layers do not meet in the same pairs again.
pub(super) fn turn(count: usize, version: u32, place: usize) -> usize {
    let turn = version.saturating_sub(1) as usize;
    (turn + turn / count * place) % count
}

impl Layer {
    fn check(&self) -> Result<()> {
        within("at", self.at, 0.0, MOST_SECONDS)?;
        within("lands", self.lands.unwrap_or(0.0), 0.0, MOST_SECONDS)?;
        within("hits", self.hits.unwrap_or(0.0), 0.0, MOST_SECONDS)?;
        ensure!(
            self.lands.is_none() || self.hits.is_none(),
            "`lands` or `hits`, not both"
        );
        within("tone", self.tone, 20.0, 18_000.0)?;
        within("to", self.to.unwrap_or(self.tone), 20.0, 18_000.0)?;
        within("wide", self.wide, 0.0, 1.0)?;
        within("flutter", self.flutter, 0.0, 1.0)?;
        within("wobble", self.wobble, 0.0, 1.0)?;
        within("ratio", self.ratio, 0.1, 12.0)?;
        within("density", self.density, 1.0, 5000.0)?;
        within("long", self.long.unwrap_or(1.0), 0.005, MOST_SECONDS)?;
        within("loud", self.loud, 0.0, 4.0)?;
        within("size", self.size, 0.05, 20.0)?;
        within("damp", self.damp, 0.0, 1.0)?;
        within("hard", self.hard, 0.0, 1.0)?;
        within("bend", self.bend, -48.0, 48.0)?;
        within("swell", self.swell, 0.0, 1.0)?;
        within("start", self.start, 0.0, 60.0)?;
        within("gap", self.gap, 0.005, 2.0)?;
        within("faster", self.faster, 0.3, 2.0)?;
        within("less", self.less, 0.0, 1.5)?;
        ensure!((1..=64).contains(&self.count), "count must be 1 to 64");
        ensure!(
            self.begins().last().unwrap_or(0.0) <= MOST_SECONDS,
            "goes on for more than {MOST_SECONDS} seconds"
        );
        Ok(())
    }

    /// The second of each blow.
    pub(super) fn begins(&self) -> impl Iterator<Item = f32> {
        let faster = self.faster;
        std::iter::successors(Some((self.at, self.gap)), move |(at, gap)| {
            Some((at + gap, gap * faster))
        })
        .take(self.count as usize)
        .map(|(at, _)| at)
    }
}

fn within(name: &str, value: f32, low: f32, high: f32) -> Result<()> {
    ensure!(
        (low..=high).contains(&value),
        "`{name}` must be from {low} to {high}, not {value}"
    );
    Ok(())
}
