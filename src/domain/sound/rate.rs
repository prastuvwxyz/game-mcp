//! From the samples of a recording to ours: a phone records 48000 in a second, a good microphone 96000.

use std::f32::consts::PI;

use super::RATE;

/// Waves of the sine on each side. More is cleaner and slower.
const WAVES: f64 = 16.0;

/// The same sound with [`RATE`] samples in a second.
pub fn to_our_rate(samples: Vec<f32>, rate: u32) -> Vec<f32> {
    if rate == RATE || rate == 0 {
        return samples;
    }
    let step = f64::from(rate) / f64::from(RATE);
    // Tones that ours cannot hold are taken out first, or they come back as others.
    let keep = (1.0 / step).min(1.0) * 0.97;
    let reach = WAVES / keep;
    let count = (samples.len() as f64 / step) as usize;
    (0..count)
        .map(|i| {
            let place = i as f64 * step;
            let from = (place - reach).ceil().max(0.0) as usize;
            let to = ((place + reach) as usize + 1).min(samples.len());
            samples[from..to]
                .iter()
                .enumerate()
                .map(|(k, it)| {
                    let away = (from + k) as f64 - place;
                    let turn = (away * keep) as f32 * PI;
                    let wave = if turn.abs() < 1e-4 {
                        1.0
                    } else {
                        turn.sin() / turn
                    };
                    let window = 0.5 + 0.5 * ((away / reach) as f32 * PI).cos();
                    it * wave * window * keep as f32
                })
                .sum()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;
    use crate::domain::sound::{modes, peak};

    fn tone(hertz: f32, rate: u32) -> Vec<f32> {
        (0..rate)
            .map(|i| (TAU * hertz * i as f32 / rate as f32).sin())
            .collect()
    }

    #[test]
    fn a_tone_stays_as_high_and_as_loud() {
        for rate in [22_050, 48_000, 96_000] {
            let ours = to_our_rate(tone(1000.0, rate), rate);
            assert!(ours.len().abs_diff(RATE as usize) < 3, "{rate}");
            assert!((modes(&ours)[0].hertz - 1000.0).abs() < 2.0, "{rate}");
            assert!((peak(&ours[2000..40_000]) - 1.0).abs() < 0.02, "{rate}");
        }
    }

    #[test]
    fn a_tone_that_is_too_high_does_not_come_back_as_another() {
        let ours = to_our_rate(tone(30_000.0, 96_000), 96_000);
        assert!(peak(&ours[2000..40_000]) < 0.01);
    }
}
