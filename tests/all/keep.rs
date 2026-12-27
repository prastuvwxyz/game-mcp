//! Things that a game makes with code, kept as files, and loaded into another game.

use std::{fs, path::Path};

use game_mcp::{
    adapter::web::{
        WebGame,
        keep::{Keep, keep},
    },
    domain::{report::Report, script::parse},
    port::{Game, OpenOptions},
};

const HEAD: &str = r#"<!doctype html><link rel=icon href=data:,><script type=importmap>{"imports":{"three":"./three.module.js"}}</script>
<script type=module>import * as THREE from 'three'; import { GLTFLoader } from './addons/loaders/GLTFLoader.js';
const renderer = new THREE.WebGLRenderer(); document.body.append(renderer.domElement); const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(50, 2, 0.1, 100); camera.position.z = 9; scene.add(new THREE.AmbientLight());
"#;

/// A ball of many triangles with colours in its corners, on a bone; and a room of 30 boxes, one of them mirrored.
const MAKES: &str = r"
const ball = new THREE.SphereGeometry(1, 200, 100), n = ball.attributes.position.count, colours = new Float32Array(n * 3).fill(0.25), index = new Uint16Array(n * 4), weight = new Float32Array(n * 4);
for (let i = 0; i < n; i++) weight[i * 4] = 1;
ball.setAttribute('color', new THREE.BufferAttribute(colours, 3)); ball.setAttribute('skinIndex', new THREE.BufferAttribute(index, 4)); ball.setAttribute('skinWeight', new THREE.BufferAttribute(weight, 4));
const hero = new THREE.Group(), bone = new THREE.Bone(), skin = new THREE.SkinnedMesh(ball, new THREE.MeshStandardMaterial({ name: 'skin', vertexColors: true, roughness: 0.3 }));
hero.name = 'hero'; bone.name = 'arm'; bone.position.y = 2; hero.userData = { life: 3 }; hero.add(bone, skin); hero.updateMatrixWorld(true); skin.bind(new THREE.Skeleton([bone]), new THREE.Matrix4());
const room = new THREE.Group(), wood = new THREE.MeshLambertMaterial({ name: 'wood' }), canvas = document.createElement('canvas'); canvas.width = canvas.height = 8; canvas.getContext('2d').fillRect(0, 0, 8, 8);
room.name = 'room'; room.position.x = 5;
for (let i = 0; i < 30; i++) { const box = new THREE.Mesh(new THREE.BoxGeometry(1, 1, 1), wood); box.position.x = i; if (i === 29) box.scale.x = -1; room.add(box); }
room.add(new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new THREE.MeshStandardMaterial({ name: 'poster', map: new THREE.CanvasTexture(canvas) })));
scene.add(hero, room); renderer.render(scene, camera);
window.game = { scene: 'play', state: {}, press() {}, hold() {}, step() { renderer.render(scene, camera); } };
</script>";

/// Tells what it got, and whether the faces of the last box still look outward.
const LOADS: &str = r"
const load = async name => (await new GLTFLoader().loadAsync(`${name}.glb`)).scene.children[0], [hero, room] = [await load('hero'), await load('room')];
scene.add(hero, room); renderer.render(scene, camera);
const skin = hero.getObjectByProperty('isSkinnedMesh', true), wood = room.children.find(it => it.material.name === 'wood'), poster = room.children.find(it => it.material.name === 'poster'), box = new THREE.Box3().setFromObject(room);
const { position, normal } = wood.geometry.attributes, list = wood.geometry.index.array, at = i => new THREE.Vector3().fromBufferAttribute(position, i); let outward = true;
for (let i = 0; i < list.length; i += 3) { const [a, b, c] = [...list.slice(i, i + 3)].map(at), face = b.clone().sub(a).cross(c.clone().sub(a)); if (face.dot(new THREE.Vector3().fromBufferAttribute(normal, list[i])) <= 0) outward = false; }
const state = { bones: skin.skeleton.bones.map(it => it.name).join(), arm: hero.getObjectByName('arm').position.y, life: hero.userData.life, rough: skin.material.roughness, colour: skin.geometry.attributes.color.getX(0), triangles: skin.geometry.index.count / 3, meshes: room.children.length, wide: box.max.x - box.min.x, outward, picture: poster.material.map.image.width };
window.game = { scene: 'loaded', state, press() {}, hold() {}, step() { renderer.render(scene, camera); } };
</script>";

fn game(folder: &Path, script: &str) {
    fs::write(folder.join("index.html"), format!("{HEAD}{script}")).unwrap();
    let vendor = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    for (from, to) in [
        ("arena/vendor/three.module.js", "three.module.js"),
        ("arena/vendor/three.core.js", "three.core.js"),
        (
            "forest/vendor/addons/loaders/GLTFLoader.js",
            "addons/loaders/GLTFLoader.js",
        ),
        (
            "forest/vendor/addons/utils/BufferGeometryUtils.js",
            "addons/utils/BufferGeometryUtils.js",
        ),
        (
            "forest/vendor/addons/utils/SkeletonUtils.js",
            "addons/utils/SkeletonUtils.js",
        ),
    ] {
        let to = folder.join(to);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(vendor.join(from), to).unwrap();
    }
}

fn play(folder: &Path, script: &str) -> Report {
    WebGame::open(folder.to_str().unwrap(), &OpenOptions::default())
        .unwrap()
        .play(&parse(script).unwrap())
        .unwrap()
        .0
}

#[test]
fn what_code_made_comes_back_from_a_file() {
    let (makes, loads) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    game(makes.path(), MAKES);
    game(loads.path(), LOADS);
    let kept = |thing: &str, still| {
        let how = Keep {
            thing: thing.to_owned(),
            still,
            share: 0.2,
            error: 0.01,
        };
        let file = loads.path().join(format!("{thing}.glb"));
        let target = makes.path().to_str().unwrap();
        keep(
            target,
            &parse("step:1").unwrap(),
            &OpenOptions::default(),
            &how,
            &file,
        )
        .unwrap()
    };
    let hero = kept("hero", false);
    assert_eq!(hero.notes, [""; 0]);
    assert!(hero.triangles * 4 < hero.triangles_before, "{hero:?}");
    let room = kept("room", true);
    assert_eq!((room.triangles_before, room.triangles), (362, 362));
    assert!(room.notes[0].contains("MeshLambertMaterial"), "{room:?}");

    let report = play(loads.path(), "until:scene==loaded step:1");
    assert_eq!(report.errors, [""; 0]);
    let state = &report.state;
    assert_eq!(state["bones"], "arm");
    assert_eq!((&state["arm"], &state["life"]), (&2.into(), &3.into()));
    assert_eq!(
        (&state["meshes"], &state["picture"]),
        (&2.into(), &8.into())
    );
    assert_eq!(state["outward"], true, "a mirrored box is inside out");
    let near = |name: &str, wanted: f64| {
        let is = state[name].as_f64().unwrap();
        assert!((is - wanted).abs() < 0.01, "{name} is {is}, not {wanted}");
    };
    near("rough", 0.3);
    near("colour", 0.25);
    near("wide", 30.0);
}
