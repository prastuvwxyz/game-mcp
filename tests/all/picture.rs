//! Does `look` find what makes a picture look wrong? One scene that is right, and the same with one mistake each.

use std::{fs, path::Path};

use game_mcp::{
    adapter::web::WebGame,
    domain::report::Report,
    domain::script::parse,
    port::{Game, OpenOptions},
};
use tempfile::TempDir;

const VENDOR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/arena/vendor");

/// KeyA builds the scene with the first mistake, KeyB with the second.
const SCENE: &str = r##"<!doctype html><link rel=icon href="data:,"><style>body{margin:0}canvas{display:block}</style>
<script type=importmap>{"imports":{"three":"./vendor/three.module.js"}}</script><script type=module>
import * as THREE from 'three';
const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.setSize(innerWidth, innerHeight); document.body.append(renderer.domElement);
renderer.shadowMap.enabled = true;
const camera = new THREE.PerspectiveCamera(50, innerWidth / innerHeight, 0.1, 100);
camera.position.set(0, 5, 9); camera.lookAt(0, 0.5, 0);
let scene, last;
/** Straight to the screen, or by way of a target and a last pass of its own. */
const target = new THREE.WebGLRenderTarget(innerWidth, innerHeight, { type: THREE.HalfFloatType, samples: 4 }), screen = new THREE.Scene(), flat = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2)); quad.frustumCulled = false; screen.add(quad);
function draw() {
  if (!last) { renderer.render(scene, camera); return; }
  quad.material = new THREE.ShaderMaterial({ uniforms: { t: { value: target.texture } }, vertexShader: 'varying vec2 at; void main() { at = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }', fragmentShader: `uniform sampler2D t; varying vec2 at; void main() { ${last} }` });
  renderer.setRenderTarget(target); renderer.render(scene, camera); renderer.setRenderTarget(null); renderer.render(screen, flat);
}
/** Draws `paint(x, y)` -> [r, g, b] on a texture. */
function texture(size, paint, isColour = true) {
  const canvas = document.createElement('canvas'); canvas.width = canvas.height = size;
  const c = canvas.getContext('2d'), image = c.createImageData(size, size);
  for (let i = 0; i < size * size; i++) image.data.set([...paint(i % size, Math.floor(i / size)), 255], i * 4);
  c.putImageData(image, 0, 0);
  const t = new THREE.CanvasTexture(canvas);
  if (isColour) t.colorSpace = THREE.SRGBColorSpace;
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  return t;
}
const wave = (n, size) => Math.sin(n / size * Math.PI * 8);
/** Round bumps; `up` -1 has green upside down. */
const bumps = up => texture(128, (x, y) => {
  const at = (u, v) => 3 * wave(u, 128) * wave(v, 128), dx = (at(x + 1, y) - at(x - 1, y)) / 2, dy = (at(x, y + 1) - at(x, y - 1)) / 2, l = Math.hypot(dx, dy, 1);
  return [-dx / l, dy / l * up, 1 / l].map(n => (n * 0.5 + 0.5) * 255);
}, false);
function build(fault) {
  const is = name => fault === name;
  scene = new THREE.Scene(); scene.background = new THREE.Color('#8fb4d8');
  renderer.toneMappingExposure = 1;
  const sun = new THREE.DirectionalLight('#fff4e0', is('Burnt') ? 40 : is('Black') ? 0.02 : 2.6);
  sun.position.set(4, 9, 5); sun.castShadow = true; sun.name = 'sun';
  Object.assign(sun.shadow.camera, { left: -8, right: 8, top: 8, bottom: -8, far: 30 });
  sun.shadow.mapSize.setScalar(is('CoarseShadow') ? 128 : is('Stripes') ? 512 : 2048);
  sun.shadow.normalBias = is('LooseShadow') ? 0.4 : is('Stripes') ? 0 : 0.03;
  scene.add(sun, new THREE.HemisphereLight('#cfe4ff', '#4a5a3a', is('Black') ? 0.01 : 1.1));
  if (is('Black')) scene.background = new THREE.Color('#000');
  const grass = texture(256, (x, y) => { const n = 18 * Math.sin(x * 0.7) * Math.cos(y * 0.9); return [92 + n, 128 + n, 70 + n]; });
  const slope = texture(256, x => [50 + x * 0.3, 85 + x * 0.3, 40 + x * 0.3]);
  const map = is('Seam') ? slope : grass; map.repeat.set(8, 8);
  if (is('NoMipmaps')) { map.minFilter = THREE.LinearFilter; map.generateMipmaps = false; }
  const floor = new THREE.Mesh(new THREE.PlaneGeometry(24, 24), new THREE.MeshStandardMaterial({ map, roughness: 0.95 }));
  floor.rotation.x = -Math.PI / 2; floor.receiveShadow = true; floor.name = 'floor'; scene.add(floor);
  if (is('Stripes')) { floor.castShadow = true; floor.material.shadowSide = THREE.DoubleSide; }
  const add = (name, geometry, options, x, y, z) => { const m = new THREE.Mesh(geometry, new THREE.MeshStandardMaterial(options)); m.name = name; m.position.set(x, y, z); m.castShadow = m.receiveShadow = true; scene.add(m); return m; };
  const box = new THREE.BoxGeometry(1.4, 1.4, 1.4);
  add('hero', new THREE.CapsuleGeometry(0.5, 1, 6, 16), { color: is('HiddenHero') ? '#5a7a44' : '#ffd2a0', roughness: 0.6 }, 0, is('Floats') ? 1.3 : 1, 1);
  add('crate', box, { color: is('BlackColour') ? '#020202' : '#8a6a48', roughness: 0.8, metalness: is('HalfMetal') ? 0.5 : 0 }, -3, 0.7, 0);
  const wall = add('wall', box, { color: '#9a938a', roughness: 0.9, normalMap: is('NotNormal') ? grass : bumps(is('GreenDown') ? -1 : 1) }, 3, 0.7, 0);
  if (is('Flicker')) add('poster', new THREE.PlaneGeometry(6, 6), { color: '#b04060' }, 0, 0.00001, 3).rotation.x = -Math.PI / 2;
  if (is('Weights')) {
    const g = new THREE.BoxGeometry(1, 1, 1), n = g.attributes.position.count;
    g.setAttribute('skinIndex', new THREE.Uint16BufferAttribute(new Array(n * 4).fill(0), 4));
    g.setAttribute('skinWeight', new THREE.Float32BufferAttribute(Array.from({ length: n * 4 }, (_, i) => (i % 4 ? 0 : 0.5)), 4));
    const m = new THREE.SkinnedMesh(g, new THREE.MeshStandardMaterial({ color: '#8a6a48' })), bone = new THREE.Bone();
    m.add(bone); m.bind(new THREE.Skeleton([bone])); m.name = 'figure'; m.position.set(0, 0.5, -2); scene.add(m);
  }
  if (is('Painted')) add('statue', new THREE.SphereGeometry(0.8, 24, 16), { map: texture(128, (x, y) => [1, 0.9, 0.8].map(k => k * (210 - y * 1.2))), roughness: 0.8 }, -1.6, 0.8, 2.5);
  if (is('Seams')) {
    const g = new THREE.SphereGeometry(0.8, 24, 16), n = g.attributes.normal;
    for (let i = 0; i < n.count; i += 25) n.setXYZ(i, ...new THREE.Vector3().fromBufferAttribute(n, i).applyAxisAngle(new THREE.Vector3(0, 1, 0), 0.3));
    add('ball', g, { color: '#9a8a70', roughness: 0.5 }, -1.6, 0.8, 2.5);
  }
  if (is('Glitter')) { const t = texture(256, (x, y) => ((x + y) % 2 ? [150, 150, 140] : [20, 15, 10])); t.minFilter = t.magFilter = THREE.NearestFilter; t.repeat.set(9, 9); floor.material.map = t; }
  last = is('TwicePale') ? 'gl_FragColor = sRGBTransferOETF(sRGBTransferOETF(texture2D(t, at)));' : is('NeverSrgb') ? 'gl_FragColor = texture2D(t, at);' : null;
  if (is('Empty')) scene.clear();
  draw();
}
window.game = { scene: 'play', state: {}, press: key => build(MISTAKES[key.charCodeAt(3) - 65]), hold() {}, step() { draw(); } };
build('');
</script>"##;

fn scene() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let names = MISTAKES.map(|(name, ..)| name);
    let html = SCENE.replace("MISTAKES", &format!("{names:?}"));
    fs::write(folder.path().join("index.html"), html).unwrap();
    let vendor = folder.path().join("vendor");
    fs::create_dir(&vendor).unwrap();
    for file in fs::read_dir(VENDOR).unwrap() {
        let file = file.unwrap();
        fs::copy(file.path(), vendor.join(file.file_name())).unwrap();
    }
    folder
}

fn look(game: &WebGame, script: &str) -> Report {
    let (report, _) = game.play(&parse(script).unwrap()).unwrap();
    assert_eq!(report.errors, [""; 0], "{script}");
    report
}

fn notes(report: &Report) -> Vec<&String> {
    let seen = report.watched.iter();
    seen.filter(|line| line.starts_with("note, ")).collect()
}

/// The mistakes, how `look` calls them, and whether it is sure.
const MISTAKES: [(&str, &str, bool); 23] = [
    ("Burnt", "exposure", true),
    ("Black", "exposure", true),
    ("Empty", "empty", true),
    ("HiddenHero", "hero", true),
    ("Flicker", "flicker", true),
    ("NoMipmaps", "mipmaps", true),
    ("NotNormal", "normal", true),
    ("Weights", "model", true),
    ("GreenDown", "normal", false),
    ("Seam", "seam", false),
    ("Stripes", "stripes", false),
    ("CoarseShadow", "shadow", false),
    ("LooseShadow", "shadow", false),
    ("BlackColour", "albedo", false),
    ("HalfMetal", "metal", false),
    ("Floats", "floats", false),
    ("Painted", "painted", false),
    ("Seams", "model", false),
    ("Glitter", "glitter", false),
    ("TwicePale", "curve", true),
    ("NeverSrgb", "curve", true),
    ("Fine1", "", false),
    ("Fine2", "", false),
];

/// Every second mistake, so two browsers share the work.
fn every_second_is_found(from: usize) {
    let folder = scene();
    let options = OpenOptions {
        width: 960,
        height: 540,
        ..OpenOptions::default()
    };
    let game = WebGame::open(Path::to_str(folder.path()).unwrap(), &options).unwrap();
    let mut wrong = Vec::new();
    // A loop: each mistake is built in the same browser, one after the other.
    for ((mistake, kind, is_sure), key) in MISTAKES.into_iter().zip('A'..).skip(from).step_by(2) {
        let hero = if mistake == "Empty" { "" } else { ":hero" };
        let report = look(&game, &format!("press:Key{key} step:1 look{hero}"));
        let found = if is_sure {
            report
                .failed
                .iter()
                .any(|line| line.starts_with(&format!("look: {kind}: ")))
        } else {
            notes(&report)
                .iter()
                .any(|line| line.starts_with(&format!("note, {kind}: ")))
        };
        let as_wanted = if kind.is_empty() {
            report.failed.is_empty() && notes(&report).is_empty()
        } else {
            found && (is_sure || report.failed.is_empty())
        };
        if !as_wanted {
            wrong.push(format!(
                "{mistake}: {:?} {:?}",
                report.failed, report.watched
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_mistake_is_found_and_a_good_picture_is_left_alone() {
    every_second_is_found(0);
}

#[test]
fn the_other_mistakes_are_found_too() {
    every_second_is_found(1);
}
