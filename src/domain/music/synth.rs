//! Notes without a recording: waves, a filter that opens and closes, a plucked string.

use std::f32::consts::{PI, TAU};

use super::{
    Stereo,
    song::{Event, Player, Synth, Wave},
    takes::{HARD, strength},
    theory::{Pitch, hertz},
};
use crate::domain::{
    random::Dice,
    sound::{RATE, loudest_moment},
};

const RATE_F: f32 = RATE as f32;

/// Takes away what is above (or below) a height that may move. Two poles.
#[derive(Default, Clone, Copy)]
pub struct Filter {
    one: f32,
    two: f32,
}

impl Filter {
    /// What is below `hertz`, and what is above it. `bite` 0 to 1 whistles at the edge.
    pub fn split(&mut self, now: f32, hertz: f32, bite: f32) -> (f32, f32) {
        let g = (PI * (hertz / RATE_F).min(0.45)).tan();
        let k = 1.42 * (1.0 - bite) + 0.04;
        let high = (now - (g + k) * self.one - self.two) / (1.0 + g * (g + k));
        let middle = g * high + self.one;
        let low = g * middle + self.two;
        self.one = g * high + middle;
        self.two = g * middle + low;
        (low, high)
    }
}

/// Rounds the corner of a wave: a sharp one has tones that the file cannot hold.
fn corner(turn: f32, step: f32) -> f32 {
    if turn < step {
        let t = turn / step;
        t + t - t * t - 1.0
    } else if turn > 1.0 - step {
        let t = (turn - 1.0) / step;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

impl Synth {
    fn wave(&self, turn: f32, other: f32, step: f32, shakes: f32, dice: &mut Dice) -> f32 {
        match self.wave {
            Wave::Saw => 2.0 * turn - 1.0 - corner(turn, step),
            Wave::Square => {
                let up = if turn < self.width { 1.0 } else { -1.0 };
                up + corner(turn, step)
                    - corner((turn + 1.0 - self.width).fract(), step)
                    - (2.0 * self.width - 1.0)
            }
            Wave::Triangle => 1.0 - 4.0 * (turn - 0.5).abs(),
            Wave::Sine => (TAU * turn).sin(),
            Wave::Noise => dice.between(-1.0, 1.0),
            Wave::Fm => (TAU * turn + self.deep * shakes * (TAU * other).sin()).sin(),
            Wave::Pluck => 0.0,
        }
    }

    /// One note. `long`: seconds until the key is let go; `beat`: seconds of a beat; `at`: the beat it begins on.
    pub fn play(
        &self,
        player: &Player,
        event: &Event,
        long: f32,
        before: Option<Pitch>,
        beat: f32,
        dice: &mut Dice,
    ) -> Stereo {
        let (low, _) = player.places().unwrap_or((48.0, 72.0));
        let pitch = event.pitch.unwrap_or(low);
        let from = before.filter(|_| event.slides).unwrap_or(pitch);
        let release = player.release.unwrap_or(0.06);
        let long = if player.rings { self.fades * 2.5 } else { long };
        let count = ((long + release) * RATE_F) as usize;
        let glide = player.glide.unwrap_or(60.0) / 1000.0 * RATE_F;
        let gain = strength(event.force);
        let mut out = Stereo::silent(count);
        for voice in 0..self.voices {
            // -1 to 1.
            let side = if self.voices == 1 {
                0.0
            } else {
                voice as f32 / (self.voices - 1) as f32 * 2.0 - 1.0
            };
            let (left, right) = (
                ((1.0 - side * 0.8) / 2.0).sqrt(),
                ((1.0 + side * 0.8) / 2.0).sqrt(),
            );
            let mut turn = if self.voices > 1 {
                dice.between(0.0, 1.0)
            } else {
                0.0
            };
            let (mut other, mut below, mut filter, mut again) =
                (turn, 0.0_f32, Filter::default(), Filter::default());
            let string = if self.wave == Wave::Pluck {
                pluck(
                    hertz(pitch) * (side * self.apart / 1200.0).exp2(),
                    self.fades,
                    self.dark,
                    count,
                    dice,
                )
            } else {
                Vec::new()
            };
            for i in 0..count {
                let t = i as f32 / RATE_F;
                let mut now =
                    from + (pitch - from) * (i as f32 / glide).min(1.0) + side * self.apart / 100.0;
                now += self.drops * (-t / self.drop * 3.0).exp();
                if self.vibrato > 0.0 {
                    // A hand begins to tremble only when the note is held.
                    now += self.vibrato / 100.0
                        * (TAU * 5.3 * t).sin()
                        * ((t - 0.15) * 4.0).clamp(0.0, 1.0);
                }
                let step = hertz(now) / RATE_F;
                turn = (turn + step).fract();
                other = (other + step * self.ratio).fract();
                below = (below + step / 2.0).fract();
                let fading = (-t / self.fades * 3.0).exp();
                let mut sample = match string.get(i) {
                    Some(sample) => *sample,
                    None => self.wave(turn, other, step, fading.max(self.holds * 0.5), dice),
                };
                sample += self.sub * (TAU * below).sin();
                let opens = self.opens * (0.5 + 0.5 * event.force) * (-t / self.closes * 3.0).exp();
                let wobbles = if self.wobble > 0.0 {
                    // Counted from the start of the part, so that every note moves together.
                    -2.5 * (0.5 + 0.5 * (TAU * (event.at + t / beat) / self.wobble).cos())
                } else {
                    0.0
                };
                if self.dark < 17_000.0 || self.opens > 0.0 {
                    let edge = (self.dark * (opens + wobbles).exp2()).clamp(20.0, 18_000.0);
                    sample = again
                        .split(filter.split(sample, edge, self.bite).0, edge, 0.0)
                        .0;
                }
                let body = self.holds + (1.0 - self.holds) * fading;
                let rises = (t / player.attack.max(0.002)).min(1.0);
                let falls = if t < long {
                    1.0
                } else {
                    (1.0 - (t - long) / release).max(0.0)
                };
                let sample = sample * body * rises * falls;
                out.left[i] += sample * left;
                out.right[i] += sample * right;
            }
        }
        // As loud as a recording: the ear, not the numbers of the synth, sets the level.
        let even = gain * HARD / loudest_moment(&out.middle()).max(1e-5);
        out.scale(even);
        out
    }
}

/// A burst of noise that runs round in a ring as long as one turn of the wave, and loses its high tones on the way.
fn pluck(hertz: f32, fades: f32, dark: f32, count: usize, dice: &mut Dice) -> Vec<f32> {
    let turn = RATE_F / hertz - 0.5;
    let size = turn.ceil() as usize + 1;
    let mut filter = Filter::default();
    let mut ring = (0..size)
        .map(|_| filter.split(dice.between(-1.0, 1.0), dark, 0.0).0)
        .collect::<Vec<_>>();
    let keep = (-6.9 / (fades * 2.0 * hertz)).exp();
    let mut out = Vec::with_capacity(count);
    let share = turn.fract();
    let whole = turn as usize;
    for i in 0..count {
        let at = |back: usize| ring[(i + size * 2 - back) % size];
        let now = at(whole.max(1)) * (1.0 - share) + at((whole + 1).min(size)) * share;
        let next = at((whole + 1).min(size));
        ring[i % size] = keep * 0.5 * (now + next);
        out.push(now);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::sound::modes;

    fn note(synth: Synth, pitch: Pitch) -> Stereo {
        let event = Event {
            at: 0.0,
            long: 1.0,
            pitch: Some(pitch),
            force: 1.0,
            loud: 0.0,
            slides: false,
            place: 0,
        };
        synth.play(
            &Player::default(),
            &event,
            0.8,
            None,
            0.5,
            &mut Dice::new(1, 1),
        )
    }

    #[test]
    fn every_wave_has_its_height_and_the_same_loudness() {
        for wave in [
            Wave::Saw,
            Wave::Square,
            Wave::Triangle,
            Wave::Sine,
            Wave::Fm,
            Wave::Pluck,
        ] {
            let sound = note(
                Synth {
                    wave,
                    deep: 0.5,
                    fades: 2.0,
                    ..Synth::default()
                },
                69.0,
            )
            .middle();
            // The loudest tone: a wave that comes and goes leaves traces beside it.
            let found = modes(&sound)[0].hertz;
            // A string may be loudest an octave higher.
            let times = (found / 440.0).round().max(1.0);
            assert!((found / times - 440.0).abs() < 5.0, "{wave:?} {found}");
            assert!((loudest_moment(&sound) - HARD).abs() < 0.01, "{wave:?}");
        }
    }

    #[test]
    fn a_dark_sound_has_no_high_tones() {
        let high = |dark| {
            let sound = note(
                Synth {
                    dark,
                    ..Synth::default()
                },
                45.0,
            )
            .middle();
            crate::domain::sound::tell(&sound).bright
        };
        assert!(high(500.0) < 0.001 && high(18_000.0) > 0.005);
    }

    #[test]
    fn many_voices_are_wide() {
        let sound = note(
            Synth {
                voices: 5,
                ..Synth::default()
            },
            60.0,
        );
        assert!(
            sound
                .left
                .iter()
                .zip(&sound.right)
                .any(|(a, b)| (a - b).abs() > 0.05)
        );
    }
}
