//! What no thing gives: air, sparks, bubbles, and the ring of magic.

use std::f32::consts::TAU;

use super::{
    RATE_F,
    recipe::{Layer, Way},
};
use crate::domain::random::Dice;

/// Its samples before the swell.
pub(super) fn make(layer: &Layer, count: usize, dice: &mut Dice) -> Vec<f32> {
    match layer.way {
        Way::Crackle => crackle(layer, count, dice),
        Way::Bubble => bubble(layer, count, dice),
        Way::Glow => glow(layer, count, dice),
        _ => air(layer, count, dice),
    }
}

/// The tone at a moment: from `tone` to `to`.
fn tone(layer: &Layer, i: usize, count: usize) -> f32 {
    let to = layer.to.unwrap_or(layer.tone);
    layer.tone * (to / layer.tone).powf(i as f32 / count as f32)
}

/// Noise through an opening that moves: wind, a swing, the roar of a fire.
fn air(layer: &Layer, count: usize, dice: &mut Dice) -> Vec<f32> {
    let hold = 1.0 / (0.7 + 14.0 * (1.0 - layer.wide).powi(2));
    let (mut low, mut band) = (0.0_f32, 0.0_f32);
    let mut now = 1.0_f32;
    let mut goal = 1.0_f32;
    // A flame flickers about 20 times a second.
    let every = (RATE_F / 22.0) as usize;
    (0..count)
        .map(|i| {
            if i % every == 0 {
                goal = 1.0 - layer.flutter * dice.between(0.0, 1.0);
            }
            now += (goal - now) * 0.002;
            let g = (std::f32::consts::PI * (tone(layer, i, count) / RATE_F).min(0.45)).tan();
            // The filter of Zavalishin: it stays whole while it moves.
            let high = (dice.between(-1.0, 1.0) - (hold + g) * band - low) / (1.0 + g * (g + hold));
            let middle = g * high + band;
            band = g * high + middle;
            let bottom = g * middle + low;
            low = g * middle + bottom;
            middle * now
        })
        .collect()
}

/// Many tiny breaks: embers, ice, gravel, sparks.
fn crackle(layer: &Layer, count: usize, dice: &mut Dice) -> Vec<f32> {
    let mut samples = vec![0.0; count];
    let chance = layer.density / RATE_F;
    for i in 0..count {
        if dice.between(0.0, 1.0) >= chance {
            continue;
        }
        let hertz = tone(layer, i, count) * (dice.between(-1.0, 1.0) * layer.wide * 1.6).exp2();
        let loud = dice.between(0.1, 1.0).powi(3);
        let long = 0.0008 + 0.006 * (1.0 - layer.hard);
        let phase = dice.between(0.0, TAU);
        for (k, it) in samples[i..]
            .iter_mut()
            .take((long * 5.0 * RATE_F) as usize)
            .enumerate()
        {
            let t = k as f32 / RATE_F;
            *it += loud * (TAU * hertz * t + phase).sin() * (-t / long).exp();
        }
    }
    samples
}

/// Bubbles in water: each one rings, higher and higher while it rises.
fn bubble(layer: &Layer, count: usize, dice: &mut Dice) -> Vec<f32> {
    let mut samples = vec![0.0; count];
    let chance = layer.density / RATE_F;
    for i in 0..count {
        if i > 0 && dice.between(0.0, 1.0) >= chance {
            continue;
        }
        let hertz = tone(layer, i, count) * (dice.between(-1.0, 1.0) * layer.wide * 1.5).exp2();
        // A small bubble is high and soon over.
        let long = (14.0 / hertz).clamp(0.004, 0.09);
        let loud = dice.between(0.2, 1.0).powi(2);
        let rise = dice.between(0.3, 1.6);
        let mut turn = 0.0_f32;
        for (k, it) in samples[i..]
            .iter_mut()
            .take((long * 6.0 * RATE_F) as usize)
            .enumerate()
        {
            let t = k as f32 / RATE_F / long;
            turn += TAU * hertz * (1.0 + rise * t * 0.35) / RATE_F;
            *it += loud * turn.sin() * (-t).exp() * (t * 12.0).min(1.0);
        }
    }
    samples
}

/// Tones that turn each other: crystal, holy light, a curse, lightning when it wobbles.
fn glow(layer: &Layer, count: usize, dice: &mut Dice) -> Vec<f32> {
    // Many voices a little apart sound wide; one sounds like a test tone.
    let mut voices = (0..5)
        .map(|_| {
            (
                dice.between(0.992, 1.008),
                dice.between(0.0, TAU),
                dice.between(0.0, TAU),
            )
        })
        .collect::<Vec<_>>();
    let every = (RATE_F * 0.011) as usize;
    let mut jump = 1.0_f32;
    let shimmer = dice.between(5.0, 8.0);
    (0..count)
        .map(|i| {
            if layer.wobble > 0.0 && i % every == 0 {
                jump = (dice.between(-1.0, 1.0) * layer.wobble * 2.0).exp2();
            }
            let hertz = (tone(layer, i, count) * jump).min(RATE_F * 0.3);
            let share = i as f32 / count as f32;
            let bright = layer.hard * 5.0 * (1.0 - 0.7 * share);
            let trembles =
                1.0 - layer.flutter * (0.5 + 0.5 * (TAU * shimmer * i as f32 / RATE_F).sin());
            voices
                .iter_mut()
                .map(|(by, carrier, turner)| {
                    *turner = (*turner + TAU * hertz * *by * layer.ratio / RATE_F) % TAU;
                    *carrier = (*carrier + TAU * hertz * *by / RATE_F) % TAU;
                    (*carrier + bright * turner.sin()).sin()
                })
                .sum::<f32>()
                * trembles
        })
        .collect()
}
