//! A figure seen from the side, put together from pictures of its parts: each lies on a bone, and all moves of
//! `figure` move it.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{
    Fill, Shape, Spot, areas, fills,
    layers::{self, Layer, Under},
    long,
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
    /// One picture of the whole figure from the side, for pieces with `areas`.
    picture: Option<Picture>,
    /// The joints in that picture, when it stands another way in `joints`.
    drawn: Option<Joints>,
    /// From the back to the front.
    pieces: Vec<Piece>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Piece {
    name: String,
    /// A picture of its own.
    picture: Option<Picture>,
    /// Outlines around it in the one picture, roughly: the cut follows the lines. With none it takes what is left.
    areas: Option<Vec<Vec<Spot>>>,
    /// What is hidden behind the pieces in front.
    #[serde(default)]
    under: Vec<Under>,
    /// Joints that bend: a place, and how far around it this piece and the other one with this joint both go.
    #[serde(default)]
    round: Vec<[f32; 3]>,
    /// The same as another piece: a far leg.
    of: Option<String>,
    /// The bone it moves with.
    on: Bone,
    #[serde(default = "near")]
    side: Side,
    /// Two places of the picture, counted from the corner of its crop: they come to `at`.
    /// A piece of the one picture needs none.
    pins: Option<[Spot; 2]>,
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
        for (n, piece) in recipe.pieces.iter().enumerate() {
            let about = || format!("piece {}", piece.name);
            piece.check().with_context(about)?;
            recipe.source(n).with_context(about)?;
            ensure!(
                !piece.is_cut() || recipe.picture.is_some(),
                "piece {}: give the one \"picture\" of the whole figure beside \"joints\"",
                piece.name
            );
        }
        let rest = recipe
            .pieces
            .iter()
            .filter(|piece| piece.areas.as_ref().is_some_and(Vec::is_empty));
        ensure!(
            rest.count() == usize::from(recipe.picture.is_some()),
            "one piece of the picture has \"areas\": []: it takes what the others leave"
        );
        Ok(recipe)
    }

    /// The files it needs, beside the recipe.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        let own = self
            .pieces
            .iter()
            .filter_map(|piece| piece.picture.as_ref());
        own.chain(&self.picture)
            .map(|picture| picture.file.as_str())
    }

    /// The piece whose picture a piece shows: itself, or the one it is the same as.
    fn source(&self, n: usize) -> Result<usize> {
        let Some(name) = &self.pieces[n].of else {
            return Ok(n);
        };
        let other = self.pieces.iter().position(|piece| piece.name == *name);
        other
            .filter(|other| self.pieces[*other].of.is_none())
            .with_context(|| format!("of: no piece {name} with a picture"))
    }

    /// Where a piece of the one picture lies: two places there, and the same two of the figure.
    fn laid(&self, piece: &Piece, source: &Piece) -> Result<([Spot; 2], [Spot; 2])> {
        let drawn = self.drawn.unwrap_or(self.joints);
        let limbs = self.limbs(piece.side);
        let at = piece
            .at
            .or_else(|| ends(piece.on, &limbs, self.joints.weapon));
        if source.picture.is_some() {
            let pins = piece.pins.or(source.pins);
            return Ok((
                pins.context("say where it lies: \"pins\": [[x, y], [x, y]]")?,
                at.context("say where its pins come to: \"at\": [[x, y], [x, y]]")?,
            ));
        }
        // A far arm that is seen in the picture has its own joints there.
        let own = if piece.of.is_none() && self.drawn.is_none() {
            limbs
        } else {
            near_limbs(&drawn)
        };
        let pins = piece.pins.or(source.pins);
        if let (None, Some(pins), Some(at)) = (pins, ends(piece.on, &own, drawn.weapon), at) {
            return Ok((pins, at));
        }
        let [from, to] = [
            anchor(piece.on, &drawn, &own),
            anchor(piece.on, &self.joints, &limbs),
        ];
        let up = long(drawn.hip, drawn.waist).max(1.0);
        let pins = pins.unwrap_or([from, [from[0], from[1] - up]]);
        let moved = pins.map(|at| [at[0] + to[0] - from[0], at[1] + to[1] - from[1]]);
        Ok((pins, piece.at.unwrap_or(moved)))
    }

    fn limbs(&self, side: Side) -> Limbs {
        match (side, self.far_joints) {
            (Side::Far, Some(far)) => far,
            _ => near_limbs(&self.joints),
        }
    }
}

const fn near_limbs(near: &Joints) -> Limbs {
    Limbs {
        shoulder: near.shoulder,
        elbow: near.elbow,
        wrist: near.wrist,
        hip: near.hip,
        knee: near.knee,
        ankle: near.ankle,
    }
}

/// The joint a bone hangs on.
const fn anchor(bone: Bone, joints: &Joints, limbs: &Limbs) -> Spot {
    match bone {
        Bone::Pelvis => joints.hip,
        Bone::Chest => joints.waist,
        Bone::Head => joints.neck,
        Bone::UpperArm => limbs.shoulder,
        Bone::Forearm => limbs.elbow,
        Bone::Hand => limbs.wrist,
        Bone::Thigh => limbs.hip,
        Bone::Shin => limbs.knee,
        Bone::Foot => limbs.ankle,
        Bone::Weapon => match joints.weapon {
            Some([grip, _]) => grip,
            None => limbs.wrist,
        },
    }
}

impl Piece {
    fn layer(&self) -> Layer<'_> {
        Layer {
            areas: self.areas.as_deref(),
            under: &self.under,
            round: &self.round,
        }
    }

    fn check(&self) -> Result<()> {
        let places = self.pins.iter().flatten().chain(self.at.iter().flatten());
        let of = [self.picture.is_some(), self.of.is_some(), self.is_cut()];
        ensure!(
            of.iter().filter(|of| **of).count() == 1,
            "it has a picture of its own, or areas of the one picture, or is the same as another: one of them"
        );
        let hidden = self.under.iter().flat_map(|under| &under.points);
        ensure!(
            hidden
                .clone()
                .all(|dot| dot.at.iter().all(|n| n.abs() <= 10_000.0))
                && self
                    .under
                    .iter()
                    .all(|under| under.points.len() > 2 && (0.0..=100.0).contains(&under.line)),
            "under: an outline has at least 3 places, and a line is 0 to 100 wide"
        );
        ensure!(
            places
                .chain(self.area.iter().flatten())
                .flatten()
                .all(|n| n.abs() <= 10_000.0),
            "a place is too far away"
        );
        ensure!(
            self.pins.is_none_or(|[a, b]| long(a, b) > 1.0),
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
        ensure!(
            self.areas.iter().flatten().all(|area| area.len() > 2),
            "areas: each outline has at least 3 places"
        );
        ensure!(
            self.round.is_empty() || self.areas.is_some(),
            "round is for a piece with areas"
        );
        ensure!(
            self.round
                .iter()
                .all(|[.., far]| (1.0..=2000.0).contains(far)),
            "round is [x, y, how far], and how far is 1 to 2000"
        );
        Ok(())
    }

    /// Whether it comes out of the one picture.
    fn is_cut(&self) -> bool {
        self.areas.is_some() || !self.under.is_empty()
    }

    /// Its shapes in the size of the figure, from the first pin; and how they lie on it.
    fn put(&self, traced: Vec<Shape>, [a, b]: [Spot; 2], at: [Spot; 2]) -> (Vec<Shape>, Lie) {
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
    let read = |picture: &Picture| {
        let drawn = pictures
            .get(&picture.file)
            .with_context(|| format!("{} was not read", picture.file))?;
        areas(drawn, &picture.wish())
    };
    let whole = match &recipe.picture {
        Some(picture) => {
            let (grid, labels) = read(picture)?;
            for piece in &recipe.pieces {
                for under in &piece.under {
                    ensure!(
                        under.is_seen(&grid, &labels),
                        "piece {}: like {:?} is not on the figure: give a place that has the colour",
                        piece.name,
                        under.like
                    );
                }
            }
            let layers: Vec<Layer> = recipe.pieces.iter().map(Piece::layer).collect();
            layers::cut(&grid, &labels, &layers)
        }
        None => vec![Vec::new(); recipe.pieces.len()],
    };
    let traced = each(recipe.pieces.len(), |n| {
        let piece = &recipe.pieces[recipe.source(n)?];
        let Some(picture) = &piece.picture else {
            let shapes = whole[recipe.source(n)?].clone();
            ensure!(
                !shapes.is_empty(),
                "nothing of the picture is in its areas, or pieces before it take all"
            );
            return Ok(shapes);
        };
        let (grid, mut labels) = read(picture)?;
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
        let source = &recipe.pieces[recipe.source(n)?];
        let (pins, at) = recipe.laid(piece, source).with_context(about)?;
        ensure!(
            long(at[0], at[1]) > 1e-3,
            "piece {}: both places of `at` are the same",
            piece.name
        );
        let (shapes, lie) = piece.put(traced, pins, at);
        if piece.on == Bone::Weapon {
            let size = long(at[0], at[1]);
            let way = {
                let [a, b] = pins;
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
