//! How long does a player wait for a game, which of two builds is faster, and is the difference more than noise?

use serde::{Deserialize, Serialize};

use super::report::clip;

/// One reading of a game that stands still. Other fields the page tells are kept as they are.
#[derive(Debug, Clone, Deserialize)]
pub struct Speed {
    /// Milliseconds for the rules and the picture of one frame.
    pub frame_ms: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Verdict {
    pub this_ms: f64,
    pub against_ms: f64,
    pub says: String,
}

/// How a game starts, from opening the page until nothing is loading or being made any more.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Start {
    pub ready_ms: u32,
    /// All the time in which the page answered nothing, and the longest piece of it.
    pub frozen_ms: u32,
    pub longest_ms: u32,
    pub files: u32,
    pub mb: f64,
    /// The scripts that kept the page busy, the worst first.
    pub busiest: Vec<Busy>,
    /// It never came to rest while someone was waiting.
    #[serde(skip_serializing)]
    pub still_busy: bool,
    #[serde(skip_deserializing)]
    pub findings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Busy {
    pub script: String,
    pub ms: u32,
}

/// A player waits longer than this only for a game they already know.
pub(super) const LONG_START: u32 = 3000;
/// Fewer pictures a second do not look smooth.
pub(super) const UNSMOOTH: u32 = 50;
/// Longer without an answer feels broken.
const LONG_FREEZE: u32 = 200;
/// A first download on a phone.
const MUCH_TO_LOAD: f64 = 10.0;
const MOST_BUSY: usize = 5;

impl Start {
    /// `self` as the page told it: what is too long gets a word, and names are cut, as the game chose them.
    pub fn judged(mut self) -> Self {
        self.busiest.truncate(MOST_BUSY);
        for it in &mut self.busiest {
            it.script = clip(&it.script);
        }
        let seconds = f64::from(self.ready_ms) / 1000.0;
        let cure = if self.frozen_ms > self.ready_ms / 2 {
            "make models and pictures once and load them as files, or make them when they are needed: guide optimise"
        } else {
            "fewer and smaller files, and only what the first screen needs"
        };
        self.findings = [
            self.still_busy.then(|| "the game never came to rest after it was opened".to_owned()),
            (self.ready_ms > LONG_START).then(|| format!("the game is there after {seconds:.1} s on this machine, and a phone is often 3 to 5 times slower: {cure}")),
            (self.longest_ms > LONG_FREEZE).then(|| format!("the page stands still for {} ms in one piece: no tap is answered and nothing moves; cut the work into parts, or give it to a Worker", self.longest_ms)),
            (self.mb > MUCH_TO_LOAD).then(|| format!("{:.1} MB to load before the game is there: aim below {MUCH_TO_LOAD} MB; compress models and textures: guide heavy", self.mb)),
        ]
        .into_iter()
        .flatten()
        .collect();
        self
    }
}

/// Smaller differences are not worth a word, whatever the readings say.
const LEAST: f64 = 0.03;

/// The readings of both were taken in turn, so what slows the machine slows both.
pub fn compare(this: &[Speed], against: &[Speed]) -> Verdict {
    let sorted = |readings: &[Speed]| {
        let mut all: Vec<f64> = readings.iter().map(|it| it.frame_ms).collect();
        all.sort_by(f64::total_cmp);
        all
    };
    let (this, against) = (sorted(this), sorted(against));
    let middle = |all: &[f64]| all.get(all.len() / 2).copied().unwrap_or_default();
    let (a, b) = (middle(&this), middle(&against));
    // Every reading of one is better than every reading of the other.
    let apart = this.last() < against.first() || against.last() < this.first();
    let says = if !apart || (a - b).abs() < LEAST * a.max(b) {
        "no difference that can be told from noise".to_owned()
    } else if a < b {
        format!("this one is {:.0} % faster", (1.0 - a / b) * 100.0)
    } else {
        format!("this one takes {:.0} % longer", (a / b - 1.0) * 100.0)
    };
    let round = |ms: f64| (ms * 100.0).round() / 100.0;
    Verdict {
        this_ms: round(a),
        against_ms: round(b),
        says,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn readings(all: &[f64]) -> Vec<Speed> {
        all.iter().map(|&frame_ms| Speed { frame_ms }).collect()
    }

    #[test]
    fn a_long_start_gets_a_word_and_the_right_cure() {
        let start = |ready_ms, longest_ms, mb| {
            let start = Start {
                ready_ms,
                frozen_ms: longest_ms,
                longest_ms,
                mb,
                ..Start::default()
            };
            start.judged().findings
        };
        assert!(start(900, 150, 2.0).is_empty());
        let made = start(5000, 4800, 2.0);
        assert!(
            made[0].contains("make models") && made[1].contains("4800 ms"),
            "{made:?}"
        );
        let loaded = start(5000, 100, 30.0);
        assert!(
            loaded[0].contains("smaller files") && loaded[1].contains("30.0 MB"),
            "{loaded:?}"
        );
    }

    #[test]
    fn a_difference_counts_when_it_is_larger_than_the_noise() {
        let says = |a: &[f64], b: &[f64]| compare(&readings(a), &readings(b)).says;
        assert_eq!(
            says(&[4.0, 4.1, 3.9], &[8.0, 8.3, 7.9]),
            "this one is 50 % faster"
        );
        assert_eq!(
            says(&[8.0, 8.3, 7.9], &[4.0, 4.1, 3.9]),
            "this one takes 100 % longer"
        );
        assert!(says(&[4.0, 6.0, 5.0], &[5.5, 4.5, 7.0]).starts_with("no difference"));
        assert!(says(&[5.0, 5.0], &[5.01, 5.01]).starts_with("no difference"));
    }
}
