//! `game-mcp app`: what goes into an app, for the web and for Unity.

use std::{fs, path::Path};

use game_mcp::adapter::app;

#[test]
fn a_web_app_holds_the_game_and_nothing_private() {
    let game = tempfile::tempdir().unwrap();
    let put = |file: &str, text: &str| {
        let path = game.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    put("index.html", "<title>Cat: the game</title>");
    put("art/cat.js", "1");
    put(".env", "TOKEN=1");
    put(".git/config", "");
    put("node_modules/three/index.js", "");
    put("Build/Old.app/Contents/Info.plist", "");

    let made = app::pack(game.path(), &app::default_folder(game.path()).unwrap()).unwrap();
    assert_eq!(made.file_name().unwrap(), "Cat- the game.app");
    let copied = |file: &str| made.join("Contents/Resources/game").join(file).exists();
    assert!(copied("index.html") && copied("art/cat.js"));
    for file in [".env", ".git", "node_modules", "Build"] {
        assert!(!copied(file), "{file} is in the app");
    }
    assert!(made.join("Contents/MacOS/game").is_file());

    // Made again after a change: the old one goes.
    fs::remove_file(game.path().join("art/cat.js")).unwrap();
    app::pack(game.path(), &app::default_folder(game.path()).unwrap()).unwrap();
    assert!(!copied("art/cat.js"));
}

#[test]
fn a_folder_without_a_game_is_refused() {
    let empty = tempfile::tempdir().unwrap();
    let error = app::pack(empty.path(), empty.path()).unwrap_err();
    assert!(format!("{error:#}").contains("no index.html"));
    assert!(app::pack(Path::new("no/such/folder"), empty.path()).is_err());
}
