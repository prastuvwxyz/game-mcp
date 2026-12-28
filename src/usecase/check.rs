//! Finds by itself where a game breaks: no bot and no script needed.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

use anyhow::{Result, ensure};
use serde::Serialize;

use super::sweep::{MAX_SEEDS, play_each};
use crate::{
    domain::{
        ideas::worn_out,
        monkey::{Habit, Hands, Look, Moment, Walked},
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
/// Fifteen seconds in which nothing helps are felt.
const LONG_WAIT: u32 = 900;
/// How often the end of one activity is tried, and of how many.
const TRIES: usize = 2;
const MOST_ENDS: usize = 8;
/// Less seen of a game says nothing about chance.
const ENOUGH_LOOKS: usize = 20;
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
    ensure!(
        (1..=MAX_SEEDS).contains(&how.seeds),
        "seeds must be 1 to {MAX_SEEDS}"
    );
    let play = |walks: &[Walk]| {
        let games: Vec<_> = walks.iter().map(|walk| walk.game(options)).collect();
        play_each(&open, at_once, &games)
    };
    let long = MAX_STEPS.min(how.steps * WAITS);
    let free = |hands, i, steps| Walk {
        hands,
        seed: options.seed.wrapping_add(i),
        steps,
        habit: Habit::Free,
    };
    let walks: Vec<Walk> = [Hands::Keys, Hands::Fingers]
        .into_iter()
        .flat_map(|hands| (0..how.seeds).map(move |i| free(hands, i, how.steps)))
        .chain([free(Hands::Nobody, 0, long)])
        .collect();
    let (mut runs, mut stuck) = (Vec::new(), Vec::new());
    // A loop, not a map: it fills two lists.
    for (walk, report) in walks.iter().zip(play(&walks)) {
        // One that hangs is a finding, not the end of the check.
        match report {
            Ok(mut report) => {
                if let Some(walked) = report.monkey.take() {
                    runs.push(Run {
                        seed: walk.seed,
                        report,
                        walked,
                    });
                }
            }
            Err(error) => stuck.push((walk.hands, walk.seed, error)),
        }
    }
    if runs.is_empty()
        && let Some((_, _, error)) = stuck.pop()
    {
        return Err(error);
    }
    let mut checked = judge(&runs, how);
    // The same presses at two times of the day, and again in the game after the end.
    let mut again: Vec<Walk> = quickest(&runs)
        .map(|run| {
            // Time for two games and a bit; where nobody came to a second one, waiting longer is no use.
            let second = run.walked.game(2).next();
            let steps = second.map_or(how.steps, |look| (look.step * 5 / 2).min(long));
            [0, 1].map(|i| Walk {
                habit: Habit::SameEachGame(run.seed),
                ..free(run.walked.hands, i, steps)
            })
        })
        .into_iter()
        .flatten()
        .collect();
    let starts = again.len();
    // And the end of each activity without what was pressed in it: is it the same without?
    let ends = ends(&runs);
    again.extend(ends.iter().map(|(run, from, to)| Walk {
        hands: run.walked.hands,
        seed: run.seed,
        steps: to.step,
        habit: Habit::RestsFrom(from.step),
    }));
    let mut walked: Vec<Option<Walked>> = play(&again)
        .into_iter()
        .map(|report| report.ok()?.monkey)
        .collect();
    let rested = walked.split_off(starts);
    if let [Some(one), Some(other)] = walked.as_slice() {
        checked.notes.extend(chance(one, other));
    }
    let tried: Vec<_> = ends
        .iter()
        .zip(rested)
        .filter_map(|((run, _, to), rested)| {
            let is_same = rested?.looks.last() == Some(*to);
            Some((run.walked.hands, *to, is_same))
        })
        .collect();
    checked.notes.extend(dead_ends(&tried));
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

/// One game for a monkey to play.
struct Walk {
    hands: Hands,
    seed: u32,
    steps: u32,
    habit: Habit,
}

impl Walk {
    fn game(&self, options: &OpenOptions) -> (OpenOptions, Vec<Action>) {
        let (_, (width, height)) = called(self.hands);
        let options = OpenOptions {
            seed: self.seed,
            own_loop: true,
            // No picture is compared, and a 3D game drawn without a card takes minutes.
            gpu: true,
            touch: self.hands != Hands::Keys,
            width,
            height,
            ..options.clone()
        };
        let monkey = Action::Monkey {
            hands: self.hands,
            steps: self.steps,
            habit: self.habit,
        };
        (options, vec![monkey])
    }
}

/// In a script, and on which screen.
fn called(hands: Hands) -> (&'static str, (u32, u32)) {
    match hands {
        Hands::Keys => ("keys", COMPUTER),
        Hands::Fingers => ("fingers", PHONE),
        Hands::Nobody => ("nobody", PHONE),
    }
}

/// The last seconds of the first stays in each activity, for keys and for fingers.
fn ends(runs: &[Run]) -> Vec<(&Run, &Look, &Look)> {
    let pressed = runs.iter().filter(|run| run.walked.hands != Hands::Nobody);
    let mut all: Vec<_> = pressed
        .flat_map(|run| {
            let ends = run.walked.ends(LONG_WAIT);
            ends.map(move |(from, to)| (run, from, to))
        })
        .collect();
    // Each is played again from the start, so the early ones are quick.
    all.sort_by_key(|(_, _, to)| to.step);
    let mut of: BTreeMap<(Hands, String), Vec<_>> = BTreeMap::new();
    // A loop, not a map: it fills several lists.
    for end in all {
        let known = of.entry((end.0.walked.hands, activity(end.2))).or_default();
        if known.len() < TRIES {
            known.push(end);
        }
    }
    of.into_values().take(MOST_ENDS).flatten().collect()
}

/// Often several activities share one scene, so its heading counts too.
fn activity(look: &Look) -> String {
    format!(
        "{}: {}",
        look.scene.as_deref().unwrap_or_default(),
        look.heading
    )
}

/// The activities whose end was the same without a press, each time it was tried.
fn dead_ends(tried: &[(Hands, &Look, bool)]) -> Vec<String> {
    let mut of: BTreeMap<(Hands, String), (&Look, bool)> = BTreeMap::new();
    for (hands, to, is_same) in tried {
        let all = of.entry((*hands, activity(to))).or_insert((to, true));
        all.1 &= is_same;
    }
    of.into_iter()
        .filter(|(_, (_, is_same))| *is_same)
        .map(|((hands, _), (to, _))| waited(hands, to))
        .collect()
}

fn waited(hands: Hands, to: &Look) -> String {
    let who = match hands {
        Hands::Fingers => "a finger",
        _ => "keys",
    };
    let says: String = to.says.chars().take(100).collect();
    format!(
        "in `{}` {who} changed nothing in the last {} seconds, only time ran on. It read {says:?}. Either nothing was left to do: end it then. Or {who} cannot play it: which press would have helped, and does the screen name it?",
        to.scene.as_deref().unwrap_or("the game"),
        LONG_WAIT / 60
    )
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
        idle(&nobody.walked, how, &mut problems, &mut notes);
    }
    Checked {
        problems,
        notes,
        scenes,
    }
}

/// Who was the first to begin a second game; if nobody did, who saw most.
fn quickest(runs: &[Run]) -> Option<&Run> {
    runs.iter().min_by_key(|run| {
        let again = run.walked.game(2).next();
        let began = again.map_or(u32::MAX, |look| look.step);
        (began, Reverse(run.walked.scenes.len()))
    })
}

/// Is it another game the next time? Both were played with the same presses, at another time of the day.
fn chance(one: &Walked, other: &Walked) -> Option<String> {
    let reads_same = |a: &Look, b: &Look| a.scene == b.scene && a.says == b.says;
    // Little may be written on the screen, so the state counts too.
    let same = |a: &Look, b: &Look| reads_same(a, b) && a.state == b.state;
    if share(one.game(1), other.game(1), same) > 95 {
        // Without chance in it, such as a puzzle, it is right that nothing changes.
        return one.asked_seed.then(|| "every fresh start is the same game: with the same presses everything came again. Right for a world that is always the same; else, without a seed in the address, take one from the clock: `Number(params.get('seed') ?? Date.now())`".to_owned());
    }
    // Two games of one visit may differ in their state, such as a best score. So the words have to show the chance,
    // and a job that ends a step later moves the looks after it.
    let fresh = share(one.game(1), other.game(1), reads_same);
    let again = share(one.game(1), one.game(2), reads_same);
    let is_again = again > 85 && again >= fresh + 10;
    is_again.then(|| "the game after the end is the first one again: with the same presses everything on the screen came again. Take a new seed for each game, such as `seed + 1`".to_owned())
}

/// How many in a hundred looks at one game are the `same` as those at the same time in the other.
fn share<'a>(
    one: impl Iterator<Item = &'a Look>,
    other: impl Iterator<Item = &'a Look>,
    same: impl Fn(&Look, &Look) -> bool,
) -> usize {
    let pairs: Vec<bool> = one.zip(other).map(|(a, b)| same(a, b)).collect();
    if pairs.len() < ENOUGH_LOOKS {
        return 0;
    }
    pairs.iter().filter(|it| **it).count() * 100 / pairs.len()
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
                asked_seed: false,
                looks: Vec::new(),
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

    /// Two games of 30 looks each; a shopper comes by `luck`.
    fn walked(luck: [usize; 2], asked_seed: bool) -> Walked {
        let look = |game: usize, i: usize| Look {
            step: i as u32 * 30,
            scene: Some("play".to_owned()),
            heading: "Shop".to_owned(),
            says: format!("Shop {}", i * luck[game - 1]),
            state: (i * luck[game - 1]) as u32,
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

    #[test]
    fn the_same_game_again_is_told_unless_there_is_no_chance_in_it() {
        let told = |one: [usize; 2], other: [usize; 2], asked| {
            chance(&walked(one, asked), &walked(other, asked)).unwrap_or_default()
        };
        assert!(told([1, 2], [1, 2], true).starts_with("every fresh start"));
        assert_eq!(told([1, 1], [1, 1], false), "", "a puzzle");
        assert!(told([1, 1], [2, 2], true).starts_with("the game after the end"));
        assert_eq!(told([1, 2], [3, 4], true), "", "another game each time");
    }

    #[test]
    fn an_end_without_effect_is_told_only_when_no_try_had_one() {
        let walked = walked([1, 1], true);
        let (from, to) = walked.ends(600).next().unwrap();
        assert_eq!((from.step, to.step), (270, 870));
        let told = |tries: [bool; 2]| dead_ends(&tries.map(|same| (Hands::Keys, to, same)));
        assert_eq!(told([true, false]), [""; 0]);
        let both = told([true, true]);
        assert!(
            both.len() == 1 && both[0].contains("keys changed nothing"),
            "{both:?}"
        );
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
