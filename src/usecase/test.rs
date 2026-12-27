//! Every check of a game, one after another or side by side, and what each of them found.

use std::{
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::Instant,
};

use anyhow::Result;

use super::sweep;
use crate::{
    domain::report::{Outcome, Report},
    port::{Case, Game, OpenOptions},
};

/// Plays every case; the outcomes are in the same order. A case with seeds is a group of its own.
pub fn run(
    open: impl Fn(&str, &OpenOptions) -> Result<Box<dyn Game>> + Sync,
    at_once: usize,
    cases: &[Case],
) -> Vec<Outcome> {
    let next = AtomicUsize::new(0);
    let single = |case: &Case| case.seeds.is_none();
    let work = || {
        let mut done = Vec::new();
        // A loop, not a map: several workers take from the same list.
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(case) = cases.get(i) else {
                return done;
            };
            if single(case) {
                done.push((i, timed(case, || play(&open, case))));
            }
        }
    };
    let mut done: Vec<(usize, Outcome)> = thread::scope(|scope| {
        let workers: Vec<_> = (0..at_once.max(1)).map(|_| scope.spawn(work)).collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("a check does not panic"))
            .collect()
    });
    done.extend(
        cases
            .iter()
            .enumerate()
            .filter(|(_, case)| !single(case))
            .map(|(i, case)| (i, timed(case, || many(&open, at_once, case)))),
    );
    done.sort_unstable_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, outcome)| outcome).collect()
}

fn timed(case: &Case, play: impl FnOnce() -> Result<Outcome>) -> Outcome {
    let started = Instant::now();
    let outcome = play().unwrap_or_else(|error| Outcome {
        problems: vec![format!("{error:#}")],
        ..Outcome::default()
    });
    Outcome {
        name: case.name.clone(),
        took: started.elapsed(),
        ..outcome
    }
}

fn play(
    open: &impl Fn(&str, &OpenOptions) -> Result<Box<dyn Game>>,
    case: &Case,
) -> Result<Outcome> {
    let (report, shots) = open(&case.target, &case.options)?.play(&case.actions)?;
    Ok(Outcome {
        problems: problems(&report),
        notes: report.watched,
        shots,
        ..Outcome::default()
    })
}

fn problems(report: &Report) -> Vec<String> {
    let broken = report.nonfinite.iter();
    report
        .failed
        .iter()
        .chain(&report.errors)
        .cloned()
        .chain(broken.map(|path| format!("{path} is NaN or Infinity")))
        .collect()
}

fn many(
    open: &(impl Fn(&str, &OpenOptions) -> Result<Box<dyn Game>> + Sync),
    at_once: usize,
    case: &Case,
) -> Result<Outcome> {
    let open = |options: &OpenOptions| open(&case.target, options);
    let (actions, options, seeds) = (&case.actions, &case.options, case.seeds.unwrap_or(1));
    let of_seeds = |sweep: &sweep::Sweep| -> Vec<String> {
        let wrong = sweep.wrong.iter();
        wrong
            .map(|it| format!("seed {}: {}", it.seed, it.problems.join("; ")))
            .collect()
    };
    let Some(win) = &case.win else {
        let sweep = sweep::run(open, at_once, actions, options, seeds)?;
        return Ok(Outcome {
            problems: of_seeds(&sweep),
            notes: vec![format!("{} of {} seeds are clean", sweep.clean, sweep.runs)],
            ..Outcome::default()
        });
    };
    let balance = sweep::balance(open, at_once, actions, options, seeds, win)?;
    let players = [
        ("skilled", &balance.skilled),
        ("careless", &balance.careless),
        ("hasty", &balance.hasty),
        ("idle", &balance.idle),
    ];
    let won = players
        .map(|(name, it)| format!("{name} {}", it.won))
        .join(", ");
    let wrong = players.iter().flat_map(|(name, it)| {
        let wrong = of_seeds(&it.sweep);
        wrong.into_iter().map(move |what| format!("{name}, {what}"))
    });
    Ok(Outcome {
        problems: balance.problems.iter().cloned().chain(wrong).collect(),
        notes: [format!("won of {seeds}: {won}")]
            .into_iter()
            .chain(balance.notes.iter().cloned())
            .collect(),
        ..Outcome::default()
    })
}
