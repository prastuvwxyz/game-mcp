//! Draws a jointed 2D figure from a few shapes, and moves it: one picture with all frames, for any engine.
//!
//! Who writes the recipe says where the edges are and what each thing is made of. Lines, light, shadows, wear and
//! the way things move come from here, so they look the same whoever wrote it.

mod body;
mod outline;
mod paint;
mod piece;
mod pose;
mod recipe;
pub(crate) mod skeleton;
mod style;

use anyhow::{Result, ensure};
use serde::Serialize;

pub use pose::Move;
pub use recipe::Recipe;
pub use style::Style;

use super::{
    cores::each,
    effect::Drawn,
    sheet::{self, MAX_SIDE},
};
use outline::bounds;
use paint::{Scene, Stage};

pub(crate) type Spot = [f32; 2];

/// How to show the sheet.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sheet {
    pub file: String,
    #[serde(rename = "move")]
    pub action: Option<Move>,
    pub style: Style,
    pub columns: u32,
    pub rows: u32,
    pub frames: u32,
    /// Of one frame.
    pub width: u32,
    pub height: u32,
    pub seconds: f32,
    pub looped: bool,
    /// The place in every frame that stands on the ground, under the hip.
    pub foot: [u32; 2],
    /// The frame in which the blow lands: the time for the sound, the spark and the damage.
    pub lands: Option<u32>,
    /// Of a jump: the frames in which it leaves the ground, is highest, and lands. Between them the game chooses the frame by the speed, not by the time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub air: Option<[u32; 3]>,
    /// For each frame, how many pixels a lunge has carried it ahead of its place. Empty when it stays.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ahead: Vec<i32>,
    /// With `--trail-points`: the middle of the blade and its tip, x and y in pixels from `foot`, 4 times for each frame.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub blade: Vec<[i32; 4]>,
    pub findings: Vec<Finding>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    pub problem: String,
    pub fix: &'static str,
}

/// How often `Sheet::blade` is told in one frame: a fast blade goes round a corner between two.
const BLADES_EACH: u32 = 4;

/// The way of the blade behind a blow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trail {
    None,
    /// In the pictures.
    Drawn,
    /// Only told in the sheet, for a game that draws it with light of its own.
    Points,
}

/// Draws a move, or the figure as it stands. `height` is the figure itself, in pixels.
pub fn draw(
    recipe: &Recipe,
    action: Option<Move>,
    style: Style,
    height: u32,
    frames: Option<u32>,
    trail: Trail,
) -> Result<(Drawn, Sheet)> {
    ensure!(
        (32..=1024).contains(&height),
        "height must be from 32 to 1024 pixels"
    );
    let frames = action.map_or(1, |action| frames.unwrap_or(action.frames(recipe)));
    ensure!((1..=64).contains(&frames), "frames must be from 1 to 64");
    ensure!(
        frames >= 4 || action.is_none(),
        "a move needs at least 4 frames"
    );
    ensure!(
        action.is_none_or(|action| action.is_for(recipe.view)),
        "this move is only drawn from the side"
    );
    let gaps = recipe.gaps();
    let look = style.look();
    let recipe = &look.fit(recipe);
    let poses = pose::poses(recipe, action, frames);
    let mut scenes: Vec<Scene> = poses.iter().map(|pose| Scene::new(recipe, pose)).collect();
    if let (Some(action), Trail::Drawn) = (action, trail) {
        for (scene, marks) in scenes.iter_mut().zip(pose::trails(recipe, action, frames)) {
            scene.trail = marks;
        }
    }
    let standing = pose::poses(recipe, None, 1);
    let still = Scene::new(recipe, &standing[0]);
    let [top, ground] = still.span();
    let hidden = still.hidden(recipe);
    ensure!(ground - top > 1e-3, "the figure has no height");
    let scale = height as f32 / (ground - top);
    let [low, high] = bounds(scenes.iter().flat_map(Scene::corners));
    // Room for the line around the figure and its glow, and 2 pixels that keep frames apart.
    let cell = look.cell(height);
    let line = recipe.line * look.line.max(1.0) * (1.0 + look.swell);
    let room = 4.0 + cell as f32 * 2.0 + line * height as f32 / 400.0 * 2.0 + height as f32 * 0.02;
    // Large pixels lie on one grid in all frames, and the ground is a border between two of them.
    let grid = |n: f32, zero: f32| ((n - zero) / cell as f32).floor() * cell as f32 + zero;
    let from = [
        grid(low[0] * scale - room, 0.0),
        grid(low[1] * scale - room, ground * scale),
    ];
    let sides =
        [0, 1].map(|n| ((high[n] * scale + room - from[n]) / cell as f32).ceil() * cell as f32);
    // Before they become whole numbers and are multiplied: a tiny body with a huge weapon would go past the end.
    ensure!(
        sides
            .iter()
            .all(|side| (1.0..=MAX_SIDE as f32).contains(side)),
        "one frame of {}x{} pixels is too large: something reaches far away from the body, or use a smaller height",
        sides[0],
        sides[1]
    );
    let [width, tall] = sides.map(|side| side as u32);
    let [columns, rows] = sheet::layout(frames, [width, tall])?;
    let stage = Stage {
        from,
        scale,
        cell: cell as usize,
        // The feet of a jump are in the air.
        ground: if matches!(
            action,
            Some(Move::Jump | Move::Flip | Move::Spin | Move::Aerial | Move::Plunge)
        ) {
            f32::MAX
        } else {
            ground
        },
    };
    let pictures = each(scenes.len(), |n| {
        scenes[n].paint(recipe, &look, &stage, [width as usize, tall as usize])
    });
    let foot = [
        recipe.joints.hip[0] * scale - from[0],
        ground * scale - from[1],
    ];
    let lands = action
        .and_then(|action| action.lands(recipe))
        .map(|share| (share * (frames - 1) as f32).round() as u32);
    let shown = Sheet {
        file: String::new(),
        action,
        style,
        columns,
        rows,
        frames,
        width,
        height: tall,
        seconds: action.map_or(0.0, |action| action.seconds(recipe)),
        looped: action.is_some_and(Move::looped),
        foot: foot.map(|n| n.round() as u32),
        lands,
        air: action
            .and_then(|action| action.air(recipe))
            .map(|all| all.map(|share| (share * (frames - 1) as f32).round() as u32)),
        ahead: action.map_or_else(Vec::new, |action| {
            let all = pose::ahead(recipe, action, frames);
            all.iter().map(|far| (far * scale).round() as i32).collect()
        }),
        blade: match (action, trail) {
            (Some(action), Trail::Points) => {
                pose::blades(recipe, action, (frames - 1) * BLADES_EACH + 1)
                    .iter()
                    .map(|[middle, tip]| {
                        [middle[0], middle[1], tip[0], tip[1]].map(|n| n * scale)
                    })
                    .map(|[a, b, c, d]| {
                        let [x, y] = [0, 1].map(|n| foot[n] + from[n]);
                        [a - x, b - y, c - x, d - y].map(|n| n.round() as i32)
                    })
                    .collect()
            }
            _ => Vec::new(),
        },
        findings: gaps
            .into_iter()
            .map(|problem| Finding {
                problem,
                fix: "let the shapes of both bones reach past the joint, or a gap opens when it bends",
            })
            .chain(hidden.into_iter().map(|name| Finding {
                problem: format!("nobody sees the part {name}: others cover all of it"),
                fix: "move it out over the edge, or bring it forward with `above`, for example \"above\": \"upper_arm\"",
            }))
            .collect(),
    };
    Ok((
        sheet::join(&pictures, [columns, rows], [width, tall]),
        shown,
    ))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use clap::ValueEnum;

    use super::*;
    use crate::domain::figure::recipe::Side;

    /// A body of plain blocks. The shin starts at this height; the knee is at 70.
    fn blocks(shin: u32) -> String {
        let block = |on: &str, x: [u32; 2], y: [u32; 2]| {
            format!(
                r#"{{"name": "{on}", "on": "{on}", "shapes": [{{"of": "skin", "points":
                [[{0}, {2}, 1], [{1}, {2}, 1], [{1}, {3}, 1], [{0}, {3}, 1]]}}]}}"#,
                x[0], x[1], y[0], y[1]
            )
        };
        let parts = [
            block("pelvis", [40, 60], [44, 60]),
            block("chest", [38, 62], [18, 48]),
            block("head", [42, 60], [0, 24]),
            block("upper_arm", [45, 55], [20, 38]),
            block("forearm", [46, 54], [32, 52]),
            block("hand", [46, 54], [46, 58]),
            block("thigh", [43, 57], [50, 76]),
            block("shin", [44, 56], [shin, 94]),
            block("foot", [44, 66], [86, 100]),
        ];
        format!(
            r##"{{"materials": {{"skin": {{"kind": "skin", "colour": "#c08060"}}}},
            "joints": {{"neck": [50, 21], "shoulder": [50, 24], "elbow": [50, 35], "wrist": [50, 49],
            "waist": [50, 46], "hip": [50, 55], "knee": [50, 70], "ankle": [50, 90]}},
            "parts": [{}]}}"##,
            parts.join(",")
        )
    }

    fn figure() -> Recipe {
        Recipe::read(&blocks(66)).unwrap()
    }

    /// The lowest row of each frame in which something is drawn.
    fn lowest(drawn: &Drawn, sheet: &Sheet) -> Vec<u32> {
        (0..sheet.frames)
            .map(|frame| {
                let left = frame % sheet.columns * sheet.width;
                let top = frame / sheet.columns * sheet.height;
                (0..sheet.height)
                    .rev()
                    .find(|y| {
                        (0..sheet.width).any(|x| {
                            let place = ((top + y) * drawn.width + left + x) * 4 + 3;
                            drawn.pixels[place as usize] > 200
                        })
                    })
                    .unwrap_or(0)
            })
            .collect()
    }

    #[test]
    fn the_same_recipe_gives_the_same_picture() {
        let draw = || {
            draw(
                &figure(),
                Some(Move::Run),
                Style::default(),
                48,
                None,
                Trail::None,
            )
            .unwrap()
        };
        assert!(draw() == draw());
    }

    #[test]
    fn a_foot_is_on_the_ground_in_every_frame_but_the_flight() {
        for (action, off) in [
            (Move::Idle, 2),
            (Move::Walk, 5),
            (Move::Attack, 5),
            (Move::Hurt, 5),
            (Move::Run, 14),
        ] {
            let (drawn, sheet) = draw(
                &figure(),
                Some(action),
                Style::default(),
                100,
                None,
                Trail::None,
            )
            .unwrap();
            for low in lowest(&drawn, &sheet) {
                let far = sheet.foot[1].abs_diff(low);
                assert!(far <= off, "{action:?}: {far} pixels from the ground");
            }
        }
    }

    #[test]
    fn a_long_weapon_stays_out_of_the_ground_and_never_jumps() {
        let armed = blocks(66).replace(
            r#""ankle": [50, 90]"#,
            r#""ankle": [50, 90], "weapon": [[50, 54], [106, 76]]"#,
        );
        let long = 56.0_f32.hypot(22.0);
        let mut bad = Vec::new();
        for manner in ["heavy", "light"] {
            for hold in ["blade", "spear", "heavy", "staff"] {
                let way = format!(r#"{{"manner": "{manner}", "hold": "{hold}", "#);
                let recipe = Recipe::read(&armed.replacen('{', &way, 1)).unwrap();
                for action in Move::all() {
                    let count = 300;
                    let tips: Vec<Spot> = pose::blades(&recipe, action, count)
                        .into_iter()
                        .map(|[_, tip]| tip)
                        .collect();
                    let air = action.air(&recipe);
                    for (n, tip) in tips.iter().enumerate() {
                        let room = 35.0 * pose::above(air, n as f32 / (count - 1) as f32);
                        if tip[1] > 100.0 + room + 0.1 {
                            bad.push(format!("{manner} {hold} {action:?} {n}: {}", tip[1]));
                        }
                    }
                    for (n, two) in tips.windows(2).enumerate() {
                        let step = (two[1][0] - two[0][0]).hypot(two[1][1] - two[0][1]);
                        if step > long * 0.2 {
                            bad.push(format!("{manner} {hold} {action:?} {n}: jumps {step}"));
                        }
                    }
                }
            }
        }
        assert!(
            bad.is_empty(),
            "{}: {:#?}",
            bad.len(),
            &bad[..bad.len().min(20)]
        );
    }

    #[test]
    fn no_frame_touches_the_next() {
        let (drawn, sheet) = draw(
            &figure(),
            Some(Move::Attack),
            Style::default(),
            80,
            None,
            Trail::None,
        )
        .unwrap();
        for y in 0..drawn.height {
            for x in 0..drawn.width {
                let edge = |n: u32, side: u32| [0, side - 1].contains(&(n % side));
                if edge(x, sheet.width) || edge(y, sheet.height) {
                    let place = (y * drawn.width + x) as usize * 4 + 3;
                    assert_eq!(drawn.pixels[place], 0, "{x}, {y}");
                }
            }
        }
    }

    #[test]
    fn a_recipe_with_its_own_build_keeps_it_in_a_style() {
        let plain = figure();
        let own = Recipe::read(&blocks(66).replacen('{', r#"{"own_build": true, "#, 1)).unwrap();
        let look = Style::Cartoon.look();
        let neck = |recipe: &Recipe| look.fit(recipe).joints.neck;
        // A cartoon makes the legs of a plain recipe shorter, so its neck comes down.
        assert!(
            neck(&plain)[1] > plain.joints.neck[1] + 3.0,
            "{:?}",
            neck(&plain)
        );
        assert_eq!(neck(&own), own.joints.neck);
    }

    #[test]
    fn every_style_fits_its_frame_and_is_not_like_another() {
        let mut seen = Vec::new();
        for style in Style::value_variants() {
            let (drawn, sheet) =
                draw(&figure(), Some(Move::Run), *style, 96, Some(4), Trail::None).unwrap();
            assert!(!seen.contains(&drawn.pixels), "{style:?}");
            for low in lowest(&drawn, &sheet) {
                let far = sheet.foot[1].abs_diff(low);
                assert!(far <= 14, "{style:?}: {far} pixels from the ground");
            }
            for (n, pixel) in drawn.pixels.as_chunks::<4>().0.iter().enumerate() {
                let (x, y) = (n as u32 % drawn.width, n as u32 / drawn.width);
                if x % sheet.width == 0 || y % sheet.height == 0 {
                    assert_eq!(pixel[3], 0, "{style:?} touches the frame before");
                }
            }
            seen.push(drawn.pixels);
        }
    }

    #[test]
    fn pixels_are_square_and_have_few_colours() {
        for (style, side, most) in [
            (Style::EightBit, 4, 5),
            (Style::SixteenBit, 2, 8),
            (Style::OneBit, 1, 2),
        ] {
            let (drawn, _) = draw(
                &figure(),
                Some(Move::Idle),
                style,
                192,
                Some(4),
                Trail::None,
            )
            .unwrap();
            let pixels = drawn.pixels.as_chunks::<4>().0;
            let colours: HashSet<_> = pixels.iter().filter(|pixel| pixel[3] > 0).collect();
            assert!(colours.len() <= most, "{style:?}: {}", colours.len());
            assert!(colours.iter().all(|pixel| pixel[3] == 255), "{style:?}");
            let at = |x: u32, y: u32| pixels[(y * drawn.width + x) as usize];
            for y in 0..drawn.height {
                for x in 0..drawn.width {
                    assert_eq!(at(x, y), at(x / side * side, y / side * side), "{style:?}");
                }
            }
        }
    }

    #[test]
    fn a_front_view_is_a_mirror_and_stands_still() {
        let front = Recipe::read(&blocks(66).replacen('{', r#"{"view": "front", "#, 1)).unwrap();
        let (drawn, _) = draw(&front, None, Style::Silhouette, 100, None, Trail::None).unwrap();
        let cover = |x: u32, y: u32| drawn.pixels[((y * drawn.width + x) * 4 + 3) as usize];
        // The foot goes from 6 left of the middle to 16 right of it; its twin the other way.
        let row = drawn.height - 14;
        let wide = |x: &u32| cover(*x, row) > 200;
        let first = (0..drawn.width).find(wide).unwrap();
        let last = (0..drawn.width).rev().find(wide).unwrap();
        assert!((31..=36).contains(&(last - first)), "{}", last - first);
        assert!(
            draw(
                &front,
                Some(Move::Jump),
                Style::Flat,
                100,
                None,
                Trail::None
            )
            .is_err()
        );
    }

    #[test]
    fn a_half_turned_figure_has_joints_of_its_own_on_the_right() {
        let far = r#""far_joints": {"shoulder": [80, 24], "elbow": [80, 35], "wrist": [80, 49],
            "hip": [80, 55], "knee": [80, 70], "ankle": [80, 90]}, "parts""#;
        let turned = blocks(66).replacen("\"parts\"", far, 1);
        let side = Recipe::read(&turned).unwrap();
        assert_eq!(side.limbs(Side::Far).knee, [80.0, 70.0]);
        let front = Recipe::read(&turned.replacen('{', r#"{"view": "front", "#, 1)).unwrap();
        assert_eq!(front.limbs(Side::Far).knee, [80.0, 70.0]);
    }

    #[test]
    fn in_front_the_body_moves_and_the_feet_stay() {
        let front = blocks(66).replacen(
            '{',
            r#"{"view": "front", "stance": {"down": 3, "side": 2, "lean": 4}, "#,
            1,
        );
        let front = Recipe::read(&front).unwrap();
        let poses = pose::poses(&front, Some(Move::Idle), 8);
        let foot = |n: usize| Scene::new(&front, &poses[n]).span()[1];
        let head = |n: usize| Scene::new(&front, &poses[n]).span()[0];
        assert!((1..8).all(|n| (foot(n) - foot(0)).abs() < 0.05));
        assert!((1..8).any(|n| (head(n) - head(0)).abs() > 0.5));
    }

    #[test]
    fn fire_burns_where_a_vein_is_drawn() {
        let stone = blocks(66).replace(
            r##""kind": "skin", "colour": "#c08060""##,
            r##""kind": "stone", "colour": "#303030", "cracks": "#ff6010""##,
        );
        let drawn = stone.replacen(
            r#""of": "skin","#,
            r#""of": "skin", "veins": [[[40, 52], [60, 52]]],"#,
            1,
        );
        let bright = |text: &str| {
            let recipe = Recipe::read(text).unwrap();
            let (drawn, _) = draw(&recipe, None, Style::default(), 200, None, Trail::None).unwrap();
            let pixels = drawn.pixels.as_chunks::<4>().0.iter();
            pixels.filter(|pixel| pixel[0] > 200).count()
        };
        // The pelvis is the first shape: its own cracks go, and the line comes.
        assert!(bright(&drawn) > 40);
        assert_ne!(bright(&drawn), bright(&stone));
    }

    #[test]
    fn a_loop_has_no_jump_where_it_starts_again() {
        let (drawn, sheet) = draw(
            &figure(),
            Some(Move::Run),
            Style::default(),
            80,
            None,
            Trail::None,
        )
        .unwrap();
        let frame = |n: u32| {
            let (left, top) = (
                n % sheet.columns * sheet.width,
                n / sheet.columns * sheet.height,
            );
            (0..sheet.height)
                .flat_map(|y| {
                    let start = (((top + y) * drawn.width + left) * 4) as usize;
                    drawn.pixels[start..start + sheet.width as usize * 4].to_vec()
                })
                .collect::<Vec<u8>>()
        };
        let change = |a: u32, b: u32| {
            frame(a)
                .iter()
                .zip(frame(b))
                .map(|(a, b)| u64::from(a.abs_diff(b)))
                .sum::<u64>()
        };
        let most = (1..sheet.frames).map(|n| change(n - 1, n)).max().unwrap();
        assert!(change(sheet.frames - 1, 0) <= most);
    }

    #[test]
    fn half_turned_it_starts_and_ends_as_it_is_drawn() {
        let far = r#""far_joints": {"shoulder": [80, 24], "elbow": [80, 35], "wrist": [80, 49],
            "hip": [80, 55], "knee": [80, 70], "ankle": [80, 90]}, "parts""#;
        let turned = Recipe::read(&blocks(66).replacen("\"parts\"", far, 1)).unwrap();
        let spots =
            |pose: &pose::Pose| -> Vec<Spot> { Scene::new(&turned, pose).corners().collect() };
        let still = spots(&pose::poses(&turned, None, 1)[0]);
        for action in [
            Move::Attack,
            Move::Hurt,
            Move::Jump,
            Move::Thrust,
            Move::Cleave,
        ] {
            let poses = pose::poses(&turned, Some(action), 24);
            // Out of a dash or a run it begins as that looks.
            let joins = matches!(action, Move::Thrust | Move::Cleave);
            for pose in if joins { &poses[23..] } else { &poses[..] }
                .iter()
                .step_by(23)
            {
                for (a, b) in spots(pose).iter().zip(&still) {
                    assert!(
                        (a[0] - b[0]).hypot(a[1] - b[1]) < 3.0,
                        "{action:?}: {a:?} {b:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_second_jump_goes_over_into_the_first_without_a_pop() {
        let heroine = Recipe::read(include_str!(
            "../../../examples/figure/heroine-silhouette.json"
        ));
        let heroine = heroine.unwrap();
        let all = |action: Move| pose::poses(&heroine, Some(action), action.frames(&heroine));
        let (jump, flip) = (all(Move::Jump), all(Move::Flip));
        let top = (Move::Jump.air(&heroine).unwrap()[1] * (jump.len() - 1) as f32).round();
        let number = heroine.parts.iter().position(|part| part.name == "hair");
        let hair = |pose: &pose::Pose| {
            let chain = pose.cloth(number.unwrap()).unwrap();
            let [first, last] = [chain[0], chain[chain.len() - 1]];
            [last[0] - first[0], last[1] - first[1]]
        };
        let [a, b] = [&flip[flip.len() - 1], &jump[top as usize]].map(hair);
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1.0, "{a:?} {b:?}");
        // Behind it on the way up, over it in the fall.
        let falling = hair(&jump[jump.len() * 3 / 4]);
        let rising = hair(&jump[jump.len() / 3]);
        assert!(falling[1] < rising[1] - 20.0, "{rising:?} {falling:?}");
    }

    #[test]
    fn an_arm_that_swings_back_is_seen_beside_the_body() {
        let heroine = Recipe::read(include_str!(
            "../../../examples/figure/heroine-silhouette.json"
        ));
        let heroine = heroine.unwrap();
        for action in [Move::Run, Move::Dash] {
            let poses = pose::poses(&heroine, Some(action), action.frames(&heroine));
            let pose = &poses[poses.len() / 2];
            let near = heroine.limbs(Side::Near);
            let hand = pose.bone(recipe::Bone::Hand, Side::Near).apply(near.wrist);
            let waist = pose
                .bone(recipe::Bone::Chest, Side::Near)
                .apply(heroine.joints.waist);
            assert!(hand[0] < waist[0] - 60.0, "{action:?}: {hand:?} {waist:?}");
        }
    }

    #[test]
    fn a_bone_needs_a_length_and_a_fallen_one_only_what_is_drawn() {
        let path = format!(
            "{}/examples/figure/heroine-silhouette.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(path).unwrap();
        let whole: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut flat = whole.clone();
        flat["view"] = "front".into();
        flat["joints"]["elbow"] = flat["joints"]["shoulder"].clone();
        let error = Recipe::read(&flat.to_string()).unwrap_err();
        assert!(error.to_string().contains("upper arm"), "{error:#}");

        let on = |part: &serde_json::Value, bones: &[&str]| {
            bones.iter().any(|bone| part["on"] == **bone)
        };
        let mut armless = whole.clone();
        let parts = armless["parts"].as_array_mut().unwrap();
        parts.retain(|part| !on(part, &["upper_arm", "forearm", "hand"]));
        let mut one_foot = whole;
        for part in one_foot["parts"].as_array_mut().unwrap() {
            if on(part, &["foot"]) {
                part["side"] = "far".into();
            }
        }
        for recipe in [armless, one_foot] {
            let recipe = Recipe::read(&recipe.to_string()).unwrap();
            let still = Scene::new(&recipe, &pose::poses(&recipe, None, 1)[0]).span();
            let end = pose::poses(&recipe, Some(Move::Die), 24).pop().unwrap();
            let low = Scene::new(&recipe, &end).span()[1];
            let tall = still[1] - still[0];
            assert!((low - still[1]).abs() < tall * 0.1, "{low} {still:?}");
        }
    }

    #[test]
    fn a_ready_body_stands_covers_its_joints_and_carries_what_is_worn() {
        let path = format!(
            "{}/examples/figure/guard-silhouette.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let guard: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut widths = Vec::new();
        for build in ["slim", "athletic", "heavy"] {
            for sex in ["man", "woman"] {
                let mut dressed = guard.clone();
                dressed["body"]["build"] = build.into();
                dressed["body"]["sex"] = sex.into();
                let mut bare = dressed.clone();
                bare["parts"] = serde_json::json!([]);
                for recipe in [&dressed, &bare] {
                    let recipe = Recipe::read(&recipe.to_string()).unwrap();
                    assert_eq!(recipe.gaps(), Vec::<String>::new(), "{build} {sex}");
                }
                let bare = Recipe::read(&bare.to_string()).unwrap();
                let standing = pose::poses(&bare, None, 1);
                let scene = Scene::new(&bare, &standing[0]);
                assert!((scene.span()[1] - 1000.0).abs() < 4.0, "{:?}", scene.span());
                let [low, high] = bounds(scene.corners());
                widths.push(high[0] - low[0]);
                // The hand holds the weapon, and it points forward and down.
                let dressed = Recipe::read(&dressed.to_string()).unwrap();
                let [grip, tip] = dressed.joints.weapon.unwrap();
                assert!(tip[0] > grip[0] + 300.0 && tip[1] > grip[1] + 100.0);
                assert!((grip[1] - dressed.joints.wrist[1]) > 10.0);
            }
        }
        assert!(widths[0] < widths[2] && widths[2] < widths[4], "{widths:?}");

        let guide = include_str!("../../../guide/look/figure.md");
        let example = guide.split("```json").nth(1).unwrap();
        let example = Recipe::read(example.split("```").next().unwrap()).unwrap();
        assert!(example.gaps().is_empty());

        for (key, value, said) in [
            ("joints", serde_json::json!({}), "missing field"),
            ("stance", serde_json::json!({"down": 5}), "front view"),
            ("view", "front".into(), "from the side"),
            ("hold", "sideways".into(), "unknown variant"),
        ] {
            let mut wrong = guard.clone();
            wrong[key] = value;
            let error = format!("{:#}", Recipe::read(&wrong.to_string()).unwrap_err());
            assert!(error.contains(said), "{error}");
        }
    }

    #[test]
    fn every_piece_fits_every_body_and_can_be_changed() {
        let kinds = [
            "eye", "hood", "hair", "ponytail", "helmet", "horns", "crest", "scarf", "cloak",
            "coat", "cuirass", "pauldron", "bracer", "greave", "sword", "spear", "axe", "hammer",
            "staff",
        ];
        let read = |build: &str, sex: &str, pieces: serde_json::Value| {
            let recipe = serde_json::json!({
                "body": {"build": build, "sex": sex, "of": "black"},
                "materials": {"black": {"kind": "metal", "colour": "#0a0a0c"}},
                "pieces": pieces,
            });
            Recipe::read(&recipe.to_string())
        };
        let outline = |recipe: &Recipe| {
            let standing = pose::poses(recipe, None, 1);
            Scene::new(recipe, &standing[0])
                .corners()
                .collect::<Vec<_>>()
        };
        for kind in kinds {
            for (build, sex) in [("slim", "woman"), ("heavy", "man")] {
                let one = |long: f32, wide: f32| {
                    let piece = serde_json::json!({"kind": kind, "of": "black", "long": long, "wide": wide});
                    let recipe = read(build, sex, serde_json::json!([piece])).unwrap();
                    assert!(recipe.gaps().is_empty(), "{kind}");
                    outline(&recipe)
                };
                let plain = one(1.0, 1.0);
                assert!(plain.iter().flatten().all(|n| n.is_finite()));
                assert_ne!(plain, one(1.6, 1.0), "{kind} long");
                assert_ne!(plain, one(1.0, 1.6), "{kind} wide");
                one(0.3, 0.3);
                one(3.0, 3.0);
            }
        }
        for (pieces, said) in [
            (
                r#"[{"kind": "sword", "of": "black"}, {"kind": "axe", "of": "black"}]"#,
                "one weapon",
            ),
            (
                r#"[{"kind": "cloak", "of": "black", "torn": 3}]"#,
                "torn is from",
            ),
            (
                r#"[{"kind": "cloak", "of": "black", "side": "near"}]"#,
                "side is for",
            ),
            (r#"[{"kind": "cloak", "of": "red"}]"#, "no material red"),
        ] {
            let pieces = serde_json::from_str(pieces).unwrap();
            let error = format!("{:#}", read("slim", "man", pieces).unwrap_err());
            assert!(error.contains(said), "{error}");
        }
    }

    #[test]
    fn a_weapon_is_held_in_its_own_way_and_no_move_begins_with_a_jump() {
        for weapon in ["sword", "spear", "axe", "hammer", "staff"] {
            for build in ["slim", "heavy"] {
                let recipe = format!(
                    r##"{{"body": {{"build": "{build}", "of": "black"}}, "materials": {{"black": {{"kind": "metal", "colour": "#0a0a0c"}}}},
                    "pieces": [{{"kind": "{weapon}", "of": "black"}}]}}"##
                );
                let recipe = Recipe::read(&recipe).unwrap();
                let leg = recipe.joints.ankle[1] - recipe.joints.hip[1];
                let at = |action: Move, share: f32| {
                    let blades = pose::blades(&recipe, action, 41);
                    blades[(share * 40.0) as usize][1]
                };
                let hip = |action: Move, n: usize| {
                    pose::poses(&recipe, Some(action), 41)[n]
                        .bone(recipe::Bone::Pelvis, Side::Near)
                        .apply(recipe.joints.hip)
                };
                let near = |a: Spot, b: Spot, said: &str| {
                    let far = (a[0] - b[0]).hypot(a[1] - b[1]) / leg;
                    assert!(far < 0.6, "{weapon} {build} {said}: {far:.2} legs");
                };
                near(at(Move::Cleave, 0.0), at(Move::Run, 0.5), "run, cleave");
                near(at(Move::Thrust, 0.0), at(Move::Dash, 0.5), "dash, thrust");
                near(at(Move::Attack, 0.0), at(Move::Idle, 0.0), "idle, attack");
                near(at(Move::Attack, 1.0), at(Move::Idle, 0.0), "attack, idle");
                for action in [Move::Attack, Move::Thrust, Move::Cleave] {
                    let lands = (action.lands(&recipe).unwrap() * 40.0).round();
                    let ahead = at(action, lands / 40.0)[0] - hip(action, lands as usize)[0];
                    assert!(ahead / leg > 1.2, "{weapon} {build} {action:?}: {ahead}");
                }
                let run = (at(Move::Run, 0.5)[0] - hip(Move::Run, 20)[0]) / leg;
                let front =
                    matches!(weapon, "spear" | "staff") || (weapon, build) == ("sword", "heavy");
                assert!(
                    if front { run > 1.0 } else { run < -0.8 },
                    "{weapon} {build}: {run}"
                );
            }
        }
    }

    #[test]
    fn from_the_front_a_hold_is_refused() {
        let front = blocks(66).replacen('{', r#"{"view": "front", "hold": "spear", "#, 1);
        let error = Recipe::read(&front).unwrap_err().to_string();
        assert!(error.contains("side view"), "{error}");
    }

    #[test]
    fn a_part_that_nobody_sees_is_told() {
        let told = |part: &str| {
            let recipe = format!(
                r##"{{"body": {{"of": "black"}}, "materials": {{"black": {{"kind": "metal", "colour": "#0a0a0c"}}}},
                "pieces": [{{"kind": "coat", "of": "black"}}], "parts": [{{"name": "lantern", {part},
                "shapes": [{{"of": "black", "points": [[390, 480, 1], [410, 480, 1], [410, 520, 1], [390, 520, 1]]}}]}}]}}"##
            );
            let recipe = Recipe::read(&recipe).unwrap();
            let (_, sheet) = draw(&recipe, None, Style::Silhouette, 64, None, Trail::None).unwrap();
            sheet.findings
        };
        let covered = told(r#""on": "pelvis""#);
        assert!(
            covered.len() == 1 && covered[0].problem.contains("lantern"),
            "{covered:?}"
        );
        assert!(told(r#""on": "pelvis", "above": "upper_arm""#).is_empty());
    }

    #[test]
    fn what_is_worn_on_both_sides_goes_to_the_far_joints() {
        let near = figure();
        let turned = blocks(66).replacen(
            "\"parts\"",
            r#""far_joints": {"shoulder": [44, 24], "elbow": [38, 35], "wrist": [32, 48], "hip": [56, 55], "knee": [62, 70], "ankle": [66, 90]}, "parts""#,
            1,
        );
        let turned = Recipe::read(&turned).unwrap();
        assert!(turned.parts.len() > near.parts.len());
        assert!(
            turned
                .parts
                .iter()
                .all(|part| !part.on.is_limb() || part.side != Side::Both)
        );
        assert_eq!(turned.gaps(), near.gaps());
    }

    #[test]
    fn when_a_blow_lands_the_point_is_in_front() {
        for file in ["heroine-silhouette", "knight-silhouette"] {
            let path = format!("{}/examples/figure/{file}.json", env!("CARGO_MANIFEST_DIR"));
            let recipe = Recipe::read(&std::fs::read_to_string(path).unwrap()).unwrap();
            let leg = recipe.joints.ankle[1] - recipe.joints.hip[1];
            for action in [
                Move::Attack,
                Move::Rise,
                Move::Spin,
                Move::Aerial,
                Move::Thrust,
                Move::Cleave,
            ] {
                let frames = action.frames(&recipe);
                let lands = action.lands(&recipe).unwrap() * (frames - 1) as f32;
                let n = lands.round() as usize;
                let tip = pose::blades(&recipe, action, frames)[n][1];
                let hip = pose::poses(&recipe, Some(action), frames)[n]
                    .bone(recipe::Bone::Pelvis, Side::Near)
                    .apply(recipe.joints.hip);
                let ahead = (tip[0] - hip[0]) / leg;
                assert!(ahead > 1.2, "{file} {action:?}: {ahead:.2} legs");
            }
        }
    }

    #[test]
    fn one_that_dies_lies_on_the_ground() {
        let poses = pose::poses(&figure(), Some(Move::Die), 24);
        let span = |n: usize| Scene::new(&figure(), &poses[n]).span();
        let tall = |n: usize| span(n)[1] - span(n)[0];
        assert!(tall(23) < tall(0) * 0.5, "{} of {}", tall(23), tall(0));
        assert!((span(23)[1] - 100.0).abs() < 2.0, "{:?}", span(23));
        // Its hands lie there too, and do not hang in the air.
        for recipe in ["heroine-silhouette", "knight-silhouette"] {
            let file = format!(
                "{}/examples/figure/{recipe}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            let recipe = Recipe::read(&std::fs::read_to_string(file).unwrap()).unwrap();
            let poses = pose::poses(&recipe, Some(Move::Die), 24);
            let still = Scene::new(&recipe, &pose::poses(&recipe, None, 1)[0]).span();
            let hand = poses[23].bone(recipe::Bone::Hand, Side::Near);
            let above = still[1] - hand.apply(recipe.joints.wrist)[1];
            assert!(
                (0.0..(still[1] - still[0]) * 0.12).contains(&above),
                "{above}"
            );
        }
    }

    #[test]
    fn a_joint_that_opens_is_found() {
        assert_eq!(figure().gaps(), Vec::<String>::new());
        let open = Recipe::read(&blocks(74)).unwrap();
        assert_eq!(open.gaps(), ["no shape on the shin covers the knee"]);
    }

    #[test]
    fn a_tiny_body_with_a_huge_weapon_is_refused() {
        // A body 0.1 high, and a blade 10000 long: billions of pixels.
        let tiny = blocks(66).replace("\"waist\"", "\"weapon\": [[50, 50], [9999, 50]], \"waist\"");
        let mut recipe = Recipe::read(&tiny).unwrap();
        for dot in recipe
            .parts
            .iter_mut()
            .flat_map(|part| &mut part.shapes)
            .flat_map(|shape| &mut shape.points)
        {
            dot.at = dot.at.map(|n| n / 1000.0);
        }
        let mut blade = recipe.parts[0].clone();
        blade.on = recipe::Bone::Weapon;
        blade.shapes[0].points[1].at = [9999.0, 50.0];
        recipe.parts.push(blade);
        for frames in [4, 64] {
            let error = draw(
                &recipe,
                Some(Move::Run),
                Style::default(),
                1024,
                Some(frames),
                Trail::None,
            )
            .unwrap_err();
            assert!(error.to_string().contains("too large"), "{error}");
        }
    }

    #[test]
    fn a_wrong_recipe_says_what_to_do() {
        let good = blocks(66);
        for (old, new, says) in [
            (r#""of": "skin""#, r#""of": "steel""#, "no material steel"),
            ("#c08060", "red", "not a colour"),
            (
                r#""knee": [50, 70]"#,
                r#""knee": [50, 20]"#,
                "above the knee",
            ),
            (r#""on": "foot""#, r#""on": "shin""#, "cannot stand"),
            (
                r#""on": "head""#,
                r#""on": "weapon""#,
                "joints needs `weapon`",
            ),
            ("[50, 90]", "[1e30, 90]", "too far away"),
        ] {
            let error = format!("{:#}", Recipe::read(&good.replace(old, new)).unwrap_err());
            assert!(error.contains(says), "{error}");
        }
        assert!(draw(&figure(), None, Style::default(), 5000, None, Trail::None).is_err());
        assert!(
            draw(
                &figure(),
                Some(Move::Run),
                Style::default(),
                1024,
                Some(64),
                Trail::None
            )
            .is_err()
        );
    }
}
