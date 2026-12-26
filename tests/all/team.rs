//! `game-mcp test`: one command that checks a game, compares its pictures and writes a report.

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const RED: &str = "<!doctype html><link rel=icon href='data:,'><style>body{margin:0}div{width:100px;height:100px;background:#c33}</style><div></div>
<script>window.game = { scene: 'play', state: { steps: 0 }, step(n) { this.state.steps += n; }, press() {}, hold() {} }</script>";

fn test(folder: &Path, more: &[&str]) -> (i32, String) {
    // As on GitHub, but for no other test: the example's folder stays as it is.
    let summary = folder.join("report/summary.md");
    drop(fs::remove_file(&summary));
    let output: Output = Command::new(env!("CARGO_BIN_EXE_game-mcp"))
        .arg("test")
        .arg(folder)
        .args(more)
        .env("GITHUB_STEP_SUMMARY", summary)
        .output()
        .unwrap();
    let text = [output.stdout, output.stderr].concat();
    (
        output.status.code().unwrap(),
        String::from_utf8(text).unwrap(),
    )
}

fn game(page: &str, suite: &str) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("index.html"), page).unwrap();
    fs::write(folder.path().join("game-mcp.toml"), suite).unwrap();
    folder
}

#[test]
fn one_command_tells_what_is_wrong_in_words_and_pictures() {
    let folder = game(
        RED,
        "[game]\nwidth = 200\nheight = 100
         [[check]]\nname = 'It moves'\nscript = 'step:5 expect:steps=5 shot:start'
         [[check]]\nname = 'Never'\nscript = 'expect:scene=won'
         [[check]]\nname = 'Three seeds'\nscript = 'step expect:steps=1'\nseeds = 3",
    );
    let folder = folder.path();
    let (code, text) = test(folder, &[]);
    assert_eq!(code, 3, "{text}");
    assert!(text.contains("## 2 of 3 checks passed"), "{text}");
    assert!(text.contains("❌ `Never`"), "{text}");
    let page = fs::read_to_string(folder.join("report/index.html")).unwrap();
    assert!(page.contains("nothing to compare with"), "{page}");
    assert!(page.contains("3 of 3 seeds are clean"), "{page}");
    let summary = fs::read_to_string(folder.join("report/summary.md")).unwrap();
    assert!(summary.contains("## 2 of 3 checks passed"));

    // A person looked at the picture. The same game has the same picture; another colour is told.
    let only = |more: &[&str]| test(folder, &[&["--only", "moves"], more].concat());
    assert_eq!(only(&["--accept"]).0, 0);
    let (code, text) = only(&[]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("## 1 of 1 checks passed"), "{text}");
    fs::write(folder.join("index.html"), RED.replace("#c33", "#39c")).unwrap();
    let (code, text) = only(&[]);
    assert_eq!(code, 3, "{text}");
    assert!(text.contains("picture start: 50.00 % of it"), "{text}");
    assert!(folder.join("report/it-moves-start-dif.png").is_file());
}

#[test]
fn what_is_written_wrong_is_told_before_anything_runs() {
    let empty = tempfile::tempdir().unwrap();
    let (code, text) = test(empty.path(), &[]);
    assert_eq!(code, 1);
    assert!(text.contains("--start"), "{text}");
    assert_eq!(test(empty.path(), &["--start"]).0, 0);
    let (_, again) = test(empty.path(), &["--start"]);
    assert!(again.contains("is there already"), "{again}");

    let folder = game(RED, "[[check]]\nname = 'a'\nscript = 'setp:3'");
    let (code, text) = test(folder.path(), &[]);
    assert_eq!(code, 1);
    assert!(
        text.contains("in the check `a`") && text.contains("setp:3"),
        "{text}"
    );
}

#[test]
fn the_example_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (code, text) = test(&root.join("examples/arena"), &[]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("4 of 4"), "{text}");
}
