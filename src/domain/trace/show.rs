//! Shows parts that move: as one sheet of frames, or as the parts themselves with the way of each, for a game that
//! bends them anew for every picture of the screen.

use anyhow::{Result, ensure};
use serde::Serialize;

use super::{Fill, Shape, Spot, paint};
use crate::domain::{
    cores::each,
    effect::Drawn,
    sheet::{self, MAX_SIDE},
};

/// A move, and what a game has to know of it.
#[derive(Debug, Clone, Serialize)]
pub struct Act {
    pub name: String,
    pub seconds: f32,
    pub looped: bool,
    /// So many moments are kept, evenly; between them the game goes on smoothly.
    pub moments: usize,
    /// The share of the move that is over when the blow lands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lands: Option<f32>,
    /// Of a jump: the shares at which it leaves the ground, is highest, and lands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub air: Option<[f32; 3]>,
    /// How many pixels a lunge has carried it ahead of its place, for each moment. Empty when it stays.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ahead: Vec<f32>,
}

/// One part in its own drawing.
pub(super) struct Leaf {
    pub name: String,
    pub shapes: Vec<Shape>,
    /// How it is bent.
    pub net: Net,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Net {
    /// Not at all: it only turns.
    Stiff,
    /// Along itself, from the top to the bottom.
    Cloth,
    /// Everywhere.
    Soft,
}

/// Where a place of a part is: act, moment, part, place in its own drawing.
pub(super) type Way<'a> = Box<dyn Fn(usize, usize, usize, Spot) -> Spot + Sync + 'a>;

pub(super) struct Show<'a> {
    pub leaves: Vec<Leaf>,
    pub acts: Vec<Act>,
    pub way: Way<'a>,
    /// The height of the figure, as it is drawn.
    pub tall: f32,
    /// The place that stands on the ground.
    pub foot: Spot,
    /// The part that strikes, with the place where it is held and its tip.
    pub blade: Option<(usize, [Spot; 2])>,
}

/// How to show the frames.
#[derive(Debug, Serialize)]
pub struct Sheet {
    pub file: String,
    #[serde(rename = "move", skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    pub columns: u32,
    pub rows: u32,
    pub frames: u32,
    /// Of one frame.
    pub width: u32,
    pub height: u32,
    pub seconds: f32,
    pub looped: bool,
    /// The place in every frame that stands on the ground.
    pub foot: [u32; 2],
    /// The frame in which the blow lands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lands: Option<u32>,
    /// Of a jump: the frames in which it leaves the ground, is highest, and lands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub air: Option<[u32; 3]>,
    /// For each frame, how many pixels a lunge has carried it ahead of its place.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ahead: Vec<i32>,
}

/// A figure that the game bends itself: smoother than any sheet, and smaller.
#[derive(Debug, Serialize)]
pub struct Live {
    /// All parts, side by side.
    pub picture: String,
    /// Of the place the figure needs while it moves.
    pub width: u32,
    pub height: u32,
    /// The place that stands on the ground.
    pub foot: [f32; 2],
    pub moves: Vec<Act>,
    /// From the back to the front.
    pub parts: Vec<Piece>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blade: Option<Blade>,
}

/// Where the blade is in its part, as shares of the width and the height of it.
#[derive(Debug, Serialize)]
pub struct Blade {
    pub part: usize,
    pub grip: [f32; 2],
    pub tip: [f32; 2],
}

/// One part: a net of places over its picture, and where each of them goes.
#[derive(Debug, Serialize)]
pub struct Piece {
    pub name: String,
    /// Left, top, width, height in the picture.
    pub cut: [u32; 4],
    /// Fields of the net, across and down.
    pub net: [u32; 2],
    /// For each move and each moment of it, where each place of the net is: x and y in tenths of a pixel, row by row.
    pub ways: Vec<Vec<Vec<i32>>>,
}

/// Around each picture stay so many clear pixels: they keep the frames apart, and the edge soft.
const CLEAR: f32 = 2.0;

pub(super) fn check(height: u32) -> Result<()> {
    ensure!(
        (32..=2048).contains(&height),
        "height must be from 32 to 2048 pixels"
    );
    Ok(())
}

pub(super) fn bounds(places: impl Iterator<Item = Spot>) -> [Spot; 2] {
    places.fold([[f32::MAX; 2], [f32::MIN; 2]], |[low, high], at| {
        [
            [0, 1].map(|k| low[k].min(at[k])),
            [0, 1].map(|k| high[k].max(at[k])),
        ]
    })
}

pub(super) fn places(shapes: &[Shape]) -> impl Iterator<Item = Spot> {
    shapes
        .iter()
        .flat_map(|shape| shape.edges.iter().flatten().copied())
}

impl Show<'_> {
    /// All shapes at one moment, from the back to the front.
    fn pose(&self, act: usize, moment: usize) -> Vec<Shape> {
        (0..self.leaves.len())
            .flat_map(|leaf| self.posed(act, moment, leaf))
            .collect()
    }

    fn posed(&self, act: usize, moment: usize, leaf: usize) -> Vec<Shape> {
        let to = |at: Spot| (self.way)(act, moment, leaf, at);
        self.leaves[leaf]
            .shapes
            .iter()
            .map(|shape| Shape {
                edges: shape
                    .edges
                    .iter()
                    .map(|edge| edge.iter().map(|at| to(*at)).collect())
                    .collect(),
                fill: carried(&shape.fill, to),
            })
            .collect()
    }

    /// Every moment of one move in one picture, `height` pixels high for the figure.
    pub fn sheet(&self, act: usize, height: u32) -> Result<(Drawn, Sheet)> {
        let own = &self.acts[act];
        let poses = each(own.moments, |n| self.pose(act, n));
        let (drawn, sheet) = self.lay_out(&poses, height)?;
        let last = if own.looped {
            own.moments
        } else {
            own.moments - 1
        };
        let frame = |share: f32| (share * last as f32).round() as u32;
        let scale = height as f32 / self.tall;
        Ok((
            drawn,
            Sheet {
                action: Some(own.name.clone()),
                seconds: own.seconds,
                looped: own.looped,
                lands: own.lands.map(frame),
                air: own.air.map(|all| all.map(frame)),
                ahead: own
                    .ahead
                    .iter()
                    .map(|far| (far * scale).round() as i32)
                    .collect(),
                ..sheet
            },
        ))
    }

    /// Each part alone, one in each frame.
    pub fn alone(&self, height: u32) -> Result<(Drawn, Sheet)> {
        let poses = each(self.leaves.len(), |leaf| self.posed(0, 0, leaf));
        self.lay_out(&poses, height)
    }

    fn lay_out(&self, poses: &[Vec<Shape>], height: u32) -> Result<(Drawn, Sheet)> {
        check(height)?;
        let scale = height as f32 / self.tall;
        let [first, last] = bounds(poses.iter().flat_map(|shapes| places(shapes)));
        let corner = first.map(|n| n - CLEAR / scale);
        let size = [0, 1].map(|k| ((last[k] - corner[k]) * scale + CLEAR).ceil());
        ensure!(
            size.iter().all(|side| *side <= MAX_SIDE as f32),
            "one frame is too large; use a smaller height"
        );
        let size = size.map(|side| side as u32);
        let frames = poses.len() as u32;
        let [columns, rows] = sheet::layout(frames, size)?;
        let pictures = each(poses.len(), |n| paint(&poses[n], size, scale, corner));
        Ok((
            sheet::join(&pictures, [columns, rows], size),
            Sheet {
                file: String::new(),
                action: None,
                columns,
                rows,
                frames,
                width: size[0],
                height: size[1],
                seconds: 0.0,
                looped: false,
                foot: [0, 1].map(|k| ((self.foot[k] - corner[k]) * scale).round() as u32),
                lands: None,
                air: None,
                ahead: Vec::new(),
            },
        ))
    }

    /// All parts in one picture, `height` pixels high for the figure, and the way of each in every move.
    pub fn live(&self, height: u32) -> Result<(Drawn, Live)> {
        check(height)?;
        let scale = height as f32 / self.tall;
        let fine = (height as f32 / 26.0).max(6.0);
        // Left upper corner in the drawing of the part, size in pixels, fields of the net.
        let frames: Vec<(Spot, [u32; 2], [u32; 2])> = self
            .leaves
            .iter()
            .map(|leaf| {
                let [low, high] = bounds(places(&leaf.shapes));
                let from = low.map(|n| n - CLEAR / scale);
                let size = [0, 1].map(|k| ((high[k] - from[k]) * scale + CLEAR).ceil() as u32);
                let net = match leaf.net {
                    Net::Stiff => [1, 1],
                    Net::Cloth => [2, 16],
                    Net::Soft => size.map(|side| ((side as f32 / fine).ceil() as u32).max(1)),
                };
                (from, size, net)
            })
            .collect();
        let sizes: Vec<[u32; 2]> = frames.iter().map(|(_, size, _)| *size).collect();
        let (spots, whole) = sheet::pack(&sizes)?;
        let pictures = each(self.leaves.len(), |n| {
            paint(&self.leaves[n].shapes, sizes[n], scale, frames[n].0)
        });
        let steps: Vec<(usize, usize)> = (0..self.acts.len())
            .flat_map(|act| (0..self.acts[act].moments).map(move |moment| (act, moment)))
            .collect();
        // For each moment and each part, where its net is.
        let nets: Vec<Vec<Vec<Spot>>> = each(steps.len(), |n| {
            let (act, moment) = steps[n];
            let net = |(leaf, (from, size, net)): (usize, &(Spot, [u32; 2], [u32; 2]))| {
                (0..=net[1])
                    .flat_map(|y| (0..=net[0]).map(move |x| [x, y]))
                    .map(|cross| {
                        let at = [0, 1].map(|k| {
                            from[k] + size[k] as f32 * cross[k] as f32 / net[k] as f32 / scale
                        });
                        (self.way)(act, moment, leaf, at)
                    })
                    .collect()
            };
            frames.iter().enumerate().map(net).collect()
        });
        let [first, last] = bounds(nets.iter().flatten().flatten().copied());
        let size = [0, 1].map(|k| ((last[k] - first[k]) * scale).ceil() as u32);
        let parts = self
            .leaves
            .iter()
            .enumerate()
            .map(|(leaf, own)| {
                let mut ways: Vec<Vec<Vec<i32>>> = vec![Vec::new(); self.acts.len()];
                for ((act, _), nets) in steps.iter().zip(&nets) {
                    let tenths = |at: &Spot| {
                        [0, 1].map(|k| ((at[k] - first[k]) * scale * 10.0).round() as i32)
                    };
                    ways[*act].push(nets[leaf].iter().flat_map(tenths).collect());
                }
                let ([left, top], [width, tall]) = (spots[leaf], sizes[leaf]);
                Piece {
                    name: own.name.clone(),
                    cut: [left, top, width, tall],
                    net: frames[leaf].2,
                    ways,
                }
            })
            .collect();
        let blade = self.blade.map(|(part, ends)| {
            let (from, size, _) = frames[part];
            let [grip, tip] =
                ends.map(|at| [0, 1].map(|k| (at[k] - from[k]) * scale / size[k] as f32));
            Blade { part, grip, tip }
        });
        let moves = self
            .acts
            .iter()
            .map(|act| Act {
                ahead: act.ahead.iter().map(|far| (far * scale).round()).collect(),
                ..act.clone()
            })
            .collect();
        Ok((
            sheet::arrange(&pictures, &sizes, &spots, whole),
            Live {
                picture: String::new(),
                width: size[0],
                height: size[1],
                foot: [0, 1].map(|k| ((self.foot[k] - first[k]) * scale).round()),
                moves,
                parts,
                blade,
            },
        ))
    }
}

/// The colours of a shape go with it, and turn with it.
fn carried(fill: &Fill, to: impl Fn(Spot) -> Spot) -> Fill {
    let middle = to(fill.middle);
    let beside = to([fill.middle[0] + 1.0, fill.middle[1]]);
    let (sin, cos) = (beside[1] - middle[1])
        .atan2(beside[0] - middle[0])
        .sin_cos();
    Fill {
        middle,
        change: fill
            .change
            .map(|[x, y]| [x * cos - y * sin, x * sin + y * cos]),
        ends: fill.ends.map(&to),
        ..*fill
    }
}
