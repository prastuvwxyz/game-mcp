//! `game-mcp puppet` on a picture that we drew ourselves.

use std::{fs, path::Path};

use game_mcp::{
    adapter::files::{
        figure, picture,
        puppet::{Wanted, live, make},
    },
    domain::{
        effect::Drawn,
        figure::{Move, Style, Trail},
    },
};

#[test]
fn a_drawn_knight_breathes_from_a_recipe_beside_its_picture() {
    let folder = tempfile::tempdir().unwrap();
    let place = |name: &str| folder.path().join(name);
    let recipe = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/figure/knight-front.json");
    let drawn = figure::Wish {
        action: None,
        style: Style::Anime,
        height: 200,
        frames: None,
        trail: Trail::None,
        ground: None,
    };
    let sheet = figure::make(&recipe, &place("knight.png"), &drawn).unwrap();
    let [x, y] = sheet.foot;
    let text = format!(
        r#"{{"picture": {{"file": "knight.png"}}, "parts": [
            {{"name": "body", "moves": "breathes", "joint": [{x}, {y}]}},
            {{"name": "head", "on": "body", "moves": "turns", "joint": [{x}, {}],
              "areas": [[[0, 0], [{w}, 0], [{w}, {neck}], [0, {neck}]]]}}]}}"#,
        y - 160,
        w = sheet.width,
        neck = y - 165,
    );
    fs::write(place("knight.json"), text).unwrap();
    let shown = make(
        &place("knight.json"),
        &place("idle.png"),
        160,
        Wanted::Move(Move::Idle, Some(8)),
        None,
    )
    .unwrap();
    assert_eq!((shown.frames, shown.looped), (8, true));
    assert!(fs::metadata(place("idle.png")).unwrap().len() > 1000);
    let parts = make(
        &place("knight.json"),
        &place("parts.png"),
        160,
        Wanted::Parts,
        Some("#7896a5"),
    )
    .unwrap();
    assert_eq!(parts.frames, 2);
    let told = live(&place("knight.json"), &place("live.png"), 160).unwrap();
    assert_eq!(told.parts, ["body", "head"]);
    let data: serde_json::Value =
        serde_json::from_slice(&fs::read(place("live.json")).unwrap()).unwrap();
    assert_eq!(data["picture"], "live.png");
    for part in data["parts"].as_array().unwrap() {
        let [across, down] = [0, 1].map(|n| part["net"][n].as_u64().unwrap() as usize);
        let way: Vec<Vec<i64>> = serde_json::from_value(part["ways"][0].clone()).unwrap();
        let whole = (across + 1) * (down + 1) * 2;
        assert!(way.iter().all(|now| now.len() == whole));
        // Something of it moves, and nothing jumps.
        let far = |now: &Vec<i64>| now.iter().zip(&way[0]).map(|(a, b)| (a - b).abs()).max();
        let far = way.iter().filter_map(far).max().unwrap();
        assert!((5..200).contains(&far), "{far}");
    }
    // The recipe is not written over.
    assert!(live(&place("knight.json"), &place("knight.png"), 160).is_err());
    // A recipe from a stranger reads nothing outside its folder.
    let own = place("own");
    fs::create_dir(&own).unwrap();
    let text = fs::read_to_string(place("knight.json")).unwrap();
    for outside in ["../knight.png", place("knight.png").to_str().unwrap()] {
        let leaves = text.replace("knight.png", &outside.replace('\\', "/"));
        fs::write(own.join("a.json"), leaves).unwrap();
        let wrong = make(
            &own.join("a.json"),
            &place("a.png"),
            160,
            Wanted::Move(Move::Idle, Some(8)),
            None,
        )
        .unwrap_err();
        assert!(format!("{wrong:#}").contains("in the folder"), "{wrong:#}");
    }
    fs::remove_file(place("knight.png")).unwrap();
    let wrong = make(
        &place("knight.json"),
        &place("idle.png"),
        160,
        Wanted::Move(Move::Idle, Some(8)),
        None,
    )
    .unwrap_err();
    assert!(format!("{wrong:#}").contains("knight.png"), "{wrong:#}");
}

#[test]
fn a_figure_from_pictures_of_its_parts_has_all_moves() {
    let folder = tempfile::tempdir().unwrap();
    let place = |name: &str| folder.path().join(name);
    // Every part is the same bar on a white sheet.
    let bar = |n: u32| {
        let inside = (15..45).contains(&(n % 60)) && (15..125).contains(&(n / 60));
        if inside {
            [40, 70, 160, 255]
        } else {
            [255, 255, 255, 255]
        }
    };
    let bar = Drawn {
        width: 60,
        height: 140,
        pixels: (0..60 * 140).flat_map(bar).collect(),
    };
    picture::save(&bar, &place("bar.png")).unwrap();
    let piece = |name: &str, on: &str, more: &str| {
        format!(
            r#"{{"name": "{name}", "on": "{on}", "picture": {{"file": "bar.png"}}, "pins": [[30, 20], [30, 120]]{more}}}"#
        )
    };
    let pieces = [
        piece(
            "cape",
            "chest",
            r#", "cloth": true, "at": [[90, 60], [70, 150]]"#,
        ),
        piece("far thigh", "thigh", r#", "side": "far", "light": 0.6"#),
        piece("far shin", "shin", r#", "side": "far""#),
        piece(
            "far foot",
            "foot",
            r#", "side": "far", "at": [[112, 290], [112, 310]]"#,
        ),
        piece("thigh", "thigh", ""),
        piece("shin", "shin", ""),
        piece(
            "foot",
            "foot",
            r#", "at": [[100, 290], [100, 310]], "wide": -1"#,
        ),
        piece("chest", "chest", r#", "at": [[100, 50], [100, 130]]"#),
        piece("head", "head", r#", "at": [[100, 10], [100, 50]]"#),
        piece("sword", "weapon", ""),
        piece("upper arm", "upper_arm", ""),
        piece("forearm", "forearm", ""),
    ];
    let text = format!(
        r#"{{"joints": {{"neck": [100, 50], "shoulder": [96, 62], "elbow": [96, 100], "wrist": [108, 135], "waist": [100, 120],
             "hip": [100, 150], "knee": [100, 220], "ankle": [100, 290], "weapon": [[110, 140], [200, 160]]}},
             "far_joints": {{"shoulder": [106, 62], "elbow": [106, 100], "wrist": [118, 135], "hip": [106, 150], "knee": [110, 220], "ankle": [112, 290]}},
             "pieces": [{}]}}"#,
        pieces.join(",")
    );
    fs::write(place("recipe.json"), &text).unwrap();
    let recipe = place("recipe.json");
    let still = make(&recipe, &place("still.png"), 120, Wanted::Still, None).unwrap();
    assert_eq!(still.frames, 1);
    let parts = make(&recipe, &place("parts.png"), 120, Wanted::Parts, None).unwrap();
    assert_eq!(parts.frames, 12);
    let blow = Wanted::Move(Move::Attack, Some(9));
    let blow = make(&recipe, &place("attack.png"), 120, blow, None).unwrap();
    assert_eq!(blow.frames, 9);
    assert!(blow.lands.is_some_and(|frame| (2..8).contains(&frame)));

    let told = live(&recipe, &place("live.png"), 120).unwrap();
    assert_eq!(told.moves.len(), 15);
    let data: serde_json::Value =
        serde_json::from_slice(&fs::read(place("live.json")).unwrap()).unwrap();
    let number = |name: &str| told.moves.iter().position(|own| own == name).unwrap();
    let ways = |part: &str, action: &str| -> Vec<Vec<f32>> {
        let parts = data["parts"].as_array().unwrap();
        let own = parts.iter().find(|own| own["name"] == part).unwrap();
        serde_json::from_value(own["ways"][number(action)].clone()).unwrap()
    };
    let lowest = |now: &[f32]| now.iter().skip(1).step_by(2).copied().fold(0.0, f32::max) / 10.0;
    let ground = data["foot"][1].as_f64().unwrap() as f32;
    // One foot is always on the ground in a walk.
    for (near, far) in ways("foot", "walk").iter().zip(&ways("far foot", "walk")) {
        let low = lowest(near).max(lowest(far));
        assert!((low - ground).abs() < 6.0, "{low} {ground}");
    }
    // The cape does not go through the ground when it falls down with the figure.
    let cape = ways("cape", "die")
        .iter()
        .map(|now| lowest(now))
        .fold(0.0, f32::max);
    assert!(cape < ground + 1.5, "{cape} {ground}");
    // A narrow lining held at the same places moves as the cape does.
    let lined = text.replacen(
        r#"{"name": "cape""#,
        r#"{"name": "lining", "on": "chest", "picture": {"file": "bar.png"}, "pins": [[30, 20], [30, 120]], "wide": 0.3,
            "cloth": true, "at": [[90, 60], [70, 150]]}, {"name": "cape""#,
        1,
    );
    fs::write(place("lined.json"), lined).unwrap();
    live(&place("lined.json"), &place("two.png"), 120).unwrap();
    let two: serde_json::Value =
        serde_json::from_slice(&fs::read(place("two.json")).unwrap()).unwrap();
    let middle = |part: usize, moment: usize| {
        let way = &two["parts"][part]["ways"][number("thrust")][moment];
        let way: Vec<f32> = serde_json::from_value(way.clone()).unwrap();
        let last =
            &way[way.len() - 2 * (two["parts"][part]["net"][0].as_u64().unwrap() as usize + 1)..];
        [0, 1].map(|k| last.iter().skip(k).step_by(2).sum::<f32>() / (last.len() / 2) as f32)
    };
    let moments = two["parts"][0]["ways"][number("thrust")]
        .as_array()
        .unwrap()
        .len();
    for moment in 0..moments {
        let ([ax, ay], [bx, by]) = (middle(0, moment), middle(1, moment));
        assert!(
            (ax - bx).hypot(ay - by) < 15.0,
            "{moment}: {ax} {ay}, {bx} {by}"
        );
    }
    // The blade goes a long way in a blow, and is told to the game.
    let tips: Vec<f32> = ways("sword", "attack").iter().map(|now| now[5]).collect();
    let span = tips
        .iter()
        .fold(0.0, |far: f32, y| far.max((y - tips[0]).abs()))
        / 10.0;
    assert!(span > 40.0, "{span}");
    assert_eq!(data["blade"]["part"], 9);

    for (from, to, says) in [
        (
            "[100, 10], [100, 50]",
            "[1e30, 10], [100, 50]",
            "too far away",
        ),
        (
            r#""on": "head", "#,
            r#""on": "head", "follows": 2, "#,
            "follows",
        ),
        (
            r#", "at": [[100, 10], [100, 50]]"#,
            "",
            "say where its pins come to",
        ),
        (
            r#""file": "bar.png""#,
            r#""file": "../bar.png""#,
            "in the folder",
        ),
    ] {
        fs::write(place("wrong.json"), text.replacen(from, to, 1)).unwrap();
        let wrong = live(&place("wrong.json"), &place("a.png"), 120).unwrap_err();
        assert!(format!("{wrong:#}").contains(says), "{wrong:#}");
    }
}

#[test]
fn one_picture_from_the_side_is_cut_and_has_all_moves() {
    let folder = tempfile::tempdir().unwrap();
    let place = |name: &str| folder.path().join(name);
    // An arm before the chest, a leg, and a head, on green.
    let of = |x: u32, y: u32| match (x, y) {
        (86..110, 56..150) => [170, 60, 50, 255],
        (80..120, 10..50) => [200, 160, 120, 255],
        (70..130, 50..150) => [120, 120, 140, 255],
        (82..118, 150..220) => [60, 70, 150, 255],
        (86..114, 220..285) => [70, 110, 160, 255],
        (86..140, 285..310) => [120, 90, 60, 255],
        _ => [60, 170, 90, 255],
    };
    let drawn = Drawn {
        width: 200,
        height: 330,
        pixels: (0..200 * 330).flat_map(|n| of(n % 200, n / 200)).collect(),
    };
    picture::save(&drawn, &place("side.png")).unwrap();
    let text = r#"{"picture": {"file": "side.png"},
        "drawn": {"neck": [100, 50], "shoulder": [98, 66], "elbow": [98, 104], "wrist": [98, 138], "waist": [100, 120],
            "hip": [100, 150], "knee": [100, 220], "ankle": [100, 288]},
        "joints": {"neck": [100, 50], "shoulder": [98, 66], "elbow": [98, 104], "wrist": [98, 138], "waist": [100, 120],
            "hip": [100, 150], "knee": [94, 220], "ankle": [84, 287]},
        "far_joints": {"shoulder": [106, 66], "elbow": [106, 104], "wrist": [106, 138], "hip": [104, 150], "knee": [112, 220], "ankle": [118, 287]},
        "pieces": [
            {"name": "far foot", "on": "foot", "of": "foot", "side": "far"},
            {"name": "far shin", "on": "shin", "of": "shin", "side": "far", "light": 0.7},
            {"name": "far thigh", "on": "thigh", "of": "thigh", "side": "far"},
            {"name": "foot", "on": "foot", "areas": [[[80, 285], [145, 285], [145, 315], [80, 315]]]},
            {"name": "shin", "on": "shin", "areas": [[[80, 220], [120, 220], [120, 285], [80, 285]]]},
            {"name": "thigh", "on": "thigh", "areas": [[[78, 150], [122, 150], [122, 220], [78, 220]]],
             "under": [{"like": [100, 180], "points": [[100, 120], [118, 150], [100, 180], [82, 150]], "line": 2}]},
            {"name": "chest", "on": "chest", "areas": []},
            {"name": "head", "on": "head", "areas": [[[78, 5], [122, 5], [122, 50], [78, 50]]]},
            {"name": "forearm", "on": "forearm", "areas": [[[86, 104], [110, 104], [110, 150], [86, 150]]], "round": [[98, 104, 12]]},
            {"name": "upper arm", "on": "upper_arm", "areas": [[[86, 56], [110, 56], [110, 104], [86, 104]]], "round": [[98, 104, 12]]}]}"#;
    fs::write(place("recipe.json"), text).unwrap();
    let told = live(&place("recipe.json"), &place("live.png"), 300).unwrap();
    assert_eq!(told.moves.len(), 15);
    assert_eq!(told.parts.len(), 10);
    // The legs stand apart, as `joints` says: 34 of 300 pixels from ankle to ankle.
    let data: serde_json::Value =
        serde_json::from_slice(&fs::read(place("live.json")).unwrap()).unwrap();
    let left = |part: &str| {
        let parts = data["parts"].as_array().unwrap();
        let own = parts.iter().find(|own| own["name"] == part).unwrap();
        own["ways"][0][0][0].as_f64().unwrap() / 10.0
    };
    let apart = left("far foot") - left("foot");
    assert!((apart - 34.0).abs() < 3.0, "{apart}");

    for (from, to, says) in [
        (
            r#"{"picture": {"file": "side.png"},"#,
            "{",
            "the one \"picture\"",
        ),
        (
            r#""areas": []"#,
            r#""areas": [[[0, 0], [9, 0], [9, 9]]]"#,
            "takes what the others leave",
        ),
        (r#""of": "shin""#, r#""of": "fin""#, "no piece fin"),
        (
            "[100, 180], \"points\"",
            "[2, 2], \"points\"",
            "not on the figure",
        ),
        (
            "[100, 180], \"points\"",
            "[-900, 180], \"points\"",
            "not on the figure",
        ),
        ("[[98, 104, 12]]", "[[98, 104, -12]]", "how far"),
        (
            "[[[78, 5], [122, 5], [122, 50], [78, 50]]]",
            "[[[78, 5], [122, 5]]]",
            "at least 3 places",
        ),
        (
            r#""of": "shin""#,
            r#""of": "far foot""#,
            "no piece far foot",
        ),
        (
            r#""of": "shin""#,
            r#""of": "shin", "areas": []"#,
            "one of them",
        ),
        (
            "[78, 5], [122, 5], [122, 50], [78, 50]",
            "[1, 1], [9, 1], [9, 9]",
            "piece head",
        ),
    ] {
        assert!(text.contains(from), "{from}");
        fs::write(place("wrong.json"), text.replacen(from, to, 1)).unwrap();
        let wrong = live(&place("wrong.json"), &place("a.png"), 120).unwrap_err();
        assert!(format!("{wrong:#}").contains(says), "{says}: {wrong:#}");
    }
}
