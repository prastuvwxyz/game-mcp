//! Ordinary games that know nothing of game-mcp: no hook, their own loop, their own clock.

use std::{
    fs,
    net::TcpListener,
    path::Path,
    sync::{Arc, Mutex},
    thread,
};

use game_mcp::{
    adapter::engine,
    adapter::web::WebGame,
    domain::report::Report,
    domain::script::parse,
    domain::walk::{Paths, Walk, Walker},
    port::{Game, Look, OpenOptions},
    usecase::measure,
    usecase::sweep,
};
use serde_json::{Value, json};
use tempfile::TempDir;

/// A three.js game as a tutorial would write it.
const PLAIN: &str = r"
import * as THREE from 'three';
const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(60, innerWidth / innerHeight, 0.1, 100);
camera.position.set(0, 5, 10);
camera.lookAt(0, 0, 0);
const renderer = new THREE.WebGLRenderer();
renderer.setSize(innerWidth, innerHeight);
document.body.append(renderer.domElement);
addEventListener('resize', () => {
  camera.aspect = innerWidth / innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(innerWidth, innerHeight);
});
const sun = new THREE.DirectionalLight('#fff', 2);
sun.name = 'sun';
scene.add(sun);
const box = (name, color, x, y) => {
  const mesh = new THREE.Mesh(new THREE.BoxGeometry(), new THREE.MeshStandardMaterial({ color }));
  mesh.name = name;
  mesh.position.set(x, y, 0);
  scene.add(mesh);
  return mesh;
};
const land = new THREE.Mesh(new THREE.PlaneGeometry(20, 20, 8, 8).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: '#385' }));
land.name = 'land';
scene.add(land);
const hero = box('hero', '#f80', 0, 0.5);
const coin = box('coin', '#ff0', Math.random() * 4 - 2, 2.5);
box('lost', '#f00', 500, 0.5);
const hud = document.body.appendChild(document.createElement('p'));
const keys = new Set();
addEventListener('keydown', e => { keys.add(e.code); if (e.code === 'Space') hud.dataset.jumps = +(hud.dataset.jumps ?? 0) + 1; });
addEventListener('keyup', e => keys.delete(e.code));
let seconds = 0;
setInterval(() => seconds++, 1000);
const clock = new THREE.Clock();
renderer.setAnimationLoop(() => {
  const dt = clock.getDelta();
  if (keys.has('KeyD')) hero.position.x += 2 * dt;
  coin.rotation.y += dt;
  hud.textContent = `time ${seconds} jumps ${hud.dataset.jumps ?? 0}`;
  EXTRA
  renderer.render(scene, camera);
});
";

fn folder(script: &str) -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let vendor = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/arena/vendor");
    for file in ["three.module.js", "three.core.js"] {
        fs::copy(vendor.join(file), folder.path().join(file)).unwrap();
    }
    let html = format!(
        "<!doctype html><link rel=icon href='data:,'><style>body {{ margin: 0 }}</style>
         <script type=importmap>{{\"imports\":{{\"three\":\"./three.module.js\"}}}}</script>
         <body><script type=module>{script}</script></body>"
    );
    fs::write(folder.path().join("index.html"), html).unwrap();
    folder
}

fn plain(extra: &str) -> TempDir {
    folder(&PLAIN.replace("EXTRA", extra))
}

fn path(folder: &TempDir) -> &str {
    folder.path().to_str().unwrap()
}

fn open(folder: &TempDir) -> WebGame {
    WebGame::open(path(folder), &OpenOptions::default()).unwrap()
}

fn play(game: &dyn Game, script: &str) -> Report {
    game.play(&parse(script).unwrap()).unwrap().0
}

fn find(game: &dyn Game, name: &str) -> String {
    let look = Look {
        find: name.into(),
        ..Look::default()
    };
    game.inspect(&look).unwrap()
}

#[test]
fn a_game_without_a_hook_moves_only_on_step_and_replays() {
    let folder = plain("");
    let script = "hold:KeyD step:60 release:KeyD press:Space step:60 expect:objects.hero.x>1.9";
    let game = open(&folder);
    let first = play(&game, script);
    thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!(
        play(&game, "").state,
        first.state,
        "time stands still between scripts"
    );
    let x = first.state["objects"]["hero"]["x"].as_f64().unwrap();
    assert!(
        (x - 2.0).abs() < 0.05,
        "a second at speed 2 is 2 units, not {x}"
    );
    // The first frame is drawn at open, so 120 steps later two seconds have passed.
    assert_eq!(first.state["text"], "time 2 jumps 1");
    assert!(first.is_clean(), "{first:?}");
    assert!(first.note.is_some());
    assert_eq!(play(&open(&folder), script), first, "the same seed replays");
}

#[test]
fn inspect_says_what_is_there_and_why_it_is_not_seen() {
    let game = open(&plain(""));
    let tree = game.inspect(&Look::default()).unwrap();
    assert!(tree.starts_with("6 objects, camera"), "{tree}");
    let line = |name: &str| tree.lines().find(|l| l.contains(name)).unwrap();
    assert!(line("hero").contains("#ff8800 screen 640,"), "{tree}");
    assert!(
        line("lost").contains("NOT SEEN: it is right of the view"),
        "{tree}"
    );
    assert!(
        find(&game, "hero").contains("ground: stands on land"),
        "{}",
        find(&game, "hero")
    );
    assert!(find(&game, "coin").contains("ground: floats 2 above land"));
    assert!(find(&game, "sun").contains("intensity 2"));
    assert_eq!(find(&game, "dragon"), "nothing matches dragon");
}

#[test]
fn set_changes_the_running_game_and_the_picture() {
    let game = open(&plain(""));
    let shot = |game: &WebGame| {
        game.play(&parse("shot:a").unwrap()).unwrap().1[0]
            .bytes
            .clone()
    };
    let before = shot(&game);
    let said = game
        .set("hero", "material.color", &json!("#0000ff"))
        .unwrap();
    assert!(
        said.contains(r##"material.color: "#ff8800" -> "#0000ff""##),
        "{said}"
    );
    assert_ne!(shot(&game), before);
    game.set("hero", "position", &json!([1, 2, 3])).unwrap();
    assert!(find(&game, "hero").contains("position 1,2,3"));
    for (object, property, value) in [
        ("hero", "colour", json!(1)),
        ("nobody", "visible", json!(true)),
        ("hero", "visible", json!("yes")),
    ] {
        assert!(
            game.set(object, property, &value).is_err(),
            "{object}.{property}"
        );
    }
}

#[test]
fn measure_finds_leaks_missing_light_and_repeated_meshes() {
    let healthy = measure::run(&open(&plain("")), 60).unwrap();
    assert_eq!(healthy["findings"], json!([]), "{healthy}");
    assert_eq!(healthy["steps"], 60);
    // The box far to the right is not drawn.
    assert_eq!(healthy["draw_calls"], 3, "{healthy}");
    assert!(healthy["triangles"].as_u64().unwrap() > 100);

    let bad = plain("sun.visible = false; scene.add(hero.clone()); box('bullet', '#fff', 1, 1);");
    let found = measure::run(&open(&bad), 60).unwrap()["findings"].to_string();
    for expected in [
        "geometries grew",
        "objects grew",
        "need light and there is none",
        "InstancedMesh",
    ] {
        assert!(found.contains(expected), "{expected} missing from: {found}");
    }
    assert!(measure::run(&open(&bad), 0).is_err());
}

#[test]
fn eval_takes_an_expression_or_statements() {
    let game = open(&plain(""));
    assert_eq!(game.eval("scene.children.length").unwrap(), "5");
    assert_eq!(game.eval("const n = 2; return n * 21").unwrap(), "42");
    let error = format!("{:#}", game.eval("nothing.here").unwrap_err());
    assert!(error.contains("nothing is not defined"), "{error}");
    // A SyntaxError while running is the game's, and must not run the code twice.
    let thrown = "(window.runs = (window.runs ?? 0) + 1, (() => { throw new SyntaxError('x') })())";
    assert!(game.eval(thrown).is_err());
    assert_eq!(game.eval("window.runs").unwrap(), "1");
}

#[test]
fn the_screen_can_change_size() {
    let game = open(&plain(""));
    let (_, shots) = game.play(&parse("size:390x844 shot:a").unwrap()).unwrap();
    let side = |at: usize| u32::from_be_bytes(shots[0].bytes[at..at + 4].try_into().unwrap());
    assert_eq!((side(16), side(20)), (390, 844));
    assert_eq!(game.eval("Math.round(camera.aspect * 100)").unwrap(), "46");
}

#[test]
fn pointer_actions_reach_the_page() {
    let folder = folder(
        "const seen = document.body.appendChild(document.createElement('p')); const log = {};
         for (const kind of ['pointerdown', 'pointermove', 'pointerup', 'wheel']) addEventListener(kind, e => {
           log[kind] = [(log[kind]?.[0] ?? 0) + 1, e.clientX, e.deltaY ?? 0]; seen.textContent = JSON.stringify(log); });",
    );
    let report = play(&open(&folder), "drag:10,20,110,220 wheel:120 step:1");
    let log: Value = serde_json::from_str(report.state["text"].as_str().unwrap()).unwrap();
    assert_eq!(log["pointerdown"], json!([1, 10, 0]));
    assert_eq!(log["pointermove"], json!([11, 110, 0]));
    assert_eq!(log["pointerup"], json!([1, 110, 0]));
    assert_eq!(log["wheel"][2], 120);
}

#[test]
fn a_2d_engine_is_read_too() {
    // PixiJS calls this function when a game starts; the shapes are the ones it hands over.
    let folder = folder(
        "const node = (label, x, more) => ({ label, x, y: 5, visible: true, alpha: 1, children: [], getBounds: () => ({ x, y: 5, width: 10, height: 10 }), ...more });
         const canvas = document.body.appendChild(document.createElement('canvas'));
         const stage = { label: 'stage', children: [node('hero', 20), node('ghost', 30, { alpha: 0 }), node('far', 5000)] };
         __PIXI_APP_INIT__({ stage, canvas, render() {} });
         const loop = () => { stage.children[0].x += 1; requestAnimationFrame(loop); }; loop();",
    );
    let game = open(&folder);
    let tree = game.inspect(&Look::default()).unwrap();
    for expected in [
        "PixiJS, 4 objects",
        "NOT SEEN: its alpha is 0",
        "NOT SEEN: it is outside the view",
    ] {
        assert!(tree.contains(expected), "{expected} missing from: {tree}");
    }
    let x = |report: Report| report.state["objects"]["hero"]["x"].as_f64().unwrap();
    let before = x(play(&game, ""));
    assert_eq!(x(play(&game, "step:10")), before + 10.0);
    assert!(
        game.set("hero", "x", &json!(100))
            .unwrap()
            .ends_with("-> 100")
    );
}

#[test]
fn a_sweep_plays_every_seed() {
    let folder = plain("");
    let actions = parse("step:1 expect:objects.coin.x>0").unwrap();
    let sweep = sweep::run(
        |options| engine::open(path(&folder), options),
        engine::at_once(path(&folder), &OpenOptions::default()),
        &actions,
        &OpenOptions::default(),
        6,
    )
    .unwrap();
    assert_eq!(sweep.runs, 6);
    assert_eq!(sweep.clean + sweep.wrong.len(), 6);
    let x = &sweep.values["objects.coin.x"];
    assert!(x.min < x.median && x.median < x.max, "{x:?}");
}

/// A server that tells everyone each player's position. Runs until the test ends.
fn server() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let world: Arc<Mutex<Vec<Value>>> = Arc::default();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let world = Arc::clone(&world);
            thread::spawn(move || {
                let mut socket = tungstenite::accept(stream).unwrap();
                let mine = {
                    let mut world = world.lock().unwrap();
                    world.push(json!(0));
                    world.len() - 1
                };
                // A loop, not a map: it ends when the player leaves.
                while let Ok(message) = socket.read() {
                    let Ok(text) = message.into_text() else { break };
                    if let Ok(x) = serde_json::from_str(&text) {
                        world.lock().unwrap()[mine] = x;
                    }
                    let all = json!(*world.lock().unwrap()).to_string();
                    if socket.send(all.into()).is_err() {
                        break;
                    }
                }
            });
        }
    });
    port
}

fn online() -> TempDir {
    folder(&format!(
        "let x = 0, world = [], status = 'connecting';
         const socket = new WebSocket('ws://127.0.0.1:{}');
         socket.onopen = () => status = 'online';
         socket.onclose = e => status = 'lost ' + e.code;
         socket.onmessage = e => world = JSON.parse(e.data);
         addEventListener('keydown', e => {{ if (e.code === 'KeyD') x += 5; }});
         const text = document.body.appendChild(document.createElement('p'));
         window.view = () => ({{ status, sum: world.reduce((a, b) => a + b, 0), players: world.length }});
         window.game = {{ get scene() {{ return status; }}, get state() {{ return view(); }},
           press(code) {{ if (code === 'KeyD') x += 5; }}, hold() {{}},
           step(n) {{ if (socket.readyState === 1) for (let i = 0; i < n; i++) socket.send(x); }} }};",
        server()
    ))
}

#[test]
fn two_players_see_each_other() {
    let folder = online();
    let options = OpenOptions {
        players: 2,
        ..OpenOptions::default()
    };
    let game = engine::open(path(&folder), &options).unwrap();
    let report = play(
        game.as_ref(),
        "until:players=2 player:2 press:KeyD step:1 player:1 until:sum=5 expect:sum=5 expect:sum=6",
    );
    assert_eq!(report.failed, ["player 1: sum=6: sum is 5"], "{report:?}");
    assert_eq!(report.state["player2"]["state"]["players"], 2);
    let error = format!("{:#}", game.play(&parse("player:3").unwrap()).unwrap_err());
    assert!(error.contains("no player 3"), "{error}");
}

#[test]
fn a_slow_and_a_lost_network_can_be_played() {
    let game = open(&online());
    play(&game, "until:scene=online");
    let round_trip = |lag: u32| {
        play(&game, &format!("net:{lag} wait:200 press:KeyD"));
        let sum = play(&game, "").state["sum"].as_u64().unwrap() + 5;
        let started = std::time::Instant::now();
        let report = play(&game, &format!("until:sum={sum}"));
        assert!(report.is_clean(), "{report:?}");
        started.elapsed().as_millis()
    };
    round_trip(0);
    let slow = round_trip(250);
    // There and back, 250 ms each. Only the lower bound: a busy machine adds time.
    assert!(slow >= 500, "{slow} ms");
    let measured = measure::run(&game, 60).unwrap();
    assert_eq!(measured["network"]["sent"], 60, "{measured}");
    assert!(
        measured["findings"]
            .to_string()
            .contains("60 socket messages sent per second"),
        "{measured}"
    );
    let report = play(&game, "net:0 net:offline until:scene!=online");
    assert_eq!(report.scene, "lost 1006", "{report:?}");
}

#[test]
fn a_figure_made_of_parts_is_one_thing() {
    let game = open(&folder(
        r"
import * as THREE from 'three';
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(60, 1, 0.1, 100), renderer = new THREE.WebGLRenderer();
camera.position.y = 30; camera.lookAt(0, 0, 0);
const box = (parent, name, size, x, y) => { const m = new THREE.Mesh(new THREE.BoxGeometry(...size), new THREE.MeshBasicMaterial()); m.name = name; m.position.set(x, y, 0); parent.add(m); };
const figure = (name, x, y) => { const g = new THREE.Group(); g.name = name; g.position.set(x, y, 0); scene.add(g); box(g, `${name}-body`, [1, 1, 1], 0, 0.5); box(g, `${name}-head`, [0.5, 0.5, 0.5], 0, 1.25); };
box(scene, 'land', [40, 1, 40], 0, -0.5);
figure('walker', 0, 0); figure('carrot', 8, 0); figure('bird', -8, 3);
const coins = new THREE.Group(); coins.name = 'coins'; scene.add(coins); for (const i of [1, 2, 3]) box(coins, `coin-${i}`, [0.5, 0.5, 0.5], 2 * i, 0.3);
const gem = new THREE.Group(); gem.name = 'gem'; scene.add(gem); for (const i of [1, 2]) box(gem, `gem-${i}`, [0.5, 0.5, 0.5], -2 * i, 0.3);
renderer.setAnimationLoop(() => renderer.render(scene, camera));
",
    ));
    let of_group = |name: &str| {
        let list = find(&game, name);
        let id = list
            .lines()
            .find(|it| it.contains(&format!("{name} ")))
            .unwrap();
        let id = id.trim().split(' ').next().unwrap();
        find(&game, id)
    };
    assert!(
        of_group("walker").contains("ground: stands on land"),
        "{}",
        of_group("walker")
    );
    assert!(of_group("bird").contains("ground: floats 3 above land"));
    let id = of_group("walker").split(' ').next().unwrap().to_owned();
    let found = game
        .path(&Walk::new(&id, "carrot", Walker::default()).unwrap())
        .unwrap();
    assert_eq!(found.count, "1 of 1 reached", "{found:?}");
    // Things in a group are each a goal, even when the group has their name.
    for (to, names) in [
        ("coin", vec!["coin-1", "coin-2", "coin-3"]),
        ("ge", vec!["gem-1", "gem-2"]),
    ] {
        let found = game
            .path(&Walk::new(&id, to, Walker::default()).unwrap())
            .unwrap();
        for name in names {
            assert!(
                found.reached.iter().any(|it| it.to.ends_with(name)),
                "{name}: {found:?}"
            );
        }
    }
}

#[test]
fn path_finds_the_way_around_and_says_what_cannot_be_reached() {
    // A room with one door, a stair, a bridge over the floor, and a wall thinner than a cell.
    let game = open(&folder(
        r"
import * as THREE from 'three';
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(60, 1, 0.1, 100), renderer = new THREE.WebGLRenderer();
camera.position.y = 30; camera.lookAt(0, 0, 0);
const box = (name, w, h, d, x, y, z) => { const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), new THREE.MeshBasicMaterial()); m.name = name; m.position.set(x, y + h / 2, z); scene.add(m); return m; };
box('floor', 40, 1, 40, 0, -1, 0);
box('hero', 0.8, 1.8, 0.8, 0, 0, 0);
box('wall', 0.05, 3, 18, 5, 0, -11); box('wall', 0.05, 3, 18, 5, 0, 11);
box('coin behind wall', 0.5, 0.5, 0.5, 10, 0.5, 10);
for (const [w, d, x, z] of [[4, 0.2, -10, -12], [4, 0.2, -10, -8], [0.2, 4, -12, -10], [0.2, 4, -8, -10]]) box('cage', w, 3, d, x, 0, z);
box('coin in cage', 0.5, 0.5, 0.5, -10, 0.5, -10);
for (let i = 0; i < 10; i++) box('stair', 1, 0.3 * (i + 1), 2, -4 - i, 0, 10);
box('bridge', 4, 0.2, 2, -15.5, 2.8, 10);
box('coin on bridge', 0.5, 0.5, 0.5, -16.5, 3.2, 10);
box('coin in the air', 0.5, 0.5, 0.5, 0, 6, 12);
box('plain', 700, 1, 60, 0, -1.2, 45);
box('ledge', 12, 1.8, 12, 300, -0.2, 60); box('gem on ledge', 1, 1, 1, 300, 1.7, 60); box('gem beside', 1, 1, 1, 320, 0, 60);
renderer.setAnimationLoop(() => renderer.render(scene, camera));
",
    ));
    let walk = |to: &str, radius: f64| {
        let walker = Walker {
            radius,
            ..Walker::default()
        };
        game.path(&Walk::new("hero", to, walker).unwrap()).unwrap()
    };
    let reached = |paths: &Paths, name: &str| paths.reached.iter().any(|it| it.to.ends_with(name));
    let found = walk("coin", 0.4);
    assert_eq!(found.count, "2 of 4 reached", "{found:?}");
    assert!(!found.all_reached());
    assert!(reached(&found, "behind wall") && reached(&found, "on bridge"));
    let missing = |name: &str| {
        let it = found.not_reached.iter().find(|it| it.to.ends_with(name));
        it.unwrap().missing.contains("in height")
    };
    assert!(!missing("in cage") && missing("in the air"), "{found:?}");
    // Through the door, 4 wide: farther than the straight 14.1.
    let around = walk("coin behind wall", 0.4).reached[0].length;
    assert!((15.0..18.0).contains(&around), "{around}");
    // Someone 5 wide does not fit through.
    assert!(!reached(&walk("coin behind wall", 2.5), "behind wall"));
    // Far away the cells are larger than the ledge is high, and it still cannot be climbed.
    let far = walk("gem", 0.4);
    assert!(
        reached(&far, "beside") && !reached(&far, "on ledge"),
        "{far:?}"
    );
    let nobody = Walk::new("ghost", "coin", Walker::default()).unwrap();
    assert!(game.path(&nobody).is_err());
}

#[test]
fn a_wall_much_longer_than_the_area_has_no_holes() {
    let folder = plain(
        "if (!scene.getObjectByName('fence')) {
           const box = (name, w, h, d, x, y, z) => { const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), hero.material); m.name = name; m.position.set(x, y, z); scene.add(m); };
           box('ground', 9000, 1, 9000, 0, -0.5, 0); box('fence', 0.02, 4, 8000, 3, 2, 0);
           box('walker', 0.8, 1.8, 0.8, -3, 0.9, 0); box('prize', 0.5, 0.5, 0.5, 8, 0.5, 0);
         }",
    );
    let walk = Walk::new("walker", "prize", Walker::default()).unwrap();
    let found = open(&folder).path(&walk).unwrap();
    assert!(!found.all_reached(), "{found:?}");
}

/// The way three.js's own EffectComposer draws: it clears by hand.
#[test]
fn a_game_that_clears_by_itself_is_redrawn_without_ghosts() {
    let folder = folder(
        "import * as THREE from 'three';
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(60, innerWidth / innerHeight, 0.1, 100), renderer = new THREE.WebGLRenderer();
camera.position.z = 5; scene.background = null; renderer.autoClear = false;
renderer.setSize(innerWidth, innerHeight); document.body.append(renderer.domElement);
const hero = new THREE.Mesh(new THREE.BoxGeometry(), new THREE.MeshBasicMaterial()); hero.name = 'hero'; scene.add(hero);
for (const x of [-2, 2]) { const post = hero.clone(); post.name = 'post'; post.position.x = x; scene.add(post); }
const target = new THREE.WebGLRenderTarget(320, 180), quad = new THREE.Scene(), eye = new THREE.OrthographicCamera(-1, 1, 1, -1, -1, 1);
quad.add(new THREE.Mesh(new THREE.PlaneGeometry(2, 2), new THREE.MeshBasicMaterial({ map: target.texture })));
renderer.setAnimationLoop(() => {
  renderer.setRenderTarget(target); renderer.clear(); renderer.render(scene, camera);
  renderer.setRenderTarget(null); renderer.clear(); renderer.render(quad, eye);
});",
    );
    let game = open(&folder);
    let shot = |script: &str| {
        game.play(&parse(script).unwrap()).unwrap().1[0]
            .bytes
            .clone()
    };
    let before = shot("step:2 shot:a");
    game.set("hero", "visible", &json!(false)).unwrap();
    let redrawn = shot("shot:a");
    assert!(redrawn != before);
    assert!(
        redrawn == shot("step:1 shot:a"),
        "the game itself draws another picture"
    );
}

const VILLAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/village");

#[test]
fn the_village_is_seen_through_its_post_processing() {
    for file in ["map.js", "look.js", "make.js"] {
        let read = |folder: &str| {
            fs::read_to_string(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(folder)
                    .join(file),
            )
            .unwrap()
        };
        assert_eq!(
            read("kit/web"),
            read("examples/village"),
            "copy kit/web/{file} again"
        );
    }
    // Tiny: the processor draws it, four passes for every step. And with time: beside the
    // other tests a CI machine sometimes needed more than 20 seconds for one call.
    let options = OpenOptions {
        width: 320,
        height: 180,
        call_timeout: std::time::Duration::from_secs(60),
        ..OpenOptions::default()
    };
    let game = WebGame::open(VILLAGE, &options).unwrap();
    let look = |name: &str| {
        let tree = game
            .inspect(&Look {
                depth: 1,
                ..Look::default()
            })
            .unwrap();
        assert!(tree.contains(name), "{name} missing from: {tree}");
    };
    look("fog #5f7184 from 9 to 27");
    look("post-processing 3 passes");
    play(&game, "size:300x170 step:1 size:320x180 step:1");
    look("post-processing 3 passes"); // a new size draws too, but only the last picture counts
    look("tone mapping ACESFilmic");
    let shot = |script: &str| {
        game.play(&parse(script).unwrap()).unwrap().1[0]
            .bytes
            .clone()
    };
    let before = shot("shot:a");
    game.set("sun", "intensity", &json!(6)).unwrap();
    assert_ne!(
        shot("shot:a"),
        before,
        "a change is seen through the passes"
    );
    let measured = measure::run(&game, 30).unwrap();
    assert_eq!(measured["findings"], json!([]), "{measured}");
    assert_eq!(measured["renders"], 4);

    let report = play(
        &game,
        "hold:ArrowRight step:40 press:Digit1 step:1 press:KeyV step:1 expect:scene=2d",
    );
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(report.state["stage"], "Model");
}

#[test]
fn measure_finds_what_spoils_the_look() {
    let bad = plain(
        "if (!scene.fog) {
           scene.fog = new THREE.Fog('#fff', 0.1, 1); scene.background = new THREE.Color('#000');
           const picture = new THREE.CanvasTexture(document.createElement('canvas'));
           hero.material.map = picture; hero.material.needsUpdate = true;
           const normal = picture.clone(); normal.colorSpace = THREE.SRGBColorSpace; coin.material.normalMap = normal;
           box('near', '#fff', 1, 1);
           scene.add(new THREE.Points(new THREE.BufferGeometry().setAttribute('position', new THREE.BufferAttribute(new Float32Array(180000), 3))));
         }",
    );
    let found = measure::run(&open(&bad), 5).unwrap()["findings"].to_string();
    for expected in [
        "hero: its map is a picture of colours",
        "coin: its normalMap holds numbers",
        "fog hides 4 of the 4",
        "visible edge",
        "60000 particles",
    ] {
        assert!(found.contains(expected), "{expected} missing from: {found}");
    }
}
