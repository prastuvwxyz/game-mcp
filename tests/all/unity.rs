//! The Unity adapter against a stand-in for the `unity` command line: which commands it sends, in what
//! order, and what it does with the answers. `unity_editor.rs` runs the same path in a real Editor.
#![cfg(unix)]

use std::{
    fs, io::ErrorKind, os::unix::fs::PermissionsExt, path::PathBuf, process::Command, thread,
    time::Duration,
};

use anyhow::Result;
use game_mcp::{
    adapter::unity::{UnityGame, build_app_with},
    domain::script::parse,
    port::{Game, Look, OpenOptions},
};
use serde_json::json;
use tempfile::TempDir;

struct FakeUnity {
    folder: TempDir,
}

impl FakeUnity {
    /// `replies` are extra shell `case` branches that come before the usual answers.
    fn new(replies: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let log = folder.path().join("log");
        let script = format!(
            r#"#!/bin/sh
[ "$1" = ready ] && exit
all="$*"
name="$2 $3"
flags="${{all#* -- }}"
[ "$flags" = "$all" ] && flags=""
printf '%s | %s\n' "$name" "$flags" >> '{log}'
case "$name $flags" in
{replies}
"editor status"*) echo '{{"playMode":"stopped","autoTick":false}}' ;;
"console status"*) echo '{{"cursor":41,"session":"s1","entries":[]}}' ;;
"console get"*) echo '{{"entries":[{{"message":"NullReferenceException: hero"}}]}}' ;;
*"Report()"*) echo '"{{\"scene\":\"play\",\"state\":{{\"hp\":3}},\"nonfinite\":[\"hero.x\"]}}"' ;;
*"Current != null"*) echo true ;;
*"GetRenderingResolution"*) echo '{{"frame":100,"width":642,"height":8192}}' ;;
"script recompile "*) echo '{{"status":"compiling","operation":{{"id":"c1"}}}}' ;;
"script recompile_status --id c1"*) echo '{{"status":"completed","failed":false}}' ;;
"job wait"*) echo '{{"met":true}}' ;;
"capture game_view"*) for last; do :; done; printf 'PNG' > "$last" ;;
*) echo null ;;
esac
"#,
            log = log.display()
        );
        let cli = folder.path().join("unity");
        fs::write(&cli, script).unwrap();
        fs::set_permissions(&cli, fs::Permissions::from_mode(0o755)).unwrap();
        // Linux refuses to run a file while anyone has it open for writing, and a process another test
        // starts at this moment may still hold it. Once it runs, nobody does.
        while Command::new(&cli)
            .arg("ready")
            .status()
            .is_err_and(|error| error.kind() == ErrorKind::ExecutableFileBusy)
        {
            thread::sleep(Duration::from_millis(5));
        }
        Self { folder }
    }

    fn open(&self) -> Result<UnityGame> {
        let cli: PathBuf = self.folder.path().join("unity");
        let options = OpenOptions {
            seed: 7,
            ..OpenOptions::default()
        };
        UnityGame::open_with(cli, self.folder.path(), &options)
    }

    fn log(&self) -> Vec<String> {
        fs::read_to_string(self.folder.path().join("log"))
            .unwrap()
            .lines()
            .map(|line| line.trim_end_matches([' ', '|']).to_owned())
            .collect()
    }
}

#[test]
fn a_bot_is_called_until_it_is_done() {
    let bot =
        |script| game_mcp::domain::script::parse_with_bot(script, Some("return null;")).unwrap();
    let unity = FakeUnity::new(
        r#"*"Bot.Play("*", 600, 6, true)"*) echo '{"played":400,"done":false}' ;;
*"Bot.Play("*", 200, 6, false)"*) echo '{"played":50,"done":true}' ;;"#,
    );
    let game = unity.open().unwrap();
    let (report, _) = game.play(&bot("press:Enter bot:600 step:5")).unwrap();
    assert_eq!(report.bot_steps, Some(450));
    let log = unity.log().join("\n");
    let at = |text: &str| {
        log.find(text)
            .unwrap_or_else(|| panic!("{text} not in {log}"))
    };
    assert!(at("Press(\"Enter\")") < at("true)") && at("false);") < at("Step(5)"));

    let stuck = FakeUnity::new(r#"*"Bot.Play("*) echo '{"played":0,"done":false}' ;;"#);
    let error = stuck.open().unwrap().play(&bot("bot:60")).unwrap_err();
    assert!(format!("{error:#}").contains("does not get any further"));
}

#[test]
fn an_app_is_made_by_unitys_own_build() {
    let project = |package: &str| {
        let unity = FakeUnity::new(
            r#""--project-path "*) echo '{"data":{"count":0}}' ;;
*" --target"*) echo "$all" > "${0%/*}/built"; mkdir -p "$6" ;;"#,
        );
        let put = |file: &str, text: &str| {
            let path = unity.folder.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        put("Packages/manifest.json", package);
        put(
            "ProjectSettings/ProjectSettings.asset",
            "PlayerSettings:\n  productName: Pulau Wortel\n",
        );
        unity
    };
    let build = |unity: &FakeUnity| {
        let folder = unity.folder.path();
        let made = build_app_with(folder.join("unity"), folder, &folder.join("Build")).unwrap();
        assert!(made.ends_with("Build/Pulau Wortel.app"));
        fs::read_to_string(folder.join("built")).unwrap()
    };
    let with = build(&project("com.prastuvwxyz.game-mcp"));
    assert!(with.contains("--target StandaloneOSX --output "));
    assert!(with.contains("--execute-method GameMcp.AppBuild.Run"));
    assert!(!build(&project("{}")).contains("--execute-method"));

    let open = FakeUnity::new(r#""--project-path "*) echo '{"data":{"count":1}}' ;;"#);
    let folder = open.folder.path();
    let error = build_app_with(folder.join("unity"), folder, folder).unwrap_err();
    assert!(format!("{error}").contains("close the Editor"));
}

#[test]
fn a_session_sends_the_right_commands_and_cleans_up() {
    let unity = FakeUnity::new("");
    let game = unity.open().unwrap();
    let (report, shots) = game
        .play(&parse("press:Enter hold:ArrowRight step:60 tap:1,2.5 shot:a step:5").unwrap())
        .unwrap();
    drop(game);

    assert_eq!(report.scene, "play");
    assert_eq!(report.state["hp"], 3);
    assert_eq!(report.nonfinite, ["hero.x"]);
    assert_eq!(report.errors, ["NullReferenceException: hero"]);
    assert_eq!(shots.len(), 1);
    assert_eq!(shots[0].bytes, b"PNG");

    let log = unity.log();
    let eval_for =
        |seconds: u32, code: &str| format!("script eval | --timeout {seconds} --code {code}");
    let eval = |code: &str| eval_for(20, code);
    let expected = [
        "editor status".to_owned(),
        "script recompile".to_owned(),
        "script recompile_status | --id c1".to_owned(),
        "console status".to_owned(),
        eval("GameMcp.GameHook.Arm(unchecked((int)7u));"),
        "editor set_auto_tick | --enabled true".to_owned(),
        "editor.playmode start".to_owned(),
        eval("return GameMcp.GameHook.Manual && GameMcp.GameHook.Current != null;"),
        eval_for(
            100,
            "var game = GameMcp.GameHook.Current; game.Press(\"Enter\"); game.Hold(\"ArrowRight\", true); game.Step(60); game.Tap(1f, 2.5f);",
        ),
        eval("UnityEditor.PlayModeWindow.GetRenderingResolution(out uint width, out uint height); return new { frame = UnityEngine.Time.frameCount, width, height };"),
        "job wait | --condition {\"member\":\"UnityEngine.Time.frameCount\",\"op\":\"greaterThan\",\"value\":101} --timeout 10".to_owned(),
    ];
    assert_eq!(log[..expected.len()], expected);
    assert!(log[expected.len()].starts_with(
        "capture game_view | --source screen --width 321 --height 4096 --output-path /"
    ));
    assert_eq!(
        log[expected.len() + 1..],
        [
            eval("var game = GameMcp.GameHook.Current; game.Step(5);"),
            eval("return GameMcp.GameHook.Report();"),
            "console get | --level error --since 41 --since-session s1".to_owned(),
            "editor.playmode stop".to_owned(),
            eval("GameMcp.GameHook.Disarm();"),
            "editor set_auto_tick | --enabled false".to_owned(),
        ]
    );
}

#[test]
fn a_session_someone_else_is_playing_is_left_alone() {
    let unity =
        FakeUnity::new(r#""editor status"*) echo '{"playMode":"playing","autoTick":true}' ;;"#);
    let error = format!("{:#}", unity.open().err().unwrap());
    assert!(error.contains("already in Play Mode"), "{error}");
    assert_eq!(unity.log(), ["editor status"]);
}

#[test]
fn a_failed_start_puts_the_editor_back() {
    let unity = FakeUnity::new(r#""editor.playmode start"*) echo 'compile errors' >&2; exit 6 ;;"#);
    let error = format!("{:#}", unity.open().err().unwrap());
    assert!(error.contains("compile errors"), "{error}");
    let log = unity.log();
    assert_eq!(
        log[log.len() - 3..],
        [
            "editor.playmode stop",
            "script eval | --timeout 20 --code GameMcp.GameHook.Disarm();",
            "editor set_auto_tick | --enabled false"
        ]
    );
}

#[test]
fn code_that_does_not_compile_is_reported_before_play_mode() {
    let unity = FakeUnity::new(
        r#""script recompile_status"*) echo '{"status":"completed","failed":true,"errors":["CS1002 ; expected"]}' ;;"#,
    );
    let error = format!("{:#}", unity.open().err().unwrap());
    assert!(error.contains("CS1002"), "{error}");
    assert!(!unity.log().iter().any(|line| line.contains("playmode")));
}

/// Unity calls it an unknown error when nothing has changed since; only its console says what is wrong.
#[test]
fn a_project_that_was_broken_before_says_why() {
    let unity = FakeUnity::new(
        r#""script recompile "*) echo 'Unknown error' >&2; exit 1 ;;
"console get"*) echo '{"entries":[{"message":"Assets/A.cs(4,31): error CS1061: no positon"},{"message":"old news"},{"message":"Assets/A.cs(5,1): error CS0029: no int"}],"groundTruth":{"compilationFailed":true}}' ;;"#,
    );
    let error = format!("{:#}", unity.open().err().unwrap());
    assert_eq!(
        error,
        "the project does not compile:\nAssets/A.cs(4,31): error CS1061: no positon\nAssets/A.cs(5,1): error CS0029: no int"
    );
}

#[test]
fn a_game_that_breaks_while_starting_reports_its_own_error() {
    let unity = FakeUnity::new(r#"*"Current != null"*) echo false ;;"#);
    let error = format!("{:#}", unity.open().err().unwrap());
    assert!(error.contains("NullReferenceException: hero"), "{error}");
}

#[test]
fn an_expect_runs_after_the_steps_before_it() {
    let unity = FakeUnity::new("");
    let game = unity.open().unwrap();
    let (report, _) = game
        .play(&parse("step:5 expect:hp=3 expect:hp>3 step:6").unwrap())
        .unwrap();
    assert_eq!(report.failed, ["hp>3: hp is 3"]);
    let calls: Vec<_> = unity
        .log()
        .into_iter()
        .filter_map(|line| Some(line.split_once("--code ")?.1.to_owned()))
        .skip(2)
        .collect();
    let read = "return GameMcp.GameHook.Report();";
    assert_eq!(
        calls,
        [
            "var game = GameMcp.GameHook.Current; game.Step(5);",
            read,
            read,
            "var game = GameMcp.GameHook.Current; game.Step(6);",
            read,
        ]
    );
}

#[test]
fn a_frozen_editor_gives_no_screenshot() {
    let unity = FakeUnity::new(r#""job wait"*) echo '{"met":false,"timedOut":true}' ;;"#);
    let game = unity.open().unwrap();
    let error = format!("{:#}", game.play(&parse("shot:a").unwrap()).unwrap_err());
    assert!(error.contains("stale"), "{error}");
}

#[test]
fn a_project_without_the_packages_says_what_to_add() {
    let unity = FakeUnity::new(
        r#""editor status"*) echo 'no instances' >&2; exit 12 ;;
"--project-path "*) echo '{"data":{"count":0}}'; exit 12 ;;"#,
    );
    fs::create_dir(unity.folder.path().join("Packages")).unwrap();
    let manifest = unity.folder.path().join("Packages/manifest.json");
    fs::write(&manifest, "{}").unwrap();
    let error = format!("{:#}", unity.open().err().unwrap());
    assert!(error.contains("unity pipeline install"), "{error}");
    fs::write(&manifest, r#"["com.unity.pipeline"]"#).unwrap();
    let error = format!("{:#}", unity.open().err().unwrap());
    assert!(error.contains("com.prastuvwxyz.game-mcp"), "{error}");
}

#[test]
fn a_game_without_a_hook_is_started_again_frame_by_frame() {
    // It has no hook until Arm asks for frames; the marker file remembers that.
    let unity = FakeUnity::new(
        r#"*"7u, true);"*) touch "$(dirname "$0")/frames"; echo null ;;
*"Current != null"*) [ -f "$(dirname "$0")/frames" ] && echo true || echo false ;;
"console get"*) echo '{"entries":[]}' ;;
*"Look.Inspect"*) echo '"1 objects"' ;;
*"Change.Set"*) echo '"Hero active: true -> false"' ;;"#,
    );
    let game = unity.open().unwrap();
    game.play(&parse("press:Space step:2").unwrap()).unwrap();
    assert_eq!(game.inspect(&Look::default()).unwrap(), "1 objects");
    game.set("Hero", "Light.color", &json!([1, 0.5, 0]))
        .unwrap();
    assert!(game.set("Hero", "x", &json!({})).is_err());
    let log = unity.log().join("\n");
    for expected in [
        "game.Step(1);",
        "game.Press(\"Space\"); game.Step(2);",
        "GameMcp.Look.Inspect(\"\", 4, 60)",
        "GameMcp.Change.Set(\"Hero\", \"Light.color\", new double[] { 1d, 0.5d, 0d })",
    ] {
        assert!(log.contains(expected), "{expected} missing from: {log}");
    }
    assert!(
        !log.contains("job wait"),
        "a paused Editor draws no frames to wait for"
    );
}

#[test]
fn a_size_is_put_back_on_close() {
    let unity = FakeUnity::new("");
    let game = unity.open().unwrap();
    game.play(&parse("size:390x844 size:800x600").unwrap())
        .unwrap();
    drop(game);
    let sizes: Vec<_> = unity
        .log()
        .into_iter()
        .filter_map(|line| {
            Some(
                line.split_once("SetCustomRenderingResolution")?
                    .1
                    .to_owned(),
            )
        })
        .collect();
    assert_eq!(
        sizes,
        [
            "(390, 844, \"game-mcp\");",
            "(800, 600, \"game-mcp\");",
            "(642, 8192, \"game-mcp\");"
        ]
    );
}

#[test]
fn a_closed_project_is_opened_and_closed_again() {
    let unity = FakeUnity::new(
        r#""editor status"*) [ -f "$(dirname "$0")/up" ] && echo '{"playMode":"stopped","autoTick":false}' || { echo 'no instances' >&2; exit 12; } ;;
"--project-path "*) echo '{"data":{"count":0}}'; exit 12 ;;"#,
    );
    // `unity open <project> --batchmode ...` puts the project second.
    let cli = unity.folder.path().join("unity");
    let script = fs::read_to_string(&cli).unwrap().replacen(
        "#!/bin/sh\n",
        "#!/bin/sh\ncase \"$1\" in open) touch \"$(dirname \"$0\")/up\"; exit 0 ;; close) touch \"$(dirname \"$0\")/closed\"; exit 0 ;; esac\n",
        1,
    );
    fs::write(&cli, script).unwrap();
    fs::create_dir(unity.folder.path().join("Packages")).unwrap();
    fs::write(
        unity.folder.path().join("Packages/manifest.json"),
        r#"["com.unity.pipeline", "com.prastuvwxyz.game-mcp"]"#,
    )
    .unwrap();
    let game = unity.open().unwrap();
    assert!(!unity.folder.path().join("closed").exists());
    drop(game);
    assert!(unity.folder.path().join("closed").exists());
}

#[test]
fn web_only_actions_are_refused_before_anything_is_played() {
    let unity = FakeUnity::new("");
    let game = unity.open().unwrap();
    for script in ["step:1 net:200", "step:1 player:2", "step:1 drag:1,2,3,4"] {
        assert!(game.play(&parse(script).unwrap()).is_err(), "{script}");
    }
    assert!(!unity.log().iter().any(|line| line.contains("game.Step")));
}
