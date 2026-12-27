//! Ways to play, dealt so that no two parts of a game feel the same, and a look at a plan: does it?
//!
//! Whoever invents five small games in a row invents one five times, most often "wait, then tap". So an idea is
//! placed by two things a player feels: what it asks of them, and what their hands do. Two ideas in one place are
//! the same game in another picture. (After the archives of quality-diversity search, such as MAP-Elites.)

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::random::mix;

const WAYS: &str = include_str!("ways.txt");
const TWISTS: &str = include_str!("twists.txt");
/// Ways to choose from for each part.
const CHOICES: usize = 3;
const MOST_PARTS: usize = 12;

/// What a way of playing asks of the player, in groups that feel related.
const ASKS: [(&str, &[&str]); 5] = [
    (
        "body",
        &["timing", "rhythm", "aim", "steer", "balance", "stealth"],
    ),
    ("head", &["memory", "search", "logic", "space", "plan"]),
    ("daring", &["risk"]),
    ("people", &["people", "words", "care", "trade"]),
    ("making", &["express", "craft"]),
];
/// What the hands do.
const HANDS: [&str; 12] = [
    "tap", "hold", "swipe", "drag", "draw", "two", "move", "pick", "place", "type", "speak",
    "watch",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Way {
    pub name: &'static str,
    pub asks: &'static str,
    pub hands: &'static str,
    /// A part of a minute, a loop of minutes, or a whole game.
    pub size: &'static str,
    pub does: &'static str,
    pub choice: &'static str,
    pub seen_in: &'static str,
}

impl fmt::Display for Way {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}, {}]: {}. To decide: {} (seen in {})",
            self.name, self.asks, self.hands, self.does, self.choice, self.seen_in
        )
    }
}

/// All that are known.
pub fn ways() -> Vec<Way> {
    lines(WAYS).filter_map(way).collect()
}

fn lines(text: &'static str) -> impl Iterator<Item = &'static str> {
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

fn way(line: &'static str) -> Option<Way> {
    let mut fields = line.split(" | ");
    let mut next = || fields.next();
    Some(Way {
        name: next()?,
        asks: next()?,
        hands: next()?,
        size: next()?,
        does: next()?,
        choice: next()?,
        seen_in: next()?,
    })
}

/// What to deal.
#[derive(Debug, Clone, Default)]
pub struct Wish {
    /// What the game is about.
    pub about: String,
    /// Its activities, each to get a way of its own. Empty: ideas for the whole game.
    pub parts: Vec<String>,
    /// Words of `asks` or `hands` that are not wanted.
    pub avoid: Vec<String>,
    pub seed: u64,
}

#[derive(Debug)]
pub struct Dealt {
    pub part: String,
    /// The first ones of all parts are the most different from each other.
    pub ways: Vec<Way>,
    /// Makes any of them another game.
    pub twist: &'static str,
}

impl fmt::Display for Dealt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.part.is_empty() {
            writeln!(f, "{}", self.part)?;
        }
        for (i, way) in self.ways.iter().enumerate() {
            writeln!(f, "  {}. {way}", i + 1)?;
        }
        writeln!(f, "  twist: {}", self.twist)
    }
}

/// As a page to read, with what to do next.
pub fn told(dealt: &[Dealt]) -> String {
    let all: Vec<_> = dealt.iter().map(ToString::to_string).collect();
    format!(
        "{}\nBend one of each to fit the story, in one sentence: what do the hands do, what is there to decide? Then compare the plan, and build one until it is fun (guide: ideas). Another seed gives others.",
        all.join("\n")
    )
}

/// The same wish and seed give the same ideas; another seed gives others.
pub fn deal(wish: &Wish) -> Result<Vec<Dealt>> {
    ensure!(
        wish.parts.len() <= MOST_PARTS,
        "at most {MOST_PARTS} parts at once"
    );
    for word in &wish.avoid {
        known(word)?;
    }
    let is_whole = wish.parts.is_empty();
    let parts = if is_whole {
        vec![String::new(); 5]
    } else {
        wish.parts.clone()
    };
    let mut left: Vec<Way> = ways()
        .into_iter()
        .filter(|way| (way.size == "game") == is_whole || (!is_whole && way.size == "loop"))
        .filter(|way| {
            !wish
                .avoid
                .iter()
                .any(|word| word == way.asks || word == way.hands)
        })
        .collect();
    let mut hands: Vec<Vec<Way>> = vec![Vec::new(); parts.len()];
    // A loop, not a map: each choice depends on what is dealt already.
    for round in 0..CHOICES {
        let mut dealt: Vec<Way> = Vec::new();
        for (part, own) in parts.iter().zip(&mut hands) {
            let words = words(&format!(
                "{part} {}",
                if is_whole { &wish.about } else { "" }
            ));
            let best = left
                .iter()
                .enumerate()
                .min_by_key(|(_, way)| {
                    let cost = 4 * alike(way, &dealt) + 3 * alike(way, own);
                    let fits = u32::from(round > 0 && fits(way, &words));
                    (
                        cost - fits.min(cost),
                        mix(wish.seed ^ mix(name_number(way.name))),
                    )
                })
                .map(|(i, _)| i)
                .context("too much is avoided: nothing is left to deal")?;
            let way = left.swap_remove(best);
            dealt.push(way);
            own.push(way);
        }
    }
    let twists: Vec<_> = lines(TWISTS).collect();
    let mut order: Vec<_> = (0..twists.len()).collect();
    order.sort_by_key(|i| mix(wish.seed ^ mix(*i as u64 + 1000)));
    Ok(parts
        .into_iter()
        .zip(hands)
        .zip(order)
        .map(|((part, ways), twist)| Dealt {
            part,
            ways,
            twist: twists[twist].split(" |").next().unwrap_or_default(),
        })
        .collect())
}

/// How much of what the player feels was there before: the same demand counts most.
fn alike(way: &Way, others: &[Way]) -> u32 {
    others
        .iter()
        .map(|other| {
            2 * u32::from(way.asks == other.asks)
                + u32::from(way.hands == other.hands)
                + u32::from(group(way.asks) == group(other.asks))
        })
        .sum()
}

fn group(asks: &str) -> Option<&'static str> {
    ASKS.iter()
        .find(|(_, all)| all.contains(&asks))
        .map(|(name, _)| *name)
}

fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphabetic())
        .filter(|word| word.len() > 3)
        .map(str::to_lowercase)
        .collect()
}

fn fits(way: &Way, wanted: &BTreeSet<String>) -> bool {
    let own = words(&format!("{} {} {}", way.name, way.does, way.seen_in));
    !own.is_disjoint(wanted)
}

fn name_number(name: &str) -> u64 {
    name.bytes().fold(7, |n, byte| mix(n ^ u64::from(byte)))
}

fn known(word: &str) -> Result<()> {
    let mut all = ASKS.iter().flat_map(|(_, all)| *all).chain(&HANDS);
    ensure!(
        all.clone().any(|it| *it == word),
        "{word} is not one of {}",
        all.by_ref().copied().collect::<Vec<_>>().join(", ")
    );
    Ok(())
}

/// What somebody wants to build.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub parts: Vec<Planned>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planned {
    pub name: String,
    pub asks: String,
    pub hands: String,
    /// What the player has to decide in it.
    #[serde(default)]
    pub choice: String,
}

impl Plan {
    pub fn read(text: &str) -> Result<Self> {
        let plan: Self = serde_json::from_str(text).context(
            r#"a plan is {"parts": [{"name": "heavy bag", "asks": "timing", "hands": "tap", "choice": "..."}]}"#,
        )?;
        ensure!(!plan.parts.is_empty(), "the plan has no parts");
        for part in &plan.parts {
            known(&part.asks).with_context(|| format!("`asks` of {}", part.name))?;
            known(&part.hands).with_context(|| format!("`hands` of {}", part.name))?;
        }
        Ok(plan)
    }

    /// Why a player would say "again the same". Empty means the parts differ.
    pub fn findings(&self) -> Vec<String> {
        let mut findings = Vec::new();
        let mut places: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
        let (mut asks, mut hands) = (BTreeMap::new(), BTreeMap::new());
        for part in &self.parts {
            places
                .entry((&part.asks, &part.hands))
                .or_default()
                .push(&part.name);
            *asks.entry(part.asks.as_str()).or_insert(0) += 1;
            *hands.entry(part.hands.as_str()).or_insert(0) += 1;
        }
        for ((asks, hands), names) in &places {
            if names.len() > 1 {
                findings.push(format!(
                    "{} are one game in {} pictures: all ask for {asks} with {hands}. Keep the best, and deal another way for the rest",
                    names.join(", "),
                    names.len()
                ));
            }
        }
        let all = self.parts.len();
        if all >= 3 {
            for (what, counts) in [("ask for", &asks), ("are played with", &hands)] {
                for (word, count) in counts {
                    if count * 2 > all {
                        findings.push(format!("{count} of {all} parts {what} {word}"));
                    }
                }
            }
            let groups: BTreeSet<_> = self.parts.iter().filter_map(|it| group(&it.asks)).collect();
            if groups.len() == 1 {
                findings.push(format!(
                    "every part is for the {}; add one of another kind: {}",
                    groups.first().unwrap_or(&""),
                    ASKS.map(|(name, _)| name).join(", ")
                ));
            }
        }
        findings.extend(
            self.parts
                .iter()
                .filter(|part| part.choice.trim().is_empty())
                .map(|part| {
                    format!(
                        "{}: nothing to decide. What could a clever player do differently from a quick one?",
                        part.name
                    )
                }),
        );
        findings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_is_whole_and_uses_the_known_words() {
        let all = ways();
        assert_eq!(all.len(), lines(WAYS).count());
        assert!(all.len() >= 140);
        let names: BTreeSet<_> = all.iter().map(|it| it.name).collect();
        assert_eq!(names.len(), all.len(), "two ways have one name");
        for way in &all {
            assert!(group(way.asks).is_some(), "{way:?}");
            assert!(HANDS.contains(&way.hands), "{way:?}");
            assert!(["part", "loop", "game"].contains(&way.size), "{way:?}");
            assert!(!way.does.is_empty() && !way.choice.is_empty() && !way.seen_in.is_empty());
        }
        let kinds: BTreeSet<_> = all.iter().map(|it| it.asks).collect();
        assert_eq!(
            kinds.len(),
            ASKS.iter().map(|(_, all)| all.len()).sum::<usize>()
        );
    }

    fn five(seed: u64) -> Wish {
        Wish {
            about: "a boxing gym".to_owned(),
            parts: ["bag", "rope", "barbell", "work", "match"]
                .map(str::to_owned)
                .to_vec(),
            seed,
            ..Wish::default()
        }
    }

    #[test]
    fn no_two_parts_get_the_same_game() {
        for seed in 0..300 {
            let dealt = deal(&five(seed)).unwrap();
            let mut names = BTreeSet::new();
            for round in 0..CHOICES {
                let row: Vec<_> = dealt.iter().map(|it| it.ways[round]).collect();
                let asks: BTreeSet<_> = row.iter().map(|it| it.asks).collect();
                let hands: BTreeSet<_> = row.iter().map(|it| it.hands).collect();
                assert_eq!((asks.len(), hands.len()), (5, 5), "seed {seed}: {row:?}");
                names.extend(row.iter().map(|it| it.name));
            }
            assert_eq!(names.len(), 15, "seed {seed} deals one twice");
            let twists: BTreeSet<_> = dealt.iter().map(|it| it.twist).collect();
            assert_eq!(twists.len(), 5);
        }
    }

    #[test]
    fn another_seed_gives_others_and_all_come_up() {
        let names = |seed| -> Vec<_> {
            let dealt = deal(&five(seed)).unwrap();
            dealt
                .iter()
                .flat_map(|it| &it.ways)
                .map(|it| it.name)
                .collect()
        };
        assert_eq!(names(1), names(1));
        assert_ne!(names(1), names(2));
        let seen: BTreeSet<_> = (0..400).flat_map(names).collect();
        let small = ways().iter().filter(|it| it.size != "game").count();
        assert_eq!(seen.len(), small, "some are never dealt");
        let whole = deal(&Wish::default()).unwrap();
        assert!(
            whole
                .iter()
                .flat_map(|it| &it.ways)
                .all(|it| it.size == "game")
        );
    }

    #[test]
    fn what_is_avoided_does_not_come() {
        let mut wish = five(3);
        wish.avoid = vec!["timing".to_owned(), "tap".to_owned()];
        let dealt = deal(&wish).unwrap();
        let mut all = dealt.iter().flat_map(|it| &it.ways);
        assert!(all.all(|it| it.asks != "timing" && it.hands != "tap"));
        wish.avoid = vec!["tapping".to_owned()];
        let error = deal(&wish).unwrap_err().to_string();
        assert!(error.starts_with("tapping is not one of timing"), "{error}");
    }

    #[test]
    fn four_times_the_same_game_is_told() {
        // The plan of a real boxing game whose player called it boring.
        let same = Plan::read(
            r#"{"parts": [
                {"name": "bag", "asks": "timing", "hands": "tap"}, {"name": "rope", "asks": "timing", "hands": "tap"},
                {"name": "barbell", "asks": "balance", "hands": "hold"}, {"name": "water", "asks": "timing", "hands": "hold"}]}"#,
        )
        .unwrap()
        .findings();
        assert_eq!(same.len(), 1 + 1 + 1 + 4, "{same:#?}");
        assert!(same[0].starts_with("bag, rope are one game in 2 pictures"));
        let good = Plan::read(
            r#"{"parts": [
                {"name": "match", "asks": "people", "hands": "swipe", "choice": "feint or strike"},
                {"name": "chicken", "asks": "steer", "hands": "move", "choice": "cut off the way"},
                {"name": "weights", "asks": "risk", "hands": "place", "choice": "one more plate"}]}"#,
        );
        assert_eq!(good.unwrap().findings(), [""; 0]);
        assert!(Plan::read(r#"{"parts": []}"#).is_err());
    }
}
