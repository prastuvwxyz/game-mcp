//! Cuts a terrain into tiles: for each a mesh for near and a simpler one for far, in the colours of the other models.

use std::collections::HashMap;

use anyhow::Result;
use serde::Serialize;

use super::{
    DEEP, Finish, Made, Piece, Point,
    land::{Ground, Kind, Land, noise},
    minus,
    solid::linear,
    vector::{cross, unit},
    view,
};
use crate::domain::{
    effect::Drawn,
    random::{mix, share},
};

/// A far tile has squares of this many cells.
const FAR: usize = 2;
/// How far the water stands out over the shore, so no gap shows.
const OVER: f32 = 0.3;

pub struct Terrain {
    ground: Ground,
    /// Cells on one side of a tile.
    tile: usize,
    water: Option<f32>,
    flat: bool,
    seed: u64,
    normals: Vec<Point>,
    /// How much lower a point is than its neighbours, as a share of a cell. Below 0 it is a rim.
    hollow: Vec<f32>,
    colours: [Point; 5],
    shallow: Point,
    deep: Point,
}

/// What the game reads beside the tiles.
#[derive(Debug, Clone, Serialize)]
pub struct Data {
    /// The whole terrain, one tile and one cell, in metres on one side.
    pub size: f32,
    pub tile: f32,
    pub cell: f32,
    pub low: f32,
    pub high: f32,
    pub water: Option<f32>,
    pub kinds: [Kind; 5],
    pub flats: Vec<Named>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Named {
    pub name: String,
    pub at: Point,
    pub radius: f32,
}

impl Terrain {
    pub fn new(land: &Land) -> Result<Self> {
        let ground = land.ground();
        let colours = land.colours()?;
        let row = ground.cells + 1;
        let mut normals = vec![[0.0; 3]; row * row];
        for (cell, kinds) in ground.kinds.iter().enumerate() {
            let triangles = ground.split(cell % ground.cells, cell / ground.cells, 1);
            for (corners, kind) in triangles.iter().zip(kinds) {
                // The grass at a rim looks up, not half to the side as the cliff below it.
                if *kind != Kind::Cliff {
                    let face = face(corners.map(|i| ground.point(i)));
                    for i in corners {
                        normals[*i] = [0, 1, 2].map(|k| normals[*i][k] + face[k]);
                    }
                }
            }
        }
        let height = |i: usize| ground.point(i)[1];
        let hollow = (0..row * row)
            .map(|i| {
                let (x, z) = (i % row, i / row);
                let last = row - 1;
                let beside = [
                    z * row + x.saturating_sub(1),
                    z * row + (x + 1).min(last),
                    z.saturating_sub(1) * row + x,
                    (z + 1).min(last) * row + x,
                ];
                (beside.iter().map(|i| height(*i)).sum::<f32>() / 4.0 - height(i)) / ground.cell
            })
            .collect();
        Ok(Self {
            tile: (land.tile / land.cell).round() as usize,
            water: land.water,
            flat: land.flat,
            seed: land.seed,
            normals: normals.into_iter().map(unit).collect(),
            hollow,
            colours: colours.ground.map(linear),
            shallow: linear(colours.shallow),
            deep: linear(colours.deep),
            ground,
        })
    }

    /// Tiles on one side.
    pub fn tiles(&self) -> usize {
        self.ground.cells / self.tile
    }

    /// The names of the tiles: 0, 0 is the one that begins in the middle and goes to the right and the front.
    pub fn names(&self) -> impl Iterator<Item = [i32; 2]> + use<> {
        let half = self.tiles() as i32 / 2;
        (-half..half).flat_map(move |z| (-half..half).map(move |x| [x, z]))
    }

    /// A tile, seen from its own corner: put it at `x * tile, 0, z * tile`.
    pub fn near(&self, name: [i32; 2]) -> Made {
        self.made(name, 1)
    }

    /// The same with a quarter of the triangles.
    pub fn far(&self, name: [i32; 2]) -> Made {
        self.made(name, FAR)
    }

    pub fn data(&self, land: &Land) -> Data {
        Data {
            size: land.size,
            tile: land.tile,
            cell: land.cell,
            low: self.ground.low,
            high: self.ground.high,
            water: land.water,
            kinds: Kind::ALL,
            flats: land
                .flats
                .iter()
                .map(|flat| Named {
                    name: flat.name.clone(),
                    at: [
                        flat.at[0],
                        self.ground.height(flat.at).unwrap_or_default(),
                        flat.at[1],
                    ],
                    radius: flat.radius,
                })
                .collect(),
        }
    }

    /// The ground as numbers: for each point its height (2 bytes) and how far it moved (1 byte each for x and z), then
    /// for each cell what its two triangles are
    /// (3 bits each) and how it is cut (1 bit).
    pub fn bytes(&self) -> Vec<u8> {
        let ground = &self.ground;
        let mut bytes: Vec<u8> = ground
            .heights
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect();
        bytes.extend(ground.moved.iter().flatten().map(|n| *n as u8));
        bytes.extend(
            ground
                .kinds
                .iter()
                .zip(&ground.straight)
                .map(|([a, b], straight)| *a as u8 | (*b as u8) << 3 | u8::from(*straight) << 6),
        );
        bytes
    }

    pub fn flooded<'a>(&self, land: &'a Land) -> Vec<&'a str> {
        self.ground.flooded(land)
    }

    pub fn cut_off<'a>(&self, land: &'a Land) -> Vec<&'a str> {
        self.ground.cut_off(land)
    }

    /// The whole terrain from above and from three sides.
    pub fn picture(&self) -> Drawn {
        let pieces = self
            .names()
            .flat_map(|name| {
                let corner = self.corner(name);
                let mut made = self.near(name);
                for p in made.pieces.iter_mut().flat_map(|piece| &mut piece.points) {
                    *p = [0, 1, 2].map(|k| p[k] + corner[k]);
                }
                made.pieces
            })
            .collect();
        view::land(&whole(pieces))
    }

    fn corner(&self, name: [i32; 2]) -> Point {
        let wide = self.tile as f32 * self.ground.cell;
        [name[0] as f32 * wide, 0.0, name[1] as f32 * wide]
    }

    fn made(&self, name: [i32; 2], wide: usize) -> Made {
        let half = self.tiles() as i32 / 2;
        let from = name.map(|n| (n + half) as usize * self.tile);
        let corner = self.corner(name);
        let mut ground = Mesh::new("ground", 1.0, 0.0);
        let mut water = Mesh::new("water", 0.08, 0.25);
        for z in (from[1]..from[1] + self.tile).step_by(wide) {
            for x in (from[0]..from[0] + self.tile).step_by(wide) {
                for (half, corners) in self.ground.split(x, z, wide).into_iter().enumerate() {
                    let at = corners.map(|i| self.ground.point(i));
                    let kind = self.kind([x, z], wide, half, at);
                    let faced = self.flat || kind == Kind::Cliff;
                    let own = unit(face(at));
                    // Each facet of a rock a little lighter or darker: else a cliff looks like a curtain.
                    let tint = if faced {
                        let spread = if kind == Kind::Cliff { 0.26 } else { 0.08 };
                        1.0 + (share(mix(corners[0] as u64 ^ mix(half as u64))) - 0.5) * spread
                    } else {
                        1.0
                    };
                    let triangle = [0, 1, 2].map(|k| {
                        let i = corners[k];
                        let normal = if faced { own } else { self.normals[i] };
                        let key = if faced {
                            Key::Own(ground.piece.points.len(), k)
                        } else {
                            Key::Shared(i, kind)
                        };
                        let colour = self.colour(i, kind).map(|n| (n * tint).min(1.0));
                        ground.corner(key, minus(at[k], corner), normal, colour)
                    });
                    ground.piece.triangles.push(triangle);
                    self.wet(&mut water, corners, corner);
                }
            }
        }
        self.skirt(&mut ground, from, wide, corner);
        whole(
            [ground, water]
                .into_iter()
                .map(|mesh| mesh.piece)
                .filter(|piece| !piece.triangles.is_empty())
                .collect(),
        )
    }

    fn kind(&self, [x, z]: [usize; 2], wide: usize, half: usize, at: [Point; 3]) -> Kind {
        let kinds = |x: usize, z: usize| self.ground.kinds[z * self.ground.cells + x];
        if wide == 1 {
            return kinds(x, z)[half];
        }
        // A large triangle is what most of the small ones are; steep ones are cliffs all the same.
        if unit(face(at))[1] < 0.75 {
            return Kind::Cliff;
        }
        let all: Vec<_> = (0..wide * wide)
            .flat_map(|i| kinds(x + i % wide, z + i / wide))
            .filter(|kind| *kind != Kind::Cliff)
            .collect();
        let count = |kind: Kind| all.iter().filter(|other| **other == kind).count();
        Kind::ALL
            .into_iter()
            .max_by_key(|kind| count(*kind))
            .filter(|kind| count(*kind) > 0)
            .unwrap_or(Kind::Cliff)
    }

    fn colour(&self, i: usize, kind: Kind) -> Point {
        let own = self.colours[kind as usize];
        let hollow = self.hollow[i].clamp(-1.0, 1.0);
        // Deeper at the foot of a cliff, lighter at its rim: as the parts of a model.
        let (foot, rim) = if kind == Kind::Cliff {
            (0.75, 0.25)
        } else {
            (0.45, 0.12)
        };
        let deep = hollow.max(0.0) * foot;
        let light = 1.0 + (-hollow).max(0.0) * rim;
        let p = self.ground.point(i);
        let under = self
            .water
            .map_or(0.0, |water| ((water - p[1]) / 5.0).clamp(0.0, 0.85));
        // Higher ground is a little warmer and lighter, so steps differ also from far above.
        let up = (p[1] - self.ground.low) / (self.ground.high - self.ground.low);
        // Large soft spots, or a meadow is one plain colour.
        let spots = |size, layer| noise(self.seed, [p[0], p[2]], size, layer) - 0.5;
        let spot = spots(38.0, 20) * 0.5 + spots(11.0, 21) * 0.25;
        let warm = [
            0.82 + 0.36 * up + spot,
            0.86 + 0.24 * up + spot * 0.5,
            0.95 + 0.05 * up + spot * 0.2,
        ];
        [0, 1, 2].map(|k| {
            let n = own[k] * light * (1.0 - deep * (1.0 - DEEP[k])) * warm[k];
            (n + (self.deep[k] * 0.6 - n) * under).min(1.0)
        })
    }

    /// Water over a triangle, if any of it is under water.
    fn wet(&self, mesh: &mut Mesh, corners: [usize; 3], corner: Point) {
        let Some(water) = self.water else {
            return;
        };
        let points = corners.map(|i| self.ground.point(i));
        if points.iter().all(|p| p[1] > water + OVER) {
            return;
        }
        let triangle = [0, 1, 2].map(|k| {
            let p = points[k];
            let depth = ((water - p[1]) / 4.0).clamp(0.0, 1.0);
            let colour =
                [0, 1, 2].map(|k| self.shallow[k] + (self.deep[k] - self.shallow[k]) * depth);
            mesh.corner(
                Key::Shared(corners[k], Kind::Sand),
                minus([p[0], water, p[2]], corner),
                [0.0, 1.0, 0.0],
                colour,
            )
        });
        mesh.piece.triangles.push(triangle);
    }

    /// A wall down from each side: a near tile beside a far one would show gaps.
    fn skirt(&self, mesh: &mut Mesh, from: [usize; 2], wide: usize, corner: Point) {
        let (row, count) = (self.ground.cells + 1, self.tile);
        let at = |x: usize, z: usize| (from[1] + z) * row + from[0] + x;
        // Each side in the order in which its wall looks out.
        let sides: [Box<dyn Fn(usize) -> usize>; 4] = [
            Box::new(|n| at(count - n, 0)),
            Box::new(|n| at(n, count)),
            Box::new(|n| at(0, n)),
            Box::new(|n| at(count, count - n)),
        ];
        for side in &sides {
            let height = |n: usize| self.ground.point(side(n))[1];
            let gap = (0..count)
                .step_by(FAR)
                .flat_map(|n| (1..FAR).map(move |k| (n, k)))
                .map(|(n, k)| {
                    let share = k as f32 / FAR as f32;
                    let line = height(n) + (height(n + FAR) - height(n)) * share;
                    (line - height(n + k)).abs()
                })
                .fold(0.0, f32::max);
            // Points also move along the side, so a steep one needs a little more.
            let down = gap * 1.5 + self.ground.cell * 0.1;
            let wall: Vec<_> = (0..=count)
                .step_by(wide)
                .map(|n| {
                    let i = side(n);
                    let p = minus(self.ground.point(i), corner);
                    let kind = self.beside(i);
                    let colour = self.colour(i, kind);
                    [p, [p[0], p[1] - down, p[2]]].map(|p| {
                        let key = Key::Own(mesh.piece.points.len(), 0);
                        mesh.corner(key, p, self.normals[i], colour)
                    })
                })
                .collect();
            for two in wall.windows(2) {
                let [[a, b], [c, d]] = [two[0], two[1]];
                mesh.piece.triangles.extend([[a, b, d], [a, d, c]]);
            }
        }
    }

    /// What the ground is at a point.
    fn beside(&self, i: usize) -> Kind {
        let (row, last) = (self.ground.cells + 1, self.ground.cells - 1);
        self.ground.kinds[(i / row).min(last) * self.ground.cells + (i % row).min(last)][0]
    }
}

/// Which corners may be one: the same point with the same ground, or one of a facet.
#[derive(PartialEq, Eq, Hash)]
enum Key {
    Shared(usize, Kind),
    Own(usize, usize),
}

struct Mesh {
    piece: Piece,
    known: HashMap<Key, u32>,
}

impl Mesh {
    fn new(name: &str, rough: f32, clear: f32) -> Self {
        Self {
            piece: Piece {
                name: name.into(),
                part: name.into(),
                finish: Finish {
                    metal: 0.0,
                    rough,
                    glow: [0.0; 3],
                    clear,
                },
                points: Vec::new(),
                normals: Vec::new(),
                colours: Vec::new(),
                skins: Vec::new(),
                triangles: Vec::new(),
                off: 0.0,
            },
            known: HashMap::new(),
        }
    }

    fn corner(&mut self, key: Key, point: Point, normal: Point, colour: Point) -> u32 {
        let piece = &mut self.piece;
        *self.known.entry(key).or_insert_with(|| {
            piece.points.push(point);
            piece.normals.push(normal);
            piece.colours.push(colour);
            piece.points.len() as u32 - 1
        })
    }
}

/// Twice the area of a triangle, in the direction it looks.
fn face([a, b, c]: [Point; 3]) -> Point {
    cross(minus(b, a), minus(c, a))
}

fn whole(pieces: Vec<Piece>) -> Made {
    Made {
        pieces,
        bones: Vec::new(),
        clips: Vec::new(),
        split: true,
        flicker: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ISLAND: &str = include_str!("../../../examples/terrains/island.json");

    fn island() -> (Land, Terrain) {
        let land = Land::read(ISLAND).unwrap();
        let terrain = Terrain::new(&land).unwrap();
        (land, terrain)
    }

    /// The corners on one side of a tile that are drawn on top, not the feet of its skirt.
    fn side(made: &Made, k: usize, at: f32) -> Vec<[i32; 3]> {
        let ground = &made.pieces[0];
        let mut top = HashMap::new();
        for p in ground.points.iter().filter(|p| (p[k] - at).abs() < 0.6) {
            let place = [p[0], p[2]].map(|n| (n * 1000.0).round() as i32);
            let high = top.entry(place).or_insert(p[1]);
            *high = high.max(p[1]);
        }
        let mut all: Vec<_> = top
            .into_iter()
            .map(|([x, z], y)| [x, (y * 1000.0).round() as i32, z])
            .collect();
        all.sort_unstable();
        all
    }

    #[test]
    fn tiles_meet_exactly() {
        let (_, terrain) = island();
        for made in [Terrain::near, Terrain::far] {
            let left = side(&made(&terrain, [-1, 0]), 0, 64.0);
            let right = side(&made(&terrain, [0, 0]), 0, 0.0);
            let moved: Vec<_> = left.iter().map(|[x, y, z]| [x - 64_000, *y, *z]).collect();
            assert!(right.len() >= 17);
            assert_eq!(moved, right);
        }
        // A far tile beside a near one: its corners are some of the other's, on the same straight line.
        let near = side(&terrain.near([0, 0]), 0, 0.0);
        let far = side(&terrain.far([0, 0]), 0, 0.0);
        assert!(near.iter().all(|p| p[0] == 0) && far.iter().all(|p| near.contains(p)));
    }

    #[test]
    fn no_triangle_of_the_ground_looks_down_and_the_far_tile_is_lighter() {
        let (_, terrain) = island();
        let most = 32 * 32 * 2;
        for name in terrain.names() {
            let near = terrain.near(name);
            let ground = &near.pieces[0];
            assert!(
                ground.triangles[..most]
                    .iter()
                    .all(|t| { face(t.map(|i| ground.points[i as usize]))[1] > 0.0 })
            );
            let far = terrain.far(name).pieces[0].triangles.len();
            assert!(far * 3 < ground.triangles.len(), "{far}");
        }
    }

    #[test]
    fn the_height_is_that_of_the_triangle_drawn_there() {
        let (_, terrain) = island();
        let made = terrain.near([-1, -1]);
        for t in made.pieces[0].triangles[..2048].iter().step_by(7) {
            let at = t.map(|i| made.pieces[0].points[i as usize]);
            let middle = [0, 1, 2].map(|k| (at[0][k] + at[1][k] + at[2][k]) / 3.0);
            let found = terrain.ground.height([middle[0] - 64.0, middle[2] - 64.0]);
            assert!(
                (found.unwrap() - middle[1]).abs() < 0.01,
                "{found:?} {middle:?}"
            );
        }
        assert_eq!(terrain.ground.height([200.0, 0.0]), None);
    }

    #[test]
    fn a_place_behind_a_cliff_is_told_until_a_path_leads_there() {
        let hill = |open: f32, paths: &str| {
            let land = Land::read(&format!(
                r#"{{"size": 128, "hills": {{"size": 90, "height": 0}}, "steps": {{"height": 6, "open": {open}}},
                    "mounds": [{{"at": [30, 0], "radius": 30, "height": 14}}],
                    "flats": [{{"name": "start", "at": [-40, 0], "radius": 8}}, {{"name": "top", "at": [30, 0], "radius": 4}}],
                    "paths": [{paths}]}}"#
            ))
            .unwrap();
            let terrain = Terrain::new(&land).unwrap();
            terrain.cut_off(&land).join(", ")
        };
        assert_eq!(hill(0.0, ""), "top");
        assert_eq!(hill(0.0, r#"{"through": [[-40, 0], [30, 0]]}"#), "");
        assert_eq!(hill(1.0, ""), "");
    }

    #[test]
    fn a_place_under_water_is_told() {
        let land = Land::read(
            r#"{"size": 128, "water": 5, "hills": {"size": 90, "height": 0}, "flats": [
                {"name": "lake", "at": [0, 0], "radius": 5}, {"name": "hut", "at": [30, 0], "radius": 5, "height": 7}]}"#,
        )
        .unwrap();
        assert_eq!(Terrain::new(&land).unwrap().flooded(&land), ["lake"]);
    }

    #[test]
    fn an_island_has_water_on_all_sides_and_the_same_recipe_gives_the_same_land() {
        let (_, terrain) = island();
        let row = terrain.ground.cells + 1;
        for n in 0..row {
            for i in [n, n * row, row * (row - 1) + n, n * row + row - 1] {
                assert!(terrain.ground.point(i)[1] < -1.0);
            }
        }
        assert!(terrain.bytes() == island().1.bytes());
    }

    #[test]
    fn a_wrong_recipe_is_refused_with_what_to_do() {
        for (recipe, says) in [
            (r#"{"size": 100}"#, "even number of tiles"),
            (r#"{"size": 128, "cell": 3}"#, "even number"),
            (r#"{"size": 128, "island": 30}"#, "needs `water`"),
            (r#"{"size": 8192}"#, "at most 1024 cells"),
            (r#"{"size": 128, "water": 1e30}"#, "too much"),
            (
                r##"{"size": 128, "colours": {"lava": "#ff0000"}}"##,
                "no colour lava",
            ),
            (
                r#"{"size": 128, "paths": [{"through": [[0, 0], [9, 9]], "width": 1}]}"#,
                "narrower than a cell",
            ),
        ] {
            let error = format!("{:#}", Land::read(recipe).unwrap_err());
            assert!(error.contains(says), "{error}");
        }
    }
}
