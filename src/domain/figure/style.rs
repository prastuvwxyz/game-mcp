//! The looks a figure can be drawn in. One recipe fits all: a style changes the build of the body, the line, the
//! light, the surface, and what happens to the finished picture.

use clap::ValueEnum;
use serde::Serialize;

use super::{
    Spot,
    outline::distance,
    recipe::{Bone, Joints, Limbs, Part, Recipe, Side, View},
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Style {
    /// Smooth light, no line, every scratch.
    Realistic,
    /// Painted light with a line around it.
    #[default]
    SemiRealistic,
    /// Large shoulders and hands, clean broad planes.
    Stylized,
    /// A huge head on a short body.
    Chibi,
    /// Thin line, two hard tones, one clean shine.
    Anime,
    /// Black shadows, hatching, a line that swells.
    Comic,
    /// Round shapes, thick even line, one tone.
    Cartoon,
    /// Strokes of a brush, no line.
    Painted,
    /// Very large pixels, very few colours.
    #[value(name = "8-bit")]
    #[serde(rename = "8-bit")]
    EightBit,
    /// Pixels with clean steps of colour.
    #[value(name = "16-bit")]
    #[serde(rename = "16-bit")]
    SixteenBit,
    /// Fine pixels, many colours, and light.
    Pixel,
    /// Black and white only.
    #[value(name = "1-bit")]
    #[serde(rename = "1-bit")]
    OneBit,
    /// Plain areas of colour.
    Flat,
    /// Facets.
    LowPoly,
    /// Soft lumps with finger marks.
    Clay,
    /// Cut sheets, each with its shadow.
    Paper,
    /// Brush lines and washes on white.
    Ink,
    /// Black, with a thin edge of light.
    Silhouette,
}

/// Sizes against the recipe: width, length.
#[derive(Clone, Copy)]
struct Build {
    head: f32,
    torso: Spot,
    arm: Spot,
    leg: Spot,
    weapon: f32,
}

const AS_DRAWN: Build = Build {
    head: 1.0,
    torso: [1.0; 2],
    arm: [1.0; 2],
    leg: [1.0; 2],
    weapon: 1.0,
};
const HEAVY: Build = Build {
    head: 0.90,
    torso: [1.32, 1.02],
    arm: [1.42, 1.06],
    leg: [1.16, 0.90],
    weapon: 1.14,
};
const SHORT: Build = Build {
    head: 1.9,
    torso: [1.05, 0.74],
    arm: [1.15, 0.72],
    leg: [1.15, 0.56],
    weapon: 0.80,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Corners {
    AsDrawn,
    Round,
    Sharp,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    /// The deepest shadow of the thing itself.
    Own,
    Black,
    White,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Colours {
    Own,
    /// Black, a middle that becomes dots, white.
    BlackWhite,
    /// Grey washes on white; only cloth and fire keep a colour.
    Wash,
    Black,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Texture {
    None,
    Hatch,
    Facets,
    Clay,
    Paper,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Finish {
    None,
    /// How many pixels high the figure is, how many tones a material has, and whether tones mix as dots.
    Pixels {
        tall: u32,
        tones: usize,
        dots: f32,
    },
    BlackWhite {
        tall: u32,
    },
    Brush {
        strokes: bool,
    },
}

#[derive(Clone, Copy)]
pub struct Look {
    build: Build,
    corners: Corners,
    /// Against the line of the recipe.
    pub line: f32,
    /// The line inside the figure, against the one around it.
    pub inner: f32,
    /// How much the line swells and thins, 0 to 1.
    pub swell: f32,
    pub ink: Ink,
    pub colours: Colours,
    /// The tone of the darkest place, then where the next ones begin. Tones are 0 (deepest) to 4.
    pub first: usize,
    pub steps: &'static [(f32, usize)],
    /// Drawn by hand: every plate one tone, one clean shadow along its edge, folds and trims that end in a point.
    pub cel: bool,
    /// 0: hard steps, 1: a smooth change.
    pub even: f32,
    /// Added to the light everywhere.
    pub light: f32,
    /// Wear, scratches, weave.
    pub detail: f32,
    /// Light on the edges of plates.
    pub plates: f32,
    /// A line cut along the border of a plate.
    pub engraved: f32,
    pub shine: f32,
    /// Shadow of one part on the next.
    pub shadow: f32,
    pub glow: f32,
    pub saturation: f32,
    pub texture: Texture,
    pub finish: Finish,
}

const ALL_TONES: &[(f32, usize)] = &[(-0.50, 1), (-0.10, 2), (0.36, 3), (0.78, 4)];

const BASE: Look = Look {
    build: AS_DRAWN,
    corners: Corners::AsDrawn,
    line: 1.0,
    inner: 0.55,
    swell: 0.0,
    ink: Ink::Own,
    colours: Colours::Own,
    first: 0,
    steps: ALL_TONES,
    cel: false,
    even: 0.5,
    light: 0.0,
    detail: 1.0,
    plates: 1.0,
    engraved: 0.4,
    shine: 1.0,
    shadow: 1.0,
    glow: 1.0,
    saturation: 1.0,
    texture: Texture::None,
    finish: Finish::None,
};

impl Style {
    pub fn look(self) -> Look {
        match self {
            Self::SemiRealistic => BASE,
            Self::Realistic => Look {
                line: 0.0,
                even: 1.0,
                detail: 1.0,
                shadow: 1.25,
                shine: 1.1,
                saturation: 0.88,
                ..BASE
            },
            Self::Stylized => Look {
                build: HEAVY,
                line: 0.7,
                even: 0.75,
                light: 0.10,
                detail: 0.35,
                plates: 1.25,
                saturation: 1.2,
                ..BASE
            },
            Self::Chibi => Look {
                build: Build {
                    head: 2.35,
                    torso: [1.0, 0.66],
                    arm: [1.05, 0.62],
                    leg: [1.1, 0.46],
                    weapon: 0.72,
                },
                line: 0.5,
                even: 0.95,
                light: 0.08,
                detail: 0.2,
                plates: 0.8,
                shine: 1.3,
                saturation: 1.15,
                ..BASE
            },
            Self::Anime => Look {
                build: Build {
                    head: 0.92,
                    leg: [0.96, 1.08],
                    ..AS_DRAWN
                },
                line: 0.8,
                inner: 0.62,
                first: 1,
                steps: &[(0.0, 2), (0.66, 3)],
                even: 0.0,
                detail: 0.0,
                plates: 0.45,
                shine: 0.5,
                shadow: 0.7,
                engraved: 0.0,
                cel: true,
                glow: 0.55,
                ..BASE
            },
            Self::Comic => Look {
                line: 1.7,
                inner: 0.75,
                swell: 0.75,
                ink: Ink::Black,
                steps: &[(0.02, 2), (0.74, 4)],
                even: 0.0,
                detail: 0.25,
                plates: 0.35,
                shine: 0.3,
                shadow: 1.2,
                texture: Texture::Hatch,
                engraved: 0.0,
                cel: true,
                ..BASE
            },
            Self::Cartoon => Look {
                build: Build {
                    head: 1.75,
                    torso: [1.12, 0.86],
                    arm: [0.86, 0.86],
                    leg: [0.80, 0.62],
                    weapon: 0.9,
                },
                corners: Corners::Round,
                line: 2.0,
                inner: 0.8,
                ink: Ink::Black,
                first: 1,
                steps: &[(-0.28, 2)],
                even: 0.0,
                detail: 0.0,
                plates: 0.0,
                shine: 0.9,
                shadow: 0.0,
                glow: 0.3,
                saturation: 1.15,
                engraved: 0.0,
                cel: true,
                ..BASE
            },
            Self::Painted => Look {
                line: 0.0,
                even: 0.7,
                detail: 1.3,
                shadow: 1.2,
                saturation: 1.1,
                finish: Finish::Brush { strokes: true },
                ..BASE
            },
            Self::EightBit => Look {
                build: SHORT,
                line: 0.0,
                even: 0.0,
                light: 0.0,
                detail: 0.0,
                plates: 0.0,
                shine: 0.3,
                saturation: 1.25,
                finish: Finish::Pixels {
                    tall: 48,
                    tones: 2,
                    dots: 0.0,
                },
                first: 1,
                steps: &[(0.12, 3)],
                shadow: 0.0,
                engraved: 0.0,
                ..BASE
            },
            Self::SixteenBit => Look {
                line: 0.0,
                even: 0.3,
                light: 0.08,
                detail: 0.15,
                plates: 0.8,
                saturation: 1.15,
                finish: Finish::Pixels {
                    tall: 110,
                    tones: 4,
                    dots: 0.0,
                },
                engraved: 0.0,
                ..BASE
            },
            Self::Pixel => Look {
                line: 0.0,
                detail: 0.5,
                glow: 1.7,
                saturation: 1.15,
                finish: Finish::Pixels {
                    tall: 160,
                    tones: 5,
                    dots: 0.5,
                },
                ..BASE
            },
            Self::OneBit => Look {
                line: 1.25,
                inner: 1.0,
                ink: Ink::White,
                colours: Colours::BlackWhite,
                even: 0.0,
                detail: 0.0,
                plates: 0.0,
                shine: 0.0,
                shadow: 0.0,
                glow: 0.0,
                finish: Finish::BlackWhite { tall: 150 },
                engraved: 0.0,
                ..BASE
            },
            Self::Flat => Look {
                line: 0.0,
                first: 1,
                steps: &[(0.10, 2)],
                even: 0.0,
                detail: 0.0,
                plates: 0.0,
                shine: 0.0,
                shadow: 0.3,
                glow: 0.0,
                saturation: 1.35,
                engraved: 0.0,
                cel: true,
                ..BASE
            },
            Self::LowPoly => Look {
                build: HEAVY,
                corners: Corners::Sharp,
                line: 0.0,
                even: 1.0,
                detail: 0.0,
                plates: 0.0,
                shine: 0.0,
                shadow: 0.8,
                glow: 0.5,
                texture: Texture::Facets,
                engraved: 0.0,
                ..BASE
            },
            Self::Clay => Look {
                build: Build {
                    head: 1.18,
                    torso: [1.16, 0.94],
                    arm: [1.22, 0.96],
                    leg: [1.18, 0.82],
                    weapon: 0.95,
                },
                corners: Corners::Round,
                line: 0.0,
                even: 0.9,
                light: 0.06,
                detail: 0.0,
                plates: 0.0,
                shine: 0.35,
                shadow: 1.35,
                glow: 0.5,
                texture: Texture::Clay,
                engraved: 0.0,
                ..BASE
            },
            Self::Paper => Look {
                corners: Corners::Sharp,
                line: 0.0,
                first: 1,
                steps: &[(-0.12, 2), (0.42, 3)],
                even: 0.0,
                detail: 0.0,
                plates: 0.0,
                shine: 0.0,
                shadow: 1.5,
                glow: 0.15,
                texture: Texture::Paper,
                engraved: 0.0,
                ..BASE
            },
            Self::Ink => Look {
                line: 2.0,
                inner: 0.8,
                swell: 1.0,
                ink: Ink::Black,
                colours: Colours::Wash,
                even: 0.7,
                light: 0.16,
                detail: 0.25,
                plates: 0.0,
                shine: 0.6,
                shadow: 0.9,
                glow: 0.4,
                finish: Finish::Brush { strokes: false },
                steps: ALL_TONES,
                engraved: 0.0,
                ..BASE
            },
            Self::Silhouette => Look {
                line: 0.6,
                ink: Ink::Black,
                colours: Colours::Black,
                detail: 0.0,
                plates: 1.0,
                shine: 0.0,
                shadow: 0.0,
                glow: 1.3,
                engraved: 0.0,
                ..BASE
            },
        }
    }
}

/// An arm or a leg that becomes thicker or shorter: its three joints before and after.
struct Limb {
    old: [Spot; 3],
    new: [Spot; 3],
    /// Width, length.
    by: Spot,
}

impl Limb {
    fn new(old: [Spot; 3], start: Spot, by: Spot) -> Self {
        let next = |from: usize, new: Spot| {
            [0, 1].map(|n| new[n] + (old[from + 1][n] - old[from][n]) * by[1])
        };
        let middle = next(0, start);
        Self {
            old,
            new: [start, middle, next(1, middle)],
            by,
        }
    }

    /// `piece` 0 and 1 stretch along the bone; 2 is the hand or foot and keeps its shape.
    fn place(&self, piece: usize, at: Spot) -> Spot {
        let from = self.old[piece];
        let off = [at[0] - from[0], at[1] - from[1]];
        let new = self.new[piece];
        if piece == 2 {
            return [0, 1].map(|n| new[n] + off[n] * self.by[0]);
        }
        let to = self.old[piece + 1];
        let long = distance(from, to).max(1e-6);
        let way = [0, 1].map(|n| (to[n] - from[n]) / long);
        let along = (off[0] * way[0] + off[1] * way[1]) * self.by[1];
        let across = (off[0] * way[1] - off[1] * way[0]) * self.by[0];
        [
            new[0] + way[0] * along + way[1] * across,
            new[1] + way[1] * along - way[0] * across,
        ]
    }
}

impl Look {
    /// The recipe with the build of this style.
    pub fn fit(&self, recipe: &Recipe) -> Recipe {
        let old = &recipe.joints;
        let body = self.build;
        // The middle of the body.
        let axis = match recipe.view {
            View::Side => old.waist[0],
            View::Front => old.neck[0],
        };
        let root = [axis, old.hip[1]];
        let trunk = |at: Spot| [0, 1].map(|n| root[n] + (at[n] - root[n]) * body.torso[n]);
        let sides = [Side::Near, Side::Far].map(|side| {
            let old = recipe.limbs(side);
            [
                Limb::new(
                    [old.shoulder, old.elbow, old.wrist],
                    trunk(old.shoulder),
                    body.arm,
                ),
                Limb::new([old.hip, old.knee, old.ankle], trunk(old.hip), body.leg),
            ]
        });
        let around = |at: Spot, old: Spot, new: Spot, by: f32| {
            [0, 1].map(|n| new[n] + (at[n] - old[n]) * by)
        };
        let grip = |at: Spot| sides[0][0].place(2, at);
        let neck = trunk(old.neck);
        let place = |bone: Bone, side: Side, at: Spot| {
            let [arm, leg] = &sides[usize::from(side == Side::Far)];
            match bone {
                Bone::Pelvis | Bone::Chest => trunk(at),
                Bone::Head => around(at, old.neck, neck, body.head),
                Bone::UpperArm => arm.place(0, at),
                Bone::Forearm => arm.place(1, at),
                Bone::Hand => arm.place(2, at),
                Bone::Weapon => old
                    .weapon
                    .map_or(at, |[held, _]| around(at, held, grip(held), body.weapon)),
                Bone::Thigh => leg.place(0, at),
                Bone::Shin => leg.place(1, at),
                Bone::Foot => leg.place(2, at),
            }
        };
        let limbs = |side: usize| {
            let [[shoulder, elbow, wrist], [hip, knee, ankle]] =
                [&sides[side][0], &sides[side][1]].map(|limb| limb.new);
            Limbs {
                shoulder,
                elbow,
                wrist,
                hip,
                knee,
                ankle,
            }
        };
        let near = limbs(0);
        let mut new = recipe.clone();
        new.joints = Joints {
            neck,
            shoulder: near.shoulder,
            elbow: near.elbow,
            wrist: near.wrist,
            waist: trunk(old.waist),
            hip: near.hip,
            knee: near.knee,
            ankle: near.ankle,
            weapon: old
                .weapon
                .map(|ends| ends.map(|at| place(Bone::Weapon, Side::Near, at))),
        };
        new.stance.down *= body.leg[1];
        new.stance.side *= body.leg[1];
        new.far_joints = recipe.far_joints.map(|_| limbs(1));
        for part in &mut new.parts {
            self.fit_part(part, &place);
        }
        new
    }

    fn fit_part(&self, part: &mut Part, place: &impl Fn(Bone, Side, Spot) -> Spot) {
        let (bone, side) = (part.on, part.side);
        let put = |at: &mut Spot| *at = place(bone, side, *at);
        part.hang.iter_mut().for_each(put);
        part.cloth.iter_mut().flatten().for_each(put);
        let [from, right, down] =
            [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|at| place(bone, side, at));
        let wide = distance(from, right).min(distance(from, down));
        for shape in &mut part.shapes {
            for dot in &mut shape.points {
                put(&mut dot.at);
                match self.corners {
                    Corners::AsDrawn => {}
                    Corners::Round => dot.sharp = false,
                    Corners::Sharp => dot.sharp = true,
                }
            }
            shape.ridge.iter_mut().flatten().for_each(put);
            shape.folds.iter_mut().flatten().for_each(put);
            shape.lines.iter_mut().flatten().for_each(put);
            shape.veins.iter_mut().flatten().for_each(put);
            shape.studs.iter_mut().for_each(put);
            if let Some(trim) = &mut shape.trim {
                trim.width *= wide;
            }
        }
    }

    /// The side of one large pixel, when the figure is `height` pixels high.
    pub fn cell(&self, height: u32) -> u32 {
        match self.finish {
            Finish::Pixels { tall, .. } | Finish::BlackWhite { tall } => {
                ((height as f32 / tall as f32).round() as u32).max(1)
            }
            Finish::None | Finish::Brush { .. } => 1,
        }
    }
}

/// In a front view the far side of a part for both is the near one in a mirror.
pub fn mirrored(recipe: &Recipe, part: &Part, side: Side) -> Option<f32> {
    (recipe.view == View::Front && side == Side::Far && part.side == Side::Both)
        .then_some(recipe.joints.neck[0] * 2.0)
}
