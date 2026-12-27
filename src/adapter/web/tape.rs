//! A recording of a person's play: what they did, in which step, and what the game was like every second.
//!
//! [`crate::serve`] hands the page the recorder and takes the tape; [`crate::web`] plays it back.

use std::{
    collections::HashSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::page::PAGE;
use crate::{
    adapter::files::{TAPES, own_folder},
    domain::script::check_size,
};

const VERSION: u32 = 1;
/// So much before a mark: people press late.
const BEFORE_MARK: u32 = 120;

#[derive(Debug, Clone, Deserialize)]
pub struct Tape {
    version: u32,
    /// The address without the server, with its query.
    pub path: String,
    pub seed: u32,
    pub width: u32,
    pub height: u32,
    pub touch: bool,
    /// How many steps were played.
    pub frames: u32,
    /// The steps in which the person marked a bug.
    marks: Vec<u32>,
    /// Step, kind, where, and what.
    events: Vec<(u32, String, String, Value)>,
    /// Step, and what the game was like: on the web only what changed, and what was gone.
    #[serde(default)]
    checks: Vec<(u32, Value, Value)>,
    #[serde(skip)]
    text: String,
}

impl Tape {
    /// Reads a tape, and finds the game it belongs to: the nearest folder above with an
    /// `index.html`, or the Unity project around it.
    pub fn open(file: &Path) -> Result<(Self, PathBuf)> {
        let text = fs::read_to_string(file)
            .with_context(|| format!("could not read the tape {}", file.display()))?;
        let tape = Self::parse(text).with_context(|| format!("{} is no tape", file.display()))?;
        let file = file.canonicalize()?;
        let game = file
            .ancestors()
            .skip(1)
            .find(|folder| {
                folder.join("index.html").is_file()
                    || folder.join("ProjectSettings/ProjectVersion.txt").is_file()
            })
            .context("no game around the tape: keep it in the game's folder, under tapes")?;
        Ok((tape, game.to_owned()))
    }

    fn parse(text: String) -> Result<Self> {
        let mut tape: Self = serde_json::from_str(&text)?;
        ensure!(
            tape.version == VERSION,
            "it has version {}, not {VERSION}; record it again",
            tape.version
        );
        ensure!(
            tape.path.starts_with('/')
                && !tape.path.starts_with("//")
                && !tape.path.contains(|c: char| c == '\\' || c.is_control()),
            "its address is not a path"
        );
        check_size(tape.width, tape.height)?;
        // A loop, not a map: each check may fail. `next_size` passes over a size that is no size.
        let mut from = 0;
        while let Some((i, _, (width, height))) = tape.next_size(from) {
            check_size(width, height)?;
            from = i + 1;
        }
        tape.text = text;
        Ok(tape)
    }

    pub(crate) fn events(&self) -> &[(u32, String, String, Value)] {
        &self.events
    }

    /// What the game was like after this step.
    pub(crate) fn check_at(&self, step: u32) -> Option<&Value> {
        let found = self.checks.binary_search_by_key(&step, |it| it.0).ok()?;
        Some(&self.checks[found].1)
    }

    /// For the page. JSON is JavaScript.
    pub(crate) fn json(&self) -> &str {
        &self.text
    }

    /// The step to stop at: the end, or shortly before the bug with this number, from 1.
    pub fn until(&self, mark: Option<usize>) -> Result<u32> {
        let Some(mark) = mark else {
            return Ok(self.frames);
        };
        let at = mark.checked_sub(1).and_then(|i| self.marks.get(i));
        Ok(at
            .with_context(|| format!("the tape has {} marked bugs", self.marks.len()))?
            .saturating_sub(BEFORE_MARK))
    }

    /// The first change of the window's size after this many steps: when, and to what.
    pub(crate) fn next_size(&self, after: usize) -> Option<(usize, u32, (u32, u32))> {
        self.events
            .iter()
            .enumerate()
            .skip(after)
            .filter(|(_, (_, kind, ..))| kind == "resize")
            .find_map(|(i, (step, _, _, size))| {
                let side = |name: &str| size[name].as_u64().and_then(|n| u32::try_from(n).ok());
                Some((i, *step, (side("width")?, side("height")?)))
            })
    }
}

type Done = Box<dyn Fn(&Path) -> String + Send + Sync>;

/// The recording side of the server.
pub struct Recorder {
    seed: u32,
    folder: PathBuf,
    /// The tapes made since the start; no other file is ever written over.
    made: Mutex<HashSet<PathBuf>>,
    /// Told about a tape that is complete; what it returns is shown to the person.
    done: Done,
}

impl Recorder {
    pub const SCRIPT: &str = "/__game-mcp/recorder.js";
    pub const TAPE: &str = "/__game-mcp/tape";
    pub const LARGEST: u64 = 64 * 1024 * 1024;

    pub fn new(
        game: &Path,
        seed: u32,
        done: impl Fn(&Path) -> String + Send + Sync + 'static,
    ) -> Result<Self> {
        Ok(Self {
            seed,
            folder: own_folder(game, TAPES)?,
            made: Mutex::default(),
            done: Box::new(done),
        })
    }

    pub(crate) fn script(&self) -> String {
        format!(
            "window.__gameMcpDrive = {}; window.__gameMcpRecord = true;\n{PAGE}",
            self.seed
        )
    }

    /// The page with the recorder in front of everything else.
    pub(crate) fn page(html: &str) -> String {
        let script = format!("<script src=\"{}\"></script>", Self::SCRIPT);
        let lower = html.to_ascii_lowercase();
        let at = lower
            .find("<!doctype")
            .and_then(|start| Some(start + lower[start..].find('>')? + 1))
            .unwrap_or(0);
        format!("{}{script}{}", &html[..at], &html[at..])
    }

    /// `query` is `name=<digits and dashes>`, and `&done` when the person has finished.
    pub(crate) fn save(&self, query: &str, body: String) -> Result<String> {
        let (name, done) = match query.strip_suffix("&done") {
            Some(name) => (name, true),
            None => (query, false),
        };
        let name = name.strip_prefix("name=").context("no name")?;
        ensure!(
            (1..=32).contains(&name.len()) && name.chars().all(|c| c.is_ascii_digit() || c == '-'),
            "a bad name"
        );
        Tape::parse(body.clone())?;
        let file = self.folder.join(format!("{name}.json"));
        {
            let mut made = self.made.lock().unwrap_or_else(PoisonError::into_inner);
            ensure!(
                made.contains(&file) || fs::symlink_metadata(&file).is_err(),
                "{} is there already",
                file.display()
            );
            fs::create_dir_all(&self.folder)?;
            write_private(&file, &body)?;
            made.insert(file.clone());
        }
        Ok(if done {
            (self.done)(&file)
        } else {
            String::new()
        })
    }
}

/// For this user only: a tape holds what the game saved in the browser.
fn write_private(file: &Path, text: &str) -> Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(file)?.write_all(text.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAPE: &str = r#"{"version":1,"path":"/?seed=1","seed":1,"width":800,"height":600,"touch":false,"saves":[],
        "frames":900,"marks":[60,500],"checks":[],"events":[[3,"keydown","document",{}],[7,"resize","window",{"width":400,"height":300}]]}"#;

    #[test]
    fn stops_before_a_mark_or_at_the_end() {
        let tape = Tape::parse(TAPE.to_owned()).unwrap();
        assert_eq!(tape.until(None).unwrap(), 900);
        assert_eq!(tape.until(Some(1)).unwrap(), 0);
        assert_eq!(tape.until(Some(2)).unwrap(), 380);
        assert!(tape.until(Some(0)).is_err() && tape.until(Some(3)).is_err());
        assert_eq!(tape.next_size(0), Some((1, 7, (400, 300))));
        assert_eq!(tape.next_size(2), None);
    }

    #[test]
    fn refuses_what_is_no_tape() {
        for (from, to) in [
            ("\"version\":1", "\"version\":2"),
            ("/?seed=1", "//example.com/"),
            ("/?seed=1", "https://example.com/"),
            ("/?seed=1", r"/\\example.com/"),
            ("/?seed=1", r"/\t/example.com/"),
            ("\"width\":800", "\"width\":99999"),
            ("\"width\":400", "\"width\":99999"),
        ] {
            assert!(Tape::parse(TAPE.replace(from, to)).is_err(), "{to}");
        }
    }

    #[test]
    fn the_recorder_comes_first_and_the_doctype_stays() {
        let page = Recorder::page("<!DOCTYPE html>\n<html><script>game()</script>");
        assert!(page.starts_with("<!DOCTYPE html><script src="));
        assert!(Recorder::page("<p>é").ends_with("</script><p>é"));
    }

    #[test]
    fn saves_only_its_own_tapes() {
        let game = tempfile::tempdir().unwrap();
        let recorder = Recorder::new(game.path(), 1, |_| "played".to_owned()).unwrap();
        let save = |query: &str| recorder.save(query, TAPE.to_owned());
        assert_eq!(save("name=2026-1").unwrap(), "");
        assert_eq!(save("name=2026-1&done").unwrap(), "played");
        for bad in ["name=../x", "name=", "2026", "name=a", "name=1&x"] {
            assert!(save(bad).is_err(), "{bad} should be refused");
        }
        fs::write(game.path().join("tapes/7.json"), "mine").unwrap();
        assert!(save("name=7").is_err());
        assert!(recorder.save("name=8", "{}".to_owned()).is_err());
    }
}
