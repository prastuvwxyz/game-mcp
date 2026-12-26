//! From a solid shape to few triangles: a fine even net first, then the edges that matter least are folded away.

use std::{
    cmp::Ordering,
    collections::{BTreeMap, BinaryHeap, HashMap},
    thread,
};

use super::vector::{Point, cross, dot, length, minus, unit};

/// Points to measure for one part. More catches finer detail and takes longer.
const CELLS: f32 = 700_000.0;
/// How often a box that is too small gets wider.
const WIDER: usize = 8;
/// A triangle with less height than this share of its longest side has no clear direction.
const THIN: f32 = 0.003;
/// Two normals of one point that are closer than this are one (about 18 degrees).
const SAME: f32 = 0.95;
/// The same for two colours, as amounts of light.
const SAME_COLOUR: f32 = 0.06;
/// What an edge between two colours is worth, as a share of its length.
const COLOUR: f32 = 0.15;
/// How far the surface would be off when it bends, as a share of an edge that goes from one bone to the next.
const BEND: f32 = 0.1;

/// From one point to another, in the direction a triangle runs.
type Edge = (u32, u32);

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub points: Vec<Point>,
    pub triangles: Vec<[u32; 3]>,
}

/// The surface where `distance` is 0, inside the box from `low` to `high`. Also returns the width of its net.
pub fn surface(low: Point, high: Point, distance: impl Fn(Point) -> f32 + Sync) -> (Mesh, f32) {
    let (mut low, mut high) = (low, high);
    let mut net = Net::new(low, high, &distance);
    // Shapes that melt together can swell a little out of their box.
    for _ in 0..WIDER {
        let [below, above] = net.reached;
        if below == [false; 3] && above == [false; 3] {
            break;
        }
        let more = (0..3).map(|k| high[k] - low[k]).fold(0.0, f32::max) * 0.1;
        let grown = |reached: bool| if reached { more } else { 0.0 };
        low = [0, 1, 2].map(|k| low[k] - grown(below[k]));
        high = [0, 1, 2].map(|k| high[k] + grown(above[k]));
        net = Net::new(low, high, &distance);
    }
    net.mesh(distance)
}

/// The distance at each point of an even net around a shape.
struct Net {
    from: Point,
    step: f32,
    count: [usize; 3],
    field: Vec<f32>,
    /// Where the shape goes on past the low and the high sides.
    reached: [[bool; 3]; 2],
}

impl Net {
    fn new(low: Point, high: Point, distance: &(impl Fn(Point) -> f32 + Sync)) -> Self {
        let wide = [0, 1, 2].map(|k| (high[k] - low[k]).max(1e-4));
        // Two spare cells on each side also cost something, so a thin blade gets a wider net than its volume says.
        let mut step = (wide[0] * wide[1] * wide[2] / CELLS).cbrt();
        let count = |step: f32| wide.map(|n| (n / step).ceil() as usize + 5);
        while count(step).iter().product::<usize>() as f32 > CELLS * 1.3 {
            step *= 1.08;
        }
        let count = count(step);
        let from = low.map(|n| n - 2.0 * step);
        let place = |i: [usize; 3]| [0, 1, 2].map(|k| from[k] + i[k] as f32 * step);
        let [nx, ny, nz] = count;

        let mut field = vec![0.0f32; nx * ny * nz];
        let workers = thread::available_parallelism().map_or(1, |n| n.get());
        let sheet = nx * ny;
        let share = nz.div_ceil(workers);
        thread::scope(|scope| {
            for (worker, sheets) in field.chunks_mut(share * sheet).enumerate() {
                let place = &place;
                scope.spawn(move || {
                    for (index, value) in sheets.iter_mut().enumerate() {
                        let z = worker * share + index / sheet;
                        let rest = index % sheet;
                        let i = [rest % nx, rest / nx, z];
                        *value = distance(place(i));
                    }
                });
            }
        });

        let mut reached = [[false; 3]; 2];
        for (index, value) in field.iter_mut().enumerate() {
            let i = [index % nx, index / nx % ny, index / sheet];
            let sides = [i.map(|n| n == 0), [0, 1, 2].map(|k| i[k] == count[k] - 1)];
            if sides.as_flattened().contains(&true) {
                if *value < 0.0 {
                    for (all, here) in reached
                        .as_flattened_mut()
                        .iter_mut()
                        .zip(sides.as_flattened())
                    {
                        *all |= here;
                    }
                }
                // Never open, whatever the shape does.
                *value = value.max(step);
            }
        }
        Self {
            from,
            step,
            count,
            field,
            reached,
        }
    }

    fn mesh(self, distance: impl Fn(Point) -> f32) -> (Mesh, f32) {
        let Self {
            from,
            step,
            count: [nx, ny, nz],
            field,
            ..
        } = self;
        let place = |i: [usize; 3]| [0, 1, 2].map(|k| from[k] + i[k] as f32 * step);
        // One point in each cell the surface goes through.
        let at = |i: [usize; 3]| i[0] + nx * (i[1] + ny * i[2]);
        let mut points = Vec::new();
        let mut crossed = Vec::new();
        let mut cell_point = HashMap::new();
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    let corner = |c: usize| [x + (c & 1), y + (c >> 1 & 1), z + (c >> 2)];
                    let value: [f32; 8] = std::array::from_fn(|c| field[at(corner(c))]);
                    let inside = value.iter().filter(|n| **n < 0.0).count();
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    let sheets = sheets(&value.map(|n| n < 0.0));
                    // Where two surfaces go through one cell, each gets a point of its own, or they would be tied together.
                    for sheet in 0..12 {
                        let (mut sum, mut crossings) = ([0.0; 3], 0.0);
                        let mut through = Vec::with_capacity(4);
                        for (edge, _) in sheets
                            .iter()
                            .enumerate()
                            .filter(|(_, s)| **s == Some(sheet))
                        {
                            let (a, axis) = EDGES[edge];
                            let b = a | 1 << axis;
                            let mut p = place(corner(a));
                            p[axis] += step * value[a] / (value[a] - value[b]);
                            sum = [0, 1, 2].map(|k| sum[k] + p[k]);
                            crossings += 1.0;
                            through.push(p);
                            cell_point.insert((at([x, y, z]), a, axis), points.len() as u32);
                        }
                        if crossings > 0.0 {
                            points.push(sum.map(|n| n / crossings));
                            crossed.push(through);
                        }
                    }
                }
            }
        }
        // The middle of the crossings cuts corners off. The planes at the crossings meet where the corner is.
        let slope = |p: Point| {
            unit([0, 1, 2].map(|k| {
                let (mut a, mut b) = (p, p);
                a[k] += step * 0.05;
                b[k] -= step * 0.05;
                distance(a) - distance(b)
            }))
        };
        for (p, through) in points.iter_mut().zip(crossed) {
            // The middle itself pulls a little, so a flat place has an answer too.
            let start = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
                .iter()
                .fold(Planes::default(), |all, way| {
                    all.plus(&Planes::of(*way, *p, 0.01))
                });
            let planes = through
                .iter()
                .fold(start, |all, on| all.plus(&Planes::of(slope(*on), *on, 1.0)));
            if let Some(best) = planes.solve() {
                let way = minus(best, *p);
                let far = length(way);
                let share = if far > step { step / far } else { 1.0 };
                *p = [0, 1, 2].map(|k| p[k] + way[k] * share);
            }
        }

        // Four cells around each edge that goes through the surface make two triangles.
        let mut triangles = Vec::new();
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    // On the outside of the net nothing is inside, so an edge that is crossed has cells on all sides.
                    let i = [x, y, z];
                    let inside = field[at(i)] < 0.0;
                    for axis in 0..3 {
                        let mut next = i;
                        next[axis] += 1;
                        if inside == (field[at(next)] < 0.0) {
                            continue;
                        }
                        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                        let around = [(1, 1), (0, 1), (0, 0), (1, 0)].map(|(du, dv)| {
                            let mut cell = i;
                            cell[u] -= du;
                            cell[v] -= dv;
                            cell_point
                                .get(&(at(cell), du << u | dv << v, axis))
                                .copied()
                        });
                        let [Some(a), Some(b), Some(c), Some(d)] = around else {
                            continue;
                        };
                        let [a, b, c, d] = if inside { [a, b, c, d] } else { [d, c, b, a] };
                        let far =
                            |a: u32, b: u32| length(minus(points[a as usize], points[b as usize]));
                        if far(a, c) <= far(b, d) {
                            triangles.extend([[a, b, c], [a, c, d]]);
                        } else {
                            triangles.extend([[a, b, d], [b, c, d]]);
                        }
                    }
                }
            }
        }
        let mut mesh = Mesh { points, triangles };
        mesh.untie(step);
        (mesh, step)
    }
}

/// The edges of a cell, as the corner they start at and the axis they follow. Bit k of a corner is its place on axis k.
const EDGES: [(usize, usize); 12] = [
    (0, 0),
    (2, 0),
    (4, 0),
    (6, 0),
    (0, 1),
    (1, 1),
    (4, 1),
    (5, 1),
    (0, 2),
    (1, 2),
    (2, 2),
    (3, 2),
];

/// Which surface goes through each edge of a cell; none when both ends are on the same side.
fn sheets(inside: &[bool; 8]) -> [Option<usize>; 12] {
    let mut sheet: [Option<usize>; 12] = std::array::from_fn(|edge| {
        let (a, axis) = EDGES[edge];
        (inside[a] != inside[a | 1 << axis]).then_some(edge)
    });
    let index = |a: usize, b: usize| {
        let (low, axis) = (a & b, (a ^ b).trailing_zeros() as usize);
        EDGES.iter().position(|edge| *edge == (low, axis))
    };
    let mut join = |a: Option<usize>, b: Option<usize>| {
        let (Some(a), Some(b)) = (a.and_then(|e| sheet[e]), b.and_then(|e| sheet[e])) else {
            return;
        };
        for one in sheet.iter_mut().filter(|one| **one == Some(a)) {
            *one = Some(b);
        }
    };
    for axis in 0..3 {
        let (u, v) = (1 << ((axis + 1) % 3), 1 << ((axis + 2) % 3));
        for side in [0, 1 << axis] {
            let face = [side, side | u, side | u | v, side | v];
            let count = face.iter().filter(|c| inside[**c]).count();
            let edges: [_; 4] = std::array::from_fn(|k| index(face[k], face[(k + 1) % 4]));
            let crossed: Vec<_> = (0..4)
                .filter(|k| inside[face[*k]] != inside[face[(k + 1) % 4]])
                .collect();
            if crossed.len() == 4 {
                // Two inside corners across from each other: the surface goes around each. The neighbour decides the same.
                for k in (0..4).filter(|k| inside[face[*k]]) {
                    join(edges[(k + 3) % 4], edges[k]);
                }
            } else if count > 0 && crossed.len() == 2 {
                join(edges[crossed[0]], edges[crossed[1]]);
            }
        }
    }
    sheet
}

impl Mesh {
    pub fn face(&self, triangle: [u32; 3]) -> Point {
        let [a, b, c] = triangle.map(|i| self.points[i as usize]);
        cross(minus(b, a), minus(c, a))
    }

    /// Where two surfaces almost touch, a net can tie them together along an edge that four triangles share.
    /// Break that edge in the middle, and give each surface a middle of its own, a little inside it.
    fn untie(&mut self, step: f32) {
        let mut sides: HashMap<Edge, Vec<u32>> = HashMap::new();
        for (index, [a, b, c]) in self.triangles.iter().enumerate() {
            for edge in [(*a, *b), (*b, *c), (*c, *a)] {
                sides.entry(edge).or_default().push(index as u32);
            }
        }
        let mut tied: Vec<_> = sides
            .iter()
            .filter(|((a, b), these)| a < b && these.len() > 1)
            .map(|(edge, _)| *edge)
            .collect();
        // Sorted, because a map has another order each time.
        tied.sort_unstable();
        // The new middle of an edge, for each triangle that has it.
        let mut broken: BTreeMap<u32, Vec<(Edge, u32)>> = BTreeMap::new();
        for (a, b) in tied {
            let others = sides.get(&(b, a)).map_or(&[][..], |all| &all[..]);
            for pair in self.partners((a, b), &sides[&(a, b)], others) {
                let out = pair
                    .map(|t| unit(self.face(self.triangles[t as usize])))
                    .into_iter()
                    .fold([0.0; 3], |sum, n| [0, 1, 2].map(|k| sum[k] + n[k]));
                let (p, q) = (self.points[a as usize], self.points[b as usize]);
                let out = unit(out);
                let middle = self.points.len() as u32;
                self.points
                    .push([0, 1, 2].map(|k| (p[k] + q[k]) / 2.0 - out[k] * step * 0.1));
                broken.entry(pair[0]).or_default().push(((a, b), middle));
                broken.entry(pair[1]).or_default().push(((b, a), middle));
            }
        }
        for (index, middles) in broken {
            let [a, b, c] = self.triangles[index as usize];
            let mut ring = Vec::with_capacity(6);
            for edge in [(a, b), (b, c), (c, a)] {
                ring.push(edge.0);
                ring.extend(middles.iter().filter(|(e, _)| *e == edge).map(|(_, m)| *m));
            }
            let first = ring.iter().position(|i| ![a, b, c].contains(i));
            ring.rotate_left(first.unwrap_or(0));
            let mut parts = ring[1..].windows(2).map(|two| [ring[0], two[0], two[1]]);
            if let Some(part) = parts.next() {
                self.triangles[index as usize] = part;
            }
            self.triangles.extend(parts);
        }
    }

    /// Which two triangles of a tied edge have the same solid between them. Each has one partner, also where the
    /// surface crosses itself, or the result would be open.
    fn partners(&self, (a, b): Edge, these: &[u32], others: &[u32]) -> Vec<[u32; 2]> {
        let at = |i: u32| self.points[i as usize];
        let axis = unit(minus(at(b), at(a)));
        let apex = |t: u32| {
            let other = self.triangles[t as usize]
                .iter()
                .find(|i| **i != a && **i != b);
            let way = minus(at(*other.unwrap_or(&a)), at(a));
            let along = dot(way, axis);
            unit([0, 1, 2].map(|k| way[k] - axis[k] * along))
        };
        let mut left = others.to_vec();
        let mut pairs = Vec::with_capacity(these.len());
        for this in these {
            // The solid is behind the triangle: turn that way until the next one.
            let zero = apex(*this);
            let quarter = cross(axis, zero);
            let back = |t: u32| {
                let way = apex(t);
                let angle = -dot(way, quarter).atan2(dot(way, zero));
                if angle <= 0.0 {
                    angle + std::f32::consts::TAU
                } else {
                    angle
                }
            };
            let nearest = (0..left.len()).min_by(|s, t| back(left[*s]).total_cmp(&back(left[*t])));
            if let Some(nearest) = nearest {
                pairs.push([*this, left.swap_remove(nearest)]);
            }
        }
        pairs
    }

    pub fn area(&self) -> f32 {
        self.triangles
            .iter()
            .map(|t| length(self.face(*t)) / 2.0)
            .sum()
    }
}

/// What it costs to move a point away from the planes of the triangles that were there.
#[derive(Debug, Clone, Copy, Default)]
struct Planes {
    /// xx, xy, xz, yy, yz, zz, x, y, z, 1
    sums: [f64; 10],
}

impl Planes {
    fn of(normal: Point, on: Point, weight: f64) -> Self {
        let [x, y, z] = normal.map(f64::from);
        let d = -(x * f64::from(on[0]) + y * f64::from(on[1]) + z * f64::from(on[2]));
        Self {
            sums: [
                x * x,
                x * y,
                x * z,
                y * y,
                y * z,
                z * z,
                x * d,
                y * d,
                z * d,
                d * d,
            ]
            .map(|n| n * weight),
        }
    }

    fn plus(&self, other: &Self) -> Self {
        Self {
            sums: std::array::from_fn(|i| self.sums[i] + other.sums[i]),
        }
    }

    fn at(&self, p: Point) -> f64 {
        let [x, y, z] = p.map(f64::from);
        let s = &self.sums;
        (s[0] * x * x
            + s[3] * y * y
            + s[5] * z * z
            + 2.0 * (s[1] * x * y + s[2] * x * z + s[4] * y * z + s[6] * x + s[7] * y + s[8] * z)
            + s[9])
            .max(0.0)
    }

    /// How much surface it stands for.
    fn weight(&self) -> f64 {
        self.sums[0] + self.sums[3] + self.sums[5]
    }

    /// The cheapest point, if there is only one.
    fn best(&self) -> Option<Point> {
        let [a, _, _, d, _, f, ..] = self.sums;
        let size = a + d + f;
        (self.volume().abs() > 1e-3 * size * size * size)
            .then(|| self.solve())
            .flatten()
    }

    fn volume(&self) -> f64 {
        let [a, b, c, d, e, f, ..] = self.sums;
        a * (d * f - e * e) + b * (c * e - b * f) + c * (b * e - c * d)
    }

    fn solve(&self) -> Option<Point> {
        let [a, b, c, d, e, f, x, y, z, _] = self.sums;
        let (p, q, r) = (d * f - e * e, c * e - b * f, b * e - c * d);
        let all = self.volume();
        if all == 0.0 {
            return None;
        }
        let (s, t, u) = (a * f - c * c, b * c - a * e, a * d - b * b);
        Some(
            [
                -(p * x + q * y + r * z) / all,
                -(q * x + s * y + t * z) / all,
                -(r * x + t * y + u * z) / all,
            ]
            .map(|n| n as f32),
        )
    }
}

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

/// The finished surface: each corner has its point, the way the light sees it, and its colour.
#[derive(Default)]
pub struct Corners {
    pub points: Vec<Point>,
    pub normals: Vec<Point>,
    pub colours: Vec<Point>,
    pub triangles: Vec<[u32; 3]>,
}

impl Mesh {
    /// Split the points where the light or the colour must break.
    ///
    /// Each triangle asks `normal` and `colour` a little way (`near`) into itself. On a round place of one colour its
    /// neighbours hear the same; at an edge they do not.
    pub fn corners(
        &self,
        flat: bool,
        near: f32,
        normal: impl Fn(Point) -> Point,
        colour: impl Fn(Point, Point) -> Point,
    ) -> Corners {
        let mut corners = Corners::default();
        let mut known: Vec<Vec<u32>> = vec![vec![]; self.points.len()];
        for triangle in &self.triangles {
            let own = unit(self.face(*triangle));
            let points = triangle.map(|i| self.points[i as usize]);
            let middle = [0, 1, 2].map(|k| points.iter().map(|p| p[k]).sum::<f32>() / 3.0);
            corners.triangles.push(triangle.map(|i| {
                let p = self.points[i as usize];
                let way = minus(middle, p);
                let far = near.min(length(way) * 0.5);
                let way = unit(way);
                let inside = [0, 1, 2].map(|k| p[k] + way[k] * far);
                let normal = (!flat)
                    .then(|| normal(inside))
                    .filter(|exact| dot(*exact, own) > 0.2)
                    .unwrap_or(own);
                let colour = colour(inside, normal);
                let known = &mut known[i as usize];
                let same = known.iter().copied().find(|c| {
                    let c = *c as usize;
                    dot(corners.normals[c], normal) > SAME
                        && length(minus(corners.colours[c], colour)) < SAME_COLOUR
                });
                same.unwrap_or_else(|| {
                    let new = corners.points.len() as u32;
                    corners.points.push(p);
                    corners.normals.push(normal);
                    corners.colours.push(colour);
                    known.push(new);
                    new
                })
            }));
        }
        corners
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn a_box_that_is_too_small_gets_wider() {
        let (mesh, _) = surface([-0.5; 3], [0.7; 3], |p| length(p) - 1.0);
        for k in 0..3 {
            let low = mesh.points.iter().map(|p| p[k]).fold(0.0, f32::min);
            let high = mesh.points.iter().map(|p| p[k]).fold(0.0, f32::max);
            assert!(
                (low + 1.0).abs() < 0.02 && (high - 1.0).abs() < 0.02,
                "{low} {high}"
            );
        }
        assert!(closed(&mesh));
    }

    #[test]
    fn a_shape_without_an_end_is_still_closed() {
        let (mesh, _) = surface([-1.0; 3], [1.0; 3], |p| p[0].hypot(p[2]) - 0.5);
        assert!(!mesh.triangles.is_empty() && closed(&mesh));
    }

    fn closed(mesh: &Mesh) -> bool {
        let edges: HashSet<Edge> = mesh
            .triangles
            .iter()
            .flat_map(|[a, b, c]| [(*a, *b), (*b, *c), (*c, *a)])
            .collect();
        edges.iter().all(|(a, b)| edges.contains(&(*b, *a)))
    }
}
