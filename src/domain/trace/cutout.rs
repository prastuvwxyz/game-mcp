//! A figure seen from the side, put together from pictures of its parts: each lies on a bone, and all moves of
//! `figure` move it.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{
    Fill, Shape, Spot, areas, fills, long,
    puppet::Picture,
    shapes,
    show::{Act, Leaf, Net, Show, bounds, places},
};
use crate::domain::{
    cores::each,
    effect::Drawn,
    figure::{
        Move,
        skeleton::{Bone, Danced, Hold, Joints, Limbs, Manner, Side, Skeleton, Thing, ends},
    },
};

/// The joints as in a recipe for `figure`, and a picture for each part. Places of joints are in any unit.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    #[serde(default)]
    manner: Manner,
    #[serde(default)]
    hold: Hold,
    joints: Joints,
    far_joints: Option<Limbs>,
    /// From the back to the front.
    pieces: Vec<Piece>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Piece {
    name: String,
    picture: Picture,
    /// The bone it moves with.
    on: Bone,
    #[serde(default = "near")]
    side: Side,
    /// Two places of the picture, counted from the corner of its crop: they come to `at`.
    pins: [Spot; 2],
    /// Two places of the figure. Without it the two joints of an arm, a leg or the weapon.
    at: Option<[Spot; 2]>,
    /// Its width, 1 as it is drawn; less than 0 mirrors it.
    #[serde(default = "one")]
    wide: f32,
    /// Its colours: 0.7 for an arm on the far side.
    #[serde(default = "one")]
    light: f32,
    /// Only what lies in this outline of the picture: the front of a scarf that goes around a neck.
    area: Option<Vec<Spot>>,
    /// Swings from the first place of `at`.
    #[serde(default)]
    hangs: bool,
    /// Goes along with the thigh, 0 to 1: a plate over it.
    follows: Option<f32>,
    /// Cloth or hair: held at the first place of `at`, free at the second.
    #[serde(default)]
    cloth: bool,
}

const fn near() -> Side {
    Side::Near
}

const fn one() -> f32 {
    1.0
}

/// Puts a picture on the figure: its own drawing is stretched already, so only turned and shifted.
#[derive(Debug, Clone, Copy)]
struct Lie {
    to: Spot,
    sin: f32,
    cos: f32,
}

impl Lie {
    fn apply(&self, [x, y]: Spot) -> Spot {
        [
            self.to[0] + x * self.cos - y * self.sin,
            self.to[1] + x * self.sin + y * self.cos,
        ]
    }
}

impl Recipe {
    pub fn read(text: &str) -> Result<Self> {
        let recipe: Self = serde_json::from_str(text).context("the recipe is not right")?;
        ensure!(
            (1..=60).contains(&recipe.pieces.len()),
            "a figure has 1 to 60 pieces"
        );
        for piece in &recipe.pieces {
            piece
                .check()
                .with_context(|| format!("piece {}", piece.name))?;
        }
        Ok(recipe)
    }

    /// The files it needs, beside the recipe.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.pieces.iter().map(|piece| piece.picture.file.as_str())
    }

    fn limbs(&self, side: Side) -> Limbs {
        let near = &self.joints;
        match (side, self.far_joints) {
            (Side::Far, Some(far)) => far,
            _ => Limbs {
                shoulder: near.shoulder,
                elbow: near.elbow,
                wrist: near.wrist,
                hip: near.hip,
                knee: near.knee,
                ankle: near.ankle,
            },
        }
    }
}

impl Piece {
    fn check(&self) -> Result<()> {
        let places = self.pins.iter().chain(self.at.iter().flatten());
        ensure!(
            places
                .chain(self.area.iter().flatten())
                .flatten()
                .all(|n| n.abs() <= 10_000.0),
            "a place is too far away"
        );
        ensure!(
            long(self.pins[0], self.pins[1]) > 1.0,
            "pins are two different places of the picture"
        );
        ensure!(self.side != Side::Both, "side is near or far");
        ensure!(
            [self.wide.abs(), self.light]
                .iter()
                .all(|n| (0.05..=5.0).contains(n)),
            "wide and light are from 0.05 to 5, and wide less than 0 to mirror"
        );
        ensure!(
            self.follows
                .is_none_or(|share| (0.0..=1.0).contains(&share)),
            "follows is from 0 to 1"
        );
        let ways = [self.hangs, self.cloth, self.follows.is_some()];
        ensure!(
            ways.iter().filter(|way| **way).count() < 2,
            "it hangs, or follows, or is cloth"
        );
        ensure!(
            self.area.as_ref().is_none_or(|area| area.len() > 2),
            "an area has at least 3 places"
        );
        Ok(())
    }

    /// Its shapes in the size of the figure, from the first pin; and how they lie on it.
    fn put(&self, traced: Vec<Shape>, at: [Spot; 2]) -> (Vec<Shape>, Lie) {
        let [a, b] = self.pins;
        let way = [(b[0] - a[0]) * self.wide, b[1] - a[1]];
        let goal = [at[1][0] - at[0][0], at[1][1] - at[0][1]];
        let size = goal[0].hypot(goal[1]) / way[0].hypot(way[1]);
        let scale = [size * self.wide, size];
        let (sin, cos) = (goal[1].atan2(goal[0]) - way[1].atan2(way[0])).sin_cos();
        let to = |at: Spot| [0, 1].map(|k| (at[k] - a[k]) * scale[k]);
        let shapes = traced
            .into_iter()
            .map(|shape| Shape {
                edges: shape
                    .edges
                    .into_iter()
                    .map(|edge| edge.into_iter().map(to).collect())
                    .collect(),
                fill: Fill {
                    middle: to(shape.fill.middle),
                    colour: shape.fill.colour.map(|n| n * self.light),
                    change: shape
                        .fill
                        .change
                        .map(|own| [0, 1].map(|k| own[k] / scale[k] * self.light)),
                    ends: shape.fill.ends.map(to),
                    range: shape.fill.range.map(|tint| tint.map(|n| n * self.light)),
                },
            })
            .collect();
        let lie = Lie {
            to: at[0],
            sin,
            cos,
        };
        (shapes, lie)
    }
}

/// So many places of its edge say how a part stands on the ground.
const AROUND: usize = 24;

/// The outermost places in all directions.
fn around(shapes: &[Shape], lie: &Lie) -> Vec<Spot> {
    let all: Vec<Spot> = places(shapes).map(|at| lie.apply(at)).collect();
    let mut found: Vec<Spot> = Vec::with_capacity(AROUND);
    for n in 0..AROUND {
        let (sin, cos) = (std::f32::consts::TAU * n as f32 / AROUND as f32).sin_cos();
        let far = |at: &Spot| at[0] * cos + at[1] * sin;
        if let Some(at) = all.iter().max_by(|a, b| far(a).total_cmp(&far(b)))
            && found.last() != Some(at)
            && found.first() != Some(at)
        {
            found.push(*at);
        }
    }
    found
}

/// What is ready to dance.
pub struct Figure {
    skeleton: Skeleton,
    lies: Vec<Lie>,
    leaves: Vec<Leaf>,
    blade: Option<(usize, [Spot; 2])>,
    tall: f32,
    foot: Spot,
}

/// Puts the figure together. `pictures` are the files of the recipe, by name.
pub fn cutout(recipe: &Recipe, pictures: &BTreeMap<String, Drawn>) -> Result<Figure> {
    let traced = each(recipe.pieces.len(), |n| {
        let piece = &recipe.pieces[n];
        let picture = pictures
            .get(&piece.picture.file)
            .with_context(|| format!("{} was not read", piece.picture.file))?;
        let (grid, mut labels) = areas(picture, &piece.picture.wish())?;
        if let Some(area) = &piece.area {
            grid.keep_inside(&mut labels, area);
        }
        let shapes = shapes(&grid, &labels, &fills(&grid, &labels));
        ensure!(!shapes.is_empty(), "nothing of the picture is left");
        Ok(shapes)
    });
    let (mut things, mut lies, mut leaves) = (Vec::new(), Vec::new(), Vec::new());
    let mut blade = None;
    for (n, (piece, traced)) in recipe.pieces.iter().zip(traced).enumerate() {
        let about = || format!("piece {}", piece.name);
        let traced = traced.with_context(about)?;
        let limbs = recipe.limbs(piece.side);
        let at = piece
            .at
            .or_else(|| ends(piece.on, &limbs, recipe.joints.weapon))
            .with_context(about)
            .context("say where its pins come to: \"at\": [[x, y], [x, y]]")?;
        ensure!(
            long(at[0], at[1]) > 1e-3,
            "piece {}: both places of `at` are the same",
            piece.name
        );
        let (shapes, lie) = piece.put(traced, at);
        if piece.on == Bone::Weapon {
            let size = long(at[0], at[1]);
            let way = {
                let [a, b] = piece.pins;
                let way = [(b[0] - a[0]) * piece.wide, b[1] - a[1]];
                let whole = way[0].hypot(way[1]);
                way.map(|n| n / whole * size)
            };
            blade = Some((n, [[0.0; 2], way]));
        }
        things.push(Thing {
            name: piece.name.clone(),
            on: piece.on,
            side: piece.side,
            outline: around(&shapes, &lie),
            hang: piece.hangs.then_some(at[0]),
            follows: piece.follows.map(|share| (at[0], share)),
            cloth: piece.cloth.then_some(at),
        });
        lies.push(lie);
        leaves.push(Leaf {
            name: piece.name.clone(),
            shapes,
            net: if piece.cloth { Net::Cloth } else { Net::Stiff },
        });
    }
    // From the head to the soles, without what it holds or wears loosely.
    let body = things.iter().filter(|thing| {
        thing.cloth.is_none() && !matches!(thing.on, Bone::Weapon | Bone::Hand | Bone::Forearm)
    });
    let [low, high] = bounds(body.flat_map(|thing| thing.outline.iter().copied()));
    let foot = [recipe.joints.hip[0], high[1]];
    let skeleton = Skeleton::new(
        recipe.joints,
        recipe.far_joints,
        recipe.manner,
        recipe.hold,
        things,
    )?;
    Ok(Figure {
        skeleton,
        lies,
        leaves,
        blade,
        tall: (high[1] - low[1]).max(1e-3),
        foot,
    })
}

impl Figure {
    /// Ready to be shown in these moves, each with so many moments; without a move as it is drawn.
    pub(super) fn show(self, wanted: &[(Option<Move>, usize)]) -> Shown {
        let acts = wanted
            .iter()
            .map(|(action, moments)| match action {
                Some(action) => {
                    let told = self.skeleton.told(*action);
                    Act {
                        name: action.name(),
                        seconds: told.seconds,
                        looped: told.looped,
                        moments: *moments,
                        lands: told.lands,
                        air: told.air,
                        ahead: self.skeleton.ahead(*action, *moments as u32),
                    }
                }
                None => Act {
                    name: "still".into(),
                    seconds: 0.0,
                    looped: true,
                    moments: 1,
                    lands: None,
                    air: None,
                    ahead: Vec::new(),
                },
            })
            .collect();
        Shown {
            wanted: wanted.to_vec(),
            acts,
            figure: self,
        }
    }

    pub fn live(self, height: u32) -> Result<(Drawn, super::show::Live)> {
        let wanted: Vec<_> = Move::all()
            .map(|action| (Some(action), self.skeleton.moments(action)))
            .collect();
        self.show(&wanted).with(|show| show.live(height))
    }

    pub fn sheet(
        self,
        action: Move,
        frames: Option<u32>,
        height: u32,
    ) -> Result<(Drawn, super::show::Sheet)> {
        let frames = frames.map_or_else(
            || self.skeleton.moments(action) / 2,
            |frames| frames as usize,
        );
        ensure!((2..=96).contains(&frames), "frames must be from 2 to 96");
        self.show(&[(Some(action), frames)])
            .with(|show| show.sheet(0, height))
    }

    /// Each piece alone, or without `alone` all of them, as the figure is drawn.
    pub fn still(self, alone: bool, height: u32) -> Result<(Drawn, super::show::Sheet)> {
        self.show(&[(None, 1)]).with(|show| {
            if alone {
                show.alone(height)
            } else {
                show.sheet(0, height)
            }
        })
    }
}

/// A figure with the moves it is shown in.
pub(super) struct Shown {
    figure: Figure,
    wanted: Vec<(Option<Move>, usize)>,
    acts: Vec<Act>,
}

impl Shown {
    fn with<T>(self, show: impl FnOnce(&Show) -> Result<T>) -> Result<T> {
        let Figure {
            skeleton,
            lies,
            leaves,
            blade,
            tall,
            foot,
        } = self.figure;
        let danced: Vec<Danced> = self
            .wanted
            .iter()
            .map(|(action, moments)| skeleton.dance(*action, *moments as u32))
            .collect();
        show(&Show {
            leaves,
            acts: self.acts,
            way: Box::new(|act, moment, leaf, at| {
                danced[act].place(moment, leaf, lies[leaf].apply(at))
            }),
            tall,
            foot,
            blade,
        })
    }
}
