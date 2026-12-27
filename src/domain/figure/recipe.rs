//! What a 2D figure is made of, as a person or an agent writes it.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{
    Spot,
    outline::{Outline, distance},
};
use crate::domain::effect::colour;

const MOST_PARTS: usize = 80;
const MOST_SHAPES: usize = 400;
const MOST_POINTS: usize = 64;
const REACH: f32 = 10_000.0;

/// The figure stands upright, its arm hangs down. All places are in one drawing: x to the
/// right, y down, in any unit.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    #[serde(default)]
    pub view: View,
    /// Where the light comes from.
    #[serde(default = "light")]
    pub light: Spot,
    /// Width of the outer line, in pixels of a figure 400 high.
    #[serde(default = "line")]
    pub line: f32,
    pub materials: BTreeMap<String, Material>,
    pub joints: Joints,
    pub parts: Vec<Part>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    /// Looks to the right. It can move.
    #[default]
    Side,
    /// Looks at us, for a portrait, a menu, a card. Draw the arm and the leg on the left of the picture: the other
    /// side is the same in a mirror. Parts lie in the order of the recipe.
    Front,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Material {
    pub kind: Stuff,
    pub colour: String,
    /// Scratches, worn edges and uneven colour, 0 to 1.
    #[serde(default = "wear")]
    pub wear: f32,
    /// The colour of a fire that shines through cracks.
    pub cracks: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stuff {
    Metal,
    Cloth,
    Stone,
    Leather,
    Skin,
    Hair,
    /// Shines by itself.
    Glow,
}

/// Where the body turns, on the side near to us.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Joints {
    pub neck: Spot,
    pub shoulder: Spot,
    pub elbow: Spot,
    pub wrist: Spot,
    pub waist: Spot,
    pub hip: Spot,
    pub knee: Spot,
    pub ankle: Spot,
    /// Where the weapon is held, and its tip.
    pub weapon: Option<[Spot; 2]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bone {
    Pelvis,
    Chest,
    Head,
    UpperArm,
    Forearm,
    Hand,
    Weapon,
    Thigh,
    Shin,
    Foot,
}

impl Bone {
    pub fn is_limb(self) -> bool {
        !matches!(self, Self::Pelvis | Self::Chest | Self::Head | Self::Weapon)
    }

    fn name(self) -> &'static str {
        match self {
            Self::Pelvis => "pelvis",
            Self::Chest => "chest",
            Self::Head => "head",
            Self::UpperArm => "upper_arm",
            Self::Forearm => "forearm",
            Self::Hand => "hand",
            Self::Weapon => "weapon",
            Self::Thigh => "thigh",
            Self::Shin => "shin",
            Self::Foot => "foot",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Near,
    Far,
    Both,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub name: String,
    /// The bone it moves with.
    pub on: Bone,
    /// For arms and legs: which one wears it.
    #[serde(default = "both")]
    pub side: Side,
    pub shapes: Vec<Shape>,
    /// Hangs from this place and swings: a plate, a belt end, a pouch.
    pub hang: Option<Spot>,
    /// Cloth or hair that bends and waves, from where it is held to its free end.
    pub cloth: Option<[Spot; 2]>,
    /// Drawn in front of this bone: a hip plate in front of the thigh.
    pub above: Option<Bone>,
    /// Drawn behind the whole body: a cape.
    #[serde(default)]
    pub behind: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    /// `[x, y]` on a soft curve, `[x, y, 1]` a sharp corner.
    pub points: Vec<Dot>,
    /// The name of a material.
    pub of: String,
    /// An edge across the middle: one side to the light, one away.
    pub ridge: Option<[Spot; 2]>,
    /// Folds of cloth, each from where it is pulled to where it ends.
    #[serde(default)]
    pub folds: Vec<[Spot; 2]>,
    /// Lines cut into the surface.
    #[serde(default)]
    pub lines: Vec<Vec<Spot>>,
    /// Small round heads.
    #[serde(default)]
    pub studs: Vec<Spot>,
    pub trim: Option<Trim>,
}

/// A band along the edge.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trim {
    pub of: String,
    pub width: f32,
    /// The first and the last point it goes along, counted from 0. Without it: all around.
    pub along: Option<[usize; 2]>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(try_from = "Vec<f32>")]
pub struct Dot {
    pub at: Spot,
    pub sharp: bool,
}

impl TryFrom<Vec<f32>> for Dot {
    type Error = String;

    fn try_from(numbers: Vec<f32>) -> Result<Self, String> {
        match numbers[..] {
            [x, y] => Ok(Self {
                at: [x, y],
                sharp: false,
            }),
            [x, y, sharp] => Ok(Self {
                at: [x, y],
                sharp: sharp != 0.0,
            }),
            _ => Err("a point is [x, y], or [x, y, 1] for a sharp corner".into()),
        }
    }
}

fn light() -> Spot {
    [-0.6, -0.8]
}
fn line() -> f32 {
    1.7
}
fn wear() -> f32 {
    0.5
}
fn both() -> Side {
    Side::Both
}

impl Recipe {
    pub fn read(text: &str) -> Result<Self> {
        let recipe: Self = serde_json::from_str(text).context("the recipe is not right")?;
        recipe.check()?;
        Ok(recipe)
    }

    fn check(&self) -> Result<()> {
        ensure!(
            place(self.light) && self.light[0].hypot(self.light[1]) > 0.01,
            "light must point somewhere, for example [-0.6, -0.8]"
        );
        ensure!((0.0..=8.0).contains(&self.line), "line must be from 0 to 8");
        for (name, material) in &self.materials {
            material
                .check()
                .with_context(|| format!("material {name}"))?;
        }
        self.joints.check()?;
        ensure!(!self.parts.is_empty(), "a figure needs at least one part");
        ensure!(self.parts.len() <= MOST_PARTS, "at most {MOST_PARTS} parts");
        let shapes: usize = self.parts.iter().map(|part| part.shapes.len()).sum();
        ensure!(shapes <= MOST_SHAPES, "at most {MOST_SHAPES} shapes");
        for part in &self.parts {
            part.check(self)
                .with_context(|| format!("part {}", part.name))?;
        }
        ensure!(
            self.parts.iter().any(|part| part.on == Bone::Foot),
            "no part is on the foot: the figure cannot stand"
        );
        Ok(())
    }

    /// Joints where a gap opens as soon as they bend: a shape of each bone has to reach over the joint.
    pub fn gaps(&self) -> Vec<String> {
        let joints = &self.joints;
        let pairs = [
            ("neck", joints.neck, [Bone::Chest, Bone::Head]),
            ("shoulder", joints.shoulder, [Bone::Chest, Bone::UpperArm]),
            ("elbow", joints.elbow, [Bone::UpperArm, Bone::Forearm]),
            ("wrist", joints.wrist, [Bone::Forearm, Bone::Hand]),
            ("waist", joints.waist, [Bone::Pelvis, Bone::Chest]),
            ("hip", joints.hip, [Bone::Pelvis, Bone::Thigh]),
            ("knee", joints.knee, [Bone::Thigh, Bone::Shin]),
            ("ankle", joints.ankle, [Bone::Shin, Bone::Foot]),
        ];
        let mut gaps = Vec::new();
        // Loops: a bone may be missing on one side only, and each miss is a sentence of its own.
        for (name, at, bones) in pairs {
            for bone in bones {
                for side in [Side::Near, Side::Far] {
                    let mut wears = self
                        .parts
                        .iter()
                        .filter(|part| part.on == bone && part.is_on(side))
                        .filter(|part| part.hang.is_none() && part.cloth.is_none())
                        .flat_map(|part| &part.shapes)
                        .peekable();
                    if wears.peek().is_none() {
                        continue;
                    }
                    let covered = wears.any(|shape| Outline::of(&shape.points).holds(at));
                    let said = format!("no shape on the {} covers the {name}", bone.name());
                    if !covered && !gaps.contains(&said) {
                        gaps.push(said);
                    }
                }
            }
        }
        gaps
    }
}

impl Material {
    fn check(&self) -> Result<()> {
        colour(&self.colour)?;
        if let Some(cracks) = &self.cracks {
            colour(cracks)?;
        }
        ensure!(
            self.cracks.is_none() || self.kind == Stuff::Stone,
            "only stone has cracks"
        );
        ensure!((0.0..=1.0).contains(&self.wear), "wear must be from 0 to 1");
        Ok(())
    }
}

impl Joints {
    fn check(&self) -> Result<()> {
        let all = [
            ("neck", self.neck),
            ("shoulder", self.shoulder),
            ("elbow", self.elbow),
            ("wrist", self.wrist),
            ("waist", self.waist),
            ("hip", self.hip),
            ("knee", self.knee),
            ("ankle", self.ankle),
        ];
        for (name, at) in all {
            ensure!(place(at), "{name} is too far away");
        }
        let down = |upper: Spot, lower: Spot| lower[1] > upper[1];
        ensure!(
            down(self.neck, self.waist) && down(self.waist, self.hip),
            "y goes down: the neck is above the waist, and the waist above the hip"
        );
        ensure!(
            down(self.hip, self.knee) && down(self.knee, self.ankle),
            "the figure stands: the hip is above the knee, and the knee above the ankle"
        );
        ensure!(
            down(self.shoulder, self.elbow) && down(self.elbow, self.wrist),
            "the arm hangs down: the shoulder is above the elbow, and the elbow above the wrist"
        );
        if let Some([grip, tip]) = self.weapon {
            ensure!(
                place(grip) && place(tip) && distance(grip, tip) > 1e-3,
                "weapon is where it is held, and its tip"
            );
        }
        Ok(())
    }
}

impl Part {
    pub fn is_on(&self, side: Side) -> bool {
        if self.on.is_limb() {
            self.side == Side::Both || self.side == side
        } else {
            side == Side::Near
        }
    }

    fn check(&self, recipe: &Recipe) -> Result<()> {
        ensure!(!self.shapes.is_empty(), "it has no shapes");
        ensure!(
            self.hang.is_none_or(place)
                && self
                    .cloth
                    .is_none_or(|[from, to]| place(from) && place(to) && distance(from, to) > 1e-3),
            "hang and cloth are places; cloth goes from one to another"
        );
        ensure!(
            self.hang.is_none() || self.cloth.is_none(),
            "it hangs or it is cloth, not both"
        );
        ensure!(
            self.on != Bone::Weapon || recipe.joints.weapon.is_some(),
            "joints needs `weapon`: where it is held, and its tip"
        );
        for (number, shape) in self.shapes.iter().enumerate() {
            shape
                .check(recipe)
                .with_context(|| format!("shape {}", number + 1))?;
        }
        Ok(())
    }
}

impl Shape {
    fn check(&self, recipe: &Recipe) -> Result<()> {
        let known = |name: &str| {
            ensure!(
                recipe.materials.contains_key(name),
                "there is no material {name}"
            );
            Ok(())
        };
        known(&self.of)?;
        ensure!(
            (3..=MOST_POINTS).contains(&self.points.len()),
            "a shape has 3 to {MOST_POINTS} points"
        );
        let few = [self.folds.len(), self.lines.len(), self.studs.len()];
        ensure!(
            few.iter().all(|count| *count <= MOST_POINTS)
                && self.lines.iter().all(|line| line.len() <= MOST_POINTS),
            "at most {MOST_POINTS} folds, lines, studs, and points in a line"
        );
        let mut places = self
            .points
            .iter()
            .map(|dot| dot.at)
            .chain(self.ridge.into_iter().flatten())
            .chain(self.folds.iter().flatten().copied())
            .chain(self.lines.iter().flatten().copied())
            .chain(self.studs.iter().copied());
        ensure!(places.all(place), "a place is too far away");
        ensure!(
            self.lines.iter().all(|line| line.len() >= 2),
            "a line needs two points"
        );
        if let Some(trim) = &self.trim {
            known(&trim.of)?;
            ensure!(
                trim.width > 0.0 && trim.width <= REACH,
                "the width of a trim must be more than 0"
            );
            ensure!(
                trim.along
                    .is_none_or(|[from, to]| from < to && to <= self.points.len()),
                "a trim goes along points that are there, for example [3, 5]"
            );
        }
        Ok(())
    }
}

fn place(at: Spot) -> bool {
    at.iter().all(|n| n.abs() <= REACH)
}
