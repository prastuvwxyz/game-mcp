//! How a figure stands in each frame: joints from tables of a move, loose things from springs, cloth from a chain.
//!
//! Angles of arms, legs and weapon are measured in the world: 0 hangs straight down, 90 points forward.

use std::f32::consts::TAU;

use clap::ValueEnum;
use serde::Serialize;

use super::{
    Spot,
    outline::{Outline, distance, mix},
    recipe::{Bone, Joints, Part, Recipe, Side, Stance, View},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Move {
    /// Stands and breathes, without an end.
    Idle,
    /// Two steps, without an end.
    Run,
    /// One blow from above with what is in the hand.
    Attack,
}

type Track = [f32; 8];
/// Near, far.
type Pair = [Track; 2];

struct Table {
    seconds: f32,
    frames: u32,
    looped: bool,
    /// The moment of each key, as a share of the move.
    times: Track,
    lands: Option<f32>,
    lean: Track,
    tip: Track,
    thigh: Pair,
    knee: Pair,
    foot: Pair,
    arm: Pair,
    elbow: Pair,
    weapon: Track,
    /// Both feet off the ground, 0 to 1.
    flight: Track,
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
    times: EVEN,
    lands: None,
    lean: [4.0, 4.8, 5.6, 5.8, 5.4, 4.6, 3.8, 3.6],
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
};

/// A heavy thing in the hand keeps the arm low.
const ARMED_ARM: Track = [-67.0, -62.0, -50.0, -38.0, -33.0, -38.0, -50.0, -62.0];
const ARMED_ELBOW: Track = [74.0, 76.0, 68.0, 60.0, 57.0, 60.0, 68.0, 74.0];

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
    flight: [0.0; 8],
    wind: [420.0, 260.0],
    weight: 1000.0,
};

/// What a figure that looks at us does while it waits: the wind comes from the left.
const FRONT: Table = Table {
    seconds: 3.0,
    frames: 24,
    wind: [-260.0, 230.0],
    weight: 900.0,
    ..IDLE
};

impl Move {
    fn table(self) -> &'static Table {
        match self {
            Self::Idle => &IDLE,
            Self::Run => &RUN,
            Self::Attack => &ATTACK,
        }
    }

    fn seen(self, view: View) -> &'static Table {
        match view {
            View::Side => self.table(),
            View::Front => &FRONT,
        }
    }

    pub fn seconds(self, view: View) -> f32 {
        self.seen(view).seconds
    }

    pub fn frames(self, view: View) -> u32 {
        self.seen(view).frames
    }

    pub fn looped(self) -> bool {
        self.table().looped
    }

    /// The share of the move that is over when the blow lands.
    pub fn lands(self) -> Option<f32> {
        self.table().lands
    }
}

impl Table {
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
}

impl Place {
    /// More degrees bring the lower end forward.
    fn new(from: Spot, to: Spot, degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Self { from, to, cos, sin }
    }

    pub fn apply(&self, at: Spot) -> Spot {
        let [x, y] = [at[0] - self.from[0], at[1] - self.from[1]];
        [
            self.to[0] + x * self.cos + y * self.sin,
            self.to[1] - x * self.sin + y * self.cos,
        ]
    }

    /// Where a place of the picture is in the drawing of the recipe.
    pub fn back(&self, at: Spot) -> Spot {
        let [x, y] = [at[0] - self.to[0], at[1] - self.to[1]];
        [
            self.from[0] + x * self.cos - y * self.sin,
            self.from[1] + x * self.sin + y * self.cos,
        ]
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
    fn bone(&self, bone: Bone, side: Side) -> Place {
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

    fn shift(&mut self, by: Spot) {
        for place in [&mut self.pelvis, &mut self.chest, &mut self.head]
            .into_iter()
            .chain(self.limbs.as_flattened_mut())
            .chain(self.weapon.as_mut())
        {
            *place = place.moved(by);
        }
    }
}

/// How far a line leans forward from hanging straight down, in degrees.
fn angle(from: Spot, to: Spot) -> f32 {
    (to[0] - from[0]).atan2(to[1] - from[1]).to_degrees()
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
}

/// All frames of a move, or the figure as it stands when there is none.
pub fn poses(recipe: &Recipe, action: Option<Move>, frames: u32) -> Vec<Pose> {
    if recipe.view == View::Front {
        return front(recipe, action, frames as usize);
    }
    let Some(action) = action else {
        let still = Bend {
            weapon: recipe.joints.weapon.map_or(0.0, |[a, b]| angle(a, b)),
            arm: [angle(recipe.joints.shoulder, recipe.joints.elbow); 2],
            thigh: [angle(recipe.joints.hip, recipe.joints.knee); 2],
            knee: [angle(recipe.joints.hip, recipe.joints.knee)
                - angle(recipe.joints.knee, recipe.joints.ankle); 2],
            elbow: [angle(recipe.joints.elbow, recipe.joints.wrist)
                - angle(recipe.joints.shoulder, recipe.joints.elbow); 2],
            ..Bend::default()
        };
        let mut pose = stand(&recipe.joints, &still, reach(&recipe.joints));
        pose.hangs = recipe.parts.iter().map(|_| None).collect();
        pose.cloths = recipe
            .parts
            .iter()
            .map(|part| part.cloth.map(|[from, to]| straight(from, to)))
            .collect();
        return vec![pose];
    };
    Dance {
        recipe,
        table: action.table(),
        frames: frames as usize,
    }
    .poses()
}

/// A figure that looks at us: the feet stay, and so does the hand on a weapon; the body moves over them.
fn front(recipe: &Recipe, action: Option<Move>, frames: usize) -> Vec<Pose> {
    let size = reach(&recipe.joints) / 400.0;
    let mut poses: Vec<Pose> = (0..frames)
        .map(|n| {
            let turn = TAU * n as f32 / frames as f32;
            let wave = |late: f32| {
                if action.is_some() {
                    (turn - late).sin()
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
        })
        .collect();
    let rest = |part: &Part| part.cloth.map(|[from, to]| straight(from, to));
    let dance = Dance {
        recipe,
        table: &FRONT,
        frames,
    };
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
    let far = distance(start, end).clamp((upper - lower).abs() + 1e-3, (upper + lower) * 0.9999);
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
fn reach(joints: &Joints) -> f32 {
    distance(joints.hip, joints.knee) + distance(joints.knee, joints.ankle)
}

fn stand(joints: &Joints, bend: &Bend, leg: f32) -> Pose {
    let pelvis = Place::new(joints.hip, joints.hip, -bend.tip);
    let chest = Place::new(joints.waist, pelvis.apply(joints.waist), -bend.lean);
    let head = Place::new(joints.neck, chest.apply(joints.neck), -bend.nod);
    let forearm_rest = angle(joints.elbow, joints.wrist);
    let limbs = [0, 1].map(|side| {
        // The far side is a little further on, and both turn with the step.
        let far = side as f32;
        let sign = 1.0 - 2.0 * far;
        let step = bend.twist * sign;
        let shoulder = chest.apply(joints.shoulder);
        let shoulder = [
            shoulder[0] + leg * (0.10 * far - 0.035 * step),
            shoulder[1] - leg * 0.01 * far,
        ];
        let hip = [
            joints.hip[0] + leg * (0.04 * far + 0.025 * step),
            joints.hip[1] - leg * 0.012 * far,
        ];
        let arm = Place::new(
            joints.shoulder,
            shoulder,
            bend.arm[side] - angle(joints.shoulder, joints.elbow),
        );
        let turn = bend.arm[side] + bend.elbow[side] - forearm_rest;
        let forearm = Place::new(joints.elbow, arm.apply(joints.elbow), turn);
        let hand = Place::new(joints.wrist, forearm.apply(joints.wrist), turn);
        let thigh = Place::new(
            joints.hip,
            hip,
            bend.thigh[side] - angle(joints.hip, joints.knee),
        );
        let shin = Place::new(
            joints.knee,
            thigh.apply(joints.knee),
            bend.thigh[side] - bend.knee[side] - angle(joints.knee, joints.ankle),
        );
        let foot = Place::new(joints.ankle, shin.apply(joints.ankle), bend.foot[side]);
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
        seen
    }

    fn bends(&self) -> Vec<Bend> {
        let table = self.table;
        let armed = self.recipe.joints.weapon.is_some() && std::ptr::eq(table, &RUN);
        let [arm, elbow] = if armed {
            [&ARMED_ARM, &ARMED_ELBOW]
        } else {
            [&table.arm[0], &table.elbow[0]]
        };
        let soft = |track: &Track, own: f32, calm: f32| {
            self.spring(own, calm, |time| table.at(track, time))
        };
        let lean = soft(&table.lean, 5.0, 0.7);
        let nod = self.spring(3.5, 0.5, |time| table.at(&table.lean, time) * 0.35);
        let tip = soft(&table.tip, 5.0, 0.7);
        let arms = [soft(arm, 5.0, 0.7), soft(&table.arm[1], 5.0, 0.7)];
        let elbows = [soft(elbow, 4.0, 0.6), soft(&table.elbow[1], 4.0, 0.6)];
        // A blow must land when it says so.
        let weapon = if table.lands.is_some() {
            soft(&table.weapon, 7.0, 0.8)
        } else {
            soft(&table.weapon, 2.0, 0.4)
        };
        (0..self.frames)
            .map(|n| {
                let time = self.time(n);
                let pair = |pair: &Pair| [0, 1].map(|side| table.at(&pair[side], time));
                Bend {
                    lean: lean[n],
                    nod: nod[n],
                    tip: tip[n],
                    thigh: pair(&table.thigh),
                    knee: pair(&table.knee),
                    foot: pair(&table.foot),
                    arm: [arms[0][n], arms[1][n]],
                    elbow: [elbows[0][n], elbows[1][n]],
                    weapon: weapon[n],
                    twist: if std::ptr::eq(table, &RUN) {
                        (TAU * time).cos()
                    } else {
                        0.0
                    },
                }
            })
            .collect()
    }

    fn poses(&self) -> Vec<Pose> {
        let joints = &self.recipe.joints;
        let leg = reach(joints);
        let bends = self.bends();
        let mut poses: Vec<_> = bends.iter().map(|bend| stand(joints, bend, leg)).collect();
        let lifts = self.lifts(&poses, leg);
        for (pose, lift) in poses.iter_mut().zip(&lifts) {
            pose.shift([0.0, *lift]);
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

    /// How far the figure moves down in each frame, so that a foot is on the ground, or both leave it.
    fn lifts(&self, poses: &[Pose], leg: f32) -> Vec<f32> {
        let parts = &self.recipe.parts;
        let soles: Vec<(Side, Vec<Spot>)> = [Side::Near, Side::Far]
            .into_iter()
            .map(|side| {
                let line = parts
                    .iter()
                    .filter(|part| part.on == Bone::Foot && part.is_on(side))
                    .flat_map(|part| &part.shapes)
                    .flat_map(|shape| Outline::of(&shape.points).line)
                    .collect();
                (side, line)
            })
            .collect();
        let lowest =
            |spots: &mut dyn Iterator<Item = Spot>| spots.map(|at| at[1]).fold(f32::MIN, f32::max);
        let ground = lowest(&mut soles.iter().flat_map(|(_, line)| line.iter().copied()));
        let raw: Vec<f32> = poses
            .iter()
            .enumerate()
            .map(|(n, pose)| {
                let low = lowest(&mut soles.iter().flat_map(|(side, line)| {
                    let foot = pose.bone(Bone::Foot, *side);
                    line.iter().map(move |at| foot.apply(*at))
                }));
                let flight = self.table.at(&self.table.flight, self.time(n)).max(0.0);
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
        const EACH: usize = 16;
        let link = distance(from, to) / (LINKS - 1) as f32;
        let held: Vec<Spot> = poses
            .iter()
            .map(|pose| pose.bone(part.on, Side::Near).apply(from))
            .collect();
        let count = held.len();
        let steps = count * EACH;
        let hold = |step: usize| {
            let (n, rest) = (step / EACH, step % EACH);
            let next = if self.table.looped {
                (n + 1) % count
            } else {
                (n + 1).min(count - 1)
            };
            mix(held[n], held[next], rest as f32 / EACH as f32)
        };
        let table = self.table;
        // The tables speak of a leg of 300.
        let size = leg / 300.0 * 9.0 * (table.seconds / RUN.seconds).powi(2);
        let start = hold(0);
        let lean = (table.wind[0] / (table.wind[0] + table.weight)).min(0.9);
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
            if last && step % EACH == 0 {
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
                let now = at[n];
                at[n] = [0, 1].map(|k| {
                    now[k] + (now[k] - before[n][k]) * 0.98 + pull[k] * size * share * share
                });
                before[n] = now;
            }
            at[0] = hand;
            before[0] = hand;
            stiffen(&mut at);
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
        }
        seen
    }
}

/// Cloth does not fold on itself: each place is drawn a little to the line of its neighbours.
fn stiffen(at: &mut Chain) {
    const STIFF: f32 = 0.03;
    let old = at.clone();
    for n in 1..LINKS - 1 {
        at[n] = mix(old[n], mix(old[n - 1], old[n + 1], 0.5), STIFF);
    }
    let end = LINKS - 1;
    let ahead = mix(old[end - 2], old[end - 1], 2.0);
    at[end] = mix(old[end], ahead, STIFF);
}
