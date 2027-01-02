//! Is there something to do until an activity ends?

use std::collections::BTreeMap;

use super::Run;
use crate::domain::{
    ending,
    monkey::{Hands, Look, Walked},
};

/// Fifteen seconds in which nothing helps are felt.
const LONG_WAIT: u32 = 900;
/// How often the end of one activity is tried, and of how many.
const TRIES: usize = 2;
const MOST_ENDS: usize = 8;

/// The last seconds of a stay in an activity.
pub struct End<'a> {
    pub run: &'a Run,
    pub from: &'a Look,
    pub to: &'a Look,
}

/// The last seconds of the first stays in each activity, for keys and for fingers.
pub fn ends(runs: &[Run]) -> Vec<End<'_>> {
    let pressed = runs.iter().filter(|run| run.walked.hands != Hands::Nobody);
    let mut all: Vec<_> = pressed
        .flat_map(|run| {
            let ends = run.walked.ends(LONG_WAIT);
            ends.map(move |(from, to)| End { run, from, to })
        })
        .collect();
    // When the game is over there is nothing to do but to begin again.
    let is_over = |end: &End| {
        end.to
            .scene
            .as_deref()
            .is_some_and(|it| ending::is_end(it, None))
    };
    all.retain(|end| !is_over(end));
    // Each is played again from the start, so the early ones are quick.
    all.sort_by_key(|end| end.to.step);
    let mut of: BTreeMap<(Hands, String), Vec<_>> = BTreeMap::new();
    // A loop, not a map: it fills several lists.
    for end in all {
        let known = of
            .entry((end.run.walked.hands, end.to.activity()))
            .or_default();
        if known.len() < TRIES {
            known.push(end);
        }
    }
    of.into_values().take(MOST_ENDS).flatten().collect()
}

/// The activities whose end was the same without a press, each time it was tried. `rested` is what came of each end
/// when nobody pressed in it.
pub fn dead_ends(ends: &[End], rested: &[Option<Walked>]) -> Vec<String> {
    let mut of: BTreeMap<(Hands, String), (&Look, bool)> = BTreeMap::new();
    for (end, rested) in ends.iter().zip(rested) {
        let Some(rested) = rested else { continue };
        let is_same = rested.looks.last().is_some_and(|it| it.shows(end.to));
        let key = (end.run.walked.hands, end.to.activity());
        of.entry(key).or_insert((end.to, true)).1 &= is_same;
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

#[cfg(test)]
mod tests {
    use std::slice;

    use super::{
        super::tests::{run, walked},
        *,
    };

    #[test]
    fn an_end_without_effect_is_told_only_when_no_try_had_one() {
        let run = Run {
            walked: walked([1, 1], true),
            ..run(Hands::Keys, &["title", "play"], None)
        };
        // What was touched is no difference: whoever rests touches nothing.
        let mut run = run;
        run.walked.looks.last_mut().unwrap().touched = Some("Serve".to_owned());
        let (from, to) = run.walked.ends(600).next().unwrap();
        assert_eq!((from.step, to.step), (270, 870));
        let end = || End {
            run: &run,
            from,
            to,
        };
        let (same, mut other) = (walked([1, 1], true), walked([1, 1], true));
        other.looks.last_mut().unwrap().state += 1;
        let told =
            |other: &Walked| dead_ends(&[end(), end()], &[Some(same.clone()), Some(other.clone())]);
        assert_eq!(told(&other), [""; 0]);
        let both = told(&same);
        assert!(
            both.len() == 1 && both[0].contains("keys changed nothing"),
            "{both:?}"
        );
    }

    #[test]
    fn the_end_of_the_game_is_no_activity() {
        let mut run = Run {
            walked: walked([1, 1], true),
            ..run(Hands::Keys, &["title", "over"], None)
        };
        assert_eq!(ends(slice::from_ref(&run)).len(), 0, "too short");
        for look in &mut run.walked.looks {
            look.step *= 2;
        }
        assert_eq!(ends(slice::from_ref(&run)).len(), 1);
        for look in &mut run.walked.looks {
            look.scene = Some("over".to_owned());
        }
        assert_eq!(ends(slice::from_ref(&run)).len(), 0);
    }
}
