//! Finds by itself where a game breaks: no bot and no script needed.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use serde::Serialize;

use super::sweep::play_all;
use crate::{
    domain::{
        ideas::worn_out,
        monkey::{Hands, Moment, Walked},
        report::Report,
        script::{Action, MAX_STEPS},
    },
    port::{Game, OpenOptions},
};

/// Keys are pressed at a computer, fingers touch a phone.
const COMPUTER: (u32, u32) = (1280, 720);
const PHONE: (u32, u32) = (390, 844);
/// Whoever does nothing plays so much longer, to see the end.
const WAITS: u32 = 4;
/// What a won game calls its last scene.
const WON: [&str; 4] = ["won", "win", "victory", "youwin"];
/// And a lost one: right for whoever did nothing.
const LOST: [&str; 5] = ["lost", "lose", "over", "gameover", "dead"];

/// How long and how often to try.
#[derive(Debug, Clone)]
pub struct Try {
    pub steps: u32,
    pub seeds: u32,
    /// The scene of a won game, when it is not called so.
    pub win: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Checked {
    /// Almost surely mistakes.
    pub problems: Vec<String>,
    /// What a person has to judge.
    pub notes: Vec<String>,
    /// The scenes each of them came to.
    pub scenes: BTreeMap<Hands, BTreeSet<String>>,
}

struct Run {
    seed: u32,
    report: Report,
    walked: Walked,
}

pub fn check(
    open: impl Fn(&OpenOptions) -> Result<Box<dyn Game>> + Sync,
    at_once: usize,
    options: &OpenOptions,
    how: &Try,
) -> Result<Checked> {
    let (mut runs, mut stuck) = (Vec::new(), Vec::new());
    // Loops, not maps: a game that cannot be opened ends them.
    for (hands, (width, height), seeds, steps) in [
        (Hands::Keys, COMPUTER, how.seeds, how.steps),
        (Hands::Fingers, PHONE, how.seeds, how.steps),
        (Hands::Nobody, PHONE, 1, MAX_STEPS.min(how.steps * WAITS)),
    ] {
        let options = OpenOptions {
            own_loop: true,
            touch: hands != Hands::Keys,
            width,
            height,
            ..options.clone()
        };
        let actions = [Action::Monkey { hands, steps }];
        for (seed, report) in play_all(&open, at_once, &actions, &options, seeds)? {
            // One that hangs is a finding, not the end of the check.
            let mut report = match report {
                Ok(report) => report,
                Err(error) => {
                    stuck.push((hands, seed, error));
                    continue;
                }
            };
            if let Some(walked) = report.monkey.take() {
                runs.push(Run {
                    seed,
                    report,
                    walked,
                });
            }
        }
    }
    if runs.is_empty()
        && let Some((_, _, error)) = stuck.pop()
    {
        return Err(error);
    }
    let mut checked = judge(&runs, how);
    checked
        .problems
        .extend(stuck.iter().map(|(hands, seed, error)| {
            format!(
                "the game gave no answer any more, most often an endless loop: {error:#}. {}",
                command(*hands, *seed, how.steps)
            )
        }));
    Ok(checked)
}

fn judge(runs: &[Run], how: &Try) -> Checked {
    let mut scenes: BTreeMap<Hands, BTreeSet<String>> = BTreeMap::new();
    for run in runs {
        let of_hands = scenes.entry(run.walked.hands).or_default();
        of_hands.extend(run.walked.scenes.iter().cloned());
    }
    let (mut problems, mut notes) = (broken(runs), worn(runs));
    let start = runs.iter().find_map(|run| run.walked.scenes.first());
    let Some(start) = start else {
        notes.push(
            "the game has no hook, so scenes cannot be told apart: add window.game (guide: hook)"
                .to_owned(),
        );
        return Checked {
            problems,
            notes,
            scenes,
        };
    };
    let empty = BTreeSet::new();
    let of = |hands| scenes.get(&hands).unwrap_or(&empty);
    let (keys, fingers) = (of(Hands::Keys), of(Hands::Fingers));
    match (keys.len() > 1, fingers.len() > 1) {
        (false, false) => problems.push(format!("neither keys nor fingers got past `{start}`")),
        (true, false) => problems.push(format!(
            "a finger never got past `{start}`, keys did: it cannot be played on a phone"
        )),
        (false, true) => problems.push(format!("keys never got past `{start}`, a finger did")),
        (true, true) => {
            for (one, other, missing) in [
                ("keys", "a finger", keys - fingers),
                ("a finger", "keys", fingers - keys),
            ] {
                if !missing.is_empty() {
                    notes.push(format!(
                        "only {one} got to {}: can {other} do everything that leads there? Or it was luck: more --seconds",
                        named(&missing)
                    ));
                }
            }
        }
    }
    if let Some(nobody) = runs.iter().find(|run| run.walked.hands == Hands::Nobody) {
        idle(&nobody.walked, how, &mut problems, &mut notes);
    }
    Checked {
        problems,
        notes,
        scenes,
    }
}

/// What everybody makes first, known by the words on the screen.
fn worn(runs: &[Run]) -> Vec<String> {
    let all: BTreeSet<&String> = runs.iter().flat_map(|run| &run.walked.read).collect();
    // One line at a time, so no sign is put together from two of them.
    let mut found: BTreeMap<&str, (&String, String)> = BTreeMap::new();
    for line in all {
        for worn in worn_out(line) {
            let instead = worn.instead.join("\n  - ");
            found.entry(worn.what).or_insert((line, instead));
        }
    }
    let told = |(what, (line, instead)): (&str, (&String, String))| {
        format!(
            "the screen says {line:?}: \"{what}\" is what everybody makes first, and players are tired of it. Other words do not help. Change what the player does, for example:\n  - {instead}"
        )
    };
    found.into_iter().map(told).collect()
}

/// Each error once, with the first run that shows it.
fn broken(runs: &[Run]) -> Vec<String> {
    let mut found: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for run in runs {
        let Walked { broke, froze, .. } = &run.walked;
        let stopped = if froze.is_some() {
            ", and the game stands still from then on"
        } else {
            ""
        };
        let errors = run
            .report
            .errors
            .iter()
            .map(|it| (format!("{it}{stopped}"), broke.as_ref()));
        let numbers = run
            .report
            .nonfinite
            .iter()
            .map(|it| (format!("{it} is a broken number (NaN or endless)"), None));
        let frozen = froze.iter().filter(|_| run.report.errors.is_empty());
        let frozen = frozen.map(|at| {
            (
                "the game stands still: it asks for no more frames".to_owned(),
                Some(at),
            )
        });
        for (what, at) in errors.chain(numbers).chain(frozen) {
            let entry = found.entry(what).or_insert_with(|| (0, again(run, at)));
            entry.0 += 1;
        }
    }
    let told = |(what, (count, again)): (String, (usize, String))| {
        format!("{what} (in {count} of {} games). {again}", runs.len())
    };
    found.into_iter().map(told).collect()
}

/// Where it was, and how to see it again.
fn again(run: &Run, at: Option<&Moment>) -> String {
    let steps = at.map_or(run.walked.steps, |at| at.step).max(1);
    let scene = at.and_then(|at| at.scene.as_ref());
    format!(
        "{}{} shot:broken",
        scene.map_or_else(String::new, |scene| format!("In `{scene}`. ")),
        command(run.walked.hands, run.seed, steps)
    )
}

fn command(hands: Hands, seed: u32, steps: u32) -> String {
    let (word, (width, height)) = match hands {
        Hands::Keys => ("keys", COMPUTER),
        Hands::Fingers => ("fingers", PHONE),
        Hands::Nobody => ("nobody", PHONE),
    };
    format!(
        "Again: game-mcp play <folder> --own-loop --seed {seed} --width {width} --height {height} monkey:{word}:{steps}"
    )
}

/// What the game says to somebody who only started it.
fn idle(walked: &Walked, how: &Try, problems: &mut Vec<String>, notes: &mut Vec<String>) {
    // Who never came to an end has not been told anything yet.
    let Some(end) = walked.scenes.last().filter(|_| walked.ended) else {
        return;
    };
    let is_won = how.win.as_ref().map_or_else(
        || WON.contains(&end.to_lowercase().as_str()),
        |win| win == end,
    );
    let said = walked.said.join(" / ");
    if is_won {
        problems.push(format!("whoever does nothing wins: `{end}`, {said:?}"));
    } else if !LOST.contains(&end.to_lowercase().as_str()) {
        notes.push(format!(
            "whoever does nothing ends in `{end}` and reads {said:?}. Is that right for somebody who did nothing?"
        ));
    }
}

fn named(scenes: &BTreeSet<String>) -> String {
    let all: Vec<_> = scenes.iter().map(|it| format!("`{it}`")).collect();
    all.join(", ")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn run(hands: Hands, scenes: &[&str], error: Option<&str>) -> Run {
        let errors: Vec<_> = error.into_iter().collect();
        let page = json!({ "scene": "play", "state": {}, "nonfinite": [], "errors": errors });
        let moment = error.map(|_| Moment {
            step: 640,
            scene: scenes.last().map(|it| (*it).to_owned()),
        });
        Run {
            seed: 3,
            report: Report::parse(&page.to_string()).unwrap(),
            walked: Walked {
                hands,
                steps: 5400,
                scenes: scenes.iter().map(|it| (*it).to_owned()).collect(),
                broke: moment.clone(),
                froze: moment,
                said: vec!["No ship was lost".to_owned()],
                ended: true,
                read: BTreeSet::new(),
            },
        }
    }

    fn judged(runs: &[Run]) -> Checked {
        let how = Try {
            steps: 5400,
            seeds: 1,
            win: None,
        };
        judge(runs, &how)
    }

    #[test]
    fn a_crash_is_told_once_with_the_way_to_see_it_again() {
        let crash = || run(Hands::Keys, &["title", "price"], Some("no kind"));
        let checked = judged(&[
            crash(),
            crash(),
            run(Hands::Fingers, &["title", "price"], None),
        ]);
        assert_eq!(checked.problems.len(), 1, "{checked:?}");
        let told = &checked.problems[0];
        for part in [
            "no kind, and the game stands still",
            "in 2 of 3 games",
            "In `price`",
            "--own-loop --seed 3",
            "monkey:keys:640",
        ] {
            assert!(told.contains(part), "{part} is missing: {told}");
        }
    }

    #[test]
    fn a_phone_that_cannot_start_is_a_problem_and_a_missing_scene_a_note() {
        let keys = || run(Hands::Keys, &["title", "play", "won"], None);
        let stuck = judged(&[keys(), run(Hands::Fingers, &["title"], None)]);
        assert!(stuck.problems[0].starts_with("a finger never got past `title`"));
        let near = judged(&[keys(), run(Hands::Fingers, &["title", "play"], None)]);
        assert_eq!(near.problems, [""; 0]);
        assert!(near.notes[0].starts_with("only keys got to `won`"));
    }

    #[test]
    fn a_worn_out_way_of_playing_is_told_once_with_something_to_build() {
        let mut runs = [
            run(Hands::Keys, &["title", "grill"], None),
            run(Hands::Fingers, &["title", "grill"], None),
        ];
        for run in &mut runs {
            let words = ["Tap in the green band", "Coins 3"].map(str::to_owned);
            run.walked.read.extend(words);
        }
        let checked = judged(&runs);
        assert_eq!(
            (checked.problems.len(), checked.notes.len()),
            (0, 1),
            "{checked:?}"
        );
        assert!(checked.notes[0].starts_with("the screen says \"Tap in the green band\""));
        assert_eq!(checked.notes[0].matches("\n  - ").count(), 3);
    }

    #[test]
    fn whoever_does_nothing_may_lose_but_not_win() {
        let end = |scene: &str| {
            let play = ["title", "play", scene];
            judged(&[
                run(Hands::Keys, &play, None),
                run(Hands::Fingers, &play, None),
                run(Hands::Nobody, &play, None),
            ])
        };
        assert!(end("won").problems[0].starts_with("whoever does nothing wins"));
        assert!(end("dawn").notes[0].contains("No ship was lost"));
        let lost = end("lost");
        assert!(
            lost.problems.is_empty() && lost.notes.is_empty(),
            "{lost:?}"
        );
    }
}
