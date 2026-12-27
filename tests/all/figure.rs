//! `game-mcp figure` on the recipe we show to people.

use std::path::Path;

use game_mcp::{
    adapter::files::figure::make,
    domain::figure::{Move, Style},
};

#[test]
fn the_knight_of_the_examples_is_whole_and_moves() {
    let folder = tempfile::tempdir().unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/figure");
    let front = examples.join("knight-front.json");
    let portrait = folder.path().join("front.png");
    let sheet = make(&front, &portrait, None, Style::Anime, 64, None).unwrap();
    assert!(sheet.findings.is_empty(), "{:?}", sheet.findings);
    let recipe = examples.join("knight.json");
    let file = folder.path().join("attack.png");
    let sheet = make(&recipe, &file, Some(Move::Attack), Style::Pixel, 64, None).unwrap();
    assert!(sheet.findings.is_empty(), "{:?}", sheet.findings);
    assert!(sheet.lands.is_some_and(|frame| frame < sheet.frames));
    let png = std::fs::read(&file).unwrap();
    let info = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .unwrap()
        .info()
        .size();
    assert_eq!(
        info,
        (sheet.columns * sheet.width, sheet.rows * sheet.height)
    );
    assert!(
        make(
            &recipe,
            &folder.path().join("a.jpg"),
            None,
            Style::Flat,
            64,
            None
        )
        .is_err()
    );
}
