//! Finds by itself where a game breaks: no bot and no script needed.

use anyhow::{Result, ensure};

use super::sweep::{MAX_SEEDS, play_each};
use crate::{
    domain::{
        check::{self, Checked, Run},
        monkey::{Habit, Hands, Walked},
        script::{Action, MAX_STEPS},
    },
    port::{Game, OpenOptions},
};

/// Whoever does nothing plays so much longer, to see the end.
const WAITS: u32 = 4;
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
    // The same presses at two times of the day, and again in the game after the end.
    let mut again: Vec<Planned> = check::quickest(&runs)
        .map(|run| {
            // Time for two games and a bit; where nobody came to a second one, waiting longer is no use.
            let second = run.walked.game(2).next();
            let steps = second.map_or(how.steps, |look| (look.step * 5 / 2).min(long));
            [0, 1].map(|i| Planned {
                habit: Habit::SameEachGame(run.seed),
                ..free(run.walked.hands, i, steps)
            })
        })
        .into_iter()
        .flatten()
        .collect();
    let starts = again.len();
    // And the end of each activity without what was pressed in it: is it the same without?
    let ends = check::ends(&runs);
    again.extend(ends.iter().map(|end| Planned {
        hands: end.run.walked.hands,
        seed: end.run.seed,
        steps: end.to.step,
        habit: Habit::RestsFrom(end.from.step),
    }));
    let mut walked: Vec<Option<Walked>> = play(&again)
        .into_iter()
        .map(|report| report.ok()?.monkey)
        .collect();
    let rested = walked.split_off(starts);
    if let [Some(one), Some(other)] = walked.as_slice() {
        checked.notes.extend(check::chance(one, other));
    }
    checked.notes.extend(check::dead_ends(&ends, &rested));
    let hung = |(hands, seed, error): &(Hands, u32, anyhow::Error)| {
        check::hung(*hands, *seed, how.steps, &format!("{error:#}"))
    };
    checked.problems.extend(stuck.iter().map(hung));
    Ok(checked)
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
