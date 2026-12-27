//! What makes a frame slow is planted here, and `speed` has to name it.
//!
//! These measure time, so other tests must not run beside them, nor wait for them. CI runs them last, one by one:
//! `cargo test --test all -- --ignored --test-threads=1 --skip webgpu speed::`

use std::{fs, path::Path, process::Command};

use serde_json::Value;

/// A small game with one cause of slowness, chosen by the script below: every page has the same few things.
const GAME: &str = r#"<!doctype html><link rel=icon href=data:,><style>body{margin:0}</style>
<script type=importmap>{"imports":{"three":"./vendor/ENTRY","three/tsl":"./vendor/three.tsl.js","three/webgpu":"./vendor/three.webgpu.js"}}</script>
<script type=module>
import * as THREE from 'three';
const renderer = new THREE.KIND(); renderer.setSize(innerWidth, innerHeight); document.body.append(renderer.domElement); await renderer.init?.();
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(50, innerWidth / innerHeight, 0.1, 100); camera.position.set(0, 2, 8);
const sun = new THREE.DirectionalLight('#fff', 2); sun.position.set(3, 6, 4); scene.add(sun, new THREE.AmbientLight('#fff', 1));
const add = (name, geometry, material = new THREE.MeshLambertMaterial({ color: '#8a6' })) => { const it = new THREE.Mesh(geometry, material); it.name = name; scene.add(it); return it; };
add('floor', new THREE.PlaneGeometry(20, 20).rotateX(-Math.PI / 2)); add('hero', new THREE.BoxGeometry(1, 1, 1)).position.y = 0.5;
let rules = () => {};
// A graphics card does in no time what keeps a processor busy for long, so each gets its own amount.
const gl = document.createElement('canvas').getContext('webgl2'), soft = /swiftshader|llvmpipe/i.test(gl.getParameter(gl.getExtension('WEBGL_debug_renderer_info').UNMASKED_RENDERER_WEBGL));
PLANT
const step = () => { rules(); renderer.render(scene, camera); };
step();
window.game = { scene: 'play', get state() { return {}; }, press() {}, hold() {}, step };
</script>"#;

const TRIANGLES: &str = "add('statue', new THREE.SphereGeometry(1, ...(soft ? [300, 200] : [1500, 1000]))).position.set(2, 1, 0);";
const DRAW_CALLS: &str = "const pebble = new THREE.BoxGeometry(0.02, 0.02, 0.02); for (let i = 0; i < (soft ? 400 : 1500); i++) add('pebble', pebble).position.set((i % 100) / 12 - 4, 0.1, -Math.floor(i / 100) / 12);";
const RULES: &str = "let sum = 0; rules = () => { const end = performance.now() + 25; while (performance.now() < end) sum += Math.sqrt(sum + 1); };";
const SHADOWS: &str = "renderer.shadowMap.enabled = true; sun.castShadow = true; sun.shadow.mapSize.set(1024, 1024); const crowd = new THREE.InstancedMesh(new THREE.SphereGeometry(0.1, 100, 80), new THREE.MeshLambertMaterial(), 60); crowd.name = 'crowd'; crowd.castShadow = true; for (let i = 0; i < 60; i++) crowd.setMatrixAt(i, new THREE.Matrix4().makeTranslation(i % 10 - 5, 0.2, -Math.floor(i / 10))); scene.add(crowd);";
const PIXELS_GL: &str = "add('mist', new THREE.PlaneGeometry(9, 6), new THREE.ShaderMaterial({ transparent: true, fragmentShader: `void main() { float a = gl_FragCoord.x; for (int i = 0; i < ${soft ? 300 : 20000}; i++) a = sin(a * 1.3 + 0.1); gl_FragColor = vec4(1.0, 1.0, 1.0, 0.1 + 0.01 * a); }` })).position.set(0, 2, 3);";
const PIXELS_GPU: &str = "const { Fn, Loop, float, screenCoordinate, sin } = await import('three/tsl'); add('mist', new THREE.PlaneGeometry(9, 6), new THREE.MeshBasicNodeMaterial({ transparent: true, opacityNode: Fn(() => { const a = float(screenCoordinate.x).toVar(); Loop(900, () => { a.assign(sin(a.mul(1.3).add(0.1))); }); return a.mul(0.01).add(0.1); })() })).position.set(0, 2, 3);";

fn game(plant: &str, gpu: bool) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let (example, entry, renderer) = if gpu {
        ("forest", "three.webgpu.js", "WebGPURenderer")
    } else {
        ("world", "three.module.js", "WebGLRenderer")
    };
    let page = GAME
        .replace("ENTRY", entry)
        .replace("THREE.KIND", &format!("THREE.{renderer}"))
        .replace("PLANT", plant);
    fs::write(folder.path().join("index.html"), page).unwrap();
    let vendor = folder.path().join("vendor");
    fs::create_dir(&vendor).unwrap();
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("examples/{example}/vendor"));
    for file in fs::read_dir(from).unwrap().map(Result::unwrap) {
        if file.file_type().unwrap().is_file() {
            fs::copy(file.path(), vendor.join(file.file_name())).unwrap();
        }
    }
    folder
}

/// Once more when the machine was too busy to tell.
fn speed(folder: &Path, more: &[&str]) -> Value {
    (0..4)
        .map(|_| speed_once(folder, more))
        .find(|found| found.get("busy").is_none())
        .expect("four times the machine was too busy to measure")
}

fn speed_once(folder: &Path, more: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_game-mcp"))
        .args(["speed", "--width", "320", "--height", "200"])
        .arg(folder)
        .arg("step:2")
        .args(more)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

/// The first cause has to be the planted one, for the right reason.
fn first_cause(plant: &str, gpu: bool, what: &str, why: &str) {
    let found = speed(game(plant, gpu).path(), &[]);
    let first = &found["causes"][0];
    assert!(
        first["what"]
            .as_str()
            .is_some_and(|it| it.starts_with(what))
            && first["why"].as_str().is_some_and(|it| it.contains(why)),
        "expected {what}, {why}; found {found:#}"
    );
}

#[test]
#[ignore = "measures time, so alone"]
fn too_many_triangles_are_named() {
    first_cause(TRIANGLES, false, "statue", "triangles");
}

#[test]
#[ignore = "measures time, so alone"]
fn too_many_draw_calls_are_named() {
    first_cause(DRAW_CALLS, false, "pebble (", "draw calls");
}

#[test]
#[ignore = "measures time, so alone"]
fn slow_rules_are_named() {
    first_cause(RULES, false, "rules", "own code");
}

#[test]
#[ignore = "measures time, so alone"]
fn shadows_are_named() {
    let found = speed(game(SHADOWS, false).path(), &[]);
    let causes = found["causes"].as_array().unwrap();
    assert!(causes.iter().any(|it| it["what"] == "shadows"), "{found:#}");
}

#[test]
#[ignore = "measures time, so alone"]
fn costly_pixels_are_named() {
    first_cause(
        PIXELS_GL,
        false,
        "mist",
        "its pixels: ShaderMaterial, see-through",
    );
}

/// A game that makes its things while the page loads, and shows them only then.
#[test]
#[ignore = "measures time, so alone"]
fn a_slow_start_is_told() {
    const SLOW: &str = "const until = performance.now() + 900; while (performance.now() < until);";
    let start = &speed(game(SLOW, false).path(), &[])["start"];
    let longest = start["longest_ms"].as_u64().unwrap();
    assert!((800..3000).contains(&longest), "{start:#}");
    assert!(start["ready_ms"].as_u64().unwrap() >= longest, "{start:#}");
    let says = start["findings"].to_string();
    assert!(says.contains("stands still"), "{start:#}");
}

#[test]
fn a_broken_game_is_not_called_fast() {
    let found = speed_once(game("console.error('no hero');", false).path(), &[]);
    assert_eq!(found["errors"], serde_json::json!(["no hero"]), "{found:#}");
}

#[test]
#[ignore = "measures time, so alone"]
fn a_light_build_is_told_from_a_heavy_one() {
    let (heavy, light) = (game(TRIANGLES, false), game("", false));
    let found = speed(light.path(), &["--against", heavy.path().to_str().unwrap()]);
    let says = found["verdict"]["says"].as_str().unwrap();
    assert!(says.contains("faster"), "{found:#}");
}

/// Needs a machine with a graphics card: without one there is no WebGPU.
#[test]
#[ignore = "needs a graphics card"]
fn webgpu_is_timed_too() {
    first_cause(TRIANGLES, true, "statue", "triangles");
    first_cause(DRAW_CALLS, true, "pebble (", "draw calls");
    first_cause(PIXELS_GPU, true, "mist", "its pixels");
    first_cause(RULES, true, "rules", "own code");
}
