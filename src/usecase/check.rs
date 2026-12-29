//! Finds by itself where a game breaks: no bot and no script needed.

use anyhow::{Result, ensure};

use super::sweep::{MAX_SEEDS, play_each};
use crate::{
    domain::{
        check::{self, Checked, End, Run},
        monkey::{Habit, Hands, Walked},
        script::{Action, MAX_STEPS},
    },
    port::{Game, OpenOptions},
};

/// Whoever does nothing plays so much longer, to see the end.
const WAITS: u32 = 4;
/// In how many games an activity is played another way.
const TRIES: u32 = 2;
/// How long and how often to try.
#[derive(Debug, Clone)]
pub struct Try {
    pub steps: u32,
    pub seeds: u32,
    /// The scene of a won game, when it is not called so.
    pub win: Option<String>,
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
    let play = |walks: &[Planned]| {
        let games: Vec<_> = walks.iter().map(|walk| walk.game(options)).collect();
        play_each(&open, at_once, &games)
    };
    let long = MAX_STEPS.min(how.steps * WAITS);
    let free = |hands, i, steps| Planned {
        hands,
        seed: options.seed.wrapping_add(i),
        steps,
        habit: Habit::Free,
    };
    let walks: Vec<Planned> = [Hands::Keys, Hands::Fingers]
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
    let mut checked = check::judge(&runs, how.win.as_deref());
    // Games that answer one question each. All in one go, so that no machine waits.
    let repeated = repeated(&runs, how.steps, options.seed);
    let ends = check::ends(&runs);
    let (hands, activities) = check::activities(&runs).unwrap_or((Hands::Nobody, Vec::new()));
    let otherwise = otherwise(hands, &activities, how.steps, options.seed);
    let (repeats, rests) = (repeated.len(), ends.len());
    let games: Vec<_> = repeated
        .into_iter()
        .chain(ends.iter().map(resting))
        .chain(otherwise)
        .collect();
    let walked: Vec<Option<Walked>> = play(&games)
        .into_iter()
        .map(|report| { if let Err(e) = &report { eprintln!("ERR {e:?}"); } report.ok()?.monkey })
        .collect();
    let (repeated, walked) = walked.split_at(repeats);
    let (rested, otherwise) = walked.split_at(rests);
    if let [Some(one), Some(other)] = repeated {
        checked.notes.extend(check::chance(one, other));
    }
    checked.notes.extend(check::dead_ends(&ends, rested));
    for run in &runs { eprintln!("RUN {:?} {:?}", run.walked.hands, run.walked.entries.iter().map(|e| (e.step, e.activity.clone())).collect::<Vec<_>>()); }
    eprintln!("ACT {hands:?} {activities:?} stuck {stuck:?}");
    for it in otherwise { eprintln!("WAY {:?}", it.as_ref().map(|w| (w.hands, w.steps, w.entries.iter().map(|e| (e.step, e.activity.clone(), e.state.to_string())).collect::<Vec<_>>()))); }
    let unlinked = check::unlinked(&activities, otherwise, TRIES as usize);
    checked.notes.extend(unlinked);
    let hung = |(hands, seed, error): &(Hands, u32, anyhow::Error)| {
        check::hung(*hands, *seed, how.steps, &format!("{error:#}"))
    };
    checked.problems.extend(stuck.iter().map(hung));
    Ok(checked)
}

/// The same presses at two times of the day, and again in the game after the end.
fn repeated(runs: &[Run], steps: u32, seed: u32) -> Vec<Planned> {
    let Some(run) = check::quickest(runs) else {
        return Vec::new();
    };
    // Time for two games and a bit; where nobody came to a second one, waiting longer is no use.
    let second = run.walked.game(2).next();
    let long = MAX_STEPS.min(steps * WAITS);
    let steps = second.map_or(steps, |look| (look.step * 5 / 2).min(long));
    let game = |i| Planned {
        hands: run.walked.hands,
        seed: seed.wrapping_add(i),
        steps,
        habit: Habit::SameEachGame(run.seed),
    };
    (0..2).map(game).collect()
}

/// The end of an activity without what was pressed in it.
fn resting(end: &End) -> Planned {
    Planned {
        hands: end.run.walked.hands,
        seed: end.run.seed,
        steps: end.to.step,
        habit: Habit::RestsFrom(end.from.step),
    }
}

/// The game as usual, and then with each activity played another way.
fn otherwise(hands: Hands, activities: &[String], steps: u32, seed: u32) -> Vec<Planned> {
    if activities.is_empty() {
        return Vec::new();
    }
    let ways = [None].into_iter().chain(activities.iter().map(Some));
    ways.flat_map(|activity| {
        (0..TRIES).map(move |i| Planned {
            hands,
            seed: seed.wrapping_add(i),
            steps,
            habit: Habit::OtherwiseIn(seed.wrapping_add(i), activity.cloned()),
        })
    })
    .collect()
}

/// One game for a monkey to play.
pub(super) struct Planned {
    pub hands: Hands,
    pub seed: u32,
    pub steps: u32,
    pub habit: Habit,
}

impl Planned {
    pub fn game(&self, options: &OpenOptions) -> (OpenOptions, Vec<Action>) {
        let (_, (width, height)) = check::called(self.hands);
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
            habit: self.habit.clone(),
        };
        (options, vec![monkey])
    }
}
