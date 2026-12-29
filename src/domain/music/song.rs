//! What a person or an agent writes down: who plays, and what, bar by bar.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use super::theory::{Chord, Key, Pitch, note};
use crate::domain::sound::Files;

/// Shown when a recipe cannot be read: whoever writes one sees at once what goes where.
const EXAMPLE: &str = r#"{ "bpm": 96, "key": "D minor", "room": { "long": 1.5, "dark": 0.5 }, "order": ["walk", "fight"],
  "players": {
    "bass":  { "from": "cellos-pizz", "range": ["D2", "D4"], "loud": -4, "late": 8 },
    "pad":   { "synth": { "wave": "saw", "voices": 5, "dark": 900 }, "range": ["D3", "D5"], "loud": -12, "room": 0.4 },
    "drum":  { "from": "frame-drum/*.wav", "loud": -8, "rings": true, "pan": 0.2 } },
  "layers": { "low": ["bass"], "chords": ["pad"], "drums": ["drum"] },
  "parts": {
    "walk":  { "bars": 8, "chords": "Dm | Bb | F | C", "play": { "bass": "1 . 5 . | 1 . 3 5", "pad": "c - - -", "drum": "x... ..g. | x... .xg." } },
    "fight": { "like": "walk", "loud": 3, "play": { "drum": "X.xx X.x. | X.xx XxXx" } } } }"#;
const MOST_BARS: u32 = 64;
/// Of one part, and of the whole order: a recipe from a stranger must not fill the memory.
const MOST_SECONDS: (f32, f32) = (300.0, 1200.0);

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Song {
    /// Beats in a minute.
    pub bpm: f32,
    /// Beats in a bar.
    #[serde(default = "four")]
    pub beats: u32,
    /// Where the second of two sixteenths falls: 0.5 is straight, 0.58 leans, 0.67 is a shuffle.
    #[serde(default = "half")]
    pub swing: f32,
    /// What swings: 16 for sixteenths, 8 for eighths, as in jazz.
    #[serde(default = "sixteen")]
    pub swings: u32,
    /// `D dorian`.
    pub key: String,
    pub players: BTreeMap<String, Player>,
    /// Which players go into one file together: a game turns these up and down. A player who is in none has his own.
    #[serde(default)]
    pub layers: BTreeMap<String, Vec<String>>,
    pub parts: BTreeMap<String, Part>,
    /// The parts one after the other, for a song that is heard as a whole.
    #[serde(default)]
    pub order: Vec<String>,
    #[serde(default)]
    pub room: Hall,
    /// The loudest part to the ear, in dB below full: -16, and -24 for what should hardly be noticed.
    #[serde(default = "level")]
    pub level: f32,
    /// Another number plays it a little differently.
    #[serde(default)]
    pub seed: u64,
}

/// The room they all play in.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Hall {
    /// Seconds until nothing is left of it.
    pub long: f32,
    /// 0 to 1: how many high tones its walls swallow.
    pub dark: f32,
}

impl Default for Hall {
    fn default() -> Self {
        Self {
            long: 1.2,
            dark: 0.5,
        }
    }
}

/// An instrument and the one who plays it.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Player {
    /// Recordings of the instrument, next to the recipe: a folder, `cello/*.wav`, or a list. The name of the note is read
    /// from each file: `Cello_A#2_v1.wav`.
    pub from: Option<Files>,
    /// Instead: a sound that is made.
    pub synth: Option<Synth>,
    /// The lowest and the highest note, `["E1", "G3"]`: where degrees and chords are placed.
    pub range: Option<[String; 2]>,
    /// dB, next to the others: 0 as it is, -6 half as loud, -12 a quarter.
    pub loud: f32,
    /// -1 left, 1 right.
    pub pan: f32,
    /// Milliseconds behind the beat; below 0 before it. Bass and snare a little late are lazy, early they push.
    pub late: f32,
    /// Milliseconds a hand misses by, to either side.
    pub loose: Option<f32>,
    /// 0 to 1: how much of it goes into the room.
    pub room: f32,
    pub echo: Option<Echo>,
    /// Hertz: only what is between these two is left, `[80, 6000]`.
    pub between: Option<[f32; 2]>,
    /// 0 to 1: rough and dense.
    pub push: f32,
    /// Goes down each time another one plays: `{ "for": "kick", "by": 0.6, "long": 0.2 }`.
    pub duck: Option<Duck>,
    /// It is silenced when this one plays: an open hi-hat by a closed one.
    pub stops: Option<String>,
    /// Its loudest moment falls on the beat instead of its beginning: a cymbal that swells into the next part.
    pub lands: bool,
    /// It rings on after the key is let go: drums, bells, a harp.
    pub rings: bool,
    /// Seconds until it is silent when the key is let go.
    pub release: Option<f32>,
    /// Seconds a soft beginning takes.
    pub attack: f32,
    /// Milliseconds between the notes of a chord, as a hand over strings.
    pub strum: f32,
    /// Milliseconds a note takes to slide to its height from the one before, where the pattern says `~`.
    pub glide: Option<f32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Echo {
    /// Beats until it comes back: 0.75 is the dotted eighth.
    pub beats: f32,
    /// 0 to 0.9: what is left each time.
    #[serde(default = "third")]
    pub again: f32,
    #[serde(default = "third")]
    pub loud: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Duck {
    #[serde(rename = "for")]
    pub other: String,
    #[serde(default = "half")]
    pub by: f32,
    #[serde(default = "fifth")]
    pub long: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wave {
    #[default]
    Saw,
    Square,
    Triangle,
    Sine,
    Noise,
    /// One wave shakes another: electric pianos, bells, hard basses.
    Fm,
    /// A string that is plucked.
    Pluck,
}

/// A sound without a recording.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Synth {
    pub wave: Wave,
    /// How many play the same a little apart, left and right.
    pub voices: u32,
    /// How far apart, in hundredths of a half tone.
    pub apart: f32,
    /// 0.05 to 0.95: the width of the square.
    pub width: f32,
    /// Hertz: higher tones are taken away.
    pub dark: f32,
    /// How many octaves higher `dark` begins.
    pub opens: f32,
    /// Seconds until it has come down.
    pub closes: f32,
    /// 0 to 1: a whistle at the edge of `dark`.
    pub bite: f32,
    /// Seconds until it has faded to `holds`.
    pub fades: f32,
    /// 0 to 1: what stays while the key is down.
    pub holds: f32,
    /// Half tones higher at the very beginning: a drum of 30 comes down in 0.03 seconds.
    pub drops: f32,
    /// Seconds it takes to come down.
    pub drop: f32,
    /// 0 to 1: a sine an octave below.
    pub sub: f32,
    /// `fm`: how much faster the other wave is, and how much it shakes.
    pub ratio: f32,
    pub deep: f32,
    /// Moves `dark` up and down once in so many beats: a wobble.
    pub wobble: f32,
    /// Hundredths of a half tone the height trembles.
    pub vibrato: f32,
}

impl Default for Synth {
    fn default() -> Self {
        Self {
            wave: Wave::Saw,
            voices: 1,
            apart: 12.0,
            width: 0.5,
            dark: 18_000.0,
            opens: 0.0,
            closes: 0.2,
            bite: 0.0,
            fades: 0.3,
            holds: 1.0,
            drops: 0.0,
            drop: 0.03,
            sub: 0.0,
            ratio: 2.0,
            deep: 1.0,
            wobble: 0.0,
            vibrato: 0.0,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Part {
    /// Everything as in this other part, but for what is written here.
    pub like: Option<String>,
    pub bars: Option<u32>,
    /// One or more chords for each bar: `Dm9 | G13 | Cmaj9 A7`. Begins again when the bars go on.
    pub chords: Option<String>,
    /// What each one plays; null: nothing here.
    pub play: BTreeMap<String, Option<Line>>,
    /// dB, next to the other parts: what is frightening may be softer.
    pub loud: f32,
    /// It is heard once and then something else follows: a win, a bridge.
    pub once: bool,
    /// The part that follows it instead of itself, so that nobody hears the same twice in a row: `a` then `a2` then `a`.
    pub then: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Line {
    /// See [`Song::events`].
    Notes(String),
    /// Softer or louder in this part only, in dB: `"loud": -6`.
    Softer { notes: String, loud: f32 },
    /// With a loudness that grows or falls over the part, in dB: `"loud": [-12, 0]`.
    Moving { notes: String, loud: [f32; 2] },
}

impl Line {
    fn parts(&self) -> (&str, [f32; 2]) {
        match self {
            Self::Notes(notes) => (notes, [0.0; 2]),
            Self::Softer { notes, loud } => (notes, [*loud; 2]),
            Self::Moving { notes, loud } => (notes, *loud),
        }
    }
}

/// One note of one player.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// In beats from the start of the part.
    pub at: f32,
    pub long: f32,
    /// None: the instrument as it is, a drum.
    pub pitch: Option<Pitch>,
    /// 0 to 1.
    pub force: f32,
    /// dB, from [`Line::Moving`].
    pub loud: f32,
    pub slides: bool,
    /// Its place in a chord.
    pub place: u32,
}

/// A part with everything it took from others.
#[derive(Debug, Clone)]
pub struct Whole<'a> {
    pub bars: u32,
    pub once: bool,
    chords: &'a str,
    play: BTreeMap<&'a str, &'a Line>,
}

impl Song {
    pub fn read(text: &str) -> Result<Self> {
        let song: Self = serde_json::from_str(text).map_err(|error| {
            anyhow::anyhow!("{error}\nA recipe looks like this; more in `guide music`:\n{EXAMPLE}")
        })?;
        song.check()?;
        Ok(song)
    }

    fn check(&self) -> Result<()> {
        within("bpm", self.bpm, 30.0, 300.0)?;
        within("beats", self.beats as f32, 1.0, 16.0)?;
        within("swing", self.swing, 0.4, 0.75)?;
        ensure!([8, 16].contains(&self.swings), "`swings` is 8 or 16");
        within("level", self.level, -40.0, -10.0)?;
        within("room.long", self.room.long, 0.1, 6.0)?;
        within("room.dark", self.room.dark, 0.0, 1.0)?;
        Key::read(&self.key)?;
        ensure!(!self.parts.is_empty(), "the song has no parts");
        let mut names = BTreeSet::new();
        for name in self
            .parts
            .keys()
            .chain(self.layers.keys())
            .chain(self.players.keys())
        {
            ensure!(
                !name.is_empty()
                    && name
                        .chars()
                        .all(|it| it.is_ascii_alphanumeric() || "-_".contains(it)),
                "names become files, so only letters, digits, - and _: `{name}`"
            );
        }
        for name in self.parts.keys() {
            // On a Mac and on Windows `A` and `a` are the same file.
            ensure!(
                names.insert(name.to_ascii_lowercase()),
                "two parts are called `{name}`"
            );
        }
        let known = |name: &String| {
            ensure!(
                self.players.contains_key(name),
                "there is no player `{name}`"
            );
            Ok(())
        };
        let mut seen = BTreeSet::new();
        for (layer, players) in &self.layers {
            for name in players {
                known(name).with_context(|| format!("layer `{layer}`"))?;
                ensure!(
                    seen.insert(name),
                    "`{name}` is in two layers and would be heard twice"
                );
            }
        }
        for layer in self.layers.keys() {
            ensure!(
                !self.players.contains_key(layer) || seen.contains(layer),
                "`{layer}` is a layer and a player who is in none: give one another name"
            );
        }
        for (name, player) in &self.players {
            player.check().with_context(|| format!("player `{name}`"))?;
            player
                .duck
                .iter()
                .map(|it| &it.other)
                .chain(&player.stops)
                .try_for_each(known)
                .with_context(|| format!("player `{name}`"))?;
        }
        for name in &self.order {
            ensure!(
                self.parts.contains_key(name),
                "`order`: there is no part `{name}`"
            );
        }
        for (name, part) in &self.parts {
            within("loud", part.loud, -40.0, 12.0).with_context(|| format!("part `{name}`"))?;
            if let Some(then) = &part.then {
                ensure!(
                    self.parts.contains_key(then),
                    "part `{name}`: `then`: there is no part `{then}`"
                );
                ensure!(!part.once, "part `{name}`: `once` or `then`, not both");
            }
        }
        for name in self.parts.keys() {
            let about = || format!("part `{name}`");
            let part = self.part(name).with_context(about)?;
            for player in part.play.keys() {
                known(&(*player).to_owned()).with_context(about)?;
                self.events(&part, player)
                    .with_context(|| format!("part `{name}`, `{player}`"))?;
            }
            ensure!(!part.play.is_empty(), "nobody plays in part `{name}`");
            let long = self.seconds((part.bars * self.beats) as f32);
            ensure!(
                long <= MOST_SECONDS.0,
                "part `{name}` lasts {long:.0} seconds, and {} is the most",
                MOST_SECONDS.0
            );
        }
        let mut whole = 0.0;
        for name in &self.order {
            whole += self.seconds((self.part(name)?.bars * self.beats) as f32);
        }
        ensure!(
            whole <= MOST_SECONDS.1,
            "`order` lasts {whole:.0} seconds, and {} is the most",
            MOST_SECONDS.1
        );
        let mut files = BTreeSet::new();
        for part in self.parts.keys() {
            for layer in self.all_layers().keys() {
                let file = format!("{part}-{layer}").to_ascii_lowercase();
                ensure!(
                    files.insert(file.clone()),
                    "two layers would both be written to {file}.wav: give one another name"
                );
            }
        }
        Ok(())
    }

    /// The layers, and who is in each.
    pub fn all_layers(&self) -> BTreeMap<&str, Vec<&str>> {
        let named = self.layers.iter();
        let mut all = named
            .map(|(name, players)| (name.as_str(), players.iter().map(String::as_str).collect()))
            .collect::<BTreeMap<_, Vec<_>>>();
        let alone = self.players.keys().map(String::as_str);
        let alone = alone
            .filter(|it| !all.values().any(|players| players.contains(it)))
            .collect::<Vec<_>>();
        all.extend(alone.into_iter().map(|it| (it, vec![it])));
        all
    }

    pub fn part(&self, name: &str) -> Result<Whole<'_>> {
        self.taken(name, 0)
    }

    fn taken(&self, name: &str, deep: u32) -> Result<Whole<'_>> {
        ensure!(deep < 16, "the parts are `like` each other in a circle");
        let part = self
            .parts
            .get(name)
            .with_context(|| format!("there is no part `{name}`"))?;
        let mut whole = match &part.like {
            Some(other) => self.taken(other, deep + 1)?,
            None => Whole {
                bars: 4,
                once: false,
                chords: "",
                play: BTreeMap::new(),
            },
        };
        whole.bars = part.bars.unwrap_or(whole.bars);
        whole.once = part.once;
        ensure!(
            (1..=MOST_BARS).contains(&whole.bars),
            "`bars` must be 1 to {MOST_BARS}"
        );
        whole.chords = part.chords.as_deref().unwrap_or(whole.chords);
        for (player, line) in &part.play {
            match line {
                Some(line) => whole.play.insert(player, line),
                None => whole.play.remove(player.as_str()),
            };
        }
        Ok(whole)
    }

    pub fn seconds(&self, beats: f32) -> f32 {
        beats * 60.0 / self.bpm
    }

    /// The chord at each beat of a part.
    pub fn chords(&self, part: &Whole) -> Result<Vec<(f32, Chord)>> {
        let mut all = Vec::new();
        let written = bars(part.chords);
        let (mut last, beats) = (&[][..], self.beats as f32);
        for bar in 0..part.bars as usize {
            let Some(now) = written.get(bar % written.len().max(1)) else {
                break;
            };
            // `%`: as in the bar before.
            if now[..] != ["%"] {
                last = &now[..];
            }
            for (i, chord) in last.iter().enumerate() {
                let at = (bar as f32 + i as f32 / last.len() as f32) * beats;
                all.push((at, Chord::read(chord)?));
            }
        }
        Ok(all)
    }

    /// The notes of a player in a part.
    ///
    /// Bars are divided by `|`; a pattern that is shorter than the part begins again, and `%` is the bar before.
    /// What stands in a bar shares it evenly: four things are quarters, eight are eighths, twelve are triplets.
    /// Drums: `x` hits, `X` harder, `g` hardly, `.` not; spaces do not count: `x..x ..x.`.
    /// Notes, with spaces: `D3`, or a degree of the chord, `1 3 5 8`, or `c` for the whole chord; `C3+G3` together;
    /// `-` holds the last one on, `.` is silent. Behind it `^` and `_` an octave up and down, `#` and `b` a half tone,
    /// `!` harder, `?` softer; before it `~` slides from the last one.
    pub fn events(&self, part: &Whole, player: &str) -> Result<Vec<Event>> {
        let Some(line) = part.play.get(player) else {
            return Ok(Vec::new());
        };
        let player = &self.players[player];
        let (text, loud) = line.parts();
        let is_drum = is_drum(text);
        let key = Key::read(&self.key)?;
        let chords = self.chords(part)?;
        let (low, high) = player.places()?;
        let written = if is_drum {
            let split = |it: &str| {
                let hits = it.chars().filter(|it| !it.is_whitespace());
                hits.map(String::from).collect::<Vec<_>>()
            };
            text.trim()
                .trim_matches('|')
                .split('|')
                .map(split)
                .collect()
        } else {
            bars(text)
                .into_iter()
                .map(|it| it.into_iter().map(String::from).collect())
                .collect::<Vec<Vec<_>>>()
        };
        ensure!(!written.is_empty(), "the pattern is empty");
        ensure!(
            written[0][..] != ["%"],
            "`%` is the bar before, and the first has none"
        );
        ensure!(
            written
                .iter()
                .all(|it| it.len() == 1 || !it.iter().any(|it| it == "%")),
            "`%` stands alone in its bar"
        );
        let whole = part.bars as f32 * self.beats as f32;
        let (mut events, mut before) = (Vec::<Event>::new(), Vec::new());
        let mut last = &written[0];
        for bar in 0..part.bars as usize {
            let now = &written[bar % written.len()];
            if now[..] != ["%"] {
                last = now;
            }
            let count = last.len() as u32;
            // 192 is a bar of four in the finest steps there are, triplets among them.
            ensure!(
                count > 0 && (self.beats * 48).is_multiple_of(count),
                "bar {} holds {count} things, which does not divide {} beats: {}",
                bar % written.len() + 1,
                self.beats,
                last.join(" ")
            );
            let step = self.beats as f32 / count as f32;
            for (i, token) in last.iter().enumerate() {
                let at = bar as f32 * self.beats as f32 + i as f32 * step;
                let on_way = at / whole;
                let loud = loud[0] + (loud[1] - loud[0]) * on_way;
                let at = self.swung(at);
                match token.as_str() {
                    "." => continue,
                    "-" => {
                        // Behind a rest there is nothing to hold.
                        let begins = events
                            .last()
                            .filter(|it| it.at + it.long > at - 0.01)
                            .map(|it| it.at);
                        // A loop, not a map: only the notes that began together last are held.
                        for it in events
                            .iter_mut()
                            .rev()
                            .take_while(|it| Some(it.at) == begins)
                        {
                            it.long = self.swung(at + step) - it.at;
                        }
                        continue;
                    }
                    _ => {}
                }
                let ends = self.swung(bar as f32 * self.beats as f32 + (i + 1) as f32 * step);
                let event = |pitch, force, slides, place| Event {
                    at,
                    long: ends - at,
                    pitch,
                    force,
                    loud,
                    slides,
                    place,
                };
                if is_drum {
                    let force = match token.as_str() {
                        "X" => 1.0,
                        "g" => 0.22,
                        _ => 0.72,
                    };
                    events.push(event(None, force, false, 0));
                    continue;
                }
                let chord = chords
                    .iter()
                    .rev()
                    .find(|it| it.0 <= at + 0.01)
                    .map(|it| &it.1);
                let told = Token::read(token)?;
                let mut notes = Vec::new();
                for name in told.names {
                    let shift = told.shift;
                    if name == "c" {
                        let chord =
                            chord.context("`c` is the chord, but the part has no `chords`")?;
                        before = chord.near(&before, low, high);
                        notes.extend(before.iter().map(|it| it + shift));
                    } else if let Ok(degree) = name.parse::<u32>() {
                        ensure!((1..=28).contains(&degree), "`{token}`: a degree is 1 to 28");
                        notes.push(key.over(chord, degree, low) + shift);
                    } else {
                        notes.push(
                            note(name).with_context(|| {
                                format!(
                                    "`{token}` is not a note: D3, a degree such as 5, c, - or ."
                                )
                            })? + shift,
                        );
                    }
                }
                events.extend(
                    notes
                        .into_iter()
                        .zip(0..)
                        .map(|(pitch, place)| event(Some(pitch), told.force, told.slides, place)),
                );
            }
        }
        Ok(events)
    }

    /// Where a beat falls when the song swings.
    fn swung(&self, at: f32) -> f32 {
        let pair = 8.0 / self.swings as f32;
        let (whole, share) = (
            (at / pair + 1e-4).floor(),
            (at / pair + 1e-4).fract() - 1e-4,
        );
        // Both halves stay straight inside: triplets between them move along.
        let share = if share < 0.5 {
            share * 2.0 * self.swing
        } else {
            self.swing + (share - 0.5) * 2.0 * (1.0 - self.swing)
        };
        // Triplets already lean.
        if self.swing == 0.5 {
            at
        } else {
            (whole + share) * pair
        }
    }

    pub fn key(&self) -> Result<Key> {
        Key::read(&self.key)
    }
}

impl Whole<'_> {
    pub fn players(&self) -> impl Iterator<Item = &str> {
        self.play.keys().copied()
    }

    /// What the players have in front of them.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.play.values().map(|it| it.parts().0)
    }

    pub fn is_playing(&self, player: &str) -> bool {
        self.play.contains_key(player)
    }
}

impl Player {
    pub fn places(&self) -> Result<(Pitch, Pitch)> {
        let Some([low, high]) = &self.range else {
            return Ok((48.0, 72.0));
        };
        let read = |it: &str| note(it).with_context(|| format!("`range`: `{it}` is not a note"));
        let (low, high) = (read(low)?, read(high)?);
        ensure!(high - low >= 11.0, "`range` needs an octave or more");
        Ok((low, high))
    }

    fn check(&self) -> Result<()> {
        ensure!(
            self.from.is_some() != self.synth.is_some(),
            "needs `from` or `synth`, one of them"
        );
        self.places()?;
        for (name, value, low, high) in [
            ("loud", self.loud, -60.0, 24.0),
            ("pan", self.pan, -1.0, 1.0),
            ("late", self.late, -80.0, 80.0),
            ("loose", self.loose.unwrap_or(0.0), 0.0, 50.0),
            ("room", self.room, 0.0, 1.0),
            ("push", self.push, 0.0, 1.0),
            ("release", self.release.unwrap_or(0.1), 0.001, 5.0),
            ("attack", self.attack, 0.0, 5.0),
            ("strum", self.strum, 0.0, 200.0),
            ("glide", self.glide.unwrap_or(50.0), 1.0, 1000.0),
        ] {
            within(name, value, low, high)?;
        }
        if let Some([low, high]) = self.between {
            ensure!(
                (0.0..high).contains(&low) && high <= 22_000.0,
                "`between` is [lower, higher] in Hertz"
            );
        }
        if let Some(echo) = &self.echo {
            within("echo.beats", echo.beats, 0.05, 8.0)?;
            within("echo.again", echo.again, 0.0, 0.9)?;
            within("echo.loud", echo.loud, 0.0, 1.0)?;
        }
        if let Some(duck) = &self.duck {
            within("duck.by", duck.by, 0.0, 1.0)?;
            within("duck.long", duck.long, 0.02, 2.0)?;
        }
        if let Some(it) = &self.synth {
            ensure!((1..=9).contains(&it.voices), "`voices` must be 1 to 9");
            for (name, value, low, high) in [
                ("apart", it.apart, 0.0, 100.0),
                ("width", it.width, 0.05, 0.95),
                ("dark", it.dark, 30.0, 20_000.0),
                ("opens", it.opens, 0.0, 8.0),
                ("closes", it.closes, 0.005, 20.0),
                ("bite", it.bite, 0.0, 0.97),
                ("fades", it.fades, 0.005, 20.0),
                ("holds", it.holds, 0.0, 1.0),
                ("drops", it.drops, -48.0, 72.0),
                ("drop", it.drop, 0.001, 2.0),
                ("sub", it.sub, 0.0, 1.0),
                ("ratio", it.ratio, 0.1, 16.0),
                ("deep", it.deep, 0.0, 20.0),
                ("wobble", it.wobble, 0.0, 16.0),
                ("vibrato", it.vibrato, 0.0, 200.0),
            ] {
                within(name, value, low, high)?;
            }
        }
        Ok(())
    }
}

/// `~C3+G3^!`.
struct Token<'a> {
    names: Vec<&'a str>,
    shift: Pitch,
    force: f32,
    slides: bool,
}

impl<'a> Token<'a> {
    fn read(text: &'a str) -> Result<Self> {
        let (slides, mut rest) = match text.strip_prefix('~') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (mut shift, mut force) = (0.0, 0.7);
        // A loop, not a fold: it ends at the first sign that is part of the name.
        while let Some(sign) = rest.chars().last() {
            match sign {
                '^' => shift += 12.0,
                '_' => shift -= 12.0,
                '!' => force = 1.0,
                '?' => force = 0.4,
                '#' => shift += 1.0,
                'b' => shift -= 1.0,
                _ => break,
            }
            rest = &rest[..rest.len() - 1];
        }
        if rest.is_empty() {
            bail!("`{text}` is not a note");
        }
        Ok(Self {
            names: rest.split('+').collect(),
            shift,
            force,
            slides,
        })
    }
}

/// A line of drums has no notes in it.
fn is_drum(text: &str) -> bool {
    text.contains(['x', 'X', 'g']) && text.chars().all(|it| "xXg.%| \n".contains(it))
}

fn bars(text: &str) -> Vec<Vec<&str>> {
    let text = text.trim().trim_matches('|');
    if text.is_empty() {
        return Vec::new();
    }
    text.split('|')
        .map(|bar| bar.split_whitespace().collect())
        .collect()
}

fn within(name: &str, value: f32, low: f32, high: f32) -> Result<()> {
    ensure!(
        (low..=high).contains(&value),
        "`{name}` must be from {low} to {high}, not {value}"
    );
    Ok(())
}

fn level() -> f32 {
    -16.0
}
fn four() -> u32 {
    4
}
fn sixteen() -> u32 {
    16
}
fn half() -> f32 {
    0.5
}
fn third() -> f32 {
    0.3
}
fn fifth() -> f32 {
    0.2
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(line: &str) -> Result<Song> {
        Song::read(&format!(
            r#"{{ "bpm": 120, "key": "C major",
                "players": {{ "a": {{ "synth": {{}}, "range": ["C3", "C5"] }} }},
                "parts": {{ "one": {{ "bars": 2, "chords": "C | Dm7 G7", "play": {{ "a": "{line}" }} }} }} }}"#
        ))
    }

    fn played(line: &str) -> Vec<Event> {
        let song = song(line).unwrap();
        song.events(&song.part("one").unwrap(), "a").unwrap()
    }

    #[test]
    fn what_stands_in_a_bar_shares_it() {
        let at = |line| played(line).iter().map(|it| it.at).collect::<Vec<_>>();
        assert_eq!(at("x.x. | ...x"), [0.0, 2.0, 7.0]);
        assert_eq!(at("1 . 1 1 | %"), [0.0, 2.0, 3.0, 4.0, 6.0, 7.0]);
        // Shorter than the part: again.
        assert_eq!(at("1 . . ."), [0.0, 4.0]);
        assert_eq!(at("1 1 1 | ."), [0.0, 4.0 / 3.0, 8.0 / 3.0]);
    }

    #[test]
    fn notes_follow_the_chords_and_are_held() {
        let notes = played("1 - 5^ . | 1! - 1? .");
        let told = notes
            .iter()
            .map(|it| (it.pitch.unwrap(), it.long, it.force))
            .collect::<Vec<_>>();
        assert_eq!(
            told,
            [
                (48.0, 2.0, 0.7),
                (67.0, 1.0, 0.7),
                (50.0, 2.0, 1.0),
                (55.0, 1.0, 0.4)
            ]
        );
        assert_eq!(
            played("c - - - | .")
                .iter()
                .filter(|it| it.long == 4.0)
                .count(),
            3
        );
    }

    #[test]
    fn a_rest_ends_a_note() {
        let long = |line| played(line).iter().map(|it| it.long).collect::<Vec<_>>();
        assert_eq!(long("1 . - 5 | ."), [1.0, 1.0]);
        // Over the line of the bar it is held.
        assert_eq!(long("1 - - - | - - . ."), [6.0]);
    }

    #[test]
    fn what_would_never_end_or_replace_another_is_refused() {
        let song = |bpm: u32, parts: &str, layers: &str| {
            let text = format!(
                r#"{{ "bpm": {bpm}, "beats": 16, "key": "C major", "players": {{ "x": {{ "synth": {{}} }}, "y": {{ "synth": {{}} }} }},
                    "layers": {{ {layers} }}, "parts": {{ {parts} }} }}"#
            );
            Song::read(&text).unwrap_err().to_string()
        };
        let part = |name: &str, bars: u32| {
            format!(r#""{name}": {{ "bars": {bars}, "play": {{ "x": "C4", "y": "C4" }} }}"#)
        };
        assert!(song(30, &part("a", 64), "").contains("is the most"));
        let two = format!("{}, {}", part("a", 1), part("a-b", 1));
        let error = song(120, &two, r#""b-c": ["x"], "c": ["y"]"#);
        assert!(error.contains("a-b-c.wav"), "{error}");
    }

    #[test]
    fn swing_moves_the_second_of_two() {
        let mut song = song("1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 | .").unwrap();
        song.swing = 0.6;
        let at = song.events(&song.part("one").unwrap(), "a").unwrap();
        assert!(
            (at[1].at - 0.3).abs() < 0.001 && (at[2].at - 0.5).abs() < 0.001,
            "{at:?}"
        );
    }

    #[test]
    fn mistakes_are_told_with_their_place() {
        for (line, word) in [
            ("1 1 1 1 1 | .", "bar 1 holds 5"),
            ("H3", "H3"),
            ("x x x", "nothing"),
            ("", "empty"),
            ("% | 1", "the first has none"),
            ("x... | x.%.", "stands alone"),
        ] {
            let Err(error) = song(line) else {
                assert_eq!(word, "nothing", "{line}");
                continue;
            };
            let error = format!("{error:#}");
            assert!(
                error.contains(word) && error.contains("part `one`"),
                "{error}"
            );
        }
    }

    #[test]
    fn a_part_takes_from_another_what_it_does_not_say() {
        let song = Song::read(
            r#"{ "bpm": 90, "key": "A minor", "players": { "a": { "synth": {} }, "b": { "synth": {} } },
                "parts": { "one": { "bars": 8, "chords": "Am", "play": { "a": "1", "b": "x" } },
                           "two": { "like": "one", "play": { "b": null } } } }"#,
        )
        .unwrap();
        let two = song.part("two").unwrap();
        assert_eq!(
            (two.bars, two.is_playing("a"), two.is_playing("b")),
            (8, true, false)
        );
        let circle = r#"{ "bpm": 90, "key": "A minor", "players": {}, "parts": { "a": { "like": "b" }, "b": { "like": "a" } } }"#;
        assert!(format!("{:#}", Song::read(circle).unwrap_err()).contains("circle"));
    }

    #[test]
    fn who_cannot_write_a_recipe_sees_one() {
        assert_eq!(Song::read(EXAMPLE).unwrap().parts.len(), 2);
        let error = Song::read(r#"{ "tempo": 90 }"#).unwrap_err().to_string();
        assert!(
            error.contains("tempo") && error.contains(EXAMPLE),
            "{error}"
        );
    }

    #[test]
    fn a_line_and_a_part_have_a_loudness_of_their_own() {
        let text = r#"{ "bpm": 90, "key": "C", "players": { "a": { "synth": {} } }, "parts": { "one": { "loud": -8,
            "play": { "a": { "notes": "C4", "loud": -6 } } } } }"#;
        let song = Song::read(text).unwrap();
        let events = song.events(&song.part("one").unwrap(), "a").unwrap();
        assert_eq!((events[0].loud, song.parts["one"].loud), (-6.0, -8.0));
    }

    #[test]
    fn the_recipes_of_the_kit_can_be_read() {
        for text in [
            include_str!("../../../kit/music/chip.json"),
            include_str!("../../../kit/music/kingdom.json"),
        ] {
            assert!(Song::read(text).unwrap().parts.len() > 2);
        }
    }
}
