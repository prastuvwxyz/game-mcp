//! How high the ground is at a place, and what lies on it: the parts of a [`Land`] on top of each other.

use std::array;

use super::{
    land::{Flat, Kind, Land, Path, Place, Steps, WALKED, apart, noise, smooth},
    vector::Point,
};

/// A path matters to the land up to this many times half its width.
const REACH: f32 = 2.6;
/// How far below the water the land ends around an island.
const SEA: f32 = 6.0;
/// The lowest step stands this far above the water, or the sea would flicker in it.
const SHORE: f32 = 1.0;
/// How much of the hills is left on the steps, so they are not flat like a table.
const REST: f32 = 0.15;

/// A path as points close together, each with its height.
pub(super) struct Way {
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

pub(super) struct Shape<'a> {
    land: &'a Land,
    flats: Vec<(&'a Flat, f32)>,
    pub(super) ways: Vec<Way>,
}

impl<'a> Shape<'a> {
    pub(super) fn new(land: &'a Land) -> Self {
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
    pub(super) fn levelled(&self, p: Place) -> (f32, f32) {
        self.flats
            .iter()
            .fold((self.stepped(p), 0.0), |(height, level), (flat, to)| {
                let edge = flat.radius * 0.6;
                let part = smooth((1.0 - (apart(p, flat.at) - flat.radius) / edge).clamp(0.0, 1.0));
                (height + (to - height) * part, level + (1.0 - level) * part)
            })
    }

    pub(super) fn height(&self, p: Place) -> f32 {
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
    pub(super) fn slide(&self, p: Place) -> Place {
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
    pub(super) fn along(&self, corners: [Point; 4]) -> Option<bool> {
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

    pub(super) fn kind(&self, at: Point, up: f32) -> Kind {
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
    pub(super) fn near(&self, p: Place) -> Option<(f32, f32, f32)> {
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
