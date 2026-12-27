//! A closed curve through points, and how far a place is from it.

use super::{Spot, recipe::Dot};

/// Straight pieces between two points of a curve.
pub const STEPS: usize = 8;

pub fn distance(a: Spot, b: Spot) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn mix(a: Spot, b: Spot, share: f32) -> Spot {
    [0, 1].map(|n| a[n] + (b[n] - a[n]) * share)
}

/// The nearest place on a line from `a` to `b`, and how far along it is, 0 to 1.
pub fn nearest(at: Spot, a: Spot, b: Spot) -> (Spot, f32) {
    let way = [b[0] - a[0], b[1] - a[1]];
    let long = way[0] * way[0] + way[1] * way[1];
    let share = if long > 0.0 {
        (((at[0] - a[0]) * way[0] + (at[1] - a[1]) * way[1]) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (mix(a, b, share), share)
}

#[derive(Debug, Clone)]
pub struct Outline {
    /// [`STEPS`] for each point, so a trim finds the points it was given.
    pub line: Vec<Spot>,
}

/// A place seen from the edge.
#[derive(Debug, Clone, Copy)]
pub struct Edge {
    /// How deep inside; below 0 outside.
    pub depth: f32,
    /// The way to the nearest edge, length 1.
    pub out: Spot,
}

impl Outline {
    pub fn of(points: &[Dot]) -> Self {
        let count = points.len();
        let at = |n: usize| points[n % count].at;
        let mut line = Vec::with_capacity(count * STEPS);
        for n in 0..count {
            let (a, b) = (at(n), at(n + 1));
            let long = distance(a, b);
            // The curve leaves a point along the line between its neighbours, a third of the way.
            let along = |from: Spot, to: Spot| {
                let all = distance(from, to).max(1e-6);
                [0, 1].map(|k| (to[k] - from[k]) / all * long / 3.0)
            };
            let first = if points[n].sharp {
                [0.0; 2]
            } else {
                along(at(n + count - 1), b)
            };
            let last = if points[(n + 1) % count].sharp {
                [0.0; 2]
            } else {
                along(a, at(n + 2))
            };
            line.extend((0..STEPS).map(|step| {
                let t = step as f32 / STEPS as f32;
                let s = 1.0 - t;
                [0, 1].map(|k| {
                    s * s * s * a[k]
                        + 3.0 * s * s * t * (a[k] + first[k])
                        + 3.0 * s * t * t * (b[k] - last[k])
                        + t * t * t * b[k]
                })
            }));
        }
        Self { line }
    }

    fn sides(&self) -> impl Iterator<Item = (Spot, Spot)> {
        let next = self.line.iter().cycle().skip(1);
        self.line.iter().copied().zip(next.copied())
    }

    pub fn holds(&self, at: Spot) -> bool {
        self.edge(at).depth >= 0.0
    }

    pub fn edge(&self, at: Spot) -> Edge {
        let all: Vec<_> = self.sides().collect();
        edge(&all, self.inside(at), at)
    }

    fn inside(&self, at: Spot) -> bool {
        self.sides()
            .filter(|(a, b)| {
                (a[1] > at[1]) != (b[1] > at[1])
                    && at[0] < (b[0] - a[0]) * (at[1] - a[1]) / (b[1] - a[1]) + a[0]
            })
            .count()
            % 2
            == 1
    }

    /// What matters for places up to `reach` from `middle`: most sides are too far away to be the nearest.
    pub fn around(&self, middle: Spot, reach: f32) -> Around<'_> {
        let far: Vec<f32> = self
            .sides()
            .map(|(a, b)| distance(nearest(middle, a, b).0, middle))
            .collect();
        let least = far.iter().copied().fold(f32::MAX, f32::min);
        let inside = self.inside(middle);
        Around {
            outline: self,
            sides: self
                .sides()
                .zip(&far)
                .filter(|(_, far)| **far <= least + 2.0 * reach)
                .map(|(side, _)| side)
                .collect(),
            inside: (least > reach).then_some(inside),
            depth: if inside { least } else { -least },
        }
    }

    /// Low corner, high corner.
    pub fn bounds(&self) -> [Spot; 2] {
        bounds(self.line.iter().copied())
    }

    /// About half its width where it is widest: the radius of a disc, half of a strip.
    pub fn radius(&self) -> f32 {
        let (area, around) = self.sides().fold((0.0, 0.0), |(area, around), (a, b)| {
            (
                area + (a[0] * b[1] - b[0] * a[1]) / 2.0,
                around + distance(a, b),
            )
        });
        2.0 * f32::abs(area) / f32::max(around, 1e-6)
    }

    /// The way it is long: a direction of length 1.
    pub fn grain(&self) -> Spot {
        let count = self.line.len() as f32;
        let middle = [0, 1].map(|n| self.line.iter().map(|at| at[n]).sum::<f32>() / count);
        let (xx, yy, xy) = self.line.iter().fold((0.0, 0.0, 0.0), |(xx, yy, xy), at| {
            let (x, y) = (at[0] - middle[0], at[1] - middle[1]);
            (xx + x * x, yy + y * y, xy + x * y)
        });
        let turn = f32::atan2(2.0 * xy, xx - yy) / 2.0;
        [turn.cos(), turn.sin()]
    }
}

/// An outline as seen from a small square.
pub struct Around<'a> {
    outline: &'a Outline,
    sides: Vec<(Spot, Spot)>,
    /// Known when no side goes through the square.
    inside: Option<bool>,
    /// Of the middle of the square.
    pub depth: f32,
}

impl Around<'_> {
    pub fn edge(&self, at: Spot) -> Edge {
        let inside = self.inside.unwrap_or_else(|| self.outline.inside(at));
        edge(&self.sides, inside, at)
    }
}

fn edge(sides: &[(Spot, Spot)], inside: bool, at: Spot) -> Edge {
    // A fold in the middle of a loop: this runs for every pixel.
    let (mut best, mut near) = (f32::MAX, at);
    for (a, b) in sides {
        let (spot, _) = nearest(at, *a, *b);
        let far = (spot[0] - at[0]).powi(2) + (spot[1] - at[1]).powi(2);
        if far < best {
            (best, near) = (far, spot);
        }
    }
    let far = best.sqrt();
    let sign = if inside { 1.0 } else { -1.0 };
    let out = if far > 1e-5 {
        [0, 1].map(|n| (near[n] - at[n]) / far * sign)
    } else {
        [0.0; 2]
    };
    Edge {
        depth: far * sign,
        out,
    }
}

pub fn bounds(places: impl Iterator<Item = Spot>) -> [Spot; 2] {
    places.fold([[f32::MAX; 2], [f32::MIN; 2]], |[low, high], at| {
        [
            [low[0].min(at[0]), low[1].min(at[1])],
            [high[0].max(at[0]), high[1].max(at[1])],
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dots(points: &[[f32; 2]], sharp: bool) -> Vec<Dot> {
        points.iter().map(|at| Dot { at: *at, sharp }).collect()
    }

    #[test]
    fn a_square_knows_its_inside() {
        let square = Outline::of(&dots(
            &[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
            true,
        ));
        let edge = square.edge([9.0, 5.0]);
        assert!((edge.depth - 1.0).abs() < 1e-4 && edge.out[0] > 0.99);
        assert!((square.edge([13.0, 5.0]).depth + 3.0).abs() < 1e-4);
        assert!((square.radius() - 5.0).abs() < 1e-3);
    }

    #[test]
    fn a_small_square_sees_the_same_edge() {
        let shape = Outline::of(&dots(
            &[
                [0.0, 0.0],
                [60.0, 8.0],
                [40.0, 30.0],
                [70.0, 80.0],
                [5.0, 50.0],
            ],
            false,
        ));
        for place in 0..400 {
            let middle = [
                (place % 20) as f32 * 5.0 - 10.0,
                (place / 20) as f32 * 5.0 - 10.0,
            ];
            let around = shape.around(middle, 6.0);
            for by in [[0.0, 0.0], [4.0, -4.0], [-3.0, 5.0]] {
                let at = [middle[0] + by[0], middle[1] + by[1]];
                let (all, few) = (shape.edge(at).depth, around.edge(at).depth);
                assert!((all - few).abs() < 1e-4, "{at:?}: {all} and {few}");
            }
        }
    }

    #[test]
    fn soft_points_make_a_round_shape() {
        let round = Outline::of(&dots(
            &[[0.0, -10.0], [10.0, 0.0], [0.0, 10.0], [-10.0, 0.0]],
            false,
        ));
        for at in &round.line {
            assert!((distance(*at, [0.0; 2]) - 10.0).abs() < 1.2, "{at:?}");
        }
    }
}
