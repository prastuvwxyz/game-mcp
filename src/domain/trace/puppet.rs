//! Moves a traced picture: cut into parts along its own lines, what lies hidden behind a part filled in, and every
//! shape bent from its joint. No part is drawn anew, so the figure stays the one of the picture.

use std::f32::consts::TAU;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{
    Grid, Shape, Spot, Wish, areas,
    layers::{self, Layer},
    long,
    show::{self, Act, Leaf, Live, Net, Sheet, Show, bounds, places},
};
use crate::domain::effect::Drawn;

/// One breath of a large figure.
const SECONDS: f32 = 3.2;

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

impl Picture {
    pub(super) fn wish(&self) -> Wish {
        Wish {
            crop: self.crop,
            detail: self.detail,
            background: false,
            without: self.without.clone(),
            keep: self.keep.clone(),
        }
    }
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

/// A part with its shapes, ready to move.
struct Limb<'a> {
    part: &'a Part,
    on: Option<usize>,
    joint: Spot,
    /// How far it goes from its joint: up when it breathes, down when it sways, else any way.
    reach: f32,
    shapes: Vec<Shape>,
}

/// The parts of the figure, ready to breathe in so many moments.
fn show<'a>(limbs: Vec<Limb<'a>>, moments: usize) -> Show<'a> {
    let [low, high] = bounds(limbs.iter().flat_map(|limb| places(&limb.shapes)));
    let tall = high[1] - low[1];
    let foot = foot(&limbs, [low, high]);
    let leaves = limbs
        .iter()
        .map(|limb| Leaf {
            name: limb.part.name.clone(),
            shapes: limb.shapes.clone(),
            net: Net::Soft,
        })
        .collect();
    Show {
        leaves,
        acts: vec![Act {
            name: "idle".into(),
            seconds: SECONDS,
            looped: true,
            moments,
            lands: None,
            air: None,
            ahead: Vec::new(),
        }],
        way: Box::new(move |_, moment, n, at| {
            place(&limbs, n, at, tall, moment as f32 / moments as f32)
        }),
        tall,
        foot,
        blade: None,
    }
}

/// The figure breathes, `height` pixels high, in one sheet. Without `frames` each part stands alone in one.
pub fn puppet(
    picture: &Drawn,
    recipe: &Recipe,
    height: u32,
    frames: Option<u32>,
) -> Result<(Drawn, Sheet)> {
    show::check(height)?;
    ensure!(
        frames.is_none_or(|frames| (4..=96).contains(&frames)),
        "frames must be from 4 to 96"
    );
    let limbs = limbs(picture, recipe)?;
    match frames {
        Some(frames) => show(limbs, frames as usize).sheet(0, height),
        None => show(limbs, 1).alone(height),
    }
}

/// The parts of a figure `height` pixels high in one picture, and how they move.
pub fn live(picture: &Drawn, recipe: &Recipe, height: u32) -> Result<(Drawn, Live)> {
    show::check(height)?;
    show(limbs(picture, recipe)?, 16).live(height)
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
    let (grid, labels) = areas(picture, &recipe.picture.wish())?;
    cut(&grid, &labels, recipe)
}

/// Gives every place of the picture to a part, and fills in what is hidden.
fn cut<'a>(grid: &Grid, labels: &[u32], recipe: &'a Recipe) -> Result<Vec<Limb<'a>>> {
    let layers: Vec<Layer> = recipe
        .parts
        .iter()
        .map(|part| Layer {
            areas: Some(&part.areas),
            ..Layer::default()
        })
        .collect();
    let shapes = layers::cut(grid, labels, &layers);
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
            let [low, high] = bounds(places(&shapes));
            let joint = part.joint.unwrap_or(low);
            let reach = match part.moves {
                Motion::Breathes => joint[1] - low[1],
                Motion::Sways => high[1] - joint[1],
                _ => places(&shapes)
                    .map(|at| long(at, joint))
                    .fold(0.0, f32::max),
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
        let [low, high] = bounds(places(&limbs[0].shapes));
        // 20 pixels of the cape are seen; behind the body there is more of it.
        assert!(low[0] < 70.0 && low[0] > 30.0, "{low:?}");
        assert!((high[0] - 100.0).abs() < 1.0, "{high:?}");
        // The body in front takes nothing of the cape.
        let [_, high] = bounds(places(&limbs[1].shapes));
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
        let [_, high] = bounds(places(&limbs[2].shapes));
        assert!(high[1] < 40.0, "{high:?}");
        let [_, high] = bounds(places(&limbs[1].shapes));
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
