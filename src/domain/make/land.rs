//! The shape of a terrain: hills, steps with cliffs, flat places and paths, as heights on a net of points.

use std::{array, collections::BTreeMap, thread};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use super::vector::Point;
use crate::domain::{
    effect::colour,
    random::{mix, share},
};

/// Points in the net of the whole terrain, on one side.
const MOST: usize = 1025;
/// A corner of the net may move this far to lie on a rim or the side of a path, as a share of a cell. With less than
/// a quarter no triangle can turn over.
const SLIDE: f32 = 0.24;
/// Heights in metres; with more the steps between two numbers in the file would be seen.
const HIGHEST: f32 = 1000.0;
/// The lowest step stands this far above the water, or the sea would flicker in it.
const SHORE: f32 = 1.0;
/// How far below the water the land ends around an island.
const SEA: f32 = 6.0;
/// How much of the hills is left on the steps, so they are not flat like a table.
const REST: f32 = 0.15;
/// What a person can still walk up: 45 degrees.
const WALKED: f32 = 0.7;
/// The depth of water a person can still walk through.
const WADED: f32 = 0.6;

/// A path matters to the land up to this many times half its width.
const REACH: f32 = 2.6;

type Place = [f32; 2];

/// Lengths are in metres. The middle is at 0, 0; x is to the right, z to the front, y is up.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Land {
    /// The whole terrain, on one side.
    pub size: f32,
    /// One tile, on one side.
    #[serde(default = "tile")]
    pub tile: f32,
    /// The distance between two corners of the ground. Smaller is smoother and heavier.
    #[serde(default = "cell")]
    pub cell: f32,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub hills: Hills,
    pub steps: Option<Steps>,
    /// The height of the water.
    pub water: Option<f32>,
    /// The land goes down into the water in this distance from the border.
    pub island: Option<f32>,
    #[serde(default)]
    pub mounds: Vec<Mound>,
    #[serde(default)]
    pub flats: Vec<Flat>,
    #[serde(default)]
    pub paths: Vec<Path>,
    /// Above this height lies snow.
    pub snow: Option<f32>,
    /// Facets everywhere, not only on cliffs.
    #[serde(default)]
    pub flat: bool,
    /// Other colours for grass, cliff, sand, path, snow, shallow and deep.
    #[serde(default)]
    pub colours: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Hills {
    /// From one hill to the next.
    pub size: f32,
    pub height: f32,
}

impl Default for Hills {
    fn default() -> Self {
        Self {
            size: 90.0,
            height: 12.0,
        }
    }
}

/// The land rises in steps with cliffs between them.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Steps {
    pub height: f32,
    /// How much of the rims is a slope to walk up instead of a cliff, 0 to 1.
    #[serde(default = "open")]
    pub open: f32,
}

/// A hill, or a hole when `height` is below 0.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mound {
    pub at: Place,
    pub radius: f32,
    pub height: f32,
}

/// Level ground, for a village, an arena, the start.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flat {
    pub name: String,
    pub at: Place,
    pub radius: f32,
    /// By default as high as the land is there.
    pub height: Option<f32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Path {
    pub through: Vec<Place>,
    #[serde(default = "width")]
    pub width: f32,
}

fn tile() -> f32 {
    64.0
}
fn cell() -> f32 {
    2.0
}
fn open() -> f32 {
    0.3
}
fn width() -> f32 {
    4.0
}

/// What the ground is made of. The numbers are written in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Grass,
    Cliff,
    Sand,
    Path,
    Snow,
}

impl Kind {
    pub const ALL: [Self; 5] = [Self::Grass, Self::Cliff, Self::Sand, Self::Path, Self::Snow];
}

pub struct Colours {
    pub ground: [[u8; 3]; 5],
    pub shallow: [u8; 3],
    pub deep: [u8; 3],
}

/// The finished ground. Whoever stands on it reads the same numbers as the mesh is made of.
pub struct Ground {
    /// Cells on one side.
    pub cells: usize,
    pub cell: f32,
    pub low: f32,
    pub high: f32,
    /// For each point: its height between `low` and `high`, and how far it moved to the side.
    pub heights: Vec<u16>,
    pub moved: Vec<[i8; 2]>,
    /// For each cell: is it cut from its first corner to its last, or across?
    pub straight: Vec<bool>,
    /// For each cell its two triangles.
    pub kinds: Vec<[Kind; 2]>,
}

/// A path as points close together, each with its height.
struct Way {
    stretches: Vec<Stretch>,
    half: f32,
}

/// A short part of a path, so far ones are passed over.
struct Stretch {
    /// The lowest and highest x and z that it matters to.
    low: Place,
    high: Place,
    points: Vec<(Place, f32)>,
}

struct Shape<'a> {
    land: &'a Land,
    flats: Vec<(&'a Flat, f32)>,
    ways: Vec<Way>,
}

impl Land {
    pub fn read(text: &str) -> Result<Self> {
        let land: Self = serde_json::from_str(text).context("the recipe is not right")?;
        land.check()?;
        Ok(land)
    }

    fn check(&self) -> Result<()> {
        let whole = |n: f32| (n - n.round()).abs() < 1e-3;
        ensure!(
            (0.25..=50.0).contains(&self.cell),
            "cell must be from 0.25 to 50"
        );
        let (cells, tiles) = (self.tile / self.cell, self.size / self.tile);
        ensure!(
            whole(cells / 2.0) && (2.0..=128.0).contains(&cells),
            "a tile must be 2 to 128 cells wide, an even number, not {cells}"
        );
        ensure!(
            whole(tiles / 2.0) && tiles >= 2.0,
            "size must be an even number of tiles, not {tiles}: the middle is where four of them meet"
        );
        ensure!(
            self.size / self.cell < MOST as f32,
            "at most {} cells on a side: make `cell` larger or `size` smaller",
            MOST - 1
        );
        ensure!(
            self.hills.size > 0.0 && (0.0..=HIGHEST).contains(&self.hills.height),
            "hills need a size above 0 and a height from 0 to {HIGHEST}"
        );
        if let Some(steps) = &self.steps {
            ensure!(steps.height > 0.0, "the height of steps must be above 0");
            ensure!(
                (0.0..=1.0).contains(&steps.open),
                "open must be from 0 to 1"
            );
        }
        ensure!(
            self.island
                .is_none_or(|far| far > 0.0 && far <= self.size / 2.0),
            "island must be above 0 and at most half of the size"
        );
        ensure!(
            self.island.is_none() || self.water.is_some(),
            "an island needs `water`"
        );
        let heights = [
            self.water,
            self.snow,
            self.steps.as_ref().map(|it| it.height),
        ]
        .into_iter()
        .chain(self.mounds.iter().map(|mound| Some(mound.height)))
        .chain(self.flats.iter().map(|flat| flat.height));
        if let Some(height) = heights.flatten().find(|n| n.abs() > HIGHEST) {
            anyhow::bail!("a height of {height} is too much: at most {HIGHEST}, up or down");
        }
        let inside = |p: &Place| p.iter().all(|n| n.abs() <= self.size / 2.0);
        for mound in &self.mounds {
            ensure!(mound.radius > 0.0, "the radius of a mound must be above 0");
        }
        for flat in &self.flats {
            ensure!(
                flat.radius > 0.0 && inside(&flat.at),
                "{} needs a radius above 0 and a place on the terrain",
                flat.name
            );
        }
        for path in &self.paths {
            ensure!(path.through.len() >= 2, "a path needs at least two places");
            ensure!(path.through.iter().all(inside), "a path leaves the terrain");
            ensure!(
                path.width >= self.cell,
                "a path of {} m is narrower than a cell and would be torn: at least {}",
                path.width,
                self.cell
            );
        }
        self.colours().map(|_| ())
    }

    pub fn colours(&self) -> Result<Colours> {
        const NAMES: [(&str, &str); 7] = [
            ("grass", "#8cc152"),
            ("cliff", "#a79a94"),
            ("sand", "#ecd59a"),
            ("path", "#cfa470"),
            ("snow", "#f4f8ff"),
            ("shallow", "#5fd0cf"),
            ("deep", "#1f6fa8"),
        ];
        if let Some(name) = self
            .colours
            .keys()
            .find(|name| NAMES.iter().all(|(known, _)| known != name))
        {
            let known: Vec<_> = NAMES.iter().map(|(name, _)| *name).collect();
            anyhow::bail!("there is no colour {name}; there are {}", known.join(", "));
        }
        let all = NAMES
            .iter()
            .map(|(name, usual)| colour(self.colours.get(*name).map_or(usual, |it| it.as_str())))
            .collect::<Result<Vec<_>>>()?;
        Ok(Colours {
            ground: array::from_fn(|i| all[i]),
            shallow: all[5],
            deep: all[6],
        })
    }

    pub fn ground(&self) -> Ground {
        let shape = Shape::new(self);
        let cells = (self.size / self.cell).round() as usize;
        let tile = (self.tile / self.cell).round() as usize;
        let row = cells + 1;
        let place = |i: usize| [i % row, i / row].map(|n| n as f32 * self.cell - self.size / 2.0);
        // Moved first and rounded, then the height there: so the file and the mesh know the same place.
        let points = each(row * row, |i| {
            let [x, z] = place(i);
            // The sides of a tile stay straight, or one with fewer corners would not fit beside it.
            let edge = [i % row, i / row].map(|n| n % tile == 0);
            let to = shape.slide([x, z]);
            let moved: [i8; 2] = array::from_fn(|k| {
                if edge[k] {
                    0
                } else {
                    let most = SLIDE * self.cell;
                    (to[k].clamp(-most, most) / self.cell * 4.0 * 127.0).round() as i8
                }
            });
            let at = [x + slid(moved[0], self.cell), z + slid(moved[1], self.cell)];
            (moved, shape.height(at))
        });
        let low = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let high = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        let high = high.max(low + 1e-3);
        let mut ground = Ground {
            cells,
            cell: self.cell,
            low,
            high,
            heights: points
                .iter()
                .map(|(_, y)| ((y - low) / (high - low) * 65535.0).round() as u16)
                .collect(),
            moved: points.iter().map(|(moved, _)| *moved).collect(),
            straight: Vec::new(),
            kinds: Vec::new(),
        };
        ground.straight = each(cells * cells, |i| {
            let corners = ground.corners(i % cells, i / cells, 1);
            shape
                .along(corners.map(|i| ground.point(i)))
                .unwrap_or_else(|| ground.bends_less(corners))
        });
        ground.kinds = each(cells * cells, |i| {
            ground.split(i % cells, i / cells, 1).map(|corners| {
                let at = corners.map(|i| ground.point(i));
                let up = up(at);
                let middle: Point = array::from_fn(|k| (at[0][k] + at[1][k] + at[2][k]) / 3.0);
                shape.kind(middle, up)
            })
        });
        ground
    }
}

/// How far a point moved, in metres.
fn slid(moved: i8, cell: f32) -> f32 {
    f32::from(moved) / 127.0 * cell / 4.0
}

/// How much a triangle looks up: 1 is level.
fn up([a, b, c]: [Point; 3]) -> f32 {
    super::vector::unit(super::vector::cross(super::minus(b, a), super::minus(c, a)))[1]
}

/// The same work for each number, on all cores.
fn each<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let workers = thread::available_parallelism().map_or(1, |n| n.get());
    let share = count.div_ceil(workers).max(1);
    let work = &work;
    thread::scope(|scope| {
        let parts: Vec<_> = (0..count)
            .step_by(share)
            .map(|from| {
                scope.spawn(move || {
                    (from..(from + share).min(count))
                        .map(work)
                        .collect::<Vec<T>>()
                })
            })
            .collect();
        parts
            .into_iter()
            .flat_map(|part| part.join().expect("a worker does not panic"))
            .collect()
    })
}

impl Ground {
    /// A point by its number in the net.
    pub fn point(&self, i: usize) -> Point {
        let row = self.cells + 1;
        let half = self.cells as f32 * self.cell / 2.0;
        let [x, z] = [(i % row, 0), (i / row, 1)]
            .map(|(n, k)| n as f32 * self.cell - half + slid(self.moved[i][k], self.cell));
        let y = self.low + f32::from(self.heights[i]) / 65535.0 * (self.high - self.low);
        [x, y, z]
    }

    fn corners(&self, x: usize, z: usize, wide: usize) -> [usize; 4] {
        let row = self.cells + 1;
        let a = z * row + x;
        [a, a + wide, a + wide * row, a + wide * row + wide]
    }

    /// Cut where the ground bends least, or rims would look like a saw.
    fn bends_less(&self, [a, b, c, d]: [usize; 4]) -> bool {
        let apart = |p: usize, q: usize| self.heights[p].abs_diff(self.heights[q]);
        apart(a, d) <= apart(b, c)
    }

    /// The two triangles of a square of `wide` cells.
    pub fn split(&self, x: usize, z: usize, wide: usize) -> [[usize; 3]; 2] {
        let corners = self.corners(x, z, wide);
        let [a, b, c, d] = corners;
        let straight = if wide == 1 {
            self.straight[z * self.cells + x]
        } else {
            self.bends_less(corners)
        };
        if straight {
            [[a, c, d], [a, d, b]]
        } else {
            [[a, c, b], [b, c, d]]
        }
    }

    /// The height at a place, on the triangle that is drawn there.
    pub fn height(&self, [x, z]: Place) -> Option<f32> {
        let half = self.cells as f32 * self.cell / 2.0;
        let cell = |n: f32| ((n + half) / self.cell).floor() as isize;
        // Corners move, so the triangle may belong to the cell beside.
        (0..9).find_map(|i| {
            let i = (i + 4) % 9;
            let (x0, z0) = (cell(x) + i % 3 - 1, cell(z) + i / 3 - 1);
            let inside = |n: isize| (0..self.cells as isize).contains(&n);
            if !inside(x0) || !inside(z0) {
                return None;
            }
            self.split(x0 as usize, z0 as usize, 1)
                .iter()
                .find_map(|t| {
                    let [a, b, c] = t.map(|i| self.point(i));
                    let area =
                        |p: Point, q: Point| (p[0] - x) * (q[2] - z) - (p[2] - z) * (q[0] - x);
                    let parts = [area(b, c), area(c, a), area(a, b)];
                    let all: f32 = parts.iter().sum();
                    let shares = parts.map(|n| n / all);
                    shares
                        .iter()
                        .all(|n| *n >= -1e-4)
                        .then(|| shares[0] * a[1] + shares[1] * b[1] + shares[2] * c[1])
                })
        })
    }

    /// The flat places that lie under water.
    pub fn flooded<'a>(&self, land: &'a Land) -> Vec<&'a str> {
        let under = |flat: &&Flat| land.water > self.height(flat.at);
        land.flats
            .iter()
            .filter(|flat| land.water.is_some() && under(flat))
            .map(|flat| flat.name.as_str())
            .collect()
    }

    /// The flat places that nobody can walk to from the first one.
    pub fn cut_off<'a>(&self, land: &'a Land) -> Vec<&'a str> {
        let Some(first) = land.flats.first() else {
            return Vec::new();
        };
        let cells = self.cells;
        let deep = land.water.map_or(f32::NEG_INFINITY, |water| water - WADED);
        let walked: Vec<bool> = each(cells * cells, |i| {
            self.split(i % cells, i / cells, 1).iter().all(|t| {
                let at = t.map(|i| self.point(i));
                up(at) >= WALKED && at.iter().all(|p| p[1] > deep)
            })
        });
        let near = |flat: &Flat| {
            let [x, z] = flat
                .at
                .map(|n| (((n + land.size / 2.0) / self.cell) as usize).min(cells - 1));
            z * cells + x
        };
        let mut seen = vec![false; cells * cells];
        let mut open = vec![near(first)];
        seen[near(first)] = true;
        while let Some(i) = open.pop() {
            let (x, z) = (i % cells, i / cells);
            let beside = [
                (x > 0).then(|| i - 1),
                (x + 1 < cells).then(|| i + 1),
                (z > 0).then(|| i - cells),
                (z + 1 < cells).then(|| i + cells),
            ];
            for next in beside.into_iter().flatten() {
                if walked[next] && !seen[next] {
                    seen[next] = true;
                    open.push(next);
                }
            }
        }
        land.flats
            .iter()
            .filter(|flat| !seen[near(flat)])
            .map(|flat| flat.name.as_str())
            .collect()
    }
}

impl<'a> Shape<'a> {
    fn new(land: &'a Land) -> Self {
        let mut shape = Self {
            land,
            flats: Vec::new(),
            ways: Vec::new(),
        };
        let heights: Vec<_> = land
            .flats
            .iter()
            .map(|flat| (flat, flat.height.unwrap_or_else(|| shape.stepped(flat.at))))
            .collect();
        shape.flats = heights;
        // A loop: a path may begin on one before it, and has to be as high as that one there.
        for path in &land.paths {
            let way = shape.way(path);
            shape.ways.push(way);
        }
        shape
    }

    /// A path keeps to the land, but goes up a cliff as a ramp.
    fn way(&self, path: &Path) -> Way {
        let step = self.land.cell / 2.0;
        let places = curve(&path.through, step);
        let floor = self
            .land
            .water
            .map_or(f32::NEG_INFINITY, |water| water + 0.4);
        let mut heights: Vec<_> = places.iter().map(|p| self.height(*p).max(floor)).collect();
        // Softer and softer until it can be walked; both ends stay where they are.
        const STEEP: f32 = 0.4;
        for _ in 0..4000 {
            let steepest = heights
                .windows(2)
                .map(|two| (two[1] - two[0]).abs())
                .fold(0.0, f32::max);
            if steepest <= STEEP * step {
                break;
            }
            heights = (0..heights.len())
                .map(|i| match i {
                    0 => heights[0],
                    i if i == heights.len() - 1 => heights[i],
                    i => (heights[i - 1] + heights[i] * 2.0 + heights[i + 1]) / 4.0,
                })
                .collect();
        }
        let points: Vec<_> = places.into_iter().zip(heights).collect();
        let half = path.width / 2.0;
        // Each stretch begins with the last point of the one before.
        let stretches = (0..points.len() - 1)
            .step_by(16)
            .map(|from| {
                let part = points[from..(from + 17).min(points.len())].to_vec();
                let edge = |pick: fn(f32, f32) -> f32, from: f32, more: f32| -> Place {
                    array::from_fn(|k| part.iter().map(|(p, _)| p[k]).fold(from, pick) + more)
                };
                let reach = half * REACH;
                Stretch {
                    low: edge(f32::min, f32::INFINITY, -reach),
                    high: edge(f32::max, f32::NEG_INFINITY, reach),
                    points: part,
                }
            })
            .collect();
        Way { stretches, half }
    }

    fn noise(&self, p: Place, size: f32, layer: u64) -> f32 {
        noise(self.land.seed, p, size, layer)
    }

    /// Hills, mounds and the shore, before anything is made level.
    fn soft(&self, p: Place) -> f32 {
        let hills = &self.land.hills;
        let mut height = 0.0;
        for layer in 0..4 {
            let part = 0.5f32.powi(layer);
            // Each layer half the size and less than half the height: rough ground costs triangles and says nothing.
            height +=
                self.noise(p, hills.size * part, layer as u64) * hills.height * 0.4f32.powi(layer);
        }
        height *= 0.62;
        for mound in &self.land.mounds {
            let far = apart(p, mound.at) / mound.radius;
            height += mound.height * smooth((1.0 - far).clamp(0.0, 1.0));
        }
        if let (Some(width), Some(water)) = (self.land.island, self.land.water) {
            // Between a circle and a square, with bays.
            let round = (p[0].powi(4) + p[1].powi(4)).powf(0.25);
            let bays = (self.noise(p, width * 1.4, 9) - 0.5) * width * 0.9;
            let inside = ((self.land.size / 2.0 - round + bays) / width).clamp(0.0, 1.0);
            let sea = water - SEA;
            height = sea + (height.max(water + SHORE) - sea) * smooth(inside);
        }
        height
    }

    /// Where a place is between two steps: the number of the step, and how far the middle of the rim is.
    fn rim(&self, p: Place, steps: &Steps) -> (f32, f32) {
        let base = self.land.water.map_or(0.0, |water| water + SHORE);
        let at = |p: Place| (self.soft(p) - base) / steps.height;
        let (u, slope) = (at(p), self.slope(p, at));
        let whole = u.floor();
        (whole, (u - whole - 0.5) / apart(slope, [0.0; 2]).max(1e-4))
    }

    fn slope(&self, p: Place, of: impl Fn(Place) -> f32) -> Place {
        let d = self.land.cell / 4.0;
        [
            (of([p[0] + d, p[1]]) - of([p[0] - d, p[1]])) / (2.0 * d),
            (of([p[0], p[1] + d]) - of([p[0], p[1] - d])) / (2.0 * d),
        ]
    }

    /// 0 where the rim is a cliff, 1 where it is a slope.
    fn opened(&self, p: Place, steps: &Steps) -> f32 {
        if steps.open <= 0.0 {
            return 0.0;
        }
        let noise = self.noise(p, 45.0, 17);
        smooth(((0.25 + 0.5 * steps.open - noise) / 0.08 + 0.5).clamp(0.0, 1.0))
    }

    fn stepped(&self, p: Place) -> f32 {
        let Some(steps) = &self.land.steps else {
            return self.soft(p);
        };
        let soft = self.soft(p);
        let base = self.land.water.map_or(0.0, |water| water + SHORE);
        let u = (soft - base) / steps.height;
        let slope = apart(self.slope(p, |p| self.soft(p) / steps.height), [0.0; 2]).max(1e-4);
        let cliff = self.land.cell * 0.9;
        let wide = cliff + self.opened(p, steps) * steps.height * 2.4;
        // A rim wider than its step would tear the land where the next step begins.
        let far = (u - u.floor() - 0.5) / slope;
        let part = smooth((far / wide.min(1.0 / slope) + 0.5).clamp(0.0, 1.0));
        let level = u.floor() + part;
        base + (level + (u - level) * REST) * steps.height
    }

    /// The land with its flat places, and how level it was made there.
    fn levelled(&self, p: Place) -> (f32, f32) {
        self.flats
            .iter()
            .fold((self.stepped(p), 0.0), |(height, level), (flat, to)| {
                let edge = flat.radius * 0.6;
                let part = smooth((1.0 - (apart(p, flat.at) - flat.radius) / edge).clamp(0.0, 1.0));
                (height + (to - height) * part, level + (1.0 - level) * part)
            })
    }

    fn height(&self, p: Place) -> f32 {
        self.ways.iter().filter_map(|way| way.near(p)).fold(
            self.levelled(p).0,
            |height, (far, to, half)| {
                let edge = half * 1.6;
                let part = smooth((1.0 - (far - half) / edge).clamp(0.0, 1.0));
                height + (to - height) * part
            },
        )
    }

    /// How far a corner of the net should move to lie on a rim, or on the side of a path.
    fn slide(&self, p: Place) -> Place {
        let cell = self.land.cell;
        let onto = |far: f32, target: f32, way: Place| {
            let long = apart(way, [0.0; 2]).max(1e-6);
            way.map(|n| n / long * (target - far))
        };
        if let Some(way) = self.ways.iter().find(|way| {
            way.near(p)
                .is_some_and(|(far, _, half)| (far - half).abs() < cell * 0.6)
        }) {
            let of = |p: Place| way.near(p).map_or(0.0, |(far, ..)| far);
            return onto(of(p), way.half, self.slope(p, of));
        }
        let steps = self.land.steps.as_ref();
        if let Some(steps) = steps.filter(|steps| self.opened(p, steps) < 0.5) {
            let (_, far) = self.rim(p, steps);
            if far.abs() < cell && self.levelled(p).1 < 0.5 {
                let target = cell * 0.5 * far.signum();
                return onto(far, target, self.slope(p, |p| self.soft(p)));
            }
        }
        // How far the edge of the beach is, by the slope there.
        let slope = self.slope(p, |p| self.height(p));
        let beach = self
            .beach(p)
            .map(|top| (self.height(p) - top) / apart(slope, [0.0; 2]).max(0.02));
        if let Some(far) = beach.filter(|far| far.abs() < cell * 0.6) {
            return onto(far, 0.0, slope);
        }
        // Elsewhere a little to any side, so the net itself is not seen.
        [3, 4].map(|layer| (self.noise(p, cell * 1.7, layer) - 0.5) * cell * 0.6)
    }

    /// How a cell at the side of a path is cut, so the cut lies along the side.
    fn along(&self, corners: [Point; 4]) -> Option<bool> {
        let cell = self.land.cell;
        self.ways.iter().find_map(|way| {
            let far = corners.map(|p| way.near([p[0], p[2]]).map(|(far, ..)| far - way.half));
            let [Some(a), Some(b), Some(c), Some(d)] = far else {
                return None;
            };
            let near = far.iter().flatten().any(|far| far.abs() < cell * 0.5);
            near.then(|| a.abs().max(d.abs()) <= b.abs().max(c.abs()))
        })
    }

    /// Up to which height there is sand.
    fn beach(&self, p: Place) -> Option<f32> {
        let uneven = self.noise(p, 24.0, 5) - 0.5;
        self.land.water.map(|water| water + SHORE * 0.8 + uneven)
    }

    fn kind(&self, at: Point, up: f32) -> Kind {
        let p = [at[0], at[2]];
        if self
            .ways
            .iter()
            .filter_map(|way| way.near(p))
            .any(|(far, _, half)| far < half)
        {
            return Kind::Path;
        }
        if up < WALKED {
            return Kind::Cliff;
        }
        if self.beach(p).is_some_and(|top| at[1] < top) {
            return Kind::Sand;
        }
        if self
            .land
            .snow
            .is_some_and(|snow| at[1] > snow + (self.noise(p, 14.0, 5) - 0.5) * 4.0)
        {
            return Kind::Snow;
        }
        Kind::Grass
    }
}

impl Way {
    /// The distance to the middle of the path, its height there, and half its width. None where it is too far to matter.
    fn near(&self, p: Place) -> Option<(f32, f32, f32)> {
        let (far, height) = self
            .stretches
            .iter()
            .filter(|it| (0..2).all(|k| (it.low[k]..=it.high[k]).contains(&p[k])))
            .flat_map(|it| it.points.windows(2))
            .map(|two| {
                let ((a, from), (b, to)) = (two[0], two[1]);
                let long = [b[0] - a[0], b[1] - a[1]];
                let own = [p[0] - a[0], p[1] - a[1]];
                let all = (long[0].powi(2) + long[1].powi(2)).max(1e-9);
                let t = ((own[0] * long[0] + own[1] * long[1]) / all).clamp(0.0, 1.0);
                let on = [a[0] + long[0] * t, a[1] + long[1] * t];
                (apart(p, on), from + (to - from) * t)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        (far < self.half * REACH).then_some((far, height, self.half))
    }
}

/// A soft line through all places, as points about `step` apart.
fn curve(through: &[Place], step: f32) -> Vec<Place> {
    let last = through.len() - 1;
    let mut points: Vec<Place> = (0..last)
        .flat_map(|i| {
            let [a, b, c, d] = [
                through[i.saturating_sub(1)],
                through[i],
                through[i + 1],
                through[(i + 2).min(last)],
            ];
            let count = (apart(b, c) / step).ceil().max(1.0) as usize;
            (0..count).map(move |n| {
                let t = n as f32 / count as f32;
                array::from_fn(|k| {
                    let (a, b, c, d) = (a[k], b[k], c[k], d[k]);
                    // Catmull and Rom.
                    0.5 * (2.0 * b
                        + (c - a) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                        + (3.0 * b - a - 3.0 * c + d) * t * t * t)
                })
            })
        })
        .collect();
    points.push(through[last]);
    points
}

/// Soft spots of about this size, from 0 to 1. Each layer has its own.
pub fn noise(seed: u64, [x, z]: Place, size: f32, layer: u64) -> f32 {
    let (x, z) = (x / size, z / size);
    let (i, j) = (x.floor(), z.floor());
    let (u, v) = (x - i, z - j);
    let slope = |di: f32, dj: f32| {
        let place = ((i + di) as i64 as u64) << 32 ^ ((j + dj) as i64 as u64 & 0xffff_ffff);
        let turn = share(mix(place ^ mix(seed ^ mix(layer)))) * std::f32::consts::TAU;
        turn.cos() * (u - di) + turn.sin() * (v - dj)
    };
    let (su, sv) = (smooth(u), smooth(v));
    let row = |dj: f32| slope(0.0, dj) + (slope(1.0, dj) - slope(0.0, dj)) * su;
    ((row(0.0) + (row(1.0) - row(0.0)) * sv) * 0.8 + 0.5).clamp(0.0, 1.0)
}

fn apart(a: Place, b: Place) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_that_begins_on_another_is_as_high_there() {
        // The first path climbs a cliff as a ramp; the second leaves it in the middle of the ramp.
        let land = Land::read(
            r#"{"size": 128, "hills": {"size": 90, "height": 0}, "steps": {"height": 8, "open": 0},
                "mounds": [{"at": [40, 0], "radius": 40, "height": 20}],
                "paths": [{"through": [[-40, 0], [40, 0]]}, {"through": [[14, 0], [14, 50]]}]}"#,
        )
        .unwrap();
        let shape = Shape::new(&land);
        let begin = [14.0, 0.0];
        let [first, second] = [0, 1].map(|i| shape.ways[i].near(begin).unwrap().1);
        assert!((first - shape.levelled(begin).0).abs() > 0.5, "not a ramp");
        assert!((first - second).abs() < 0.05, "{first} {second}");
    }
}
