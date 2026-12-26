//! The solid shape a part describes.
//!
//! A part is a few simple forms that melt into each other or cut each other. It is kept as a distance:
//! below 0 inside, above 0 outside. So a joint is never open and never has two surfaces in one place.

use anyhow::Result;

use super::{
    recipe::{Bumps, Form, Part, Shape},
    vector::{Point, apply, dot, length, minus, rotation, transposed, unit},
};
use crate::domain::{
    effect::colour,
    random::{mix, share},
};

/// A part, ready to be measured at any point.
pub struct Solid {
    solids: Vec<Placed>,
    bumps: Option<Bumps>,
    pub cover: Option<Point>,
    pub low: Point,
    pub high: Point,
}

struct Placed {
    shape: Shape,
    /// From the model to the shape.
    turned: [Point; 3],
    colour: Point,
}

impl Solid {
    pub fn new(part: &Part) -> Result<Self> {
        let own = linear(colour(&part.colour)?);
        // A loop, not a map: a colour may be wrong.
        let mut solids = Vec::with_capacity(part.shapes.len());
        for shape in &part.shapes {
            let colour = match &shape.colour {
                Some(text) => linear(colour(text)?),
                None => own,
            };
            solids.push(Placed {
                turned: transposed(rotation(shape.turn)),
                shape: shape.clone(),
                colour,
            });
        }
        let boxes: Vec<_> = solids
            .iter()
            .filter(|placed| !placed.shape.cut)
            .map(Placed::reach)
            .collect();
        let grown = part.bumps.map_or(0.0, |b| b.depth.abs());
        let edge = |pick: fn(f32, f32) -> f32, from: f32, side: usize, way: f32| {
            [0, 1, 2].map(|k| boxes.iter().map(|b| b[side][k]).fold(from, pick) + way * grown)
        };
        Ok(Self {
            low: edge(f32::min, f32::INFINITY, 0, -1.0),
            high: edge(f32::max, f32::NEG_INFINITY, 1, 1.0),
            bumps: part.bumps,
            cover: match &part.cover {
                Some(cover) => Some(linear(colour(&cover.colour)?)),
                None => None,
            },
            solids,
        })
    }

    pub fn distance(&self, p: Point) -> f32 {
        self.measure(p).0
    }

    /// The distance, or a cheap one that is never too far, when the part is not near.
    pub fn outside(&self, p: Point) -> f32 {
        let away =
            length([0, 1, 2].map(|k| (self.low[k] - p[k]).max(p[k] - self.high[k]).max(0.0)));
        if away > 0.0 {
            away.max(self.distance(p))
        } else {
            self.distance(p)
        }
    }

    pub fn colour(&self, p: Point) -> Point {
        self.measure(p).1
    }

    fn measure(&self, p: Point) -> (f32, Point) {
        let mut all = (f32::INFINITY, [0.0; 3]);
        for placed in &self.solids {
            let shape = &placed.shape;
            let own = placed.distance(p);
            let (a, b, way) = if shape.cut {
                (-all.0, own, -1.0)
            } else {
                (all.0, own, 1.0)
            };
            // How much of the new shape is here, from 0 to 1, and how deep the two melt.
            let (part, melt) = if shape.blend > 0.0 && a.is_finite() {
                let part = (0.5 + 0.5 * (a - b) / shape.blend).clamp(0.0, 1.0);
                (part, shape.blend * part * (1.0 - part))
            } else {
                (f32::from(u8::from(b < a)), 0.0)
            };
            let near = if a.is_finite() {
                a + (b - a) * part - melt
            } else {
                b
            };
            let part = if shape.cut && shape.colour.is_none() {
                0.0
            } else {
                part
            };
            all = (
                way * near,
                [0, 1, 2].map(|k| all.1[k] + (placed.colour[k] - all.1[k]) * part),
            );
        }
        if let Some(bumps) = self.bumps {
            all.0 += bumps.at(p);
        }
        all
    }

    /// The way out of the surface.
    pub fn normal(&self, p: Point, step: f32) -> Point {
        unit([0, 1, 2].map(|k| {
            let (mut a, mut b) = (p, p);
            a[k] += step;
            b[k] -= step;
            self.distance(a) - self.distance(b)
        }))
    }
}

impl Placed {
    fn distance(&self, p: Point) -> f32 {
        let one = |p: Point| match self.shape.around {
            None => self.alone(p),
            Some(count) => {
                // Turn the point into the slice of the nearest one.
                let slice = std::f32::consts::TAU / count as f32;
                let from = self.shape.at[0].atan2(self.shape.at[2]);
                let angle = p[0].atan2(p[2]) - from;
                let back = (angle / slice).round() * slice;
                let (sin, cos) = back.sin_cos();
                self.alone([p[0] * cos - p[2] * sin, p[1], p[0] * sin + p[2] * cos])
            }
        };
        if self.shape.mirror {
            one(p).min(one([-p[0], p[1], p[2]]))
        } else {
            one(p)
        }
    }

    fn alone(&self, p: Point) -> f32 {
        let shape = &self.shape;
        let q = apply(&self.turned, minus(p, shape.at));
        let half = |k: usize| shape.size[k] / 2.0;
        match shape.form {
            Form::Ball => {
                let r = [half(0), half(1), half(2)];
                let small = r[0].min(r[1]).min(r[2]);
                let a = length([0, 1, 2].map(|k| q[k] / r[k]));
                let b = length([0, 1, 2].map(|k| q[k] / (r[k] * r[k])));
                if a < 0.3 {
                    (a - 1.0) * small
                } else {
                    a * (a - 1.0) / b
                }
            }
            Form::Box => {
                let width = self.width(q[1]);
                rounded(
                    [
                        q[0].abs() - half(0) * width,
                        q[1].abs() - half(1),
                        q[2].abs() - half(2) * width,
                    ],
                    shape.round,
                )
            }
            Form::Cylinder => {
                let width = self.width(q[1]);
                let (wide, deep) = (half(0) * width, half(2) * width);
                let (x, z) = (q[0] / wide, q[2] / deep);
                let out = match shape.sides {
                    None => x.hypot(z) - 1.0,
                    Some(sides) => {
                        let slice = std::f32::consts::TAU / sides as f32;
                        let angle = x.atan2(z);
                        let off = angle - ((angle / slice).floor() + 0.5) * slice;
                        x.hypot(z) * off.cos() - (slice / 2.0).cos()
                    }
                } * wide.min(deep);
                rounded([out, q[1].abs() - half(1), f32::NEG_INFINITY], shape.round)
            }
            Form::Limb => {
                let way = minus(shape.to.unwrap_or(shape.at), shape.at);
                let p = minus(p, shape.at);
                let long = dot(way, way).max(1e-12);
                let along = (dot(p, way) / long).clamp(0.0, 1.0);
                let thick = half(0) + (half(1) - half(0)) * along;
                length(minus(p, way.map(|n| n * along))) - thick
            }
            Form::Ring => {
                let thick = half(1);
                let r = [half(0) - thick, half(2) - thick].map(|n| n.max(1e-4));
                let out = ((q[0] / r[0]).hypot(q[2] / r[1]) - 1.0) * r[0].min(r[1]);
                out.hypot(q[1]) - thick
            }
        }
    }

    /// How wide the shape is at this height, as a share of its bottom.
    fn width(&self, y: f32) -> f32 {
        let up = (y / self.shape.size[1] + 0.5).clamp(0.0, 1.0);
        (1.0 + (self.shape.top - 1.0) * up).max(0.01)
    }

    /// A box that surely holds the shape.
    fn reach(&self) -> [Point; 2] {
        let shape = &self.shape;
        let half: Vec<_> = shape.size.iter().map(|n| n / 2.0).collect();
        let (mut low, mut high) = match (shape.form, shape.to) {
            (Form::Limb, Some(to)) => {
                let thick = half[0].max(half[1]);
                (
                    [0, 1, 2].map(|k| shape.at[k].min(to[k]) - thick),
                    [0, 1, 2].map(|k| shape.at[k].max(to[k]) + thick),
                )
            }
            _ => {
                // `turned` leads to the shape; its columns lead back.
                let wide = [0, 1, 2].map(|k| {
                    (0..3)
                        .map(|row| self.turned[row][k].abs() * half[row])
                        .sum::<f32>()
                });
                (
                    minus(shape.at, wide),
                    [0, 1, 2].map(|k| shape.at[k] + wide[k]),
                )
            }
        };
        if shape.around.is_some() {
            let far = low[0]
                .abs()
                .max(high[0].abs())
                .hypot(low[2].abs().max(high[2].abs()));
            for k in [0, 2] {
                (low[k], high[k]) = (-far, far);
            }
        }
        if shape.mirror {
            high[0] = high[0].max(-low[0]);
            low[0] = -high[0];
        }
        [
            low.map(|n| n - shape.blend / 4.0),
            high.map(|n| n + shape.blend / 4.0),
        ]
    }
}

impl Bumps {
    fn at(&self, p: Point) -> f32 {
        let coarse = self.hills(p, 0);
        let fine = self.hills(p.map(|n| n * 2.1 + 5.3), 1);
        (coarse * 0.7 + fine * 0.3 - 0.5) * 2.0 * self.depth
    }

    /// Soft hills between random heights, 0 to 1.
    fn hills(&self, p: Point, layer: u64) -> f32 {
        let q = p.map(|n| n / self.size);
        let cell = q.map(f32::floor);
        let [x, y, z] = [0, 1, 2].map(|k| {
            let n = q[k] - cell[k];
            n * n * (3.0 - 2.0 * n)
        });
        let height = |i: i32, j: i32, k: i32| {
            let place = [cell[0] as i32 + i, cell[1] as i32 + j, cell[2] as i32 + k];
            share(place.iter().fold(mix(self.seed ^ mix(layer)), |sum, n| {
                mix(sum ^ u64::from(*n as u32))
            }))
        };
        let between = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let line = |j, k| between(height(0, j, k), height(1, j, k), x);
        let sheet = |k| between(line(0, k), line(1, k), y);
        between(sheet(0), sheet(1), z)
    }
}

/// The distance to a box, from the distance to each pair of its sides.
fn rounded(sides: Point, round: f32) -> f32 {
    let q = sides.map(|n| n + round);
    length(q.map(|n| n.max(0.0))) + q[0].max(q[1]).max(q[2]).min(0.0) - round
}

/// A colour of the screen as an amount of light, which is what a model stores.
pub fn linear(colour: [u8; 3]) -> Point {
    colour.map(|n| {
        let n = f32::from(n) / 255.0;
        if n <= 0.04045 {
            n / 12.92
        } else {
            ((n + 0.055) / 1.055).powf(2.4)
        }
    })
}
