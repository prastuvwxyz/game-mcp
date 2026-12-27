//! A long recording with many takes in it, cut into single ones.

use super::RATE_F;

/// Where a take begins and ends. All in seconds, but `least`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    /// Kept before the blow: a swing needs more than a shot.
    pub before: f32,
    /// Kept after it, unless the next one comes sooner.
    pub after: f32,
    /// Two blows closer than this are one.
    pub apart: f32,
    /// How loud a blow must be, as a share of the loudest.
    pub least: f32,
}

impl Default for Cut {
    fn default() -> Self {
        Self {
            before: 0.05,
            after: 1.0,
            apart: 0.4,
            least: 0.35,
        }
    }
}

/// 10 ms: short enough for a burst of shots.
const PART: usize = 441;
/// A blow is this much louder than what was just before it.
const JUMP: f32 = 1.8;
const SHORTEST: usize = 3000;

impl Cut {
    pub fn takes<'a>(&self, samples: &'a [f32]) -> Vec<&'a [f32]> {
        let count = |seconds: f32| (seconds * RATE_F) as usize;
        let heights = samples.chunks(PART).map(super::peak).collect::<Vec<_>>();
        let top = heights.iter().copied().fold(0.0, f32::max);
        let mut blows: Vec<usize> = Vec::new();
        // A loop, not a filter: whether it counts depends on the one before.
        for (i, &height) in heights.iter().enumerate() {
            let before = heights[i.saturating_sub(8)..i.saturating_sub(1)]
                .iter()
                .copied()
                .fold(0.0, f32::max);
            let is_far = blows
                .last()
                .is_none_or(|last| (i - last) * PART > count(self.apart));
            if height > self.least * top && height >= JUMP * before && is_far {
                blows.push(i);
            }
        }
        blows
            .iter()
            .enumerate()
            .map(|(k, &i)| {
                let next = blows.get(k + 1).map_or(samples.len(), |&next| {
                    (next * PART).saturating_sub(count(self.before))
                });
                let begins = (i * PART).saturating_sub(count(self.before));
                let ends = (i * PART)
                    .saturating_add(count(self.after))
                    .min(next)
                    .max(begins);
                &samples[begins..ends]
            })
            .filter(|take| take.len() >= SHORTEST)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Clicks that fade, at these seconds.
    fn shots(at: &[f32], long: f32) -> Vec<f32> {
        let mut samples = vec![0.001; (long * RATE_F) as usize];
        for at in at {
            let begins = (at * RATE_F) as usize;
            for (i, it) in samples[begins..].iter_mut().enumerate() {
                *it += (-(i as f32) / 900.0).exp() * if i % 2 == 0 { 0.8 } else { -0.8 };
            }
        }
        samples
    }

    #[test]
    fn every_shot_becomes_a_take_that_begins_just_before_it() {
        let samples = shots(&[0.5, 1.5, 3.0], 4.0);
        let takes = Cut::default().takes(&samples);
        assert_eq!(takes.len(), 3);
        for take in takes {
            let lands = super::super::loudest_at(take) as f32 / RATE_F;
            assert!((lands - 0.05).abs() < 0.015, "{lands}");
        }
    }

    #[test]
    fn a_take_ends_before_the_next_begins() {
        let samples = shots(&[0.5, 0.6, 0.7], 2.0);
        let burst = Cut {
            before: 0.03,
            apart: 0.05,
            ..Cut::default()
        };
        let takes = burst.takes(&samples);
        assert_eq!(takes.len(), 3);
        assert!(takes[0].len() < (0.11 * RATE_F) as usize);
        assert_eq!(Cut::default().takes(&samples).len(), 1);
    }

    #[test]
    fn silence_has_no_takes() {
        assert!(Cut::default().takes(&[0.0; 50_000]).is_empty());
        assert!(Cut::default().takes(&[]).is_empty());
    }

    #[test]
    fn the_rest_can_be_kept_whole() {
        let whole = Cut {
            after: f32::INFINITY,
            ..Cut::default()
        };
        let samples = shots(&[0.5], 2.0);
        assert!(whole.takes(&samples)[0].len() > (1.5 * RATE_F) as usize);
    }
}
