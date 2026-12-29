//! Names of notes, scales and chords, and what they are in half tones. C4 is 60.

use anyhow::{Context, Result, bail, ensure};

/// Half tones above the lowest C.
pub type Pitch = f32;

/// The scales, in half tones above their first note. Not all have seven notes, and not all fit a piano.
const SCALES: [(&str, &[f32]); 19] = [
    ("major", &[0., 2., 4., 5., 7., 9., 11.]),
    ("minor", &[0., 2., 3., 5., 7., 8., 10.]),
    ("dorian", &[0., 2., 3., 5., 7., 9., 10.]),
    ("phrygian", &[0., 1., 3., 5., 7., 8., 10.]),
    ("lydian", &[0., 2., 4., 6., 7., 9., 11.]),
    ("mixolydian", &[0., 2., 4., 5., 7., 9., 10.]),
    ("locrian", &[0., 1., 3., 5., 6., 8., 10.]),
    ("harmonic-minor", &[0., 2., 3., 5., 7., 8., 11.]),
    ("melodic-minor", &[0., 2., 3., 5., 7., 9., 11.]),
    ("hijaz", &[0., 1., 4., 5., 7., 8., 10.]),
    ("double-harmonic", &[0., 1., 4., 5., 7., 8., 11.]),
    ("whole-tone", &[0., 2., 4., 6., 8., 10.]),
    ("blues", &[0., 3., 5., 6., 7., 10.]),
    ("major-pentatonic", &[0., 2., 4., 7., 9.]),
    ("minor-pentatonic", &[0., 3., 5., 7., 10.]),
    ("hirajoshi", &[0., 2., 3., 7., 8.]),
    ("in", &[0., 1., 5., 7., 8.]),
    ("slendro", &[0., 2.4, 4.8, 7.2, 9.6]),
    ("pelog", &[0., 1.2, 2.7, 5.4, 6.7, 7.9, 9.5]),
];

/// The chords, in half tones above their root.
const CHORDS: [(&str, &[u8]); 35] = [
    ("", &[0, 4, 7]),
    ("maj", &[0, 4, 7]),
    ("m", &[0, 3, 7]),
    ("5", &[0, 7]),
    ("6", &[0, 4, 7, 9]),
    ("69", &[0, 4, 7, 9, 14]),
    ("m6", &[0, 3, 7, 9]),
    ("m69", &[0, 3, 7, 9, 14]),
    ("7", &[0, 4, 7, 10]),
    ("maj7", &[0, 4, 7, 11]),
    ("m7", &[0, 3, 7, 10]),
    ("mmaj7", &[0, 3, 7, 11]),
    ("9", &[0, 4, 7, 10, 14]),
    ("maj9", &[0, 4, 7, 11, 14]),
    ("m9", &[0, 3, 7, 10, 14]),
    ("11", &[0, 5, 7, 10, 14]),
    ("m11", &[0, 3, 7, 10, 14, 17]),
    ("13", &[0, 4, 10, 14, 21]),
    ("maj13", &[0, 4, 11, 14, 21]),
    ("m13", &[0, 3, 10, 14, 21]),
    ("maj7#11", &[0, 4, 7, 11, 18]),
    ("7b9", &[0, 4, 7, 10, 13]),
    ("7#9", &[0, 4, 7, 10, 15]),
    ("7b5", &[0, 4, 6, 10]),
    ("7#5", &[0, 4, 8, 10]),
    ("add9", &[0, 4, 7, 14]),
    ("madd9", &[0, 3, 7, 14]),
    ("sus2", &[0, 2, 7]),
    ("sus4", &[0, 5, 7]),
    ("7sus4", &[0, 5, 7, 10]),
    ("9sus4", &[0, 5, 7, 10, 14]),
    ("dim", &[0, 3, 6]),
    ("dim7", &[0, 3, 6, 9]),
    ("m7b5", &[0, 3, 6, 10]),
    ("aug", &[0, 4, 8]),
];

/// The letter with its sharps and flats, and what is left of the text.
fn letter(text: &str) -> Option<(i32, &str)> {
    let mut left = text.chars();
    let tone = match left.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = left.as_str();
    match rest.as_bytes().first() {
        Some(b'#') => Some((tone + 1, &rest[1..])),
        Some(b'b') => Some((tone - 1, &rest[1..])),
        _ => Some((tone, rest)),
    }
}

/// `F#3`, `Bb-1`.
pub fn note(text: &str) -> Option<Pitch> {
    let (tone, rest) = letter(text)?;
    let octave = rest
        .parse::<i32>()
        .ok()
        .filter(|it| (-2..=9).contains(it))?;
    Some(((octave + 1) * 12 + tone) as f32)
}

const NAMES: [&str; 12] = [
    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];

/// A chord or a key so many half tones higher: `Cm7/Bb` by 2 is `Dm7/C`. What has no letter stays: `|`, `%`.
pub fn moved(text: &str, up: i32) -> String {
    let parts = text.split('/').map(|it| match letter(it) {
        Some((tone, rest)) => format!("{}{rest}", NAMES[(tone + up).rem_euclid(12) as usize]),
        None => it.to_owned(),
    });
    parts.collect::<Vec<_>>().join("/")
}

/// `F#3` for 54.
pub fn name(pitch: Pitch) -> String {
    let whole = pitch.round() as i32;
    let tone = NAMES[whole.rem_euclid(12) as usize];
    format!("{tone}{}", whole.div_euclid(12) - 1)
}

pub fn hertz(pitch: Pitch) -> f32 {
    440.0 * ((pitch - 69.0) / 12.0).exp2()
}

/// Where the music is at home: `D dorian`.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub root: f32,
    scale: &'static [f32],
}

impl Key {
    pub fn read(text: &str) -> Result<Self> {
        let (root, scale) = text.split_once(' ').unwrap_or((text, "major"));
        let (root, rest) =
            letter(root).with_context(|| format!("`{text}`: a key is like `D dorian`"))?;
        ensure!(rest.is_empty(), "`{text}`: a key is like `D dorian`");
        let Some((_, scale)) = SCALES.iter().find(|it| it.0 == scale.trim()) else {
            let names = SCALES.map(|it| it.0).join(", ");
            bail!("there is no scale `{}`. There are: {names}", scale.trim());
        };
        Ok(Self {
            root: root.rem_euclid(12) as f32,
            scale,
        })
    }

    /// Is it in the scale, within a quarter of a half tone?
    pub fn holds(&self, pitch: Pitch) -> bool {
        self.scale
            .iter()
            .any(|it| ((pitch - self.root - it + 6.0).rem_euclid(12.0) - 6.0).abs() < 0.26)
    }

    /// Half tones from the root of the chord to its `degree`th note, 1 being the root and 8 (of seven) the octave.
    fn degree(&self, chord: Option<&Chord>, degree: u32) -> f32 {
        let count = self.scale.len();
        let place = degree.max(1) as usize - 1;
        let (step, octave) = (place % count, (place / count) as f32 * 12.0);
        let Some(chord) = chord else {
            return self.scale[step] + octave;
        };
        // The third, the fifth and the seventh are those of the chord, whatever the key says.
        let own: &[u8] = match (count, step) {
            (7, 1) => &[14, 13, 15],
            (7, 2) => &[4, 3],
            (7, 4) => &[7, 6, 8],
            (7, 5) => &[21],
            (7, 6) => &[10, 11],
            _ => &[],
        };
        if let Some(own) = own.iter().find(|it| chord.tones.contains(it)) {
            return f32::from(own % 12) + octave;
        }
        let root = chord.root as f32;
        let from = (root - self.root).rem_euclid(12.0);
        let home = self.scale.iter().position(|it| (it - from).abs() < 0.3);
        match home {
            Some(home) => {
                let at = home + step;
                self.scale[at % count] + (at / count) as f32 * 12.0 - self.scale[home] + octave
            }
            // A chord from elsewhere brings its own scale.
            None if chord.tones.contains(&3) => SCALES[2].1[step.min(6)] + octave,
            None => SCALES[5].1[step.min(6)] + octave,
        }
    }

    /// The `degree`th note over a chord, or over the key without one, at or above `low`.
    pub fn over(&self, chord: Option<&Chord>, degree: u32, low: Pitch) -> Pitch {
        let root = chord.map_or(self.root, |it| {
            // Down there the bass of `C/E` counts, not its root.
            let tone = if degree == 1 { it.bass } else { it.root };
            tone as f32
        });
        low + (root - low).rem_euclid(12.0) + self.degree(chord, degree)
    }
}

/// `Dm9`, `G7b9`, `C/E`.
#[derive(Debug, Clone, PartialEq)]
pub struct Chord {
    pub root: i32,
    pub bass: i32,
    pub tones: Vec<u8>,
}

impl Chord {
    pub fn read(text: &str) -> Result<Self> {
        let wrong = || format!("`{text}` is not a chord: Dm9, G7b9, Bbmaj7, C/E");
        let (name, bass) = match text.split_once('/') {
            Some((name, bass)) => (name, Some(bass)),
            None => (text, None),
        };
        let (root, kind) = letter(name).with_context(wrong)?;
        let (_, tones) = CHORDS.iter().find(|it| it.0 == kind).with_context(wrong)?;
        let bass = match bass {
            Some(bass) => {
                letter(bass)
                    .filter(|it| it.1.is_empty())
                    .with_context(wrong)?
                    .0
            }
            None => root,
        };
        Ok(Self {
            root: root.rem_euclid(12),
            bass: bass.rem_euclid(12),
            tones: tones.to_vec(),
        })
    }

    /// Its notes between `low` and `high`, each as near as it can be to one of the notes before: hands move little.
    pub fn near(&self, before: &[Pitch], low: Pitch, high: Pitch) -> Vec<Pitch> {
        let middle = (low + high) / 2.0;
        let mut notes = Vec::<Pitch>::new();
        // With many notes the root is left to the bass, or it sounds thick.
        let skip = usize::from(self.tones.len() > 4);
        // A loop, not a map: no two voices take the same note.
        for tone in &self.tones[skip..] {
            let tone = (self.root + i32::from(*tone)) as f32;
            let lowest = low + (tone - low).rem_euclid(12.0);
            let places = (0..8).map(|it| lowest + it as f32 * 12.0);
            let far = |it: &Pitch| match before {
                [] => (it - middle).abs(),
                _ => {
                    let nearest = before.iter().map(|old| (it - old).abs());
                    nearest.fold(f32::MAX, f32::min) + (it - middle).abs() * 0.05
                }
            };
            let best = places
                .filter(|it| *it <= high.max(lowest) && !notes.contains(it))
                .min_by(|a, b| far(a).total_cmp(&far(b)));
            notes.extend(best);
        }
        notes.sort_by(f32::total_cmp);
        notes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_have_their_height() {
        assert_eq!(note("C4"), Some(60.0));
        assert_eq!(note("A4"), Some(69.0));
        assert_eq!(note("Bb3"), Some(58.0));
        assert_eq!(note("F#-1"), Some(6.0));
        for wrong in ["", "H2", "C", "C44", "c4"] {
            assert_eq!(note(wrong), None, "{wrong}");
        }
        for it in ["C4", "F#3", "Bb-1", "Eb5"] {
            assert_eq!(name(note(it).unwrap()), it);
        }
        assert!((hertz(57.0) - 220.0).abs() < 0.01);
    }

    #[test]
    fn a_chord_can_be_moved() {
        for (from, up, to) in [
            ("Cm7/Bb", 2, "Dm7/C"),
            ("G7b9", 5, "C7b9"),
            ("|", 3, "|"),
            ("%", 3, "%"),
        ] {
            assert_eq!(moved(from, up), to);
        }
    }

    #[test]
    fn a_degree_follows_the_chord() {
        let key = Key::read("C major").unwrap();
        let low = note("C3").unwrap();
        let third = |chord: &str| key.over(Some(&Chord::read(chord).unwrap()), 3, low);
        assert_eq!(third("C"), note("E3").unwrap());
        assert_eq!(third("Dm7"), note("F3").unwrap());
        // Not in the key: the chord wins.
        assert_eq!(third("D7"), note("F#3").unwrap());
        assert_eq!(third("Bbm"), note("Db4").unwrap());
        // The fourth is not in the chord: the key gives it.
        let chord = Chord::read("Dm7").unwrap();
        assert_eq!(key.over(Some(&chord), 4, low), note("G3").unwrap());
        assert_eq!(key.over(Some(&chord), 8, low), note("D4").unwrap());
        assert_eq!(key.over(None, 5, low), note("G3").unwrap());
        let turned = Chord::read("C/E").unwrap();
        assert_eq!(key.over(Some(&turned), 1, low), note("E3").unwrap());
    }

    #[test]
    fn hands_move_little_from_chord_to_chord() {
        let (low, high) = (note("C3").unwrap(), note("C5").unwrap());
        let one = Chord::read("Dm7").unwrap().near(&[], low, high);
        let two = Chord::read("G7").unwrap().near(&one, low, high);
        assert_eq!(two.len(), 4);
        for it in &two {
            assert!(
                one.iter().any(|old| (it - old).abs() <= 2.0),
                "{one:?} {two:?}"
            );
        }
    }

    #[test]
    fn what_is_unknown_is_named() {
        assert!(
            Key::read("D dorisch")
                .unwrap_err()
                .to_string()
                .contains("dorian")
        );
        assert!(Chord::read("Hm").is_err());
        assert!(
            Chord::read("Cfoo")
                .unwrap_err()
                .to_string()
                .contains("Cfoo")
        );
        assert!(Key::read("C slendro").unwrap().holds(62.4));
        assert!(!Key::read("C major").unwrap().holds(61.0));
    }
}
