//! `examples/market`: a puzzle, a card game, an idle game and a rhythm game, first as rules, then in the page.

use std::{fs, path::Path, time::Duration};

use game_mcp::{
    adapter::web::WebGame,
    domain::{report::Report, script::parse},
    port::{Game, OpenOptions},
};
use serde_json::{Value, json};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn small() -> OpenOptions {
    OpenOptions {
        width: 640,
        height: 360,
        ..OpenOptions::default()
    }
}

/// What the rules alone say, from tests/kit/web/stalls.js.
fn rules() -> Value {
    let folder = tempfile::tempdir().unwrap();
    for file in ["cards.js", "prove.js", "big.js", "beat.js"] {
        let kit = fs::read_to_string(Path::new(ROOT).join("kit/web").join(file)).unwrap();
        let copy = fs::read_to_string(Path::new(ROOT).join("examples/market").join(file)).unwrap();
        assert!(kit == copy, "copy kit/web/{file} to examples/market again");
        fs::write(folder.path().join(file), kit).unwrap();
    }
    for file in [
        "examples/market/crates-rules.js",
        "examples/market/shadow-rules.js",
        "examples/market/satay-rules.js",
        "examples/market/gong-rules.js",
        "kit/web/economy.js",
        "tests/kit/web/stalls.js",
    ] {
        let from = Path::new(ROOT).join(file);
        fs::copy(&from, folder.path().join(from.file_name().unwrap())).unwrap();
    }
    fs::write(
        folder.path().join("index.html"),
        "<!doctype html><link rel=icon href=data:,><script type=module>
           import { stalls } from './stalls.js';
           window.game = { scene: 'open', state: {}, press() { this.state = stalls(); }, hold() {}, step() {} };
         </script>",
    )
    .unwrap();
    // Thousands of games are played here. While the page loads they would run into its time limit on a busy machine.
    let options = OpenOptions {
        call_timeout: Duration::from_secs(90),
        ..small()
    };
    let page = WebGame::open(folder.path().to_str().unwrap(), &options).unwrap();
    let report = page.play(&parse("press:Enter").unwrap()).unwrap().0;
    assert_eq!(report.errors, [""; 0]);
    report.state
}

fn play(script: &str) -> Report {
    let game = WebGame::open(&format!("{ROOT}/examples/market"), &small()).unwrap();
    let report = game.play(&parse(script).unwrap()).unwrap().0;
    assert!(report.is_clean(), "{report:?}");
    report
}

#[test]
fn the_stalls_are_fair_and_can_be_won() {
    let rules = rules();
    assert_eq!(rules["rooms"], json!([9, 17, 32, 43, 75]), "shortest ways");
    let wins = rules["wins"].as_f64().unwrap();
    assert!((0.4..0.85).contains(&wins), "the bot wins {wins}");
    assert_eq!(
        (&rules["unfair"], &rules["cards"]),
        (&json!([]), &json!(10))
    );
    let money = &rules["money"];
    for found in money["problems"].as_array().unwrap() {
        let found = found.as_str().unwrap();
        // The greedy buyer spends all on what is cheapest: that it meets a wall is right.
        let greedy = found.starts_with("greedy: a wall") || found.starts_with("greedy: goals");
        assert!(greedy, "{found}");
    }
    let sauce = money["buyers"]["saver"]["goals"]["sauce"].as_f64().unwrap();
    assert!((15.0..60.0).contains(&sauce), "sauce after {sauce} minutes");
    assert_eq!(rules["songs"], true);

    // The shortest ways win in the page too, room after room.
    let keys = rules["keys"].as_array().unwrap().iter();
    let rooms: Vec<_> = keys.map(|it| it.as_str().unwrap()).collect();
    let report = play(&format!("press:Digit1 {}", rooms.join(" press:Enter ")));
    let state = &report.state;
    assert_eq!(
        json!([report.scene, state["level"], state["moves"]]),
        json!(["won", 5, 75])
    );

    for (keys, score) in [(&rules["onTime"], 1.0), (&rules["late"], 0.6)] {
        let keys = keys.as_str().unwrap();
        let report = play(&format!("press:Digit4 press:Enter {keys} step:300"));
        let state = &report.state;
        assert_eq!(json!([report.scene, state["miss"]]), json!(["done", 0]));
        assert_eq!(state["score"].as_f64(), Some(score));
    }
}

#[test]
fn the_market_opens_every_stall() {
    // B lets the bot play one card, or end the turn.
    let turns = "press:KeyB step:90 ".repeat(30);
    let report = play(&format!("press:Digit2 {turns}"));
    assert!(report.state["fight"].as_u64().unwrap() > 1 || report.scene == "prize");

    let script = "press:Digit3 press:Digit1 step:60 press:Space press:Digit1 step:600 \
                  press:Digit2 press:Escape press:Digit3 step:60";
    let report = play(script);
    assert_eq!(report.state["owned"]["fan"], 0, "a test never keeps a save");
    let report = play("press:Digit3 press:Digit1 step:600");
    assert_eq!(report.state["owned"]["fan"], 1);
    assert_eq!(report.state["money"], "6");
}
