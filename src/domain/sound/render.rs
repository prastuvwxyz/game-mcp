//! From a recipe to samples.

use std::{
    collections::BTreeMap,
    f32::consts::{PI, TAU},
};

use anyhow::{Context, Result, ensure};

use super::{
    PEAK, RATE_F, Recording, loud_to_the_ear, loudest_at, loudest_moment, made, peak,
    recipe::{Inside, Layer, MOST_SECONDS, Room, Sound, Way},
    spectrum::convolve,
};
use crate::domain::random::Dice;

type Things = BTreeMap<String, Vec<Recording>>;

impl Sound {
    /// One version. The same numbers give the same samples.
    pub fn render(&self, things: &Things, seed: u64, version: u32) -> Result<Vec<f32>> {
        let mut dice = Dice::new(seed, u64::from(version));
        let mut mixed = Vec::new();
        for (place, layer) in self.layers.iter().enumerate() {
            let from = if layer.way.is_made() {
                None
            } else {
                Some(find(things, &layer.from, version, place)?)
            };
            for (i, at) in layer.begins().enumerate() {
                // No two blows of a hand are the same.
                let size = layer.size * dice.between(0.93, 1.07);
                let loud = layer.loud * layer.less.powi(i as i32) * dice.between(0.6, 1.0);
                let samples = layer.sound(from, size, &mut dice);
                let Some(lands) = layer.lands.or(layer.hits) else {
                    add(&mut mixed, &samples, at, loud);
                    continue;
                };
                let top = if layer.hits.is_some() {
                    // Its loudest sample is 1.
                    samples.iter().position(|it| it.abs() >= 0.3).unwrap_or(0)
                } else {
                    loudest_at(&samples)
                };
                let begins = seconds(lands + at - layer.at);
                // What comes too early for the moment is cut off.
                let early = top.saturating_sub(begins);
                let mut samples = samples;
                if early > 0 {
                    // Softly, or the cut itself is heard as a click.
                    fade_in(&mut samples[early..], begins.min(44));
                }
                let at = begins.saturating_sub(top) as f32 / RATE_F;
                add(&mut mixed, &samples[early..], at, loud);
            }
        }
        if let Some(inside) = &self.inside {
            mixed = inside.around(&mixed, find(things, &inside.from, version, 0)?);
        }
        if let Some(room) = &self.room {
            mixed = room.around(&mixed, &mut dice);
        }
        finish(&mut mixed, self.push);
        if let Some(level) = self.level {
            // Never above full: what has one high peak stays softer than asked.
            let even = 10.0_f32.powf(level / 20.0) / loud_to_the_ear(&mixed).max(1e-6);
            let most = PEAK / peak(&mixed).max(1e-6);
            mixed.iter_mut().for_each(|it| *it *= even.min(most));
        }
        mixed.iter_mut().for_each(|it| *it *= self.loud);
        ensure!(peak(&mixed) > 0.0, "nothing is heard");
        Ok(mixed)
    }
}

/// Each version takes the next recording. When all were used, every layer starts one further on, so that two
/// layers do not meet in the same pairs again.
fn find<'a>(things: &'a Things, name: &str, version: u32, place: usize) -> Result<&'a Recording> {
    things
        .get(name)
        .filter(|all| !all.is_empty())
        .map(|all| {
            let turn = version.saturating_sub(1) as usize;
            &all[(turn + turn / all.len() * place) % all.len()]
        })
        .with_context(|| format!("there is no recording `{name}`"))
}

impl Layer {
    /// One blow, its loudest sample is 1.
    fn sound(&self, from: Option<&Recording>, size: f32, dice: &mut Dice) -> Vec<f32> {
        let mut samples = match (self.way, from) {
            (Way::Strike, Some(from)) => self.strike(from, size, dice),
            (Way::Rub, Some(from)) => self.rub(from, size, dice),
            (Way::Play, Some(from)) => self.play(from, size, dice),
            _ => {
                let count = seconds(self.long.unwrap_or(0.4));
                let mut samples = made::make(self, count, dice);
                self.swells(&mut samples);
                samples
            }
        };
        if self.backwards {
            samples.reverse();
        }
        let loudest = peak(&samples).max(1e-6);
        samples.iter_mut().for_each(|it| *it /= loudest);
        samples
    }

    fn strike(&self, from: &Recording, size: f32, dice: &mut Dice) -> Vec<f32> {
        // The longer the mallet touches, the fewer high tones it wakes.
        let touch = 0.0002 + 0.005 * (1.0 - self.hard).powi(2) * size.sqrt();
        let open = 1.0 - self.damp;
        let modes = from
            .modes()
            .iter()
            .map(|mode| {
                let hertz = mode.hertz / size * dice.between(0.997, 1.003);
                let loud =
                    mode.loud * dice.between(0.75, 1.0) / (1.0 + (hertz * touch * 2.0).powi(2));
                // A hand stops the high tones first.
                let held = 0.012 + 40.0 / (hertz + 400.0);
                let rings = mode.rings * size.sqrt();
                (hertz, loud, rings.min(held + rings * open * open))
            })
            .filter(|&(hertz, ..)| (25.0..RATE_F * 0.45).contains(&hertz))
            .collect::<Vec<_>>();
        let longest = modes.iter().map(|it| it.2).fold(0.02, f32::max);
        let count = seconds(self.long.unwrap_or(longest).min(8.0));
        let mut samples = vec![0.0; count];
        for (hertz, loud, rings) in modes {
            let fade = (-6.908 / (rings * RATE_F)).exp();
            let (mut turn, mut now) = (0.0_f32, loud);
            for (i, sample) in samples.iter_mut().enumerate() {
                *sample += now * turn.sin();
                now *= fade;
                turn = (turn + TAU * hertz * self.bent(i, count) / RATE_F) % TAU;
            }
        }
        let rise = seconds(touch).max(1);
        for (i, it) in samples.iter_mut().take(rise).enumerate() {
            *it *= 0.5 - 0.5 * (PI * i as f32 / rise as f32).cos();
        }
        fade_out(&mut samples, 0.004);
        samples
    }

    fn rub(&self, from: &Recording, size: f32, dice: &mut Dice) -> Vec<f32> {
        let count = seconds(self.long.unwrap_or(0.4));
        // Skin catches and slips: hard is a dry stick, soft a cloth.
        let slips = (0..count)
            .map(|_| {
                let noise = dice.between(-1.0, 1.0);
                let is_caught = dice.between(0.0, 1.0) < self.hard * 0.97;
                if is_caught { 0.0 } else { noise }
            })
            .collect::<Vec<_>>();
        let mut samples = vec![0.0; count];
        for mode in from.modes() {
            let hertz = mode.hertz / size;
            // The square root: when rubbed, the soft tones of a thing come forward.
            let loud = mode.loud.sqrt();
            let rings = mode.rings.min(0.02 + 0.6 * (1.0 - self.damp).powi(2));
            let fade = (-6.908 / (rings * RATE_F)).exp();
            let (mut re, mut im) = (0.0_f32, 0.0_f32);
            for (i, sample) in samples.iter_mut().enumerate() {
                let now = hertz * self.bent(i, count);
                if !(25.0..RATE_F * 0.45).contains(&now) {
                    continue;
                }
                let (sin, cos) = (TAU * now / RATE_F).sin_cos();
                (re, im) = (
                    (re * cos - im * sin) * fade + slips[i],
                    (re * sin + im * cos) * fade,
                );
                *sample += im * loud * (1.0 - fade).sqrt();
            }
        }
        self.swells(&mut samples);
        samples
    }

    /// Softly up to its loudest moment, and down again.
    fn swells(&self, samples: &mut [f32]) {
        let count = samples.len();
        let top =
            (self.swell * count as f32).clamp(44.0_f32.min(count as f32 / 2.0), count as f32 - 1.0);
        for (i, it) in samples.iter_mut().enumerate() {
            let i = i as f32;
            let share = if i < top {
                i / top
            } else {
                (count as f32 - i) / (count as f32 - top)
            };
            *it *= share * share;
        }
    }

    fn play(&self, from: &Recording, size: f32, dice: &mut Dice) -> Vec<f32> {
        let source = &from.samples;
        // From the middle of a recording, never twice the same moment.
        let place = if self.start > 0.0 {
            self.start + dice.between(0.0, 0.25)
        } else {
            0.0
        };
        // f64: half a minute in, an f32 rounds each step, and the sound gets another height.
        let mut place = f64::from(place * RATE_F);
        let left = (source.len() as f32 - place as f32).max(0.0) * size / RATE_F;
        let count = seconds(
            self.long
                .unwrap_or(left)
                .min(left)
                .clamp(0.005, MOST_SECONDS),
        );
        let mut samples = Vec::with_capacity(count);
        // A loop, not a map: how fast it goes changes on the way.
        for i in 0..count {
            samples.push(between(source, place));
            place += f64::from(self.bent(i, count) / size);
        }
        fade_in(&mut samples, 44);
        // A hand on it: it dies away, as gravel comes to rest.
        for (i, it) in samples.iter_mut().enumerate() {
            *it *= (1.0 - i as f32 / count as f32).powf(self.damp * 3.0);
        }
        fade_out(&mut samples, 0.01);
        samples
    }

    /// How much higher it is by now.
    fn bent(&self, i: usize, count: usize) -> f32 {
        if self.bend == 0.0 {
            return 1.0;
        }
        (self.bend / 12.0 * i as f32 / count as f32).exp2()
    }
}

impl Room {
    fn around(&self, dry: &[f32], dice: &mut Dice) -> Vec<f32> {
        let count = seconds(self.long);
        let mut soft = 0.0_f32;
        // Walls take the high tones first, so the echo gets darker while it fades.
        let tail = (0..count)
            .map(|i| {
                let share = i as f32 / count as f32;
                soft += (dice.between(-1.0, 1.0) - soft) * (0.65 - 0.55 * share);
                soft * (-6.9 * share).exp() * (i as f32 / 400.0).min(1.0)
            })
            .collect::<Vec<_>>();
        beside(dry, &tail, self.loud)
    }
}

impl Inside {
    fn around(&self, dry: &[f32], thing: &Recording) -> Vec<f32> {
        let count = seconds(thing.samples.len() as f32 / RATE_F * self.size).min(seconds(3.0));
        let tail = (0..count)
            .map(|i| between(&thing.samples, i as f64 / f64::from(self.size)))
            .collect::<Vec<_>>();
        beside(dry, &tail, self.loud)
    }
}

/// The sound, and what comes back of it.
fn beside(dry: &[f32], tail: &[f32], loud: f32) -> Vec<f32> {
    let mut wet = convolve(dry, tail);
    let even = loudest_moment(dry) / loudest_moment(&wet).max(1e-9);
    wet.iter_mut().for_each(|it| *it *= even * loud);
    add(&mut wet, dry, 0.0, 1.0);
    wet
}

/// Between two samples, on a curve through four of them.
fn between(samples: &[f32], place: f64) -> f32 {
    let i = place.floor();
    let share = (place - i) as f32;
    let at = |by: isize| {
        usize::try_from(i as isize + by)
            .ok()
            .and_then(|i| samples.get(i))
            .copied()
            .unwrap_or(0.0)
    };
    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
    let one = 0.5 * (c - a);
    let two = a - 2.5 * b + 2.0 * c - 0.5 * d;
    let three = 0.5 * (d - a) + 1.5 * (b - c);
    ((three * share + two) * share + one) * share + b
}

fn add(all: &mut Vec<f32>, more: &[f32], at: f32, loud: f32) {
    let begins = seconds(at);
    if all.len() < begins + more.len() {
        all.resize(begins + more.len(), 0.0);
    }
    all[begins..]
        .iter_mut()
        .zip(more)
        .for_each(|(all, more)| *all += more * loud);
}

fn seconds(it: f32) -> usize {
    (it * RATE_F) as usize
}

fn fade_in(samples: &mut [f32], count: usize) {
    for (i, it) in samples.iter_mut().take(count).enumerate() {
        *it *= i as f32 / count as f32;
    }
}

fn fade_out(samples: &mut [f32], long: f32) {
    let count = seconds(long).clamp(1, samples.len().max(1));
    let begins = samples.len().saturating_sub(count);
    for (i, it) in samples[begins..].iter_mut().enumerate() {
        *it *= 1.0 - i as f32 / count as f32;
    }
}

/// Takes away what no speaker plays, presses it, cuts the silence at the end, and sets the level.
fn finish(samples: &mut Vec<f32>, push: f32) {
    let keep = (-TAU * 30.0 / RATE_F).exp();
    let (mut before, mut now) = (0.0, 0.0);
    for it in samples.iter_mut() {
        now = keep * (now + *it - before);
        before = std::mem::replace(it, now);
    }
    let loudest = peak(samples).max(1e-9);
    if push > 0.0 {
        let hard = 1.0 + push * 7.0;
        samples
            .iter_mut()
            .for_each(|it| *it = (*it / loudest * hard).tanh());
    }
    let loudest = peak(samples).max(1e-9);
    let last = samples
        .iter()
        .rposition(|it| it.abs() > loudest * 0.001)
        .map_or(0, |i| i + 1);
    samples.truncate(last);
    samples.iter_mut().for_each(|it| *it *= PEAK / loudest);
    fade_out(samples, 0.005);
}
