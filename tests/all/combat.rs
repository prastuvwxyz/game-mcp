//! `examples/duel`: the combat kit in a whole game. Is it fair, and does the page show what the rules say?

use std::{fs, path::Path};

use game_mcp::{
    adapter::web::WebGame,
    domain::script::parse,
    port::{Game, OpenOptions},
};
use serde_json::json;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Each way to play has 40 fights, without drawing: care wins, also a quarter of a second late, and no lazy way does.
#[test]
fn care_wins_the_duel_and_no_lazy_way_does() {
    let folder = tempfile::tempdir().unwrap();
    for file in ["fight.js", "melee.js", "make.js", "feel.js"] {
        let kit = fs::read_to_string(Path::new(ROOT).join("kit/web").join(file)).unwrap();
        let copy = fs::read_to_string(Path::new(ROOT).join("examples/duel").join(file)).unwrap();
        assert!(kit == copy, "copy kit/web/{file} to examples/duel again");
        fs::write(folder.path().join(file), kit).unwrap();
    }
    for file in [
        "examples/duel/rules.js",
        "kit/web/combo.js",
        "tests/kit/web/duellists.js",
    ] {
        let from = Path::new(ROOT).join(file);
        fs::copy(&from, folder.path().join(from.file_name().unwrap())).unwrap();
    }
    fs::write(
        folder.path().join("index.html"),
        "<!doctype html><link rel=icon href=data:,><script type=module>
           import { WAYS, trial } from './duellists.js';
           import { mistakes } from './combo.js';
           import { LEVELS } from './fight.js';
           import { SETS } from './rules.js';
           const { KNIGHT, RAIDER, BRUTE } = SETS, enemy = { sign: 24, safe: 99 };
           const state = {
             ways: Object.fromEntries(Object.keys(WAYS).map(way => [way, trial(way, 40)])),
             mistakes: [...mistakes(KNIGHT, { light: 'slash', heavy: 'smash' }, LEVELS), ...mistakes(RAIDER, { chop: 'chop' }, LEVELS, enemy), ...mistakes(BRUTE, { slam: 'slam', chop: 'chop' }, LEVELS, enemy)],
           };
           window.game = { scene: 'trial', state, press() {}, hold() {}, step() {} };
         </script>",
    )
    .unwrap();
    let game = WebGame::open(folder.path().to_str().unwrap(), &OpenOptions::default()).unwrap();
    let report = game.play(&[]).unwrap().0;
    assert_eq!(report.errors, [""; 0]);
    assert_eq!(report.state["mistakes"], json!([]));
    let ways = report.state["ways"].as_object().unwrap();
    assert_eq!(ways.len(), 7);
    for (way, told) in ways {
        let count = |key: &str| told[key].as_u64().unwrap();
        let is_fair = match way.as_str() {
            "careful" | "person" => count("won") >= 32,
            _ => count("won") <= 8,
        };
        assert!(is_fair, "{way}: {told}");
        assert_eq!(count("play"), 0, "{way}: a fight without end");
        assert!(count("attackers") <= 2, "{way}: {told}");
    }
}

#[test]
fn the_duel_shows_a_combo_and_its_end() {
    // Tiny: the processor draws it.
    let options = OpenOptions {
        width: 320,
        height: 180,
        ..OpenOptions::default()
    };
    let duel = format!("{ROOT}/examples/duel");
    let game = WebGame::open(&duel, &options).unwrap();
    let play = |script: &str| {
        let report = game.play(&parse(script).unwrap()).unwrap().0;
        assert!(report.is_clean(), "{script}: {report:?}");
        report
    };
    let does = |script: &str| play(script).state["hero"]["does"].clone();
    // Nobody is near: the combo goes on in the air.
    assert_eq!(does("press:Enter step:20 press:KeyJ step:2"), "slash");
    assert_eq!(does("step:6 press:KeyJ step:2"), "slash2");
    assert_eq!(does("step:7 press:KeyJ step:2"), "finish");
    let end = play("step:1200");
    assert_eq!(
        json!([end.scene, end.state["hero"]["hp"]]),
        json!(["lost", 0])
    );
    let again = play("press:Enter step:1");
    assert_eq!(again.scene, "play");
    assert_eq!(again.state["hero"]["hp"], 100);
}
