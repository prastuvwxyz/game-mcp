//! Plays the example in a real Unity Editor. Needs Unity 6 with a licence, so it does not run by itself:
//!
//!     unity open examples/unity-arena --batchmode --until-ready
//!     cargo test --test unity_editor -- --ignored
//!     unity close examples/unity-arena

use game_mcp::{
    game::{self, Look, OpenOptions},
    script::parse,
};
use serde_json::json;

const RUN: &str = "press:Enter step:1 hold:ArrowRight step:60 release:ArrowRight step:600 shot:end expect:scene=play expect:hero.hp>0 expect:score>=1000";

#[test]
#[ignore = "needs an open Unity Editor"]
fn the_unity_arena_matches_the_web_arena_and_can_be_looked_at() {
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

    // One test, not two: an Editor plays one game at a time.
    let target = format!("{}/examples/unity-arena", env!("CARGO_MANIFEST_DIR"));
    let game = game::open(&target, &OpenOptions::default()).unwrap();
    game.play(&parse("press:Enter step:60 size:390x844").unwrap())
        .unwrap();
    let tree = game.inspect(&Look::default()).unwrap();
    assert!(tree.contains("screen 390x844"), "{tree}");
    assert!(tree.contains("Capsule [MeshFilter+MeshRenderer]"), "{tree}");
    // The game writes to its hero every frame, so change what it leaves alone.
    for (property, value, said) in [
        ("Camera.fieldOfView", json!(50), "-> 50"),
        ("position.y", json!(30), "position.y: 23 -> 30"),
        ("active", json!(false), "active: true -> false"),
    ] {
        let answer = game.set("Camera", property, &value).unwrap();
        assert!(answer.ends_with(said), "{answer}");
    }
    let hidden = game.inspect(&Look {
        find: "Camera".into(),
        ..Look::default()
    });
    let hidden = hidden.unwrap();
    assert!(hidden.contains("NOT SEEN: it is not active"), "{hidden}");
    assert!(game.set("Capsule", "speling", &json!(1)).is_err());
    assert_eq!(game.eval("1 + 1").unwrap(), "2");
    let measured = game::measure(game.as_ref(), 30).unwrap();
    assert_eq!(measured["steps"], 30, "{measured}");
}
