//! Plays the example in a real Unity Editor. Needs Unity 6 with a licence, so it does not run by itself:
//!
//!     unity open examples/unity-arena --batchmode --until-ready
//!     cargo test --test unity_editor -- --ignored
//!     unity close examples/unity-arena

use game_mcp::{
    game::{self, OpenOptions},
    script::parse,
};

const RUN: &str = "press:Enter step:1 hold:ArrowRight step:60 release:ArrowRight step:600 shot:end expect:scene=play expect:hero.hp>0 expect:score>=1000";

#[test]
#[ignore = "needs an open Unity Editor"]
fn the_unity_arena_replays_and_matches_the_web_arena() {
    let play = |folder: &str| {
        let target = format!("{}/examples/{folder}", env!("CARGO_MANIFEST_DIR"));
        let options = OpenOptions {
            seed: 7,
            ..OpenOptions::default()
        };
        game::open(&target, &options)
            .unwrap()
            .play(&parse(RUN).unwrap())
            .unwrap()
    };
    let (first, shots) = play("unity-arena");
    let (second, _) = play("unity-arena");
    let (web, _) = play("arena");
    assert_eq!(first, second);
    assert!(shots[0].png.starts_with(b"\x89PNG"));
    assert_eq!(first.errors, [""; 0]);
    assert_eq!(first.failed.len(), 1);
    assert_eq!(first.failed, web.failed);
    assert_eq!(first.state["score"], web.state["score"]);
    assert_eq!(first.state["hero"]["hp"], web.state["hero"]["hp"]);
    // C# and JavaScript may round the last bit differently.
    let x = |report: &game::Report| report.state["hero"]["x"].as_f64().unwrap();
    assert!((x(&first) - x(&web)).abs() < 1e-9);
}
