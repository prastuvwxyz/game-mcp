//! Does it matter what the player chooses? The same bot plays each choice with the same seeds.
//!
//! In a trial of four small games each had a choice that hardly changed the result: any way to share out the oil
//! saved about the same people. Every other check was green.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail, ensure};
use serde::Serialize;

use super::sweep::{Spread, play_all, spread};
use crate::{
    domain::{expect::find, script::Action},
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
    let different: BTreeSet<_> = choices.iter().filter(|it| !it.is_empty()).collect();
    ensure!(
        different.len() > 1 && different.len() == choices.len(),
        "name two choices or more, each once: fair,greedy"
    );
    ensure!(
        seeds >= FEWEST_SEEDS,
        "at least {FEWEST_SEEDS} seeds, or luck decides"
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
        let mut of_seeds = Vec::new();
        for (seed, report) in play_all(&open, at_once, &actions, options, seeds)? {
            let report = report?;
            if let Some(number) = report.nonfinite.first() {
                bail!("{choice}, seed {seed}: {number} is a broken number (NaN or endless)");
            }
            if let Some(error) = report.errors.iter().chain(&report.failed).next() {
                bail!("{choice}, seed {seed}: {error}");
            }
            let found = find(&report.scene, &report.state, score).and_then(|it| it.as_f64());
            let Some(number) = found else {
                bail!("{choice}, seed {seed}: {score} is no number at the end");
            };
            of_seeds.push(number);
        }
        scores.insert(choice.clone(), of_seeds);
    }
    Ok(judge(scores))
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
    let best: Vec<f64> = (0..games)
        .map(|i| scores.values().map(|it| it[i]).fold(f64::MIN, f64::max))
        .collect();
    let chosen: BTreeMap<_, _> = scores
        .into_iter()
        .map(|(name, all)| {
            let best_with = all
                .iter()
                .zip(&best)
                .filter(|(it, best)| it >= best)
                .count();
            let score = spread(all);
            (name, Chosen { score, best_with })
        })
        .collect();
    let middles = || chosen.values().map(|it| it.score.median);
    let (low, high) = (
        middles().fold(f64::MAX, f64::min),
        middles().fold(f64::MIN, f64::max),
    );
    let mut findings = Vec::new();
    if high - low <= SAME * high.abs().max(low.abs()) {
        findings.push(format!(
            "the choice changes nothing: every way ends at about {high} (lowest {low}). Let each be good at something else, or take it away"
        ));
    } else {
        findings.extend(
            chosen
                .iter()
                .filter(|(_, it)| it.best_with as f64 >= ALWAYS * games as f64)
                .map(|(name, it)| {
                    format!(
                        "{name} is best with {} of {games} seeds: a right answer, not a choice. Make it cost something, or let the situation decide which is best",
                        it.best_with
                    )
                }),
        );
        findings.extend(
            chosen
                .iter()
                .filter(|(_, it)| it.best_with == 0)
                .map(|(name, _)| format!("{name} is never best: a trap, or a choice for nobody")),
        );
    }
    Choices {
        findings,
        choices: chosen,
    }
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
