//! Can the words on the screen be read?

use std::collections::BTreeMap;

use super::{Run, called};
use crate::domain::monkey::Hands;

/// Words that move come over the side for a moment. Those that stay so are seen again and again.
const STAYS: u32 = 4;
const MOST_NAMED: usize = 4;

/// Words that run off the screen of a phone; or, when it has none, of a computer.
pub fn cut_off(runs: &[Run]) -> Option<String> {
    let hands = [Hands::Fingers, Hands::Keys];
    hands.into_iter().find_map(|hands| told(hands, runs))
}

fn told(hands: Hands, runs: &[Run]) -> Option<String> {
    let mut all: BTreeMap<&String, u32> = BTreeMap::new();
    // A loop, not a map: it adds up several games.
    for run in runs.iter().filter(|run| run.walked.hands == hands) {
        for (says, count) in &run.walked.cut {
            *all.entry(says).or_default() += count;
        }
    }
    all.retain(|_, count| *count >= STAYS);
    let named: Vec<_> = all
        .keys()
        .take(MOST_NAMED)
        .map(|it| format!("{it:?}"))
        .collect();
    let more = match all.len().saturating_sub(MOST_NAMED) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let (_, (width, height)) = called(hands);
    (!named.is_empty()).then(|| {
        format!(
            "at {width}x{height} these words run off the side of the screen: {}{more}. Break the line or make it smaller",
            named.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::{super::tests::run, *};

    #[test]
    fn words_that_stay_cut_off_are_told_and_those_that_pass_are_not() {
        let cut = |hands, words: &[(&str, u32)]| {
            let mut run = run(hands, &["title", "play"], None);
            let words = words
                .iter()
                .map(|(says, count)| ((*says).to_owned(), *count));
            run.walked.cut = words.collect();
            run
        };
        let load = ("Load the cart before it rains", 9);
        let runs = [
            cut(Hands::Keys, &[load]),
            cut(Hands::Fingers, &[load, ("+ coins", 1)]),
        ];
        let told = cut_off(&runs).unwrap();
        assert!(
            told.starts_with("at 390x844 these words run off the side"),
            "{told}"
        );
        assert!(
            told.contains("Load the cart") && !told.contains("coins"),
            "{told}"
        );
        assert_eq!(cut_off(&[cut(Hands::Fingers, &[("+ coins", 3)])]), None);
    }
}
