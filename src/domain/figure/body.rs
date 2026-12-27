//! A body that is there already: who writes the recipe chooses one, and draws only what makes the figure its own.
//!
//! All is drawn on a dummy that stands straight, everything around one line in the middle. Here it is put into a
//! standing pose, half turned, and as wide as the body it is worn on.

use anyhow::{Result, ensure};
use serde::Deserialize;

use super::{
    Spot,
    outline::distance,
    recipe::{Bone, Dot, Hold, Joints, Limbs, Manner, Part, Shape, Side},
};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    #[serde(default)]
    pub build: Build,
    #[serde(default)]
    pub sex: Sex,
    /// The name of a material: what the body wears closest to the skin.
    pub of: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Build {
    Slim,
    #[default]
    Athletic,
    Heavy,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    #[default]
    Man,
    Woman,
}

/// The line in the middle of the dummy.
pub const MIDDLE: f32 = 400.0;
const NECK: Spot = [MIDDLE, 165.0];
const WAIST: Spot = [MIDDLE, 400.0];
/// Where the hand holds a weapon.
pub const GRIP: Spot = [MIDDLE, 560.0];
const DUMMY: Limbs = Limbs {
    shoulder: [MIDDLE, 222.0],
    elbow: [MIDDLE, 380.0],
    wrist: [MIDDLE, 524.0],
    hip: [MIDDLE, 520.0],
    knee: [MIDDLE, 765.0],
    ankle: [MIDDLE, 953.0],
};
/// How it stands: the weight on the far leg, the near one behind it, the weapon low in front.
const NEAR: Limbs = Limbs {
    shoulder: [466.0, 222.0],
    elbow: [496.0, 378.0],
    wrist: [550.0, 512.0],
    hip: [366.0, 520.0],
    knee: [298.0, 758.0],
    ankle: [248.0, 942.0],
};
const FAR: Limbs = Limbs {
    shoulder: [296.0, 214.0],
    elbow: [262.0, 372.0],
    wrist: [244.0, 508.0],
    hip: [460.0, 520.0],
    knee: [466.0, 756.0],
    ankle: [465.0, 942.0],
};
/// The arms when both hands hold a long shaft in front of the body.
const NEAR_SPEAR: Limbs = Limbs {
    elbow: [482.0, 380.0],
    wrist: [588.0, 476.0],
    ..NEAR
};
const FAR_SPEAR: Limbs = Limbs {
    elbow: [331.0, 368.0],
    wrist: [442.0, 452.0],
    ..FAR
};
/// The hand beside the chest, around a staff that stands on the ground.
const NEAR_STAFF: Limbs = Limbs {
    elbow: [515.0, 372.0],
    wrist: [642.0, 438.0],
    ..NEAR
};

type Line = [(f32, f32, bool)];

// From the middle: x to the front, y as on the dummy, and whether it is a corner.
#[rustfmt::skip]
const THIGH: &Line = &[(58.0, 478.0, false), (61.0, 540.0, false), (54.0, 620.0, false), (41.0, 700.0, false), (39.0, 748.0, false), (34.0, 788.0, false), (-28.0, 796.0, false), (-35.0, 762.0, false), (-33.0, 705.0, false), (-45.0, 625.0, false), (-59.0, 545.0, false), (-54.0, 478.0, false)];
#[rustfmt::skip]
const SHIN: &Line = &[(34.0, 742.0, false), (36.0, 775.0, true), (30.0, 800.0, false), (28.0, 850.0, false), (20.0, 905.0, false), (17.0, 945.0, false), (20.0, 964.0, false), (-20.0, 964.0, false), (-18.0, 930.0, false), (-23.0, 895.0, false), (-39.0, 848.0, false), (-43.0, 808.0, false), (-33.0, 768.0, false), (-28.0, 744.0, false)];
#[rustfmt::skip]
const FOOT: &Line = &[(-21.0, 932.0, true), (20.0, 932.0, true), (28.0, 964.0, false), (58.0, 984.0, false), (88.0, 996.0, false), (100.0, 1012.0, true), (-34.0, 1012.0, true), (-33.0, 982.0, false)];
#[rustfmt::skip]
const UPPER_ARM: &Line = &[(0.0, 186.0, false), (25.0, 197.0, false), (34.0, 225.0, false), (31.0, 264.0, false), (25.0, 310.0, false), (24.0, 350.0, false), (20.0, 392.0, false), (-18.0, 394.0, false), (-19.0, 350.0, false), (-26.0, 300.0, false), (-31.0, 252.0, false), (-30.0, 214.0, false), (-18.0, 193.0, false)];
#[rustfmt::skip]
const FOREARM: &Line = &[(19.0, 362.0, false), (25.0, 405.0, false), (21.0, 452.0, false), (15.0, 500.0, false), (14.0, 536.0, false), (-13.0, 536.0, false), (-14.0, 500.0, false), (-20.0, 452.0, false), (-24.0, 410.0, false), (-19.0, 364.0, false)];
#[rustfmt::skip]
const FIST: &Line = &[(-14.0, 512.0, true), (15.0, 512.0, true), (25.0, 535.0, false), (28.0, 558.0, false), (21.0, 582.0, true), (-6.0, 586.0, true), (-21.0, 572.0, false), (-20.0, 540.0, false)];
#[rustfmt::skip]
const OPEN_HAND: &Line = &[(-13.0, 512.0, true), (14.0, 512.0, true), (24.0, 540.0, false), (22.0, 566.0, false), (14.0, 574.0, true), (11.0, 554.0, true), (6.0, 575.0, false), (9.0, 602.0, false), (2.0, 611.0, true), (-10.0, 590.0, false), (-17.0, 552.0, false)];
#[rustfmt::skip]
const CHEST_MAN: &Line = &[(-32.0, 145.0, true), (40.0, 145.0, true), (46.0, 176.0, false), (84.0, 192.0, false), (104.0, 224.0, false), (107.0, 272.0, false), (97.0, 318.0, false), (87.0, 365.0, false), (84.0, 415.0, false), (86.0, 460.0, false), (62.0, 474.0, false), (-60.0, 474.0, false), (-74.0, 432.0, false), (-72.0, 385.0, false), (-84.0, 332.0, false), (-108.0, 284.0, false), (-130.0, 238.0, false), (-132.0, 206.0, false), (-108.0, 188.0, false), (-48.0, 174.0, false)];
#[rustfmt::skip]
const CHEST_WOMAN: &Line = &[(-22.0, 145.0, true), (30.0, 145.0, true), (34.0, 178.0, false), (76.0, 196.0, false), (89.0, 226.0, false), (95.0, 268.0, false), (81.0, 306.0, false), (72.0, 350.0, false), (77.0, 400.0, false), (88.0, 455.0, false), (60.0, 472.0, false), (-66.0, 472.0, false), (-72.0, 430.0, false), (-57.0, 385.0, false), (-52.0, 345.0, false), (-68.0, 300.0, false), (-96.0, 255.0, false), (-114.0, 214.0, false), (-94.0, 194.0, false), (-36.0, 178.0, false)];
#[rustfmt::skip]
const PELVIS_MAN: &Line = &[(-70.0, 385.0, true), (83.0, 385.0, true), (89.0, 455.0, false), (100.0, 505.0, false), (103.0, 548.0, false), (93.0, 576.0, false), (52.0, 584.0, false), (6.0, 556.0, false), (-44.0, 584.0, false), (-97.0, 568.0, false), (-104.0, 512.0, false), (-90.0, 455.0, false)];
#[rustfmt::skip]
const PELVIS_WOMAN: &Line = &[(-56.0, 385.0, true), (76.0, 385.0, true), (94.0, 450.0, false), (108.0, 500.0, false), (111.0, 545.0, false), (106.0, 574.0, false), (56.0, 584.0, false), (8.0, 552.0, false), (-44.0, 584.0, false), (-101.0, 568.0, false), (-109.0, 512.0, false), (-91.0, 455.0, false)];
#[rustfmt::skip]
const HEAD_MAN: &Line = &[(-58.0, 78.0, false), (-50.0, 42.0, false), (-26.0, 17.0, false), (8.0, 8.0, false), (42.0, 15.0, false), (64.0, 34.0, false), (73.0, 56.0, false), (74.0, 74.0, true), (72.0, 84.0, false), (85.0, 105.0, true), (74.0, 111.0, false), (74.0, 124.0, false), (72.0, 134.0, false), (66.0, 149.0, true), (50.0, 156.0, false), (31.0, 152.0, true), (34.0, 205.0, true), (-28.0, 205.0, true), (-44.0, 158.0, false), (-57.0, 118.0, false)];
#[rustfmt::skip]
const HEAD_WOMAN: &Line = &[(-55.0, 80.0, false), (-46.0, 44.0, false), (-22.0, 20.0, false), (10.0, 11.0, false), (42.0, 18.0, false), (62.0, 38.0, false), (69.0, 62.0, false), (68.0, 82.0, false), (78.0, 105.0, true), (68.0, 111.0, true), (71.0, 118.0, false), (66.0, 126.0, true), (68.0, 132.0, false), (62.0, 139.0, true), (57.0, 149.0, false), (44.0, 151.0, false), (25.0, 145.0, true), (26.0, 205.0, true), (-20.0, 205.0, true), (-36.0, 156.0, false), (-53.0, 118.0, false)];

/// How much wider than drawn.
#[derive(Clone, Copy)]
struct Wide {
    shoulders: f32,
    hips: f32,
    limb: f32,
    head: f32,
}

impl Wide {
    /// Strong shoulders do not make a wide belly.
    fn trunk(&self, [x, y]: Spot) -> Spot {
        let share = ((y - 240.0) / (WAIST[1] - 240.0)).clamp(0.0, 1.0);
        let by = self.shoulders + (self.hips - self.shoulders) * share;
        [MIDDLE + (x - MIDDLE) * by, y]
    }
}

impl Body {
    fn wide(&self) -> Wide {
        let [shoulders, hips, limb, head] = match self.build {
            Build::Slim => [0.95, 0.92, 0.84, 0.90],
            Build::Athletic => [1.07, 0.97, 1.0, 0.89],
            Build::Heavy => [1.36, 1.14, 1.34, 0.86],
        };
        let own = if self.sex == Sex::Man { 1.08 } else { 0.96 };
        Wide {
            shoulders,
            hips,
            limb: limb * own,
            head,
        }
    }

    pub fn manner(&self) -> Manner {
        match self.build {
            Build::Heavy => Manner::Heavy,
            Build::Slim | Build::Athletic => Manner::Light,
        }
    }

    /// The limbs as it stands: wide shoulders carry the arms further out.
    fn limbs(&self, own: Limbs) -> Limbs {
        let wide = self.wide();
        let far = |at: Spot| wide.trunk(at)[0] - at[0];
        let by = |at: Spot, far: f32| [at[0] + far, at[1]];
        let (arm, leg) = (far(own.shoulder), far(own.hip));
        Limbs {
            shoulder: by(own.shoulder, arm),
            elbow: by(own.elbow, arm),
            wrist: by(own.wrist, arm),
            hip: by(own.hip, leg),
            knee: by(own.knee, leg),
            ankle: by(own.ankle, leg),
        }
    }

    /// The whole figure: the body, and over it what was drawn on the dummy.
    pub fn dress(&self, worn: Vec<Part>, hold: Hold) -> Result<(Joints, Limbs, Vec<Part>)> {
        let wide = self.wide();
        // Degrees the weapon points down.
        let (near, far, lowered) = match hold {
            Hold::Blade => (NEAR, FAR, 36.0_f32),
            Hold::Spear => (NEAR_SPEAR, FAR_SPEAR, 14.0),
            Hold::Heavy => (NEAR, FAR, 44.0),
            Hold::Staff => (NEAR_STAFF, FAR, -86.0),
        };
        let [near, far] = [near, far].map(|own| self.limbs(own));
        let grip = limb(&DUMMY, &near, wide.limb, Bone::Hand, GRIP);
        let lowered = lowered.to_radians().sin_cos();
        let lower = |at: Spot| {
            let [x, y] = [at[0] - GRIP[0], at[1] - GRIP[1]];
            let (sin, cos) = lowered;
            [grip[0] + x * cos - y * sin, grip[1] + x * sin + y * cos]
        };
        // The tip is what reaches furthest to the right.
        let tip = worn
            .iter()
            .filter(|part| part.on == Bone::Weapon)
            .flat_map(|part| &part.shapes)
            .flat_map(|shape| shape.points.iter().map(|dot| dot.at))
            .max_by(|a, b| a[0].total_cmp(&b[0]));
        ensure!(
            tip.is_none_or(|tip| tip[0] > GRIP[0] + 1.0),
            "the weapon is held at [400, 560] and points to the right"
        );
        let mut parts = self.parts();
        parts.extend(worn);
        let mut all = Vec::new();
        for part in parts {
            if part.on.is_limb() {
                all.extend(sides(part, &DUMMY, [&near, &far], wide.limb));
                continue;
            }
            let bone = part.on;
            all.push(part.moved(|at| match bone {
                Bone::Head => [0, 1].map(|n| NECK[n] + (at[n] - NECK[n]) * wide.head),
                Bone::Weapon => lower(at),
                _ => wide.trunk(at),
            }));
        }
        let joints = Joints {
            neck: NECK,
            shoulder: near.shoulder,
            elbow: near.elbow,
            wrist: near.wrist,
            waist: WAIST,
            hip: near.hip,
            knee: near.knee,
            ankle: near.ankle,
            weapon: tip.map(|tip| [grip, lower(tip)]),
        };
        Ok((joints, far, all))
    }

    fn parts(&self) -> Vec<Part> {
        let (chest, pelvis, head) = match self.sex {
            Sex::Man => (CHEST_MAN, PELVIS_MAN, HEAD_MAN),
            Sex::Woman => (CHEST_WOMAN, PELVIS_WOMAN, HEAD_WOMAN),
        };
        let all = [
            (Bone::Thigh, Side::Both, THIGH),
            (Bone::Shin, Side::Both, SHIN),
            (Bone::Foot, Side::Both, FOOT),
            (Bone::Pelvis, Side::Both, pelvis),
            (Bone::Chest, Side::Both, chest),
            (Bone::Head, Side::Both, head),
            (Bone::UpperArm, Side::Both, UPPER_ARM),
            (Bone::Forearm, Side::Both, FOREARM),
            (Bone::Hand, Side::Near, FIST),
            (Bone::Hand, Side::Far, OPEN_HAND),
        ];
        all.map(|(on, side, line)| Part {
            name: format!("body {}", on.name()),
            on,
            side,
            shapes: vec![Shape::plain(
                line.iter()
                    .map(|(x, y, sharp)| Dot {
                        at: [MIDDLE + x, *y],
                        sharp: *sharp,
                    })
                    .collect(),
                self.of.clone(),
            )],
            hang: None,
            cloth: None,
            above: None,
            behind: false,
            ready: true,
        })
        .into()
    }
}

/// A part for both sides becomes two, each on the limb it is worn on: they do not lie in the same direction.
pub fn sides(part: Part, from: &Limbs, to: [&Limbs; 2], wide: f32) -> Vec<Part> {
    let bone = part.on;
    [Side::Near, Side::Far]
        .into_iter()
        .zip(to)
        .filter(|(side, _)| part.is_on(*side))
        .map(|(side, to)| Part {
            side,
            ..part.clone().moved(|at| limb(from, to, wide, bone, at))
        })
        .collect()
}

/// Where a place on a limb is, when the limb lies another way. Along the bone it stretches, across it is `wide`.
fn limb(from: &Limbs, to: &Limbs, wide: f32, bone: Bone, at: Spot) -> Spot {
    let ends = |all: &Limbs| match bone {
        Bone::UpperArm => [all.shoulder, all.elbow],
        Bone::Forearm | Bone::Hand => [all.elbow, all.wrist],
        Bone::Thigh => [all.hip, all.knee],
        _ => [all.knee, all.ankle],
    };
    let ([a, b], [c, d]) = (ends(from), ends(to));
    let around = |from: Spot, to: Spot| [0, 1].map(|n| to[n] + (at[n] - from[n]) * wide);
    if bone == Bone::Foot {
        // Soles stay flat on the ground, however wide.
        return [around(b, d)[0], d[1] + at[1] - b[1]];
    }
    let (old, new) = (distance(a, b), distance(c, d));
    let [u, v] = [[b, a, [old; 2]], [d, c, [new; 2]]]
        .map(|[end, start, long]| [0, 1].map(|n| (end[n] - start[n]) / long[n]));
    let by = [at[0] - b[0], at[1] - b[1]];
    // A hand keeps its length; it ends nowhere.
    let long = if bone == Bone::Hand { 1.0 } else { new / old };
    let along = (by[0] * u[0] + by[1] * u[1]) * long;
    let across = (by[0] * u[1] - by[1] * u[0]) * wide;
    [
        d[0] + v[0] * along + v[1] * across,
        d[1] + v[1] * along - v[0] * across,
    ]
}

/// Without a body: what is worn on both sides was drawn on the near one.
pub fn both(parts: Vec<Part>, near: &Limbs, far: &Limbs) -> Vec<Part> {
    parts
        .into_iter()
        .flat_map(|part| {
            if part.on.is_limb() && part.side == Side::Both {
                sides(part, near, [near, far], 1.0)
            } else {
                vec![part]
            }
        })
        .collect()
}
