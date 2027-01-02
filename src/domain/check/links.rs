//! Does what a player does in one activity matter in those after it?

use std::collections::BTreeSet;

use serde_json::Value;

use super::{Run, SCORES};
use crate::domain::monkey::{Hands, Look, Walked};

/// Whoever stays shorter only read a card.
const SHORTEST_STAY: u32 = 300;
/// Each is played another way in games of its own.
const MOST: usize = 4;
/// What came out of an activity, the time, and chance: they differ anyway, and nobody plays with them.
const RECORDS: [&str; 13] = [
    "total", "log", "result", "history", "summary", "best", "earned", "note", "time", "clock",
    "dice", "rng", "seed",
];

/// The activities of the game that somebody saw most of, in their order, and whose hands these were.
pub fn activities(runs: &[Run]) -> Option<(Hands, Vec<String>)> {
    let pressed = runs.iter().filter(|run| run.walked.hands != Hands::Nobody);
    pressed
        .map(|run| (run.walked.hands, played(&run.walked)))
        .max_by_key(|(_, all)| all.len())
        .filter(|(_, all)| all.len() > 1)
}

fn played(walked: &Walked) -> Vec<String> {
    let stays = walked.entries.windows(2).filter(|pair| {
        let [entry, next] = pair else { return false };
        // A card that waits, however long, is no activity: nothing moves in it.
        let moves = |look: &&Look| (entry.step..next.step).contains(&look.step);
        let states: BTreeSet<u32> = walked
            .looks
            .iter()
            .filter(moves)
            .map(|it| it.state)
            .collect();
        next.step - entry.step >= SHORTEST_STAY && states.len() > 2
    });
    let mut all: Vec<String> = Vec::new();
    // A loop, not a map: it looks at what it has.
    for pair in stays {
        if !all.contains(&pair[0].activity) && all.len() < MOST {
            all.push(pair[0].activity.clone());
        }
    }
    all
}

/// `played` are games in groups of `tries`: first as usual, then for each activity with other presses in it alone. Tells
/// when that never changed anything but the score where another activity began.
pub fn unlinked(activities: &[String], played: &[Option<Walked>], tries: usize) -> Option<String> {
    let (usual, others) = played.split_at_checked(tries)?;
    let links = activities.iter().zip(others.chunks(tries));
    let links: Vec<Link> = links
        .flat_map(|(activity, others)| usual.iter().zip(others).map(move |it| (activity, it)))
        // A game that failed is told elsewhere.
        .filter_map(|(activity, (usual, other))| Some((activity, usual.as_ref()?, other.as_ref()?)))
        .flat_map(|(activity, usual, other)| {
            let after = activities.iter().filter(move |it| *it != activity);
            after.filter_map(move |next| compare(activity, next, usual, other))
        })
        .collect();
    let is_alone = links.iter().all(|it| !it.is_linked) && links.iter().any(|it| it.score_differs);
    (links.len() > 1 && is_alone).then(told)
}

struct Link {
    is_linked: bool,
    score_differs: bool,
}

/// How `next` begins after `activity` was played in two ways; nothing when it did not come after it in both.
fn compare(activity: &str, next: &str, usual: &Walked, other: &Walked) -> Option<Link> {
    let begin = |walked: &Walked| {
        let after = walked
            .entries
            .iter()
            .skip_while(|it| it.activity != activity);
        after.skip(1).find(|it| it.activity == next).cloned()
    };
    let (one, two) = (begin(usual)?, begin(other)?);
    // Without a state only the words tell, and they may leave out what counts.
    if one.state.is_null() || two.state.is_null() {
        return None;
    }
    let (mut same, mut records_same) = (true, true);
    differences(&one.state, &two.state, false, &mut |is_record| {
        if is_record {
            records_same = false
        } else {
            same = false
        }
    });
    Some(Link {
        is_linked: !same || one.words != two.words,
        score_differs: !records_same,
    })
}

/// Calls `found` for each value that is not the same, and says whether it is a score or another record.
fn differences(one: &Value, two: &Value, is_record: bool, found: &mut impl FnMut(bool)) {
    match (one, two) {
        (Value::Object(one), Value::Object(two)) => {
            let names: BTreeSet<&String> = one.keys().chain(two.keys()).collect();
            for name in names {
                let (a, b) = (one.get(name), two.get(name));
                let none = Value::Null;
                differences(
                    a.unwrap_or(&none),
                    b.unwrap_or(&none),
                    is_record || is_a_record(name),
                    found,
                );
            }
        }
        (Value::Array(one), Value::Array(two)) if one.len() == two.len() => {
            for (a, b) in one.iter().zip(two) {
                differences(a, b, is_record, found);
            }
        }
        _ if one == two => {}
        _ => found(is_record),
    }
}

fn is_a_record(name: &str) -> bool {
    let name = name.to_lowercase();
    SCORES.iter().chain(&RECORDS).any(|it| name.contains(it))
}

fn told() -> String {
    "the activities do not matter for each other: played well or badly, one changed nothing where the next began but the score. Let it hand something on, for example:\n  - what is left over, burnt or broken is what the next one has to work with\n  - who was treated badly comes back later and has not forgotten it\n  - what is spent now is missing later: strength, light, fuel, a helper".to_owned()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{super::tests::run, *};
    use crate::domain::monkey::Entry;

    fn evening(coins: u32, stock: u32) -> Walked {
        let entry = |step, activity: &str, state| Entry {
            step,
            activity: activity.to_owned(),
            words: activity.to_owned(),
            state,
        };
        Walked {
            entries: vec![
                entry(0, "title", json!({ "coins": 0 })),
                entry(30, "grill", json!({ "coins": 0, "stock": 9 })),
                entry(
                    900,
                    "till",
                    json!({ "coins": coins, "stock": stock, "log": [coins] }),
                ),
            ],
            ..run(Hands::Keys, &["title", "play"], None).walked
        }
    }

    #[test]
    fn activities_are_linked_by_more_than_the_score() {
        let activities = ["grill", "till"].map(str::to_owned);
        let told = |others: [Walked; 2]| {
            let usual = [evening(5, 9), evening(6, 9)];
            let played: Vec<_> = usual.into_iter().chain(others).map(Some).collect();
            unlinked(&activities, &played, 2)
        };
        let only_coins = told([evening(1, 9), evening(2, 9)]);
        assert!(
            only_coins
                .unwrap()
                .starts_with("the activities do not matter")
        );
        assert_eq!(
            told([evening(1, 9), evening(2, 4)]),
            None,
            "less is left to sell"
        );
        assert_eq!(
            told([evening(5, 9), evening(6, 9)]),
            None,
            "nothing was played another way"
        );
    }
}
