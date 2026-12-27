//! The example of a large world: it stays under its limit however far one drives.

use std::{fs, path::Path, time::Duration};

use game_mcp::{
    adapter::web::WebGame,
    domain::script::parse,
    port::{Game, OpenOptions},
    usecase::measure,
};
use serde_json::json;

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/world");

#[test]
fn the_large_world_is_the_code_of_the_kit() {
    for file in ["world.js", "lod.js"] {
        let read = |folder: &str| {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"));
            fs::read_to_string(root.join(folder).join(file)).unwrap()
        };
        assert_eq!(
            read("kit/web"),
            read("examples/world"),
            "copy kit/web/{file} again"
        );
    }
}

#[test]
fn a_long_drive_stays_within_the_limit() {
    let options = OpenOptions {
        width: 480,
        height: 270,
        // Half a million triangles without a graphics card, beside other tests.
        call_timeout: Duration::from_secs(60),
        ..OpenOptions::default()
    };
    let game = WebGame::open(WORLD, &options).unwrap();
    let measured = measure::run(&game, 3).unwrap();
    let triangles = measured["triangles"].as_u64().unwrap();
    assert!(
        (100_000..700_000).contains(&triangles),
        "far things are not simpler: {triangles}"
    );
    assert_eq!(measured["findings"], json!([]), "{measured}");

    // Three times, so the limit is looked at on the way too.
    let report = game
        .play(&parse("hold:Space hold:ArrowUp step:600 expect:megabytes<=20 step:600 expect:megabytes<=20 hold:ArrowLeft step:60 release:ArrowLeft step:600 expect:megabytes<=20 expect:dropped>30 expect:failed=0").unwrap())
        .unwrap()
        .0;
    assert!(report.is_clean(), "{report:?}");
    let trees = report.state["trees"].as_array().unwrap();
    assert_eq!(trees.len(), 4, "a count for each level");

    // What was dropped is really gone: the ground of each tile, and the shapes of trees and stones.
    let tiles = report.state["tiles"].as_u64().unwrap();
    let shapes: u64 = game
        .eval("renderer.info.memory.geometries")
        .unwrap()
        .parse()
        .unwrap();
    assert!(shapes <= tiles + 12, "{shapes} shapes for {tiles} tiles");
}

/// A thing that is red above and green below, near and as a flat picture. The state tells the colours on the screen.
const UPRIGHT: &str = r#"<!doctype html><link rel=icon href=data:,><style>body{margin:0}</style>
<script type=importmap>{"imports":{"three":"./vendor/ENTRY"}}</script>
<script type=module>
import * as THREE from 'three';
import { lod, picture } from './lod.js';
const renderer = new THREE.RENDERER(); renderer.setSize(200, 200); document.body.append(renderer.domElement); await renderer.init?.();
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(50, 1, 0.1, 100); scene.add(new THREE.AmbientLight('#fff', 3));
const half = (color, y) => ({ geometry: new THREE.BoxGeometry(2, 1, 2).translate(0, y, 0), material: new THREE.MeshLambertMaterial({ color }) });
const parts = [half('#f00', 1.5), half('#0f0', 0.5)];
const things = lod(THREE, { levels: [{ parts, to: 3 }, { ...picture(THREE, renderer, parts), to: 50 }], most: 1 });
things.put('a', [{ x: 0, y: 0, z: 0 }]); scene.add(things.object);
camera.position.set(0, 1, 5); things.update(camera.position);
const at = y => { const c = Object.assign(document.createElement('canvas'), { width: 200, height: 200 }).getContext('2d'); renderer.render(scene, camera); c.drawImage(renderer.domElement, 0, 0, 200, 200); const [r, g] = c.getImageData(100, y, 1, 1).data; return r > g + 40 ? 'red' : g > r + 40 ? 'green' : 'neither'; };
window.game = { scene: 'play', get state() { return { counts: things.counts, above: at(80), below: at(120) }; }, press() {}, hold() {}, step() { renderer.render(scene, camera); } };
</script>"#;

#[test]
fn a_flat_picture_stands_upright_in_both_renderers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (example, entry, renderer) in [
        ("world", "three.module.js", "WebGLRenderer"),
        ("forest", "three.webgpu.js", "WebGPURenderer"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let page = UPRIGHT
            .replace("ENTRY", entry)
            .replace("RENDERER", renderer);
        fs::write(folder.path().join("index.html"), page).unwrap();
        fs::copy(root.join("kit/web/lod.js"), folder.path().join("lod.js")).unwrap();
        let vendor = folder.path().join("vendor");
        fs::create_dir(&vendor).unwrap();
        for file in fs::read_dir(root.join("examples").join(example).join("vendor")).unwrap() {
            let file = file.unwrap();
            if file.file_type().unwrap().is_file() {
                fs::copy(file.path(), vendor.join(file.file_name())).unwrap();
            }
        }
        let game = WebGame::open(folder.path().to_str().unwrap(), &OpenOptions::default()).unwrap();
        let (report, _) = game.play(&parse("step:1").unwrap()).unwrap();
        assert_eq!(report.errors, [""; 0]);
        assert_eq!(
            report.state,
            json!({ "counts": [0, 1], "above": "red", "below": "green" }),
            "{renderer}"
        );
    }
}
