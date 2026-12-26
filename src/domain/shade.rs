//! What a normal map does to the light on a mesh: does it show the triangles, or dents?
//!
//! One pass over the map: for each pixel the direction the game shades with, then a look at its
//! neighbours. Two defects of a bad bake cannot be seen in the triangles, only here.

use std::io::Cursor;

use anyhow::{Context, Result, ensure};
use serde::Serialize;

type Direction = [f32; 3];

/// Pixels of a map that is read.
const MAX_PIXELS: usize = 4096 * 4096;
/// Fewer neighbours than this say nothing.
const ENOUGH: usize = 400;
/// How far away the neighbours are that a pixel is compared with, as shares of the map: a dent is
/// smaller than its reach, a fold is longer.
const REACHES: [usize; 3] = [512, 170, 85];
/// Neighbours on opposite sides that differ less, in degrees, are one smooth surface.
const SMOOTH: f32 = 15.0;
/// A pixel that leans away more than this, in degrees, from a smooth surface is in a dent.
const DENT: f32 = 10.0;

/// How the light breaks. Measured over the pixels that triangles use.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Relief {
    /// How much more the light turns at the edge of a triangle than inside it, in degrees.
    pub facets: f32,
    /// Pixels that lean away from a smooth surface around them, for each 1000.
    pub dents: f32,
}

impl Relief {
    /// From here on the triangles can be seen.
    pub const FACETS: f32 = 3.0;
    /// From here on the surface looks pitted. Measured on real hair: 4.1 when it was, 0.2 after repair.
    pub const DENTS: f32 = 3.0;
}

/// One mesh with its map; the lists have one entry for each vertex.
pub struct Relieved<'a> {
    pub points: &'a [Direction],
    pub normals: &'a [Direction],
    pub uv: &'a [[f32; 2]],
    pub triangles: &'a [[u32; 3]],
}

/// A picture of directions.
pub struct Map {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 3]>,
}

impl Map {
    /// `None` when it is not a PNG.
    pub fn read(bytes: &[u8]) -> Result<Option<Self>> {
        if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Ok(None);
        }
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().context("not a PNG picture")?;
        let (width, height) = (reader.info().width as usize, reader.info().height as usize);
        ensure!(
            width.saturating_mul(height) <= MAX_PIXELS,
            "a normal map of {width}x{height} is too large to check"
        );
        let size = reader
            .output_buffer_size()
            .context("a normal map is too large to check")?;
        let mut data = vec![0; size];
        let frame = reader
            .next_frame(&mut data)
            .context("a normal map is broken")?;
        let colours = frame.color_type.samples();
        if colours < 3 {
            return Ok(None);
        }
        Ok(Some(Self {
            width,
            height,
            pixels: data
                .chunks_exact(colours)
                .map(|p| [p[0], p[1], p[2]])
                .collect(),
        }))
    }
}

/// `None` when the mesh uses too little of the map to say anything.
pub fn relief(mesh: &Relieved, map: &Map) -> Option<Relief> {
    let light = Light::on(mesh, map);
    let mut inside = Angles::default();
    let mut across = Angles::default();
    let (mut looked, mut dents) = (0_usize, 0_usize);
    let reaches = REACHES.map(|share| (map.width.max(map.height) / share).max(1));
    for y in 0..map.height {
        for x in 0..map.width {
            let Some((here, owner)) = light.at(x, y) else {
                continue;
            };
            for (there, other) in [light.at(x + 1, y), light.at(x, y + 1)]
                .into_iter()
                .flatten()
            {
                if owner == other {
                    inside.add(between(here, there));
                } else if touch(mesh.triangles[owner], mesh.triangles[other]) {
                    across.add(between(here, there));
                }
            }
            looked += 1;
            dents += usize::from(
                reaches
                    .iter()
                    .any(|&far| light.leans(x, y, far).is_some_and(|leans| leans > DENT)),
            );
        }
    }
    (inside.count >= ENOUGH && across.count >= ENOUGH && looked >= ENOUGH).then(|| Relief {
        facets: tenths((across.most() - inside.most()).max(0.0)),
        dents: tenths(dents as f32 * 1000.0 / looked as f32),
    })
}

/// The direction of the light on every pixel, and the triangle it belongs to.
struct Light {
    width: usize,
    height: usize,
    pixels: Vec<(Direction, u32)>,
}

const NOTHING: u32 = u32::MAX;

impl Light {
    fn on(mesh: &Relieved, map: &Map) -> Self {
        let mut light = Self {
            width: map.width,
            height: map.height,
            pixels: vec![([0.0; 3], NOTHING); map.width * map.height],
        };
        let frames = frames(mesh);
        for (owner, corners) in mesh.triangles.iter().enumerate() {
            light.draw(mesh, map, &frames, *corners, owner as u32);
        }
        light
    }

    fn draw(
        &mut self,
        mesh: &Relieved,
        map: &Map,
        frames: &[Frame],
        corners: [u32; 3],
        owner: u32,
    ) {
        let corners = corners.map(|i| i as usize);
        // In pixels, with the middle of a pixel at a whole number.
        let [a, b, c] = corners.map(|i| {
            let [u, v] = mesh.uv[i];
            [u * self.width as f32 - 0.5, v * self.height as f32 - 0.5]
        });
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if !area.is_finite() || area.abs() < 1e-9 {
            return;
        }
        // Outside 0 to 1 the map repeats; such a mesh shares its pixels, so only one copy counts.
        let span = |axis: usize, size: usize| {
            let low = a[axis].min(b[axis]).min(c[axis]).ceil().max(0.0) as usize;
            let high = a[axis].max(b[axis]).max(c[axis]).floor() + 1.0;
            low..(high.max(0.0) as usize).min(size)
        };
        for y in span(1, self.height) {
            for x in span(0, self.width) {
                let (px, py) = (x as f32 - a[0], y as f32 - a[1]);
                let v = (px * (c[1] - a[1]) - (c[0] - a[0]) * py) / area;
                let w = ((b[0] - a[0]) * py - px * (b[1] - a[1])) / area;
                if v < 0.0 || w < 0.0 || v + w > 1.0 {
                    continue;
                }
                let parts = [1.0 - v - w, v, w];
                let mix = |of: &dyn Fn(usize) -> Direction| {
                    let [a, b, c] = corners.map(of);
                    [0, 1, 2].map(|k| a[k] * parts[0] + b[k] * parts[1] + c[k] * parts[2])
                };
                let up = mix(&|i| mesh.normals[i]);
                let along = mix(&|i| frames[i].along);
                let side = cross(up, along).map(|n| n * frames[corners[0]].hand);
                let [r, g, b] = map.pixels[y * self.width + x].map(|n| f32::from(n) / 127.5 - 1.0);
                self.pixels[y * self.width + x] = (
                    unit([0, 1, 2].map(|k| along[k] * r + side[k] * g + up[k] * b)),
                    owner,
                );
            }
        }
    }

    fn at(&self, x: usize, y: usize) -> Option<(Direction, usize)> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let (direction, owner) = self.pixels[y * self.width + x];
        (owner != NOTHING).then_some((direction, owner as usize))
    }

    /// How far a pixel leans from its four far neighbours, in degrees, when each pair of opposite
    /// ones agrees. Along a fold one pair looks like the pixel itself, so a fold never counts.
    fn leans(&self, x: usize, y: usize, far: usize) -> Option<f32> {
        let (here, _) = self.at(x, y)?;
        let pairs = [
            (self.at(x.checked_sub(far)?, y)?.0, self.at(x + far, y)?.0),
            (self.at(x, y.checked_sub(far)?)?.0, self.at(x, y + far)?.0),
        ];
        Some(
            pairs
                .into_iter()
                .map(|(one, two)| {
                    if between(one, two) > SMOOTH {
                        return 0.0;
                    }
                    between(here, unit([0, 1, 2].map(|k| one[k] + two[k])))
                })
                .fold(f32::INFINITY, f32::min),
        )
    }
}

/// The direction in which the picture runs to the right over the surface, at one vertex.
#[derive(Clone, Copy)]
struct Frame {
    along: Direction,
    /// -1 where the picture is mirrored.
    hand: f32,
}

fn frames(mesh: &Relieved) -> Vec<Frame> {
    let mut sums = vec![([0.0; 3], 0.0_f32); mesh.points.len()];
    for corners in mesh.triangles {
        let corners = corners.map(|i| i as usize);
        let [p, q, r] = corners.map(|i| mesh.points[i]);
        let [a, b, c] = corners.map(|i| mesh.uv[i]);
        let (e, f) = (minus(q, p), minus(r, p));
        // Up in the picture is towards smaller v.
        let (du, dv) = ([b[0] - a[0], c[0] - a[0]], [a[1] - b[1], a[1] - c[1]]);
        let turn = du[0] * dv[1] - du[1] * dv[0];
        if turn == 0.0 || !turn.is_finite() {
            continue;
        }
        let along = unit([0, 1, 2].map(|k| (e[k] * dv[1] - f[k] * dv[0]) * turn.signum()));
        for (corner, i) in corners.into_iter().enumerate() {
            let [here, next, last] = [0, 1, 2].map(|k| [p, q, r][(corner + k) % 3]);
            let weight = between(unit(minus(next, here)), unit(minus(last, here)));
            let (sum, hand) = &mut sums[i];
            *sum = [0, 1, 2].map(|k| sum[k] + along[k] * weight);
            *hand += weight * turn.signum();
        }
    }
    sums.iter()
        .zip(mesh.normals)
        .map(|((sum, hand), &up)| Frame {
            along: unit(minus(*sum, up.map(|n| n * dot(*sum, up)))),
            hand: if *hand < 0.0 { -1.0 } else { 1.0 },
        })
        .collect()
}

/// Counts of angles in steps of a tenth of a degree: millions of them, without a sort.
struct Angles {
    counts: Vec<usize>,
    count: usize,
}

impl Default for Angles {
    fn default() -> Self {
        Self {
            counts: vec![0; 1801],
            count: 0,
        }
    }
}

impl Angles {
    fn add(&mut self, degrees: f32) {
        self.counts[((degrees * 10.0) as usize).min(1800)] += 1;
        self.count += 1;
    }

    /// Three of four angles are not larger. Not the middle one: the two halves of a flat square
    /// share an edge too, and there the light never jumps.
    fn most(&self) -> f32 {
        let mut seen = 0;
        let step = self.counts.iter().position(|count| {
            seen += count;
            seen * 4 >= self.count * 3
        });
        step.unwrap_or(0) as f32 / 10.0
    }
}

/// Do two triangles share an edge? Vertices at a seam of the texture are not shared.
fn touch(a: [u32; 3], b: [u32; 3]) -> bool {
    a.iter().filter(|corner| b.contains(corner)).count() == 2
}

/// The angle between two directions of length 1, in degrees.
fn between(a: Direction, b: Direction) -> f32 {
    let half = length(minus(a, b)) / 2.0;
    2.0 * half.min(1.0).asin().to_degrees()
}

fn dot(a: Direction, b: Direction) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Direction, b: Direction) -> Direction {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn minus(a: Direction, b: Direction) -> Direction {
    [0, 1, 2].map(|k| a[k] - b[k])
}

fn length(a: Direction) -> f32 {
    dot(a, a).sqrt()
}

fn unit(a: Direction) -> Direction {
    let long = length(a);
    if long > 0.0 { a.map(|n| n / long) } else { a }
}

fn tenths(n: f32) -> f32 {
    (n * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: usize = 256;
    const CELLS: u32 = 8;

    struct Dome {
        points: Vec<Direction>,
        normals: Vec<Direction>,
        uv: Vec<[f32; 2]>,
        triangles: Vec<[u32; 3]>,
    }

    impl Dome {
        /// A square that fills the picture; `bend` 0 is flat. Seen from above, x runs with u and
        /// y runs up the picture.
        fn new(bend: f32) -> Self {
            let mut dome = Self {
                points: Vec::new(),
                normals: Vec::new(),
                uv: Vec::new(),
                triangles: Vec::new(),
            };
            for row in 0..=CELLS {
                for column in 0..=CELLS {
                    let [u, v] = [column, row].map(|n| n as f32 / CELLS as f32);
                    let (x, y) = (u - 0.5, 0.5 - v);
                    dome.points.push([x, y, -bend * (x * x + y * y)]);
                    dome.normals
                        .push(unit([2.0 * bend * x, 2.0 * bend * y, 1.0]));
                    dome.uv.push([u, v]);
                }
            }
            for row in 0..CELLS {
                for column in 0..CELLS {
                    let a = row * (CELLS + 1) + column;
                    let c = a + CELLS + 1;
                    dome.triangles.extend([[a, c, a + 1], [a + 1, c, c + 1]]);
                }
            }
            dome
        }

        fn mesh(&self) -> Relieved<'_> {
            Relieved {
                points: &self.points,
                normals: &self.normals,
                uv: &self.uv,
                triangles: &self.triangles,
            }
        }

        /// The map a bake against flat triangles leaves behind.
        fn flat(&self) -> Map {
            let mesh = self.mesh();
            let frames = frames(&mesh);
            painted(|x, y| {
                let (column, row) = (x / (SIDE / 8), y / (SIDE / 8));
                let lower = x % (SIDE / 8) + y % (SIDE / 8) >= SIDE / 8;
                let corners =
                    self.triangles[(row * 8 + column) * 2 + usize::from(lower)].map(|i| i as usize);
                let [p, q, r] = corners.map(|i| self.points[i]);
                let face = unit(cross(minus(q, p), minus(r, p)));
                let [u, v] = [x, y].map(|n| (n as f32 + 0.5) / SIDE as f32);
                let up = unit([2.0 * (u - 0.5), 2.0 * (0.5 - v), 1.0]);
                let along = frames[corners[0]].along;
                let along = unit(minus(along, up.map(|n| n * dot(along, up))));
                [dot(face, along), dot(face, cross(up, along)), dot(face, up)]
            })
        }
    }

    fn painted(paint: impl Fn(usize, usize) -> Direction) -> Map {
        Map {
            width: SIDE,
            height: SIDE,
            pixels: (0..SIDE * SIDE)
                .map(|i| paint(i % SIDE, i / SIDE).map(|n| ((n + 1.0) * 127.5).round() as u8))
                .collect(),
        }
    }

    const UP: Direction = [0.0, 0.0, 1.0];

    #[test]
    fn red_leans_to_the_right_of_the_picture_and_green_to_its_top() {
        let mut flat = Dome::new(0.0);
        let map = painted(|_, _| [0.6, 0.3, 0.74]);
        let lit = |dome: &Dome| Light::on(&dome.mesh(), &map).at(99, 60).unwrap().0;
        let [x, y, z] = lit(&flat);
        assert!((x - 0.6).abs() < 0.02 && (y - 0.3).abs() < 0.02 && z > 0.7);
        // The same picture on the mirrored shape: x turns round, and up is still up.
        for point in &mut flat.points {
            point[0] = -point[0];
        }
        for corners in &mut flat.triangles {
            corners.swap(1, 2);
        }
        let [x, y, z] = lit(&flat);
        assert!((x + 0.6).abs() < 0.02 && (y - 0.3).abs() < 0.02 && z > 0.7);
    }

    #[test]
    fn a_smooth_dome_is_clean_and_one_baked_flat_shows_its_triangles() {
        let dome = Dome::new(1.0);
        let clean = relief(&dome.mesh(), &painted(|_, _| UP)).unwrap();
        assert!(clean.facets < 1.0 && clean.dents == 0.0, "{clean:?}");
        let flat = relief(&dome.mesh(), &dome.flat()).unwrap();
        assert!(flat.facets >= Relief::FACETS, "{flat:?}");
    }

    #[test]
    fn dents_are_counted_and_a_fold_is_not() {
        let dome = Dome::new(0.5);
        let lean = [0.7, 0.0, 0.714];
        let fold = painted(|x, _| if x % 32 < 2 { lean } else { UP });
        let folded = relief(&dome.mesh(), &fold).unwrap();
        assert_eq!(folded.dents, 0.0, "{folded:?}");
        let dents = painted(|x, y| if x % 8 == 0 && y % 8 == 0 { lean } else { UP });
        let dented = relief(&dome.mesh(), &dents).unwrap();
        assert!(dented.dents >= Relief::DENTS, "{dented:?}");
    }

    #[test]
    fn a_picture_that_is_not_a_png_or_is_broken_is_no_panic() {
        assert!(Map::read(&[0xff, 0xd8, 0xff]).unwrap().is_none());
        assert!(Map::read(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR").is_err());
    }
}
