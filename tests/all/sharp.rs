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

/// Runs `script` in a page beside the files, and the same input through the C# files. Gives what each of them told.
fn both(files: &[&str], script: &str, sources: &[&str]) -> Option<(Vec<String>, Vec<String>)> {
    let Some(dotnet) = dotnet() else {
        assert!(env::var_os("CI").is_none(), "CI has to have the .NET SDK");
        eprintln!("not run: no .NET SDK, and no Unity Editor that brings one");
        return None;
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = tempfile::tempdir().unwrap();
    for file in files {
        let from = root.join(file);
        fs::copy(&from, folder.path().join(from.file_name().unwrap())).unwrap();
    }
    fs::write(
        folder.path().join("index.html"),
        format!(
            "<!doctype html><link rel=icon href=data:,><script type=module>
               {script}
               window.game = {{ scene: 'story', state: {{}}, text: JSON.stringify(story), press() {{}}, hold() {{}}, step() {{}} }};
             </script>"
        ),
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
    let sources: Vec<_> = sources.iter().map(|it| root.join(it)).collect();
    let sharp = run(&dotnet, &sources, &input);
    let told = story["told"].as_array().unwrap().iter();
    Some((
        sharp.lines().map(str::to_owned).collect(),
        told.map(|it| it.as_str().unwrap().to_owned()).collect(),
    ))
}

fn same(sharp: &[String], script: &[String]) {
    for (line, (sharp, script)) in sharp.iter().zip(script).enumerate() {
        assert_eq!(sharp, script, "line {line}");
    }
    assert_eq!(sharp.len(), script.len());
}

#[test]
fn a_fight_in_c_sharp_is_the_same_as_in_javascript() {
    let told = both(
        &[
            "kit/web/fight.js",
            "kit/web/melee.js",
            "kit/web/make.js",
            "tests/kit/web/story.js",
        ],
        "import { story as fights, around as places } from './story.js';
         const fight = fights(7, 4000), around = places(3, 4000), story = { fight, around, told: [...fight.told, ...around.told] };",
        &["kit/unity/Fight.cs", "kit/unity/Melee.cs", "tests/kit/unity/Story.cs"],
    );
    if let Some((sharp, script)) = told {
        assert_eq!(script.len(), 8000);
        same(&sharp, &script);
    }
}

#[test]
fn movement_rpg_economy_and_shop_in_c_sharp_are_the_same_as_in_javascript() {
    let told = both(
        &[
            "kit/web/move.js",
            "kit/web/rpg.js",
            "kit/web/economy.js",
            "kit/web/make.js",
            "kit/web/shop.js",
            "kit/web/days.js",
            "tests/kit/web/stand.js",
            "tests/kit/web/rules.js",
        ],
        "import { walk as rooms, hero as heroes, kept, shops, counter, stands } from './rules.js';
         const walk = rooms(5, 40, 300), hero = heroes(9, 1500), story = { walk, hero, told: [...walk.told, ...hero.told, ...kept(), ...shops().flat(), ...counter(5, 1500), ...stands()] };",
        &[
            "kit/unity/Move.cs",
            "kit/unity/Rpg.cs",
            "kit/unity/Economy.cs",
            "kit/unity/Shop.cs",
            "kit/unity/Days.cs",
            "tests/kit/unity/Rules.cs",
        ],
    );
    if let Some((sharp, script)) = told {
        // The faults of the four shops are told, or the comparison proves little.
        for word in ["took", "can buy it", "piles up", "unread", "nobody there"] {
            assert!(script.iter().any(|it| it.contains(word)), "{word}");
        }
        same(&sharp, &script);
    }
}
