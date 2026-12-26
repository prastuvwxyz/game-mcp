//! What a model is made of, as a person or an agent writes it.

use std::collections::{BTreeMap, HashSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::vector::Point;
use crate::domain::effect::colour;

/// Sizes are in metres and are whole widths, not half ones. y is up, the front looks to +z.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    /// Most triangles of the whole model.
    #[serde(default = "triangles")]
    pub triangles: usize,
    /// How dark corners and undersides are painted, 0 to 1.
    #[serde(default = "shade")]
    pub shade: f32,
    pub parts: Vec<Part>,
    /// One material for each part, so a game can treat leaves and trunk apart. Without it all parts share one,
    /// which is faster to draw.
    #[serde(default)]
    pub split: bool,
    #[serde(default)]
    pub clips: BTreeMap<String, Clip>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub name: String,
    pub colour: String,
    pub shapes: Vec<Shape>,
    #[serde(default)]
    pub metal: f32,
    #[serde(default = "rough")]
    pub rough: f32,
    /// Shines by itself, 0 to 1.
    #[serde(default)]
    pub glow: f32,
    /// Hard facets instead of a smooth surface.
    #[serde(default)]
    pub flat: bool,
    /// More than 1: this part gets more of the triangles.
    #[serde(default = "one")]
    pub detail: f32,
    pub bumps: Option<Bumps>,
    /// Lies on what looks up: moss, snow, dust.
    pub cover: Option<Cover>,
    /// Make the same part again on the other side: arms, legs, wings, ears.
    #[serde(default)]
    pub twin: bool,
    /// The part it hangs on.
    pub parent: Option<String>,
    /// The point it turns around. Without it: the middle of its first shape.
    pub joint: Option<Point>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cover {
    pub colour: String,
    /// How far a place must look up: 1 only flat ground, 0 also walls.
    #[serde(default = "cover_from")]
    pub from: f32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bumps {
    pub size: f32,
    pub depth: f32,
    #[serde(default)]
    pub seed: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    Ball,
    Box,
    /// Round, or with `sides`. Stands along y.
    Cylinder,
    /// From `at` to `to`, thick `size[0]` at the start and `size[1]` at the end.
    Limb,
    /// Lies flat: `size` is its width, its thickness and its depth.
    Ring,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    pub form: Form,
    #[serde(default)]
    pub at: Point,
    pub to: Option<Point>,
    pub size: Vec<f32>,
    /// Degrees around x, then y, then z.
    #[serde(default)]
    pub turn: Point,
    /// Radius of the edges of a box or cylinder.
    #[serde(default)]
    pub round: f32,
    /// Width of the top as a share of the bottom, for a box or cylinder. 0 is a point.
    #[serde(default = "one")]
    pub top: f32,
    /// Corners of a cylinder; none is round.
    pub sides: Option<u32>,
    /// How far it melts into the shapes before it.
    #[serde(default)]
    pub blend: f32,
    /// Take this shape away from the ones before it.
    #[serde(default)]
    pub cut: bool,
    /// The same shape on the other side too, melted into this part.
    #[serde(default)]
    pub mirror: bool,
    /// This many, evenly around the y axis.
    pub around: Option<u32>,
    /// Without it: the colour of the part.
    pub colour: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    pub seconds: f32,
    pub moves: Vec<Move>,
}

/// One part goes there and back.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    /// A name; for a twin, `leg` moves both alike and `leg_L` or `leg_R` one of them.
    pub part: String,
    #[serde(default)]
    pub wave: Wave,
    /// Degrees, at the far end.
    #[serde(default)]
    pub turn: Point,
    #[serde(default)]
    pub shift: Point,
    /// Added to the size: 0.2 is a fifth larger.
    #[serde(default)]
    pub stretch: Point,
    /// How often in the clip.
    #[serde(default = "one")]
    pub beats: f32,
    /// Starts later, as a share of one beat.
    #[serde(default)]
    pub late: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wave {
    /// To both sides.
    #[default]
    Swing,
    /// To one side and back, soft at both ends.
    Push,
}

impl Move {
    /// From -1 to 1 for a swing, from 0 to 1 for a push. `time` is the share of the clip that is over.
    pub fn at(&self, time: f32) -> f32 {
        let turn = (time * self.beats - self.late) * std::f32::consts::TAU;
        match self.wave {
            Wave::Swing => turn.sin(),
            Wave::Push => (1.0 - turn.cos()) / 2.0,
        }
    }
}

fn triangles() -> usize {
    1500
}
fn shade() -> f32 {
    0.6
}
fn rough() -> f32 {
    0.8
}
fn cover_from() -> f32 {
    0.6
}
fn one() -> f32 {
    1.0
}

impl Recipe {
    pub fn check(&self) -> Result<()> {
        ensure!(
            (50..=100_000).contains(&self.triangles),
            "triangles must be from 50 to 100000"
        );
        ensure!(
            (0.0..=1.0).contains(&self.shade),
            "shade must be from 0 to 1"
        );
        ensure!(!self.parts.is_empty(), "a model needs at least one part");
        ensure!(self.parts.len() <= 60, "at most 60 parts");
        let mut before = HashSet::new();
        for part in &self.parts {
            part.check()
                .with_context(|| format!("part {}", part.name))?;
            if let Some(parent) = &part.parent {
                ensure!(
                    before.contains(parent.as_str()),
                    "part {}: its parent {parent} must come before it",
                    part.name
                );
            }
            ensure!(
                before.insert(part.name.as_str()),
                "two parts are called {}",
                part.name
            );
        }
        for (name, clip) in &self.clips {
            ensure!(
                clip.seconds > 0.0 && clip.seconds <= 30.0,
                "clip {name}: seconds must be from 0 to 30"
            );
            for step in &clip.moves {
                ensure!(
                    self.parts.iter().any(|part| part.answers(&step.part)),
                    "clip {name} moves {}, and no part is called that",
                    step.part
                );
            }
        }
        Ok(())
    }
}

impl Part {
    fn check(&self) -> Result<()> {
        ensure!(!self.name.is_empty(), "a part needs a name");
        colour(&self.colour)?;
        for (name, share) in [
            ("metal", self.metal),
            ("rough", self.rough),
            ("glow", self.glow),
        ] {
            ensure!((0.0..=1.0).contains(&share), "{name} must be from 0 to 1");
        }
        ensure!(
            self.detail > 0.0 && self.detail <= 100.0,
            "detail must be more than 0"
        );
        if let Some(bumps) = self.bumps {
            ensure!(
                bumps.size > 0.0 && bumps.depth.is_finite(),
                "bumps need a size of more than 0"
            );
        }
        if let Some(cover) = &self.cover {
            colour(&cover.colour)?;
            ensure!(
                (-1.0..=1.0).contains(&cover.from),
                "from must be from -1 to 1"
            );
        }
        let first = self.shapes.first().context("it has no shapes")?;
        ensure!(!first.cut, "its first shape cannot be a cut");
        for (index, shape) in self.shapes.iter().enumerate() {
            shape
                .check()
                .with_context(|| format!("shape {}", index + 1))?;
        }
        Ok(())
    }

    /// Is this the part a move means?
    pub fn answers(&self, name: &str) -> bool {
        name == self.name
            || self.twin
                && [Side::Left, Side::Right]
                    .iter()
                    .any(|side| name == side.name(&self.name))
    }

    pub fn pivot(&self) -> Point {
        self.joint.unwrap_or(self.shapes[0].at)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The model's own left, x above 0.
    Left,
    Right,
}

impl Side {
    pub fn of(x: f32) -> Self {
        if x < 0.0 { Self::Right } else { Self::Left }
    }

    pub fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    pub fn name(self, part: &str) -> String {
        match self {
            Self::Left => format!("{part}_L"),
            Self::Right => format!("{part}_R"),
        }
    }
}

impl Shape {
    fn check(&self) -> Result<()> {
        let needs = match self.form {
            Form::Limb => 2,
            Form::Ball | Form::Box | Form::Cylinder | Form::Ring => 3,
        };
        ensure!(
            self.size.len() == needs,
            "{:?} needs a size of {needs} numbers",
            self.form
        );
        ensure!(
            self.size.iter().all(|n| *n > 0.0 && *n <= 1000.0),
            "sizes must be more than 0"
        );
        ensure!(
            self.at.iter().chain(&self.turn).all(|n| n.is_finite()),
            "at and turn must be numbers"
        );
        ensure!(
            (self.form == Form::Limb) == self.to.is_some(),
            "a limb needs `to`, and only a limb"
        );
        ensure!((0.0..=1.0).contains(&self.top), "top must be from 0 to 1");
        ensure!(
            self.blend >= 0.0 && self.round >= 0.0,
            "blend and round cannot be below 0"
        );
        ensure!(
            self.sides.is_none_or(|n| (3..=64).contains(&n)),
            "sides must be from 3 to 64"
        );
        ensure!(
            self.around.is_none_or(|n| (1..=64).contains(&n)),
            "around must be from 1 to 64"
        );
        if let Some(text) = &self.colour {
            colour(text)?;
        }
        Ok(())
    }
}
