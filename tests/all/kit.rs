//! The code that `guide` hands out, checked in a real browser by tests/kit/web/checks.js.

use std::{fs, path::Path};

use game_mcp::{
    adapter::{
        files::{music, sound, terrain},
        guide,
        web::WebGame,
    },
    domain::{
        ideas::{Wish, deal},
        script::parse,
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

#[test]
fn a_game_made_from_ideas_runs_to_its_end_before_anybody_has_written_a_line() {
    let parts = [
        "feed the animals",
        "sneak past the guard",
        "xylophone",
        "pack the bags",
    ];
    let wish = Wish {
        about: "a night in the woods".to_owned(),
        parts: parts.map(str::to_owned).to_vec(),
        ..Wish::default()
    };
    let folder = tempfile::tempdir().unwrap();
    guide::save_plan(&wish.about, &deal(&wish).unwrap(), folder.path()).unwrap();
    let game = WebGame::open(folder.path().to_str().unwrap(), &crate::patient()).unwrap();
    // Enter begins, goes on and ends an evening. At the end it would begin another day, so the last part, which the
    // arrow down empties, is left without it.
    let (round, leave) = ("press:Enter step:70 ", "press:ArrowDown step:4 ");
    let script = format!(
        "expect:scene=title {} expect:part=3 {} step:35 press:Enter until:scene=over",
        round.repeat(50),
        leave.repeat(30)
    );
    let (report, _) = game.play(&parse(&script).unwrap()).unwrap();
    assert_eq!((report.errors, report.failed), (vec![], vec![]));
    assert_eq!(
        report.state["shares"].as_array().unwrap().len(),
        parts.len()
    );
}

#[test]
fn a_finger_that_stays_down_skips_no_page() {
    let wish = Wish {
        about: "a night in the woods".to_owned(),
        parts: vec!["xylophone".to_owned(), "zylophone".to_owned()],
        ..Wish::default()
    };
    let folder = tempfile::tempdir().unwrap();
    guide::save_plan(&wish.about, &deal(&wish).unwrap(), folder.path()).unwrap();
    let game = WebGame::open(folder.path().to_str().unwrap(), &crate::patient()).unwrap();
    // The page before a part, and not the part: that one waits until the finger comes anew.
    let script = "touch:1,195,300 step:120 expect:scene=before lift:1 step:2 \
                  touch:1,195,300 step:120 expect:scene=xylophone lift:1 step:2 \
                  touch:1,195,300 step:120 expect:scene=after lift:1 step:2 tap:195,300 step:2 expect:scene=before";
    let (report, _) = game.play(&parse(script).unwrap()).unwrap();
    assert_eq!((report.errors, report.failed), (vec![], vec![]));
}
