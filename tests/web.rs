//! Drives real games in a real Chrome. Each test owns its browser, so they run in parallel.

use std::{fs, path::Path};

use game_mcp::{
    game::{Game, OpenOptions, Report, Shot},
    script::parse,
    web::WebGame,
};
use tempfile::TempDir;

const ARENA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/arena");
const RUN: &str = "press:Enter step:1 hold:ArrowRight step:60 release:ArrowRight step:600";

fn play(target: &str, seed: u32, script: &str) -> (Report, Vec<Shot>) {
    let options = OpenOptions {
        seed,
        ..OpenOptions::default()
    };
    WebGame::open(target, &options)
        .unwrap()
        .play(&parse(script).unwrap())
        .unwrap()
}

/// A page with a working hook and `body` as its script.
fn page(body: &str) -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let html = format!(
        "<!doctype html><link rel=icon href='data:,'><script>window.game = {{ scene: 'play', state: {{ n: 0 }}, press() {{}}, hold() {{}}, step(n) {{ this.state.n += n }} }};{body}</script>"
    );
    fs::write(folder.path().join("index.html"), html).unwrap();
    folder
}

fn path(folder: &TempDir) -> &str {
    Path::to_str(folder.path()).unwrap()
}

#[test]
fn the_same_seed_and_script_replay_exactly() {
    let (first, _) = play(ARENA, 7, RUN);
    let (second, _) = play(ARENA, 7, RUN);
    let (other, _) = play(ARENA, 8, RUN);
    assert_eq!(first, second);
    assert_ne!(first.state, other.state);
    assert_eq!(first.scene, "play");
    assert_eq!(first.errors, [""; 0]);
    let x = first.state["hero"]["x"].as_f64().unwrap();
    assert!((x - 6.0).abs() < 1e-6, "one second at speed 6, got {x}");
    assert!(first.state["score"].as_u64().unwrap() > 0);
}

#[test]
fn time_stands_still_between_scripts() {
    let game = WebGame::open(ARENA, &OpenOptions::default()).unwrap();
    let (before, _) = game.play(&parse("press:Enter step:30").unwrap()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!(game.play(&[]).unwrap().0, before);
}

#[test]
fn a_tap_is_a_real_pointer_event() {
    let (report, _) = play(ARENA, 1, "tap:640,360 step:1");
    assert_eq!(report.scene, "play");
}

#[test]
fn screenshots_show_the_step_they_were_taken_at() {
    let (_, shots) = play(ARENA, 1, "shot:title press:Enter step:200 shot:play");
    assert_eq!(shots.len(), 2);
    assert!(shots.iter().all(|s| s.png.starts_with(b"\x89PNG")));
    assert_ne!(shots[0].png, shots[1].png);
}

#[test]
fn page_problems_are_reported() {
    let folder = page(
        "console.error('low', 'hp'); game.state.hero = { x: NaN }; setTimeout(() => { throw new Error('late') });
         addEventListener('load', () => document.body.append(Object.assign(new Image(), { src: 'gone.png' })));",
    );
    let game = WebGame::open(path(&folder), &OpenOptions::default()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(300));
    let (report, _) = game.play(&[]).unwrap();
    assert_eq!(report.nonfinite, ["hero.x"]);
    let errors = report.errors.join("\n");
    for expected in ["low hp", "late", "gone.png"] {
        assert!(
            errors.contains(expected),
            "{expected} missing from: {errors}"
        );
    }
}

#[test]
fn a_throwing_step_is_an_error_and_an_endless_one_ends() {
    let folder = page("game.step = n => { if (n === 1) throw new Error('boom'); for (;;); };");
    let options = OpenOptions {
        call_timeout: std::time::Duration::from_secs(1),
        ..OpenOptions::default()
    };
    let game = WebGame::open(path(&folder), &options).unwrap();
    let error = format!("{:#}", game.play(&parse("step:1").unwrap()).unwrap_err());
    assert!(error.contains("boom"), "{error}");
    assert!(game.play(&parse("step:2").unwrap()).is_err());
    assert!(game.play(&[]).is_ok(), "the game is still usable");
}

#[test]
fn code_that_never_answers_ends_as_an_error() {
    let folder = page("");
    let options = OpenOptions {
        call_timeout: std::time::Duration::from_secs(1),
        ..OpenOptions::default()
    };
    let game = WebGame::open(path(&folder), &options).unwrap();
    // After an await, Chrome stops the loop but never says so.
    for code in ["await 0; for (;;);", "await new Promise(() => {});"] {
        let started = std::time::Instant::now();
        let error = format!("{:#}", game.eval(code).unwrap_err());
        assert!(error.contains("no answer within 1 seconds"), "{error}");
        assert!(started.elapsed().as_secs() < 10, "{code}");
        assert_eq!(game.eval("1 + 1").unwrap(), "2", "the page still answers");
    }
}

#[test]
fn the_arena_can_be_lost_and_started_again() {
    let (report, _) = play(ARENA, 7, "press:Enter step:7200");
    assert_eq!(report.scene, "over");
    let (report, _) = play(ARENA, 7, "press:Enter step:7200 press:Enter step:1");
    assert_eq!(report.scene, "play");
}

#[test]
fn a_game_that_leaves_localhost_is_refused() {
    let folder = page("game.step = () => { location.href = 'about:blank' };");
    let game = WebGame::open(path(&folder), &OpenOptions::default()).unwrap();
    let _ = game.play(&parse("step:1").unwrap());
    std::thread::sleep(std::time::Duration::from_millis(500));
    let error = format!("{:#}", game.play(&parse("shot:a").unwrap()).unwrap_err());
    assert!(error.contains("left localhost"), "{error}");
    assert!(!error.contains("about:"), "{error}");
}

#[test]
fn a_noisy_page_cannot_flood_the_report() {
    let folder = page(
        "game.scene = 'x'.repeat(1e6); window.__gameMcpErrors = Array(1e4).fill('y'.repeat(1e3));",
    );
    let (report, _) = play(path(&folder), 1, "");
    assert!(serde_json::to_string(&report).unwrap().len() < 50_000);
}

#[test]
fn a_page_that_leaves_while_opening_is_refused() {
    let folder = page("delete window.game; location.href = 'about:blank';");
    let error = WebGame::open(path(&folder), &OpenOptions::default())
        .err()
        .expect("a page outside localhost must not open");
    let error = format!("{error:#}");
    assert!(error.contains("left localhost"), "{error}");
    assert!(!error.contains("Page errors"), "{error}");
}

#[test]
fn an_expect_looks_at_its_own_moment() {
    let folder = page("");
    let script = "expect:n=0 step:5 expect:n=5 expect:n>5 expect:nn!=1 step:1 expect:scene=play";
    let (report, _) = play(path(&folder), 1, script);
    assert_eq!(report.state["n"], 6);
    assert_eq!(report.failed, ["n>5: n is 5", "nn!=1: there is no nn"]);
    assert!(!report.is_clean());
}

#[test]
fn an_expect_sees_a_state_too_big_to_report() {
    let folder = page("window.game.state.big = 'x'.repeat(30000); window.game.state.last = 9;");
    let (report, _) = play(path(&folder), 1, "expect:last=9");
    assert_eq!(report.state["truncated"], true);
    assert_eq!(report.failed, [""; 0]);
}
