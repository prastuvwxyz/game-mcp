//! Plays in Unity what a person recorded there, and says where the game is not as it was.

use std::{
    cell::{Cell, RefCell},
    fmt::Write as _,
    path::{Path, PathBuf},
};

use anyhow::{Result, ensure};
use serde_json::{Value, json};

use super::UnityGame;
use crate::{adapter::web::tape::Tape, domain::report::clip};

/// Steps in one call into the Editor.
const STEPS_PER_CALL: u32 = 600;
/// Acts of the person in one call: each is a line of code to compile.
const ACTS_PER_CALL: usize = 200;

pub(super) struct Playing {
    tape: Tape,
    played: Cell<u32>,
    compared: Cell<usize>,
    different: RefCell<Option<String>>,
}

impl UnityGame {
    /// Opens the project a tape belongs to, as it was when the recording began.
    pub fn open_tape(file: &Path, options: &crate::port::OpenOptions) -> Result<Self> {
        let (tape, project) = Tape::open(file)?;
        let options = crate::port::OpenOptions {
            seed: tape.seed,
            ..options.clone()
        };
        let mut game = Self::open(&project, &options)?;
        ensure!(
            !game.frames,
            "a tape needs a game with a GameHook (guide: hook)"
        );
        // A tap is a place on the screen.
        let size = (i64::from(tape.width), i64::from(tape.height));
        let now = game.size()?;
        if now != size {
            game.size_before.set(Some(now));
            game.resize(size.0, size.1)?;
        }
        // Loops, not maps: each call may fail.
        for some in tape.events().chunks(ACTS_PER_CALL) {
            // They become code, and a tape may come from a stranger.
            let plain = |text: &str| text.chars().all(|c| c.is_ascii_alphanumeric());
            ensure!(
                some.iter()
                    .all(|(_, kind, code, _)| plain(kind) && plain(code)),
                "the tape is not one of Unity"
            );
            let mut calls = String::new();
            for (step, kind, code, at) in some {
                let place = |i: usize| at[i].as_f64().unwrap_or_default();
                // Text into a String does not fail. JSON and C# write text the same way.
                let _ = write!(
                    calls,
                    "GameMcp.Tape.Add({step}, {}, {}, {}f, {}f); ",
                    json!(kind),
                    json!(code),
                    place(0),
                    place(1)
                );
            }
            game.eval(&calls)?;
        }
        game.tape = Some(Playing {
            tape,
            played: Cell::new(0),
            compared: Cell::new(0),
            different: RefCell::default(),
        });
        Ok(game)
    }

    /// Plays the tape for so many steps more.
    pub(super) fn play_tape(&self, playing: &Playing, steps: u32) -> Result<()> {
        let mut left = steps;
        while left > 0 {
            let now = left.min(STEPS_PER_CALL);
            let seen = self.eval(&format!(
                "GameMcp.Tape.Step(GameMcp.GameHook.Current, {now}); return GameMcp.Tape.Take();"
            ))?;
            let seen: Vec<(u32, Value)> = serde_json::from_str(seen.as_str().unwrap_or("[]"))?;
            for (step, state) in seen {
                playing.compare(step, &state);
            }
            playing.played.set(playing.played.get() + now);
            left -= now;
        }
        Ok(())
    }
}

impl Playing {
    /// To the end, or shortly before the bug with this number.
    pub(super) fn left(&self, mark: Option<usize>) -> Result<u32> {
        Ok(self.tape.until(mark)?.saturating_sub(self.played.get()))
    }

    fn compare(&self, step: u32, state: &Value) {
        let Some(then) = self.tape.check_at(step) else {
            return;
        };
        self.compared.set(self.compared.get() + 1);
        let mut different = self.different.borrow_mut();
        if different.is_none()
            && let Some(what) = difference(then, state, "")
        {
            *different = Some(clip(&format!(
                "at step {step} ({:.1} s): {what}",
                f64::from(step) / 60.0
            )));
        }
    }

    /// What is not as it was on the tape.
    pub(super) fn differs(&self) -> Option<String> {
        if let Some(what) = &*self.different.borrow() {
            return Some(format!("not as on the tape {what}"));
        }
        (self.compared.get() == 0).then(|| {
            "nothing could be compared with the tape: fewer than 60 steps were played".to_owned()
        })
    }
}

/// The first value that is another one.
fn difference(then: &Value, now: &Value, path: &str) -> Option<String> {
    let inside = |name: &str| match path {
        "" | "state" => name.to_owned(),
        _ => format!("{path}.{name}"),
    };
    match (then, now) {
        (Value::Object(a), Value::Object(b)) => {
            let names = a
                .keys()
                .chain(b.keys().filter(|name| !a.contains_key(*name)));
            names
                .into_iter()
                .find_map(|name| difference(&then[name], &now[name], &inside(name)))
        }
        (Value::Array(a), Value::Array(b)) if a.len() != b.len() => Some(format!(
            "{path} has {} items, on the tape {}",
            b.len(),
            a.len()
        )),
        (Value::Array(a), Value::Array(b)) => a
            .iter()
            .zip(b)
            .enumerate()
            .find_map(|(i, (a, b))| difference(a, b, &inside(&i.to_string()))),
        (Value::Number(a), Value::Number(b))
            if (a.as_f64().unwrap_or(0.0) - b.as_f64().unwrap_or(0.0)).abs() <= 1e-3 =>
        {
            None
        }
        _ if then == now => None,
        _ => Some(format!("{path} is {now}, on the tape {then}")),
    }
}

/// The Unity project a file lies in.
pub fn project_of(file: &Path) -> Option<PathBuf> {
    let file = file.canonicalize().ok()?;
    file.ancestors()
        .skip(1)
        .find(|it| it.join("ProjectSettings/ProjectVersion.txt").is_file())
        .map(Path::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_difference_is_named() {
        let then =
            json!({ "scene": "play", "state": { "hero": { "x": 1.0, "hp": 3 }, "foes": [1, 2] } });
        let with = |path: &str, value: Value| {
            let mut now = then.clone();
            *now.pointer_mut(path).unwrap() = value;
            difference(&then, &now, "")
        };
        assert_eq!(with("/state/hero/x", json!(1.0001)), None);
        assert_eq!(
            with("/state/hero/hp", json!(2)).unwrap(),
            "hero.hp is 2, on the tape 3"
        );
        assert_eq!(
            with("/state/foes", json!([1])).unwrap(),
            "foes has 1 items, on the tape 2"
        );
        assert_eq!(
            with("/scene", json!("over")).unwrap(),
            "scene is \"over\", on the tape \"play\""
        );
    }
}
