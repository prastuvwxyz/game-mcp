//! Where does the player choose? Known by what followed a touch, as a word on a canvas does not say it is a button.

use std::collections::BTreeMap;

use serde_json::Value;

use super::{Run, ends::activity};
use crate::domain::monkey::{Look, button};

/// A word touched less often says nothing.
const ENOUGH_TOUCHES: usize = 3;
/// A button does something in so many of a hundred touches,
const WORKS: usize = 60;
/// and so many more than a touch beside it.
const MORE: usize = 30;
const LONGEST_NAME: usize = 20;
/// More at once is a list, such as a shelf, and no choice between ways to play.
const MOST: usize = 4;
/// What games call the number that a player wants more of.
const SCORES: [&str; 8] = [
    "score", "coins", "money", "points", "gold", "cash", "profit", "stars",
];

/// How often a touch was followed by other words on the screen.
#[derive(Default)]
struct Touches {
    all: usize,
    worked: usize,
}

impl Touches {
    fn add(&mut self, worked: bool) {
        self.all += 1;
        self.worked += usize::from(worked);
    }

    fn share(&self) -> usize {
        self.worked * 100 / self.all.max(1)
    }
}

/// Each activity with two buttons or more, and the command that compares them.
pub fn choices(runs: &[Run]) -> Vec<String> {
    let mut buttons: BTreeMap<String, BTreeMap<&str, Touches>> = BTreeMap::new();
    let mut beside: BTreeMap<String, Touches> = BTreeMap::new();
    let looks = runs.iter().flat_map(|run| run.walked.looks.windows(2));
    // A loop, not a map: it fills two lists.
    for pair in looks {
        let [before, after] = pair else { continue };
        let place = activity(before);
        // One that leaves the activity, such as `Done`, is no choice in it.
        let stays = activity(after) == place;
        let worked = stays && words(before) != words(after);
        match before.touched.as_deref().map(button) {
            Some(name) if is_name(name) => {
                let known = buttons.entry(place).or_default();
                known.entry(name).or_default().add(worked);
            }
            _ => beside.entry(place).or_default().add(worked),
        }
    }
    let score = score(runs);
    buttons
        .into_iter()
        .filter_map(|(place, known)| {
            let usual = beside.get(&place).map_or(0, Touches::share);
            let names: Vec<&str> = known
                .into_iter()
                .filter(|(_, it)| it.all >= ENOUGH_TOUCHES && it.share() >= WORKS.max(usual + MORE))
                .map(|(name, _)| name)
                .collect();
            (2..=MOST)
                .contains(&names.len())
                .then(|| told(&place, &names, score))
        })
        .collect()
}

/// Without the numbers, as a clock changes them anyway.
fn words(look: &Look) -> String {
    look.says.chars().filter(|c| !c.is_ascii_digit()).collect()
}

/// The page chose these words and they go into a command, so only plain ones; and a button is short.
fn is_name(name: &str) -> bool {
    let is_plain = |c: char| c.is_alphanumeric() || c == ' ';
    name.chars().any(char::is_alphabetic)
        && name.chars().all(is_plain)
        && name.chars().count() <= LONGEST_NAME
}

/// The number in the state that counts, when it has a usual name.
fn score(runs: &[Run]) -> Option<&'static str> {
    let states = || runs.iter().map(|run| &run.report.state);
    let has = |name: &&str| states().any(|it| it.get(name).is_some_and(Value::is_number));
    SCORES.into_iter().find(has)
}

fn told(place: &str, names: &[&str], score: Option<&str>) -> String {
    format!(
        "in {place:?} the player chooses: {}. Does it matter, or is one always right? game-mcp check <folder> --choices \"{}\" --score {}",
        names.join(", "),
        names.join(","),
        score.unwrap_or("<the number in the state that a player wants more of>")
    )
}

#[cfg(test)]
mod tests {
    use super::{super::tests::run, *};
    use crate::domain::monkey::Hands;

    /// Each touch, and whether another guest came after it.
    fn touched(all: &[(&str, bool)]) -> Vec<String> {
        let mut guest = 0;
        let look = |(step, (name, works)): (usize, &(&str, bool))| {
            let says = format!("Till Time {step} Guest {}", ["Ann", "Bo"][guest % 2]);
            guest += usize::from(*works);
            Look {
                step: step as u32,
                scene: Some("play".to_owned()),
                heading: "Till".to_owned(),
                says,
                touched: (!name.is_empty()).then(|| (*name).to_owned()),
                state: 0,
                game: 1,
            }
        };
        let mut run = run(Hands::Fingers, &["title", "play"], None);
        run.walked.looks = all.iter().enumerate().map(look).collect();
        choices(&[run])
    }

    #[test]
    fn buttons_are_told_from_other_words_by_what_a_touch_does() {
        let round = [
            ("Take (T)", true),
            ("", false),
            ("Refuse (R)", true),
            ("Time 30", false),
            ("", false),
        ];
        let told = touched(&round.repeat(4));
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(told[0].contains("--choices \"Refuse,Take\""), "{told:?}");
        // One button is no choice, and where everything moves by itself nothing can be said.
        assert_eq!(touched(&round[..2].repeat(8)), [""; 0]);
        let moves = [("Take", true), ("", true), ("Refuse", true)];
        assert_eq!(touched(&moves.repeat(6)), [""; 0]);
    }

    #[test]
    fn what_a_page_writes_does_not_get_into_a_command() {
        let round = [
            ("Take", true),
            ("x\"; rm -rf .", true),
            ("$(id)", true),
            ("", false),
        ];
        assert_eq!(touched(&round.repeat(4)), [""; 0]);
    }
}
