//! The same script with many seeds: does it always hold, and how do the numbers spread?

use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};

use anyhow::{Result, ensure};
use serde::Serialize;
use serde_json::Value;

use crate::{
    domain::{
        report::Report,
        script::{Action, Skill},
    },
    port::{Game, OpenOptions},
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

/// The same game played by a skilled, a careless, a hasty and an idle player.
#[derive(Debug, Serialize)]
pub struct Balance {
    /// What is wrong: doing nothing wins, or the skilled one never does.
    pub problems: Vec<String>,
    /// What may be meant so.
    pub notes: Vec<String>,
    pub skilled: Player,
    pub careless: Player,
    /// Presses any key, without looking.
    pub hasty: Player,
    pub idle: Player,
}

#[derive(Debug, Serialize)]
pub struct Player {
    pub won: usize,
    /// Between these the true share of won games lies, 95 times in 100.
    pub between: (f64, f64),
    #[serde(flatten)]
    pub sweep: Sweep,
}

impl Player {
    fn new(sweep: Sweep, win: &str) -> Self {
        let won = sweep.scenes.get(win).map_or(0, |ending| ending.runs);
        Self {
            won,
            between: wilson(won, sweep.runs),
            sweep,
        }
    }
}

impl Balance {
    pub fn is_clean(&self) -> bool {
        self.problems.is_empty()
            && [&self.skilled, &self.careless, &self.hasty, &self.idle]
                .iter()
                .all(|player| player.sweep.clean == player.sweep.runs)
    }
}

/// Where the true share lies, 95 times in 100, after `won` of `runs` (Wilson's interval).
#[allow(clippy::cast_precision_loss)] // at most MAX_SEEDS runs
fn wilson(won: usize, runs: usize) -> (f64, f64) {
    let (n, share, z) = (runs as f64, won as f64 / runs as f64, 1.96_f64);
    let middle = share + z * z / (2.0 * n);
    let half = z * (share * (1.0 - share) / n + z * z / (4.0 * n * n)).sqrt();
    let part = |x: f64| ((x / (1.0 + z * z / n)).clamp(0.0, 1.0) * 100.0).round() / 100.0;
    (part(middle - half), part(middle + half))
}

/// Sweeps four times, with the bot playing well, carelessly, without looking and not at all. A game is won in the scene `win`.
pub fn balance(
    open: impl Fn(&OpenOptions) -> Result<Box<dyn Game>> + Sync,
    at_once: usize,
    actions: &[Action],
    options: &OpenOptions,
    seeds: u32,
    win: &str,
) -> Result<Balance> {
    ensure!(
        actions.iter().any(|a| matches!(a, Action::Bot { .. })),
        "balance needs a bot; add bot:<steps> to the script and give its code"
    );
    let play = |as_player: Skill| -> Result<Player> {
        let actions: Vec<Action> = actions
            .iter()
            .map(|action| match action {
                Action::Bot {
                    code, steps, live, ..
                } => Action::Bot {
                    code: code.clone(),
                    steps: *steps,
                    live: *live,
                    skill: as_player,
                },
                other => other.clone(),
            })
            .collect();
        let sweep = run(&open, at_once, &actions, options, seeds)?;
        Ok(Player::new(sweep, win))
    };
    Ok(judge(
        win,
        play(Skill::Skilled)?,
        play(Skill::Careless)?,
        play(Skill::Hasty)?,
        play(Skill::Idle)?,
    ))
}

fn judge(
    win: &str,
    skilled: Player,
    mut careless: Player,
    mut hasty: Player,
    mut idle: Player,
) -> Balance {
    // The numbers of the state are told once, or they would bury the rest.
    careless.sweep.values.clear();
    hasty.sweep.values.clear();
    idle.sweep.values.clear();
    let (mut problems, mut notes) = (Vec::new(), Vec::new());
    let of = |player: &Player| format!("{} of {}", player.won, player.sweep.runs);
    if skilled.won == 0 {
        problems.push(format!(
            "the skilled player never ends in `{win}`, but in {}: the game is too hard, the bot too weak or its steps too few, or the scene has another name",
            skilled.sweep.scenes.keys().map(String::as_str).collect::<Vec<_>>().join(", ")
        ));
    } else if skilled.between.1 < 0.8 {
        notes.push(format!(
            "the skilled player wins only {}: look at a lost seed, is it the game or the bot?",
            of(&skilled)
        ));
    }
    if idle.won > 0 {
        problems.push(format!("doing nothing wins {}", of(&idle)));
    } else if hasty.won * 2 >= skilled.won && hasty.won > 0 {
        problems.push(format!(
            "pressing any key without looking wins {}, skill {}: the game asks nothing; give a wrong press a price, or the player something to decide (guide: ideas)",
            of(&hasty),
            of(&skilled)
        ));
    }
    if skilled.won > 0 && careless.between.1 >= skilled.between.0 {
        notes.push(format!(
            "careless wins {}, skilled {}: too close to say that skill matters; try more seeds",
            of(&careless),
            of(&skilled)
        ));
    }
    Balance {
        problems,
        notes,
        skilled,
        careless,
        hasty,
        idle,
    }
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
    Ok(summarise(&play_all(
        open, at_once, actions, options, seeds,
    )?))
}

/// The report of every seed, in order.
pub(super) fn play_all(
    open: impl Fn(&OpenOptions) -> Result<Box<dyn Game>> + Sync,
    at_once: usize,
    actions: &[Action],
    options: &OpenOptions,
    seeds: u32,
) -> Result<Vec<(u32, Result<Report>)>> {
    ensure!(
        (1..=MAX_SEEDS).contains(&seeds),
        "seeds must be 1 to {MAX_SEEDS}"
    );
    let games = with_seeds(options, actions, seeds);
    let reports = play_each(open, at_once, &games);
    let seeds = games.iter().map(|(options, _)| options.seed);
    let mut results: Vec<_> = seeds.zip(reports).collect();
    results.sort_unstable_by_key(|(seed, _)| *seed);
    Ok(results)
}

/// The same script once for each seed, from that of the options on.
pub(super) fn with_seeds(
    options: &OpenOptions,
    actions: &[Action],
    seeds: u32,
) -> Vec<(OpenOptions, Vec<Action>)> {
    let with = |i| OpenOptions {
        seed: options.seed.wrapping_add(i),
        ..options.clone()
    };
    (0..seeds).map(|i| (with(i), actions.to_vec())).collect()
}

/// Plays them all, never more than `at_once` together. The reports are in the order of the games.
pub(super) fn play_each(
    open: impl Fn(&OpenOptions) -> Result<Box<dyn Game>> + Sync,
    at_once: usize,
    games: &[(OpenOptions, Vec<Action>)],
) -> Vec<Result<Report>> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut results = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some((options, actions)) = games.get(i) else {
                return results;
            };
            let result = open(options)
                .and_then(|game| game.play(actions))
                .map(|(report, _)| report);
            results.push((i, result));
        }
    };
    let mut results: Vec<(usize, Result<Report>)> = thread::scope(|scope| {
        let threads: Vec<_> = (0..at_once.max(1)).map(|_| scope.spawn(work)).collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().expect("a sweep thread does not panic"))
            .collect()
    });
    results.sort_unstable_by_key(|(i, _)| *i);
    results.into_iter().map(|(_, result)| result).collect()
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

pub(super) fn spread(mut numbers: Vec<f64>) -> Spread {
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

    fn player(won: u32, runs: u32) -> Player {
        let results: Vec<_> = (0..runs)
            .map(|i| {
                let scene = if i < won { "won" } else { "lost" };
                let text = format!(r#"{{"scene":"{scene}","state":{{"hp":1}}}}"#);
                (i, Report::parse(&text))
            })
            .collect();
        Player::new(summarise(&results), "won")
    }

    #[test]
    fn four_players_tell_whether_the_game_asks_something() {
        let of = |skilled, careless, hasty, idle| {
            let players = [skilled, careless, hasty, idle].map(|won| player(won, 20));
            let [skilled, careless, hasty, idle] = players;
            let balance = judge("won", skilled, careless, hasty, idle);
            (balance.problems.len(), balance.notes.len())
        };
        assert_eq!(of(19, 5, 2, 0), (0, 0));
        assert_eq!(of(20, 20, 20, 3), (1, 1));
        assert_eq!(of(0, 0, 0, 0), (1, 0));
        assert_eq!(of(9, 0, 0, 0), (0, 1));
        assert_eq!(of(20, 9, 10, 0), (1, 0));
    }

    #[test]
    fn a_share_is_less_sure_after_few_games() {
        assert_eq!(player(10, 10).between, (0.72, 1.0));
        assert_eq!(player(0, 20).between, (0.0, 0.16));
        assert_eq!(player(100, 200).between, (0.43, 0.57));
    }
}
