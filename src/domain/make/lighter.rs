//! Fewer triangles: the edges that matter least are folded away, until as many are left as asked for.

use super::mesh::{Mesh, Planes};
use super::vector::{Point, cross, dot, length, minus, unit};
use std::{cmp::Ordering, collections::BinaryHeap};

/// A triangle with less height than this share of its longest side has no clear direction.
const THIN: f32 = 0.003;
/// What an edge between two colours is worth, as a share of its length.
const COLOUR: f32 = 0.15;
/// How far the surface would be off when it bends, as a share of an edge that goes from one bone to the next.
const BEND: f32 = 0.1;

/// One part of a model while its triangles are taken away.
struct Folding {
    mesh: Mesh,
    colours: Vec<Point>,
    along: Vec<f32>,
    planes: Vec<Planes>,
    around: Vec<Vec<u32>>,
    gone: Vec<bool>,
    changed: Vec<u32>,
    worth: f64,
}

struct Fold {
    cost: f64,
    part: usize,
    edge: [u32; 2],
    changed: [u32; 2],
    to: Point,
}

impl PartialEq for Fold {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Fold {}
impl PartialOrd for Fold {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Fold {
    /// The cheapest is the greatest, because a heap gives the greatest first.
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| (other.part, other.edge).cmp(&(self.part, self.edge)))
    }
}

/// A part to make lighter: its net, the colour of each point, and how much it matters.
pub struct Dense {
    pub mesh: Mesh,
    pub colours: Vec<Point>,
    /// How many bones along its part each point is.
    pub along: Vec<f32>,
    pub detail: f32,
    /// How often it is in the model.
    pub copies: usize,
}

/// Take triangles away until all parts together have `most`. They stay where the shape bends, in whichever part that is.
pub fn lighter(parts: Vec<Dense>, most: usize) -> Vec<Mesh> {
    let mut left: usize = parts
        .iter()
        .map(|p| p.mesh.triangles.len() * p.copies)
        .sum();
    let copies: Vec<_> = parts.iter().map(|p| p.copies).collect();
    let mut parts: Vec<_> = parts.into_iter().map(Folding::new).collect();
    let mut heap = BinaryHeap::new();
    for (index, part) in parts.iter().enumerate() {
        for triangle in &part.mesh.triangles {
            for k in 0..3 {
                let (a, b) = (triangle[k], triangle[(k + 1) % 3]);
                // The other triangle of this edge names it the other way round.
                if a < b {
                    heap.push(part.fold(index, a, b));
                }
            }
        }
    }
    // A fold that would turn a triangle over may be fine once its neighbours are gone, so it gets more chances.
    let mut refused = Vec::new();
    let mut again = left;
    while left > most {
        if left < again - again / 20 {
            heap.extend(refused.drain(..));
            again = left;
        }
        let Some(fold) = heap.pop() else { break };
        let part = &mut parts[fold.part];
        let [a, b] = fold.edge.map(|i| i as usize);
        if part.gone[a] || part.gone[b] || fold.changed != [part.changed[a], part.changed[b]] {
            continue;
        }
        let Some(taken) = part.apply(&fold) else {
            refused.push(fold);
            continue;
        };
        left -= taken * copies[fold.part];
        for other in part.neighbours(fold.edge[0]) {
            heap.push(part.fold(fold.part, fold.edge[0], other));
        }
    }
    parts.into_iter().map(Folding::finish).collect()
}

impl Folding {
    fn new(dense: Dense) -> Self {
        let Dense {
            mesh,
            colours,
            along,
            detail,
            copies: _,
        } = dense;
        let count = mesh.points.len();
        let mut planes = vec![Planes::default(); count];
        let mut around = vec![Vec::new(); count];
        let usual = f64::from(mesh.area()) / mesh.triangles.len().max(1) as f64;
        for (index, triangle) in mesh.triangles.iter().enumerate() {
            let face = mesh.face(*triangle);
            let weight = f64::from(length(face)) / 2.0 / usual;
            let plane = Planes::of(unit(face), mesh.points[triangle[0] as usize], weight);
            for corner in triangle {
                planes[*corner as usize] = planes[*corner as usize].plus(&plane);
                around[*corner as usize].push(index as u32);
            }
        }
        let edge = |pick: fn(f32, f32) -> f32, from: f32| {
            [0, 1, 2].map(|k| mesh.points.iter().map(|p| p[k]).fold(from, pick))
        };
        let across = length(minus(
            edge(f32::max, f32::NEG_INFINITY),
            edge(f32::min, f32::INFINITY),
        ));
        Self {
            // Between equal errors in metres and equal errors for its size: an eye keeps its shape on a large body.
            worth: f64::from(detail * detail) / f64::from(across.max(1e-6)).sqrt(),
            gone: vec![false; count],
            changed: vec![0; count],
            mesh,
            colours,
            along,
            planes,
            around,
        }
    }

    fn fold(&self, part: usize, a: u32, b: u32) -> Fold {
        let (i, j) = (a as usize, b as usize);
        let planes = self.planes[i].plus(&self.planes[j]);
        let (p, q) = (self.mesh.points[i], self.mesh.points[j]);
        let long = length(minus(p, q));
        let middle = [0, 1, 2].map(|k| (p[k] + q[k]) / 2.0);
        let best = planes
            .best()
            .filter(|to| length(minus(*to, middle)) < 2.0 * long);
        let to = best.unwrap_or_else(|| {
            [p, q, middle]
                .into_iter()
                .min_by(|a, b| planes.at(*a).total_cmp(&planes.at(*b)))
                .unwrap_or(middle)
        });
        let paint = length(minus(self.colours[i], self.colours[j])) * long * COLOUR;
        // A straight tail is flat along its length, and still needs corners where it will bend.
        let bend = f64::from((self.along[i] - self.along[j]) * long * BEND);
        let bend = bend * bend * planes.weight();
        // On a flat place every fold is free; the short ones first keep the triangles even.
        let even = long * 0.002;
        Fold {
            cost: (planes.at(to) + bend + f64::from(paint * paint + even * even)) * self.worth,
            part,
            edge: [a, b],
            changed: [self.changed[i], self.changed[j]],
            to,
        }
    }

    fn neighbours(&self, a: u32) -> Vec<u32> {
        let mut all: Vec<_> = self.around[a as usize]
            .iter()
            .flat_map(|t| self.mesh.triangles[*t as usize])
            .filter(|i| *i != a)
            .collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// Fold the edge into its first point, unless that would open, pinch or turn over the surface.
    fn apply(&mut self, fold: &Fold) -> Option<usize> {
        let [a, b] = fold.edge;
        let (near_a, near_b) = (self.neighbours(a), self.neighbours(b));
        let both = near_a.iter().filter(|i| near_b.contains(i)).count();
        let shared = self.around[a as usize]
            .iter()
            .filter(|t| self.mesh.triangles[**t as usize].contains(&b))
            .count();
        if both != 2 || shared != 2 || near_a.len() + near_b.len() < 8 {
            return None;
        }
        for (own, other) in [(a, b), (b, a)] {
            for t in &self.around[own as usize] {
                let triangle = self.mesh.triangles[*t as usize];
                if triangle.contains(&other) {
                    continue;
                }
                let before = self.mesh.face(triangle);
                let [p, q, r] = triangle.map(|i| {
                    if i == own {
                        fold.to
                    } else {
                        self.mesh.points[i as usize]
                    }
                });
                let after = cross(minus(q, p), minus(r, p));
                let longest = [minus(q, p), minus(r, q), minus(p, r)]
                    .map(|e| dot(e, e))
                    .into_iter()
                    .fold(0.0, f32::max);
                // A triangle without area looks nowhere, so it cannot turn over.
                let turned =
                    length(before) > THIN * longest && dot(unit(before), unit(after)) < 0.25;
                if turned || length(after) < THIN * longest {
                    return None;
                }
            }
        }
        let moved = std::mem::take(&mut self.around[b as usize]);
        for t in &moved {
            let triangle = &mut self.mesh.triangles[*t as usize];
            if triangle.contains(&a) {
                // Both corners in one: marks it as gone.
                let old = *triangle;
                *triangle = [a; 3];
                for i in old {
                    self.around[i as usize].retain(|other| other != t);
                }
            } else {
                for i in triangle.iter_mut().filter(|i| **i == b) {
                    *i = a;
                }
                self.around[a as usize].push(*t);
            }
        }
        let (i, j) = (a as usize, b as usize);
        self.planes[i] = self.planes[i].plus(&self.planes[j]);
        let near = |p: Point| length(minus(p, fold.to));
        if near(self.mesh.points[j]) < near(self.mesh.points[i]) {
            self.colours[i] = self.colours[j];
            self.along[i] = self.along[j];
        }
        self.mesh.points[i] = fold.to;
        self.gone[j] = true;
        self.changed[i] += 1;
        Some(shared)
    }

    fn finish(self) -> Mesh {
        let mut new = vec![u32::MAX; self.mesh.points.len()];
        let mut mesh = Mesh::default();
        for triangle in self.mesh.triangles {
            if triangle[0] == triangle[1] {
                continue;
            }
            mesh.triangles.push(triangle.map(|i| {
                let i = i as usize;
                if new[i] == u32::MAX {
                    new[i] = mesh.points.len() as u32;
                    mesh.points.push(self.mesh.points[i]);
                }
                new[i]
            }));
        }
        mesh
    }
}
