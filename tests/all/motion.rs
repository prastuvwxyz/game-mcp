//! Watches everything that moves. Every mistake here is planted, and healthy movement must stay silent.

use std::{fs, path::Path};

use game_mcp::{adapter::engine, domain::report::Report, domain::script::parse, port::OpenOptions};

/// A game without a picture: `at(n)` gives everything in it after `n` steps.
fn watch(at: &str, script: &str) -> Report {
    let folder = tempfile::tempdir().unwrap();
    let html = format!(
        "<!doctype html><link rel=icon href='data:,'><canvas></canvas><script>let n = 0; const at = n => ({at}); window.game = {{ scene: 'play', get state() {{ return at(n); }}, press() {{}}, hold() {{}}, step(more) {{ n += more; }} }};</script>"
    );
    fs::write(folder.path().join("index.html"), html).unwrap();
    let game = engine::open(
        Path::to_str(folder.path()).unwrap(),
        &OpenOptions::default(),
    )
    .unwrap();
    game.play(&parse(script).unwrap()).unwrap().0
}

fn only_finding(at: &str) -> String {
    let report = watch(at, "watch step:240");
    assert_eq!(report.failed.len(), 1, "{:?}", report.failed);
    report.failed[0].clone()
}

#[test]
fn healthy_movement_is_silent() {
    // Walks and turns, starts and stops at once, hops, falls ever faster, is hurt and blinks, comes back elsewhere.
    let report = watch(
        "{
          walker: { x: Math.sin(n / 40) * 5, z: Math.cos(n / 40) * 5 },
          starter: { x: Math.max(0, Math.min(n - 60, 60)) * 0.1, z: 9 },
          hopper: { x: n * 0.05, y: Math.abs(Math.sin(n / 9)), z: 20 },
          falling: { x: 30, y: 60 - n * n * 0.0014, z: 0 },
          ...(Math.floor(n / 5) % 2 ? {} : { hurt: { x: n * 0.05, z: 40 } }),
          ...(n > 100 && n < 160 ? {} : { back: { x: n < 130 ? n * 0.05 : 0, z: 50 } }),
          // The first beetle goes, and the picture of each takes the place of the next.
          beetles: [0, 3, 6].filter(x => n < 100 || x).map(x => ({ x: x + n * 0.01, z: 70 })),
          // Dashes now and then, three times as fast as it walks.
          dasher: { x: n * 0.05 + Math.min(12, n % 120) * 0.1 + Math.floor(n / 120) * 1.2, z: 80 },
          rabbits: [{ id: 1, x: n * 0.05, z: 60 }, { id: 2, x: 6, z: 61 }],
        }",
        "watch step:240",
    );
    assert_eq!(report.failed, [""; 0]);
    assert_eq!(report.passed, 1);
    assert!(report.watched[0].contains("240 steps"), "{report:?}");
}

#[test]
fn a_jump_in_one_step_is_found() {
    let found = only_finding("{ hero: { x: n * 0.05 + (n > 100 ? 3 : 0), z: 0 } }");
    assert!(
        found.contains("motion: step 101") || found.contains("motion: step 100"),
        "{found}"
    );
    assert!(found.contains("hero jumps 3.05 in one step"), "{found}");
}

#[test]
fn what_may_jump_is_left_out() {
    let at = "{ hero: { x: n * 0.05, z: 0 }, arrow: { x: n > 100 ? 3 : 0, z: 9 } }";
    assert_eq!(watch(at, "watch step:150").failed.len(), 1);
    assert_eq!(watch(at, "watch:-arrow step:150").failed, [""; 0]);
}

#[test]
fn a_new_start_is_told_but_is_no_mistake() {
    let report = watch(
        "{ hero: { x: n < 100 ? n * 0.3 : 0, z: 0 } }",
        "watch step:200",
    );
    assert_eq!(report.failed, [""; 0]);
    assert!(
        report.watched[0].contains("put somewhere else at once"),
        "{report:?}"
    );
}

#[test]
fn a_rush_across_the_map_is_found() {
    // A beetle that slides to its nest instead of being there at once.
    let found = only_finding(
        "{ beetles: [{ id: 1, z: 0, x: n < 150 ? n * 0.03 : Math.max(0, 4.5 - (n - 150) * 0.4) }, { id: 2, z: 9, x: n * 0.03 }] }",
    );
    assert!(found.contains("#1 rushes"), "{found}");
}

#[test]
fn one_on_top_of_another_is_not_in_it() {
    // Two parcels of 0.4 on a pile, 0.35 apart in height.
    let report = watch(
        "{ parcels: [{ id: 1, x: Math.min(n * 0.05, 5), y: 0.35, z: 0, r: 0.2 }, { id: 2, x: 5, y: 0, z: 0, r: 0.2 }] }",
        "watch step:240",
    );
    assert_eq!(report.failed, [""; 0]);
}

#[test]
fn two_in_the_same_spot_are_found() {
    let found = only_finding(
        "{ rabbits: [{ id: 1, x: Math.min(n * 0.05, 5), z: 0 }, { id: 2, x: 5, z: 0.1 }] }",
    );
    assert!(found.contains("in the same spot"), "{found}");
    assert!(found.contains("#1") && found.contains("#2"), "{found}");
}

#[test]
fn a_blink_and_a_tremble_are_found() {
    let found = only_finding("{ ...(n === 100 ? {} : { hero: { x: n * 0.05, z: 0 } }) }");
    assert!(
        found.contains("hero is gone for 1 step and back"),
        "{found}"
    );
    let found =
        only_finding("{ hero: { x: n * 0.01 + (n > 50 && n < 90 && n % 2 ? 0.1 : 0), z: 0 } }");
    assert!(found.contains("hero trembles"), "{found}");
}

#[test]
fn what_was_not_checked_is_not_called_good() {
    let still = watch("{ hero: { x: 1, z: 1 } }", "watch step:30");
    assert!(still.failed[0].contains("nothing moved"), "{still:?}");
    let no_step = watch("{ hero: { x: n, z: 1 } }", "watch");
    assert!(
        no_step.failed[0].contains("no step was played"),
        "{no_step:?}"
    );
}

/// A game with a loop of its own. `each(n)` runs before every picture.
fn watch_scene(each: &str, script: &str) -> Report {
    let folder = tempfile::tempdir().unwrap();
    let vendor = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/arena/vendor");
    for file in ["three.module.js", "three.core.js"] {
        fs::copy(vendor.join(file), folder.path().join(file)).unwrap();
    }
    let html = format!(
        "<!doctype html><link rel=icon href='data:,'><style>body{{margin:0}}</style><script type=importmap>{{\"imports\":{{\"three\":\"./three.module.js\"}}}}</script><script type=module>
import * as THREE from 'three';
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(60, 2, 0.1, 100), renderer = new THREE.WebGLRenderer();
scene.background = new THREE.Color('#246');
camera.position.set(0, 3, 12); renderer.setSize(400, 200); document.body.append(renderer.domElement);
const box = (parent, name, side) => {{ const m = new THREE.Mesh(new THREE.BoxGeometry(side, side, side), new THREE.MeshBasicMaterial({{ color: '#fa3' }})); m.name = name; parent.add(m); return m; }};
const hero = new THREE.Group(); hero.name = 'hero'; scene.add(hero);
const body = box(hero, 'body', 1), hands = [box(hero, 'hand-1', 0.2), box(hero, 'hand-2', 0.2)];
let n = 0;
renderer.setAnimationLoop(() => {{ n++; hero.position.x = Math.sin(n / 40) * 3; {each}; renderer.render(scene, camera); }});
</script>"
    );
    fs::write(folder.path().join("index.html"), html).unwrap();
    let game = engine::open(
        Path::to_str(folder.path()).unwrap(),
        &OpenOptions::default(),
    )
    .unwrap();
    game.play(&parse(script).unwrap()).unwrap().0
}

#[test]
fn parts_go_with_their_owner() {
    // Hands swing fast and through each other: only the hero is judged, once for all its parts.
    let report = watch_scene(
        "hands.forEach((h, i) => { h.position.y = n % 7 ? 0.5 : -0.5; }); hero.visible = n !== 100",
        "step:20 watch step:150",
    );
    assert_eq!(report.failed.len(), 1, "{:?}", report.failed);
    assert!(
        report.failed[0].contains("hero is gone for 1 step"),
        "{report:?}"
    );
}

#[test]
fn what_may_jump_is_left_out_with_its_parts() {
    let jump = "hero.position.x += n > 60 ? 4 : 0";
    let failed = |script| watch_scene(jump, script).failed;
    assert_eq!(failed("step:20 watch step:80").len(), 1);
    let left_out = failed("step:20 watch:-hero step:80");
    assert_eq!(left_out.len(), 1, "{left_out:?}");
    assert!(left_out[0].contains("nothing moved"), "{left_out:?}");
}

#[test]
fn a_model_exchanged_while_watched_is_no_problem() {
    let land = "if (n === 1) box(scene, 'land', 30).position.y = -20; if (n === 60) scene.getObjectByName('land').geometry = new THREE.BoxGeometry(30, 30, 30)";
    assert_eq!(watch_scene(land, "step:20 watch step:80").failed, [""; 0]);
}

#[test]
fn a_flash_in_the_picture_is_found() {
    let flash = "scene.background.set(n === 60 ? '#fff' : '#246')";
    let unseen = watch_scene(flash, "step:20 watch step:80");
    assert_eq!(unseen.failed, [""; 0]);
    let seen = watch_scene(flash, "step:20 watch:picture step:80");
    assert_eq!(seen.failed.len(), 1, "{:?}", seen.failed);
    assert!(
        seen.failed[0].contains("of the picture flashes for one step"),
        "{seen:?}"
    );
}

/// A figure of two legs that walks 1.2 a second: a foot on the ground goes back as fast as the body goes on.
fn walker(body: &str) -> Report {
    let make = "if (n === 1) {
        const bone = (parent, name, x, y) => { const b = new THREE.Bone(); b.name = name; b.position.set(x, y, 0); parent.add(b); return b; };
        const hips = bone(hero, 'Hips', 0, 1); hero.feet = [bone(hips, 'LeftFoot', -0.1, -1), bone(hips, 'RightFoot', 0.1, -1)];
      }
      hero.feet.forEach((foot, i) => { const t = (n / 60 + i / 2) % 1, isDown = t < 0.5; foot.position.x = isDown ? 0.3 - t * 1.2 : -0.3 + (t - 0.5) * 1.2; foot.position.y = -1 + (isDown ? 0 : Math.sin((t - 0.5) * 2 * Math.PI) * 0.2); });";
    watch_scene(
        &format!("{make} hero.position.x = {body}"),
        "step:20 watch step:240",
    )
}

#[test]
fn feet_that_slide_are_found() {
    assert_eq!(walker("n * 0.02").failed, [""; 0], "as fast as the legs");
    let spot = walker("0").failed;
    assert!(!spot[0].contains("feet"), "walks on the spot: {spot:?}");
    let fast = walker("n * 0.05").failed;
    assert_eq!(fast.len(), 1, "{fast:?}");
    assert!(fast[0].contains("the body goes 3 a second"), "{fast:?}");
    assert!(
        fast[0].contains("the legs walk 1.2. Play the clip 2.5 times as fast"),
        "{fast:?}"
    );
    let back = walker("-n * 0.02").failed;
    assert!(back[0].contains("the legs do not walk"), "{back:?}");
}
