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
    for file in [
        "move.js", "map.js", "make.js", "feel.js", "paper.js", "look.js", "input.js",
    ] {
        let kit = fs::read_to_string(Path::new(ROOT).join("kit/web").join(file)).unwrap();
        let copy = fs::read_to_string(Path::new(ROOT).join("examples/lantern").join(file)).unwrap();
        assert!(kit == copy, "copy kit/web/{file} to examples/lantern again");
        fs::write(folder.path().join(file), kit).unwrap();
    }
    for file in [
        "examples/lantern/rules.js",
        "examples/lantern/level.js",
        "kit/web/solve.js",
        "tests/kit/web/keeper.js",
    ] {
        let from = Path::new(ROOT).join(file);
        fs::copy(&from, folder.path().join(from.file_name().unwrap())).unwrap();
    }
    fs::write(
        folder.path().join("index.html"),
        "<!doctype html><link rel=icon href=data:,><script type=module>
           import { wayHome } from './keeper.js';
           window.game = { scene: 'open', state: {}, press() { this.state = wayHome(); }, hold() {}, step() {} };
         </script>",
    )
    .unwrap();
    let options = OpenOptions {
        width: 640,
        height: 360,
        call_timeout: std::time::Duration::from_secs(90),
        ..OpenOptions::default()
    };
    // Only when the page is open: while it loads, so much work would run into its time limit on a busy machine.
    let solver = WebGame::open(folder.path().to_str().unwrap(), &options).unwrap();
    let found = solver.play(&parse("press:Enter").unwrap()).unwrap().0;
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

/// Flat or deep is only the picture: the same keys give the same state.
#[test]
fn the_lantern_plays_the_same_with_depth() {
    let from = Path::new(ROOT).join("examples/lantern");
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("vendor")).unwrap();
    for part in ["", "vendor"] {
        for file in fs::read_dir(from.join(part)).unwrap() {
            let file = file.unwrap();
            if file.path().is_file() {
                fs::copy(file.path(), folder.path().join(part).join(file.file_name())).unwrap();
            }
        }
    }
    let page = fs::read_to_string(from.join("index.html")).unwrap();
    let deep = "<script>history.replaceState(null, '', location.search + '&deep')</script>";
    fs::write(folder.path().join("index.html"), format!("{deep}{page}")).unwrap();
    let options = OpenOptions {
        width: 320,
        height: 180,
        ..OpenOptions::default()
    };
    let script = "press:Enter step:1 hold:ArrowRight step:128 press:Space hold:Space step:14 press:KeyX step:60";
    let [flat, deep] = [from.as_path(), folder.path()].map(|folder| {
        let game = WebGame::open(folder.to_str().unwrap(), &options).unwrap();
        let mut report = game.play(&parse(script).unwrap()).unwrap().0;
        assert!(report.is_clean(), "{report:?}");
        let view = report.state.as_object_mut().unwrap().remove("view");
        (view, report.state)
    });
    assert_eq!((flat.0, deep.0), (Some(json!("flat")), Some(json!("deep"))));
    assert_eq!(flat.1, deep.1);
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

#[test]
fn the_lantern_is_played_with_a_gamepad() {
    let options = OpenOptions {
        width: 320,
        height: 180,
        ..OpenOptions::default()
    };
    let game = WebGame::open(&format!("{ROOT}/examples/lantern"), &options).unwrap();
    // A stick that hardly moves is at rest; a press is one step long.
    let script = "pad:start step:30 stick:left,0.1,0 step:30 expect:x=2.2 stick:left,1,0 step:40 expect:x>4 \
                  expect:ground=true pad:a,down step:10 expect:ground=false pad:a,up step:40 expect:ground=true \
                  pad:a step:3 expect:ground=false stick:left,0,0 step:60 expect:ground=true expect:scene=play";
    let report = game.play(&parse(script).unwrap()).unwrap().0;
    assert!(report.is_clean(), "{report:?}");
}
