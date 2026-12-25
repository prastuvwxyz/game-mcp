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
    game::{self, OpenOptions, Report},
    script::Action,
};

pub const MAX_SEEDS: u32 = 200;
/// Each web game is a browser drawing in software: more at once are not faster.
const AT_ONCE: usize = 4;
/// Runs listed in full; the rest are only counted.
const MAX_LISTED: usize = 10;
const MAX_VALUES: usize = 40;

#[derive(Debug, Serialize)]
pub struct Sweep {
    pub runs: usize,
    pub clean: usize,
    /// The first runs that were not clean, by seed.
    pub wrong: Vec<Wrong>,
    /// How each number in the state spread over the runs.
    pub values: BTreeMap<String, Spread>,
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

/// Plays `actions` once for every seed from `options.seed` on, each in a new game.
pub fn run(target: &str, actions: &[Action], options: &OpenOptions, seeds: u32) -> Result<Sweep> {
    ensure!(
        (1..=MAX_SEEDS).contains(&seeds),
        "seeds must be 1 to {MAX_SEEDS}"
    );
    let workers = if game::is_unity(target) { 1 } else { AT_ONCE };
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
            let result = game::open(target, &options)
                .and_then(|game| game.play(actions))
                .map(|(report, _)| report);
            results.push((options.seed, result));
        }
    };
    let mut results: Vec<(u32, Result<Report>)> = thread::scope(|scope| {
        let threads: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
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
        wrong: wrong.into_iter().take(MAX_LISTED).collect(),
        values: values
            .into_iter()
            .take(MAX_VALUES)
            .map(|(path, numbers)| (path, spread(numbers)))
            .collect(),
    }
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
        assert_eq!(sweep.values["hero.hp"].max, 3.0);
        assert_eq!(sweep.values["enemies.length"].median, 2.0);
    }
}
