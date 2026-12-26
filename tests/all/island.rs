//! `examples/island` from its recipes to its last chest.

use std::{fs, path::Path, process::Command};

use game_mcp::{
    adapter::web::WebGame,
    domain::script::parse_with_bot,
    port::{Game, OpenOptions},
};

/// Everything is made in a copy, so a test never writes into the repository.
fn made(folder: &Path) -> std::path::PathBuf {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
    let island = folder.join("examples/island");
    fs::create_dir_all(island.join("recipes")).unwrap();
    for from in ["", "recipes"] {
        for file in fs::read_dir(repository.join("examples/island").join(from)).unwrap() {
            let file = file.unwrap().path();
            if file.is_file() {
                fs::copy(&file, island.join(from).join(file.file_name().unwrap())).unwrap();
            }
        }
    }
    for needed in [
        "kit",
        "examples/models",
        "examples/terrains",
        "examples/world",
        "examples/forest",
    ] {
        std::os::unix::fs::symlink(repository.join(needed), folder.join(needed)).unwrap();
    }
    let run = Command::new("sh")
        .arg(island.join("make.sh"))
        .env("GAME_MCP", env!("CARGO_BIN_EXE_game-mcp"))
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    island
}

#[test]
fn the_island_is_made_from_recipes_and_can_be_won() {
    let folder = tempfile::tempdir().unwrap();
    let island = made(folder.path());
    let game = WebGame::open(island.to_str().unwrap(), &OpenOptions::default()).unwrap();
    let bot = include_str!("../../examples/bots/island.js");
    let script = "step:1 expect:scene=play expect:foes.length=5 bot:7200 expect:scene=won expect:hasKey=true expect:chest.isOpen=true";
    let (report, _) = game
        .play(&parse_with_bot(script, Some(bot)).unwrap())
        .unwrap();
    assert!(report.is_clean(), "{:?} {:?}", report.failed, report.errors);
}
