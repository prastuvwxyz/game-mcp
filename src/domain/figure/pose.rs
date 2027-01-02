//! How a figure stands in each frame: joints from tables of a move, loose things from springs, cloth from a chain.
//!
//! Angles of arms, legs and weapon are measured in the world: 0 hangs straight down, 90 points forward.

use std::f32::consts::{PI, TAU};

use clap::ValueEnum;
use serde::Serialize;

use super::{
    Spot,
    outline::{Outline, distance, mix},
    paint::Mark,
    recipe::{Bone, Hold, Joints, Manner, Part, Recipe, Side, Stance, View},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Move {
    /// Stands and breathes, without an end.
    Idle,
    /// Two heavy steps, without an end.
    Walk,
    /// Two steps, without an end.
    Run,
    /// The legs of a jump, on the spot: the game lifts it.
    Jump,
    /// The second jump, in the air: once over, from the top of a jump into its fall.
    Flip,
    /// One blow from above with what is in the hand.
    Attack,
    /// The next blow, from below.
    Rise,
    /// The last blow: over the head in the air, and down.
    Spin,
    /// A blow in the air, from the top of a jump into its fall.
    Aerial,
    /// Down onto the enemy with the point first; it ends on the ground.
    Plunge,
    /// Out of a dash: the point far forward.
    Thrust,
    /// Out of a run: one long step, the blade over the shoulder and down.
    Cleave,
    /// Low and far forward, out of the way of a blow.
    Dash,
    /// Thrown back by a blow.
    Hurt,
    /// Onto the knees and down. Its last frame stays.
    Die,
}

type Track = [f32; 8];
/// Near, far.
type Pair = [Track; 2];

struct Table {
    seconds: f32,
    frames: u32,
    looped: bool,
    /// Begins in the pose of the move it comes out of, not as the figure stands.
    joins: bool,
    /// The moment of each key, as a share of the move.
    times: Track,
    lands: Option<f32>,
    lean: Track,
    /// How much of the lean the head follows.
    nod: f32,
    tip: Track,
    /// How far a half-turned body turns to the side it goes to, 0 to 1: the far arm and leg come nearer.
    turn: Track,
    thigh: Pair,
    knee: Pair,
    foot: Pair,
    arm: Pair,
    elbow: Pair,
    /// Near arm and elbow with a heavy thing in the hand, which keeps the arm low.
    armed: Option<[Track; 2]>,
    weapon: Track,
    /// How much the other hand holds the weapon too, 0 to 1.
    both_hands: Track,
    /// Shoulders and hips turn with the step.
    twist: f32,
    /// In legs: how far it goes ahead of its place, and comes back.
    ahead: Track,
    /// Turns over as a whole; less than 0 is forwards.
    roll: Track,
    /// The share of the move before the blow lands in which the blade leaves a trail.
    cuts: f32,
    /// When it leaves the ground, is at its highest, and touches the ground again, as shares of the move.
    air: Option<[f32; 3]>,
    /// Does not get up again: any part of the body can lie on the ground.
    stays: bool,
    /// Both feet off the ground, 0 to 1.
    flight: Track,
    /// How fast it goes down, -1 (thrown up) to 1 (a fall): hair and cloth stay behind.
    falls: Track,
    /// How hard the air pulls loose things back, and how much it changes with each step.
    wind: [f32; 2],
    weight: f32,
}

const EVEN: Track = [0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875];

/// The far side does the same half a turn later.
const fn turned(track: Track) -> Pair {
    let [a, b, c, d, e, f, g, h] = track;
    [track, [e, f, g, h, a, b, c, d]]
}

const IDLE: Table = Table {
    seconds: 2.0,
    frames: 16,
    looped: true,
    joins: false,
    times: EVEN,
    lands: None,
    lean: [4.0, 4.8, 5.6, 5.8, 5.4, 4.6, 3.8, 3.6],
    nod: 0.35,
    turn: [0.0; 8],
    armed: None,
    twist: 0.0,
    ahead: [0.0; 8],
    roll: [0.0; 8],
    cuts: 0.15,
    falls: [0.0; 8],
    air: None,
    stays: false,
    tip: [2.0, 2.2, 2.4, 2.4, 2.2, 2.0, 1.8, 1.8],
    thigh: [[-7.0; 8], [15.0, 15.4, 15.8, 16.0, 15.8, 15.4, 15.0, 14.8]],
    knee: [
        [7.0, 7.6, 8.2, 8.4, 8.0, 7.4, 6.8, 6.6],
        [17.0, 17.8, 18.6, 18.8, 18.4, 17.6, 16.8, 16.6],
    ],
    foot: [[0.0; 8], [0.0; 8]],
    arm: [
        [-8.0, -7.4, -6.6, -6.2, -6.6, -7.4, -8.2, -8.4],
        [6.0, 6.8, 7.6, 7.8, 7.4, 6.6, 5.8, 5.6],
    ],
    elbow: [
        [30.0, 31.0, 32.0, 32.4, 31.8, 30.8, 29.8, 29.4],
        [34.0, 35.0, 36.0, 36.4, 35.8, 34.8, 33.8, 33.4],
    ],
    weapon: [62.0, 62.8, 63.6, 64.0, 63.6, 62.8, 62.0, 61.6],
    both_hands: [0.0; 8],
    flight: [0.0; 8],
    wind: [260.0, 160.0],
    weight: 1100.0,
};

const RUN: Table = Table {
    seconds: 0.9,
    frames: 20,
    looped: true,
    times: EVEN,
    lands: None,
    lean: [27.0, 30.0, 26.0, 22.0, 27.0, 30.0, 26.0, 22.0],
    tip: [17.0, 17.0, 13.0, 9.0, 10.0, 14.0, 13.0, 12.0],
    thigh: turned([38.0, 27.0, 3.0, -23.0, -32.0, -9.0, 31.0, 50.0]),
    knee: turned([15.0, 42.0, 33.0, 16.0, 46.0, 98.0, 112.0, 66.0]),
    foot: turned([14.0, 0.0, 0.0, -30.0, -66.0, -84.0, -44.0, 2.0]),
    arm: turned([-40.0, -28.0, 2.0, 32.0, 44.0, 32.0, 2.0, -28.0]),
    elbow: turned([72.0, 74.0, 82.0, 90.0, 94.0, 90.0, 82.0, 74.0]),
    weapon: [65.0, 67.0, 71.0, 75.0, 77.0, 75.0, 71.0, 67.0],
    flight: [0.3, 0.0, 0.0, 0.5, 0.3, 0.0, 0.0, 0.5],
    wind: [1500.0, 500.0],
    weight: 650.0,
    turn: [0.6; 8],
    armed: Some([
        [-67.0, -62.0, -50.0, -38.0, -33.0, -38.0, -50.0, -62.0],
        [74.0, 76.0, 68.0, 60.0, 57.0, 60.0, 68.0, 74.0],
    ]),
    twist: 1.0,
    ..IDLE
};

/// A heavy step: the foot rolls from heel to toe, and one is always on the ground.
const WALK: Table = Table {
    seconds: 1.15,
    frames: 20,
    lean: [5.0, 6.0, 5.0, 4.0, 5.0, 6.0, 5.0, 4.0],
    tip: [3.0; 8],
    turn: [0.45; 8],
    thigh: turned([25.0, 19.0, 5.0, -9.0, -20.0, -14.0, 14.0, 28.0]),
    knee: turned([3.0, 13.0, 7.0, 4.0, 16.0, 46.0, 54.0, 24.0]),
    foot: turned([16.0, 1.0, 0.0, -4.0, -24.0, -46.0, -26.0, 8.0]),
    arm: turned([-22.0, -17.0, -3.0, 13.0, 20.0, 15.0, 0.0, -16.0]),
    elbow: turned([16.0, 18.0, 23.0, 29.0, 32.0, 29.0, 23.0, 18.0]),
    armed: Some([
        [-19.0, -17.0, -12.0, -7.0, -5.0, -7.0, -12.0, -17.0],
        [18.0, 19.0, 21.0, 23.0, 24.0, 23.0, 21.0, 19.0],
    ]),
    weapon: [60.0, 61.0, 63.0, 65.0, 66.0, 65.0, 63.0, 61.0],
    twist: 0.6,
    wind: [620.0, 300.0],
    weight: 1000.0,
    ..IDLE
};

/// The legs of a jump, on the spot: how high it goes belongs to the game.
const JUMP: Table = Table {
    air: Some([0.28, 0.50, 0.80]),
    seconds: 0.8,
    frames: 16,
    looped: false,
    times: [0.0, 0.15, 0.28, 0.42, 0.58, 0.74, 0.86, 1.0],
    lean: [0.0, 24.0, 4.0, 8.0, 11.0, 7.0, 25.0, 0.0],
    tip: [0.0, 12.0, 0.0, 5.0, 5.0, 1.0, 12.0, 0.0],
    turn: [0.0, 0.3, 0.45, 0.45, 0.45, 0.4, 0.3, 0.0],
    thigh: [
        [-10.0, 8.0, -34.0, -18.0, -8.0, 2.0, 10.0, -10.0],
        [15.0, 42.0, -8.0, 54.0, 50.0, 28.0, 46.0, 15.0],
    ],
    knee: [
        [9.0, 60.0, 12.0, 50.0, 56.0, 24.0, 64.0, 9.0],
        [17.0, 74.0, 8.0, 84.0, 70.0, 20.0, 80.0, 17.0],
    ],
    foot: [
        [0.0, 0.0, -52.0, -44.0, -30.0, -6.0, 0.0, 0.0],
        [0.0, 0.0, -44.0, -12.0, -8.0, 4.0, 0.0, 0.0],
    ],
    arm: [
        [-6.0, -44.0, 16.0, -8.0, -22.0, -32.0, -26.0, -6.0],
        [6.0, -30.0, 72.0, 62.0, 46.0, 54.0, 20.0, 6.0],
    ],
    elbow: [
        [32.0, 30.0, 30.0, 30.0, 34.0, 34.0, 28.0, 32.0],
        [36.0, 40.0, 50.0, 52.0, 52.0, 50.0, 46.0, 36.0],
    ],
    weapon: [62.0, 72.0, 74.0, 70.0, 66.0, 66.0, 74.0, 62.0],
    wind: [500.0, 300.0],
    weight: 900.0,
    ..IDLE
};

/// Thrown back by a blow, and up again.
const HURT: Table = Table {
    seconds: 0.5,
    frames: 12,
    looped: false,
    times: [0.0, 0.1, 0.22, 0.36, 0.52, 0.68, 0.84, 1.0],
    lean: [0.0, -15.0, -24.0, -20.0, -11.0, -4.0, -1.0, 0.0],
    tip: [0.0, -4.0, -7.0, -6.0, -3.0, -1.0, 0.0, 0.0],
    turn: [0.0, 0.1, 0.2, 0.2, 0.1, 0.0, 0.0, 0.0],
    thigh: [
        [-10.0, -20.0, -27.0, -26.0, -24.0, -20.0, -14.0, -10.0],
        [15.0, 18.0, 26.0, 24.0, 18.0, 12.0, 14.0, 15.0],
    ],
    knee: [
        [9.0, 8.0, 14.0, 14.0, 8.0, 4.0, 6.0, 9.0],
        [17.0, 18.0, 30.0, 28.0, 18.0, 10.0, 14.0, 17.0],
    ],
    foot: [[0.0; 8], [0.0, 2.0, 8.0, 6.0, 0.0, 0.0, 0.0, 0.0]],
    arm: [
        [-6.0, -32.0, -46.0, -40.0, -26.0, -14.0, -8.0, -6.0],
        [6.0, -10.0, -24.0, -20.0, -8.0, 2.0, 6.0, 6.0],
    ],
    elbow: [
        [32.0, 34.0, 44.0, 40.0, 30.0, 24.0, 28.0, 32.0],
        [36.0, 48.0, 66.0, 60.0, 44.0, 36.0, 34.0, 36.0],
    ],
    weapon: [62.0, 74.0, 86.0, 82.0, 74.0, 67.0, 63.0, 62.0],
    wind: [-300.0, 300.0],
    weight: 900.0,
    ..IDLE
};

/// Struck, onto the knees, and down on the face. It stays there.
const DIE: Table = Table {
    seconds: 1.6,
    frames: 24,
    looped: false,
    stays: true,
    times: [0.0, 0.1, 0.24, 0.4, 0.56, 0.7, 0.82, 1.0],
    lean: [0.0, -18.0, -8.0, 16.0, 24.0, 58.0, 88.0, 86.0],
    nod: 0.95,
    tip: [0.0, -5.0, 4.0, 8.0, 12.0, 48.0, 84.0, 82.0],
    turn: [0.0, 0.2, 0.35, 0.5, 0.5, 0.6, 0.6, 0.6],
    thigh: [
        [-10.0, -14.0, -6.0, 6.0, 4.0, -38.0, -82.0, -82.0],
        [15.0, 16.0, 24.0, 20.0, 14.0, -30.0, -78.0, -78.0],
    ],
    knee: [
        [9.0, 22.0, 62.0, 94.0, 96.0, 50.0, 6.0, 6.0],
        [17.0, 26.0, 74.0, 108.0, 106.0, 58.0, 10.0, 10.0],
    ],
    foot: [
        [0.0, 0.0, -50.0, -128.0, -138.0, -140.0, -142.0, -142.0],
        [0.0, 0.0, -46.0, -124.0, -134.0, -138.0, -142.0, -142.0],
    ],
    arm: [
        [-6.0, -34.0, -20.0, 0.0, 4.0, 40.0, 82.0, 84.0],
        [6.0, -14.0, -6.0, 4.0, 10.0, 60.0, 80.0, 80.0],
    ],
    elbow: [
        [32.0, 34.0, 30.0, 16.0, 14.0, 20.0, 6.0, 4.0],
        [36.0, 46.0, 34.0, 22.0, 22.0, 30.0, 8.0, 6.0],
    ],
    weapon: [62.0, 72.0, 78.0, 84.0, 86.0, 89.0, 90.0, 90.0],
    wind: [1000.0, 160.0],
    weight: 520.0,
    ..IDLE
};

const ATTACK: Table = Table {
    seconds: 0.8,
    frames: 16,
    looped: false,
    times: [0.0, 0.14, 0.36, 0.45, 0.53, 0.68, 0.86, 1.0],
    lands: Some(0.53),
    lean: [6.0, -2.0, -12.0, 10.0, 31.0, 33.0, 17.0, 6.0],
    tip: [3.0, -1.0, -5.0, 8.0, 17.0, 17.0, 8.0, 3.0],
    thigh: [
        [-10.0, -14.0, -20.0, -28.0, -38.0, -38.0, -22.0, -10.0],
        [17.0, 18.0, 24.0, 44.0, 46.0, 46.0, 30.0, 17.0],
    ],
    knee: [
        [9.0, 14.0, 24.0, 20.0, 18.0, 20.0, 16.0, 9.0],
        [19.0, 24.0, 40.0, 50.0, 47.0, 48.0, 32.0, 19.0],
    ],
    foot: [
        [0.0, 0.0, 0.0, -16.0, -30.0, -30.0, -12.0, 0.0],
        [0.0, 0.0, -6.0, 6.0, 0.0, 0.0, 0.0, 0.0],
    ],
    arm: [
        [-6.0, 70.0, 158.0, 130.0, 52.0, 34.0, 8.0, -6.0],
        [6.0, 30.0, 58.0, 0.0, -48.0, -46.0, -14.0, 6.0],
    ],
    elbow: [
        [32.0, 66.0, 74.0, 34.0, 8.0, 12.0, 28.0, 32.0],
        [36.0, 50.0, 60.0, 50.0, 44.0, 46.0, 40.0, 36.0],
    ],
    weapon: [62.0, 170.0, 262.0, 190.0, 66.0, 48.0, 54.0, 62.0],
    turn: [0.0, 0.2, 0.4, 0.5, 0.5, 0.5, 0.25, 0.0],
    wind: [420.0, 260.0],
    weight: 1000.0,
    ..IDLE
};

/// For one who is light: long steps, the weapon behind.
const LIGHT_RUN: Table = Table {
    seconds: 0.58,
    frames: 18,
    lean: [27.0, 30.0, 27.0, 23.0, 27.0, 30.0, 27.0, 23.0],
    tip: [15.0, 16.0, 13.0, 10.0, 12.0, 14.0, 13.0, 12.0],
    turn: [0.8; 8],
    thigh: turned([48.0, 31.0, 2.0, -29.0, -42.0, -16.0, 36.0, 62.0]),
    knee: turned([16.0, 34.0, 28.0, 14.0, 52.0, 112.0, 118.0, 66.0]),
    foot: turned([12.0, 0.0, 0.0, -36.0, -76.0, -96.0, -50.0, 0.0]),
    arm: turned([-48.0, -34.0, 2.0, 38.0, 52.0, 38.0, 2.0, -34.0]),
    elbow: turned([82.0, 82.0, 88.0, 96.0, 100.0, 96.0, 88.0, 82.0]),
    armed: Some([
        [-66.0, -64.0, -58.0, -52.0, -50.0, -52.0, -58.0, -64.0],
        [10.0, 12.0, 18.0, 24.0, 26.0, 24.0, 18.0, 12.0],
    ]),
    weapon: [-74.0, -72.0, -68.0, -65.0, -64.0, -65.0, -68.0, -72.0],
    flight: [0.6, 0.0, 0.0, 1.0, 0.6, 0.0, 0.0, 1.0],
    wind: [1700.0, 420.0],
    weight: 600.0,
    ..RUN
};

const LIGHT_JUMP: Table = Table {
    seconds: 0.8,
    frames: 28,
    air: Some([0.22, 0.56, 0.80]),
    // Stands, crouches, pushes off in one long line, drives the knee up, is small at the top, opens for the ground, gives way, stands.
    times: [0.0, 0.11, 0.22, 0.38, 0.56, 0.78, 0.87, 1.0],
    lean: [0.0, 42.0, 16.0, 12.0, 32.0, -10.0, 50.0, 0.0],
    tip: [0.0, 24.0, 12.0, 4.0, 14.0, -8.0, 28.0, 0.0],
    nod: 0.55,
    turn: [0.0, 0.5, 0.7, 0.7, 0.7, 0.6, 0.5, 0.0],
    // The whole body follows the way it flies: into the jump, over the top, back for the feet.
    roll: [0.0, 0.0, -20.0, -16.0, -14.0, 9.0, 0.0, 0.0],
    falls: [0.0, 0.0, -0.8, -0.3, 1.1, 1.7, 0.7, 0.0],
    thigh: [
        [-10.0, 20.0, -48.0, -46.0, 40.0, -20.0, 22.0, -10.0],
        [15.0, 76.0, 76.0, 100.0, 108.0, 30.0, 84.0, 15.0],
    ],
    knee: [
        [9.0, 100.0, 2.0, 40.0, 122.0, 14.0, 110.0, 9.0],
        [17.0, 118.0, 96.0, 112.0, 126.0, 12.0, 122.0, 17.0],
    ],
    foot: [
        [0.0, -18.0, -62.0, -70.0, -50.0, -26.0, -20.0, 0.0],
        [0.0, 0.0, -20.0, -26.0, -28.0, -8.0, 0.0, 0.0],
    ],
    arm: [
        [-6.0, -70.0, -76.0, -78.0, -74.0, -122.0, -72.0, -6.0],
        [6.0, -56.0, 34.0, 50.0, 40.0, 84.0, 26.0, 6.0],
    ],
    elbow: [
        [32.0, 8.0, 10.0, 14.0, 26.0, 14.0, 20.0, 32.0],
        [36.0, 16.0, 78.0, 92.0, 60.0, 10.0, 14.0, 36.0],
    ],
    weapon: [62.0, -50.0, -52.0, -70.0, -90.0, -140.0, -84.0, 62.0],
    wind: [620.0, 220.0],
    weight: 700.0,
    ..JUMP
};

/// Once over in the air, as small as at the top of the jump, which it begins and ends with.
const FLIP: Table = Table {
    seconds: 0.36,
    frames: 16,
    looped: false,
    air: Some([0.0, 0.5, 1.0]),
    times: [0.0, 0.12, 0.26, 0.40, 0.54, 0.68, 0.84, 1.0],
    lean: [32.0, 40.0, 50.0, 54.0, 52.0, 44.0, 34.0, 32.0],
    tip: [14.0, 10.0, 4.0, 0.0, 0.0, 4.0, 12.0, 14.0],
    nod: 0.8,
    turn: [0.7; 8],
    roll: [-14.0, -44.0, -112.0, -194.0, -270.0, -332.0, -368.0, -374.0],
    falls: [-0.4, -0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1],
    thigh: [
        [40.0, 60.0, 80.0, 86.0, 86.0, 72.0, 48.0, 40.0],
        [108.0, 110.0, 114.0, 116.0, 116.0, 112.0, 109.0, 108.0],
    ],
    knee: [[122.0; 8], [126.0; 8]],
    foot: [
        [-50.0, -46.0, -40.0, -38.0, -38.0, -42.0, -48.0, -50.0],
        [-28.0; 8],
    ],
    arm: [
        [-74.0, -66.0, -56.0, -52.0, -54.0, -62.0, -72.0, -74.0],
        [40.0, 46.0, 54.0, 58.0, 56.0, 50.0, 42.0, 40.0],
    ],
    elbow: [
        [26.0, 24.0, 22.0, 20.0, 20.0, 22.0, 26.0, 26.0],
        [60.0, 72.0, 86.0, 92.0, 90.0, 78.0, 62.0, 60.0],
    ],
    weapon: [-90.0; 8],
    wind: [620.0, 160.0],
    weight: 700.0,
    ..IDLE
};

/// A lunge: the blow is over before it is seen.
const LIGHT_ATTACK: Table = Table {
    seconds: 0.46,
    frames: 16,
    times: [0.0, 0.12, 0.27, 0.36, 0.44, 0.62, 0.82, 1.0],
    lands: Some(0.44),
    cuts: 0.18,
    lean: [0.0, -8.0, -15.0, 15.0, 31.0, 30.0, 15.0, 0.0],
    tip: [0.0, -3.0, -5.0, 9.0, 17.0, 16.0, 7.0, 0.0],
    turn: [0.0, 0.3, 0.5, 0.7, 0.7, 0.7, 0.4, 0.0],
    ahead: [0.0, -0.08, -0.14, 0.30, 0.52, 0.52, 0.26, 0.0],
    thigh: [
        [-10.0, -16.0, -12.0, -42.0, -55.0, -54.0, -32.0, -10.0],
        [15.0, 26.0, 46.0, 60.0, 58.0, 56.0, 34.0, 15.0],
    ],
    knee: [
        [9.0, 20.0, 38.0, 14.0, 5.0, 7.0, 14.0, 9.0],
        [17.0, 34.0, 66.0, 54.0, 52.0, 52.0, 34.0, 17.0],
    ],
    foot: [
        [0.0, 0.0, 0.0, -30.0, -44.0, -43.0, -18.0, 0.0],
        [0.0, 0.0, -8.0, 10.0, 0.0, 0.0, 0.0, 0.0],
    ],
    arm: [
        [-6.0, 60.0, 146.0, 122.0, 66.0, 34.0, 8.0, -6.0],
        [6.0, 34.0, 58.0, -20.0, -76.0, -70.0, -28.0, 6.0],
    ],
    elbow: [
        [32.0, 54.0, 66.0, 22.0, 3.0, 8.0, 20.0, 32.0],
        [36.0, 40.0, 50.0, 36.0, 18.0, 20.0, 24.0, 36.0],
    ],
    weapon: [62.0, 150.0, 250.0, 180.0, 78.0, 36.0, 44.0, 62.0],
    wind: [600.0, 300.0],
    ..ATTACK
};

const RISE: Table = Table {
    seconds: 0.46,
    frames: 16,
    looped: false,
    times: [0.0, 0.12, 0.26, 0.36, 0.45, 0.62, 0.82, 1.0],
    lands: Some(0.42),
    cuts: 0.18,
    lean: [0.0, 20.0, 29.0, 9.0, -11.0, -13.0, -6.0, 0.0],
    tip: [0.0, 8.0, 12.0, 4.0, -5.0, -6.0, -2.0, 0.0],
    turn: [0.0, 0.4, 0.6, 0.6, 0.5, 0.5, 0.3, 0.0],
    ahead: [0.0, 0.0, 0.08, 0.36, 0.52, 0.50, 0.26, 0.0],
    thigh: [
        [-10.0, -4.0, -12.0, -36.0, -46.0, -44.0, -26.0, -10.0],
        [15.0, 44.0, 58.0, 50.0, 34.0, 31.0, 22.0, 15.0],
    ],
    knee: [
        [9.0, 44.0, 56.0, 22.0, 5.0, 6.0, 10.0, 9.0],
        [17.0, 64.0, 82.0, 54.0, 24.0, 21.0, 18.0, 17.0],
    ],
    foot: [[0.0, 0.0, -8.0, -30.0, -42.0, -38.0, -16.0, 0.0], [0.0; 8]],
    arm: [
        [-6.0, -34.0, -58.0, 22.0, 126.0, 142.0, 70.0, -6.0],
        [6.0, 36.0, 52.0, -10.0, -52.0, -50.0, -20.0, 6.0],
    ],
    elbow: [
        [32.0, 18.0, 22.0, 8.0, 8.0, 22.0, 32.0, 32.0],
        [36.0, 50.0, 56.0, 40.0, 26.0, 26.0, 28.0, 36.0],
    ],
    weapon: [62.0, -8.0, -68.0, 44.0, 176.0, 208.0, 130.0, 62.0],
    wind: [560.0, 300.0],
    weight: 800.0,
    ..IDLE
};

const SPIN: Table = Table {
    seconds: 0.72,
    frames: 24,
    looped: false,
    times: [0.0, 0.12, 0.26, 0.40, 0.52, 0.62, 0.82, 1.0],
    lands: Some(0.62),
    cuts: 0.36,
    lean: [0.0, 30.0, 34.0, 40.0, 38.0, 34.0, 16.0, 0.0],
    tip: [0.0, 14.0, 12.0, 12.0, 14.0, 16.0, 8.0, 0.0],
    turn: [0.0, 0.5, 0.7, 0.7, 0.7, 0.7, 0.4, 0.0],
    ahead: [0.0, 0.0, 0.22, 0.55, 0.80, 0.92, 0.50, 0.0],
    roll: [0.0, 8.0, -58.0, -196.0, -308.0, -360.0, -360.0, -360.0],
    flight: [0.0, 0.0, 4.5, 8.0, 5.0, 0.0, 0.0, 0.0],
    thigh: [
        [-10.0, 8.0, 10.0, 62.0, 20.0, -52.0, -34.0, -10.0],
        [15.0, 52.0, 78.0, 96.0, 82.0, 60.0, 36.0, 15.0],
    ],
    knee: [
        [9.0, 66.0, 60.0, 112.0, 56.0, 8.0, 14.0, 9.0],
        [17.0, 84.0, 104.0, 118.0, 88.0, 56.0, 36.0, 17.0],
    ],
    foot: [
        [0.0, 0.0, -50.0, -30.0, -36.0, -42.0, -20.0, 0.0],
        [0.0, 0.0, -30.0, -10.0, 0.0, 0.0, 0.0, 0.0],
    ],
    arm: [
        [-6.0, -30.0, 96.0, 138.0, 120.0, 58.0, 18.0, -6.0],
        [6.0, -40.0, 60.0, 80.0, 10.0, -72.0, -30.0, 6.0],
    ],
    elbow: [
        [32.0, 20.0, 24.0, 20.0, 14.0, 4.0, 20.0, 32.0],
        [36.0, 34.0, 70.0, 80.0, 50.0, 20.0, 26.0, 36.0],
    ],
    weapon: [62.0, -10.0, 116.0, 166.0, 150.0, 66.0, 44.0, 62.0],
    wind: [500.0, 260.0],
    weight: 760.0,
    ..IDLE
};

/// The arm goes on from behind over the head: 286 is -74 once around.
const AERIAL: Table = Table {
    seconds: 0.4,
    frames: 18,
    looped: false,
    air: Some([0.0, 0.5, 1.0]),
    times: [0.0, 0.12, 0.26, 0.38, 0.48, 0.64, 0.82, 1.0],
    lands: Some(0.46),
    cuts: 0.24,
    lean: [32.0, 8.0, -10.0, 22.0, 46.0, 44.0, 14.0, -10.0],
    tip: [14.0, 4.0, -4.0, 10.0, 18.0, 16.0, 4.0, -8.0],
    nod: 0.55,
    turn: [0.7, 0.7, 0.6, 0.6, 0.7, 0.7, 0.7, 0.6],
    roll: [-14.0, 0.0, 10.0, -8.0, -22.0, -18.0, -2.0, 9.0],
    falls: [0.1, 0.0, -0.2, 0.2, 0.6, 0.8, 1.1, 1.5],
    thigh: [
        [40.0, 16.0, -12.0, -40.0, -56.0, -46.0, -30.0, -20.0],
        [108.0, 98.0, 88.0, 86.0, 76.0, 64.0, 46.0, 30.0],
    ],
    knee: [
        [122.0, 90.0, 66.0, 40.0, 22.0, 30.0, 22.0, 14.0],
        [126.0, 118.0, 104.0, 98.0, 86.0, 64.0, 34.0, 12.0],
    ],
    foot: [
        [-50.0, -56.0, -62.0, -66.0, -66.0, -56.0, -40.0, -26.0],
        [-28.0, -26.0, -22.0, -18.0, -14.0, -12.0, -10.0, -8.0],
    ],
    arm: [
        [286.0, 226.0, 166.0, 126.0, 62.0, 12.0, -56.0, -122.0],
        [40.0, 74.0, 84.0, 10.0, -58.0, -60.0, 0.0, 66.0],
    ],
    elbow: [
        [26.0, 44.0, 64.0, 24.0, 4.0, 8.0, 14.0, 14.0],
        [60.0, 48.0, 40.0, 40.0, 22.0, 20.0, 16.0, 10.0],
    ],
    weapon: [270.0, 272.0, 254.0, 186.0, 72.0, 8.0, -70.0, -140.0],
    wind: [620.0, 220.0],
    weight: 700.0,
    ..IDLE
};

/// Up a little with the sword over the head, then all of it behind the point. The game stays between the second and the third
/// mark of `air` until it is down.
const PLUNGE: Table = Table {
    seconds: 0.9,
    frames: 28,
    looped: false,
    air: Some([0.0, 0.26, 0.46]),
    times: [0.0, 0.14, 0.28, 0.44, 0.52, 0.64, 0.82, 1.0],
    lands: Some(0.48),
    cuts: 0.10,
    lean: [32.0, -12.0, 12.0, 14.0, 54.0, 54.0, 30.0, 0.0],
    tip: [14.0, -8.0, 4.0, 4.0, 28.0, 28.0, 14.0, 0.0],
    nod: 0.5,
    turn: [0.7, 0.6, 0.7, 0.7, 0.7, 0.6, 0.4, 0.0],
    roll: [-14.0, 10.0, -4.0, -4.0, 0.0, 0.0, 0.0, 0.0],
    falls: [0.1, -0.4, 1.6, 2.0, 1.4, 0.2, 0.0, 0.0],
    thigh: [
        [40.0, 24.0, -14.0, -16.0, 18.0, 20.0, 6.0, -10.0],
        [108.0, 112.0, 98.0, 96.0, 84.0, 84.0, 50.0, 15.0],
    ],
    knee: [
        [122.0, 116.0, 96.0, 98.0, 112.0, 110.0, 52.0, 9.0],
        [126.0, 126.0, 118.0, 116.0, 122.0, 120.0, 62.0, 17.0],
    ],
    foot: [
        [-50.0, -54.0, -70.0, -70.0, -20.0, -18.0, -6.0, 0.0],
        [-28.0, -28.0, -24.0, -24.0, 0.0, 0.0, 0.0, 0.0],
    ],
    arm: [
        [286.0, 206.0, 104.0, 98.0, 62.0, 60.0, 26.0, -6.0],
        [40.0, 120.0, 96.0, 92.0, 40.0, 38.0, 20.0, 6.0],
    ],
    elbow: [
        [26.0, 40.0, 14.0, 12.0, 8.0, 10.0, 24.0, 32.0],
        [60.0, 40.0, 24.0, 22.0, 26.0, 28.0, 32.0, 36.0],
    ],
    weapon: [270.0, 210.0, 16.0, 6.0, 14.0, 16.0, 44.0, 62.0],
    wind: [300.0, 200.0],
    weight: 700.0,
    ..IDLE
};

/// The hand back to the hip, then one line from the heel to the point.
const THRUST: Table = Table {
    seconds: 0.46,
    frames: 20,
    looped: false,
    joins: true,
    times: [0.0, 0.10, 0.20, 0.30, 0.40, 0.64, 0.84, 1.0],
    lands: Some(0.40),
    lean: [54.0, 48.0, 40.0, 48.0, 52.0, 48.0, 20.0, 0.0],
    tip: [35.0, 28.0, 20.0, 24.0, 28.0, 24.0, 10.0, 0.0],
    turn: [0.8, 0.8, 0.8, 0.8, 0.8, 0.8, 0.4, 0.0],
    ahead: [0.0, 0.05, 0.16, 0.78, 1.05, 1.05, 0.55, 0.0],
    thigh: [
        [-66.0, -50.0, -34.0, -58.0, -68.0, -66.0, -36.0, -10.0],
        [74.0, 80.0, 84.0, 78.0, 72.0, 70.0, 38.0, 15.0],
    ],
    knee: [
        [10.0, 30.0, 44.0, 8.0, 2.0, 4.0, 16.0, 9.0],
        [86.0, 92.0, 96.0, 74.0, 62.0, 60.0, 38.0, 17.0],
    ],
    foot: [
        [-64.0, -50.0, -34.0, -48.0, -54.0, -52.0, -22.0, 0.0],
        [0.0; 8],
    ],
    arm: [
        [-74.0, -82.0, -80.0, 40.0, 88.0, 86.0, 32.0, -6.0],
        [-60.0, 0.0, 50.0, -30.0, -86.0, -82.0, -30.0, 6.0],
    ],
    elbow: [
        [6.0, 50.0, 92.0, 30.0, 0.0, 2.0, 20.0, 32.0],
        [16.0, 40.0, 40.0, 20.0, 8.0, 10.0, 24.0, 36.0],
    ],
    weapon: [-80.0, -20.0, 70.0, 90.0, 90.0, 89.0, 70.0, 62.0],
    wind: [1300.0, 260.0],
    weight: 620.0,
    ..IDLE
};

/// The blade is behind her in a run already: one long step, over the shoulder and down in front. 294 is -66 once around.
const CLEAVE: Table = Table {
    seconds: 0.54,
    frames: 22,
    looped: false,
    joins: true,
    times: [0.0, 0.12, 0.26, 0.38, 0.50, 0.68, 0.86, 1.0],
    lands: Some(0.50),
    cuts: 0.24,
    lean: [27.0, 20.0, 8.0, 18.0, 40.0, 42.0, 20.0, 0.0],
    tip: [13.0, 10.0, 4.0, 10.0, 20.0, 21.0, 9.0, 0.0],
    turn: [0.8, 0.8, 0.8, 0.8, 0.7, 0.6, 0.3, 0.0],
    ahead: [0.0, 0.08, 0.30, 0.70, 1.00, 1.12, 0.60, 0.0],
    thigh: [
        [-42.0, -28.0, -40.0, -54.0, -60.0, -52.0, -28.0, -10.0],
        [48.0, 74.0, 82.0, 76.0, 66.0, 58.0, 34.0, 15.0],
    ],
    knee: [
        [52.0, 40.0, 16.0, 8.0, 8.0, 18.0, 16.0, 9.0],
        [16.0, 56.0, 78.0, 74.0, 64.0, 56.0, 34.0, 17.0],
    ],
    foot: [
        [-76.0, -56.0, -44.0, -46.0, -50.0, -42.0, -14.0, 0.0],
        [12.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ],
    arm: [
        [294.0, 248.0, 184.0, 128.0, 66.0, 30.0, 8.0, -6.0],
        [38.0, 60.0, 74.0, 0.0, -66.0, -70.0, -26.0, 6.0],
    ],
    elbow: [
        [10.0, 28.0, 58.0, 26.0, 4.0, 8.0, 22.0, 32.0],
        [94.0, 80.0, 56.0, 34.0, 20.0, 20.0, 26.0, 36.0],
    ],
    weapon: [286.0, 284.0, 262.0, 192.0, 80.0, 34.0, 46.0, 62.0],
    wind: [1300.0, 300.0],
    weight: 640.0,
    ..IDLE
};

/// One who is heavy runs with the blade in front: up over the head from there.
const HIGH_CLEAVE: Table = Table {
    seconds: 0.66,
    arm: [
        [-33.0, 72.0, 158.0, 130.0, 62.0, 30.0, 8.0, -6.0],
        [38.0, 60.0, 74.0, 0.0, -66.0, -70.0, -26.0, 6.0],
    ],
    elbow: [
        [57.0, 60.0, 66.0, 26.0, 6.0, 10.0, 22.0, 32.0],
        [94.0, 80.0, 56.0, 34.0, 20.0, 20.0, 26.0, 36.0],
    ],
    weapon: [77.0, 160.0, 262.0, 196.0, 74.0, 36.0, 46.0, 62.0],
    ..CLEAVE
};

const DASH: Table = Table {
    seconds: 0.4,
    frames: 12,
    looped: false,
    times: [0.0, 0.14, 0.28, 0.42, 0.56, 0.70, 0.86, 1.0],
    lean: [0.0, 34.0, 52.0, 55.0, 54.0, 46.0, 22.0, 0.0],
    tip: [0.0, 20.0, 34.0, 36.0, 35.0, 28.0, 12.0, 0.0],
    turn: [0.0, 0.6, 0.8, 0.8, 0.8, 0.8, 0.4, 0.0],
    thigh: [
        [-10.0, -40.0, -64.0, -68.0, -66.0, -50.0, -26.0, -10.0],
        [15.0, 50.0, 74.0, 76.0, 74.0, 62.0, 34.0, 15.0],
    ],
    knee: [
        [9.0, 24.0, 10.0, 8.0, 10.0, 22.0, 18.0, 9.0],
        [17.0, 66.0, 86.0, 88.0, 86.0, 74.0, 36.0, 17.0],
    ],
    foot: [
        [0.0, -34.0, -62.0, -66.0, -64.0, -50.0, -20.0, 0.0],
        [0.0; 8],
    ],
    arm: [
        [-6.0, -44.0, -72.0, -76.0, -74.0, -58.0, -26.0, -6.0],
        [6.0, 30.0, -50.0, -62.0, -60.0, -30.0, 0.0, 6.0],
    ],
    elbow: [
        [32.0, 14.0, 6.0, 4.0, 6.0, 12.0, 24.0, 32.0],
        [36.0, 60.0, 30.0, 14.0, 16.0, 40.0, 40.0, 36.0],
    ],
    weapon: [62.0, -40.0, -78.0, -82.0, -80.0, -56.0, 20.0, 62.0],
    wind: [1900.0, 260.0],
    weight: 520.0,
    ..IDLE
};

/// With a spear: the point always in front, both hands on the shaft.
const SPEAR_IDLE: Table = Table {
    both_hands: [1.0; 8],
    ..IDLE
};

const SPEAR_WALK: Table = Table {
    armed: Some([
        [4.0, 5.0, 8.0, 11.0, 12.0, 11.0, 8.0, 5.0],
        [46.0, 46.0, 44.0, 42.0, 42.0, 42.0, 44.0, 46.0],
    ]),
    weapon: [76.0, 76.0, 77.0, 78.0, 78.0, 78.0, 77.0, 76.0],
    both_hands: [1.0; 8],
    ..WALK
};

const SPEAR_ARM: [Track; 2] = [
    [-22.0, -20.0, -15.0, -10.0, -8.0, -10.0, -15.0, -20.0],
    [66.0, 66.0, 64.0, 62.0, 62.0, 62.0, 64.0, 66.0],
];
const SPEAR_LEVEL: Track = [84.0, 85.0, 87.0, 88.0, 88.0, 88.0, 87.0, 85.0];

const SPEAR_RUN: Table = Table {
    armed: Some(SPEAR_ARM),
    weapon: SPEAR_LEVEL,
    both_hands: [1.0; 8],
    ..RUN
};

const SPEAR_LIGHT_RUN: Table = Table {
    armed: Some(SPEAR_ARM),
    weapon: SPEAR_LEVEL,
    both_hands: [1.0; 8],
    ..LIGHT_RUN
};

const SPEAR_DASH: Table = Table {
    arm: [
        [4.0, -20.0, -34.0, -36.0, -34.0, -24.0, -8.0, 4.0],
        [6.0, 30.0, -50.0, -62.0, -60.0, -30.0, 0.0, 6.0],
    ],
    elbow: [
        [44.0, 64.0, 74.0, 76.0, 74.0, 64.0, 50.0, 44.0],
        [36.0, 60.0, 30.0, 14.0, 16.0, 40.0, 40.0, 36.0],
    ],
    weapon: [76.0, 86.0, 92.0, 92.0, 92.0, 90.0, 82.0, 76.0],
    both_hands: [1.0; 8],
    ..DASH
};

/// Drawn back to the hip, then all of the body behind the point.
const SPEAR_LIGHT_ATTACK: Table = Table {
    seconds: 0.46,
    frames: 18,
    looped: false,
    times: [0.0, 0.13, 0.28, 0.38, 0.47, 0.66, 0.85, 1.0],
    lands: Some(0.47),
    cuts: 0.18,
    lean: [0.0, -2.0, -8.0, 22.0, 44.0, 42.0, 18.0, 0.0],
    tip: [0.0, 0.0, -3.0, 10.0, 22.0, 21.0, 8.0, 0.0],
    turn: [0.0, 0.3, 0.5, 0.7, 0.8, 0.8, 0.4, 0.0],
    ahead: [0.0, -0.06, -0.12, 0.50, 0.95, 0.95, 0.50, 0.0],
    thigh: [
        [-10.0, -12.0, -6.0, -50.0, -66.0, -64.0, -34.0, -10.0],
        [15.0, 30.0, 50.0, 72.0, 70.0, 68.0, 38.0, 15.0],
    ],
    knee: [
        [9.0, 22.0, 36.0, 8.0, 2.0, 4.0, 16.0, 9.0],
        [17.0, 44.0, 72.0, 66.0, 62.0, 60.0, 38.0, 17.0],
    ],
    foot: [[0.0, 0.0, 0.0, -42.0, -53.0, -51.0, -20.0, 0.0], [0.0; 8]],
    arm: [
        [4.0, -34.0, -62.0, 40.0, 88.0, 84.0, 34.0, 4.0],
        [6.0, 30.0, 40.0, -30.0, -84.0, -80.0, -30.0, 6.0],
    ],
    elbow: [
        [44.0, 90.0, 116.0, 40.0, 2.0, 4.0, 34.0, 44.0],
        [36.0, 40.0, 40.0, 24.0, 8.0, 10.0, 24.0, 36.0],
    ],
    weapon: [76.0, 86.0, 92.0, 91.0, 90.0, 88.0, 80.0, 76.0],
    both_hands: [1.0, 1.0, 1.0, 0.6, 0.0, 0.0, 0.5, 1.0],
    wind: [900.0, 280.0],
    weight: 640.0,
    ..IDLE
};

const SPEAR_ATTACK: Table = Table {
    seconds: 0.76,
    weight: 900.0,
    ..SPEAR_LIGHT_ATTACK
};

const SPEAR_THRUST: Table = Table {
    arm: [
        [-36.0, -58.0, -72.0, 44.0, 88.0, 86.0, 34.0, 4.0],
        [-60.0, 0.0, 40.0, -30.0, -86.0, -82.0, -30.0, 6.0],
    ],
    elbow: [
        [76.0, 100.0, 112.0, 34.0, 0.0, 2.0, 32.0, 44.0],
        [16.0, 40.0, 40.0, 20.0, 8.0, 10.0, 24.0, 36.0],
    ],
    weapon: [92.0, 92.0, 92.0, 91.0, 90.0, 89.0, 80.0, 76.0],
    both_hands: [1.0, 1.0, 1.0, 0.5, 0.0, 0.0, 0.5, 1.0],
    ..THRUST
};

/// Out of a run the spear stays where it is, and the step drives it in.
const SPEAR_CLEAVE: Table = Table {
    lean: [27.0, 24.0, 18.0, 30.0, 46.0, 46.0, 20.0, 0.0],
    arm: [
        [-8.0, -44.0, -68.0, 30.0, 86.0, 82.0, 34.0, 4.0],
        [38.0, 30.0, 30.0, -20.0, -80.0, -78.0, -28.0, 6.0],
    ],
    elbow: [
        [62.0, 94.0, 116.0, 46.0, 2.0, 4.0, 32.0, 44.0],
        [94.0, 80.0, 56.0, 34.0, 14.0, 14.0, 26.0, 36.0],
    ],
    weapon: [88.0, 90.0, 92.0, 92.0, 90.0, 88.0, 80.0, 76.0],
    both_hands: [1.0, 1.0, 1.0, 0.6, 0.0, 0.0, 0.5, 1.0],
    ..CLEAVE
};

/// An axe or a hammer is dragged low behind, and both hands bring it down.
const DRAGGING: [Track; 2] = [
    [-56.0, -54.0, -49.0, -44.0, -42.0, -44.0, -49.0, -54.0],
    [6.0, 7.0, 10.0, 13.0, 14.0, 13.0, 10.0, 7.0],
];
const DRAGGED: Track = [-52.0, -51.0, -48.0, -46.0, -45.0, -46.0, -48.0, -51.0];

const HEAVY_RUN: Table = Table {
    armed: Some(DRAGGING),
    weapon: DRAGGED,
    ..RUN
};

const HEAVY_LIGHT_RUN: Table = Table {
    armed: Some(DRAGGING),
    weapon: DRAGGED,
    ..LIGHT_RUN
};

const HEAVY_ATTACK: Table = Table {
    weapon: [46.0, 160.0, 266.0, 200.0, 66.0, 42.0, 44.0, 46.0],
    both_hands: [0.0, 0.5, 1.0, 1.0, 1.0, 1.0, 0.4, 0.0],
    ..ATTACK
};

/// Once around from below: 318 is -42.
const HEAVY_CLEAVE: Table = Table {
    seconds: 0.66,
    arm: [
        [318.0, 262.0, 190.0, 134.0, 62.0, 30.0, 8.0, -6.0],
        [38.0, 60.0, 74.0, 0.0, -66.0, -70.0, -26.0, 6.0],
    ],
    elbow: [
        [14.0, 26.0, 52.0, 26.0, 6.0, 10.0, 22.0, 32.0],
        [94.0, 80.0, 56.0, 34.0, 20.0, 20.0, 26.0, 36.0],
    ],
    weapon: [315.0, 304.0, 270.0, 200.0, 70.0, 40.0, 42.0, 46.0],
    both_hands: [0.0, 0.0, 0.7, 1.0, 1.0, 0.9, 0.3, 0.0],
    ..CLEAVE
};

/// A staff stands upright beside the one who holds it, and leans into a run.
const STAFF_WALK: Table = Table {
    armed: Some([
        [22.0, 23.0, 26.0, 29.0, 30.0, 29.0, 26.0, 23.0],
        [40.0, 40.0, 38.0, 36.0, 36.0, 36.0, 38.0, 40.0],
    ]),
    weapon: [172.0, 173.0, 176.0, 179.0, 180.0, 179.0, 176.0, 173.0],
    ..WALK
};

const STAFF_ARM: [Track; 2] = [
    [2.0, 3.0, 7.0, 11.0, 12.0, 11.0, 7.0, 3.0],
    [62.0, 62.0, 60.0, 58.0, 58.0, 58.0, 60.0, 62.0],
];
const LEANING: Track = [126.0, 127.0, 130.0, 133.0, 134.0, 133.0, 130.0, 127.0];

const STAFF_RUN: Table = Table {
    armed: Some(STAFF_ARM),
    weapon: LEANING,
    ..RUN
};

const STAFF_LIGHT_RUN: Table = Table {
    armed: Some(STAFF_ARM),
    weapon: LEANING,
    ..LIGHT_RUN
};

const STAFF_DASH: Table = Table {
    arm: [
        [18.0, 0.0, -12.0, -14.0, -12.0, 0.0, 12.0, 18.0],
        [6.0, 30.0, -50.0, -62.0, -60.0, -30.0, 0.0, 6.0],
    ],
    elbow: [
        [44.0, 64.0, 72.0, 72.0, 70.0, 60.0, 48.0, 44.0],
        [36.0, 60.0, 30.0, 14.0, 16.0, 40.0, 40.0, 36.0],
    ],
    weapon: [176.0, 138.0, 110.0, 106.0, 108.0, 126.0, 162.0, 176.0],
    ..DASH
};

const STAFF_LIGHT_ATTACK: Table = Table {
    weapon: [176.0, 214.0, 262.0, 186.0, 82.0, 58.0, 112.0, 176.0],
    both_hands: [0.0, 0.5, 1.0, 0.8, 0.0, 0.0, 0.0, 0.0],
    ..LIGHT_ATTACK
};

const STAFF_ATTACK: Table = Table {
    weapon: [176.0, 214.0, 266.0, 196.0, 72.0, 56.0, 112.0, 176.0],
    both_hands: [0.0, 0.5, 1.0, 1.0, 0.8, 0.6, 0.0, 0.0],
    ..ATTACK
};

const STAFF_THRUST: Table = Table {
    arm: [
        [-14.0, -48.0, -70.0, 44.0, 88.0, 86.0, 40.0, 18.0],
        [-60.0, 0.0, 50.0, -30.0, -86.0, -82.0, -30.0, 6.0],
    ],
    elbow: [
        [72.0, 96.0, 108.0, 34.0, 0.0, 2.0, 30.0, 44.0],
        [16.0, 40.0, 40.0, 20.0, 8.0, 10.0, 24.0, 36.0],
    ],
    weapon: [106.0, 98.0, 92.0, 91.0, 90.0, 92.0, 140.0, 176.0],
    ..THRUST
};

const STAFF_CLEAVE: Table = Table {
    arm: [
        [12.0, 76.0, 156.0, 128.0, 68.0, 44.0, 24.0, 18.0],
        [38.0, 60.0, 74.0, 0.0, -66.0, -70.0, -26.0, 6.0],
    ],
    elbow: [
        [58.0, 66.0, 60.0, 26.0, 4.0, 10.0, 34.0, 44.0],
        [94.0, 80.0, 56.0, 34.0, 20.0, 20.0, 26.0, 36.0],
    ],
    weapon: [134.0, 196.0, 262.0, 192.0, 82.0, 56.0, 120.0, 176.0],
    ..CLEAVE
};

/// What a figure that looks at us does while it waits: the wind comes from the left.
const FRONT: Table = Table {
    seconds: 3.0,
    frames: 24,
    wind: [-90.0, 170.0],
    weight: 900.0,
    ..IDLE
};

/// A move of a figure that looks at us, or away. All numbers are what is added to the drawing; an arm goes outwards.
struct Faced {
    /// Its time and its wind.
    of: Table,
    /// In legs: how far the hip sinks and goes aside.
    down: Track,
    side: Track,
    lean: Track,
    head: Track,
    /// How far each foot is off the ground, as a share of the leg.
    lift: Pair,
    arm: Pair,
    elbow: Pair,
    /// How long the arms look.
    reach: Pair,
    weapon: Track,
    blade: Track,
}

const NONE: Pair = [[0.0; 8]; 2];
const WHOLE: Track = [1.0; 8];

const FACED_WALK: Faced = Faced {
    of: Table {
        wind: [0.0, 130.0],
        weight: 1000.0,
        ..WALK
    },
    down: [0.035, 0.05, 0.02, 0.0, 0.035, 0.05, 0.02, 0.0],
    side: [0.0, -0.035, -0.05, -0.03, 0.0, 0.035, 0.05, 0.03],
    lean: [0.0, 1.6, 2.2, 1.4, 0.0, -1.6, -2.2, -1.4],
    head: [0.0, -0.8, -1.2, -0.8, 0.0, 0.8, 1.2, 0.8],
    lift: turned([-0.03, -0.02, 0.0, 0.03, 0.10, 0.22, 0.20, 0.06]),
    arm: turned([0.0, 1.0, 2.0, 3.0, 4.0, 3.0, 2.0, 1.0]),
    elbow: NONE,
    reach: turned([0.90, 0.92, 0.97, 1.03, 1.05, 1.03, 0.97, 0.92]),
    weapon: [0.0, 1.5, 3.0, 3.0, 1.5, 0.0, -1.0, -1.0],
    blade: [0.92, 0.94, 0.98, 1.04, 1.07, 1.04, 0.98, 0.94],
};

const FACED_RUN: Faced = Faced {
    of: Table {
        wind: [0.0, 150.0],
        weight: 620.0,
        ..RUN
    },
    down: [0.07, 0.12, 0.05, -0.03, 0.07, 0.12, 0.05, -0.03],
    side: [0.0, -0.045, -0.06, -0.03, 0.0, 0.045, 0.06, 0.03],
    lean: [0.0, 3.0, 4.0, 2.5, 0.0, -3.0, -4.0, -2.5],
    head: [0.0, -1.5, -2.0, -1.2, 0.0, 1.5, 2.0, 1.2],
    lift: turned([-0.03, 0.0, 0.02, 0.10, 0.30, 0.46, 0.36, 0.10]),
    arm: turned([4.0, 6.0, 8.0, 10.0, 12.0, 10.0, 8.0, 6.0]),
    elbow: [[-6.0; 8], [-14.0; 8]],
    reach: turned([0.74, 0.78, 0.88, 1.0, 1.04, 1.0, 0.88, 0.78]),
    weapon: [0.0, 3.0, 6.0, 6.0, 3.0, 0.0, -2.0, -2.0],
    blade: [0.84, 0.88, 0.96, 1.06, 1.12, 1.06, 0.96, 0.88],
};

/// From above the shoulder across the body, and low on around to where it was.
const FACED_ATTACK: Faced = Faced {
    of: Table {
        wind: [0.0, 160.0],
        ..ATTACK
    },
    down: [0.0, 0.04, -0.01, 0.06, 0.17, 0.18, 0.08, 0.0],
    side: [0.0, -0.04, -0.09, 0.02, 0.10, 0.10, 0.04, 0.0],
    lean: [0.0, 5.0, 10.0, -4.0, -13.0, -14.0, -6.0, 0.0],
    head: [0.0, 1.0, 3.0, -1.0, -5.0, -5.0, -2.0, 0.0],
    lift: [[0.0; 8], [0.0, 0.0, 0.06, 0.04, -0.05, -0.05, 0.0, 0.0]],
    arm: [
        [0.0, 60.0, 138.0, 120.0, -30.0, -38.0, -16.0, 0.0],
        [0.0, 14.0, 30.0, 24.0, 34.0, 32.0, 12.0, 0.0],
    ],
    elbow: [
        [0.0, 24.0, 34.0, 20.0, -14.0, -16.0, -8.0, 0.0],
        [0.0, -16.0, -34.0, -20.0, 6.0, 6.0, 0.0, 0.0],
    ],
    reach: [
        [1.0, 0.9, 0.95, 1.05, 1.05, 1.0, 1.0, 1.0],
        [1.0, 0.95, 0.9, 0.9, 1.0, 1.0, 1.0, 1.0],
    ],
    weapon: [0.0, 70.0, 158.0, 190.0, 300.0, 316.0, 342.0, 360.0],
    blade: [1.0, 1.2, 1.55, 1.7, 1.6, 1.4, 1.1, 1.0],
};

const FACED_HURT: Faced = Faced {
    of: Table {
        wind: [0.0, 200.0],
        ..HURT
    },
    down: [0.0, 0.0, 0.05, 0.07, 0.05, 0.02, 0.01, 0.0],
    side: [0.0, 0.07, 0.12, 0.11, 0.07, 0.03, 0.01, 0.0],
    lean: [0.0, -9.0, -15.0, -13.0, -7.0, -2.0, 0.0, 0.0],
    head: [0.0, -10.0, -14.0, -9.0, -3.0, 0.0, 0.0, 0.0],
    lift: [[0.0, 0.03, 0.08, 0.05, 0.0, 0.0, 0.0, 0.0], [0.0; 8]],
    arm: [
        [0.0, 20.0, 34.0, 30.0, 18.0, 8.0, 2.0, 0.0],
        [0.0, 24.0, 38.0, 32.0, 18.0, 8.0, 2.0, 0.0],
    ],
    elbow: [
        [0.0, 12.0, 22.0, 18.0, 10.0, 4.0, 0.0, 0.0],
        [0.0, 14.0, 26.0, 20.0, 10.0, 4.0, 0.0, 0.0],
    ],
    reach: [WHOLE; 2],
    weapon: [0.0, 16.0, 30.0, 28.0, 16.0, 6.0, 0.0, 0.0],
    blade: WHOLE,
};

/// Onto the knees, and over to the side.
const FACED_DIE: Faced = Faced {
    of: Table {
        wind: [0.0, 120.0],
        weight: 1100.0,
        ..DIE
    },
    down: [0.0, 0.02, 0.22, 0.44, 0.46, 0.56, 0.70, 0.70],
    side: [0.0, 0.05, 0.03, 0.0, 0.02, 0.14, 0.26, 0.26],
    lean: [0.0, -8.0, 2.0, 5.0, -4.0, -44.0, -86.0, -84.0],
    head: [0.0, -9.0, 4.0, 9.0, 4.0, -4.0, 6.0, 7.0],
    lift: NONE,
    arm: [
        [0.0, 18.0, 10.0, 6.0, 4.0, 0.0, 14.0, 14.0],
        [0.0, 22.0, 10.0, 4.0, 6.0, 40.0, 78.0, 76.0],
    ],
    elbow: [
        [0.0, 10.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 14.0, 6.0, 0.0, 0.0, 10.0, 10.0, 10.0],
    ],
    reach: [WHOLE; 2],
    weapon: [0.0, 14.0, 26.0, 40.0, 44.0, 50.0, 58.0, 58.0],
    blade: WHOLE,
};

impl Move {
    pub fn all() -> impl Iterator<Item = Self> {
        Self::value_variants().iter().copied()
    }

    /// As it is written in a command.
    pub fn name(self) -> String {
        self.to_possible_value()
            .map(|own| own.get_name().to_owned())
            .unwrap_or_default()
    }

    fn faced(self) -> Option<&'static Faced> {
        match self {
            // Its feet and its hand stay: see `carry`.
            Self::Idle
            | Self::Jump
            | Self::Flip
            | Self::Rise
            | Self::Spin
            | Self::Aerial
            | Self::Plunge
            | Self::Thrust
            | Self::Cleave
            | Self::Dash => None,
            Self::Walk => Some(&FACED_WALK),
            Self::Run => Some(&FACED_RUN),
            Self::Attack => Some(&FACED_ATTACK),
            Self::Hurt => Some(&FACED_HURT),
            Self::Die => Some(&FACED_DIE),
        }
    }

    fn table(self, manner: Manner, hold: Hold) -> &'static Table {
        let light = manner == Manner::Light;
        match (hold, self) {
            (Hold::Blade, Self::Cleave) if !light => return &HIGH_CLEAVE,
            (Hold::Blade, _) => {}
            (Hold::Spear, Self::Idle) => return &SPEAR_IDLE,
            (Hold::Spear, Self::Walk) => return &SPEAR_WALK,
            (Hold::Spear, Self::Run) if light => return &SPEAR_LIGHT_RUN,
            (Hold::Spear, Self::Run) => return &SPEAR_RUN,
            (Hold::Spear, Self::Dash) => return &SPEAR_DASH,
            (Hold::Spear, Self::Attack) if light => return &SPEAR_LIGHT_ATTACK,
            (Hold::Spear, Self::Attack) => return &SPEAR_ATTACK,
            (Hold::Spear, Self::Thrust) => return &SPEAR_THRUST,
            (Hold::Spear, Self::Cleave) => return &SPEAR_CLEAVE,
            (Hold::Heavy, Self::Run) if light => return &HEAVY_LIGHT_RUN,
            (Hold::Heavy, Self::Run) => return &HEAVY_RUN,
            (Hold::Heavy, Self::Attack) => return &HEAVY_ATTACK,
            (Hold::Heavy, Self::Cleave) => return &HEAVY_CLEAVE,
            (Hold::Staff, Self::Walk) => return &STAFF_WALK,
            (Hold::Staff, Self::Run) if light => return &STAFF_LIGHT_RUN,
            (Hold::Staff, Self::Run) => return &STAFF_RUN,
            (Hold::Staff, Self::Dash) => return &STAFF_DASH,
            (Hold::Staff, Self::Attack) if light => return &STAFF_LIGHT_ATTACK,
            (Hold::Staff, Self::Attack) => return &STAFF_ATTACK,
            (Hold::Staff, Self::Thrust) => return &STAFF_THRUST,
            (Hold::Staff, Self::Cleave) => return &STAFF_CLEAVE,
            _ => {}
        }
        match (self, manner) {
            (Self::Run, Manner::Light) => return &LIGHT_RUN,
            (Self::Jump, Manner::Light) => return &LIGHT_JUMP,
            (Self::Attack, Manner::Light) => return &LIGHT_ATTACK,
            _ => {}
        }
        match self {
            Self::Idle => &IDLE,
            Self::Walk => &WALK,
            Self::Run => &RUN,
            Self::Jump => &JUMP,
            Self::Flip => &FLIP,
            Self::Attack => &ATTACK,
            Self::Rise => &RISE,
            Self::Spin => &SPIN,
            Self::Aerial => &AERIAL,
            Self::Plunge => &PLUNGE,
            Self::Thrust => &THRUST,
            Self::Cleave => &CLEAVE,
            Self::Dash => &DASH,
            Self::Hurt => &HURT,
            Self::Die => &DIE,
        }
    }

    fn seen(self, recipe: &Recipe) -> &'static Table {
        match recipe.view {
            View::Side => self.table(recipe.manner, recipe.hold),
            View::Front => self.faced().map_or(&FRONT, |faced| &faced.of),
        }
    }

    /// Only what is drawn from the side can do all of them.
    pub fn is_for(self, view: View) -> bool {
        view == View::Side || self == Self::Idle || self.faced().is_some()
    }

    pub fn seconds(self, recipe: &Recipe) -> f32 {
        self.seen(recipe).seconds
    }

    pub fn frames(self, recipe: &Recipe) -> u32 {
        self.seen(recipe).frames
    }

    /// How many moments keep it smooth when a game goes on between them.
    pub fn moments(self, recipe: &Recipe) -> usize {
        self.seen(recipe).moments()
    }

    pub fn looped(self) -> bool {
        self.table(Manner::Heavy, Hold::Blade).looped
    }

    /// When it leaves the ground, is highest, and lands.
    pub fn air(self, recipe: &Recipe) -> Option<[f32; 3]> {
        self.seen(recipe).air
    }

    /// The share of the move that is over when the blow lands.
    pub fn lands(self, recipe: &Recipe) -> Option<f32> {
        self.seen(recipe).lands
    }
}

impl Table {
    /// How many moments keep it smooth when a game goes on between them: a blow is fast.
    fn moments(&self) -> usize {
        if self.looped {
            (self.seconds * 24.0).ceil() as usize
        } else {
            (self.seconds * 48.0).ceil() as usize + 1
        }
    }

    fn rolls(&self) -> bool {
        self.roll.iter().any(|turn| *turn != 0.0)
    }

    /// A curve through the keys, at a share of the move.
    fn at(&self, track: &Track, time: f32) -> f32 {
        let last = track.len() - 1;
        let time = if self.looped {
            time.rem_euclid(1.0)
        } else {
            time.clamp(0.0, 1.0)
        };
        let n = self
            .times
            .iter()
            .rposition(|key| *key <= time)
            .unwrap_or(0)
            .min(if self.looped { last } else { last - 1 });
        // The key `k` places on, around the end of a loop.
        let key = |k: isize| {
            let place = n as isize + k;
            if self.looped {
                let count = track.len() as isize;
                let round = place.div_euclid(count) as f32;
                let place = place.rem_euclid(count) as usize;
                (self.times[place] + round, track[place])
            } else {
                let place = place.clamp(0, last as isize) as usize;
                (self.times[place], track[place])
            }
        };
        let [(ta, a), (tb, b), (tc, c), (td, d)] = [-1, 0, 1, 2].map(key);
        let long = tc - tb;
        let slope = |t0: f32, v0: f32, t1: f32, v1: f32| {
            if t1 > t0 { (v1 - v0) / (t1 - t0) } else { 0.0 }
        };
        // Still at both ends of a move that ends.
        let at_end = |from: f32, to: f32| !self.looped && from == to;
        let first = if at_end(ta, tb) {
            0.0
        } else {
            slope(ta, a, tc, c)
        } * long;
        let then = if at_end(tc, td) {
            0.0
        } else {
            slope(tb, b, td, d)
        } * long;
        let t = (time - tb) / long;
        let (t2, t3) = (t * t, t * t * t);
        (2.0 * t3 - 3.0 * t2 + 1.0) * b
            + (t3 - 2.0 * t2 + t) * first
            + (3.0 * t2 - 2.0 * t3) * c
            + (t3 - t2) * then
    }
}

/// Turns around `from` and puts that place at `to`.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    from: Spot,
    to: Spot,
    cos: f32,
    sin: f32,
    /// Seen from its end a thing looks shorter: this line of the drawing, and how long it looks, 1 for all of it.
    line: Spot,
    long: f32,
}

impl Place {
    pub fn degrees(&self) -> f32 {
        self.sin.atan2(self.cos).to_degrees()
    }

    /// More degrees bring the lower end forward.
    pub fn new(from: Spot, to: Spot, degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Self {
            from,
            to,
            cos,
            sin,
            line: [0.0, 1.0],
            long: 1.0,
        }
    }

    fn short(mut self, line: Spot, long: f32) -> Self {
        let whole = line[0].hypot(line[1]).max(1e-6);
        self.line = line.map(|n| n / whole);
        self.long = long;
        self
    }

    fn stretch(&self, [x, y]: Spot, long: f32) -> Spot {
        let by = (x * self.line[0] + y * self.line[1]) * (long - 1.0);
        [x + self.line[0] * by, y + self.line[1] * by]
    }

    pub fn apply(&self, at: Spot) -> Spot {
        let [x, y] = self.stretch([at[0] - self.from[0], at[1] - self.from[1]], self.long);
        [
            self.to[0] + x * self.cos + y * self.sin,
            self.to[1] - x * self.sin + y * self.cos,
        ]
    }

    /// Where a place of the picture is in the drawing of the recipe.
    pub fn back(&self, at: Spot) -> Spot {
        let [x, y] = [at[0] - self.to[0], at[1] - self.to[1]];
        let turned = [x * self.cos - y * self.sin, x * self.sin + y * self.cos];
        let [x, y] = self.stretch(turned, 1.0 / self.long);
        [self.from[0] + x, self.from[1] + y]
    }

    /// The same, turned with something else.
    fn turned(mut self, turn: &Self) -> Self {
        self.to = turn.apply(self.to);
        (self.cos, self.sin) = (
            self.cos * turn.cos - self.sin * turn.sin,
            self.sin * turn.cos + self.cos * turn.sin,
        );
        self
    }

    fn moved(mut self, by: Spot) -> Self {
        self.to = [self.to[0] + by[0], self.to[1] + by[1]];
        self
    }
}

/// Places of a chain, from where the cloth is held.
pub type Chain = Vec<Spot>;
const LINKS: usize = 14;

/// Where every part is in one frame.
#[derive(Debug, Clone)]
pub struct Pose {
    pelvis: Place,
    chest: Place,
    head: Place,
    /// Near, far; upper arm, forearm, hand, thigh, shin, foot.
    limbs: [[Place; 6]; 2],
    weapon: Option<Place>,
    /// For each part that hangs, by its number: how far it swung.
    hangs: Vec<Option<f32>>,
    cloths: Vec<Option<Chain>>,
}

impl Pose {
    pub fn bone(&self, bone: Bone, side: Side) -> Place {
        let limb = |n: usize| self.limbs[usize::from(side == Side::Far)][n];
        match bone {
            Bone::Pelvis => self.pelvis,
            Bone::Chest => self.chest,
            Bone::Head => self.head,
            Bone::UpperArm => limb(0),
            Bone::Forearm => limb(1),
            Bone::Hand => limb(2),
            Bone::Thigh => limb(3),
            Bone::Shin => limb(4),
            Bone::Foot => limb(5),
            Bone::Weapon => self.weapon.unwrap_or(limb(2)),
        }
    }

    pub fn place(&self, number: usize, part: &Part, side: Side) -> Place {
        let bone = self.bone(part.on, side);
        match (part.hang, self.hangs[number]) {
            (Some(from), Some(degrees)) => Place::new(from, bone.apply(from), degrees),
            _ => bone,
        }
    }

    pub fn cloth(&self, number: usize) -> Option<&Chain> {
        self.cloths[number].as_ref()
    }

    /// Turns all of it around one place.
    fn roll(&mut self, around: Spot, degrees: f32) {
        let turn = Place::new(around, around, degrees);
        for place in self.places() {
            *place = place.turned(&turn);
        }
    }

    fn places(&mut self) -> impl Iterator<Item = &mut Place> {
        [&mut self.pelvis, &mut self.chest, &mut self.head]
            .into_iter()
            .chain(self.limbs.as_flattened_mut())
            .chain(self.weapon.as_mut())
    }

    fn shift(&mut self, by: Spot) {
        for place in self.places() {
            *place = place.moved(by);
        }
    }
}

/// How far a line leans forward from hanging straight down, in degrees.
fn angle(from: Spot, to: Spot) -> f32 {
    (to[0] - from[0]).atan2(to[1] - from[1]).to_degrees()
}

/// How low the soles are when it stands.
pub fn ground(recipe: &Recipe) -> f32 {
    recipe
        .parts
        .iter()
        .filter(|part| part.on == Bone::Foot)
        .flat_map(|part| &part.shapes)
        .flat_map(|shape| &shape.points)
        .map(|dot| dot.at[1])
        .fold(f32::MIN, f32::max)
}

/// How much room is under the soles, in legs: in the air nothing lies on the ground.
pub fn above(air: Option<[f32; 3]>, time: f32) -> f32 {
    const RISES: f32 = 0.12;
    air.map_or(0.0, |[leaves, _, lands]| {
        // One that begins or ends in the air is as high there as in the middle.
        let up = if leaves == 0.0 {
            1.0
        } else {
            (time - leaves) / RISES
        };
        let down = if lands == 1.0 {
            1.0
        } else {
            (lands - time) / RISES
        };
        up.min(down).clamp(0.0, 1.0)
    })
}

/// The numbers of all joints at one moment.
#[derive(Clone, Copy, Default)]
struct Bend {
    lean: f32,
    nod: f32,
    tip: f32,
    thigh: [f32; 2],
    knee: [f32; 2],
    foot: [f32; 2],
    arm: [f32; 2],
    elbow: [f32; 2],
    weapon: f32,
    twist: f32,
    turn: f32,
    /// The feet stay, and the hip sinks this far, in legs.
    sinks: Option<f32>,
}

/// All frames of a move, or the figure as it stands when there is none.
pub fn poses(recipe: &Recipe, action: Option<Move>, frames: u32) -> Vec<Pose> {
    if recipe.view == View::Front {
        return front(recipe, action, frames as usize);
    }
    let Some(action) = action else {
        let mut pose = stand(recipe, &still(recipe));
        if recipe.hold == Hold::Spear {
            grab(recipe, &mut pose, 1.0);
        }
        pose.hangs = recipe.parts.iter().map(|_| None).collect();
        pose.cloths = recipe
            .parts
            .iter()
            .map(|part| part.cloth.map(|[from, to]| straight(from, to)))
            .collect();
        return vec![pose];
    };
    let dance = |action: Move, frames: u32| {
        Dance {
            recipe,
            table: action.table(recipe.manner, recipe.hold),
            frames: frames as usize,
            // Half turned, it stands as it is drawn; from the side it is drawn with a hanging arm and needs a stance.
            rest: recipe.far_joints.map(|_| still(recipe)),
            waits: action == Move::Idle,
        }
        .poses()
    };
    let mut poses = dance(action, frames);
    // Hair and cloth of the move before it, and of the one after.
    let at = |action: Move, share: f32| {
        let frames = if recipe.pictures {
            action.moments(recipe) as u32
        } else {
            action.frames(recipe)
        };
        let mut poses = dance(action, frames);
        poses.swap_remove((share * (poses.len() - 1) as f32).round() as usize)
    };
    let jump = |mark: usize, share: f32| {
        let air = Move::Jump.air(recipe).unwrap_or_default();
        at(Move::Jump, air[mark] * share)
    };
    match action {
        Move::Flip => meet(&mut poses, &jump(1, 1.0), &jump(1, 1.0)),
        Move::Aerial => meet(&mut poses, &jump(1, 1.0), &jump(2, 0.94)),
        Move::Plunge => meet(&mut poses, &jump(1, 1.0), &at(Move::Idle, 0.0)),
        Move::Thrust => meet(&mut poses, &at(Move::Dash, 0.5), &at(Move::Idle, 0.0)),
        Move::Cleave => meet(&mut poses, &at(Move::Run, 0.5), &at(Move::Idle, 0.0)),
        _ => {}
    }
    poses
}

/// Lets loose things begin as they hang in `first` and end as in `last`, seen from where they are held: no jump when one move goes over into another.
fn meet(poses: &mut [Pose], first: &Pose, last: &Pose) {
    let count = poses.len().saturating_sub(1).max(1) as f32;
    for (n, pose) in poses.iter_mut().enumerate() {
        let time = n as f32 / count;
        let (other, near) = if time < 0.3 {
            (first, 1.0 - time / 0.2)
        } else {
            (last, (time - 0.4) / 0.32)
        };
        let near = near.clamp(0.0, 1.0);
        let near = near * near * (3.0 - 2.0 * near);
        for (own, goal) in pose.cloths.iter_mut().zip(&other.cloths) {
            let (Some(own), Some(goal)) = (own, goal) else {
                continue;
            };
            let by = [0, 1].map(|k| own[0][k] - goal[0][k]);
            for (at, to) in own.iter_mut().zip(goal) {
                *at = mix(*at, [to[0] + by[0], to[1] + by[1]], near);
            }
        }
    }
}

/// How far a lunge carries the figure in each frame; nothing when it stays in its place.
pub fn ahead(recipe: &Recipe, action: Move, frames: u32) -> Vec<f32> {
    let table = action.seen(recipe);
    if recipe.view == View::Front || table.ahead.iter().all(|far| *far == 0.0) {
        return Vec::new();
    }
    let dance = Dance {
        recipe,
        table,
        frames: frames as usize,
        rest: None,
        waits: false,
    };
    let leg = reach(&recipe.joints);
    (0..dance.frames)
        .map(|n| table.at(&table.ahead, dance.time(n)) * leg)
        .collect()
}

/// The middle of the blade and its tip, at `count` moments of the move. Empty without a weapon.
pub fn blades(recipe: &Recipe, action: Move, count: u32) -> Vec<[Spot; 2]> {
    let Some([grip, tip]) = recipe.joints.weapon else {
        return Vec::new();
    };
    // The feet decide how high it stands, and the whole body when it rolls or falls; what hangs loosely never does.
    let mut bare = recipe.clone();
    bare.parts.retain(|part| part.cloth.is_none());
    poses(&bare, Some(action), count)
        .iter()
        .filter_map(|pose| pose.weapon)
        .map(|place| [mix(grip, tip, 0.35), tip].map(|at| place.apply(at)))
        .collect()
}

/// For each frame, where the blade was just before, from the oldest place to the newest.
pub fn trails(recipe: &Recipe, action: Move, frames: u32) -> Vec<Vec<Mark>> {
    const EACH: usize = 12;
    let (Some([grip, tip]), Some(lands)) = (recipe.joints.weapon, action.lands(recipe)) else {
        return vec![Vec::new(); frames as usize];
    };
    let cuts = action.seen(recipe).cuts;
    let count = (frames as usize - 1) * EACH + 1;
    let blades = blades(recipe, action, count as u32);
    let long = distance(grip, tip);
    // Lengths of the blade that the tip goes in one move, at this speed: slow ones leave no trail.
    let fast = |n: usize| {
        let step = distance(blades[n.max(1) - 1][1], blades[n.max(1)][1]) / long;
        // The way back up is not a blow.
        let time = n as f32 / count as f32;
        let strikes = time > lands - cuts && time < lands + 0.12;
        ((step * count as f32 - 11.0) / 7.0).clamp(0.0, 1.0) * f32::from(u8::from(strikes))
    };
    let back = (cuts * count as f32) as usize;
    (0..frames as usize)
        .map(|frame| {
            let now = frame * EACH;
            let marks: Vec<Mark> = (now.saturating_sub(back)..=now)
                .map(|n| Mark {
                    blade: blades[n],
                    number: n,
                    fresh: (1.0 - (now - n) as f32 / back as f32) * fast(n),
                })
                .collect();
            if marks.iter().any(|mark| mark.fresh > 0.05) {
                marks
            } else {
                Vec::new()
            }
        })
        .collect()
}

/// The numbers of the joints in the drawing itself.
fn still(recipe: &Recipe) -> Bend {
    let limbs = [Side::Near, Side::Far].map(|side| recipe.limbs(side));
    let thigh = limbs.map(|own| angle(own.hip, own.knee));
    let arm = limbs.map(|own| angle(own.shoulder, own.elbow));
    Bend {
        weapon: recipe.joints.weapon.map_or(0.0, |[a, b]| angle(a, b)),
        knee: [0, 1].map(|n| thigh[n] - angle(limbs[n].knee, limbs[n].ankle)),
        elbow: [0, 1].map(|n| angle(limbs[n].elbow, limbs[n].wrist) - arm[n]),
        thigh,
        arm,
        ..Bend::default()
    }
}

/// A figure that looks at us: the feet stay, and so does the hand on a weapon; the body moves over them.
fn front(recipe: &Recipe, action: Option<Move>, frames: usize) -> Vec<Pose> {
    let faced = action.and_then(Move::faced);
    let dance = Dance {
        recipe,
        table: faced.map_or(&FRONT, |faced| &faced.of),
        frames,
        rest: None,
        waits: false,
    };
    let mut poses: Vec<Pose> = match faced {
        Some(faced) => dance.faced(faced),
        None => (0..frames)
            .map(|n| breathe(recipe, action.is_some(), n as f32 / frames as f32))
            .collect(),
    };
    let rest = |part: &Part| part.cloth.map(|[from, to]| straight(from, to));
    for part in &recipe.parts {
        let cloth = match (part.cloth, action) {
            (Some(ends), Some(_)) => Some(dance.cloth(part, ends, &poses, reach(&recipe.joints))),
            _ => None,
        };
        for (n, pose) in poses.iter_mut().enumerate() {
            // A plate that hangs stays upright while the hip moves.
            pose.hangs.push(part.hang.map(|_| 0.0));
            let chain = match &cloth {
                Some(all) => Some(all[n].clone()),
                None => rest(part),
            };
            pose.cloths.push(chain);
        }
    }
    poses
}

fn breathe(recipe: &Recipe, moves: bool, time: f32) -> Pose {
    let size = reach(&recipe.joints) / 400.0;
    let wave = |late: f32| {
        if moves {
            (TAU * time - late).sin()
        } else {
            0.0
        }
    };
    // Hip, then chest, then head, then hand: each follows the one before.
    let still = recipe.stance;
    let stance = Stance {
        down: still.down + 3.5 * size * wave(0.0),
        side: still.side + 3.0 * size * wave(0.6),
        lean: still.lean + 1.3 * wave(0.9),
        head: still.head + 1.8 * wave(1.6),
    };
    carry(recipe, &stance, [2.6 * wave(1.5), 4.0 * wave(2.3)])
}

fn carry(recipe: &Recipe, stance: &Stance, swing: Spot) -> Pose {
    let joints = &recipe.joints;
    let root = [joints.neck[0], joints.hip[1]];
    let to = [root[0] + stance.side, root[1] + stance.down];
    let pelvis = Place::new(root, to, -stance.lean * 0.35);
    let chest = Place::new(joints.waist, pelvis.apply(joints.waist), stance.lean);
    let head = Place::new(joints.neck, chest.apply(joints.neck), stance.head);
    let limbs = [Side::Near, Side::Far].map(|side| {
        let own = recipe.limbs(side);
        let shoulder = chest.apply(own.shoulder);
        let arm = [own.shoulder, own.elbow, own.wrist];
        let [upper, fore, hand] = if side == Side::Near && joints.weapon.is_some() {
            bend(arm, shoulder, own.wrist, 1.0)
        } else {
            let upper = Place::new(own.shoulder, shoulder, swing[0]);
            let fore = Place::new(own.elbow, upper.apply(own.elbow), swing[1]);
            let hand = Place::new(own.wrist, fore.apply(own.wrist), swing[1]);
            [upper, fore, hand]
        };
        // Knees go outwards.
        let out = if side == Side::Near { 1.0 } else { -1.0 };
        let leg = [own.hip, own.knee, own.ankle];
        let [thigh, shin, foot] = bend(leg, pelvis.apply(own.hip), own.ankle, out);
        [upper, fore, hand, thigh, shin, foot]
    });
    Pose {
        pelvis,
        chest,
        head,
        limbs,
        weapon: joints.weapon.map(|[grip, _]| Place::new(grip, grip, 0.0)),
        hangs: Vec::new(),
        cloths: Vec::new(),
    }
}

/// Two bones from `start` to `end`: where the joint between them has to be. `out` says to which side it goes when the
/// drawing is straight.
fn bend(old: [Spot; 3], start: Spot, end: Spot, out: f32) -> [Place; 3] {
    let [upper, lower] = [distance(old[0], old[1]), distance(old[1], old[2])];
    let far = distance(start, end).min((upper + lower) * 0.9999);
    let far = far.max((upper - lower).abs() + 1e-3);
    let whole = distance(old[0], old[2]).max(1e-6);
    let off = ((old[2][0] - old[0][0]) * (old[1][1] - old[0][1])
        - (old[2][1] - old[0][1]) * (old[1][0] - old[0][0]))
        / whole;
    let side = if off.abs() > whole * 0.03 { off } else { out };
    let open = ((upper * upper + far * far - lower * lower) / (2.0 * upper * far))
        .clamp(-1.0, 1.0)
        .acos();
    let way = (end[1] - start[1]).atan2(end[0] - start[0]) + open.copysign(side);
    let joint = [start[0] + way.cos() * upper, start[1] + way.sin() * upper];
    let turned = |from: usize, new: Spot, next: Spot| {
        Place::new(
            old[from],
            new,
            angle(new, next) - angle(old[from], old[from + 1]),
        )
    };
    [
        turned(0, start, joint),
        turned(1, joint, end),
        Place::new(old[2], end, 0.0),
    ]
}

fn straight(from: Spot, to: Spot) -> Chain {
    (0..LINKS)
        .map(|n| mix(from, to, n as f32 / (LINKS - 1) as f32))
        .collect()
}

/// From the hip to the ankle.
pub fn reach(joints: &Joints) -> f32 {
    distance(joints.hip, joints.knee) + distance(joints.knee, joints.ankle)
}

/// The other hand goes to the shaft, behind the first one, as far as the arm is long.
fn grab(recipe: &Recipe, pose: &mut Pose, share: f32) {
    let (Some([grip, tip]), Some(weapon)) = (recipe.joints.weapon, &pose.weapon) else {
        return;
    };
    if share <= 0.0 {
        return;
    }
    let own = recipe.limbs(Side::Far);
    let long = distance(own.shoulder, own.elbow) + distance(own.elbow, own.wrist);
    let behind = long
        * if recipe.hold == Hold::Heavy {
            0.30
        } else {
            0.62
        };
    let way = distance(grip, tip).max(1e-3);
    let held = weapon.apply([0, 1].map(|n| grip[n] - (tip[n] - grip[n]) / way * behind));
    let arm = &mut pose.limbs[1];
    let start = arm[0].apply(own.shoulder);
    let goal = mix(arm[2].apply(own.wrist), held, share);
    let far = distance(start, goal).max(1e-3);
    let goal = mix(start, goal, (long * 0.995 / far).min(1.0));
    let [upper, fore, _] = bend([own.shoulder, own.elbow, own.wrist], start, goal, 1.0);
    // The hand goes on in the line of the arm.
    let hand = Place {
        from: own.wrist,
        to: goal,
        ..fore
    };
    [arm[0], arm[1], arm[2]] = [upper, fore, hand];
}

/// Keeps the tip of the weapon out of the ground: it leans further to its side, and where it swings through below it
/// comes towards us and looks shorter, so it never jumps from one side to the other.
fn clear(joints: &Joints, pose: &mut Pose, floor: f32) {
    let (Some([grip, tip]), Some(weapon)) = (joints.weapon, &mut pose.weapon) else {
        return;
    };
    // One that is drawn with its point in the ground stays there.
    let floor = floor.max(tip[1]);
    let hand = weapon.apply(grip);
    let to = weapon.apply(tip);
    if to[1] <= floor {
        return;
    }
    let long = distance(hand, to);
    let room = (floor - hand[1]).max(0.0);
    let leans = angle(hand, to);
    // Never 0: the tip may be under the ground by less than a number can tell.
    let least = (room / long).min(1.0).acos().to_degrees().max(0.01);
    let share = 1.0 - (1.0 - leans.abs() / least).clamp(0.0, 1.0).powi(2);
    let goal = least * share * leans.signum();
    let looks = (room / (long * goal.to_radians().cos()).max(1e-3)).clamp(0.1, 1.0);
    *weapon = Place::new(grip, hand, goal - angle(grip, tip))
        .short([tip[0] - grip[0], tip[1] - grip[1]], looks);
}

fn stand(recipe: &Recipe, bend: &Bend) -> Pose {
    let joints = &recipe.joints;
    let leg = reach(joints);
    let sunk = [
        joints.hip[0],
        joints.hip[1] + bend.sinks.unwrap_or(0.0) * leg,
    ];
    let pelvis = Place::new(joints.hip, sunk, -bend.tip);
    let chest = Place::new(joints.waist, pelvis.apply(joints.waist), -bend.lean);
    let head = Place::new(joints.neck, chest.apply(joints.neck), -bend.nod);
    let limbs = [Side::Near, Side::Far].map(|which| {
        let own = recipe.limbs(which);
        let side = usize::from(which == Side::Far);
        let step = bend.twist * (1.0 - 2.0 * side as f32);
        // Drawn with joints of its own the far side is where it is; else it is a little further on.
        let far = if recipe.far_joints.is_some() {
            0.0
        } else {
            side as f32
        };
        let turn = if recipe.pictures { 0.0 } else { bend.turn };
        let mut shoulder = mix(own.shoulder, joints.shoulder, turn);
        if let (Side::Near, Some(far)) = (which, recipe.far_joints) {
            // An arm that swings back takes its shoulder along, or it would cross the whole chest.
            let back = ((0.17 - bend.arm[0].to_radians().sin()) / 0.81).clamp(0.0, 1.0);
            let back = back * back * (3.0 - 2.0 * back) * turn;
            shoulder = mix(shoulder, far.shoulder, back);
        }
        let shoulder = chest.apply(shoulder);
        let shoulder = [
            shoulder[0] + leg * (0.10 * far - 0.035 * step),
            shoulder[1] - leg * 0.01 * far,
        ];
        let hip = pelvis.apply(mix(own.hip, joints.hip, bend.turn));
        let hip = [
            hip[0] + leg * (0.04 * far + 0.025 * step),
            hip[1] - leg * 0.012 * far,
        ];
        let arm = Place::new(
            own.shoulder,
            shoulder,
            bend.arm[side] - angle(own.shoulder, own.elbow),
        );
        let turn = bend.arm[side] + bend.elbow[side] - angle(own.elbow, own.wrist);
        let forearm = Place::new(own.elbow, arm.apply(own.elbow), turn);
        let hand = Place::new(own.wrist, forearm.apply(own.wrist), turn);
        if bend.sinks.is_some() {
            let [thigh, shin, foot] =
                self::bend([own.hip, own.knee, own.ankle], hip, own.ankle, -1.0);
            return [arm, forearm, hand, thigh, shin, foot];
        }
        let thigh = Place::new(own.hip, hip, bend.thigh[side] - angle(own.hip, own.knee));
        let shin = Place::new(
            own.knee,
            thigh.apply(own.knee),
            bend.thigh[side] - bend.knee[side] - angle(own.knee, own.ankle),
        );
        let foot = Place::new(own.ankle, shin.apply(own.ankle), bend.foot[side]);
        [arm, forearm, hand, thigh, shin, foot]
    });
    let weapon = joints.weapon.map(|[grip, tip]| {
        Place::new(
            grip,
            limbs[0][2].apply(grip),
            bend.weapon - angle(grip, tip),
        )
    });
    Pose {
        pelvis,
        chest,
        head,
        limbs,
        weapon,
        hangs: Vec::new(),
        cloths: Vec::new(),
    }
}

struct Dance<'a> {
    recipe: &'a Recipe,
    table: &'static Table,
    frames: usize,
    /// The numbers it stands with, when that is how it is drawn.
    rest: Option<Bend>,
    /// Stands in its place: the feet stay, and it only breathes.
    waits: bool,
}

/// Small steps of the springs in one frame.
const FINE: usize = 24;

impl Dance<'_> {
    fn time(&self, frame: usize) -> f32 {
        // A loop has no last moment; a move that ends shows its last one.
        let last = if self.table.looped {
            self.frames
        } else {
            self.frames.saturating_sub(1).max(1)
        };
        frame as f32 / last as f32
    }

    /// Follows a goal late and swings over it. `own` is how often it swings by itself in the move.
    fn spring(&self, own: f32, calm: f32, goal: impl Fn(f32) -> f32) -> Vec<f32> {
        let steps = self.frames * FINE;
        let share = 1.0 / steps as f32;
        let hard = TAU * own;
        let (mut at, mut speed) = (goal(0.0), 0.0);
        let mut seen = Vec::with_capacity(self.frames);
        // A loop runs until its start and its end fit.
        let rounds = if self.table.looped { 7 } else { 1 };
        for step in 0..steps * rounds {
            if step >= steps * (rounds - 1) && step % FINE == 0 {
                seen.push(at);
            }
            let time = (step % steps) as f32 * share * self.time(self.frames);
            speed += (hard * hard * (goal(time) - at) - 2.0 * calm * hard * speed) * share;
            at += speed * share;
        }
        if !self.table.looped && !self.table.stays {
            // What still swings comes to rest before the end, or the next move begins with a jump.
            let left = goal(1.0) - seen.last().copied().unwrap_or(at);
            for (n, own) in seen.iter_mut().enumerate() {
                let late = ((self.time(n) - 0.65) / 0.35).clamp(0.0, 1.0);
                *own += left * late * late * (3.0 - 2.0 * late);
            }
        }
        seen
    }

    /// The keys of a track, from and back to how the figure stands.
    fn keys(&self, track: &Track, rest: impl Fn(&Bend) -> f32) -> Track {
        let mut keys = *track;
        let Some(rest) = self.rest.as_ref().map(rest) else {
            return keys;
        };
        if self.waits {
            return keys.map(|key| key - track[0] + rest);
        }
        if !self.table.looped {
            let [begins, ends] = self.is_joined();
            if !begins {
                keys[0] = rest;
            }
            if !self.table.stays && !ends {
                keys[keys.len() - 1] = rest;
            }
        }
        keys
    }

    /// Whether it begins, and ends, in the middle of something else: in the air, or out of a run.
    fn is_joined(&self) -> [bool; 2] {
        self.table
            .air
            .map_or([self.table.joins, false], |[leaves, _, lands]| {
                [leaves == 0.0, lands == 1.0]
            })
    }

    fn bends(&self) -> Vec<Bend> {
        let table = self.table;
        let [arm, elbow] = match (&table.armed, self.recipe.joints.weapon) {
            (Some(armed), Some(_)) => [&armed[0], &armed[1]],
            _ => [&table.arm[0], &table.elbow[0]],
        };
        let soft = |track: Track, own: f32, calm: f32| {
            self.spring(own, calm, |time| table.at(&track, time))
        };
        let leans = self.keys(&table.lean, |rest| rest.lean);
        let lean = soft(leans, 5.0, 0.7);
        let nod = self.spring(3.5, 0.5, |time| table.at(&leans, time) * table.nod);
        let tip = soft(self.keys(&table.tip, |rest| rest.tip), 5.0, 0.7);
        let arms = [arm, &table.arm[1]];
        let arms = [0, 1].map(|n| soft(self.keys(arms[n], |rest| rest.arm[n]), 5.0, 0.7));
        let elbows = [elbow, &table.elbow[1]];
        let elbows = [0, 1].map(|n| soft(self.keys(elbows[n], |rest| rest.elbow[n]), 4.0, 0.6));
        let weapon = self.keys(&table.weapon, |rest| rest.weapon);
        // A blow must land when it says so.
        let weapon = if table.lands.is_some() {
            soft(weapon, 7.0, 0.8)
        } else {
            soft(weapon, 2.0, 0.4)
        };
        let thigh = [0, 1].map(|n| self.keys(&table.thigh[n], |rest| rest.thigh[n]));
        let knee = [0, 1].map(|n| self.keys(&table.knee[n], |rest| rest.knee[n]));
        let foot = [0, 1].map(|n| self.keys(&table.foot[n], |rest| rest.foot[n]));
        (0..self.frames)
            .map(|n| {
                let time = self.time(n);
                let pair = |pair: &Pair| [0, 1].map(|side| table.at(&pair[side], time));
                Bend {
                    lean: lean[n],
                    nod: nod[n],
                    tip: tip[n],
                    thigh: pair(&thigh),
                    knee: pair(&knee),
                    foot: pair(&foot),
                    arm: [arms[0][n], arms[1][n]],
                    elbow: [elbows[0][n], elbows[1][n]],
                    weapon: weapon[n],
                    twist: table.twist * (TAU * time).cos(),
                    turn: self.rest.map_or(0.0, |_| table.at(&table.turn, time)),
                    sinks: (self.waits && self.rest.is_some())
                        .then(|| 0.012 * (1.0 - (TAU * time).cos())),
                }
            })
            .collect()
    }

    fn poses(&self) -> Vec<Pose> {
        let joints = &self.recipe.joints;
        let leg = reach(joints);
        let bends = self.bends();
        let mut poses: Vec<_> = bends.iter().map(|bend| stand(self.recipe, bend)).collect();
        for (n, pose) in poses.iter_mut().enumerate() {
            let roll = self.table.at(&self.table.roll, self.time(n));
            // Around the belly.
            let belly = pose.pelvis.apply(mix(joints.hip, joints.waist, 0.7));
            pose.roll(belly, roll);
        }
        let hold = |n: usize, pose: &mut Pose| {
            let share = self.table.at(&self.table.both_hands, self.time(n));
            grab(self.recipe, pose, share);
        };
        let mut held = poses.clone();
        for (n, pose) in held.iter_mut().enumerate() {
            hold(n, pose);
        }
        let lifts = self.lifts(&held, leg);
        let ground = ground(self.recipe);
        for (n, (pose, lift)) in poses.iter_mut().zip(&lifts).enumerate() {
            let ahead = self.table.at(&self.table.ahead, self.time(n));
            pose.shift([ahead * leg, *lift]);
            let floor = ground + leg * above(self.table.air, self.time(n));
            clear(joints, pose, floor);
            hold(n, pose);
            if self.table.stays {
                self.lay(pose, self.time(n));
            }
        }
        // How hard the ground pushes, as the second difference of the height, in legs for each move squared.
        let push: Vec<f32> = (0..self.frames)
            .map(|n| {
                let at = |k: usize| lifts[(n + k) % self.frames];
                let around = at(self.frames - 1) + at(1) - 2.0 * at(0);
                if !self.table.looped && (n == 0 || n + 1 == self.frames) {
                    0.0
                } else {
                    around * (self.frames as f32).powi(2) / leg
                }
            })
            .collect();
        for (number, part) in self.recipe.parts.iter().enumerate() {
            let hang = part.hang.map(|from| self.hang(part, from, &bends, &push));
            let cloth = part.cloth.map(|ends| self.cloth(part, ends, &poses, leg));
            for (n, pose) in poses.iter_mut().enumerate() {
                pose.hangs.push(hang.as_ref().map(|all| all[n]));
                pose.cloths.push(cloth.as_ref().map(|all| all[n].clone()));
            }
            debug_assert_eq!(poses[0].hangs.len(), number + 1);
        }
        poses
    }

    /// Seen from the front or from behind: legs that step look shorter, not bent.
    fn faced(&self, faced: &Faced) -> Vec<Pose> {
        let (recipe, table) = (self.recipe, self.table);
        let joints = &recipe.joints;
        let leg = reach(joints);
        let soft = |track: &Track, own: f32| self.spring(own, 0.7, |time| table.at(track, time));
        let [lean, head] = [&faced.lean, &faced.head].map(|track| soft(track, 4.5));
        let both = |pair: &Pair| [0, 1].map(|n| soft(&pair[n], 5.0));
        let (arms, elbows) = (both(&faced.arm), both(&faced.elbow));
        let weapon = soft(&faced.weapon, 7.0);
        let root = [joints.neck[0], joints.hip[1]];
        let line = |from: Spot, to: Spot| [to[0] - from[0], to[1] - from[1]];
        const DOWN: Spot = [0.0, 1.0];
        let mut poses: Vec<Pose> = (0..self.frames)
            .map(|n| {
                let at = |track: &Track| table.at(track, self.time(n));
                let to = [
                    root[0] + recipe.stance.side + at(&faced.side) * leg,
                    root[1] + recipe.stance.down + at(&faced.down) * leg,
                ];
                let lean = recipe.stance.lean + lean[n];
                let pelvis = Place::new(root, to, -lean * 0.35);
                let chest = Place::new(joints.waist, pelvis.apply(joints.waist), lean);
                let head = Place::new(
                    joints.neck,
                    chest.apply(joints.neck),
                    lean * table.nod + recipe.stance.head + head[n],
                );
                let limbs = [0, 1].map(|side| {
                    let own = recipe.limbs([Side::Near, Side::Far][side]);
                    // Outwards is to the left for the near side.
                    let out = [-1.0, 1.0][side];
                    let long = at(&faced.reach[side]);
                    let up = out * arms[side][n];
                    let arm = Place::new(own.shoulder, chest.apply(own.shoulder), up)
                        .short(line(own.shoulder, own.elbow), long);
                    let turn = up + out * elbows[side][n];
                    let fore = Place::new(own.elbow, arm.apply(own.elbow), turn)
                        .short(line(own.elbow, own.wrist), long);
                    let hand = Place::new(own.wrist, fore.apply(own.wrist), turn);
                    let hip = pelvis.apply(own.hip);
                    let sole = own.ankle[1] - at(&faced.lift[side]) * leg;
                    // One that kneels has its shins behind it.
                    let long = ((sole - hip[1]) / (own.ankle[1] - own.hip[1])).clamp(0.2, 1.3);
                    let thigh = Place::new(own.hip, hip, 0.0).short(DOWN, long);
                    let shin = Place::new(own.knee, thigh.apply(own.knee), 0.0).short(DOWN, long);
                    let foot = Place::new(own.ankle, shin.apply(own.ankle), 0.0);
                    [arm, fore, hand, thigh, shin, foot]
                });
                let weapon = joints.weapon.map(|[grip, tip]| {
                    // It is drawn as it hangs, aside; it is short along itself.
                    let held = limbs[0][2].apply(grip);
                    Place::new(grip, held, -weapon[n]).short(line(grip, tip), at(&faced.blade))
                });
                Pose {
                    pelvis,
                    chest,
                    head,
                    limbs,
                    weapon,
                    hangs: Vec::new(),
                    cloths: Vec::new(),
                }
            })
            .collect();
        if table.stays {
            let lifts = self.lifts(&poses, leg);
            for (pose, lift) in poses.iter_mut().zip(lifts) {
                pose.shift([0.0, lift]);
            }
        }
        poses
    }

    /// One that has fallen: the arms go down to the ground, however thick the body is, and what is held lies there.
    fn lay(&self, pose: &mut Pose, time: f32) {
        let late = ((time - 0.68) / 0.16).clamp(0.0, 1.0);
        let late = late * late * (3.0 - 2.0 * late);
        if late == 0.0 {
            return;
        }
        let drawn = |bones: &[Bone], side: Side| -> Vec<(Bone, Spot)> {
            let own = self.recipe.parts.iter();
            own.filter(|part| bones.contains(&part.on) && part.is_on(side))
                .flat_map(|part| part.shapes.iter().map(move |shape| (part.on, shape)))
                .filter(|(_, shape)| !shape.patch && !shape.cut)
                .flat_map(|(bone, shape)| {
                    let line = Outline::of(&shape.points).line;
                    line.into_iter().map(move |at| (bone, at))
                })
                .collect()
        };
        let lowest = |spots: &mut dyn Iterator<Item = f32>| spots.fold(f32::MIN, f32::max);
        let feet = [Side::Near, Side::Far].map(|side| drawn(&[Bone::Foot], side));
        let ground = lowest(&mut feet.iter().flatten().map(|(_, at)| at[1]));
        for side in [Side::Near, Side::Far] {
            let shoulder = pose
                .bone(Bone::UpperArm, side)
                .apply(self.recipe.limbs(side).shoulder);
            let arm: Vec<Spot> = drawn(&[Bone::Forearm, Bone::Hand], side)
                .into_iter()
                .map(|(bone, at)| pose.bone(bone, side).apply(at))
                .collect();
            if arm.is_empty() {
                continue;
            }
            // The further it turns down, the lower it is: halve what is left until it touches.
            let [mut up, mut down] = [80.0_f32, -80.0_f32];
            for _ in 0..12 {
                let middle = (up + down) / 2.0;
                let turn = Place::new(shoulder, shoulder, middle);
                if lowest(&mut arm.iter().map(|at| turn.apply(*at)[1])) > ground {
                    down = middle;
                } else {
                    up = middle;
                }
            }
            let degrees = up * late;
            let turn = Place::new(shoulder, shoulder, degrees);
            let arm = &mut pose.limbs[usize::from(side == Side::Far)];
            for place in &mut arm[..3] {
                *place = place.turned(&turn);
            }
            if let (Side::Near, Some(weapon)) = (side, &mut pose.weapon) {
                weapon.to = turn.apply(weapon.to);
            }
        }
    }

    /// How far the figure moves down in each frame, so that a foot is on the ground, or both leave it.
    fn lifts(&self, poses: &[Pose], leg: f32) -> Vec<f32> {
        let parts = &self.recipe.parts;
        // What can touch the ground: the soles, or all of a body that falls.
        let soles: Vec<(Side, Bone, Vec<Spot>)> = parts
            .iter()
            .filter(|part| {
                let body = part.cloth.is_none() && !part.behind && part.on != Bone::Weapon;
                // Arms come after it: `lay`.
                let arm = matches!(part.on, Bone::UpperArm | Bone::Forearm | Bone::Hand);
                part.on == Bone::Foot || (self.table.stays && !arm || self.table.rolls()) && body
            })
            .flat_map(|part| {
                let line: Vec<Spot> = part
                    .shapes
                    .iter()
                    .filter(|shape| !shape.patch && !shape.cut)
                    .flat_map(|shape| Outline::of(&shape.points).line)
                    .collect();
                [Side::Near, Side::Far]
                    .into_iter()
                    .filter(|side| part.is_on(*side))
                    .map(move |side| (side, part.on, line.clone()))
            })
            .collect();
        let lowest =
            |spots: &mut dyn Iterator<Item = Spot>| spots.map(|at| at[1]).fold(f32::MIN, f32::max);
        let ground = lowest(&mut soles.iter().flat_map(|(_, _, line)| line.iter().copied()));
        let raw: Vec<f32> = poses
            .iter()
            .enumerate()
            .map(|(n, pose)| {
                let low = lowest(&mut soles.iter().flat_map(|(side, bone, line)| {
                    let place = pose.bone(*bone, *side);
                    line.iter().map(move |at| place.apply(*at))
                }));
                // In the air the hip goes its way, and legs that are drawn up do not pull it down.
                let time = self.time(n);
                if self
                    .table
                    .air
                    .is_some_and(|[leaves, _, lands]| time >= leaves && time < lands)
                {
                    return 0.0;
                }
                let flight = self.table.at(&self.table.flight, time).max(0.0);
                ground - low - flight * leg * 0.1
            })
            .collect();
        // Softer, or the body jumps at the moment the feet change.
        let count = raw.len();
        (0..count)
            .map(|n| {
                let at = |k: isize| {
                    let place = n as isize + k;
                    raw[if self.table.looped {
                        place.rem_euclid(count as isize) as usize
                    } else {
                        place.clamp(0, count as isize - 1) as usize
                    }]
                };
                at(-1) * 0.25 + at(0) * 0.5 + at(1) * 0.25
            })
            .collect()
    }

    /// A plate on the hip is pushed by the leg it covers; other things are pulled by the air.
    fn hang(&self, part: &Part, from: Spot, bends: &[Bend], push: &[f32]) -> Vec<f32> {
        let table = self.table;
        let drag = -table.wind[0] / 110.0;
        let thighs = |time: f32| [0, 1].map(|side| table.at(&table.thigh[side], time));
        let hip = self.recipe.joints.hip[0];
        let wide = reach(&self.recipe.joints) * 0.06;
        let steps = bends.len();
        let shock = |time: f32| push[((time * steps as f32) as usize).min(steps - 1)] * 0.012;
        self.spring(3.2, 0.42, |time| {
            let [near, far] = thighs(time);
            let goal = if part.on != Bone::Pelvis {
                drag
            } else if part.above == Some(Bone::Thigh) {
                near * 0.6
            } else if from[0] > hip + wide {
                near.max(far) * 0.55 + 4.0
            } else if from[0] < hip - wide {
                near.min(far) * 0.45 - 6.0
            } else {
                near * 0.5
            };
            goal + shock(time).clamp(-8.0, 8.0)
        })
    }

    /// A chain of places, held at one end, in the wind of the move.
    fn cloth(&self, part: &Part, [from, to]: [Spot; 2], poses: &[Pose], leg: f32) -> Vec<Chain> {
        let link = distance(from, to) / (LINKS - 1) as f32;
        let held: Vec<Spot> = poses
            .iter()
            .map(|pose| pose.bone(part.on, Side::Near).apply(from))
            .collect();
        let count = held.len();
        let each = if self.recipe.pictures {
            // As many steps for few frames as for many, or hair swings differently in a sheet than in a game.
            let whole = self.table.moments() * 16;
            (whole as f32 / count as f32).round().max(1.0) as usize
        } else {
            16
        };
        let steps = count * each;
        let hold = |step: usize| {
            let (n, rest) = (step / each, step % each);
            let next = if self.table.looped {
                (n + 1) % count
            } else {
                (n + 1).min(count - 1)
            };
            mix(held[n], held[next], rest as f32 / each as f32)
        };
        let table = self.table;
        // The tables speak of a leg of 300.
        // In a move of half a second cloth has no time to fall: it is made heavier, or hair stands on end.
        let seconds = if self.rest.is_some() && !table.looped {
            table.seconds.max(0.85)
        } else {
            table.seconds
        };
        let size = leg / 300.0 * 9.0 * (seconds / RUN.seconds).powi(2);
        let start = hold(0);
        let blows = |table: &Table| table.wind[0].atan2(table.weight);
        // Drawn in a wind: that wind stays, and the move adds to it. Straight back is the most.
        let extra = self.rest.map_or(0.0, |_| {
            let drawn = (from[0] - to[0]).atan2(to[1] - from[1]);
            let goal = (drawn + (blows(table) - blows(&IDLE)) * 0.6).min(1.65);
            goal - blows(table)
        });
        // It begins and ends in the wind in which it stands.
        let calm = self.rest.map_or(0.0, |_| {
            let drawn = (from[0] - to[0]).atan2(to[1] - from[1]);
            drawn - blows(table) - extra
        });
        let turned = |time: f32| {
            let near = if table.looped {
                0.0
            } else if table.stays {
                1.0 - time * 5.0
            } else {
                (1.0 - time * 5.0).max(time * 5.0 - 4.0)
            };
            extra + calm * near.clamp(0.0, 1.0)
        };
        let lean = if self.rest.is_some() {
            (blows(table) + turned(0.0)).sin()
        } else {
            (table.wind[0] / (table.wind[0] + table.weight)).min(0.9)
        };
        // A wide cloth folds on itself when it bends as easily as a ribbon. A skirt and its lining, held at the same
        // place, are one cloth, or they part: the one in front decides.
        let same = |other: &&Part| other.on == part.on && other.cloth == part.cloth;
        let front = self.recipe.parts.iter().rfind(same).unwrap_or(part);
        let wide = front
            .shapes
            .iter()
            .flat_map(|shape| &shape.points)
            .map(|dot| {
                let by = [dot.at[0] - from[0], dot.at[1] - from[1]];
                let cross = by[0] * (to[1] - from[1]) - by[1] * (to[0] - from[0]);
                cross.abs() / distance(from, to).powi(2)
            })
            .fold(0.0, f32::max);
        let ribbon = match (self.recipe.pictures, self.rest) {
            (true, _) => 0.32,
            (false, Some(_)) => 0.16,
            (false, None) => 0.03,
        };
        // Long hair and a drawn skirt only float in a fall; a thin ribbon flies up.
        let lifted = if self.recipe.pictures { 1.35 } else { 3.4 };
        // Drawn cloth would show where it goes through the ground.
        let ground = if self.recipe.pictures {
            ground(self.recipe)
        } else {
            f32::MAX
        };
        let stiff = ribbon + 0.4 * (wide - 0.25).clamp(0.0, 1.0);
        let mut at: Chain = (0..LINKS)
            .map(|n| {
                let long = n as f32 * link;
                [
                    start[0] - long * lean,
                    start[1] + long * (1.0 - lean * lean).sqrt(),
                ]
            })
            .collect();
        let mut before = at.clone();
        let share = 1.0 / steps as f32;
        let mut seen = Vec::with_capacity(count);
        // A move that ends begins with cloth that has come to rest.
        let rounds = if table.looped { 9 } else { 4 };
        for step in 0..steps * rounds {
            let last = step >= steps * (rounds - 1);
            let moment = if table.looped || last {
                step % steps
            } else {
                0
            };
            if last && step % each == 0 {
                seen.push(at.clone());
            }
            let time = moment as f32 * share;
            let hand = hold(moment);
            for n in 1..LINKS {
                let down = n as f32 / LINKS as f32;
                let wave = 2.0 * TAU * time;
                let pull = [
                    -(table.wind[0] + table.wind[1] * (wave - down * 5.0).sin()),
                    table.weight
                        + table.wind[1] * down * 3.4 * (wave - down * 6.0).sin()
                        + table.wind[1] * 0.4 * (wave / 2.0 - down * 3.0).sin(),
                ];
                let (sin, cos) = turned(time).sin_cos();
                let mut pull = [pull[0] * cos - pull[1] * sin, pull[0] * sin + pull[1] * cos];
                pull[1] -= table.at(&table.falls, time) * table.weight * lifted;
                let now = at[n];
                at[n] = [0, 1].map(|k| {
                    now[k] + (now[k] - before[n][k]) * 0.98 + pull[k] * size * share * share
                });
                at[n][1] = at[n][1].min(ground + leg * above(table.air, time));
                before[n] = now;
            }
            at[0] = hand;
            before[0] = hand;
            stiffen(&mut at, stiff);
            for _ in 0..10 {
                for n in 1..LINKS {
                    let far = distance(at[n - 1], at[n]).max(1e-6);
                    let off = (1.0 - link / far) * 0.5;
                    let by = [0, 1].map(|k| (at[n][k] - at[n - 1][k]) * off);
                    at[n - 1] = [0, 1].map(|k| at[n - 1][k] + by[k]);
                    at[n] = [0, 1].map(|k| at[n][k] - by[k]);
                }
                at[0] = hand;
            }
            if self.recipe.pictures {
                unfold(&mut at, link);
            }
        }
        if self.rest.is_some() && !table.looped && !table.stays && self.is_joined() == [false; 2] {
            // It ends as it began, seen from where it is held.
            let first: Chain = seen[0].clone();
            for (n, chain) in seen.iter_mut().enumerate() {
                // Of a jump only when it stands again.
                let from = table.air.map_or(0.55, |[.., lands]| lands);
                let late = ((self.time(n) - from) / (1.0 - from)).clamp(0.0, 1.0);
                let late = late * late * (3.0 - 2.0 * late);
                let by = [0, 1].map(|k| chain[0][k] - first[0][k]);
                for (own, rest) in chain.iter_mut().zip(&first) {
                    *own = mix(*own, [rest[0] + by[0], rest[1] + by[1]], late);
                }
            }
        }
        seen
    }
}

/// Drawn hair and cloth break when they turn too sharply: no link turns further than this from the one before it.
fn unfold(at: &mut Chain, link: f32) {
    const MOST: f32 = 0.22;
    let way = |at: &Chain, n: usize| (at[n][1] - at[n - 1][1]).atan2(at[n][0] - at[n - 1][0]);
    let mut before = way(at, 1);
    for n in 2..LINKS {
        let turn = (way(at, n) - before + PI).rem_euclid(TAU) - PI;
        before += turn.clamp(-MOST, MOST);
        at[n] = [
            at[n - 1][0] + link * before.cos(),
            at[n - 1][1] + link * before.sin(),
        ];
    }
}

/// Cloth does not fold on itself: each place is drawn a little to the line of its neighbours.
fn stiffen(at: &mut Chain, stiff: f32) {
    let old = at.clone();
    for n in 1..LINKS - 1 {
        at[n] = mix(old[n], mix(old[n - 1], old[n + 1], 0.5), stiff);
    }
    let end = LINKS - 1;
    let ahead = mix(old[end - 2], old[end - 1], 2.0);
    at[end] = mix(old[end], ahead, stiff);
}
