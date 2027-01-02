//! The bones of a figure without its drawing: for pictures that move with them.

use anyhow::Result;

use super::{
    Move, Recipe, Spot,
    outline::{Outline, distance},
    paint::Way,
    pose::{self, Place, Pose},
    recipe::{Material, Part, Shape, Stance, Stuff, View},
};

pub(crate) use super::recipe::{Bone, Dot, Hold, Joints, Limbs, Manner, Side};

/// A picture on a bone, as far as its movement knows it.
pub(crate) struct Thing {
    pub name: String,
    pub on: Bone,
    pub side: Side,
    /// Around it, as the figure stands.
    pub outline: Vec<Spot>,
    /// Swings by itself from this place.
    pub hang: Option<Spot>,
    /// Goes along with the thigh from this place, 0 not at all, 1 as far as the thigh.
    pub follows: Option<(Spot, f32)>,
    /// Cloth or hair, from where it is held to its free end.
    pub cloth: Option<[Spot; 2]>,
}

pub(crate) struct Skeleton {
    recipe: Recipe,
    follows: Vec<Option<(Spot, f32)>>,
    ground: f32,
}

/// A move, moment by moment.
pub(crate) struct Danced<'a> {
    skeleton: &'a Skeleton,
    poses: Vec<Pose>,
    /// How low cloth may hang at each moment.
    floors: Vec<f32>,
}

/// What a game has to know of a move.
pub(crate) struct Told {
    pub seconds: f32,
    pub looped: bool,
    /// The share of it that is over when the blow lands.
    pub lands: Option<f32>,
    /// The shares at which it leaves the ground, is highest, and lands.
    pub air: Option<[f32; 3]>,
}

impl Skeleton {
    pub fn new(
        joints: Joints,
        far: Option<Limbs>,
        manner: Manner,
        hold: Hold,
        things: Vec<Thing>,
    ) -> Result<Self> {
        const OF: &str = "picture";
        let follows = things.iter().map(|thing| thing.follows).collect();
        let parts = things
            .into_iter()
            .map(|thing| {
                let dots = thing.outline.into_iter().map(|at| Dot { at, sharp: true });
                Part {
                    name: thing.name,
                    on: thing.on,
                    side: thing.side,
                    shapes: vec![Shape::plain(dots.collect(), OF.into())],
                    hang: thing.hang,
                    cloth: thing.cloth,
                    above: None,
                    behind: false,
                    ready: false,
                }
            })
            .collect();
        let material = Material {
            kind: Stuff::Metal,
            colour: "#808080".into(),
            wear: 0.0,
            cracks: None,
        };
        let recipe = Recipe {
            view: View::Side,
            manner,
            hold,
            light: [-0.6, -0.8],
            line: 0.0,
            materials: [(OF.to_owned(), material)].into(),
            joints,
            far_joints: far,
            stance: Stance::default(),
            pictures: true,
            own_build: false,
            parts,
        };
        recipe.check()?;
        let ground = pose::ground(&recipe);
        Ok(Self {
            recipe,
            follows,
            ground,
        })
    }

    /// Without a move: as the figure is drawn.
    pub fn dance(&self, action: Option<Move>, moments: u32) -> Danced<'_> {
        let poses = pose::poses(&self.recipe, action, moments);
        let air = action.and_then(|action| action.air(&self.recipe));
        let last = poses.len().saturating_sub(1).max(1) as f32;
        let leg = pose::reach(&self.recipe.joints);
        let floors = (0..poses.len())
            .map(|n| self.ground + leg * pose::above(air, n as f32 / last))
            .collect();
        Danced {
            skeleton: self,
            poses,
            floors,
        }
    }

    /// How many moments keep a move smooth.
    pub fn moments(&self, action: Move) -> usize {
        action.moments(&self.recipe)
    }

    pub fn told(&self, action: Move) -> Told {
        Told {
            seconds: action.seconds(&self.recipe),
            looped: action.looped(),
            lands: action.lands(&self.recipe),
            air: action.air(&self.recipe),
        }
    }

    /// How far a lunge has carried it at each moment; empty when it stays.
    pub fn ahead(&self, action: Move, moments: u32) -> Vec<f32> {
        pose::ahead(&self.recipe, action, moments)
    }
}

impl Danced<'_> {
    /// Where a place of a thing is at a moment.
    pub fn place(&self, moment: usize, thing: usize, at: Spot) -> Spot {
        let pose = &self.poses[moment];
        let part = &self.skeleton.recipe.parts[thing];
        if let (Some(ends), Some(chain)) = (part.cloth, pose.cloth(thing)) {
            // It lies flat on the ground.
            let [x, y] = Way::Soft { chain, ends }.apply(at);
            return [x, y.min(self.floors[moment])];
        }
        if let Some((from, share)) = self.skeleton.follows[thing] {
            let own = pose.bone(part.on, part.side);
            let thigh = pose.bone(Bone::Thigh, part.side);
            // The short way round: a somersault turns both.
            let apart = (thigh.degrees() - own.degrees() + 540.0).rem_euclid(360.0) - 180.0;
            let turned = own.degrees() + apart * share;
            return Place::new(from, own.apply(from), turned).apply(at);
        }
        pose.place(thing, part, part.side).apply(at)
    }
}

/// The two joints between which a bone lies, for bones that have two.
pub(crate) fn ends(bone: Bone, limbs: &Limbs, weapon: Option<[Spot; 2]>) -> Option<[Spot; 2]> {
    let ends = match bone {
        Bone::UpperArm => [limbs.shoulder, limbs.elbow],
        Bone::Forearm => [limbs.elbow, limbs.wrist],
        Bone::Thigh => [limbs.hip, limbs.knee],
        Bone::Shin => [limbs.knee, limbs.ankle],
        Bone::Weapon => return weapon,
        Bone::Pelvis | Bone::Chest | Bone::Head | Bone::Hand | Bone::Foot => return None,
    };
    (distance(ends[0], ends[1]) > 1e-3).then_some(ends)
}

/// A closed curve through points, as many straight pieces.
pub(crate) fn outline(points: &[Dot]) -> Vec<Spot> {
    Outline::of(points).line
}
