//! `game-mcp puppet` on a picture that we drew ourselves.

use std::{fs, path::Path};

use game_mcp::{
    adapter::files::{
        figure,
        puppet::{live, make},
    },
    domain::figure::{Style, Trail},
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
        Some(8),
        None,
    )
    .unwrap();
    assert_eq!((shown.frames, shown.looped), (8, true));
    assert!(fs::metadata(place("idle.png")).unwrap().len() > 1000);
    let parts = make(
        &place("knight.json"),
        &place("parts.png"),
        160,
        None,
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
        let moves = part["moves"].as_array().unwrap();
        let whole = (across + 1) * (down + 1) * 2;
        assert!(
            moves
                .iter()
                .all(|now| now.as_array().unwrap().len() == whole)
        );
        // Something of it moves, and nothing jumps.
        let far = moves.iter().flat_map(|now| now.as_array().unwrap());
        let far = far.map(|n| n.as_i64().unwrap().abs()).max().unwrap();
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
        let wrong = make(&own.join("a.json"), &place("a.png"), 160, Some(8), None).unwrap_err();
        assert!(format!("{wrong:#}").contains("in the folder"), "{wrong:#}");
    }
    fs::remove_file(place("knight.png")).unwrap();
    let wrong = make(
        &place("knight.json"),
        &place("idle.png"),
        160,
        Some(8),
        None,
    )
    .unwrap_err();
    assert!(format!("{wrong:#}").contains("knight.png"), "{wrong:#}");
}
