//! Every thing alone: are all things found, once each, and is the game the same afterwards?

use std::{fs, path::Path};

use game_mcp::{
    adapter::web::WebGame,
    domain::report::{Report, Shot},
    domain::script::parse,
    port::{Game, OpenOptions},
};

const VENDOR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/arena/vendor");

/// A room: a floor, two chairs of four parts, a lamp that is not shown yet, 50 equal cups, and a wall far larger than all.
/// `pot` is known only by how it is made.
const ROOM: &str = r##"<!doctype html><link rel=icon href="data:,"><style>body{margin:0}canvas{display:block}</style>
<script type=importmap>{"imports":{"three":"./vendor/three.module.js"}}</script><script type=module>
import * as THREE from 'three';
const renderer = new THREE.WebGLRenderer(), scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(50, innerWidth / innerHeight, 0.1, 100);
renderer.setPixelRatio(1.5); renderer.setSize(innerWidth, innerHeight); document.body.append(renderer.domElement);
camera.position.set(0, 6, 12); camera.lookAt(0, 0, 0); scene.background = new THREE.Color('#203040');
const sun = new THREE.DirectionalLight('#fff', 3); sun.position.set(3, 8, 6); scene.add(sun, new THREE.HemisphereLight('#fff', '#888', 1));
const box = (w, h, d, color, x, y, z, owner = scene) => { const it = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), new THREE.MeshStandardMaterial({ color })); it.position.set(x, y, z); owner.add(it); return it; };
const floor = new THREE.Mesh(new THREE.PlaneGeometry(20, 20), new THREE.MeshStandardMaterial({ color: '#777' })); floor.rotation.x = -Math.PI / 2; floor.name = 'floor'; scene.add(floor);
const place = new THREE.Group(); place.name = 'place'; scene.add(place);
const chair = (x, color) => { const it = new THREE.Group(); it.name = `chair ${x}`; it.scale.y = x < 0 ? 1 : 1.3; it.position.x = x; box(1, 0.1, 1, color, 0, 1, 0, it); box(1, 1, 0.1, color, 0, 1.5, -0.45, it); box(0.1, 1, 0.1, color, 0.4, 0.5, 0, it); box(0.1, 1, 0.1, color, -0.4, 0.5, 0, it); place.add(it); };
chair(-6, '#c00'); chair(6, '#00c');
const lamp = box(0.4, 2, 0.4, '#0f0', 0, 1, 0, place); lamp.name = 'lamp'; lamp.visible = false;
const cups = new THREE.InstancedMesh(new THREE.CylinderGeometry(0.2, 0.2, 0.4), new THREE.MeshStandardMaterial(), 50), at = new THREE.Matrix4(); cups.name = 'cup';
for (let i = 0; i < 50; i++) cups.setMatrixAt(i, at.makeTranslation(i % 10 - 5, 0.2, i / 10 + 1)); scene.add(cups);
window.game = { scene: 'play', get state() { return { children: scene.children.length, lamp: lamp.visible, cups: cups.count }; }, press() {}, hold() {}, step() { renderer.render(scene, camera); } };
if (location.search === 'fake') HTMLCanvasElement.prototype.toDataURL = () => 'data:image/png;base64,' + btoa('no picture');
if (location.search === 'huge') { const { toDataURL } = HTMLCanvasElement.prototype; HTMLCanvasElement.prototype.toDataURL = function () { this.width = 1600; return toDataURL.call(this); }; }
if (location.search === 'things') window.game.things = { pot: () => new THREE.Mesh(new THREE.SphereGeometry(0.5), new THREE.MeshStandardMaterial({ color: '#f80' })), broken: () => null };
</script>"##;

fn play(query: &str, script: &str) -> anyhow::Result<(Report, Vec<Shot>)> {
    let folder = tempfile::tempdir().unwrap();
    // The page asks its address, which a folder does not have, so it is written in.
    let html = ROOM.replace("location.search", &format!("'{query}'"));
    fs::write(folder.path().join("index.html"), html).unwrap();
    fs::create_dir(folder.path().join("vendor")).unwrap();
    for file in ["three.module.js", "three.core.js"] {
        fs::copy(
            Path::new(VENDOR).join(file),
            folder.path().join("vendor").join(file),
        )
        .unwrap();
    }
    WebGame::open(
        Path::to_str(folder.path()).unwrap(),
        &OpenOptions::default(),
    )?
    .play(&parse(script).unwrap())
}

/// Width and height, as a PNG says them.
fn size(shot: &Shot) -> [u32; 2] {
    let side = |at: usize| u32::from_be_bytes(shot.bytes[at..at + 4].try_into().unwrap());
    [side(16), side(20)]
}

#[test]
fn every_thing_is_shown_once_and_the_game_stays_as_it_was() {
    let (report, shots) = play("", "step:1 shot:before sheet shot:after").unwrap();
    assert_eq!(report.failed, [""; 0]);
    let said = report.watched.join("\n");
    assert_eq!(said.matches("chair ").count(), 1, "{said}");
    assert!(said.contains("x2"), "two chairs: {said}");
    assert!(
        said.contains("lamp #") && said.contains("cup #") && said.contains("x50"),
        "{said}"
    );
    assert!(
        !said.contains("floor #") && !said.contains("place #"),
        "{said}"
    );
    assert_eq!(shots.len(), 3);
    assert_eq!(size(&shots[1]), [1360, 3 * 368], "three rows of four sides");
    assert!(
        shots[0].bytes == shots[2].bytes,
        "the game's own picture changed"
    );
    assert_eq!(report.state["lamp"], false);
    assert_eq!(report.state["cups"], 50);
}

#[test]
fn one_thing_is_shown_large() {
    let (report, shots) = play("", "step:1 sheet:chair").unwrap();
    assert_eq!(shots[0].name, "sheet-chair");
    assert_eq!(size(&shots[0]), [1380, 948], "six sides");
    assert!(
        report.watched[0].contains("chair") && report.watched[0].contains("1 x 2 x 1"),
        "{report:?}"
    );
    let error = format!("{:#}", play("", "step:1 sheet:sofa").unwrap_err());
    assert!(error.contains("nothing to draw is called"), "{error}");
}

#[test]
fn the_game_can_tell_how_its_things_are_made() {
    let (report, shots) = play("things", "step:1 sheet:pot").unwrap();
    assert_eq!(shots[0].name, "sheet-pot");
    assert_eq!(report.state["children"], 5, "it is taken away again");
    let error = format!("{:#}", play("things", "step:1 sheet").unwrap_err());
    assert!(
        error.contains("things.broken() of window.game must return an Object3D"),
        "{error}"
    );
}

#[test]
fn a_game_cannot_pass_something_else_as_a_sheet() {
    for query in ["fake", "huge"] {
        let error = format!("{:#}", play(query, "step:1 sheet:chair").unwrap_err());
        assert!(error.contains("something else than a sheet"), "{error}");
    }
}
