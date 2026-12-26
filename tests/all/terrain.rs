//! `game-mcp terrain` as files in a folder.

use std::fs;

use game_mcp::adapter::files::{
    model::{Budget, Check},
    terrain::make,
};

fn recipe(folder: &std::path::Path, size: u32) -> std::path::PathBuf {
    let file = folder.join(format!("{size}.json"));
    fs::write(
        &file,
        format!(r#"{{"size": {size}, "tile": 32, "water": 3}}"#),
    )
    .unwrap();
    file
}

#[test]
fn a_smaller_terrain_leaves_no_old_tile_and_every_tile_is_clean() {
    let folder = tempfile::tempdir().unwrap();
    let out = folder.path().join("land");
    let tiles = || {
        let mut all: Vec<_> = fs::read_dir(&out)
            .unwrap()
            .map(|file| file.unwrap().path())
            .filter(|file| file.extension().is_some_and(|kind| kind == "glb"))
            .collect();
        all.sort();
        all
    };
    assert_eq!(make(&recipe(folder.path(), 128), &out).unwrap().tiles, 16);
    assert_eq!(tiles().len(), 32);
    fs::write(out.join("tower.glb"), "mine").unwrap();
    let made = make(&recipe(folder.path(), 64), &out).unwrap();
    assert_eq!((made.tiles, tiles().len()), (4, 9));
    assert_eq!(fs::read_to_string(out.join("tower.glb")).unwrap(), "mine");
    assert!(made.picture.exists());
    fs::remove_file(out.join("tower.glb")).unwrap();
    for tile in tiles() {
        // The water is a material of its own.
        let budget = Budget {
            materials: 2,
            ..Budget::WEB
        };
        let checked = Check::new(vec![tile], budget).unwrap().run().unwrap();
        assert!(checked.is_clean(), "{:?}", checked.findings);
    }
}

#[test]
fn a_folder_with_other_things_is_left_alone() {
    let folder = tempfile::tempdir().unwrap();
    let recipe = recipe(folder.path(), 64);
    let error = make(&recipe, folder.path()).unwrap_err().to_string();
    assert!(error.contains("holds other things"), "{error}");
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}
