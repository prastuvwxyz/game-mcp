//! Games on WebGPURenderer: what is drawn inside something else, and the example of a realistic place.

use std::{fs, path::Path};

use game_mcp::{
    adapter::web::{WebGame, server::StaticServer},
    domain::{report::Report, script::parse},
    port::{Game, OpenOptions},
    usecase::measure,
};
use serde_json::json;

const FOREST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/forest");

fn small() -> OpenOptions {
    OpenOptions {
        width: 640,
        height: 360,
        ..OpenOptions::default()
    }
}

fn play(game: &WebGame, script: &str) -> Report {
    let (report, _) = game.play(&parse(script).unwrap()).unwrap();
    assert_eq!(report.errors, [""; 0], "{script}");
    report
}

/// A box with a shadow, drawn by a pipeline: the scene is drawn inside its last pass, the shadow inside the scene.
/// F puts a second floor in the place of the first one.
const PIPELINE: &str = r#"<!doctype html><link rel=icon href=data:,><style>body{margin:0}</style>
<script type=importmap>{"imports":{"three":"./vendor/three.webgpu.js","three/webgpu":"./vendor/three.webgpu.js","three/tsl":"./vendor/three.tsl.js"}}</script>
<script type=module>
import * as THREE from 'three/webgpu';
import { color, pass } from 'three/tsl';
const renderer = new THREE.WebGPURenderer({ antialias: true });
renderer.setSize(innerWidth, innerHeight);
renderer.shadowMap.enabled = true;
renderer.toneMapping = THREE.ACESFilmicToneMapping;
document.body.append(renderer.domElement);
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(50, innerWidth / innerHeight, 0.1, 50);
scene.background = new THREE.Color('#7d94ab');
camera.position.set(2.3, 3, 5.6); camera.lookAt(0, 0.5, 0);
const add = (name, geometry, color) => { const it = new THREE.Mesh(geometry, new THREE.MeshStandardMaterial({ color, roughness: 0.8 })); it.name = name; it.receiveShadow = it.castShadow = true; scene.add(it); return it; };
const floor = add('floor', new THREE.BoxGeometry(12, 0.2, 12), '#fff'); floor.position.y = -0.1; floor.material.colorNode = color('#6d8a52');
const hero = add('hero', new THREE.BoxGeometry(1, 1, 1), '#b5482f'); hero.position.y = 0.5;
const sun = new THREE.DirectionalLight('#fff', 2.5); sun.position.set(3, 5, 2); sun.castShadow = true;
scene.add(sun, new THREE.HemisphereLight('#bcd', '#565', 1.2));
const pipeline = new THREE.RenderPipeline(renderer); pipeline.outputNode = pass(scene, camera);
await renderer.init();
pipeline.render();
window.game = { scene: 'play', get state() { return { x: hero.position.x }; },
  press(key) { if (key === 'KeyF') { const twin = add('twin', new THREE.BoxGeometry(6, 0.2, 6), '#e8d9a0'); twin.position.y = -0.1; } if (key === 'KeyM') hero.position.x += 1; },
  hold() {}, step(count) { for (let i = 0; i < count; i++) pipeline.render(); } };
</script>"#;

#[test]
fn what_is_drawn_inside_a_pipeline_is_counted_once_and_drawn_again() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("index.html"), PIPELINE).unwrap();
    let vendor = folder.path().join("vendor");
    fs::create_dir(&vendor).unwrap();
    for file in [
        "three.core.js",
        "three.nodes.js",
        "three.webgpu.js",
        "three.tsl.js",
    ] {
        fs::copy(
            Path::new(FOREST).join("vendor").join(file),
            vendor.join(file),
        )
        .unwrap();
    }
    let game = WebGame::open(folder.path().to_str().unwrap(), &small()).unwrap();

    let report = play(&game, "step:3 look:hero");
    assert!(report.is_clean(), "{report:?}");
    assert!(
        !report.watched.iter().any(|line| line.contains("albedo")),
        "the floor is not white, a node colours it: {report:?}"
    );
    // The last pass, two boxes, and the same two in the shadow. Never what earlier frames added up to.
    let measured = measure::run(&game, 30).unwrap();
    assert_eq!(measured["triangles"], 1 + 24 + 24, "{measured}");
    assert_eq!(measured["findings"], json!([]));

    let shot = |script: &str| {
        game.play(&parse(script).unwrap()).unwrap().1[0]
            .bytes
            .clone()
    };
    let before = shot("step:1 shot:a");
    assert_eq!(shot("step:5 shot:a"), before, "it stands still");
    assert_ne!(
        shot("press:KeyM step:5 shot:a"),
        before,
        "the scene inside the pipeline is drawn again"
    );
    let report = play(&game, "press:KeyF step:1 look");
    assert!(
        report
            .failed
            .iter()
            .any(|line| line.starts_with("look: flicker: ")),
        "{report:?}"
    );
}

#[test]
fn the_forest_is_the_code_of_the_kit() {
    for file in ["ground.js", "grass.js", "tree.js", "day.js", "look-gpu.js"] {
        let read = |folder: &str| {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"));
            fs::read_to_string(root.join(folder).join(file)).unwrap()
        };
        assert_eq!(
            read("kit/web"),
            read("examples/forest"),
            "copy kit/web/{file} again"
        );
    }
}

#[test]
fn the_light_forest_has_its_times_of_day_and_rain() {
    let server = StaticServer::start(Path::new(FOREST), 0).unwrap();
    // Tiny and without `look`, which draws many times: here the processor draws half a million triangles.
    let options = OpenOptions {
        width: 320,
        height: 180,
        ..OpenOptions::default()
    };
    let game = WebGame::open(&format!("{}?light", server.url()), &options).unwrap();
    let report = play(
        &game,
        "press:Digit4 press:KeyR step:2 expect:hour=0 expect:isRaining=true \
         press:Digit2 press:KeyR hold:ArrowUp step:60 expect:z<8",
    );
    assert!(report.is_clean(), "{report:?}");
    let measured = measure::run(&game, 3).unwrap();
    assert_eq!(measured["findings"], json!([]), "{measured}");
}
