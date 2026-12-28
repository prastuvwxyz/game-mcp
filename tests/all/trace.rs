//! `game-mcp trace` on a picture that we drew ourselves.

use std::path::Path;

use game_mcp::{
    adapter::files::{
        figure,
        trace::{self, make},
    },
    domain::{
        figure::{Style, Trail},
        trace::Wish,
    },
};

#[test]
fn a_knight_on_a_plain_ground_becomes_an_svg_and_a_larger_png() {
    let folder = tempfile::tempdir().unwrap();
    let place = |name: &str| folder.path().join(name);
    let recipe = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/figure/knight-front.json");
    let drawn = figure::Wish {
        action: None,
        style: Style::Anime,
        height: 200,
        frames: None,
        trail: Trail::None,
        ground: Some("#9fd0a8"),
    };
    figure::make(&recipe, &place("knight.png"), &drawn).unwrap();
    let wish = Wish {
        crop: None,
        without: Vec::new(),
        keep: Vec::new(),
        detail: 6,
        background: false,
    };
    let svg = make(&place("knight.png"), &place("knight.svg"), &wish, None).unwrap();
    assert!((20..5000).contains(&svg.shapes), "{}", svg.shapes);
    let text = std::fs::read_to_string(place("knight.svg")).unwrap();
    assert_eq!(text.matches("<path").count(), svg.shapes);
    let png = make(&place("knight.png"), &place("large.png"), &wish, Some(600)).unwrap();
    assert_eq!((png.height, png.shapes), (600, svg.shapes));
    let bytes = std::fs::read(place("large.png")).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut pixels).unwrap();
    let pixels = pixels.as_chunks::<4>().0;
    let clear = pixels.iter().filter(|pixel| pixel[3] == 0).count() as f32 / pixels.len() as f32;
    // The ground is gone, the knight is there.
    assert!((0.3..0.9).contains(&clear), "{clear}");
    assert!(trace::make(&recipe, &place("a.svg"), &wish, None).is_err());
    assert!(make(&place("knight.png"), &place("a.jpg"), &wish, None).is_err());
}
