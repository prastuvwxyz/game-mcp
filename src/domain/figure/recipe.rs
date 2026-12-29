//! What a 2D figure is made of, as a person or an agent writes it.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use super::{
    Spot,
    body::{self, Body},
    outline::{Outline, distance},
    piece::{self, Piece},
};
use crate::domain::effect::colour;

const MOST_PARTS: usize = 120;
const MOST_SHAPES: usize = 600;
const MOST_POINTS: usize = 64;
const REACH: f32 = 10_000.0;

/// As it is written. Either `joints` and the whole figure, or a `body` and what it wears.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    #[serde(default)]
    view: View,
    manner: Option<Manner>,
    hold: Option<Hold>,
    #[serde(default = "light")]
    light: Spot,
    #[serde(default = "line")]
    line: f32,
    materials: BTreeMap<String, Material>,
    body: Option<Body>,
    joints: Option<Joints>,
    far_joints: Option<Limbs>,
    stance: Option<Stance>,
    #[serde(default)]
    own_build: bool,
    /// What a body wears that is there already; `parts` lie over it.
    #[serde(default)]
    pieces: Vec<Piece>,
    #[serde(default)]
    parts: Vec<Part>,
}

/// The figure stands upright, its arm hangs down. All places are in one drawing: x to the
/// right, y down, in any unit.
#[derive(Debug, Clone)]
pub struct Recipe {
    pub view: View,
    pub manner: Manner,
    pub hold: Hold,
    /// Where the light comes from.
    pub light: Spot,
    /// Width of the outer line, in pixels of a figure 400 high.
    pub line: f32,
    pub materials: BTreeMap<String, Material>,
    pub joints: Joints,
    /// Half turned: the joints of the arm and the leg on the far side, and it stands as it is drawn.
    /// Without them the far side is like the near one from the side, and its mirror from the front.
    pub far_joints: Option<Limbs>,
    /// In a front view: how it carries its weight.
    pub stance: Stance,
    /// Its parts are pictures: the arms sit in holes of the chest, so a turn of the chest does not shift them.
    pub pictures: bool,
    /// It is drawn with the head and limbs of its style already: no style changes its build again.
    pub own_build: bool,
    pub parts: Vec<Part>,
}

impl Written {
    fn complete(self) -> Result<Recipe> {
        let side = self.view == View::Side;
        ensure!(
            !side || self.stance.is_none(),
            "stance is for a front view; from the side a figure stands as `body` or `far_joints` say"
        );
        ensure!(
            side || self.hold.is_none(),
            "hold is for a side view; from the front the hand stays where it is drawn"
        );
        let manner = self.manner.or(self.body.as_ref().map(Body::manner));
        let hold = self.hold.or(piece::hold(&self.pieces)).unwrap_or_default();
        let (joints, far_joints, parts) = match (self.body, self.joints) {
            (Some(body), None) => {
                ensure!(
                    side,
                    "a body is drawn from the side; a front view needs `joints`"
                );
                ensure!(
                    self.far_joints.is_none(),
                    "a body has its joints: leave out `far_joints`"
                );
                let mut worn = piece::parts(&self.pieces, body.sex)?;
                worn.extend(self.parts);
                let (joints, far, parts) = body.dress(worn, hold)?;
                (joints, Some(far), parts)
            }
            (None, Some(joints)) => {
                ensure!(
                    self.pieces.is_empty(),
                    "pieces are cut for a `body`: this figure has `joints` of its own"
                );
                (joints, self.far_joints, self.parts)
            }
            (Some(_), Some(_)) => bail!("a body has its joints: leave out `joints`"),
            (None, None) => bail!("a figure needs a `body`, or `joints`"),
        };
        let mut recipe = Recipe {
            view: self.view,
            manner: manner.unwrap_or_default(),
            hold,
            light: self.light,
            line: self.line,
            materials: self.materials,
            joints,
            far_joints,
            stance: self.stance.unwrap_or_default(),
            pictures: false,
            own_build: self.own_build,
            parts,
        };
        recipe.check()?;
        if let (true, Some(far)) = (side, recipe.far_joints) {
            let near = recipe.limbs(Side::Near);
            recipe.parts = body::both(recipe.parts, &near, &far);
        }
        Ok(recipe)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    /// Looks to the right. It can move.
    #[default]
    Side,
    /// Looks at us, straight or half turned, for a portrait, a menu, a card. The near side is the left of the
    /// picture. A part for both sides is drawn on the left, and again in a mirror. Parts lie in the order of the recipe.
    Front,
}

/// How it runs, jumps and strikes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Manner {
    #[default]
    Heavy,
    /// Slim and fast: a lunge instead of a chop.
    Light,
}

/// How the weapon is held: it decides how one waits, runs and strikes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hold {
    /// In one hand, behind in a run, and it cuts.
    #[default]
    Blade,
    /// Level in both hands, and it stabs.
    Spear,
    /// Dragged low behind in a run, and both hands bring it down.
    Heavy,
    /// Upright.
    Staff,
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

/// Moves the body over feet that stay where they are. Without it a figure stands like a soldier.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Stance {
    /// How far the hip sinks: the knees bend.
    pub down: f32,
    /// How far the hip goes to the right, onto one leg.
    pub side: f32,
    /// Degrees the chest leans to the left.
    pub lean: f32,
    /// Degrees the head leans to the left.
    pub head: f32,
}

/// An arm and a leg.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limbs {
    pub shoulder: Spot,
    pub elbow: Spot,
    pub wrist: Spot,
    pub hip: Spot,
    pub knee: Spot,
    pub ankle: Spot,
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

    pub fn name(self) -> &'static str {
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
    /// Not from the recipe, but a body or a piece that is there already.
    #[serde(skip)]
    pub ready: bool,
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
    /// Folds of cloth, each a soft line from where it is pulled to where it ends.
    #[serde(default)]
    pub folds: Vec<Vec<Spot>>,
    /// Lines cut into the surface.
    #[serde(default)]
    pub lines: Vec<Vec<Spot>>,
    /// Fire that breaks through, drawn by hand, in place of the cracks the material makes by itself.
    #[serde(default)]
    pub veins: Vec<Vec<Spot>>,
    /// Small round heads.
    #[serde(default)]
    pub studs: Vec<Spot>,
    pub trim: Option<Trim>,
    /// Only colour on what is there already: a shine, a stain. No line and no shadow, and never past what lies under it.
    #[serde(default)]
    pub patch: bool,
    /// Takes away what lies under it: a hole in a cape.
    #[serde(default)]
    pub cut: bool,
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
        let written: Written = serde_json::from_str(text).context("the recipe is not right")?;
        written.complete()
    }

    pub fn check(&self) -> Result<()> {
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
        self.joints.check(self.view)?;
        let stance = &self.stance;
        ensure!(
            [stance.down, stance.side].iter().all(|n| n.abs() <= REACH)
                && [stance.lean, stance.head].iter().all(|n| n.abs() <= 45.0),
            "stance: lean and head are at most 45 degrees"
        );
        let far = self.limbs(Side::Far);
        ensure!(
            [
                far.shoulder,
                far.elbow,
                far.wrist,
                far.hip,
                far.knee,
                far.ankle
            ]
            .into_iter()
            .all(place),
            "a place in far_joints is too far away"
        );
        for own in [self.limbs(Side::Near), far] {
            let bones = [
                ("upper arm", own.shoulder, own.elbow),
                ("forearm", own.elbow, own.wrist),
                ("thigh", own.hip, own.knee),
                ("shin", own.knee, own.ankle),
            ];
            for (name, from, to) in bones {
                ensure!(
                    distance(from, to) > 1e-3,
                    "the {name} has no length: its two joints are in one place"
                );
            }
        }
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

    /// The arm and the leg of one side.
    pub fn limbs(&self, side: Side) -> Limbs {
        let near = &self.joints;
        let near = Limbs {
            shoulder: near.shoulder,
            elbow: near.elbow,
            wrist: near.wrist,
            hip: near.hip,
            knee: near.knee,
            ankle: near.ankle,
        };
        if side != Side::Far {
            return near;
        }
        if let Some(far) = self.far_joints {
            return far;
        }
        if self.view == View::Side {
            return near;
        }
        {
            let turn = |at: Spot| [self.joints.neck[0] * 2.0 - at[0], at[1]];
            Limbs {
                shoulder: turn(near.shoulder),
                elbow: turn(near.elbow),
                wrist: turn(near.wrist),
                hip: turn(near.hip),
                knee: turn(near.knee),
                ankle: turn(near.ankle),
            }
        }
    }

    /// Joints where a gap opens as soon as they bend: a shape of each bone has to reach over the joint.
    pub fn gaps(&self) -> Vec<String> {
        let joints = &self.joints;
        let mut gaps = Vec::new();
        // Loops: each miss is a sentence of its own.
        for side in [Side::Near, Side::Far] {
            let limbs = self.limbs(side);
            let pairs = [
                ("neck", joints.neck, [Bone::Chest, Bone::Head]),
                ("shoulder", limbs.shoulder, [Bone::Chest, Bone::UpperArm]),
                ("elbow", limbs.elbow, [Bone::UpperArm, Bone::Forearm]),
                ("wrist", limbs.wrist, [Bone::Forearm, Bone::Hand]),
                ("waist", joints.waist, [Bone::Pelvis, Bone::Chest]),
                ("hip", limbs.hip, [Bone::Pelvis, Bone::Thigh]),
                ("knee", limbs.knee, [Bone::Thigh, Bone::Shin]),
                ("ankle", limbs.ankle, [Bone::Shin, Bone::Foot]),
            ];
            for (name, at, bones) in pairs {
                for bone in bones {
                    // The mirror of a part covers the mirror of a joint.
                    let turned = |part: &Part| {
                        self.view == View::Front
                            && side == Side::Far
                            && part.side == Side::Both
                            && bone.is_limb()
                    };
                    let mut wears = self
                        .parts
                        .iter()
                        .filter(|part| part.on == bone && (!bone.is_limb() || part.is_on(side)))
                        .filter(|part| part.hang.is_none() && part.cloth.is_none())
                        .flat_map(|part| part.shapes.iter().map(move |shape| (part, shape)))
                        .peekable();
                    if wears.peek().is_none() {
                        continue;
                    }
                    let covered = wears.any(|(part, shape)| {
                        let at = if turned(part) {
                            [joints.neck[0] * 2.0 - at[0], at[1]]
                        } else {
                            at
                        };
                        Outline::of(&shape.points).holds(at)
                    });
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
    fn check(&self, view: View) -> Result<()> {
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
            view == View::Front || down(self.shoulder, self.elbow) && down(self.elbow, self.wrist),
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
    /// The same, with each place put somewhere else.
    pub fn moved(mut self, to: impl Fn(Spot) -> Spot) -> Self {
        let put = |at: &mut Spot| *at = to(*at);
        self.hang.iter_mut().for_each(put);
        self.cloth.iter_mut().flatten().for_each(put);
        for shape in &mut self.shapes {
            shape.points.iter_mut().for_each(|dot| put(&mut dot.at));
            shape.ridge.iter_mut().flatten().for_each(put);
            shape.folds.iter_mut().flatten().for_each(put);
            shape.lines.iter_mut().flatten().for_each(put);
            shape.veins.iter_mut().flatten().for_each(put);
            shape.studs.iter_mut().for_each(put);
        }
        self
    }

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
    pub fn plain(points: Vec<Dot>, of: String) -> Self {
        Self {
            points,
            of,
            ridge: None,
            folds: Vec::new(),
            lines: Vec::new(),
            veins: Vec::new(),
            studs: Vec::new(),
            trim: None,
            patch: false,
            cut: false,
        }
    }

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
            !(self.patch && self.cut),
            "a shape is a patch or a cut, not both"
        );
        ensure!(
            (3..=MOST_POINTS).contains(&self.points.len()),
            "a shape has 3 to {MOST_POINTS} points"
        );
        let few = [
            self.folds.len(),
            self.lines.len(),
            self.studs.len(),
            self.veins.len(),
        ];
        ensure!(
            few.iter().all(|count| *count <= MOST_POINTS)
                && self
                    .lines
                    .iter()
                    .chain(&self.veins)
                    .chain(&self.folds)
                    .all(|line| line.len() <= MOST_POINTS),
            "at most {MOST_POINTS} folds, lines, studs, and points in a line"
        );
        let mut places = self
            .points
            .iter()
            .map(|dot| dot.at)
            .chain(self.ridge.into_iter().flatten())
            .chain(self.folds.iter().flatten().copied())
            .chain(self.lines.iter().flatten().copied())
            .chain(self.veins.iter().flatten().copied())
            .chain(self.studs.iter().copied());
        ensure!(places.all(place), "a place is too far away");
        ensure!(
            self.lines
                .iter()
                .chain(&self.veins)
                .chain(&self.folds)
                .all(|line| line.len() >= 2),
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
