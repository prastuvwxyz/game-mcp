//! What is wrong with a game, told from what happened to somebody who does not know it.

mod again;
mod choice;
mod ends;
mod links;
mod words;

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

pub use self::{
    again::{chance, quickest},
    ends::{End, dead_ends, ends},
    links::{activities, unlinked},
};
use super::{
    ending,
    ideas::worn_out,
    monkey::{Hands, Moment, Walked},
    report::Report,
};

/// What games call the number that a player wants more of.
const SCORES: [&str; 8] = [
    "score", "coins", "money", "points", "gold", "cash", "profit", "stars",
];
/// Keys are pressed at a computer, fingers touch a phone.
const COMPUTER: (u32, u32) = (1280, 720);
const PHONE: (u32, u32) = (390, 844);

#[derive(Debug, Serialize)]
pub struct Checked {
    /// Almost surely mistakes.
    pub problems: Vec<String>,
    /// What a person has to judge.
    pub notes: Vec<String>,
    /// Where the player chooses, and the command that tells whether it matters.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    /// What no check can tell. A clean one says that a game runs, not that it is good.
    pub not_checked: Vec<String>,
    /// The scenes each of them came to.
    pub scenes: BTreeMap<Hands, BTreeSet<String>>,
}

/// One game somebody played who does not know it, and what came of it.
pub struct Run {
    pub seed: u32,
    pub report: Report,
    pub walked: Walked,
}

/// `win` is the scene of a won game, when it is not called so.
pub fn judge(runs: &[Run], win: Option<&str>) -> Checked {
    let mut scenes: BTreeMap<Hands, BTreeSet<String>> = BTreeMap::new();
    for run in runs {
        let of_hands = scenes.entry(run.walked.hands).or_default();
        of_hands.extend(run.walked.scenes.iter().cloned());
    }
    let (mut problems, mut notes) = (broken(runs), worn(runs));
    notes.extend(words::cut_off(runs));
    let start = runs.iter().find_map(|run| run.walked.scenes.first());
    let Some(start) = start else {
        notes.push(
            "the game has no hook, so scenes cannot be told apart: add window.game (guide: hook)"
                .to_owned(),
        );
        return Checked {
            problems,
            notes,
            choices: Vec::new(),
            not_checked: not_checked(runs),
            scenes,
        };
    };
    let empty = BTreeSet::new();
    let of = |hands| scenes.get(&hands).unwrap_or(&empty);
    let (keys, fingers) = (of(Hands::Keys), of(Hands::Fingers));
    match (keys.len() > 1, fingers.len() > 1) {
        (false, false) => notes.push(format!(
            "neither keys nor fingers left `{start}`: right for a game of one scene, else it cannot be started"
        )),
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
        idle(&nobody.walked, win, &mut problems, &mut notes);
    }
    Checked {
        problems,
        notes,
        choices: choice::choices(runs),
        not_checked: not_checked(runs),
        scenes,
    }
}

/// Questions with the names of the activities in them: in a trial general advice was left aside.
fn not_checked(runs: &[Run]) -> Vec<String> {
    let (_, activities) = links::activities(runs).unwrap_or((Hands::Fingers, Vec::new()));
    let each = activities.iter().map(|it| {
        format!(
            "{it:?}: would two good players ever do different things here, and is the answer nowhere written on the screen? If not, it is work and no play: change it"
        )
    });
    let all = [
        "what does somebody miss who leaves an activity at once, or does nothing in it? If the end is as good, it is not worth playing",
        "is the second day another one than the first, not only in its numbers? Play twice",
        "can everything be seen? game-mcp play <folder> --touch --width 390 --height 844 press:Enter step:60 shot:first, then look at the picture; the same for each activity",
        "does skill pay? Write a bot that plays well and compare it with doing nothing (guide: bot, balance)",
    ];
    each.chain(all.map(str::to_owned)).collect()
}

/// A game that was played once more, to answer a question, and did not get to its end.
pub fn failed(error: &str) -> String {
    format!("played once more, the game failed: {error}")
}

/// A game that hung and had to be left.
pub fn hung(hands: Hands, seed: u32, steps: u32, error: &str) -> String {
    format!(
        "the game gave no answer any more, most often an endless loop: {error}. {}",
        command(hands, seed, steps)
    )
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
            .map(|it| (format!("{}{stopped}", without_port(it)), broke.as_ref()));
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

/// Each run has a port of its own, which would make one error many.
fn without_port(error: &str) -> String {
    const HERE: &str = "http://127.0.0.1:";
    let Some((before, rest)) = error.split_once(HERE) else {
        return error.to_owned();
    };
    let path = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    format!("{before}{}", without_port(path))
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
    let (word, (width, height)) = called(hands);
    format!(
        "Again: game-mcp play <folder> --own-loop --seed {seed} --width {width} --height {height} monkey:{word}:{steps}"
    )
}

/// In a script, and on which screen.
pub fn called(hands: Hands) -> (&'static str, (u32, u32)) {
    match hands {
        Hands::Keys => ("keys", COMPUTER),
        Hands::Fingers => ("fingers", PHONE),
        Hands::Nobody => ("nobody", PHONE),
    }
}

/// What the game says to somebody who only started it.
fn idle(walked: &Walked, win: Option<&str>, problems: &mut Vec<String>, notes: &mut Vec<String>) {
    // Who never came to an end has not been told anything yet.
    let Some(end) = walked.scenes.last().filter(|_| walked.ended) else {
        return;
    };
    let said = walked.said.join(" / ");
    if ending::is_won(end, win) {
        problems.push(format!("whoever does nothing wins: `{end}`, {said:?}"));
    } else if !ending::is_lost(end) {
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
    use crate::domain::monkey::Look;

    pub fn run(hands: Hands, scenes: &[&str], error: Option<&str>) -> Run {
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
                asked_seed: false,
                looks: Vec::new(),
                entries: Vec::new(),
                cut: BTreeMap::new(),
            },
        }
    }

    /// Two games of 30 looks each; a shopper comes by `luck`.
    pub fn walked(luck: [usize; 2], asked_seed: bool) -> Walked {
        let look = |game: usize, i: usize| Look {
            step: i as u32 * 30,
            scene: Some("play".to_owned()),
            heading: "Shop".to_owned(),
            says: format!("Shop {}", i * luck[game - 1]),
            touched: None,
            state: (i * luck[game - 1]) as u32,
            picture: 0,
            game,
        };
        Walked {
            asked_seed,
            looks: (1..=2)
                .flat_map(|game| (0..30).map(move |i| look(game, i)))
                .collect(),
            ..run(Hands::Keys, &["title", "play"], None).walked
        }
    }

    fn judged(runs: &[Run]) -> Checked {
        judge(runs, None)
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
    fn a_file_that_is_missing_in_every_run_is_one_problem() {
        let missing = |port: &str| {
            let error = format!("failed to load http://127.0.0.1:{port}/main.js");
            run(Hands::Keys, &["title", "play"], Some(&error))
        };
        let checked = judged(&[missing("5001"), missing("5002")]);
        let missing: Vec<_> = checked
            .problems
            .iter()
            .filter(|it| it.contains("failed to load /main.js"))
            .collect();
        assert_eq!(missing.len(), 1, "{checked:?}");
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
