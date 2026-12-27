//! Records a person in a real Chrome at normal speed, and plays the tape back.

use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use game_mcp::{
    adapter::engine, adapter::web::server::StaticServer, adapter::web::tape::Recorder,
    domain::report::Report, domain::script::parse, port::OpenOptions,
};
use headless_chrome::{
    Browser, LaunchOptions, Tab,
    protocol::cdp::{Input, Page},
};
use tempfile::TempDir;

/// Uses all that could make two plays differ: dice, dates, timers, a file loaded on the way, saves, a
/// written name, a held key, a dragged pointer, the window's size, and movement whose errors add up.
const GAME: &str = r##"<!doctype html><meta charset=utf-8><title>Tape</title><script>localStorage.best ??= 7; localStorage.login_token ??= 'hush-1'; localStorage.user ??= '{"passwd":"hush-2"}'; localStorage.account ??= '{"a":{"authorization":"hush-4"}}'; localStorage.last ??= 'https://x.test/cb?access_token=hush-5'; localStorage.form ??= 'user=1&auth=hush-6'; localStorage.pair ??= '["token","hush-7"]'; localStorage.loose ??= "{session: 'hush-8'}"; localStorage.spaced ??= '{"api key":"hush-9","session id":"hush-10"}'; localStorage.brackets ??= 'session[id]=hush-11'; localStorage.coded ??= 'my%5Fauth%5B0%5D=hush-12'; localStorage.book ??= '{"author":"Kartini"}';</script><link rel=icon href='data:,'>
<style>body{margin:0}canvas{position:fixed;inset:0;width:100vw;height:100vh}#name,#go,label{position:fixed;top:60px;left:20px}#go{top:100px}label{top:140px}</style>
<canvas></canvas><div id=box></div><input id=name><label><input type=checkbox id=hard>hard</label><button id=go>Go</button>
<script>const inside = document.querySelector('#box').attachShadow({ mode: 'closed' }); inside.innerHTML = '<input type=password>'; window.hidden_field = inside.querySelector('input');</script>
<script type=module>
const held = new Set(), s = { scene: 'name', name: '', hard: false, x: 0, v: 0, angle: 0, dice: 0, ticks: 0, late: 0, clicks: 0, wide: innerWidth, pads: 0, fired: 0, loaded: -1, best: Number(localStorage.best ?? 0), at: 0, stamp: 0, n: 0 };
addEventListener('keydown', e => { if (e.target.id === 'box') return; held.add(e.code); s.stamp = e.timeStamp; });
addEventListener('keyup', e => held.delete(e.code));
addEventListener('resize', () => { s.wide = innerWidth; });
addEventListener('gamepadconnected', e => { s.pads += 1 + e.gamepad.index; });
document.querySelector('#hard').onchange = e => { s.hard = e.target.checked; };
document.querySelector('#go').onclick = () => { s.name = document.querySelector('#name').value; s.scene = 'play'; s.at = Date.now(); setTimeout(() => { s.late = s.n; }, 0); fetch('level.json').then(r => r.json()).then(l => { s.loaded = s.n; s.v = l.v; }); };
const canvas = document.querySelector('canvas');
canvas.onpointerdown = e => { canvas.setPointerCapture(e.pointerId); s.clicks++; };
canvas.onpointermove = e => { if (canvas.hasPointerCapture(e.pointerId)) s.angle += e.movementX * 0.01; };
setInterval(() => { s.ticks++; }, 130);
function update(dt) { if (s.scene !== 'play') return; s.n++; const pad = navigator.getGamepads()[0]; if (pad) { s.angle += pad.axes[0] * dt * 0.1; s.fired += pad.buttons[0].pressed; } s.v += ((held.has('KeyD') ? 9 : 0) - s.v * 1.3) * dt; s.x += Math.sin(s.angle + s.x) * s.v * dt * SPEED + Math.random() * 0.01; s.dice = Math.random(); }
let last = performance.now(), rest = 0;
requestAnimationFrame(function loop(now) { rest += Math.min(0.1, (now - last) / 1000); last = now; for (; rest >= 1 / 60; rest -= 1 / 60) update(1 / 60); requestAnimationFrame(loop); });
window.game = { get scene() { return s.scene; }, get state() { return s; }, press() {}, hold() {}, step() {} };
</script>"##;

fn game() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| fs::write(folder.path().join(name), text).unwrap();
    write("index.html", &GAME.replace("SPEED", "1"));
    write("level.json", r#"{"v":2}"#);
    folder
}

fn wait_for(what: &str, holds: impl Fn() -> bool) {
    let started = Instant::now();
    while !holds() {
        assert!(started.elapsed() < Duration::from_secs(20), "never: {what}");
        thread::sleep(Duration::from_millis(20));
    }
}

struct Person {
    tab: Arc<Tab>,
    _browser: Browser,
    _server: StaticServer,
}

impl Person {
    fn sits_down(game: &Path) -> Self {
        let recorder = Recorder::new(game, 5, |_| "tape is ready".to_owned()).unwrap();
        let server = StaticServer::recording(game, 0, recorder).unwrap();
        let browser = Browser::new(LaunchOptions {
            window_size: Some((900, 700)),
            args: vec![OsStr::new("--mute-audio")],
            ..LaunchOptions::default()
        })
        .unwrap();
        let tab = browser.new_tab().unwrap();
        // In place of a gamepad that is plugged in.
        tab.call_method(Page::AddScriptToEvaluateOnNewDocument {
            source: "navigator.getGamepads = () => [window.held_pad ?? null]".to_owned(),
            world_name: None,
            include_command_line_api: None,
            run_immediately: None,
        })
        .unwrap();
        tab.navigate_to(&format!("{}?level=1&api_key=hush-3", server.url()))
            .unwrap();
        let person = Self {
            tab,
            _browser: browser,
            _server: server,
        };
        // The recorder shows itself when the game has loaded.
        wait_for("the recorder", || {
            person.sees("document.documentElement.children.length > 2")
        });
        // Once more, so what the game has saved is there when the recording begins.
        person.tab.reload(false, None).unwrap();
        wait_for("the recorder again", || {
            person.sees(
                "performance.navigation.type === 1 && document.documentElement.children.length > 2",
            )
        });
        person
    }

    fn sees(&self, what: &str) -> bool {
        self.tab
            .evaluate(what, false)
            .is_ok_and(|it| it.value == Some(true.into()))
    }

    fn mouse(&self, what: Input::DispatchMouseEventTypeOption, x: f64, y: f64, down: bool) {
        self.tab
            .call_method(Input::DispatchMouseEvent {
                Type: what,
                x,
                y,
                button: Some(Input::MouseButton::Left),
                buttons: Some(u32::from(down)),
                click_count: Some(1),
                delta_x: None,
                delta_y: None,
                modifiers: None,
                timestamp: None,
                force: None,
                tangential_pressure: None,
                tilt_x: None,
                tilt_y: None,
                twist: None,
                pointer_Type: None,
            })
            .unwrap();
    }

    fn key(&self, code: &str, down: bool) {
        self.tab
            .call_method(Input::DispatchKeyEvent {
                Type: if down {
                    Input::DispatchKeyEventTypeOption::RawKeyDown
                } else {
                    Input::DispatchKeyEventTypeOption::KeyUp
                },
                code: Some(code.to_owned()),
                key: Some(code.to_owned()),
                modifiers: None,
                timestamp: None,
                text: None,
                unmodified_text: None,
                key_identifier: None,
                windows_virtual_key_code: None,
                native_virtual_key_code: None,
                auto_repeat: None,
                is_keypad: None,
                is_system_key: None,
                location: None,
                commands: None,
            })
            .unwrap();
    }

    /// The lowest button, and how far the left stick is pushed to the right.
    fn pad(&self, button: u32, x: f64) {
        let pad = format!(
            "held_pad = {{ index: 0, buttons: [{{ value: {button} }}], axes: [{x}, 0, 0, 0] }}"
        );
        self.tab.evaluate(&pad, false).unwrap();
    }

    fn plays(&self) {
        use Input::DispatchMouseEventTypeOption as Mouse;
        let pause = |ms| thread::sleep(Duration::from_millis(ms));
        self.tab.evaluate("hidden_field.focus()", false).unwrap();
        self.key("KeyZ", true);
        self.key("KeyZ", false);
        self.tab.find_element("#name").unwrap().click().unwrap();
        self.tab.send_character("Ann B").unwrap();
        self.tab.find_element("label").unwrap().click().unwrap();
        self.tab.find_element("#go").unwrap().click().unwrap();
        wait_for("the level", || self.sees("game.state.loaded >= 0"));
        self.pad(1, 0.734);
        self.key("KeyD", true);
        self.mouse(Mouse::MousePressed, 300.0, 300.0, true);
        for i in 0..20 {
            self.mouse(
                Mouse::MouseMoved,
                f64::from(i).mul_add(7.0, 300.0),
                300.0,
                true,
            );
            pause(23);
        }
        self.mouse(Mouse::MouseReleased, 433.0, 300.0, false);
        self.key("F8", true);
        self.key("F8", false);
        self.pad(0, -0.2);
        pause(700);
        self.key("KeyD", false);
        self.resizes();
    }

    fn resizes(&self) {
        self.tab
            .evaluate("wide_before = innerWidth", false)
            .unwrap();
        self.tab
            .set_bounds(headless_chrome::types::Bounds::Normal {
                left: None,
                top: None,
                width: Some(700.0),
                height: Some(600.0),
            })
            .unwrap();
        // A busy page hears of it late, and what comes after the end is not on the tape.
        wait_for("the new size", || self.sees("innerWidth !== wide_before"));
        thread::sleep(Duration::from_millis(900));
    }

    /// Returns the tape.
    fn saves(&self, game: &Path) -> PathBuf {
        self.key("F9", true);
        let tapes = game.join("tapes");
        let read = || -> Option<(PathBuf, String)> {
            let file = fs::read_dir(&tapes).ok()?.next()?.ok()?.path();
            let text = fs::read_to_string(&file).ok()?;
            Some((file, text))
        };
        // Bug marks save too, so wait for one that has the new window size in it.
        wait_for("the tape", || {
            read().is_some_and(|(_, text)| text.contains("\"resize\""))
        });
        read().unwrap().0
    }
}

/// Every 60th frame, when the values are written down, works on for long after the frame: a click then comes when the
/// frame is over and its values are not yet read.
const SLOW_AFTER_A_FRAME: &str = r"<!doctype html><meta charset=utf-8><link rel=icon href='data:,'><body style='height:100vh'><script>
const s = { clicks: 0, n: 0, sum: 0 }, { port1, port2 } = new MessageChannel();
addEventListener('pointerdown', () => { s.clicks++; });
port1.onmessage = () => { let sum = 0; for (let i = 0; i < 3e8; i++) sum += Math.sqrt(i); s.sum = sum > 0 ? 1 : 0; };
requestAnimationFrame(function loop() { if (++s.n % 60 === 0) port2.postMessage(0); requestAnimationFrame(loop); });
window.game = { scene: 'play', get state() { return s; }, press() {}, hold() {}, step() {} };
</script>";

#[test]
fn a_click_between_two_frames_is_not_a_difference() {
    use Input::DispatchMouseEventTypeOption as Mouse;
    let game = tempfile::tempdir().unwrap();
    fs::write(game.path().join("index.html"), SLOW_AFTER_A_FRAME).unwrap();
    let person = Person::sits_down(game.path());
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(5) {
        person.mouse(Mouse::MousePressed, 200.0, 200.0, true);
        person.mouse(Mouse::MouseReleased, 200.0, 200.0, false);
    }
    person.resizes();
    let tape = person.saves(game.path());
    drop(person);
    let report = play(&tape, "tape");
    assert_eq!(report.failed, [""; 0]);
}

fn play(tape: &Path, script: &str) -> Report {
    engine::open(tape.to_str().unwrap(), &OpenOptions::default())
        .unwrap()
        .play(&parse(script).unwrap())
        .unwrap()
        .0
}

#[test]
fn a_tape_comes_out_the_same_every_time() {
    let game = game();
    let person = Person::sits_down(game.path());
    person.plays();
    let tape = person.saves(game.path());
    drop(person);
    let text = fs::read_to_string(&tape).unwrap();
    assert!(text.contains("level=1") && text.contains("KeyD") && text.contains("Kartini"));
    assert!(text.contains("[\"best\",\"7\"]"), "the save is missing");
    for secret in ["hush", "KeyZ"] {
        assert!(!text.contains(secret), "{secret} is on the tape");
    }

    // Ten times, four at once: a busy computer must make no difference.
    let states: Vec<String> = (0..10)
        .collect::<Vec<_>>()
        .chunks(4)
        .flat_map(|some| {
            thread::scope(|all| {
                let runs: Vec<_> = some
                    .iter()
                    .map(|_| all.spawn(|| play(&tape, "tape")))
                    .collect();
                runs.into_iter()
                    .map(|run| run.join().unwrap())
                    .collect::<Vec<_>>()
            })
        })
        .map(|report| {
            assert_eq!(report.failed, [""; 0]);
            assert_eq!((report.passed, &report.errors), (1, &vec![]));
            report.state.to_string()
        })
        .collect();
    assert!(
        states.iter().all(|state| *state == states[0]),
        "{states:#?}"
    );

    let state = play(&tape, "tape").state;
    assert_eq!(state["name"], "Ann B");
    assert_eq!(
        (&state["hard"], &state["clicks"]),
        (&true.into(), &1.into())
    );
    assert!(state["x"].as_f64().unwrap() > 0.1, "{state}");
    assert!(state["angle"].as_f64().unwrap() > 1.0, "{state}");
    assert!(state["wide"].as_u64().unwrap() < 900, "{state}");
    // The gamepad was plugged in once, and its button was held for a while.
    assert_eq!(state["pads"], 1, "{state}");
    assert!(state["fired"].as_u64().unwrap() > 5, "{state}");

    // Shortly before the bug, and on from there.
    let early = play(&tape, "tape:1");
    assert!(early.state["n"].as_u64() < state["n"].as_u64());

    // A changed game is no longer the same, unless nobody asks.
    fs::write(
        game.path().join("index.html"),
        GAME.replace("SPEED", "1.01"),
    )
    .unwrap();
    let changed = play(&tape, "tape");
    assert_eq!(changed.failed.len(), 1, "{changed:?}");
    assert!(
        changed.failed[0].contains("not as on the tape at step")
            && changed.failed[0].contains("on the tape"),
        "{changed:?}"
    );
    assert_eq!(play(&tape, "tape:free").failed, [""; 0]);
}

#[test]
fn a_tape_needs_its_game_and_a_game_its_tape() {
    let folder = tempfile::tempdir().unwrap();
    let error = |file: &str, text: &str| {
        let path = folder.path().join(file);
        fs::write(&path, text).unwrap();
        let opened = engine::open(path.to_str().unwrap(), &OpenOptions::default());
        format!("{:#}", opened.err().unwrap())
    };
    assert!(error("a.json", "{}").contains("is no tape"));
    let tape = r#"{"version":1,"path":"/","seed":1,"width":800,"height":600,"touch":false,"saves":[],"frames":9,"marks":[],"checks":[],"events":[]}"#;
    assert!(error("b.json", tape).contains("no game around the tape"));

    let game = game();
    let opened = engine::open(game.path().to_str().unwrap(), &OpenOptions::default()).unwrap();
    let error = opened.play(&parse("tape").unwrap()).unwrap_err();
    assert!(format!("{error:#}").contains("no tape is open"));
}
