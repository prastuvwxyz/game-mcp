//! Is it another game the next time?

use std::cmp::Reverse;

use super::Run;
use crate::domain::monkey::{Look, Walked};

/// Less seen of a game says nothing about chance.
const ENOUGH_LOOKS: usize = 20;

/// Who was the first to begin a second game; if nobody did, who saw most.
pub fn quickest(runs: &[Run]) -> Option<&Run> {
    runs.iter().min_by_key(|run| {
        let again = run.walked.game(2).next();
        let began = again.map_or(u32::MAX, |look| look.step);
        (began, Reverse(run.walked.scenes.len()))
    })
}

/// Both were played with the same presses, at another time of the day.
pub fn chance(one: &Walked, other: &Walked) -> Option<String> {
    let reads_same = |a: &Look, b: &Look| a.scene == b.scene && a.says == b.says;
    // Little may be written on the screen, so the state counts too.
    let same =
        |a: &Look, b: &Look| reads_same(a, b) && a.state == b.state && a.picture == b.picture;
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

#[cfg(test)]
mod tests {
    use super::{super::tests::walked, *};

    #[test]
    fn the_same_game_again_is_told_unless_there_is_no_chance_in_it() {
        let told = |one: [usize; 2], other: [usize; 2], asked| {
            chance(&walked(one, asked), &walked(other, asked)).unwrap_or_default()
        };
        assert!(told([1, 2], [1, 2], true).starts_with("every fresh start"));
        assert_eq!(told([1, 1], [1, 1], false), "", "a puzzle");
        // Rocks that are drawn elsewhere, and neither in the state nor in words.
        let (one, mut other) = (walked([1, 2], true), walked([1, 2], true));
        for look in &mut other.looks {
            look.picture = look.step + 1;
        }
        assert_eq!(chance(&one, &other), None);
        assert!(told([1, 1], [2, 2], true).starts_with("the game after the end"));
        assert_eq!(told([1, 2], [3, 4], true), "", "another game each time");
    }
}
