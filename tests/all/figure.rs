//! `game-mcp figure` on the recipe we show to people.

use std::path::Path;

use game_mcp::{
    adapter::files::figure::{self, Wish},
    domain::figure::{Move, Sheet, Style, Trail},
};

fn make(
    recipe: &Path,
    file: &Path,
    action: Option<Move>,
    style: Style,
    height: u32,
    frames: Option<u32>,
    trail: Trail,
) -> anyhow::Result<Sheet> {
    let wish = Wish {
        action,
        style,
        height,
        frames,
        trail,
        ground: None,
    };
    figure::make(recipe, file, &wish)
}

#[test]
fn the_cartoon_knight_of_the_examples_is_whole_in_every_move() {
    let folder = tempfile::tempdir().unwrap();
    let recipe = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/figure/knight-cartoon.json");
    for action in [None, Some(Move::Run), Some(Move::Attack), Some(Move::Die)] {
        let file = folder.path().join("cartoon.png");
        let sheet = make(
            &recipe,
            &file,
            action,
            Style::Cartoon,
            96,
            None,
            Trail::None,
        )
        .unwrap();
        assert!(
            sheet.findings.is_empty(),
            "{action:?}: {:?}",
            sheet.findings
        );
    }
}

#[test]
fn the_knight_of_the_examples_is_whole_and_moves() {
    let folder = tempfile::tempdir().unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/figure");
    let front = examples.join("knight-front.json");
    let portrait = folder.path().join("front.png");
    let sheet = make(&front, &portrait, None, Style::Anime, 64, None, Trail::None).unwrap();
    assert!(sheet.findings.is_empty(), "{:?}", sheet.findings);
    let recipe = examples.join("knight.json");
    let file = folder.path().join("attack.png");
    let sheet = make(
        &recipe,
        &file,
        Some(Move::Attack),
        Style::Pixel,
        64,
        None,
        Trail::Drawn,
    )
    .unwrap();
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
            None,
            Trail::None
        )
        .is_err()
    );
}

#[test]
fn the_silhouette_moves_in_every_direction() {
    let folder = tempfile::tempdir().unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/figure");
    let all = [
        Move::Idle,
        Move::Walk,
        Move::Run,
        Move::Attack,
        Move::Hurt,
        Move::Die,
    ];
    for name in ["", "-front", "-back"] {
        let recipe = examples.join(format!("knight-silhouette{name}.json"));
        for action in all {
            let file = folder.path().join("move.png");
            let style = Style::Silhouette;
            let sheet = make(&recipe, &file, Some(action), style, 48, None, Trail::Drawn).unwrap();
            assert!(sheet.findings.is_empty(), "{name} {action:?}");
            assert_eq!(sheet.lands.is_some(), action == Move::Attack);
        }
    }
}

#[test]
fn a_light_figure_strikes_three_times_and_comes_back() {
    let folder = tempfile::tempdir().unwrap();
    let recipe =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/figure/heroine-silhouette.json");
    let file = folder.path().join("blow.png");
    for action in [
        Move::Attack,
        Move::Rise,
        Move::Spin,
        Move::Thrust,
        Move::Cleave,
    ] {
        let style = Style::Silhouette;
        let sheet = make(&recipe, &file, Some(action), style, 64, None, Trail::Drawn).unwrap();
        assert!(sheet.findings.is_empty(), "{:?}", sheet.findings);
        assert!(sheet.lands.is_some_and(|frame| frame < sheet.frames));
        assert_eq!(sheet.ahead.len(), sheet.frames as usize);
        assert!(sheet.ahead.iter().any(|far| *far > 4), "{action:?}");
        assert_eq!(sheet.ahead.last(), Some(&0));
    }
    let air = |action| {
        make(
            &recipe,
            &file,
            Some(action),
            Style::Silhouette,
            64,
            None,
            Trail::None,
        )
        .unwrap()
    };
    let [jump, flip] = [Move::Jump, Move::Flip].map(air);
    for action in [Move::Aerial, Move::Plunge] {
        let sheet = air(action);
        assert!(sheet.findings.is_empty(), "{:?}", sheet.findings);
        assert!(sheet.lands.is_some() && sheet.air.unwrap()[0] == 0);
    }
    let [leaves, top, lands] = jump.air.unwrap();
    assert!(0 < leaves && leaves < top && top < lands && lands < jump.frames);
    assert_eq!(
        flip.air.map(|air| [air[0], air[2]]),
        Some([0, flip.frames - 1])
    );
    assert!(flip.findings.is_empty(), "{:?}", flip.findings);
    let style = Style::Silhouette;
    let told = make(
        &recipe,
        &file,
        Some(Move::Spin),
        style,
        64,
        None,
        Trail::Points,
    )
    .unwrap();
    assert_eq!(told.blade.len() as u32, (told.frames - 1) * 4 + 1);
    let far = |to: fn(&[i32; 4]) -> i32| told.blade.iter().map(to).max().unwrap();
    assert!(
        far(|at| at[2]) > 40 && far(|at| -at[3]) > 40,
        "the tip goes round"
    );
    let front = recipe.with_file_name("knight-silhouette-front.json");
    let style = Style::Silhouette;
    assert!(
        make(
            &front,
            &file,
            Some(Move::Spin),
            style,
            64,
            None,
            Trail::None
        )
        .is_err()
    );
}
