//! Makes the sounds of a game: things that are struck, rubbed or played back, larger or smaller than they
//! are, and what no thing gives, such as wind, fire and magic. A sound is several of these at once.

use std::sync::OnceLock;

use anyhow::{Result, ensure};
use serde::Serialize;

mod cut;
mod like;
mod made;
mod rate;
mod recipe;
mod render;
mod spectrum;

pub use cut::Cut;
pub use like::unlike;
pub use rate::to_our_rate;
pub use recipe::{Files, Inside, Layer, Recipe, Room, Sound, Way};
pub(super) use render::between;
pub(super) use spectrum::convolve;
pub use spectrum::{Mode, modes};

/// Samples in a second, in and out.
pub const RATE: u32 = 44_100;
const RATE_F: f32 = RATE as f32;
/// The highest sample: 1 dB below full, so that a phone does not clip it.
const PEAK: f32 = 0.891;

/// A recording, one channel.
#[derive(Debug, Clone, PartialEq)]
pub struct Recording {
    samples: Vec<f32>,
    /// Found when something strikes or rubs it: most recordings are only played.
    modes: OnceLock<Vec<Mode>>,
}

impl Recording {
    pub fn new(samples: Vec<f32>) -> Result<Self> {
        ensure!(
            samples.len() >= RATE as usize / 200,
            "a recording needs at least 0.005 seconds"
        );
        ensure!(
            samples.len() <= RATE as usize * 60,
            "a recording may have 60 seconds at most: cut out the best moment"
        );
        let loudest = peak(&samples);
        ensure!(loudest > 0.001, "the recording is silent");
        Ok(Self {
            samples: samples.iter().map(|it| it / loudest).collect(),
            modes: OnceLock::new(),
        })
    }

    pub fn modes(&self) -> &[Mode] {
        self.modes.get_or_init(|| modes(&self.samples))
    }
}

/// What can be said about a sound without ears.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Told {
    pub seconds: f32,
    /// When it is loudest: put this moment on the blow.
    pub lands: f32,
    /// Its loudest 50 ms, in dB below full.
    pub loudness: f32,
    /// The share of its energy above 300 Hz, which is all that the speaker of a phone gives.
    pub on_a_phone: f32,
    /// The share below 200 Hz: weight.
    pub bass: f32,
    /// The share from 100 to 500 Hz: strength that a small speaker can play too.
    pub body: f32,
    /// The share above 4000 Hz: how sharp it is.
    pub bright: f32,
    /// Seconds from 20 dB softer up to its loudest moment: a blow or a shot takes less than 0.02.
    pub rises: f32,
    /// Seconds from its loudest moment until it is 20 dB softer.
    pub fades: f32,
    pub findings: Vec<String>,
}

pub fn tell(samples: &[f32]) -> Told {
    let lands = loudest_at(samples) as f32 / RATE_F;
    let on_a_phone = spectrum::share_above(samples, 300.0);
    let findings = [(
        on_a_phone < 0.15,
        "hardly heard on a phone: add a layer with a smaller `size`, or more `hard`",
    )]
    .into_iter()
    .filter(|(is_so, _)| *is_so)
    .map(|(_, text)| text.to_owned())
    .collect();
    Told {
        seconds: samples.len() as f32 / RATE_F,
        lands,
        loudness: 20.0 * loudest_moment(samples).max(1e-6).log10(),
        on_a_phone,
        bass: 1.0 - spectrum::share_above(samples, 200.0),
        body: spectrum::share_above(samples, 100.0) - spectrum::share_above(samples, 500.0),
        bright: spectrum::share_above(samples, 4000.0),
        rises: rises(samples),
        fades: fades(samples),
        findings,
    }
}

fn fades(samples: &[f32]) -> f32 {
    const PART: usize = 441;
    let parts = samples.chunks(PART).map(peak).collect::<Vec<_>>();
    let top = parts.iter().copied().fold(0.0, f32::max);
    let at = |least: f32| parts.iter().rposition(|&it| it >= least).unwrap_or(0);
    let first = parts.iter().position(|&it| it >= top).unwrap_or(0);
    (at(top * 0.1) - first) as f32 * PART as f32 / RATE_F
}

/// In parts of 5 ms: more would hide how quick a blow is.
fn rises(samples: &[f32]) -> f32 {
    const PART: usize = 220;
    let top = loudest_at(samples);
    let least = 0.1 * samples.get(top).map_or(0.0, |it| it.abs());
    let begins = samples[..top]
        .rchunks(PART)
        .position(|part| peak(part) < least)
        .unwrap_or(top / PART);
    (begins * PART) as f32 / RATE_F
}

pub(super) fn loudest_at(samples: &[f32]) -> usize {
    (0..samples.len())
        .max_by(|&a, &b| samples[a].abs().total_cmp(&samples[b].abs()))
        .unwrap_or(0)
}

pub(super) fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |most, it| it.abs().max(most))
}

/// The root of the mean square of the loudest 50 ms.
pub(super) fn loudest_moment(samples: &[f32]) -> f32 {
    samples
        .chunks(RATE as usize / 20)
        .map(|part| (part.iter().map(|it| it * it).sum::<f32>() / (RATE_F / 20.0)).sqrt())
        .fold(0.0, f32::max)
}

/// The root of the mean square of what is not a pause: parts 10 dB below the rest do not count.
pub fn loud_to_the_ear(samples: &[f32]) -> f32 {
    let parts = samples
        .chunks(RATE as usize / 20)
        .map(|part| part.iter().map(|it| it * it).sum::<f32>() / part.len() as f32)
        .collect::<Vec<_>>();
    let mean = |least: f32| {
        let (sum, count) = parts
            .iter()
            .filter(|&&it| it >= least)
            .fold((0.0, 0.0), |(sum, count), it| (sum + it, count + 1.0_f32));
        sum / count.max(1.0)
    };
    mean(mean(0.0) * 0.1).sqrt()
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeMap, f32::consts::TAU};

    use super::*;

    /// A thing that rings in two tones.
    fn bell() -> BTreeMap<String, Vec<Recording>> {
        let samples = (0..RATE)
            .map(|i| i as f32 / RATE_F)
            .map(|t| {
                (TAU * 500.0 * t).sin() * (-4.0 * t).exp()
                    + 0.5 * (TAU * 1730.0 * t).sin() * (-12.0 * t).exp()
            })
            .collect();
        BTreeMap::from([("bell".to_owned(), vec![Recording::new(samples).unwrap()])])
    }

    fn render(layer: &str, version: u32) -> Vec<f32> {
        let recipe = Recipe::read(&format!(
            r#"{{"things":{{"bell":"bell.wav"}},"sounds":{{"a":{{"layers":[{layer}]}}}}}}"#
        ))
        .unwrap();
        recipe.sounds["a"].render(&bell(), 1, version).unwrap()
    }

    #[test]
    fn the_tones_of_a_thing_are_found() {
        let things = bell();
        let found = things["bell"][0].modes();
        assert!((found[0].hertz - 500.0).abs() < 2.0, "{found:?}");
        assert!((found[1].hertz - 1730.0).abs() < 2.0, "{found:?}");
        // e^-4t is 60 dB softer after 1.73 s.
        assert!((found[0].rings - 1.73).abs() < 0.2, "{found:?}");
    }

    fn hum(seconds: u32) -> BTreeMap<String, Vec<Recording>> {
        let samples = (0..RATE * seconds)
            .map(|i| (std::f64::consts::TAU * 441.0 * f64::from(i) / f64::from(RATE)).cos() as f32)
            .collect();
        BTreeMap::from([("hum".to_owned(), vec![Recording::new(samples).unwrap()])])
    }

    #[test]
    fn far_into_a_recording_it_is_as_high_as_at_its_beginning() {
        let things = hum(55);
        let tone = |start: f32| {
            let recipe = Recipe::read(&format!(
                r#"{{"things":{{"hum":"a.wav"}},"sounds":{{"a":{{"layers":[{{"way":"play","from":"hum","start":{start},"long":1,"size":1.2}}]}}}}}}"#
            ))
            .unwrap();
            modes(&recipe.sounds["a"].render(&things, 1, 1).unwrap())[0].hertz
        };
        assert!(
            (tone(50.0) - tone(1.0)).abs() < 1.5,
            "{} {}",
            tone(50.0),
            tone(1.0)
        );
    }

    #[test]
    fn what_is_cut_to_land_in_time_begins_without_a_click() {
        let mut samples = hum(1).remove("hum").unwrap().remove(0).samples;
        samples.iter_mut().for_each(|it| *it *= 0.5);
        samples[20_000] = 1.0;
        let things = BTreeMap::from([("hum".to_owned(), vec![Recording::new(samples).unwrap()])]);
        let recipe = Recipe::read(
            r#"{"things":{"hum":"a.wav"},"sounds":{"a":{"layers":[{"way":"play","from":"hum","lands":0.03}]}}}"#,
        )
        .unwrap();
        for version in 1..=8 {
            let made = recipe.sounds["a"].render(&things, 1, version).unwrap();
            assert!(made[0].abs() < 0.02, "{}", made[0]);
            assert!((tell(&made).lands - 0.03).abs() < 0.001);
        }
    }

    #[test]
    fn the_recipe_in_the_guide_works() {
        let guide = include_str!("../../../guide/rules/sound.md");
        let recipe = guide.split("```json").nth(1).unwrap();
        Recipe::read(recipe.split("```").next().unwrap()).unwrap();
    }

    #[test]
    fn a_click_of_a_menu_is_long_enough() {
        let click = (0..300)
            .map(|i| (TAU * i as f32 / 20.0).sin() * (-(i as f32) / 60.0).exp())
            .collect();
        let things = BTreeMap::from([("click".to_owned(), vec![Recording::new(click).unwrap()])]);
        for way in ["play", "strike", "rub"] {
            let recipe = Recipe::read(&format!(
                r#"{{"things":{{"click":"a.wav"}},"sounds":{{"a":{{"layers":[{{"way":"{way}","from":"click"}}]}}}}}}"#
            ))
            .unwrap();
            let made = recipe.sounds["a"].render(&things, 1, 1).unwrap();
            assert!(
                made.iter().all(|it| it.is_finite()) && peak(&made) > 0.5,
                "{way}"
            );
        }
    }

    #[test]
    fn a_level_makes_a_soft_and_a_loud_recording_alike() {
        let wind = |bird: f32| {
            let mut samples = hum(3).remove("hum").unwrap().remove(0).samples;
            samples.iter_mut().for_each(|it| *it *= 0.1);
            samples[50_000..50_200].iter_mut().for_each(|it| *it = bird);
            Recording::new(samples).unwrap()
        };
        let things = BTreeMap::from([("wind".to_owned(), vec![wind(0.1), wind(0.6)])]);
        let recipe = Recipe::read(
            r#"{"things":{"wind":["a.wav","b.wav"]},"sounds":{"a":{"versions":2,"level":-26,"layers":[{"way":"play","from":"wind"}]}}}"#,
        )
        .unwrap();
        for version in [1, 2] {
            let made = recipe.sounds["a"].render(&things, 1, version).unwrap();
            let level = 20.0 * loud_to_the_ear(&made).log10();
            assert!((level + 26.0).abs() < 1.0, "{version}: {level}");
        }
    }

    #[test]
    fn a_blow_rises_at_once_and_a_whoosh_does_not() {
        let blow = render(r#"{"way":"strike","from":"bell","hard":1}"#, 1);
        let whoosh = render(r#"{"way":"air","tone":800,"long":0.6,"swell":0.7}"#, 1);
        assert!(tell(&blow).rises < 0.02, "{}", tell(&blow).rises);
        assert!(tell(&whoosh).rises > 0.1, "{}", tell(&whoosh).rises);
        assert!(tell(&blow).body > 0.3);
        assert_eq!(tell(&[0.0; 100]).rises, 0.0);
        assert_eq!(tell(&[]).rises, 0.0);
    }

    #[test]
    fn a_low_thud_can_begin_with_the_crack() {
        // It is loudest 60 ms after it began.
        let thud = (0..RATE / 2)
            .map(|i| i as f32 / RATE_F)
            .map(|t| (TAU * 70.0 * t).sin() * (t / 0.06) * (1.0 - t / 0.06).exp())
            .collect();
        let things = BTreeMap::from([("thud".to_owned(), vec![Recording::new(thud).unwrap()])]);
        let begins = |how: &str| {
            let recipe = Recipe::read(&format!(
                r#"{{"things":{{"thud":"a.wav"}},"sounds":{{"a":{{"layers":[{{"way":"play","from":"thud","{how}":0.1}}]}}}}}}"#
            ))
            .unwrap();
            let made = recipe.sounds["a"].render(&things, 1, 1).unwrap();
            made.iter().position(|it| it.abs() > 0.3 * PEAK).unwrap() as f32 / RATE_F
        };
        assert!((begins("hits") - 0.1).abs() < 0.005, "{}", begins("hits"));
        assert!(begins("lands") < 0.07, "{}", begins("lands"));
    }

    #[test]
    fn a_larger_thing_is_deeper() {
        let deep = render(r#"{"way":"strike","from":"bell","size":2}"#, 1);
        let tone = modes(&deep)[0].hertz;
        assert!((tone - 250.0).abs() < 12.0, "{tone}");
    }

    #[test]
    fn a_hand_on_it_makes_it_short() {
        let free = render(r#"{"way":"strike","from":"bell"}"#, 1);
        let held = render(r#"{"way":"strike","from":"bell","damp":1}"#, 1);
        assert!(held.len() * 4 < free.len(), "{} {}", held.len(), free.len());
    }

    #[test]
    fn a_version_is_always_the_same_and_no_two_are() {
        let rub = r#"{"way":"rub","from":"bell","bend":12}"#;
        assert_eq!(render(rub, 1), render(rub, 1));
        assert_ne!(render(rub, 1), render(rub, 2));
    }

    #[test]
    fn every_way_ends_below_full_and_without_a_click() {
        for way in ["strike", "rub", "play"] {
            let samples = render(&format!(r#"{{"way":"{way}","from":"bell","count":3}}"#), 1);
            assert!((peak(&samples) - PEAK).abs() < 0.02, "{way}");
            assert!(samples.iter().all(|it| it.is_finite()), "{way}");
            assert!(
                samples[0].abs() < 0.05 && samples.last().unwrap().abs() < 0.05,
                "{way}"
            );
        }
    }

    #[test]
    fn what_no_thing_gives_stays_whole_and_goes_where_it_is_sent() {
        for way in ["air", "crackle", "bubble", "glow"] {
            let samples = render(
                &format!(
                    r#"{{"way":"{way}","tone":400,"to":6000,"long":0.6,"density":300,"wide":0.2}}"#
                ),
                1,
            );
            assert!(samples.iter().all(|it| it.is_finite()), "{way}");
            let half = samples.len() / 2;
            let high = |part: &[f32]| spectrum::share_above(part, 1800.0);
            assert!(
                high(&samples[half..]) > high(&samples[..half]) + 0.3,
                "{way}"
            );
        }
    }

    #[test]
    fn several_recordings_land_on_one_moment() {
        // The same bell, once at the start and once late in its recording.
        let bell = bell().remove("bell").unwrap().remove(0);
        let late = [vec![0.0; 9000], bell.samples.clone()].concat();
        let things =
            BTreeMap::from([("bell".to_owned(), vec![bell, Recording::new(late).unwrap()])]);
        let recipe = Recipe::read(
            r#"{"things":{"bell":["a.wav","b.wav"]},"sounds":{"a":{"layers":[{"way":"play","from":"bell","lands":0.1}]}}}"#,
        )
        .unwrap();
        for version in [1, 2] {
            let told = tell(&recipe.sounds["a"].render(&things, 1, version).unwrap());
            assert!((told.lands - 0.1).abs() < 0.01, "{version}: {told:?}");
        }
    }

    #[test]
    fn a_mistake_is_named() {
        for (recipe, says) in [
            (r#"{"things":{},"sounds":{}}"#, "no sounds"),
            (
                r#"{"sounds":{"a":{"layers":[{"way":"strike"}]}}}"#,
                "needs `from`",
            ),
            (
                r#"{"things":{},"sounds":{"a":{"layers":[{"way":"strike","from":"x"}]}}}"#,
                "has no `x`",
            ),
            (
                r#"{"things":{"x":"x.wav"},"sounds":{"../a":{"layers":[{"way":"strike","from":"x"}]}}}"#,
                "only letters",
            ),
            (
                r#"{"things":{"x":"x.wav"},"sounds":{"a":{"layers":[{"way":"strike","from":"x","size":0}]}}}"#,
                "`size` must be",
            ),
        ] {
            let error = format!("{:#}", Recipe::read(recipe).unwrap_err());
            assert!(error.contains(says), "{error}");
        }
    }

    #[test]
    fn what_a_phone_cannot_play_is_told() {
        assert_eq!(
            tell(&render(r#"{"way":"strike","from":"bell","size":12}"#, 1))
                .findings
                .len(),
            1
        );
        assert!(
            tell(&render(r#"{"way":"strike","from":"bell"}"#, 1))
                .findings
                .is_empty()
        );
    }
}
