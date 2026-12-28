//! The code that `guide` hands out, checked in a real browser by tests/kit/web/checks.js.

use std::{fs, path::Path};

use game_mcp::{
    adapter::{
        files::{music, sound, terrain},
        web::WebGame,
    },
    port::Game,
};
use serde_json::json;

#[test]
fn the_kit_does_what_it_says() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = tempfile::tempdir().unwrap();
    for from in ["kit/web", "tests/kit/web"] {
        for file in fs::read_dir(root.join(from)).unwrap() {
            let file = file.unwrap();
            fs::copy(file.path(), folder.path().join(file.file_name())).unwrap();
        }
    }
    for file in fs::read_dir(root.join("examples/village/vendor")).unwrap() {
        let file = file.unwrap();
        fs::copy(file.path(), folder.path().join(file.file_name())).unwrap();
    }
    let recipe = root.join("examples/terrains/island.json");
    let made = terrain::make(&recipe, &folder.path().join("island")).unwrap();
    assert_eq!((made.findings, made.tiles), (vec![], 16));
    sound::make(
        &root.join("tests/kit/sounds.json"),
        &folder.path().join("sounds"),
    )
    .unwrap();
    let made = music::make(
        &root.join("tests/kit/music.json"),
        &folder.path().join("music"),
    )
    .unwrap();
    assert_eq!(made.parts.len(), 4);
    let game = WebGame::open(folder.path().to_str().unwrap(), &crate::patient()).unwrap();
    game.eval("await game.over; return 'over'").unwrap();
    let (report, _) = game.play(&[]).unwrap();
    assert_eq!(report.errors, [""; 0]);
    assert_eq!(report.state["failures"], json!([]));
    assert!(report.state["checks"].as_u64().unwrap() > 200);
}
