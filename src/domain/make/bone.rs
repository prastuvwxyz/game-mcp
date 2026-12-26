//! The bones of a model: what a clip turns, and which bones each corner follows.

use super::{
    recipe::{Clip, Move, Part, Side},
    vector::{Point, dot, length, minus},
};

pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    pub pivot: Point,
    /// The other side of a twin, which moves the other way round.
    mirrored: bool,
    /// The part, and the part with its side: a move with this name is for all bones of the part.
    whole: [String; 2],
    /// The same with the number of this bone, if the part bends.
    single: Option<[String; 2]>,
    /// Which bone of its part, from 0, and how many there are.
    place: usize,
    count: usize,
}

/// Where a bone is at one moment: turned, shifted and stretched around its pivot.
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub turn: Point,
    pub shift: Point,
    pub stretch: Point,
}

/// What a corner follows: a bone and the one after it, and the share of the second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skin {
    pub bones: [usize; 2],
    pub share: f32,
}

impl Bone {
    /// All bones of one side of a part. `first` is the number the first one gets in the model.
    pub fn chain(
        part: &Part,
        side: Option<Side>,
        mirrored: bool,
        parent: Option<usize>,
        first: usize,
    ) -> Vec<Self> {
        let named = side.map_or(part.name.clone(), |side| side.name(&part.name));
        let joints = part.joints();
        let count = joints.len();
        joints
            .iter()
            .enumerate()
            .map(|(place, joint)| {
                let single =
                    (count > 1).then(|| [&part.name, &named].map(|n| format!("{n}_{}", place + 1)));
                Self {
                    name: single
                        .as_ref()
                        .map_or(named.clone(), |[_, own]| own.clone()),
                    parent: if place == 0 {
                        parent
                    } else {
                        Some(first + place - 1)
                    },
                    pivot: mirror(*joint, mirrored),
                    mirrored,
                    whole: [part.name.clone(), named.clone()],
                    single,
                    place,
                    count,
                }
            })
            .collect()
    }

    /// All moves of a clip that mean this bone, added up.
    pub fn pose(&self, clip: &Clip, time: f32) -> Pose {
        let start = Pose {
            turn: [0.0; 3],
            shift: [0.0; 3],
            stretch: [1.0; 3],
        };
        clip.moves.iter().fold(start, |pose, step| {
            let Some(share) = self.share(step) else {
                return pose;
            };
            let far = step.at(time, self.place);
            // Named together, both sides do the same as in a mirror.
            let both = step.part == self.whole[0]
                || self.single.as_ref().is_some_and(|[n, _]| step.part == *n);
            let flip = if self.mirrored && both { -1.0 } else { 1.0 };
            let add = |sum: Point, more: Point, way: Point| {
                [0, 1, 2].map(|k| sum[k] + more[k] * way[k] * far)
            };
            // The bones after the first are carried along: only the turn is theirs to share.
            let own = f32::from(u8::from(share == 1.0 || self.place == 0));
            Pose {
                turn: add(pose.turn, step.turn, [share, flip * share, flip * share]),
                shift: add(pose.shift, step.shift, [flip * own, own, own]),
                stretch: add(pose.stretch, step.stretch, [own; 3]).map(|n| n.max(0.01)),
            }
        })
    }

    /// How much of the turn of a move is for this bone; none if the move means another.
    fn share(&self, step: &Move) -> Option<f32> {
        let named = |names: &[String; 2]| names.contains(&step.part);
        if self.single.as_ref().is_some_and(named) {
            Some(1.0)
        } else {
            named(&self.whole).then_some(1.0 / self.count as f32)
        }
    }
}

pub fn mirror(p: Point, mirrored: bool) -> Point {
    if mirrored { [-p[0], p[1], p[2]] } else { p }
}

/// How many bones along a chain of joints a place is: 1.5 is halfway from the second to the third.
///
/// Around each joint this grows from half the way to the joint before it until half the way to the next, so the skin
/// bends round and never folds at one line.
pub fn along(joints: &[Point], p: Point) -> f32 {
    let last = joints.len() - 1;
    if last == 0 {
        return 0.0;
    }
    // The nearest place on the line through the joints; its ends go on as far as needed.
    let (mut nearest, mut at) = (f32::MAX, (0, 0.0));
    for (index, pair) in joints.windows(2).enumerate() {
        let way = minus(pair[1], pair[0]);
        let from = if index == 0 { f32::NEG_INFINITY } else { 0.0 };
        let to = if index + 1 == last {
            f32::INFINITY
        } else {
            1.0
        };
        let share = (dot(minus(p, pair[0]), way) / dot(way, way)).clamp(from, to);
        let there = [0, 1, 2].map(|k| pair[0][k] + way[k] * share);
        let far = length(minus(p, there));
        if far < nearest {
            (nearest, at) = (far, (index, share));
        }
    }
    let soft = |n: f32| {
        let n = n.clamp(0.0, 1.0);
        n * n * (3.0 - 2.0 * n)
    };
    let (index, share) = at;
    // Halfway through a joint it is half of each: before it the last half of its segment, after it the first half.
    let before = if index == 0 {
        0.0
    } else {
        soft(share.max(0.0) + 0.5)
    };
    let after = soft(share - 0.5);
    if share < 0.5 {
        (index as f32 - 1.0).max(0.0) + before
    } else {
        index as f32 + after
    }
}

impl Skin {
    /// `first` is the number of the first bone of the chain.
    pub fn of(joints: &[Point], first: usize, p: Point) -> Self {
        let along = along(joints, p);
        let bone = (along as usize).min(joints.len() - 1);
        Self {
            bones: [first + bone, first + (bone + 1).min(joints.len() - 1)],
            share: along - bone as f32,
        }
    }

    /// The one it follows most.
    pub fn main(self) -> usize {
        self.bones[usize::from(self.share > 0.5)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skin_goes_evenly_from_bone_to_bone() {
        let joints = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
        ];
        let at = |x: f32, y: f32| along(&joints, [x, y, 0.0]);
        assert_eq!((at(-5.0, 0.0), at(0.4, 0.1)), (0.0, 0.0));
        assert!((at(1.0, 0.0) - 0.5).abs() < 1e-5, "{}", at(1.0, 0.0));
        assert!((at(1.5, 0.0) - 1.0).abs() < 1e-5, "{}", at(1.5, 0.0));
        assert!((at(2.0, 1.0) - 2.5).abs() < 1e-5, "{}", at(2.0, 1.0));
        assert_eq!(at(2.0, 9.0), 3.0);
        // No jump anywhere on the way.
        let way: Vec<_> = (0..=400)
            .map(|k| k as f32 / 100.0)
            .map(|s| {
                if s < 2.0 {
                    at(s, 0.0)
                } else {
                    at(2.0, s - 2.0)
                }
            })
            .collect();
        assert!(
            way.windows(2)
                .all(|w| w[1] >= w[0] - 1e-6 && w[1] - w[0] < 0.03)
        );
        let skin = Skin::of(&joints, 7, [2.0, 9.0, 0.0]);
        assert_eq!((skin.bones, skin.share), ([10, 10], 0.0));
    }
}
