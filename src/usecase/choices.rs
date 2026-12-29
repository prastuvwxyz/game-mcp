//! Does it matter what the player chooses? The same bot plays each choice with the same seeds.
//!
//! In a trial of four small games each had a choice that hardly changed the result: any way to share out the oil
//! saved about the same people. Every other check was green.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::Serialize;

use super::{
    check::{Planned, Try},
    sweep::{MAX_SEEDS, Spread, play_each, spread, with_seeds},
};
use crate::{
    domain::{
        expect::find,
        monkey::{Choice, Habit, Hands},
        report::Report,
        script::Action,
    },
    port::{Game, OpenOptions},
};

/// The word in the bot's code that stands for the choice.
const WORD: &str = "CHOICE";
/// Middle results closer than this share of the best are the same for a player.
const SAME: f64 = 0.1;
/// One choice that is best in so many games is the right answer, and no choice.
const ALWAYS: f64 = 0.9;
/// Fewer seeds say nothing about "always".
const FEWEST_SEEDS: u32 = 5;
/// Who touches at random needs more games than a bot.
const ENOUGH_SEEDS: u32 = 10;
/// Whoever touches all the buttons.
const ALL: &str = "all of them";

#[derive(Debug, Serialize)]
pub struct Choices {
    /// What takes the choice away from the player. Empty means it matters, and not always the same one is right.
    pub findings: Vec<String>,
    pub choices: BTreeMap<String, Chosen>,
}

#[derive(Debug, Serialize)]
pub struct Chosen {
    pub score: Spread,
    /// With how many seeds nothing else did better.
    pub best_with: usize,
}

/// Plays `actions` once for each choice and seed. `score` is a path to a number in the state; more is better.
pub fn compare(
    open: impl Fn(&OpenOptions) -> Result<Box<dyn Game>> + Sync,
    at_once: usize,
    actions: &[Action],
    options: &OpenOptions,
    seeds: u32,
    choices: &[String],
    score: &str,
) -> Result<Choices> {
    ensure_different(choices)?;
    ensure!(
        (FEWEST_SEEDS..=MAX_SEEDS).contains(&seeds),
        "{FEWEST_SEEDS} to {MAX_SEEDS} seeds: with fewer, luck decides"
    );
    let knows = |it: &Action| matches!(it, Action::Bot { code, .. } if code.contains(WORD));
    ensure!(
        actions.iter().any(knows),
        "the bot must ask what to choose: `if ({WORD} === 'greedy') ...` (guide: balance)"
    );
    let mut scores = BTreeMap::new();
    // A loop, not a map: a game that fails ends it.
    for choice in choices {
        let actions: Vec<_> = actions.iter().map(|it| choosing(it, choice)).collect();
        let games = with_seeds(options, &actions, seeds);
        let reports = play_each(&open, at_once, &games);
        scores.insert(choice.clone(), all_scores(choice, &games, &reports, score)?);
    }
    Ok(judge(scores))
}

/// The same without a bot: somebody who does not know the game touches one of these buttons whenever it is there, and
/// never the others. For comparison somebody touches all of them, one as often as the other.
pub fn compare_buttons(
    open: impl Fn(&OpenOptions) -> Result<Box<dyn Game>> + Sync,
    at_once: usize,
    options: &OpenOptions,
    how: &Try,
    buttons: &[String],
    score: &str,
) -> Result<Choices> {
    ensure_different(buttons)?;
    let seeds = how.seeds.clamp(ENOUGH_SEEDS, MAX_SEEDS);
    let all = Choice {
        takes: buttons.to_vec(),
        leaves: Vec::new(),
        win: how.win.clone(),
    };
    let one = |button: &String| Choice {
        takes: vec![button.clone()],
        leaves: buttons.iter().filter(|it| *it != button).cloned().collect(),
        win: how.win.clone(),
    };
    let planned = |choice: &Choice| -> Vec<_> {
        let seeds = (0..seeds).map(|i| options.seed.wrapping_add(i));
        let game = |seed| Planned {
            hands: Hands::Fingers,
            seed,
            steps: how.steps,
            habit: Habit::Chooses(choice.clone()),
        };
        seeds.map(|seed| game(seed).game(options)).collect()
    };
    let choices: Vec<_> = buttons.iter().map(one).chain([all]).collect();
    let games: Vec<_> = choices.iter().flat_map(planned).collect();
    // One game first: a wrong name of the score is told soon.
    let mut reports = play_each(&open, at_once, &games[..1]);
    all_scores(&buttons[0], &games[..1], &reports, score)?;
    reports.extend(play_each(&open, at_once, &games[1..]));
    let names = buttons.iter().map(String::as_str).chain([ALL]);
    let share = seeds as usize;
    let mut scores = BTreeMap::new();
    // A loop, not a map: a game that fails ends it.
    for ((name, games), reports) in names.zip(games.chunks(share)).zip(reports.chunks(share)) {
        ensure!(
            name == ALL || reports.iter().any(|it| has_touched(it, name)),
            "no button {name:?} was seen in {share} games: write its name as on the screen, without the key in brackets, or play longer (--seconds)"
        );
        scores.insert(name.to_owned(), all_scores(name, games, reports, score)?);
    }
    let all = scores.remove(ALL).unwrap_or_default();
    Ok(judge_blind(scores, all))
}

fn has_touched(report: &Result<Report>, button: &str) -> bool {
    let walked = report.as_ref().ok().and_then(|it| it.monkey.as_ref());
    walked.is_some_and(|it| it.has_touched(button))
}

fn ensure_different(choices: &[String]) -> Result<()> {
    let different: BTreeSet<_> = choices.iter().filter(|it| !it.is_empty()).collect();
    ensure!(
        different.len() > 1 && different.len() == choices.len(),
        "name two choices or more, each once: fair,greedy"
    );
    Ok(())
}

/// What each game ended with, in the order of the games.
fn all_scores(
    choice: &str,
    games: &[(OpenOptions, Vec<Action>)],
    reports: &[Result<Report>],
    score: &str,
) -> Result<Vec<f64>> {
    let of_game = |((options, _), report): (&(OpenOptions, _), &Result<Report>)| {
        let of = format!("{choice}, seed {}", options.seed);
        let report = report
            .as_ref()
            .map_err(|error| anyhow!("{of}: {error:#}"))?;
        if let Some(number) = report.nonfinite.first() {
            bail!("{of}: {number} is a broken number (NaN or endless)");
        }
        if let Some(error) = report.errors.iter().chain(&report.failed).next() {
            bail!("{of}: {error}");
        }
        find(&report.scene, &report.state, score)
            .and_then(|it| it.as_f64())
            .with_context(|| format!("{of}: {score} is no number at the end"))
    };
    games.iter().zip(reports).map(of_game).collect()
}

fn choosing(action: &Action, choice: &str) -> Action {
    match action.clone() {
        Action::Bot {
            code,
            steps,
            live,
            skill,
        } => Action::Bot {
            code: code.replace(WORD, &serde_json::Value::from(choice).to_string()),
            steps,
            live,
            skill,
        },
        other => other,
    }
}

#[allow(clippy::cast_precision_loss)] // a few hundred games
fn judge(scores: BTreeMap<String, Vec<f64>>) -> Choices {
    let games = scores.values().map(Vec::len).min().unwrap_or_default();
    let choices = compared(scores);
    let mut findings = Vec::new();
    if let Some((low, high)) = all_alike(&choices) {
        findings.push(changes_nothing(low, high));
    } else {
        findings.extend(always_best(&choices, games).map(|(name, it)| {
            format!(
                "{name} is best with {} of {games} seeds: a right answer, not a choice. Make it cost something, or let the situation decide which is best",
                it.best_with
            )
        }));
        findings.extend(
            choices
                .iter()
                .filter(|(_, it)| it.best_with == 0)
                .map(|(name, _)| format!("{name} is never best: a trap, or a choice for nobody")),
        );
    }
    Choices { findings, choices }
}

/// Whoever is blind to the moment proves less: what does badly may be good at the right one. And where `all` buttons
/// together do better than each alone, they are steps of one job, such as putting on and taking off, and no choice.
fn judge_blind(scores: BTreeMap<String, Vec<f64>>, all: Vec<f64>) -> Choices {
    let games = all.len();
    let mut choices = compared(scores);
    let together = spread(all);
    let best_alone = choices
        .values()
        .map(|it| it.score.median)
        .fold(f64::MIN, f64::max);
    let mut findings = Vec::new();
    if together.median <= best_alone + SAME * best_alone.abs() {
        if let Some((low, high)) = all_alike(&choices) {
            findings.push(changes_nothing(low, high));
        } else {
            findings.extend(always_best(&choices, games).map(|(name, it)| {
                format!(
                    "always {name}, without looking at anything, is best with {} of {games} seeds. Is there a moment in which another button pays much more, and can the player see that it has come? If not, it is a right answer and no choice",
                    it.best_with
                )
            }));
        }
    }
    let all = Chosen {
        score: together,
        best_with: 0,
    };
    choices.insert(ALL.to_owned(), all);
    Choices { findings, choices }
}

/// How each did, and how often nothing else did better.
fn compared(scores: BTreeMap<String, Vec<f64>>) -> BTreeMap<String, Chosen> {
    let games = scores.values().map(Vec::len).min().unwrap_or_default();
    let best: Vec<f64> = (0..games)
        .map(|i| scores.values().map(|it| it[i]).fold(f64::MIN, f64::max))
        .collect();
    let chosen = |(name, all): (String, Vec<f64>)| {
        let best_with = all.iter().zip(&best).filter(|(it, best)| it >= best);
        let best_with = best_with.count();
        let score = spread(all);
        (name, Chosen { score, best_with })
    };
    scores.into_iter().map(chosen).collect()
}

/// The lowest and the highest middle result, when a player would not feel the difference.
fn all_alike(choices: &BTreeMap<String, Chosen>) -> Option<(f64, f64)> {
    let middles = || choices.values().map(|it| it.score.median);
    let low = middles().fold(f64::MAX, f64::min);
    let high = middles().fold(f64::MIN, f64::max);
    (high - low <= SAME * high.abs().max(low.abs())).then_some((low, high))
}

fn changes_nothing(low: f64, high: f64) -> String {
    format!(
        "the choice changes nothing: every way ends at about {high} (lowest {low}). Let each be good at something else, or take it away"
    )
}

#[allow(clippy::cast_precision_loss)] // a few hundred games
fn always_best(
    choices: &BTreeMap<String, Chosen>,
    games: usize,
) -> impl Iterator<Item = (&String, &Chosen)> {
    let always = move |it: &Chosen| it.best_with as f64 >= ALWAYS * games as f64;
    choices.iter().filter(move |(_, it)| always(it))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(all: &[(&str, &[f64])]) -> Vec<String> {
        let scores = all
            .iter()
            .map(|(name, it)| ((*name).to_owned(), it.to_vec()));
        judge(scores.collect()).findings
    }

    #[test]
    fn a_choice_must_change_something_and_not_have_one_answer() {
        // How the oil was shared in the trial: 19 to 22 people came home, whatever the player did.
        let same = found(&[
            ("lamp", &[21.0, 22.0, 20.0]),
            ("stove", &[20.0, 21.0, 22.0]),
        ]);
        assert!(
            same.len() == 1 && same[0].starts_with("the choice changes nothing"),
            "{same:?}"
        );
        // One, two or three bowls of soup: three was nearly always right.
        let bowls = found(&[("one", &[50.0, 51.0, 52.0]), ("three", &[77.0, 78.0, 70.0])]);
        assert!(
            bowls[0].starts_with("three is best with 3 of 3 seeds"),
            "{bowls:?}"
        );
        assert!(bowls[1].starts_with("one is never best"), "{bowls:?}");
        // Which is right depends on the evening.
        let real = found(&[
            ("safe", &[50.0, 52.0, 51.0, 50.0]),
            ("dare", &[90.0, 10.0, 95.0, 85.0]),
        ]);
        assert_eq!(real, [""; 0]);
    }

    #[test]
    fn a_blind_player_proves_less() {
        let found = |take: f64, refuse: f64, all: f64| {
            let scores = [("Take", take), ("Refuse", refuse)];
            let scores = scores.map(|(name, it)| (name.to_owned(), vec![it; 10]));
            judge_blind(scores.into(), vec![all; 10]).findings
        };
        // Refusing is not called a trap: it may be right for a false coin.
        let one = found(9.0, 1.0, 5.0);
        assert!(one.len() == 1 && one[0].starts_with("always Take, without looking"));
        assert!(found(9.0, 9.0, 9.0)[0].starts_with("the choice changes nothing"));
        // Put it on, take it off: each alone earns nothing, together they are the job.
        assert_eq!(found(0.0, 0.0, 40.0), [""; 0]);
    }

    #[test]
    fn the_bot_is_told_what_to_choose() {
        let bot = Action::Bot {
            code: "return CHOICE === 'fair' ? [] : ['Space']".to_owned(),
            steps: 60,
            live: false,
            skill: crate::domain::script::Skill::Skilled,
        };
        let Action::Bot { code, .. } = choosing(&bot, "fair") else {
            unreachable!()
        };
        assert_eq!(code, "return \"fair\" === 'fair' ? [] : ['Space']");
    }
}
