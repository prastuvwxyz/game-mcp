//! Plays as a person does: writes, clicks what has a name, touches, looks away. In a real Chrome.

use std::{fs, path::Path};

use game_mcp::{
    adapter::engine,
    domain::report::Report,
    domain::script::{parse, parse_with_bot},
    port::{Game, OpenOptions},
};
use tempfile::TempDir;

const HOOK: &str = "window.game = { scene: 'play', state: { n: 0, log: [] }, press() {}, hold(k, down) { this.state.log.push(k + down) }, step(n) { this.state.n += n } }; const log = it => game.state.log.push(it);";

fn page(body: &str, script: &str) -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let html = format!(
        "<!doctype html><meta name=viewport content='width=device-width'><link rel=icon href='data:,'><style>body{{margin:0;font:16px sans-serif}}button,p{{position:absolute;margin:0}}</style>{body}<script>{HOOK}{script}</script>"
    );
    fs::write(folder.path().join("index.html"), html).unwrap();
    folder
}

fn open(folder: &TempDir, options: OpenOptions) -> Box<dyn Game> {
    engine::open(Path::to_str(folder.path()).unwrap(), &options).unwrap()
}

fn play(folder: &TempDir, script: &str) -> Report {
    open(folder, OpenOptions::default())
        .play(&parse(script).unwrap())
        .unwrap()
        .0
}

fn error(folder: &TempDir, script: &str) -> String {
    let game = open(folder, OpenOptions::default());
    format!("{:#}", game.play(&parse(script).unwrap()).unwrap_err())
}

fn log(report: &Report) -> Vec<&str> {
    let log = report.state["log"].as_array().unwrap();
    log.iter().map(|it| it.as_str().unwrap()).collect()
}

#[test]
fn a_name_is_written_and_sent() {
    let folder = page(
        "<form><label>Your name <input id=name></label><button style='top:60px'>Go to  the village</button></form>",
        "document.forms[0].onsubmit = e => { e.preventDefault(); log(document.getElementById('name').value) }",
    );
    let report = play(
        &folder,
        "click:your+name type:B%C3%A9+%2B1 click:go+to+the+VILLAGE",
    );
    assert_eq!(log(&report), ["Bé +1"]);
}

#[test]
fn without_a_field_the_keys_are_pressed() {
    let folder = page("<canvas></canvas>", "onkeydown = e => log(e.key)");
    assert_eq!(log(&play(&folder, "type:Ab1")), ["A", "b", "1"]);
    assert!(error(&folder, "type:%C3%A9").contains("click a field first"));
}

#[test]
fn a_click_fails_where_a_person_would() {
    let folder = page(
        "<button>Buy</button><button style='top:50px'>Sell</button><button style='top:100px' id=a>Same</button><button style='top:150px' id=b>Same</button><button style='top:200px' disabled>Locked</button><div id=wall style='position:absolute;top:45px;width:200px;height:40px'></div>",
        "document.getElementById('b').onclick = () => log('b')",
    );
    for (script, expected) in [
        ("click:sell", "covered by div#wall"),
        ("click:same", "2 things are called"),
        ("click:locked", "disabled"),
        ("click:trade", "button \"Buy\""),
    ] {
        let error = error(&folder, script);
        assert!(error.contains(expected), "{script}: {error}");
    }
    assert_eq!(log(&play(&folder, "click:#b")), ["b"]);
}

#[test]
fn two_fingers_are_down_at_once() {
    let folder = page(
        "<canvas width=600 height=600></canvas>",
        "for (const kind of ['touchstart', 'touchmove', 'touchend']) addEventListener(kind, e => log(kind + ' ' + [...e.changedTouches].map(t => t.clientX) + ' of ' + e.touches.length))",
    );
    let report = play(
        &folder,
        "touch:1,100,300 touch:2,400,300 touch:1,150,300 lift:2 lift:1",
    );
    assert_eq!(
        log(&report),
        [
            "touchstart 100 of 1",
            "touchstart 400 of 2",
            "touchmove 150 of 2",
            "touchend 400 of 1",
            "touchend 150 of 0"
        ]
    );
    assert!(error(&folder, "lift:1").contains("not down"));
}

#[test]
fn on_a_touch_screen_a_tap_is_a_finger_that_also_clicks() {
    let folder = page(
        "<button style='width:90px;height:60px'>Jump</button>",
        "log('points ' + (navigator.maxTouchPoints > 0)); const b = document.querySelector('button'); b.onpointerdown = e => log(e.pointerType); b.onclick = () => log('click')",
    );
    let game = open(
        &folder,
        OpenOptions {
            touch: true,
            ..OpenOptions::default()
        },
    );
    let (report, _) = game.play(&parse("click:jump step:1").unwrap()).unwrap();
    assert_eq!(log(&report), ["points true", "touch", "click"]);
}

#[test]
fn a_tab_in_the_background_knows_it() {
    let folder = page(
        "<p>hi</p>",
        "document.addEventListener('visibilitychange', () => log(document.visibilityState))",
    );
    let report = play(&folder, "step:5 away:200");
    assert_eq!(log(&report), ["hidden", "visible"]);
    assert_eq!(report.state["n"], 5, "the game stood still");
}

#[test]
fn a_good_screen_passes_and_every_planted_mistake_is_found() {
    let good = page(
        "<button style='left:10px;top:10px;width:80px;height:50px'>Hit</button><button style='left:100px;top:10px;width:80px;height:50px'>Run</button><p style='top:100px'>Score 10</p><div style='position:fixed;inset:0;pointer-events:none'></div><div style='height:60px;overflow:auto;position:absolute;top:200px'><div style='height:900px'>long list</div></div>",
        "",
    );
    let report = play(&good, "layout");
    assert_eq!((report.passed, report.failed.len()), (1, 0), "{report:?}");

    for (mistake, expected) in [
        (
            "<button style='left:10px;top:10px;width:80px;height:50px'>Hit</button><button style='left:50px;top:20px;width:80px;height:50px'>Run</button>",
            "on top of each other",
        ),
        (
            "<button style='left:1240px;top:10px;width:80px;height:50px'>Hit</button>",
            "cut off at the right",
        ),
        (
            "<button style='left:1300px;top:10px;width:80px;height:50px'>Hit</button>",
            "outside the screen",
        ),
        (
            "<button style='width:12px;height:50px'></button>",
            "at least 24 px",
        ),
        (
            "<button style='width:80px;height:50px'>Hit</button><div id=ad style='position:absolute;width:300px;height:90px'></div>",
            "covered by div#ad",
        ),
        (
            "<button style='width:80px;height:50px'>Hit</button><div data-ad style='position:absolute;top:60px;width:300px;height:90px'></div>",
            "an ad is 10 px from button",
        ),
        (
            "<p style='width:40px;overflow:hidden;white-space:nowrap'>A very long name</p>",
            "do not fit",
        ),
        (
            "<p style='top:20px'>Level up!</p><p style='top:24px'>Level up again!</p>",
            "on top of each other",
        ),
    ] {
        let report = play(&page(mistake, ""), "layout");
        let failed = report.failed.join("\n");
        assert!(
            failed.contains(expected),
            "{expected} missing from: {failed}"
        );
    }
    let canvas = page("<canvas></canvas>", "");
    assert!(error(&canvas, "layout").contains("cannot be checked"));
}

#[test]
fn what_a_dialog_hides_is_not_a_mistake() {
    let folder = page(
        "<button style='width:80px;height:50px'>Hit</button><div style='position:fixed;inset:0;background:#fff'><button style='top:200px;width:90px;height:50px'>Close</button></div>",
        "",
    );
    assert_eq!(play(&folder, "layout").failed, [""; 0]);
}

/// Each player is an own browser; the scene ends at another step for each seed.
#[test]
fn several_bots_play_together_at_normal_speed() {
    let folder = page(
        "<p>hi</p>",
        "const seed = Number(new URLSearchParams(location.search).get('seed')); const { step } = game; game.step = function (n) { step.call(this, n); if (this.state.n >= seed * 30) this.scene = 'won' }",
    );
    let game = open(
        &folder,
        OpenOptions {
            players: 2,
            ..OpenOptions::default()
        },
    );
    let started = std::time::Instant::now();
    let script = parse_with_bot("bot:600", Some("return ['KeyD']")).unwrap();
    let (report, _) = game.play(&script).unwrap();
    assert_eq!(report.bot_steps, Some(60));
    for player in ["player1", "player2"] {
        assert_eq!(report.state[player]["scene"], "won");
        let log = &report.state[player]["state"]["log"];
        assert_eq!(log.as_array().unwrap(), &["KeyDtrue", "KeyDfalse"]);
    }
    assert!(started.elapsed().as_secs_f64() >= 0.85, "real time");
}

#[test]
fn a_graphics_context_that_comes_back_is_no_error() {
    let script = |back| {
        format!(
            "const gl = document.querySelector('canvas').getContext('webgl2'), lose = gl.getExtension('WEBGL_lose_context'); gl.canvas.addEventListener('webglcontextlost', e => e.preventDefault()); lose.loseContext(); if ({back}) setTimeout(() => lose.restoreContext(), 50)"
        )
    };
    let errors = |back| play(&page("<canvas></canvas>", &script(back)), "wait:400").errors;
    assert_eq!(errors(true), [""; 0]);
    assert_eq!(errors(false), ["WebGL context lost"]);
}

#[test]
fn the_server_crashes_and_comes_back() {
    // game-mcp itself is the server here.
    let folder = page(
        "",
        "let was = 'up'; setInterval(async () => { const now = await fetch('index.html').then(() => 'up', () => 'down'); if (now !== was) log(was = now); }, 60)",
    );
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let url = format!("http://127.0.0.1:{port}/");
    let options = OpenOptions {
        server: Some(format!(
            "'{}' serve '{}' --port {port}",
            env!("CARGO_BIN_EXE_game-mcp"),
            folder.path().display()
        )),
        ..OpenOptions::default()
    };
    let game = engine::open(&url, &options).unwrap();
    let taken = engine::open(&url, &options).err().unwrap();
    assert!(format!("{taken:#}").contains("answers at"), "{taken:#}");
    let script = "wait:200 restart:500 wait:500";
    let report = game.play(&parse(script).unwrap()).unwrap().0;
    assert_eq!(log(&report), ["down", "up"]);
    drop(game);
    assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_err());
    assert!(error(&folder, "restart").contains("nothing to restart"));
}

/// A shop that saves in the browser. With `fault`, one thing is wrong with it.
fn shop(fault: &str) -> TempDir {
    page(
        "<button id=buy style='width:120px;height:60px'>Buy</button>",
        &format!(
            "const fault = '{fault}', mine = JSON.parse(localStorage.save ?? '{{\"gold\":100,\"axe\":0}}');
             game.state = mine; game.step = () => {{}};
             game.press = key => {{ mine.gold += {{ KeyA: 10, KeyB: -10 }}[key] ?? 0; }};
             buy.onclick = () => {{
               if (mine.gold < 100 && fault !== 'twice') return;
               mine.gold -= 100; mine.axe++;
               localStorage.save = JSON.stringify(fault === 'save' ? {{ ...mine, axe: 0 }} : mine);
             }};"
        ),
    )
}

#[test]
fn what_is_bought_and_saved_is_there_once() {
    let script = format!(
        "{} step:1 expect:axe=1 expect:gold=0 keep:axe keep:scene reload keep:axe keep:scene",
        "click:Buy ".repeat(20)
    );
    let failed = |fault| {
        let folder = shop(fault);
        let game = open(&folder, OpenOptions::default());
        game.play(&parse(&script).unwrap()).unwrap().0.failed
    };
    assert_eq!(failed(""), [""; 0]);
    assert_eq!(failed("save"), ["keep:axe: it was 1, and is 0"]);
    assert_eq!(failed("twice").len(), 2);
}

#[test]
fn what_players_give_each_other_stays_the_same_together() {
    let players = OpenOptions {
        players: 2,
        ..OpenOptions::default()
    };
    let game = open(&shop(""), players);
    let script = "keep:gold player:1 press:KeyB player:2 press:KeyA keep:gold press:KeyA keep:gold";
    let (report, _) = game.play(&parse(script).unwrap()).unwrap();
    assert_eq!(report.failed, ["keep:gold: it was 200.0, and is 210.0"]);
    assert_eq!(report.passed, 1);
}

#[test]
fn a_button_is_found_by_its_label_and_by_what_is_written_on_it() {
    let folder = page(
        "<button aria-label='Fee for Medan, 2 kg' onclick=\"log('fee')\">14.000</button>",
        "",
    );
    assert_eq!(
        log(&play(&folder, "click:14.000 click:fee+for+medan")),
        ["fee", "fee"]
    );
}

#[test]
fn a_shot_waits_for_a_panel_that_slides_in() {
    let folder = page(
        "<style>#panel { position: fixed; left: 0; transition: left 0.3s linear }</style><div id=panel>Fees</div><button style='top:60px'>Open</button>",
        "const panel = document.getElementById('panel'); panel.addEventListener('transitionend', () => log('there')); document.querySelector('button').onclick = () => { panel.style.left = '300px'; };",
    );
    assert_eq!(log(&play(&folder, "click:Open shot:open")), ["there"]);
}
