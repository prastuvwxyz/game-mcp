//! Moves a traced picture: cut into parts along its own lines, what lies hidden behind a part filled in, and every
//! shape bent from its joint. No part is drawn anew, so the figure stays the one of the picture.

use std::{
    collections::{HashMap, VecDeque},
    f32::consts::TAU,
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use super::{
    FINE, Fill, Grid, NONE, Shape, Spot, Wish, areas, borders, bright, fills, long, paint, shapes,
};
use crate::domain::{
    cores::each,
    effect::Drawn,
    sheet::{self, MAX_SIDE},
};

/// One breath of a large figure.
const SECONDS: f32 = 3.2;
/// How far a part reaches on behind the one before it, in pixels of the picture.
const BEHIND: u16 = 48;

/// A picture and how it is cut. Places are those of the traced picture, in its own size.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub picture: Picture,
    /// From the back to the front.
    parts: Vec<Part>,
}

/// What to trace, as in `game-mcp trace`: places are those of the whole picture.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Picture {
    /// Beside the recipe.
    pub file: String,
    crop: Option<[u32; 4]>,
    #[serde(default = "detail")]
    detail: u32,
    #[serde(default)]
    without: Vec<[u32; 2]>,
    #[serde(default)]
    keep: Vec<[u32; 2]>,
}

const fn detail() -> u32 {
    6
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Motion {
    /// Goes where the part it is on goes.
    #[default]
    Still,
    /// A chest: rises and widens above its joint.
    Breathes,
    /// A leg, or an arm that leans on something: the joint moves, `foot` stays.
    Stands,
    /// A head: turns a little around its joint, later than the breath.
    Turns,
    /// An arm that hangs from its joint, and bends on the way down.
    Hangs,
    /// Cloth or hair: waves run down from its joint.
    Sways,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    name: String,
    /// The part that carries it.
    on: Option<String>,
    #[serde(default)]
    moves: Motion,
    joint: Option<Spot>,
    foot: Option<Spot>,
    /// How much it moves: 1 as it is.
    #[serde(default = "one")]
    loose: f32,
    /// Outlines around it, roughly: the cut follows the lines of the picture. The part without takes the rest.
    #[serde(default)]
    areas: Vec<Vec<Spot>>,
}

const fn one() -> f32 {
    1.0
}

impl Recipe {
    pub fn read(text: &str) -> Result<Self> {
        let recipe: Self = serde_json::from_str(text).context("the recipe is not right")?;
        ensure!(
            (1..=32).contains(&recipe.parts.len()),
            "a figure has 1 to 32 parts"
        );
        let rest = recipe.parts.iter().filter(|part| part.areas.is_empty());
        ensure!(
            rest.count() == 1,
            "one part has no areas: it takes what the others leave"
        );
        for (n, part) in recipe.parts.iter().enumerate() {
            recipe
                .check(n)
                .with_context(|| format!("part {}", part.name))?;
        }
        Ok(recipe)
    }

    fn check(&self, n: usize) -> Result<()> {
        let part = &self.parts[n];
        let same = self.parts.iter().filter(|other| other.name == part.name);
        ensure!(same.count() == 1, "two parts have this name");
        ensure!(
            part.moves == Motion::Still && part.on.is_none() || part.joint.is_some(),
            "it needs a joint: [x, y]"
        );
        ensure!(
            (part.moves == Motion::Stands) == part.foot.is_some(),
            "foot: [x, y] is the place that stays, for a part that stands"
        );
        if let (Some(joint), Some(foot)) = (part.joint, part.foot) {
            ensure!(long(joint, foot) > 1.0, "joint and foot are the same place");
        }
        ensure!(
            (0.0..=4.0).contains(&part.loose),
            "loose must be from 0 to 4"
        );
        let places = part.areas.iter().flatten().chain(&part.joint);
        ensure!(
            part.areas.iter().all(|area| area.len() > 2)
                && places
                    .chain(&part.foot)
                    .flatten()
                    .all(|n| n.abs() <= 10_000.0),
            "an area has at least 3 places in the picture"
        );
        let (mut at, mut steps) = (n, 0);
        while let Some(on) = &self.parts[at].on {
            at = self.find(on)?;
            steps += 1;
            ensure!(
                steps <= self.parts.len(),
                "the parts carry each other in a ring"
            );
        }
        Ok(())
    }

    fn find(&self, name: &str) -> Result<usize> {
        let found = self.parts.iter().position(|part| part.name == name);
        found.with_context(|| format!("there is no part {name} to be on"))
    }
}

/// How to show the frames.
#[derive(Debug, Serialize)]
pub struct Sheet {
    pub file: String,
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
}

/// A part with its shapes, ready to move.
struct Limb<'a> {
    part: &'a Part,
    on: Option<usize>,
    joint: Spot,
    /// How far it goes from its joint: up when it breathes, down when it sways, else any way.
    reach: f32,
    shapes: Vec<Shape>,
}

/// A figure that the game bends itself, as often as the screen is drawn: smoother than any sheet, and smaller.
#[derive(Debug, Serialize)]
pub struct Live {
    /// All parts, side by side.
    pub picture: String,
    /// Of the place the figure needs while it moves.
    pub width: u32,
    pub height: u32,
    /// The place that stands on the ground.
    pub foot: [u32; 2],
    pub seconds: f32,
    pub looped: bool,
    /// From the back to the front.
    pub parts: Vec<Piece>,
}

/// One part: a net of places over its picture, and where each of them goes.
#[derive(Debug, Serialize)]
pub struct Piece {
    pub name: String,
    /// Left, top, width, height in the picture.
    pub cut: [u32; 4],
    /// Where its upper left corner is in the figure that stands still.
    pub at: [f32; 2],
    /// Fields of the net, across and down.
    pub net: [u32; 2],
    /// For each moment, evenly over the move, how far each place of the net goes: x and y in tenths of a pixel,
    /// row by row.
    pub moves: Vec<Vec<i32>>,
}

/// So many moments are kept; between them the game goes on smoothly.
const MOMENTS: usize = 16;

/// The parts of a figure `height` pixels high in one picture, and how they move.
pub fn live(picture: &Drawn, recipe: &Recipe, height: u32) -> Result<(Drawn, Live)> {
    ensure!(
        (32..=2048).contains(&height),
        "height must be from 32 to 2048 pixels"
    );
    let limbs = limbs(picture, recipe)?;
    let [low, high] = bounds(limbs.iter().flat_map(|limb| &limb.shapes));
    let tall = high[1] - low[1];
    let scale = height as f32 / tall;
    let time = |n: usize| n as f32 / MOMENTS as f32;
    let poses = each(MOMENTS, |n| bounds(pose(&limbs, tall, time(n)).iter()));
    let [first, last] = poses.into_iter().fold([low, high], |[low, high], [a, b]| {
        [
            [0, 1].map(|k| low[k].min(a[k])),
            [0, 1].map(|k| high[k].max(b[k])),
        ]
    });
    let corner = first.map(|n| n - 2.0 / scale);
    // Each part with 2 clear pixels around it: the net bends the edge too.
    let frames: Vec<([f32; 2], [u32; 2])> = limbs
        .iter()
        .map(|limb| {
            let [low, high] = bounds(limb.shapes.iter());
            let from = low.map(|n| n - 2.0 / scale);
            let size = [0, 1].map(|k| ((high[k] - from[k]) * scale + 2.0).ceil() as u32);
            (from, size)
        })
        .collect();
    let sizes: Vec<[u32; 2]> = frames.iter().map(|(_, size)| *size).collect();
    let (places, whole) = sheet::pack(&sizes)?;
    let pictures = each(limbs.len(), |n| {
        paint(&limbs[n].shapes, frames[n].1, scale, frames[n].0)
    });
    let field = (height as f32 / 26.0).max(6.0);
    let parts = each(limbs.len(), |n| {
        let (from, size) = frames[n];
        let net = size.map(|side| ((side as f32 / field).ceil() as u32).max(1));
        let moves = (0..MOMENTS)
            .map(|moment| {
                (0..=net[1])
                    .flat_map(|y| (0..=net[0]).map(move |x| [x, y]))
                    .flat_map(|cross| {
                        let at = [0, 1].map(|k| {
                            from[k] + size[k] as f32 * cross[k] as f32 / net[k] as f32 / scale
                        });
                        let to = place(&limbs, n, at, tall, time(moment));
                        [0, 1].map(|k| ((to[k] - at[k]) * scale * 10.0).round() as i32)
                    })
                    .collect()
            })
            .collect();
        Piece {
            name: limbs[n].part.name.clone(),
            cut: [places[n][0], places[n][1], size[0], size[1]],
            at: [0, 1].map(|k| ((from[k] - corner[k]) * scale * 10.0).round() / 10.0),
            net,
            moves,
        }
    });
    let foot = foot(&limbs, [low, high]);
    let [width, tall] = [0, 1].map(|k| ((last[k] - corner[k]) * scale + 2.0).ceil() as u32);
    Ok((
        sheet::arrange(&pictures, &sizes, &places, whole),
        Live {
            picture: String::new(),
            width,
            height: tall,
            foot: [0, 1].map(|k| ((foot[k] - corner[k]) * scale).round() as u32),
            seconds: SECONDS,
            looped: true,
            parts,
        },
    ))
}

/// The place under the middle of the figure, on the ground.
fn foot(limbs: &[Limb], [low, high]: [Spot; 2]) -> Spot {
    let rest = limbs.iter().find(|limb| limb.part.areas.is_empty());
    let middle = rest
        .and_then(|limb| limb.part.joint)
        .map_or((low[0] + high[0]) / 2.0, |joint| joint[0]);
    [middle, high[1]]
}

fn limbs<'a>(picture: &Drawn, recipe: &'a Recipe) -> Result<Vec<Limb<'a>>> {
    let from = &recipe.picture;
    let wish = Wish {
        crop: from.crop,
        detail: from.detail,
        background: false,
        without: from.without.clone(),
        keep: from.keep.clone(),
    };
    let (grid, labels) = areas(picture, &wish)?;
    cut(&grid, &labels, recipe)
}

/// The figure breathes, `height` pixels high, in one sheet. Without `frames` each part stands alone in one.
pub fn puppet(
    picture: &Drawn,
    recipe: &Recipe,
    height: u32,
    frames: Option<u32>,
) -> Result<(Drawn, Sheet)> {
    ensure!(
        (32..=2048).contains(&height),
        "height must be from 32 to 2048 pixels"
    );
    ensure!(
        frames.is_none_or(|frames| (4..=96).contains(&frames)),
        "frames must be from 4 to 96"
    );
    let limbs = limbs(picture, recipe)?;
    let all = || limbs.iter().flat_map(|limb| &limb.shapes);
    let [low, high] = bounds(all());
    let tall = high[1] - low[1];
    let scale = height as f32 / tall;
    let poses: Vec<Vec<Shape>> = match frames {
        Some(frames) => each(frames as usize, |n| {
            pose(&limbs, tall, n as f32 / frames as f32)
        }),
        None => limbs.iter().map(|limb| limb.shapes.clone()).collect(),
    };
    let moves = frames.is_some();
    let frames = poses.len() as u32;
    let [first, last] = bounds(poses.iter().flatten());
    // 2 pixels keep the frames apart.
    let corner = first.map(|n| n - 2.0 / scale);
    let size = [0, 1].map(|k| ((last[k] - corner[k]) * scale + 2.0).ceil());
    ensure!(
        size.iter().all(|side| *side <= MAX_SIDE as f32),
        "one frame is too large; use a smaller height"
    );
    let size = size.map(|side| side as u32);
    let [columns, rows] = sheet::layout(frames, size)?;
    let pictures = each(poses.len(), |n| paint(&poses[n], size, scale, corner));
    let foot = foot(&limbs, [low, high]);
    Ok((
        sheet::join(&pictures, [columns, rows], size),
        Sheet {
            file: String::new(),
            columns,
            rows,
            frames,
            width: size[0],
            height: size[1],
            seconds: if moves { SECONDS } else { 0.0 },
            looped: moves,
            foot: [0, 1].map(|k| ((foot[k] - corner[k]) * scale).round() as u32),
        },
    ))
}

fn bounds<'a>(shapes: impl Iterator<Item = &'a Shape>) -> [Spot; 2] {
    let places = shapes.flat_map(|shape| shape.edges.iter().flatten());
    places.fold([[f32::MAX; 2], [f32::MIN; 2]], |[low, high], at| {
        [
            [0, 1].map(|k| low[k].min(at[k])),
            [0, 1].map(|k| high[k].max(at[k])),
        ]
    })
}

/// Gives every place of the picture to a part, and fills in what is hidden.
fn cut<'a>(grid: &Grid, labels: &[u32], recipe: &'a Recipe) -> Result<Vec<Limb<'a>>> {
    let mut owners = owners(grid, labels, &recipe.parts);
    let fills = fills(grid, labels);
    let thin = thin(grid, labels, &fills);
    let start = |label: usize| {
        let fill = fills.get(&(label as u32)).map(|(fill, _)| fill);
        let line = thin[label] && fill.is_some_and(|fill| bright(fill.colour) < 60.0);
        match (line, thin[label]) {
            (true, _) => Start::Never,
            (_, true) => Start::Late,
            _ => Start::Now,
        }
    };
    let starts: Vec<Start> = (0..thin.len()).map(start).collect();
    splinters(grid, labels, &mut owners);
    lines_forward(grid, labels, &mut owners, |label| {
        starts[label as usize] == Start::Never
    });
    let border = border(grid, labels);
    // How near the nearest part so far is to each place.
    let mut near = vec![u16::MAX; labels.len()];
    let shapes: Vec<Vec<Shape>> = (0..recipe.parts.len())
        .map(|n| {
            let own = fill_in(grid, labels, &owners, n as u8, &starts, &border, &mut near);
            shapes(grid, &own, &fills)
        })
        .collect();
    recipe
        .parts
        .iter()
        .zip(shapes)
        .map(|(part, shapes)| {
            ensure!(
                !shapes.is_empty(),
                "part {}: nothing of the picture is in its areas, or parts before it take all",
                part.name
            );
            let [low, high] = bounds(shapes.iter());
            let joint = part.joint.unwrap_or(low);
            let reach = match part.moves {
                Motion::Breathes => joint[1] - low[1],
                Motion::Sways => high[1] - joint[1],
                _ => {
                    let places = shapes.iter().flat_map(|shape| shape.edges.iter().flatten());
                    places.map(|at| long(*at, joint)).fold(0.0, f32::max)
                }
            };
            Ok(Limb {
                part,
                on: part.on.as_ref().map(|on| recipe.find(on)).transpose()?,
                joint,
                reach: reach.max(1.0),
                shapes,
            })
        })
        .collect()
}

/// The part of each place. An area that lies almost whole in one part goes there whole: so the cut follows the lines.
fn owners(grid: &Grid, labels: &[u32], parts: &[Part]) -> Vec<u8> {
    let rest = parts.iter().position(|part| part.areas.is_empty());
    let mut owners = vec![rest.unwrap_or(0) as u8; labels.len()];
    // The later ones lie in front.
    for (n, part) in parts.iter().enumerate() {
        for area in &part.areas {
            for y in 0..grid.tall {
                let level = (y as f32 + 0.5) / FINE as f32;
                let mut cuts: Vec<f32> = area
                    .iter()
                    .zip(area.iter().cycle().skip(1))
                    .filter(|(a, b)| (a[1] <= level) != (b[1] <= level))
                    .map(|(a, b)| a[0] + (b[0] - a[0]) * (level - a[1]) / (b[1] - a[1]))
                    .collect();
                cuts.sort_unstable_by(f32::total_cmp);
                for two in cuts.as_chunks::<2>().0 {
                    let [from, to] =
                        two.map(|x| ((x * FINE as f32).round().max(0.0) as usize).min(grid.wide));
                    owners[y * grid.wide + from..y * grid.wide + to].fill(n as u8);
                }
            }
        }
    }
    let mut shares: HashMap<u32, Vec<u32>> = HashMap::new();
    for (label, owner) in labels.iter().zip(&owners) {
        if *label != NONE {
            shares.entry(*label).or_insert_with(|| vec![0; parts.len()])[*owner as usize] += 1;
        }
    }
    let whole: HashMap<u32, u8> = shares
        .into_iter()
        .filter_map(|(label, shares)| {
            let all: u32 = shares.iter().sum();
            let (owner, most) = shares.iter().enumerate().max_by_key(|(_, share)| **share)?;
            (most * 5 >= all * 4).then_some((label, owner as u8))
        })
        .collect();
    for (label, owner) in labels.iter().zip(&mut owners) {
        if let Some(whole) = whole.get(label) {
            *owner = *whole;
        }
    }
    owners
}

/// What two outlines leave between them, or cut off, goes to the part it touches most: else a gap opens there.
fn splinters(grid: &Grid, labels: &[u32], owners: &mut [u8]) {
    let mut seen = vec![false; labels.len()];
    for start in 0..labels.len() {
        if labels[start] == NONE || seen[start] {
            continue;
        }
        seen[start] = true;
        let own = owners[start];
        let (mut piece, mut done) = (vec![start], 0);
        let (mut around, mut touches) = (0_usize, [0_usize; 256]);
        while done < piece.len() {
            for near in grid.around(piece[done]) {
                match near {
                    Some(near) if labels[near] != NONE && owners[near] == own => {
                        if !seen[near] {
                            seen[near] = true;
                            piece.push(near);
                        }
                    }
                    Some(near) if labels[near] != NONE => {
                        around += 1;
                        touches[owners[near] as usize] += 1;
                    }
                    _ => around += 1,
                }
            }
            done += 1;
        }
        let small = piece.len() < 24 * 24 * FINE * FINE;
        let narrow = piece.len() * 2 < around * 9 * FINE;
        let most = (0..256).max_by_key(|part| touches[*part]).unwrap_or(0);
        if (small || narrow) && touches[most] * 3 > around {
            for n in piece {
                owners[n] = most as u8;
            }
        }
    }
}

/// The dark line between two parts goes with the one in front: it is the edge of that one. As far as a line is thick,
/// from what is no line: the line of the part behind stays whole where the two meet.
fn lines_forward(grid: &Grid, labels: &[u32], owners: &mut [u8], line: impl Fn(u32) -> bool) {
    let mut last: Vec<usize> = (0..labels.len())
        .filter(|n| labels[*n] != NONE && !line(labels[*n]))
        .collect();
    // The part that has reached a place, counted from 1.
    let mut reached = vec![0_u8; labels.len()];
    for n in &last {
        reached[*n] = owners[*n] + 1;
    }
    for _ in 0..4 * FINE {
        let next: Vec<(usize, u8)> = last
            .iter()
            .flat_map(|n| {
                let from = reached[*n];
                let around = grid.around(*n).into_iter().flatten();
                around.map(move |near| (near, from))
            })
            .filter(|(near, from)| {
                labels[*near] != NONE && line(labels[*near]) && reached[*near] < *from
            })
            .collect();
        for (near, from) in &next {
            reached[*near] = reached[*near].max(*from);
        }
        last = next.into_iter().map(|(near, _)| near).collect();
    }
    for (owner, reached) in owners.iter_mut().zip(reached) {
        *owner = (*owner).max(reached.saturating_sub(1));
    }
}

/// Areas that are only a line.
fn thin(grid: &Grid, labels: &[u32], fills: &HashMap<u32, (Fill, u32)>) -> Vec<bool> {
    let count = fills.keys().max().map_or(0, |most| *most as usize + 1);
    let mut around = vec![0_u32; count];
    for (two, long) in borders(grid, labels) {
        for label in two {
            // The background has no number to count for.
            if let Some(around) = around.get_mut(label) {
                *around += long;
            }
        }
    }
    let size = |label: usize| fills.get(&(label as u32)).map_or(0, |(_, size)| *size);
    (0..count)
        .map(|label| size(label) * 2 < around[label] * 5 * FINE as u32)
        .collect()
}

/// Steps from each place to the background, up to `BEHIND` pixels.
fn border(grid: &Grid, labels: &[u32]) -> Vec<u16> {
    let mut steps: Vec<u16> = labels
        .iter()
        .map(|label| if *label == NONE { 0 } else { u16::MAX })
        .collect();
    let mut next: VecDeque<usize> = (0..labels.len()).filter(|n| steps[*n] == 0).collect();
    while let Some(n) = next.pop_front() {
        if steps[n] >= BEHIND * FINE as u16 {
            continue;
        }
        for near in grid.around(n).into_iter().flatten() {
            if steps[near] == u16::MAX {
                steps[near] = steps[n] + 1;
                next.push_back(near);
            }
        }
    }
    steps
}

/// Whether what is hidden is filled in from an area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Start {
    Now,
    /// A narrow lock of hair, a trim: only where nothing wider is near.
    Late,
    /// A dark line.
    Never,
}

/// The areas of one part, and on behind the parts before it: each hidden place gets the nearest area that is no line.
/// Beside the background it gets narrow, or a cloth that swings shows the end of what was filled in.
fn fill_in(
    grid: &Grid,
    labels: &[u32],
    owners: &[u8],
    part: u8,
    starts: &[Start],
    border: &[u16],
    before: &mut [u16],
) -> Vec<u32> {
    let shown = |n: usize| labels[n] != NONE && owners[n] == part;
    let hidden = |n: usize| labels[n] != NONE && owners[n] > part;
    let mut own: Vec<u32> = (0..labels.len())
        .map(|n| if shown(n) { labels[n] } else { NONE })
        .collect();
    let mut steps = vec![u16::MAX; labels.len()];
    let mut nearest = own.clone();
    let from = |start: Start| {
        (0..labels.len()).filter(move |n| shown(*n) && starts[labels[*n] as usize] == start)
    };
    let mut next: VecDeque<usize> = from(Start::Now).collect();
    for n in &next {
        steps[*n] = 0;
    }
    let mut later = true;
    let most = BEHIND * FINE as u16;
    let late = 8 * FINE as u16;
    loop {
        if later && next.front().is_none_or(|n| steps[*n] >= late) {
            later = false;
            for n in from(Start::Late) {
                if steps[n] > late {
                    (steps[n], nearest[n]) = (late, labels[n]);
                    next.push_front(n);
                }
            }
        }
        let Some(n) = next.pop_front() else {
            break;
        };
        if steps[n] >= most {
            continue;
        }
        for near in grid.around(n).into_iter().flatten() {
            if steps[near] == u16::MAX && (shown(near) || hidden(near)) {
                steps[near] = steps[n] + 1;
                nearest[near] = nearest[n];
                next.push_back(near);
                let narrow = border[near] < 16 * FINE as u16
                    && steps[near] > border[near] * 2 + 6 * FINE as u16;
                // Between two legs a cape is seen, not more of a leg.
                if hidden(near) && !narrow && steps[near] <= before[near] {
                    own[near] = nearest[near];
                }
            }
        }
    }
    for ((before, steps), own) in before.iter_mut().zip(steps).zip(&own) {
        if *own != NONE {
            *before = steps.min(*before);
        }
    }
    own
}

/// 0 to 1 and back: in faster than out.
fn breath(time: f32) -> f32 {
    let turn = TAU * time;
    (1.0 - (turn + 0.35 * turn.sin()).cos()) / 2.0
}

/// Where a place of a limb is at a moment of the breath, 0 to 1. `tall` is the figure.
fn place(limbs: &[Limb], n: usize, at: Spot, tall: f32, time: f32) -> Spot {
    let limb = &limbs[n];
    let (joint, loose) = (limb.joint, limb.part.loose);
    let shift = limb.on.map_or([0.0; 2], |on| {
        let moved = place(limbs, on, joint, tall, time);
        [moved[0] - joint[0], moved[1] - joint[1]]
    });
    let [x, y] = [at[0] - joint[0], at[1] - joint[1]];
    let turned = |degrees: f32| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        [
            joint[0] + x * cos - y * sin + shift[0],
            joint[1] + x * sin + y * cos + shift[1],
        ]
    };
    let moved = [at[0] + shift[0], at[1] + shift[1]];
    match limb.part.moves {
        Motion::Still => moved,
        Motion::Breathes => {
            let up = (-y / limb.reach).clamp(0.0, 1.2);
            let air = breath(time) * loose * up;
            [moved[0] + x * 0.016 * air, moved[1] - tall * 0.0095 * air]
        }
        Motion::Stands => {
            let foot = limb.part.foot.unwrap_or(joint);
            let way = [foot[0] - joint[0], foot[1] - joint[1]];
            let along = (x * way[0] + y * way[1]) / (way[0] * way[0] + way[1] * way[1]);
            let stays = along.clamp(0.0, 1.0);
            let share = 1.0 - stays * stays * (3.0 - 2.0 * stays);
            [at[0] + shift[0] * share, at[1] + shift[1] * share]
        }
        Motion::Turns => turned(0.9 * loose * (TAU * (time - 0.16)).sin()),
        Motion::Hangs => {
            let far = (x.hypot(y) / limb.reach).min(1.0);
            turned(1.5 * loose * (0.35 + 0.65 * far) * (TAU * (time - 0.2 - 0.1 * far)).sin())
        }
        Motion::Sways => {
            let far = (y / limb.reach).clamp(0.0, 1.0);
            let wave = (TAU * (time - 0.35 * far)).sin()
                + 0.35 * (TAU * (2.0 * time - 0.8 * far) + 1.0).sin();
            let wide = tall * loose * far.powf(1.4);
            [
                moved[0] + 0.017 * wide * wave,
                moved[1] - 0.004 * wide * (TAU * (time - 0.35 * far)).cos(),
            ]
        }
    }
}

/// All shapes at one moment, from the back to the front.
fn pose(limbs: &[Limb], tall: f32, time: f32) -> Vec<Shape> {
    let limb_shapes = |(n, limb): (usize, &Limb)| -> Vec<Shape> {
        let to = |at: Spot| place(limbs, n, at, tall, time);
        limb.shapes
            .iter()
            .map(|shape| {
                let edges = shape
                    .edges
                    .iter()
                    .map(|edge| edge.iter().map(|at| to(*at)).collect())
                    .collect();
                Shape {
                    edges,
                    fill: carried(&shape.fill, to),
                }
            })
            .collect()
    };
    limbs.iter().enumerate().flat_map(limb_shapes).collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A grey body on two legs' worth of ground, a red cape that shows on its right, and a head.
    fn picture() -> Drawn {
        let of = |x: u32, y: u32| match (x, y) {
            (45..75, 10..34) => [200, 160, 120, 255],
            (40..80, 34..150) => [90, 90, 110, 255],
            (80..100, 50..120) => [180, 30, 30, 255],
            _ => [0, 0, 0, 0],
        };
        Drawn {
            width: 140,
            height: 160,
            pixels: (0..140 * 160).flat_map(|n| of(n % 140, n / 140)).collect(),
        }
    }

    const RECIPE: &str = r#"{"picture": {"file": "a.png"}, "parts": [
        {"name": "cape", "on": "body", "moves": "sways", "joint": [70, 50], "areas": [[[80, 40], [110, 40], [110, 130], [80, 130]]]},
        {"name": "body", "moves": "breathes", "joint": [60, 100]},
        {"name": "head", "on": "body", "moves": "turns", "joint": [60, 34], "areas": [[[44, 5], [76, 5], [76, 33], [44, 33]]]}]}"#;

    fn cut_up(recipe: &Recipe) -> Vec<Limb<'_>> {
        let wish = Wish {
            crop: None,
            detail: 6,
            background: false,
            without: Vec::new(),
            keep: Vec::new(),
        };
        let (grid, labels) = areas(&picture(), &wish).unwrap();
        cut(&grid, &labels, recipe).unwrap()
    }

    #[test]
    fn a_part_goes_on_behind_the_one_before_it() {
        let recipe = Recipe::read(RECIPE).unwrap();
        let limbs = cut_up(&recipe);
        let [low, high] = bounds(limbs[0].shapes.iter());
        // 20 pixels of the cape are seen; behind the body there is more of it.
        assert!(low[0] < 70.0 && low[0] > 30.0, "{low:?}");
        assert!((high[0] - 100.0).abs() < 1.0, "{high:?}");
        // The body in front takes nothing of the cape.
        let [_, high] = bounds(limbs[1].shapes.iter());
        assert!((high[0] - 80.0).abs() < 1.5, "{high:?}");
    }

    #[test]
    fn what_two_outlines_leave_between_them_moves_with_its_neighbour() {
        // The body is outlined too, 4 pixels short of the cape; the head takes the rest.
        let text = RECIPE
            .replace(
                r#""joint": [60, 100]"#,
                r#""joint": [60, 100], "areas": [[[38, 33], [76, 33], [76, 152], [38, 152]]]"#,
            )
            .replace(r#", "areas": [[[44, 5], [76, 5], [76, 33], [44, 33]]]"#, "");
        let recipe = Recipe::read(&text).unwrap();
        let limbs = cut_up(&recipe);
        let [_, high] = bounds(limbs[2].shapes.iter());
        assert!(high[1] < 40.0, "{high:?}");
        let [_, high] = bounds(limbs[1].shapes.iter());
        assert!((high[0] - 80.0).abs() < 1.5, "{high:?}");
    }

    #[test]
    fn the_feet_stay_while_head_and_cape_move() {
        let recipe = Recipe::read(RECIPE).unwrap();
        let limbs = cut_up(&recipe);
        let far = |n: usize, at: Spot| {
            (0..24)
                .map(|time| long(place(&limbs, n, at, 140.0, time as f32 / 24.0), at))
                .fold(0.0, f32::max)
        };
        assert!(far(1, [60.0, 149.0]) < 1e-3);
        assert!(far(2, [60.0, 12.0]) > 1.0);
        assert!(far(0, [95.0, 118.0]) > 1.5);
        // The end of the breath is its beginning.
        let [a, b] = [0.0, 1.0].map(|time| place(&limbs, 0, [95.0, 118.0], 140.0, time));
        assert!(long(a, b) < 1e-3);
    }

    #[test]
    fn a_leg_that_stands_keeps_its_foot() {
        let stands = RECIPE.replace(
            r#""moves": "turns", "joint": [60, 34]"#,
            r#""moves": "stands", "joint": [60, 30], "foot": [60, 12]"#,
        );
        let recipe = Recipe::read(&stands).unwrap();
        let limbs = cut_up(&recipe);
        let moved = |at: Spot| long(place(&limbs, 2, at, 140.0, 0.45), at);
        assert!(moved([60.0, 11.0]) < 1e-3);
        assert!(moved([60.0, 30.0]) > 1.0);
    }

    #[test]
    fn a_sheet_has_a_frame_for_each_moment_or_each_part() {
        let recipe = Recipe::read(RECIPE).unwrap();
        let (drawn, sheet) = puppet(&picture(), &recipe, 100, Some(8)).unwrap();
        assert_eq!((sheet.frames, sheet.looped), (8, true));
        assert_eq!(drawn.width, sheet.columns * sheet.width);
        assert_eq!(drawn.height, sheet.rows * sheet.height);
        let (_, sheet) = puppet(&picture(), &recipe, 100, None).unwrap();
        assert_eq!((sheet.frames, sheet.looped), (3, false));
        assert!(puppet(&picture(), &recipe, 100, Some(1)).is_err());
        assert!(puppet(&picture(), &recipe, 9000, Some(8)).is_err());
    }

    #[test]
    fn a_wrong_recipe_says_what_is_wrong() {
        for (from, to, about) in [
            (
                r#""on": "body", "moves": "turns""#,
                r#""on": "neck", "moves": "turns""#,
                "no part neck",
            ),
            (
                r#""name": "body","#,
                r#""name": "body", "on": "head","#,
                "in a ring",
            ),
            (r#""name": "head""#, r#""name": "cape""#, "this name"),
            (
                r#""moves": "turns", "joint": [60, 34]"#,
                r#""moves": "turns""#,
                "needs a joint",
            ),
            (
                r#""moves": "turns""#,
                r#""moves": "stands""#,
                "the place that stays",
            ),
            (
                r#""joint": [60, 100]"#,
                r#""joint": [60, 100], "loose": 9"#,
                "loose must be",
            ),
            (
                r#""joint": [60, 100]"#,
                r#""joint": [60, 100], "areas": [[[0, 0], [9, 0], [9, 9]]]"#,
                "no areas",
            ),
        ] {
            assert!(RECIPE.contains(from), "{from}");
            let wrong = Recipe::read(&RECIPE.replace(from, to)).unwrap_err();
            assert!(format!("{wrong:#}").contains(about), "{about}: {wrong:#}");
        }
        let away = RECIPE.replace(
            "[[44, 5], [76, 5], [76, 33], [44, 33]]",
            "[[1, 1], [9, 1], [9, 9]]",
        );
        let wrong = puppet(&picture(), &Recipe::read(&away).unwrap(), 100, Some(8)).unwrap_err();
        assert!(format!("{wrong}").contains("part head"), "{wrong}");
    }
}
