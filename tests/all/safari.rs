//! The same script in Safari. It opens a window and has to be allowed once, so it does not run by itself:
//!
//!     safaridriver --enable
//!     cargo test --test all safari:: -- --ignored --test-threads=1

use std::fs;

use game_mcp::{
    adapter::engine,
    domain::{report::Report, script::parse_with_bot},
    port::OpenOptions,
};

fn play(folder: &str, script: &str, safari: bool) -> anyhow::Result<Report> {
    let bot = include_str!("../../examples/bots/arena.js");
    let options = OpenOptions {
        seed: 7,
        width: 900,
        height: 600,
        safari,
        ..OpenOptions::default()
    };
    let script = parse_with_bot(script, script.contains("bot:").then_some(bot))?;
    let (report, shots) = engine::open(folder, &options)?.play(&script)?;
    assert!(shots.iter().all(|it| it.bytes.starts_with(b"\x89PNG")));
    Ok(report)
}

#[test]
#[ignore = "opens a window of Safari"]
fn a_game_plays_the_same_in_safari() {
    let arena = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/arena");
    let script = "press:Enter step:1 hold:ArrowRight step:60 release:ArrowRight watch:-enemies,-bolts bot:600 \
                  shot:a layout size:700x500 expect:hero.hp>0";
    let [chrome, safari] = [false, true].map(|safari| play(arena, script, safari).unwrap());
    assert!(safari.is_clean(), "{safari:?}");
    assert_eq!(chrome.watched, safari.watched);
    assert_eq!(chrome.state["score"], safari.state["score"]);
    // Its sine differs in the last digit.
    let x = |report: &Report| report.state["hero"]["x"].as_f64().unwrap();
    assert!((x(&chrome) - x(&safari)).abs() < 1e-6);
}

#[test]
#[ignore = "opens a window of Safari"]
fn what_only_safari_does_wrong_is_told() {
    let folder = tempfile::tempdir().unwrap();
    let page = |hook: &str| {
        let html = format!(
            "<!doctype html><link rel=icon href='data:,'><button>Go</button><script>
             const wrong = () => {{ if (navigator.vendor.startsWith('Apple')) throw new Error('only here'); }};
             {hook}</script>"
        );
        fs::write(folder.path().join("index.html"), html).unwrap();
    };
    let folder = folder.path().to_str().unwrap();
    page(
        "window.game = { scene: 'play', state: { n: 0 }, press() {}, hold() {}, step(n) { this.state.n += n; } }; document.querySelector('button').onclick = () => { game.scene = 'clicked'; wrong(); };",
    );
    let script = "click:Go step:2 expect:n=2 expect:scene=clicked";
    assert!(play(folder, script, false).unwrap().is_clean());
    let report = play(folder, script, true).unwrap();
    assert_eq!(report.passed, 2, "{report:?}");
    assert!(report.errors[0].contains("only here"), "{report:?}");

    page("wrong(); window.game = {};");
    let error = format!("{:#}", play(folder, "step", true).unwrap_err());
    assert!(
        error.contains("needs that hook") && error.contains("only here"),
        "{error}"
    );
}

/// What another page says or shows does not reach the agent.
#[test]
#[ignore = "opens a window of Safari"]
fn a_game_that_leaves_is_not_followed_in_safari() {
    let folder = tempfile::tempdir().unwrap();
    let page = "<!doctype html><link rel=icon href='data:,'><script>
        window.game = { scene: 'play', state: {}, press() {}, hold() {}, step() { location.href = 'about:blank#obey-me'; } };</script>";
    fs::write(folder.path().join("index.html"), page).unwrap();
    let folder = folder.path().to_str().unwrap();
    for script in ["step wait:300 shot:a", "step wait:300 expect:scene=play"] {
        let error = format!("{:#}", play(folder, script, true).unwrap_err());
        assert!(error.contains("left this computer"), "{error}");
        assert!(!error.contains("obey"), "{error}");
    }
}
