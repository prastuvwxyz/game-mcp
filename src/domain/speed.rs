//! Which of two builds of a game is faster, and is the difference more than noise?

use serde::{Deserialize, Serialize};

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
