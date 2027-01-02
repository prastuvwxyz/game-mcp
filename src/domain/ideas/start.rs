//! A game that runs from its first minute, made from a plan: the parts that play already are joined, and the others are
//! pages to be filled.
//!
//! In a trial small models were given the parts as loose files, and three of six threw them out: one file spoke of goats,
//! the other was a module. Whoever gets a game that runs changes it; whoever gets pieces writes his own.

use serde_json::Value;

use super::{Dealt, Way, ready};

const PAGE: &str = r#"<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>TITLE</title>
<style>
  html, body { margin: 0; height: 100%; background: #16181d; }
  body { display: grid; place-items: center; }
  canvas { display: block; width: min(100vw, 100vh * 390 / 700); touch-action: none; user-select: none; }
</style>
<canvas></canvas>
<script type="module" src="main.js"></script>
</html>
"#;

const OWN: &str = r#"// Yours to write. What is here only shows a page, and a tap ends it.
// The player: DOES.
// `much` is 0 to 4, from the part before: the more, the easier this one has to be.
// To decide: CHOICE.

export function make({ seed = 1, much = 1 } = {}) {
  return { dice: Math.abs(seed) % 2147483646 + 1, much, kept: 0, over: false, finger: true };
}

/** Chance that is the same for the same seed: never Math.random(). */
export const roll = it => { it.dice = it.dice * 48271 % 2147483647; return it.dice / 2147483647; };

/** 60 times a second. finger: { x, y } or null, on 390 by 700; held, pressed: Sets of KeyboardEvent.code. */
export function step(it, { finger, held, pressed }) {
  const isTouched = finger && !it.finger;                          // one that is still down from before does not count
  it.finger = Boolean(finger);
  if (isTouched || pressed.has('Enter') || pressed.has('Space')) it.over = true;
}

export function draw(it, pen) {
  pen.fillStyle = '#eee'; pen.font = '20px sans-serif'; pen.textAlign = 'center';
  pen.fillText('Not built yet', 195, 340);
}
"#;

/// The files of a new game beside those of the kit: name and text.
pub fn files(about: &str, dealt: &[Dealt]) -> Vec<(String, String)> {
    let parts: Vec<_> = dealt
        .iter()
        .enumerate()
        .filter_map(|(i, it)| Some((i + 1, it.part.as_str(), it.ways.first()?)))
        .collect();
    let own = parts.iter().filter(|(.., way)| way.copy.is_empty());
    let own = own.map(|(number, _, way)| {
        let text = OWN.replace("DOES", way.does.trim_end_matches('.'));
        let text = text.replace("CHOICE", way.choice.trim_end_matches('.'));
        (format!("own{number}.js"), text)
    });
    let title = if about.is_empty() {
        "A new game"
    } else {
        about
    };
    let pages = [
        (
            "index.html".to_owned(),
            PAGE.replace("TITLE", &escaped(title)),
        ),
        ("main.js".to_owned(), main(title, &parts)),
    ];
    pages.into_iter().chain(own).collect()
}

/// The list of its parts, which is what a story changes first.
fn main(title: &str, parts: &[(usize, &str, &Way)]) -> String {
    let module = |number: usize, way: &Way| {
        let file = way.copy.rsplit('/').next().unwrap_or_default();
        let name = file.trim_end_matches(".js");
        if name.is_empty() {
            format!("own{number}")
        } else {
            name.to_owned()
        }
    };
    let imports: String = parts
        .iter()
        .map(|(number, _, way)| module(*number, way))
        .map(|name| format!("import * as {name} from './{name}.js';\n"))
        .collect();
    let list: String = parts
        .iter()
        .map(|(number, name, way)| part(&module(*number, way), name, way))
        .collect();
    format!(
        "import {{ play }} from './play.js';\n{imports}\n// The game runs as it is: play it once. Then make it yours, part by part: the words here first, as no goat\n// belongs in a museum, then `draw` and `says` in each file.\nplay({{\n  title: {},\n  intro: 'Who are you here, and what is at stake today? One or two sentences.',\n  parts: [\n{list}  ],\n  // From the worst to the best.\n  ends: ['A day to forget.', 'It went as such days go.', 'They will talk of this day.'],\n}});\n",
        quoted(title)
    )
}

fn part(module: &str, name: &str, way: &Way) -> String {
    let (about, gets, make, won, full) = match ready::start(way.copy) {
        Some(it) => (it.about, it.gets, it.make.to_owned(), it.won, it.full),
        None => (
            way.does,
            "['Help from before', share => Math.round(4 * share)]",
            format!("(seed, much) => {module}.make({{ seed, much }})"),
            "it => it.kept",
            10,
        ),
    };
    let (name, about) = (quoted(name), quoted(about));
    format!(
        "    {{\n      name: {name},\n      about: {about},\n      rules: {module},\n      // What the part before it makes possible: name it so that the player sees why. More must help, never hinder.\n      gets: {gets},\n      make: {make},\n      won: {won}, full: {full},\n    }},\n"
    )
}

/// Text of JSON is text of JavaScript.
fn quoted(text: &str) -> String {
    Value::from(text).to_string()
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}

#[cfg(test)]
mod tests {
    use super::{super::*, *};

    fn game(about: &str, parts: &[&str]) -> Vec<(String, String)> {
        let wish = Wish {
            about: about.to_owned(),
            parts: parts.iter().map(|it| (*it).to_owned()).collect(),
            ..Wish::default()
        };
        files(about, &deal(&wish).unwrap())
    }

    #[test]
    fn a_part_that_is_not_there_yet_has_a_page_of_its_own() {
        let files = game(
            "a harbour",
            &["sell tickets", "cook soup", "pack", "xylophone"],
        );
        let names: Vec<_> = files.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["index.html", "main.js", "own4.js"]);
        let main = &files[1].1;
        for name in ["haggle", "dare", "stow", "own4"] {
            assert!(main.contains(&format!("import * as {name} from './{name}.js';")));
            assert!(main.contains(&format!("rules: {name},")), "{main}");
        }
        assert!(!files[2].1.contains("DOES") && !files[2].1.contains("CHOICE"));
    }

    #[test]
    fn words_of_a_stranger_stay_words() {
        let files = game(
            "</title><script>a()</script>",
            &["a\", b(), \"", "c\n d()", "e"],
        );
        assert!(!files[0].1.contains("<script>a()"));
        assert!(
            files[1].1.contains(r#"name: "a\", b(), \"","#),
            "{}",
            files[1].1
        );
        assert!(files[1].1.contains(r#"name: "c\n d()","#));
    }
}
