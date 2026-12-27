//! Which tones are in a recording.

use std::f32::consts::{PI, TAU};

use super::{RATE, RATE_F, peak};

/// One tone in which a thing rings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mode {
    pub hertz: f32,
    pub loud: f32,
    /// Seconds until it is 60 dB softer.
    pub rings: f32,
}

const MOST_MODES: usize = 48;
const LOWEST: f32 = 40.0;
const HIGHEST: f32 = 16_000.0;
/// Two tones closer than this are one.
const APART: f32 = 12.0;

/// The tones after the blow, the loudest first.
pub fn modes(samples: &[f32]) -> Vec<Mode> {
    // The blow itself is noise; the thing rings after it.
    let begins = samples
        .iter()
        .position(|it| it.abs() > 0.5 * peak(samples))
        .unwrap_or(0);
    let after = &samples[(begins + RATE as usize / 200).min(samples.len() / 2)..];
    let size = 1 << 16;
    let taken = after.len().min(size);
    let mut line = after[..taken]
        .iter()
        .enumerate()
        .map(|(i, it)| (it * (0.5 + 0.5 * (PI * i as f32 / taken as f32).cos()), 0.0))
        .collect::<Vec<_>>();
    line.resize(size, (0.0, 0.0));
    fourier(&mut line, false);
    let height = |i: usize| line[i].0.hypot(line[i].1);
    let step = RATE_F / size as f32;
    let (low, high) = ((LOWEST / step) as usize, (HIGHEST / step) as usize);
    let mut tops = (low..high)
        .filter(|&i| height(i) > height(i - 1) && height(i) >= height(i + 1))
        .collect::<Vec<_>>();
    tops.sort_by(|&a, &b| height(b).total_cmp(&height(a)));
    let floor = tops.first().map_or(0.0, |&i| height(i)) * 0.002;
    let mut found: Vec<Mode> = Vec::new();
    // A loop, not a filter: what is taken depends on what was taken before.
    for hertz in tops
        .into_iter()
        .take_while(|&i| height(i) > floor)
        .map(|i| i as f32 * step)
    {
        if found.iter().all(|it| (it.hertz - hertz).abs() > APART) {
            found.push(listen(after, hertz));
            if found.len() == MOST_MODES {
                break;
            }
        }
    }
    found
}

/// How loud one tone is at the start, and how quickly it fades.
fn listen(samples: &[f32], hertz: f32) -> Mode {
    const PART: usize = 2048;
    let heights = samples
        .as_chunks::<PART>()
        .0
        .iter()
        .take(24)
        .map(|part| {
            let (re, im) = part
                .iter()
                .enumerate()
                .fold((0.0, 0.0), |(re, im), (i, it)| {
                    let window = 0.5 - 0.5 * (TAU * i as f32 / PART as f32).cos();
                    let turn = TAU * hertz * i as f32 / RATE_F;
                    (re + it * window * turn.cos(), im + it * window * turn.sin())
                });
            f32::hypot(re, im) * 4.0 / PART as f32
        })
        .collect::<Vec<_>>();
    let first = heights.first().copied().unwrap_or(0.0).max(1e-6);
    // Only while it is still well above the noise.
    let points = heights
        .iter()
        .take_while(|&&it| it > first * 0.03)
        .enumerate()
        .map(|(i, it)| (i as f32 * PART as f32 / RATE_F, it.max(1e-6).ln()))
        .collect::<Vec<_>>();
    let count = points.len() as f32;
    let (x, y) = points.iter().fold((0.0, 0.0), |(x, y), it| {
        (x + it.0 / count, y + it.1 / count)
    });
    let (over, under) = points.iter().fold((0.0, 0.0), |(over, under), it| {
        (over + (it.0 - x) * (it.1 - y), under + (it.0 - x).powi(2))
    });
    let slope = if under > 0.0 { over / under } else { -60.0 };
    Mode {
        hertz,
        loud: first,
        rings: (-6.908 / slope.min(-0.5)).clamp(0.03, 6.0),
    }
}

/// The share of the energy above a tone.
pub(super) fn share_above(samples: &[f32], hertz: f32) -> f32 {
    let size = samples.len().next_power_of_two().max(2);
    let mut line = samples.iter().map(|&it| (it, 0.0)).collect::<Vec<_>>();
    line.resize(size, (0.0, 0.0));
    fourier(&mut line, false);
    let split = ((hertz / RATE_F * size as f32) as usize).min(size / 2);
    let energy = |part: &[(f32, f32)]| part.iter().map(|it| it.0 * it.0 + it.1 * it.1).sum::<f32>();
    let (below, above) = (energy(&line[..split]), energy(&line[split..size / 2]));
    above / (below + above).max(1e-12)
}

/// What a sound becomes inside of another one.
pub(super) fn convolve(a: &[f32], b: &[f32]) -> Vec<f32> {
    let long = a.len() + b.len();
    let size = long.next_power_of_two();
    let ready = |it: &[f32]| {
        let mut line = it.iter().map(|&it| (it, 0.0)).collect::<Vec<_>>();
        line.resize(size, (0.0, 0.0));
        fourier(&mut line, false);
        line
    };
    let (a, b) = (ready(a), ready(b));
    let mut both = a
        .iter()
        .zip(&b)
        .map(|(a, b)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0))
        .collect::<Vec<_>>();
    fourier(&mut both, true);
    both.truncate(long);
    both.into_iter().map(|it| it.0 / size as f32).collect()
}

/// The fast Fourier transform, in place. The length must be a power of two.
fn fourier(line: &mut [(f32, f32)], is_back: bool) {
    let size = line.len();
    let bits = size.trailing_zeros();
    for i in 0..size {
        let other = i.reverse_bits() >> (usize::BITS - bits);
        if i < other {
            line.swap(i, other);
        }
    }
    let side = if is_back { TAU } else { -TAU } as f64;
    let mut half = 1;
    while half < size {
        // Its own sine for each step: turning a number again and again drifts.
        let turns = (0..half)
            .map(|i| (side * i as f64 / (2 * half) as f64).sin_cos())
            .map(|(sin, cos)| (cos as f32, sin as f32))
            .collect::<Vec<_>>();
        for part in line.chunks_exact_mut(2 * half) {
            let (left, right) = part.split_at_mut(half);
            for ((a, b), turn) in left.iter_mut().zip(right).zip(&turns) {
                let t = (b.0 * turn.0 - b.1 * turn.1, b.0 * turn.1 + b.1 * turn.0);
                (*a, *b) = ((a.0 + t.0, a.1 + t.1), (a.0 - t.0, a.1 - t.1));
            }
        }
        half *= 2;
    }
}
