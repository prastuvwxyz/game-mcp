//! Plays the example in a real Unity Editor. Needs Unity 6 with a licence, so it does not run by itself:
//!
//!     unity open examples/unity-arena --batchmode --until-ready
//!     cargo test --test all unity_editor:: -- --ignored
//!     unity close examples/unity-arena

use game_mcp::{
    adapter::engine,
    domain::report::Report,
    domain::script::{parse, parse_with_bot},
    domain::walk::{Walk, Walker},
    port::{Look, OpenOptions},
    usecase::{measure, sweep},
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
        engine::open(&target, &options)
            .unwrap()
            .play(&parse(RUN).unwrap())
            .unwrap()
    };
    let (first, shots) = play("unity-arena");
    let (second, _) = play("unity-arena");
    let (web, _) = play("arena");
    assert_eq!(first, second);
    assert!(shots[0].bytes.starts_with(b"\x89PNG"));
    assert_eq!(first.errors, [""; 0]);
    assert_eq!(first.failed.len(), 1);
    assert_eq!(first.failed, web.failed);
    assert_eq!(first.state["score"], web.state["score"]);
    assert_eq!(first.state["hero"]["hp"], web.state["hero"]["hp"]);
    // C# and JavaScript may round the last bit differently.
    let x = |report: &Report| report.state["hero"]["x"].as_f64().unwrap();
    assert!((x(&first) - x(&web)).abs() < 1e-9);

    // One test, not two: an Editor plays one game at a time.
    let target = format!("{}/examples/unity-arena", env!("CARGO_MANIFEST_DIR"));
    let game = engine::open(&target, &OpenOptions::default()).unwrap();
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
    let path = |from: &str, to: &str| game.path(&Walk::new(from, to, Walker::default()).unwrap());
    let error = format!("{:#}", path("Capsule", "Cube").unwrap_err());
    assert!(error.contains("needs a floor with a collider"), "{error}");
    game.eval(
        "void Block(string name, float w, float h, float d, float x, float z) {
           var it = UnityEngine.GameObject.CreatePrimitive(UnityEngine.PrimitiveType.Cube); it.name = name;
           it.transform.localScale = new UnityEngine.Vector3(w, h, d); it.transform.position = new UnityEngine.Vector3(500 + x, h / 2, z); }
         Block(\"Ground\", 30, 0.1f, 30, 0, 0); Block(\"Walker\", 0.6f, 1.8f, 0.6f, 0, 0);
         Block(\"Fence\", 0.05f, 2, 25, 4, -2.5f); Block(\"Gem behind\", 1, 1, 1, 8, 0);
         Block(\"Tower\", 4, 5, 4, -8, 0); Block(\"Gem on tower\", 1, 11, 1, -8, 0); UnityEngine.Physics.SyncTransforms();
         UnityEngine.GameObject.Find(\"Gem on tower\").transform.position += UnityEngine.Vector3.up * 5.5f;",
    )
    .unwrap();
    let found = path("Walker", "Gem").unwrap();
    assert_eq!(found.count, "1 of 2 reached", "{found:?}");
    assert!(found.reached[0].to.ends_with("Gem behind"));
    // Around the end of the fence at z = 10, not through it: straight on it is 8.
    let length = found.reached[0].length;
    assert!((18.0..26.0).contains(&length), "{found:?}");
    let measured = measure::run(game.as_ref(), 30).unwrap();
    assert_eq!(measured["steps"], 30, "{measured}");
}

#[test]
#[ignore = "needs an open Unity Editor"]
fn a_bot_plays_the_same_in_unity_and_on_the_web() {
    let play = |folder: &str, bot: &str| {
        let target = format!("{}/examples/{folder}", env!("CARGO_MANIFEST_DIR"));
        let script = parse_with_bot("press:Enter step:1 bot:7200", Some(bot)).unwrap();
        engine::open(&target, &OpenOptions::default())
            .unwrap()
            .play(&script)
            .unwrap()
            .0
    };
    let unity = play("unity-arena", include_str!("../../examples/bots/arena.cs"));
    let web = play("arena", include_str!("../../examples/bots/arena.js"));
    assert_eq!((&unity.scene, &web.scene), (&json!("over"), &json!("over")));
    assert_eq!(unity.bot_steps, web.bot_steps);
    assert_eq!(unity.state["score"], web.state["score"]);
}

/// Three players on two engines: the careless one makes the same slips.
#[test]
#[ignore = "needs an open Unity Editor"]
fn a_careless_player_and_a_watched_game_are_the_same_in_unity_and_on_the_web() {
    let both = [
        ("unity-arena", include_str!("../../examples/bots/arena.cs")),
        ("arena", include_str!("../../examples/bots/arena.js")),
    ];
    let options = OpenOptions::default();
    let [unity, web] = both.map(|(folder, bot)| {
        let target = format!("{}/examples/{folder}", env!("CARGO_MANIFEST_DIR"));
        let script = parse_with_bot("press:Enter step:1 bot:3600", Some(bot)).unwrap();
        let open = |options: &OpenOptions| engine::open(&target, options);
        let at_once = engine::at_once(&target, &options);
        let found = sweep::balance(open, at_once, &script, &options, 3, "over").unwrap();
        let watched = parse_with_bot(
            "press:Enter step:30 watch:-enemies,-bolts bot:600 step:30 bot:600 step:30",
            Some(bot),
        )
        .unwrap();
        let report = open(&options).unwrap().play(&watched).unwrap().0;
        assert!(report.is_clean(), "{report:?}");
        let scenes =
            [found.skilled, found.careless, found.hasty, found.idle].map(|it| it.sweep.scenes);
        (json!(scenes), report.watched)
    });
    assert_eq!(unity, web);

    let plant = r#"var it = UnityEngine.GameObject.Find("Planted");
        if (it == null) { it = UnityEngine.GameObject.CreatePrimitive(UnityEngine.PrimitiveType.Cube); it.name = "Planted"; memory["n"] = 0; }
        int n = (int)memory["n"]; memory["n"] = n + 1;
        if (n == 20) it.transform.position += UnityEngine.Vector3.right * 2;
        return new string[0];"#;
    let target = format!("{}/examples/unity-arena", env!("CARGO_MANIFEST_DIR"));
    let script = parse_with_bot("press:Enter step:30 watch bot:300", Some(plant)).unwrap();
    let report = engine::open(&target, &options)
        .unwrap()
        .play(&script)
        .unwrap()
        .0;
    assert_eq!(report.failed.len(), 1, "{report:?}");
    assert!(
        report.failed[0].contains("Planted jumps 2 in one step"),
        "{report:?}"
    );
}

/// Makes buttons in the running game: good ones, and one mistake of each kind.
const BUTTONS: &str = r#"
    var canvas = new UnityEngine.GameObject("Canvas", typeof(UnityEngine.Canvas), typeof(UnityEngine.UI.GraphicRaycaster));
    canvas.GetComponent<UnityEngine.Canvas>().renderMode = UnityEngine.RenderMode.ScreenSpaceOverlay;
    UnityEngine.RectTransform Box(string name, UnityEngine.Transform parent, System.Type type, float x, float y, float w, float h) {
      var it = new UnityEngine.GameObject(name, type); it.transform.SetParent(parent, false); var box = (UnityEngine.RectTransform)it.transform;
      box.anchoredPosition = new UnityEngine.Vector2(x, y); box.sizeDelta = new UnityEngine.Vector2(w, h); return box; }
    void Button(string words, float x, float y, float w, float h) {
      var box = Box(words, canvas.transform, typeof(UnityEngine.UI.Image), x, y, w, h);
      box.gameObject.AddComponent<UnityEngine.UI.Button>().onClick.AddListener(() => new UnityEngine.GameObject("Pressed " + words));
      var text = Box("Text", box, typeof(UnityEngine.UI.Text), 0, 0, w, h).GetComponent<UnityEngine.UI.Text>();
      text.text = words; text.font = UnityEngine.Resources.GetBuiltinResource<UnityEngine.Font>("LegacyRuntime.ttf"); }
"#;

#[test]
#[ignore = "needs an open Unity Editor"]
fn buttons_and_materials_are_looked_at() {
    let target = format!("{}/examples/unity-arena", env!("CARGO_MANIFEST_DIR"));
    let game = engine::open(&target, &OpenOptions::default()).unwrap();
    let play = |script: &str| game.play(&parse(script).unwrap());
    game.eval(&format!(
        "{BUTTONS} Button(\"Sell\", 0, 60, 160, 50); Button(\"Buy more\", 0, -20, 160, 50);"
    ))
    .unwrap();
    let report = play("size:800x600 layout look click:sell click:Buy")
        .unwrap()
        .0;
    assert!(report.is_clean(), "{report:?}");
    let pressed = game.inspect(&Look {
        find: "Pressed".into(),
        ..Look::default()
    });
    assert!(pressed.unwrap().starts_with("2 match"));

    game.eval(&format!(
        "{BUTTONS} Button(\"Tiny\", -200, 0, 60, 16); Button(\"Away\", 5000, 0, 80, 40); Button(\"Half\", 0, -120, 160, 50);
         Box(\"Ad\", canvas.transform, typeof(UnityEngine.UI.Image), 0, -120, 200, 60); Button(\"Many words that do not fit in here\", 250, 80, 60, 30);
         UnityEngine.GameObject.CreatePrimitive(UnityEngine.PrimitiveType.Cube).GetComponent<UnityEngine.Renderer>().sharedMaterial = null;"
    ))
    .unwrap();
    let failed = play("layout look").unwrap().0.failed.join("\n");
    for wrong in [
        "Tiny\" is 60x16",
        "Away\" is outside the screen at the right",
        "Half\" is covered by",
        "do not fit in it",
        "pink: ",
    ] {
        assert!(failed.contains(wrong), "{wrong} is not in\n{failed}");
    }
    let error = format!("{:#}", play("click:Half").unwrap_err());
    assert!(error.contains("Half\" is covered by"), "{error}");
    assert!(!error.contains("RUNTIME"), "{error}");
}

/// A person's keys are sent by the test: an Editor without a window has no keyboard. The rest is as in the menu
/// "Record a play": the game runs by itself at normal speed, and the tape is played back without a picture.
#[test]
#[ignore = "needs an open Unity Editor"]
fn a_person_is_recorded_in_unity_and_played_again() {
    use std::{env, fs, path::PathBuf, process::Command, thread, time::Duration};
    let project = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/unity-arena");
    let cli = env::home_dir().unwrap().join(".unity/bin/unity");
    let command = |name: &[&str], flags: &[&str]| {
        let output = Command::new(&cli)
            .arg("command")
            .args(name)
            .args(["--project-path", project, "--timeout", "60"])
            .args(["--result-only", "--non-interactive", "--no-banner", "--"])
            .args(flags)
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap()
    };
    let eval = |code: &str| command(&["script", "eval"], &["--code", code]);
    command(&["script", "recompile"], &[]);
    eval("GameMcp.Recorder.Arm(5);");
    command(&["editor", "set_auto_tick"], &["--enabled", "true"]);
    command(&["editor.playmode", "start"], &[]);
    let pause = |ms| thread::sleep(Duration::from_millis(ms));
    pause(1500);
    for (key, down, wait) in [
        ("Enter", true, 200),
        ("Enter", false, 300),
        ("ArrowRight", true, 700),
        ("ArrowUp", true, 500),
        ("ArrowRight", false, 400),
        ("ArrowUp", false, 1500),
    ] {
        eval(&format!("GameMcp.Recorder.Key(\"{key}\", {down});"));
        pause(wait);
    }
    eval("GameMcp.Recorder.Mark();");
    pause(1500);
    // Stopping saves; the console says where.
    command(&["editor.playmode", "stop"], &[]);
    let said = command(&["console", "get"], &["--tail", "20"]);
    command(&["editor", "set_auto_tick"], &["--enabled", "false"]);
    let name = said
        .rsplit("saved tapes/")
        .next()
        .and_then(|it| it.split(".json").next());
    let tape: PathBuf = [project, "tapes", &format!("{}.json", name.expect(&said))]
        .iter()
        .collect();

    let play = |file: &PathBuf, script: &str| {
        let game = engine::open(file.to_str().unwrap(), &OpenOptions::default()).unwrap();
        game.play(&parse(script).unwrap()).unwrap().0
    };
    let [first, second] = [0, 1].map(|_| play(&tape, "tape"));
    let early = play(&tape, "tape:1 step:30");
    // Another key at one moment is another game.
    let text = fs::read_to_string(&tape).unwrap();
    let other = tape.with_file_name("other.json");
    fs::write(&other, text.replace("ArrowUp", "ArrowDown")).unwrap();
    let changed = [play(&other, "tape"), play(&other, "tape:free")];
    for file in [&tape, &other] {
        fs::remove_file(file).unwrap();
    }
    drop(fs::remove_dir(tape.parent().unwrap())); // only when nobody keeps tapes there

    assert_eq!((first.passed, &first.failed), (1, &vec![]), "{first:?}");
    assert_eq!(first, second);
    assert_eq!(first.scene, "play");
    assert!(
        first.state["hero"]["x"].as_f64().unwrap() > 1.0,
        "{first:?}"
    );
    assert_ne!(early.state, first.state);
    assert!(
        changed[0].failed[0].contains("not as on the tape at step"),
        "{changed:?}"
    );
    assert!(changed[1].is_clean(), "{changed:?}");
}
