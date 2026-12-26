//! The C# half of the kit, compiled without Unity and played against the JavaScript half.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use base64::{Engine, prelude::BASE64_STANDARD};
use game_mcp::{
    adapter::web::WebGame,
    port::{Game, OpenOptions},
};
use serde_json::Value;

/// The .NET SDK: on the path, or the one inside a Unity Editor.
fn dotnet() -> Option<PathBuf> {
    let of_unity = fs::read_dir("/Applications/Unity/Hub/Editor")
        .into_iter()
        .flatten()
        .flatten()
        .map(|it| {
            it.path()
                .join("Unity.app/Contents/Resources/Scripting/DotNetSdk/dotnet")
        });
    env::split_paths(&env::var_os("PATH")?)
        .map(|it| it.join("dotnet"))
        .chain(of_unity)
        .find(|it| it.is_file())
        .and_then(|it| it.canonicalize().ok())
}

/// The newest folder in `folder`, such as one version of an SDK.
fn newest(folder: &Path) -> PathBuf {
    fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("{}: {error}", folder.display()))
        .map(|it| it.unwrap().path())
        .filter(|it| it.is_dir())
        .max_by_key(|it| {
            let name = it.file_name().unwrap().to_string_lossy().into_owned();
            name.split(['.', '-'])
                .map(|part| part.parse().unwrap_or(0))
                .collect::<Vec<u32>>()
        })
        .unwrap()
}

/// Compiles with the C# of Unity 6 and runs it. No project file, so nothing is downloaded.
fn run(dotnet: &Path, sources: &[PathBuf], argument: &Path) -> String {
    let root = dotnet.parent().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let pack = newest(&root.join("packs/Microsoft.NETCore.App.Ref"));
    let library = newest(&pack.join("ref"));
    let program = folder.path().join("story.dll");
    let mut compile = Command::new(dotnet);
    compile
        .arg(newest(&root.join("sdk")).join("Roslyn/bincore/csc.dll"))
        .args(["-nologo", "-langversion:9", "-warnaserror", "-nullable-"])
        .arg(format!("-out:{}", program.display()))
        .args(sources);
    for file in fs::read_dir(&library).unwrap() {
        let file = file.unwrap().path();
        if file.extension().is_some_and(|it| it == "dll") {
            compile.arg(format!("-r:{}", file.display()));
        }
    }
    let made = compile.output().unwrap();
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stdout)
    );
    let framework = library.file_name().unwrap().to_string_lossy().into_owned();
    let version = framework.trim_start_matches("net");
    fs::write(
        folder.path().join("story.runtimeconfig.json"),
        format!(r#"{{"runtimeOptions":{{"tfm":"{framework}","framework":{{"name":"Microsoft.NETCore.App","version":"{version}.0"}}}}}}"#),
    )
    .unwrap();
    let ran = Command::new(dotnet)
        .arg(&program)
        .arg(argument)
        .output()
        .unwrap();
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    String::from_utf8(ran.stdout).unwrap()
}

#[test]
fn a_fight_in_c_sharp_is_the_same_as_in_javascript() {
    let Some(dotnet) = dotnet() else {
        assert!(env::var_os("CI").is_none(), "CI has to have the .NET SDK");
        eprintln!("not run: no .NET SDK, and no Unity Editor that brings one");
        return;
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = tempfile::tempdir().unwrap();
    for file in [
        "kit/fight.js",
        "kit/melee.js",
        "kit/make.js",
        "tests/kit/story.js",
    ] {
        let from = root.join(file);
        fs::copy(&from, folder.path().join(from.file_name().unwrap())).unwrap();
    }
    fs::write(
        folder.path().join("index.html"),
        "<!doctype html><link rel=icon href=data:,><script type=module>
           import { story, around } from './story.js';
           window.game = { scene: 'story', state: {}, text: JSON.stringify({ fight: story(7, 4000), around: around(3, 4000) }), press() {}, hold() {}, step() {} };
         </script>",
    )
    .unwrap();
    let game = WebGame::open(folder.path().to_str().unwrap(), &OpenOptions::default()).unwrap();
    assert_eq!(game.play(&[]).unwrap().0.errors, [""; 0]);
    // An answer of the game is cut when it is long, so the story comes in parts. It is plain ASCII.
    let mut text = String::new();
    loop {
        let part = game
            .eval(&format!(
                "btoa(window.game.text.substr({}, 9000))",
                text.len()
            ))
            .unwrap();
        let part = BASE64_STANDARD.decode(part.trim_matches('"')).unwrap();
        if part.is_empty() {
            break;
        }
        text += &String::from_utf8(part).unwrap();
    }
    let story: Value = serde_json::from_str(&text).unwrap();
    let input = folder.path().join("story.json");
    fs::write(&input, text).unwrap();
    let told = run(
        &dotnet,
        &[
            root.join("kit/Fight.cs"),
            root.join("kit/Melee.cs"),
            root.join("tests/kit/Story.cs"),
        ],
        &input,
    );
    let expected: Vec<&str> = ["fight", "around"]
        .iter()
        .flat_map(|part| story[part]["told"].as_array().unwrap())
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(expected.len(), 8000);
    for (step, (sharp, script)) in told.lines().zip(&expected).enumerate() {
        assert_eq!(sharp, *script, "step {step}");
    }
    assert_eq!(told.lines().count(), expected.len());
}
