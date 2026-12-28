//! `examples/shop`: thirty days in a moment with several keepers, then two days in the page with real keys.

use std::{fs, path::Path};

use game_mcp::{
    adapter::web::WebGame,
    domain::script::parse,
    port::{Game, OpenOptions},
};
use serde_json::{Value, json};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn small() -> OpenOptions {
    OpenOptions {
        width: 480,
        height: 270,
        ..OpenOptions::default()
    }
}

/// What the rules alone say, from tests/kit/web/keepers.js.
fn rules() -> Value {
    let kit = fs::read_to_string(Path::new(ROOT).join("kit/web/shop.js")).unwrap();
    let copy = fs::read_to_string(Path::new(ROOT).join("examples/shop/shop.js")).unwrap();
    assert!(kit == copy, "copy kit/web/shop.js to examples/shop again");
    let folder = tempfile::tempdir().unwrap();
    for file in [
        "kit/web/shop.js",
        "kit/web/days.js",
        "examples/shop/rules.js",
        "tests/kit/web/keepers.js",
    ] {
        let from = Path::new(ROOT).join(file);
        fs::copy(&from, folder.path().join(from.file_name().unwrap())).unwrap();
    }
    fs::write(
        folder.path().join("index.html"),
        "<!doctype html><link rel=icon href=data:,><script type=module>
           import { keepers } from './keepers.js';
           window.game = { scene: 'open', state: {}, press() { this.state = keepers(); }, hold() {}, step() {} };
         </script>",
    )
    .unwrap();
    // Only when the page is open: while it loads, so much work would run into its time limit on a busy machine.
    let options = OpenOptions {
        call_timeout: std::time::Duration::from_secs(90),
        ..small()
    };
    let page = WebGame::open(folder.path().to_str().unwrap(), &options).unwrap();
    let report = page.play(&parse("press:Enter").unwrap()).unwrap().0;
    assert_eq!(report.errors, [""; 0]);
    report.state
}

#[test]
fn a_bot_keeps_the_shop_for_thirty_days() {
    let rules = rules();
    assert_eq!(rules["problems"], json!([]));
    assert_eq!(rules["idle"], 0, "who does nothing keeps the shop");
    // Something new every few days, and all of it within the month.
    let bought = rules["bought"].as_array().unwrap();
    assert_eq!(bought.len(), 5, "{bought:?}");

    // The same two days in the page, key by key.
    let keys = rules["keys"].as_str().unwrap();
    let game = WebGame::open(&format!("{ROOT}/examples/shop"), &small()).unwrap();
    // A finger on the shelf finds the goods that lie there.
    let tapped = game
        .eval(
            "(({ view }) => view.targets.filter(it => !it.userData.side).map(it => {
               const at = it.position.clone().project(view.camera);
               return view.at((at.x + 1) / 2 * innerWidth, (1 - at.y) / 2 * innerHeight) === it.userData.id;
             }))(window.game)",
        )
        .unwrap();
    assert_eq!(tapped, "[true,true,true,true,true,true]");
    let report = game.play(&parse(keys).unwrap()).unwrap().0;
    assert!(report.is_clean(), "{report:?}");
    let state = &report.state;
    assert_eq!(report.scene, "evening");
    for name in ["day", "money", "served", "lost", "stars", "debts"] {
        assert_eq!(state[name], rules["after"][name], "{name}");
    }
}
