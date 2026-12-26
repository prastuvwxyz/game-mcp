//! `examples/lantern`: slopes, one-way floors, dash and joined tiles in a whole 2D game.

use std::{fs, path::Path};

use game_mcp::{
    adapter::web::WebGame,
    domain::script::parse,
    port::{Game, OpenOptions},
};
use serde_json::json;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// The solver finds the keys with the rules alone, and the same keys win in the page.
#[test]
fn every_firefly_of_the_lantern_can_be_brought_home() {
    let folder = tempfile::tempdir().unwrap();
    for file in ["move.js", "map.js", "make.js", "feel.js"] {
        let kit = fs::read_to_string(Path::new(ROOT).join("kit").join(file)).unwrap();
        let copy = fs::read_to_string(Path::new(ROOT).join("examples/lantern").join(file)).unwrap();
        assert!(kit == copy, "copy kit/{file} to examples/lantern again");
        fs::write(folder.path().join(file), kit).unwrap();
    }
    for file in [
        "examples/lantern/rules.js",
        "examples/lantern/level.js",
        "kit/solve.js",
        "tests/kit/keeper.js",
    ] {
        let from = Path::new(ROOT).join(file);
        fs::copy(&from, folder.path().join(from.file_name().unwrap())).unwrap();
    }
    fs::write(
        folder.path().join("index.html"),
        "<!doctype html><link rel=icon href=data:,><script type=module>
           import { wayHome } from './keeper.js';
           window.game = { scene: 'found', state: wayHome(), press() {}, hold() {}, step() {} };
         </script>",
    )
    .unwrap();
    let options = OpenOptions {
        width: 640,
        height: 360,
        ..OpenOptions::default()
    };
    let solver = WebGame::open(folder.path().to_str().unwrap(), &options).unwrap();
    let found = solver.play(&[]).unwrap().0;
    assert_eq!(found.errors, [""; 0]);
    assert_eq!(found.state["missing"], json!([]), "cannot be reached");

    let game = WebGame::open(&format!("{ROOT}/examples/lantern"), &options).unwrap();
    let keys = found.state["keys"].as_str().unwrap();
    let script = format!("press:Enter step:1 {keys}");
    let report = game.play(&parse(&script).unwrap()).unwrap().0;
    assert!(report.is_clean(), "{report:?}");
    let state = &report.state;
    assert_eq!(
        json!([report.scene, state["fireflies"], state["falls"]]),
        json!(["won", 11, 0])
    );
}

#[test]
fn thorns_send_the_keeper_back_to_the_last_fire() {
    let game = WebGame::open(&format!("{ROOT}/examples/lantern"), &OpenOptions::default()).unwrap();
    // Straight on, without a jump, into the first pit.
    let script = "press:Enter step:1 hold:ArrowRight step:400 release:ArrowRight step:60 \
                  expect:falls>=1 expect:x<38 expect:ground=true";
    let report = game.play(&parse(script).unwrap()).unwrap().0;
    assert!(report.is_clean(), "{report:?}");
}
