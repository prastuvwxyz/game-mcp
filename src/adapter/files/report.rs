//! What the checks found, for people: a page with pictures, and a short text for the terminal and GitHub.

use std::{
    env,
    fmt::Write as _,
    fs,
    io::Write as _,
    path::{Path, PathBuf},
};

use anyhow::Result;

use super::{REPORT, write_own};
use crate::domain::{report::Outcome, suite::file_name};

const STYLE: &str = "body{font:16px/1.5 system-ui,sans-serif;max-width:1100px;margin:32px auto;padding:0 20px;color:#1d2433;background:#fff}
h1{font-size:26px}h2{font-size:19px;margin:0}section{border-top:1px solid #d9dee8;padding:18px 0}
.state{font-weight:700;color:#1a7f4b}.failed .state{color:#c4223b}small{color:#5d6780;font-weight:400}
li{overflow-wrap:anywhere}.problems{color:#a3182e}.pictures{display:flex;flex-wrap:wrap;gap:14px;margin-top:12px}
figure{margin:0;flex:0 1 340px}img{max-width:100%;max-height:420px;border:1px solid #d9dee8;border-radius:4px}figcaption{font-size:14px;color:#5d6780}
@media(prefers-color-scheme:dark){body{color:#e6e9f0;background:#14171f}section{border-color:#333a4a}small,figcaption{color:#9aa4ba}img{border-color:#333a4a}.state{color:#4cc98a}.failed .state,.problems{color:#ff7d8f}}";

/// Writes `report/index.html` with its pictures, and returns it with the short text. On GitHub the text is
/// also shown on the page of the run.
pub fn write(folder: &Path, outcomes: &[Outcome]) -> Result<(PathBuf, String)> {
    let mut page = String::new();
    // A loop, not a map: each check writes its pictures and may fail.
    for outcome in outcomes {
        page += &section(folder, outcome)?;
    }
    let head = headline(outcomes);
    let file = write_own(
        folder,
        &Path::new(REPORT).join("index.html"),
        format!(
            "<!doctype html><html lang=en><meta charset=utf-8><meta name=viewport content='width=device-width'><title>{head}</title><style>{STYLE}</style><h1>{head}</h1>{page}</html>"
        )
        .as_bytes(),
    )?;
    let text = short(outcomes);
    if let Some(summary) = env::var_os("GITHUB_STEP_SUMMARY") {
        let mut summary = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(summary)?;
        writeln!(summary, "{text}")?;
    }
    Ok((file, text))
}

fn headline(outcomes: &[Outcome]) -> String {
    let passed = outcomes.iter().filter(|it| it.is_clean()).count();
    format!("{passed} of {} checks passed", outcomes.len())
}

/// Markdown. What the game wrote stands in code marks, where it is only text.
fn short(outcomes: &[Outcome]) -> String {
    let code = |text: &str| format!("`{}`", text.replace('`', "'").replace(['\n', '\r'], " "));
    let mut text = format!("## {}\n", headline(outcomes));
    for it in outcomes {
        let mark = if it.is_clean() { "✅" } else { "❌" };
        // Writing into a String does not fail.
        let _ = write!(
            text,
            "\n- {mark} {} ({:.1} s)",
            code(&it.name),
            it.took.as_secs_f32()
        );
        for problem in &it.problems {
            let _ = write!(text, "\n  - {}", code(problem));
        }
    }
    text + "\n"
}

fn section(folder: &Path, outcome: &Outcome) -> Result<String> {
    let list = |kind: &str, items: &[String]| {
        let items: String = items
            .iter()
            .map(|it| format!("<li>{}</li>", escape(it)))
            .collect();
        format!("<ul class={kind}>{items}</ul>")
    };
    let name = file_name(&outcome.name)?;
    let mut pictures = String::new();
    // A loop, not a map: each picture is a file and may fail.
    for shot in &outcome.shots {
        let changed = outcome.changed.get(&shot.name);
        for (what, bytes) in [
            ("before", changed.map(|it| &it.before)),
            ("now", Some(&shot.bytes)),
            (
                "different in red",
                changed.and_then(|it| it.marked.as_ref()),
            ),
        ] {
            let Some(bytes) = bytes else { continue };
            let file = format!(
                "{name}-{}-{}.{}",
                shot.name,
                &what[..3],
                shot.format.extension()
            );
            write_own(folder, &Path::new(REPORT).join(&file), bytes)?;
            let (file, shot) = (escape(&file), escape(&shot.name));
            let _ = write!(
                pictures,
                "<figure><a href=\"{file}\"><img loading=lazy src=\"{file}\" alt=\"{shot}, {what}\"></a><figcaption>{shot}, {what}</figcaption></figure>"
            );
        }
    }
    let (class, state) = if outcome.is_clean() {
        ("", "passed")
    } else {
        ("failed", "failed")
    };
    Ok(format!(
        "<section class=\"{class}\"><h2>{} <span class=state>{state}</span> <small>{:.1} s</small></h2>{}{}<div class=pictures>{pictures}</div></section>",
        escape(&outcome.name),
        outcome.took.as_secs_f32(),
        list("problems", &outcome.problems),
        list("notes", &outcome.notes),
    ))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_game_says_stays_text() {
        let folder = tempfile::tempdir().unwrap();
        let outcome = Outcome {
            name: "Start".to_owned(),
            problems: vec!["<script>x</script> `@all`\n::error::".to_owned()],
            ..Outcome::default()
        };
        let (file, text) = write(folder.path(), &[outcome]).unwrap();
        assert!(
            text.contains("\n  - `<script>x</script> '@all' ::error::`\n"),
            "{text}"
        );
        let page = fs::read_to_string(file).unwrap();
        assert!(page.contains("0 of 1 checks passed") && !page.contains("<script"));
    }
}
