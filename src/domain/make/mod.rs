//! Makes a light 3D model from a recipe: simple forms that melt together, colours, and clips that move the parts.
//!
//! The same recipe always gives the same model.

mod bone;
mod glb;
mod land;
mod lighter;
mod mesh;
mod recipe;
mod shape;
mod solid;
mod terrain;
mod vector;
mod view;

use anyhow::{Context, Result, ensure};
use serde::Serialize;

pub use land::Land;
pub use recipe::Recipe;
pub use terrain::{Data, Terrain};
pub use view::Shot;

use self::{
    bone::{Bone, Skin, along, mirror},
    lighter::{Dense, lighter},
    mesh::surface,
    recipe::{Clip, Part, Side},
    solid::Solid,
    vector::{Point, dot, minus},
};
use super::effect::Drawn;

/// How far a corner sees whether other surfaces are near, as a share of the model.
const NEAR: f32 = 0.08;

/// A surface may lie this far from the shape in the recipe, as a share of the size of its part.
const FAR: f32 = 0.03;

/// What is left of each colour at the foot of a part. Less green than red and blue: red goes to purple, yellow to
/// orange, green to teal, as painters do it, and not only darker.
const DEEP: Point = [0.42, 0.28, 0.5];

/// Faces closer than this share of the model fight for the same pixels from game distance.
const SAME_PLACE: f32 = 0.0008;

/// A finished model, not yet a file.
pub struct Made {
    pieces: Vec<Piece>,
    bones: Vec<Bone>,
    clips: Vec<(String, Clip)>,
    split: bool,
    flicker: Vec<[String; 2]>,
}

/// One part; a twin gives two.
struct Piece {
    name: String,
    /// The same for both sides of a twin.
    part: String,
    finish: Finish,
    points: Vec<Point>,
    normals: Vec<Point>,
    colours: Vec<Point>,
    skins: Vec<Skin>,
    triangles: Vec<[u32; 3]>,
    /// How far its surface is from the recipe, as a share of the part.
    off: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Finish {
    metal: f32,
    rough: f32,
    /// The light it gives, for each colour.
    glow: Point,
    /// How much one sees through it, 0 to 1.
    clear: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct About {
    pub triangles: usize,
    /// Width, height and depth in metres.
    pub size: Point,
    pub parts: Vec<(String, usize)>,
    /// Parts whose surface is not where the recipe says, and how far off, as a share of the part. More triangles
    /// for the model or `detail` for the part repairs it.
    pub off: Vec<(String, f32)>,
    /// Pairs of parts with a face in the same place, looking the same way. They flicker in a game.
    pub flicker: Vec<[String; 2]>,
    pub clips: Vec<String>,
    /// The second at which the strike of a clip lands: for the sound, the spark and the damage.
    pub lands: Vec<(String, f32)>,
}

impl Recipe {
    /// `triangles`: most of the whole model, in place of what the recipe says.
    pub fn read(text: &str, triangles: Option<usize>) -> Result<Self> {
        let mut recipe: Self = serde_json::from_str(text).context("the recipe is not right")?;
        recipe.triangles = triangles.unwrap_or(recipe.triangles);
        recipe.check()?;
        Ok(recipe)
    }

    pub fn make(&self) -> Result<Made> {
        let solids = self
            .parts
            .iter()
            .map(Solid::new)
            .collect::<Result<Vec<_>>>()?;
        let nets: Vec<_> = solids
            .iter()
            .map(|solid| surface(solid.low, solid.high, |p| solid.distance(p)))
            .collect();
        for ((mesh, _), part) in nets.iter().zip(&self.parts) {
            ensure!(
                !mesh.triangles.is_empty(),
                "nothing is left of part {}: a `cut` or `keep` takes all of it, or it is too thin for its length",
                part.name
            );
        }
        let dense = nets
            .iter()
            .zip(&solids)
            .zip(&self.parts)
            .map(|(((mesh, _), solid), part)| (mesh, solid, part, part.joints()))
            .map(|(mesh, solid, part, joints)| Dense {
                mesh: mesh.clone(),
                colours: mesh.points.iter().map(|p| solid.colour(*p)).collect(),
                along: mesh.points.iter().map(|p| along(&joints, *p)).collect(),
                detail: part.detail,
                copies: 1 + usize::from(part.twin),
            })
            .collect();
        let light = lighter(dense, self.triangles);

        let size = solids.iter().fold(0.0f32, |size, solid| {
            (0..3).fold(size, |size, k| size.max(solid.high[k] - solid.low[k]))
        });
        let mut pieces: Vec<Piece> = Vec::new();
        let mut bones: Vec<Bone> = Vec::new();
        // The first bone and the joints of each side of a part.
        let mut chains: Vec<(&str, bool, usize, Vec<Point>)> = Vec::new();
        // A loop: a part looks up its parent among the ones before it.
        for (index, part) in self.parts.iter().enumerate() {
            let (solid, step) = (&solids[index], nets[index].1);
            let heights = || light[index].points.iter().map(|p| p[1]);
            let (foot, top) = (
                heights().fold(f32::INFINITY, f32::min),
                heights().fold(f32::NEG_INFINITY, f32::max),
            );
            let corners = light[index].corners(
                part.flat,
                step * 3.0,
                |p| solid.normal(p, step * 0.1),
                |p, normal| {
                    let light = self.shaded(&solids, index, p, normal, size * NEAR);
                    let down = (top - p[1]) / (top - foot).max(1e-6);
                    let deep = self.fade * down.clamp(0.0, 1.0);
                    [0, 1, 2].map(|k| light[k] * (1.0 - deep * (1.0 - DEEP[k])))
                },
            );
            let off = off(&light[index], solid);
            let own = Side::of(part.pivot()[0]);
            let sides = if part.twin {
                vec![(Some(own), false), (Some(own.other()), true)]
            } else {
                vec![(None, false)]
            };
            for (side, mirrored) in sides {
                let place = |p: Point| mirror(p, mirrored);
                let joints: Vec<_> = part.joints().into_iter().map(place).collect();
                // A twin hangs on the same side of its parent, if the parent is a twin too, and on the nearest bone. A
                // single part hangs on the side it is nearer to: a shield on one arm, a sword on the other.
                let parent = part.parent.as_ref().and_then(|parent| {
                    let of = |chain: &&(&str, bool, usize, Vec<Point>)| chain.0 == parent;
                    chains
                        .iter()
                        .filter(of)
                        .filter(|chain| !part.twin || chain.1 == mirrored)
                        .min_by(|a, b| away(&a.3, joints[0]).total_cmp(&away(&b.3, joints[0])))
                        .or_else(|| chains.iter().find(of))
                        .map(|(_, _, first, all)| Skin::of(all, *first, joints[0]).main())
                });
                let first = bones.len();
                bones.extend(Bone::chain(part, side, mirrored, parent, first));
                let points: Vec<_> = corners.points.iter().map(|p| place(*p)).collect();
                pieces.push(Piece {
                    name: side.map_or(part.name.clone(), |side| side.name(&part.name)),
                    part: part.name.clone(),
                    finish: Finish::of(part)?,
                    skins: points
                        .iter()
                        .map(|p| Skin::of(&joints, first, *p))
                        .collect(),
                    points,
                    normals: corners.normals.iter().map(|n| place(*n)).collect(),
                    off,
                    colours: corners.colours.clone(),
                    triangles: corners
                        .triangles
                        .iter()
                        .map(|t| if mirrored { [t[0], t[2], t[1]] } else { *t })
                        .collect(),
                });
                chains.push((&part.name, mirrored, first, joints));
            }
        }
        Ok(Made {
            pieces,
            bones,
            clips: self
                .clips
                .iter()
                .map(|(name, clip)| (name.clone(), clip.clone()))
                .collect(),
            split: self.split,
            flicker: self.flicker(&solids, &light, size),
        })
    }

    fn flicker(&self, solids: &[Solid], light: &[mesh::Mesh], size: f32) -> Vec<[String; 2]> {
        // Three places near the corners and the middle: in the same place all over, not only where two parts cross.
        const PLACES: [Point; 4] = [
            [0.7, 0.15, 0.15],
            [0.15, 0.7, 0.15],
            [0.15, 0.15, 0.7],
            [0.34, 0.33, 0.33],
        ];
        let near = size * SAME_PLACE;
        let shared = |mesh: &mesh::Mesh, solid: &Solid| -> f32 {
            mesh.triangles
                .iter()
                .filter(|t| {
                    let corners = t.map(|i| mesh.points[i as usize]);
                    let own = vector::unit(mesh.face(**t));
                    PLACES.iter().all(|share| {
                        let p = [0, 1, 2]
                            .map(|k| (0..3).map(|i| corners[i][k] * share[i]).sum::<f32>());
                        solid.outside(p).abs() < near && dot(solid.normal(p, near), own) > 0.95
                    })
                })
                .map(|t| vector::length(mesh.face(*t)) / 2.0)
                .sum()
        };
        let count = solids.len();
        (0..count)
            .flat_map(|a| (a + 1..count).map(move |b| (a, b)))
            // Asked both ways: only one of the two may have a triangle that lies in the other as a whole.
            .filter(|(a, b)| {
                shared(&light[*a], &solids[*b]).max(shared(&light[*b], &solids[*a]))
                    > size * size * 1e-4
            })
            .map(|(a, b)| [a, b].map(|i| self.parts[i].name.clone()))
            .collect()
    }

    /// The colour at a place on the surface, darker where other surfaces are near and on the underside.
    fn shaded(&self, solids: &[Solid], own: usize, p: Point, normal: Point, reach: f32) -> Point {
        let near = |p: Point| {
            solids
                .iter()
                .zip(&self.parts)
                .fold(f32::MAX, |near, (solid, part)| {
                    let near = near.min(solid.outside(p));
                    if part.twin {
                        near.min(solid.outside([-p[0], p[1], p[2]]))
                    } else {
                        near
                    }
                })
        };
        let (hidden, all) = (1..=5).fold((0.0, 0.0), |(hidden, all), step| {
            let far = reach * step as f32 / 5.0;
            let weight = 1.0 / step as f32;
            let free = near([0, 1, 2].map(|k| p[k] + normal[k] * far));
            (
                hidden + weight * (1.0 - free / far).clamp(0.0, 1.0),
                all + weight,
            )
        });
        let under = (1.0 - normal[1]) / 2.0;
        let light = 1.0 - self.shade * (0.75 * hidden / all + 0.25 * under);
        let colour = solids[own].colour(p);
        let cover = self.parts[own].cover.as_ref().zip(solids[own].cover);
        let colour = cover.map_or(colour, |(cover, other)| {
            // The bumps make the border uneven, as moss and snow have it.
            let share = ((normal[1] - cover.from) / 0.12 + 0.5).clamp(0.0, 1.0);
            [0, 1, 2].map(|k| colour[k] + (other[k] - colour[k]) * share)
        });
        colour.map(|n| n * light)
    }
}

/// How far a place is from the nearest joint.
fn away(joints: &[Point], p: Point) -> f32 {
    joints
        .iter()
        .map(|joint| vector::length(minus(*joint, p)))
        .fold(f32::INFINITY, f32::min)
}

/// The farthest the middle of a triangle or of its sides is from the true shape, as a share of the part.
fn off(mesh: &mesh::Mesh, solid: &Solid) -> f32 {
    let far = mesh
        .triangles
        .iter()
        .flat_map(|t| {
            let [a, b, c] = t.map(|i| mesh.points[i as usize]);
            let between = |p: Point, q: Point| [0, 1, 2].map(|k| (p[k] + q[k]) / 2.0);
            [
                between(a, b),
                between(b, c),
                between(c, a),
                between(between(a, b), c),
            ]
        })
        .map(|p| solid.distance(p).abs())
        .fold(0.0, f32::max);
    far / vector::length(minus(solid.high, solid.low))
}

impl Finish {
    fn of(part: &Part) -> Result<Self> {
        Ok(Self {
            metal: part.metal,
            rough: part.rough,
            glow: solid::linear(super::effect::colour(&part.colour)?).map(|n| n * part.glow),
            clear: 0.0,
        })
    }
}

impl Made {
    pub fn about(&self) -> About {
        let points = || self.pieces.iter().flat_map(|piece| &piece.points);
        let edge = |pick: fn(f32, f32) -> f32, from: f32| {
            [0, 1, 2].map(|k| points().map(|p| p[k]).fold(from, pick))
        };
        About {
            triangles: self.pieces.iter().map(|p| p.triangles.len()).sum(),
            size: minus(
                edge(f32::max, f32::NEG_INFINITY),
                edge(f32::min, f32::INFINITY),
            ),
            parts: self
                .pieces
                .iter()
                .map(|p| (p.name.clone(), p.triangles.len()))
                .collect(),
            off: self
                .pieces
                .iter()
                .filter(|p| p.off > FAR)
                .map(|p| (p.name.clone(), (p.off * 1000.0).round() / 1000.0))
                .collect(),
            flicker: self.flicker.clone(),
            clips: self.clips.iter().map(|(name, _)| name.clone()).collect(),
            lands: self
                .clips
                .iter()
                .filter_map(|(name, clip)| Some((name.clone(), clip.lands()?)))
                .collect(),
        }
    }

    /// The model as the bytes of a .glb file.
    pub fn glb(&self) -> Result<Vec<u8>> {
        glb::write(self)
    }

    /// The thing alone, for a bag or a shop.
    pub fn shot(&self, shot: Shot) -> Drawn {
        view::shot(self, shot)
    }

    /// Four sides of it, and four moments of each clip.
    pub fn picture(&self) -> Drawn {
        view::draw(self)
    }

    /// Does it need bones in its file? One that bends has them also without a clip, for clips made elsewhere.
    fn moves(&self) -> bool {
        !self.clips.is_empty() || self.bones.len() > self.pieces.len()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn made(recipe: &str) -> Made {
        Recipe::read(recipe, None).unwrap().make().unwrap()
    }

    /// Each edge is shared by two triangles that run along it in opposite ways: closed, and nowhere inside out.
    fn closed(piece: &Piece) -> bool {
        let key = |i: u32| piece.points[i as usize].map(f32::to_bits);
        let mut edges = HashMap::new();
        for [a, b, c] in &piece.triangles {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                *edges.entry((key(*from), key(*to))).or_insert(0) += 1;
            }
        }
        edges
            .iter()
            .all(|((a, b), count)| *count == 1 && edges.get(&(*b, *a)) == Some(&1))
    }

    #[test]
    fn a_picture_shows_the_whole_thing_and_nothing_else() {
        let long = made(
            r##"{ "triangles": 200, "parts": [{ "name": "a", "colour": "#ff2020", "shapes": [{ "form": "box", "at": [3, 5, 0], "size": [0.4, 2, 0.4] }] }] }"##,
        );
        let see = |line: f32, turn: [f32; 3]| {
            let drawn = long.shot(Shot {
                size: 64,
                turn,
                line,
            });
            let seen: Vec<_> = (0..64 * 64)
                .filter(|i| drawn.pixels[i * 4 + 3] > 128)
                .collect();
            let edge = |of: fn(usize) -> usize| {
                let all = seen.iter().map(|i| of(*i));
                (all.clone().min().unwrap(), all.max().unwrap())
            };
            (edge(|i| i % 64), edge(|i| i / 64), seen.len(), drawn)
        };
        // Far from the middle of its recipe, it stands in the middle of the picture and nearly fills it.
        let ((left, right), (top, bottom), plain, drawn) = see(0.0, [0.0; 3]);
        assert!(left.abs_diff(63 - right) <= 1, "{left} {right}");
        assert!(
            (1..=3).contains(&top) && (60..=62).contains(&bottom),
            "{top} {bottom}"
        );
        assert_eq!(drawn.pixels[3], 0);
        let middle = (32 * 64 + 32) * 4;
        assert!(
            drawn.pixels[middle] > 2 * drawn.pixels[middle + 1],
            "it is red"
        );
        // Lying down it is as wide as it was high; a line is dark, and is not cut off.
        let ((left, right), ..) = see(0.0, [0.0, 0.0, 90.0]);
        assert!(right - left >= 57, "{left} {right}");
        let ((left, _), (top, bottom), lined, drawn) = see(0.05, [0.0; 3]);
        assert!(lined > plain && top >= 1 && bottom <= 62, "{top} {bottom}");
        assert!(drawn.pixels[(32 * 64 + left + 1) * 4] < 60);
    }

    /// Every example is closed, within its triangles and true to its recipe. One test for each share, so that they run
    /// side by side, in CI on several machines.
    fn check_a_share_of_the_examples(first: usize) {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/models");
        let check = |path: &std::path::PathBuf| {
            let recipe = Recipe::read(&std::fs::read_to_string(path).unwrap(), None).unwrap();
            let made = recipe.make().unwrap();
            let about = made.about();
            assert!(about.triangles <= recipe.triangles, "{path:?} {about:?}");
            assert!(about.off.is_empty(), "{path:?} {about:?}");
            assert!(about.flicker.is_empty(), "{path:?} {about:?}");
            for piece in &made.pieces {
                assert!(closed(piece), "{path:?}: {}", piece.name);
            }
        };
        let mut paths: Vec<_> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
            .collect();
        assert!(paths.len() >= 19, "only {} examples", paths.len());
        paths.sort();
        const SHARES: usize = 6;
        paths.iter().skip(first).step_by(SHARES).for_each(check);
    }

    #[test]
    fn examples_are_true_to_their_recipes_1() {
        check_a_share_of_the_examples(0);
    }

    #[test]
    fn examples_are_true_to_their_recipes_2() {
        check_a_share_of_the_examples(1);
    }

    #[test]
    fn examples_are_true_to_their_recipes_3() {
        check_a_share_of_the_examples(2);
    }

    #[test]
    fn examples_are_true_to_their_recipes_4() {
        check_a_share_of_the_examples(3);
    }

    #[test]
    fn examples_are_true_to_their_recipes_5() {
        check_a_share_of_the_examples(4);
    }

    #[test]
    fn examples_are_true_to_their_recipes_6() {
        check_a_share_of_the_examples(5);
    }

    #[test]
    fn a_box_needs_no_more_than_its_corners() {
        let made = made(
            r##"{"triangles": 50, "parts": [{"name": "crate", "colour": "#aa7744",
                "shapes": [{"form": "box", "size": [1, 2, 3]}]}]}"##,
        );
        let about = made.about();
        assert!(about.off.is_empty(), "{about:?}");
        for (is, wanted) in about.size.iter().zip([1.0, 2.0, 3.0]) {
            assert!((is - wanted).abs() < 0.03, "{about:?}");
        }
        // The light breaks at every edge: each corner of a side looks where the side looks.
        let piece = &made.pieces[0];
        for triangle in &piece.triangles {
            let [a, b, c] = triangle.map(|i| piece.points[i as usize]);
            let face = vector::cross(minus(b, a), minus(c, a));
            if vector::length(face) < 0.05 {
                continue;
            }
            for corner in triangle {
                let normal = piece.normals[*corner as usize];
                assert!(
                    dot(normal, vector::unit(face)) > 0.97,
                    "{normal:?} {face:?}"
                );
            }
        }
    }

    #[test]
    fn too_few_triangles_for_the_shape_are_told() {
        let teeth = r##"{"triangles": 60, "parts": [{"name": "gear", "colour": "#aaaaaa", "shapes": [
            {"form": "cylinder", "size": [1, 0.2, 1]},
            {"form": "box", "at": [0, 0, 0.55], "size": [0.1, 0.2, 0.3], "around": 14}]}]}"##;
        let off = made(teeth).about().off;
        assert!(off.iter().any(|(part, _)| part == "gear"), "{off:?}");
    }

    #[test]
    fn a_cut_takes_away_and_a_blend_fills() {
        let ball = |more: &str| {
            let recipe = format!(
                r##"{{"name": "a", "colour": "#ffffff", "shapes": [{{"form": "ball", "size": [1, 1, 1]}}{more}]}}"##
            );
            Solid::new(&serde_json::from_str(&recipe).unwrap()).unwrap()
        };
        let other = |more: &str| {
            ball(&format!(
                r#", {{"form": "ball", "at": [0.8, 0, 0], "size": [1, 1, 1] {more}}}"#
            ))
        };
        let between = [0.4, 0.33, 0.0];
        assert!(other("").distance(between) > 0.0);
        assert!(other(r#", "blend": 0.3"#).distance(between) < 0.0);
        assert!(other(r#", "cut": true"#).distance([0.4, 0.0, 0.0]) > 0.0);
        assert!(other("").distance([0.4, 0.0, 0.0]) < 0.0);
    }

    #[test]
    fn a_twin_is_a_mirror_and_moves_like_one() {
        let made = made(
            r##"{"triangles": 400, "parts": [
                {"name": "body", "colour": "#888888", "shapes": [{"form": "ball", "size": [1, 1, 1]}]},
                {"name": "wing", "colour": "#888888", "twin": true, "parent": "body", "joint": [0.5, 0, 0],
                 "shapes": [{"form": "ball", "at": [1, 0, 0], "size": [1, 0.2, 0.4]}]}],
              "clips": {"Fly": {"seconds": 1, "moves": [
                {"part": "wing", "turn": [0, 0, 40]}, {"part": "wing_R", "shift": [0, 1, 0]}]}}}"##,
        );
        let [_, left, right] = &made.pieces[..] else {
            panic!("a body and two wings")
        };
        assert_eq!((&*left.name, &*right.name), ("wing_L", "wing_R"));
        let (a, b) = (&made.bones[1], &made.bones[2]);
        assert_eq!(b.pivot, [-0.5, 0.0, 0.0]);
        let clip = &made.clips[0].1;
        let (a, b) = (a.pose(clip, 0.25), b.pose(clip, 0.25));
        assert!((a.turn[2] - 40.0).abs() < 1e-3 && (b.turn[2] + 40.0).abs() < 1e-3);
        assert!(a.shift[1] == 0.0 && (b.shift[1] - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_part_goes_to_a_deeper_colour_at_its_foot() {
        let made = |fade: f32| {
            made(&format!(
                r##"{{"triangles": 400, "shade": 0, "fade": {fade}, "parts": [{{"name": "a", "colour": "#e8c040",
                    "shapes": [{{"form": "ball", "size": [1, 1, 1]}}]}}]}}"##
            ))
        };
        let ends = |made: &Made| {
            let piece = &made.pieces[0];
            let mut all: Vec<_> = piece.points.iter().zip(&piece.colours).collect();
            all.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
            (*all[0].1, *all[all.len() - 1].1)
        };
        let (foot, top) = ends(&made(1.0));
        assert!(foot[0] < top[0] * 0.55, "{foot:?} {top:?}");
        assert!(
            foot[1] / foot[0] < top[1] / top[0] * 0.8,
            "yellow goes to orange"
        );
        let (foot, top) = ends(&made(0.0));
        assert_eq!(foot, top);
    }

    #[test]
    fn shapes_that_melt_together_are_closed_where_they_swell() {
        // Four balls that end at the same height: they swell below and above all of them.
        let balls: Vec<_> = [[0.2, 0.0], [-0.2, 0.0], [0.0, 0.2], [0.0, -0.2]]
            .iter()
            .map(|[x, z]| {
                format!(r#"{{"form": "ball", "at": [{x}, 0, {z}], "size": [0.5, 0.5, 0.5], "blend": 0.4}}"#)
            })
            .collect();
        let made = made(&format!(
            r##"{{"triangles": 800, "parts": [{{"name": "a", "colour": "#ffffff", "shapes": [{}]}}]}}"##,
            balls.join(", ")
        ));
        assert!(made.about().size[1] > 0.55, "{:?}", made.about().size);
        assert!(closed(&made.pieces[0]));
    }

    #[test]
    fn a_single_part_hangs_on_the_nearer_side_of_a_twin() {
        let ball =
            |x: f32| format!(r#"[{{"form": "ball", "at": [{x}, 0, 0], "size": [0.3, 0.3, 0.3]}}]"#);
        let part = |name: &str, x: f32| {
            format!(
                r##"{{"name": "{name}", "parent": "arm", "joint": [{x}, 0, 0], "colour": "#ffffff", "shapes": {}}}"##,
                ball(x)
            )
        };
        let made = made(&format!(
            r##"{{"parts": [{{"name": "arm", "twin": true, "joint": [0.5, 0, 0], "colour": "#ffffff", "shapes": {}}}, {}, {}],
                "clips": {{"Go": {{"seconds": 1, "moves": [{{"part": "arm", "turn": [9, 0, 0]}}]}}}}}}"##,
            ball(0.5),
            part("shield", 0.7),
            part("sword", -0.7)
        ));
        let bone = |name: &str| {
            made.bones
                .iter()
                .position(|bone| bone.name == name)
                .unwrap()
        };
        for (held, arm) in [("shield", "arm_L"), ("sword", "arm_R")] {
            assert_eq!(made.bones[bone(held)].parent, Some(bone(arm)), "{held}");
        }
    }

    #[test]
    fn a_cover_lies_on_top_only() {
        let made = made(
            r##"{"triangles": 300, "shade": 0, "fade": 0, "parts": [{"name": "rock", "colour": "#ff0000",
                "cover": {"colour": "#0000ff"}, "shapes": [{"form": "ball", "size": [1, 1, 1]}]}]}"##,
        );
        let piece = &made.pieces[0];
        for (normal, colour) in piece.normals.iter().zip(&piece.colours) {
            let covered = colour[2] > colour[0];
            assert!(normal[1] < 0.8 || covered, "{normal:?} {colour:?}");
            assert!(normal[1] > 0.4 || !covered, "{normal:?} {colour:?}");
        }
    }

    #[test]
    fn a_recipe_that_cannot_be_made_says_where_and_why() {
        let part = |more: &str| {
            format!(r##"{{"parts": [{{"name": "a", "colour": "#ffffff", {more}}}]}}"##)
        };
        let ball = r#""shapes": [{"form": "ball", "size": [1, 1, 1]}]"#;
        for (recipe, why) in [
            (r#"{"parts": []}"#.to_owned(), "at least one part"),
            (part(r#""shapes": []"#), "no shapes"),
            (
                part(r#""shapes": [{"form": "ball", "size": [1, 1]}]"#),
                "3 numbers",
            ),
            (
                part(r#""shapes": [{"form": "ball", "size": [1, 0, 1]}]"#),
                "more than 0",
            ),
            (
                part(r#""shapes": [{"form": "limb", "size": [1, 1]}]"#),
                "`to`",
            ),
            (
                part(r#""shapes": [{"form": "ball", "size": [1, 1, 1], "cut": true}]"#),
                "cannot be a cut",
            ),
            (
                part(r#""shapes": [{"form": "ball", "size": [1, 1, 1], "through": [[0, 0, 0]]}]"#),
                "only a limb",
            ),
            (
                part(
                    r#""shapes": [{"form": "ball", "size": [1, 1, 1]}, {"form": "ball", "size": [1, 1, 1], "cut": true, "keep": true}]"#,
                ),
                "not both",
            ),
            (
                part(&format!(r#""parent": "b", {ball}"#)),
                "must come before",
            ),
            (part(&format!(r#""metall": 1, {ball}"#)), "metall"),
            (
                format!(
                    r##"{{"parts": [{{"name": "a", "colour": "#ffffff", {ball}}}], "clips": {{"Go": {{"seconds": 1, "moves": [{{"part": "leg"}}]}}}}}}"##
                ),
                "no part is called",
            ),
            (
                format!(
                    r##"{{"parts": [{{"name": "leg", "twin": true, "colour": "#ffffff", {ball}}}, {{"name": "leg_L", "colour": "#ffffff", {ball}}}]}}"##
                ),
                "two parts are called leg_L",
            ),
            (
                format!(
                    r##"{{"parts": [{{"name": "a", "colour": "#ffffff", {ball}}}], "clips": {{"Go": {{"seconds": 1, "moves": [{{"part": "a", "stretch": [1e39, 0, 0]}}]}}}}}}"##
                ),
                "too large",
            ),
            (part(&format!(r#""joint": [1e39, 0, 0], {ball}"#)), "joint"),
            (
                part(&format!(r#""bend": [[0, 1, 0], [0, 1, 0]], {ball}"#)),
                "are the same",
            ),
            (
                format!(
                    r##"{{"parts": [{{"name": "a", "bend": [[0, 1, 0]], "colour": "#ffffff", {ball}}}, {{"name": "a_2", "colour": "#ffffff", {ball}}}]}}"##
                ),
                "two parts are called a_2",
            ),
            (
                part(&format!(
                    r#""bumps": {{"size": 1e-12, "depth": 0.1}}, {ball}"#
                )),
                "bumps",
            ),
            (
                part(r#""shapes": [{"form": "limb", "to": [1e39, 0, 0], "size": [1, 1]}]"#),
                "at, to and through",
            ),
            (
                part(
                    r#""shapes": [{"form": "ball", "size": [1, 1, 1]}, {"form": "box", "size": [3, 3, 3], "cut": true}]"#,
                ),
                "nothing is left of part a",
            ),
        ] {
            let error = Recipe::read(&recipe, None).and_then(|r| r.make().map(drop));
            let error = format!("{:#}", error.expect_err(&recipe));
            assert!(error.contains(why), "{error} should say {why}");
        }
    }

    #[test]
    fn two_parts_with_a_face_in_one_place_are_told() {
        let flicker = |height: f32| {
            made(&format!(
                r##"{{"triangles": 300, "parts": [
                    {{"name": "box", "colour": "#aa7744", "shapes": [{{"form": "box", "size": [1, 1, 1]}}]}},
                    {{"name": "band", "colour": "#444444",
                      "shapes": [{{"form": "box", "size": [0.2, {height}, 1.1]}}]}}]}}"##
            ))
            .about()
            .flicker
        };
        assert_eq!(flicker(1.0), [["box", "band"]]);
        assert!(flicker(1.05).is_empty());
    }

    #[test]
    fn a_strike_winds_up_lands_when_it_says_and_comes_back() {
        let clip = |moves: &str| -> Clip {
            serde_json::from_str(&format!(r#"{{"seconds": 0.8, "moves": [{moves}]}}"#)).unwrap()
        };
        let strike = clip(r#"{"part": "arm", "wave": "strike"}"#);
        let at = |time: f32| strike.moves[0].at(time, 0);
        assert!(at(0.0).abs() < 1e-6 && at(1.0).abs() < 1e-6);
        assert!(at(0.35) < -0.3, "{}", at(0.35));
        assert!((at(0.5) - 1.0).abs() < 1e-6 && (at(0.6) - 1.0).abs() < 1e-6);
        assert!(at(0.49) < 0.95, "still fast just before it lands");
        assert_eq!(strike.lands(), Some(0.4));
        let lifted = &clip(r#"{"part": "arm", "wave": "strike", "back": -3}"#).moves[0];
        assert!(lifted.at(0.35, 0) > 2.9 && (lifted.at(0.5, 0) - 1.0).abs() < 1e-6);
        let two = clip(
            r#"{"part": "a", "wave": "strike", "beats": 2, "late": 0.25}, {"part": "b", "wave": "strike"}"#,
        );
        assert!((two.lands().unwrap() - 0.3).abs() < 1e-6);
        assert!((two.moves[0].at(0.375, 0) - 1.0).abs() < 1e-6);
        let fall = clip(r#"{"part": "arm", "wave": "stay"}"#);
        assert_eq!(
            (fall.moves[0].at(0.0, 0), fall.moves[0].at(1.0, 0)),
            (0.0, 1.0)
        );
        assert_eq!(fall.lands(), None);
    }

    #[test]
    fn a_part_that_bends_stays_in_one_piece_and_its_end_follows() {
        let made = made(
            r##"{"triangles": 600, "parts": [
                {"name": "tail", "colour": "#888888", "twin": true, "joint": [1, 0, 0], "bend": [[1, 0, -1], [1, 0, -2]],
                 "shapes": [{"form": "limb", "at": [1, 0, 0], "to": [1, 0, -3], "size": [0.3, 0.3]}]},
                {"name": "sting", "colour": "#ff0000", "twin": true, "parent": "tail", "joint": [1, 0, -3],
                 "shapes": [{"form": "ball", "at": [1, 0, -3], "size": [0.5, 0.5, 0.5]}]}],
              "clips": {"Hit": {"seconds": 1, "moves": [
                {"part": "tail", "wave": "stay", "turn": [90, 0, 0], "shift": [0, 1, 0], "trail": 0.2},
                {"part": "tail_R_2", "turn": [0, 9, 0]}]}}}"##,
        );
        let names: Vec<_> = made.bones.iter().map(|b| &*b.name).collect();
        assert_eq!(names[..4], ["tail_L_1", "tail_L_2", "tail_L_3", "tail_R_1"]);
        // It hangs on the last bone of its own side.
        assert_eq!(
            (made.bones[6].parent, made.bones[7].parent),
            (Some(2), Some(5))
        );
        assert!(made.pieces.iter().all(closed));
        // A straight tail keeps corners where it must bend.
        let bent = |p: &Skin| p.share > 0.1 && p.share < 0.9;
        assert!(made.pieces[0].skins.iter().filter(|s| bent(s)).count() >= 12);

        let clip = &made.clips[0].1;
        let pose = |bone: usize, time: f32| made.bones[bone].pose(clip, time);
        for bone in 0..3 {
            assert!((pose(bone, 1.0).turn[0] - 30.0).abs() < 1e-3);
        }
        assert!(pose(0, 0.5).turn[0] > pose(1, 0.5).turn[0]);
        assert!(pose(1, 0.5).turn[0] > pose(2, 0.5).turn[0]);
        // The first bone carries the others.
        assert_eq!((pose(0, 1.0).shift[1], pose(1, 1.0).shift[1]), (1.0, 0.0));
        assert!((pose(4, 0.25).turn[1] - 9.0).abs() < 1e-3 && pose(1, 0.25).turn[1] == 0.0);
    }

    #[test]
    fn a_limb_bends_round_through_its_places() {
        let made = made(
            r##"{"triangles": 1500, "parts": [{"name": "arch", "colour": "#ffffff", "shapes": [
                {"form": "limb", "at": [-1, 0, 0], "through": [[-0.7071, 0.7071, 0], [0, 1, 0], [0.7071, 0.7071, 0]],
                 "to": [1, 0, 0], "size": [0.1, 0.1]}]}]}"##,
        );
        // Half a circle: all over the surface as far from its line as it is thick. Straight pieces would cut 0.08 off.
        let arch = &made.pieces[0];
        let farthest = arch
            .points
            .iter()
            .filter(|p| p[1] > 0.1)
            .map(|p| (vector::length([p[0].hypot(p[1]) - 1.0, p[2], 0.0]) - 0.05).abs())
            .fold(0.0, f32::max);
        assert!(farthest < 0.03, "{farthest}");
        assert!(closed(arch));
    }

    #[test]
    fn keep_leaves_what_two_shapes_share() {
        let made = made(
            r##"{"triangles": 1500, "parts": [{"name": "lens", "colour": "#ffffff", "shapes": [
                {"form": "ball", "at": [0, 0, -0.9], "size": [2, 2, 2]},
                {"form": "ball", "at": [0, 0, 0.9], "size": [2, 2, 2], "keep": true}]}]}"##,
        );
        // Two balls 1.8 apart: 0.2 thick, and 2 * sqrt(1 - 0.81) wide.
        let [wide, high, deep] = made.about().size;
        assert!((deep - 0.2).abs() < 0.01, "{deep}");
        assert!(
            (wide - 0.872).abs() < 0.03 && (high - 0.872).abs() < 0.03,
            "{wide} {high}"
        );
        assert!(closed(&made.pieces[0]));
    }

    #[test]
    fn surfaces_that_almost_touch_stay_apart_and_closed() {
        // Cubes that almost meet in an edge or a corner. Exactly in an edge they share it, and a bridge
        // thinner than the net gets triangles without area; `model check` finds both.
        for at in [
            "[0.95, 0.95, 0]",
            "[1.004, 1.004, 0]",
            "[0.997, 0.997, 0.997]",
        ] {
            let made = made(&format!(
                r##"{{"triangles": 2000, "parts": [{{"name": "a", "colour": "#ffffff", "shapes": [
                    {{"form": "box", "size": [1, 1, 1]}},
                    {{"form": "box", "at": {at}, "size": [1, 1, 1]}}]}}]}}"##
            ));
            assert!(closed(&made.pieces[0]), "{at}");
        }
    }

    #[test]
    fn one_recipe_gives_one_file() {
        let recipe = include_str!("../../../examples/models/bat.json");
        assert!(made(recipe).glb().unwrap() == made(recipe).glb().unwrap());
    }
}
