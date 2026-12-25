//! The same script with many seeds: does it always hold, and how do the numbers spread?

use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicU32, Ordering},
    thread,
};

use anyhow::{Result, ensure};
use serde::Serialize;
use serde_json::Value;

use crate::{
    game::{Game, OpenOptions, Report},
    script::Action,
};

pub const MAX_SEEDS: u32 = 200;
/// Runs listed in full; the rest are only counted.
const MAX_LISTED: usize = 10;
const MAX_VALUES: usize = 40;

#[derive(Debug, Serialize)]
pub struct Sweep {
    pub runs: usize,
    pub clean: usize,
    /// In which scene the runs ended, such as won and lost.
    pub scenes: BTreeMap<String, Ending>,
    /// The first runs that were not clean, by seed.
    pub wrong: Vec<Wrong>,
    /// How each number in the state spread over the runs.
    pub values: BTreeMap<String, Spread>,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Ending {
    pub runs: usize,
    /// The first of them, to play again.
    pub seeds: Vec<u32>,
    /// How long the bot played, in seconds of the game.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<Spread>,
}

#[derive(Debug, Serialize)]
pub struct Wrong {
    pub seed: u32,
    pub problems: Vec<String>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Spread {
    pub min: f64,
    pub median: f64,
    pub max: f64,
}

/// Plays `actions` once for every seed from `options.seed` on, each in a new game from `open`,
/// `at_once` of them side by side.
pub fn run(
    open: impl Fn(&OpenOptions) -> Result<Box<dyn Game>> + Sync,
    at_once: usize,
    actions: &[Action],
    options: &OpenOptions,
    seeds: u32,
) -> Result<Sweep> {
    ensure!(
        (1..=MAX_SEEDS).contains(&seeds),
        "seeds must be 1 to {MAX_SEEDS}"
    );
    let next = AtomicU32::new(0);
    let work = || {
        let mut results = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= seeds {
                return results;
            }
            let options = OpenOptions {
                seed: options.seed.wrapping_add(i),
                ..options.clone()
            };
            let result = open(&options)
                .and_then(|game| game.play(actions))
                .map(|(report, _)| report);
            results.push((options.seed, result));
        }
    };
    let mut results: Vec<(u32, Result<Report>)> = thread::scope(|scope| {
        let threads: Vec<_> = (0..at_once.max(1)).map(|_| scope.spawn(work)).collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().expect("a sweep thread does not panic"))
            .collect()
    });
    results.sort_unstable_by_key(|(seed, _)| *seed);
    Ok(summarise(&results))
}

fn summarise(results: &[(u32, Result<Report>)]) -> Sweep {
    let wrong: Vec<Wrong> = results
        .iter()
        .filter_map(|(seed, result)| {
            let problems = problems(result);
            (!problems.is_empty()).then_some(Wrong {
                seed: *seed,
                problems,
            })
        })
        .collect();
    let mut values: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for report in results
        .iter()
        .filter_map(|(_, result)| result.as_ref().ok())
    {
        collect(&report.state, "", &mut values);
    }
    Sweep {
        runs: results.len(),
        clean: results.len() - wrong.len(),
        scenes: endings(results),
        wrong: wrong.into_iter().take(MAX_LISTED).collect(),
        values: values
            .into_iter()
            .take(MAX_VALUES)
            .map(|(path, numbers)| (path, spread(numbers)))
            .collect(),
    }
}

fn endings(results: &[(u32, Result<Report>)]) -> BTreeMap<String, Ending> {
    let mut scenes: BTreeMap<String, Vec<(u32, &Report)>> = BTreeMap::new();
    for (seed, result) in results {
        let Ok(report) = result else { continue };
        let scene = match &report.scene {
            // Without a hook there is no scene to count by.
            Value::Null => continue,
            Value::String(scene) => scene.clone(),
            other => other.to_string(),
        };
        scenes.entry(scene).or_default().push((*seed, report));
    }
    scenes
        .into_iter()
        .take(MAX_VALUES)
        .map(|(scene, runs)| {
            let seconds: Vec<f64> = runs
                .iter()
                .filter_map(|(_, report)| report.bot_steps)
                .map(|steps| f64::from(steps) / 60.0)
                .collect();
            let ending = Ending {
                runs: runs.len(),
                seeds: runs
                    .iter()
                    .map(|(seed, _)| *seed)
                    .take(MAX_LISTED)
                    .collect(),
                seconds: (!seconds.is_empty()).then(|| spread(seconds)),
            };
            (scene, ending)
        })
        .collect()
}

fn problems(result: &Result<Report>) -> Vec<String> {
    match result {
        Err(error) => vec![format!("{error:#}")],
        Ok(report) => report
            .failed
            .iter()
            .chain(&report.errors)
            .cloned()
            .chain(
                report
                    .nonfinite
                    .iter()
                    .map(|path| format!("{path} is NaN or Infinity")),
            )
            .take(5)
            .collect(),
    }
}

/// Every number in the state, and the length of every list; what is in a list has no name to compare by.
fn collect(state: &Value, path: &str, values: &mut BTreeMap<String, Vec<f64>>) {
    let mut add = |path: String, number: f64| values.entry(path).or_default().push(number);
    match state {
        Value::Number(number) => add(path.to_owned(), number.as_f64().unwrap_or_default()),
        Value::Array(items) => {
            // A length is far below the point where f64 loses whole numbers.
            #[allow(clippy::cast_precision_loss)]
            add(format!("{path}.length"), items.len() as f64);
        }
        Value::Object(fields) => {
            for (name, value) in fields {
                let path = if path.is_empty() {
                    name.clone()
                } else {
                    format!("{path}.{name}")
                };
                collect(value, &path, values);
            }
        }
        _ => {}
    }
}

fn spread(mut numbers: Vec<f64>) -> Spread {
    numbers.sort_unstable_by(f64::total_cmp);
    Spread {
        min: numbers[0],
        median: numbers[numbers.len() / 2],
        max: numbers[numbers.len() - 1],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;

    #[test]
    fn runs_are_counted_and_numbers_spread() {
        let report = |score: u32| {
            Report::parse(&format!(
                r#"{{"scene":"play","state":{{"score":{score},"hero":{{"hp":3}},"enemies":[1,2]}}}}"#
            ))
            .unwrap()
        };
        let mut broken = report(30);
        broken.failed.push("score<20: score is 30".into());
        let sweep = summarise(&[
            (1, Ok(report(10))),
            (2, Ok(broken)),
            (3, Ok(report(12))),
            (4, Err(anyhow!("no browser"))),
        ]);
        assert_eq!((sweep.runs, sweep.clean), (4, 2));
        let wrong: Vec<_> = sweep.wrong.iter().map(|w| w.seed).collect();
        assert_eq!(wrong, [2, 4]);
        assert_eq!(sweep.wrong[1].problems, ["no browser"]);
        assert_eq!(
            sweep.values["score"],
            Spread {
                min: 10.0,
                median: 12.0,
                max: 30.0
            }
        );
        assert_eq!(sweep.scenes["play"].seeds, [1, 2, 3]);
        assert_eq!(sweep.scenes["play"].seconds, None);
        assert_eq!(sweep.values["hero.hp"].max, 3.0);
        assert_eq!(sweep.values["enemies.length"].median, 2.0);
    }
}
