//! Ways to play, dealt so that no two parts of a game feel the same, and a look at a plan: does it?
//!
//! Whoever invents five small games in a row invents one five times, most often "wait, then tap". So an idea is
//! placed by two things a player feels: what it asks of them, and what their hands do. Two ideas in one place are
//! the same game in another picture. (After the archives of quality-diversity search, such as MAP-Elites.)
//!
//! One activity alone can be many games: `activities.txt` has how real games play it, and each genre puts the pressure
//! somewhere else.

mod genre;
mod ready;
mod start;
mod worn;

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    sync::LazyLock,
};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use super::random::mix;
pub use genre::{Genre, genre, genres};
pub use start::files;
pub use worn::worn_out;

const WAYS: &str = include_str!("ways.txt");
const TWISTS: &str = include_str!("twists.txt");
const ACTIVITIES: &str = include_str!("activities.txt");
/// Ways to choose from for each part, and for a part that is asked for alone.
const CHOICES: usize = 3;
const ALONE: usize = 8;
pub const MOST_CHOICES: usize = 16;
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
    /// Its own, or that of the activity it plays.
    pub name: &'static str,
    pub is_activity: bool,
    pub asks: &'static str,
    pub hands: &'static str,
    /// Needs other people, a voice or the whole body.
    pub is_together: bool,
    /// What everybody makes first.
    pub is_worn_out: bool,
    /// A part of a minute, a loop of minutes, or a whole game.
    pub size: &'static str,
    pub does: &'static str,
    pub choice: &'static str,
    pub seen_in: &'static str,
    /// A file of `kit/` that plays so already.
    pub copy: &'static str,
}

impl fmt::Display for Way {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.is_activity {
            write!(f, "{} ", self.name)?;
        }
        write!(
            f,
            "[{}, {}]: {}. To decide: {}",
            self.asks,
            self.hands,
            self.does,
            self.choice.trim_end_matches('.')
        )?;
        if !self.copy.is_empty() {
            return write!(f, " (plays already, copy {})", self.copy);
        }
        if self.seen_in.is_empty() {
            return Ok(());
        }
        write!(f, " (seen in {})", self.seen_in)
    }
}

/// All that are known.
pub fn ways() -> &'static [Way] {
    static ALL: LazyLock<Vec<Way>> = LazyLock::new(|| lines(WAYS).filter_map(way).collect());
    &ALL
}

fn lines(text: &'static str) -> impl Iterator<Item = &'static str> {
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

/// `& ` in front marks what one player at a phone cannot play.
fn marked(line: &'static str) -> (bool, &'static str) {
    line.strip_prefix("& ")
        .map_or((false, line), |rest| (true, rest))
}

fn way(line: &'static str) -> Option<Way> {
    let (is_together, line) = marked(line);
    let fields: Vec<_> = line.split(" | ").collect();
    let [name, asks, hands, size, does, choice, seen_in] = fields[..] else {
        return None;
    };
    Some(Way {
        name,
        is_activity: false,
        is_together,
        is_worn_out: is_worn_out(asks, hands, does, choice),
        asks,
        hands,
        size,
        does,
        choice,
        seen_in,
        copy: "",
    })
}

/// An activity, other words for it, and how games play it.
#[derive(Debug)]
pub struct Activity {
    pub name: &'static str,
    words: BTreeSet<String>,
    pub ways: Vec<Way>,
}

pub fn activities() -> &'static [Activity] {
    static ALL: LazyLock<Vec<Activity>> = LazyLock::new(read_activities);
    &ALL
}

fn read_activities() -> Vec<Activity> {
    let mut all: Vec<Activity> = Vec::new();
    // A loop, not a map: a line belongs to the last title before it.
    for line in lines(ACTIVITIES) {
        if let Some((name, others)) = line.strip_prefix("= ").and_then(|it| it.split_once(':')) {
            all.push(Activity {
                name,
                words: words(&format!("{name} {others}")),
                ways: Vec::new(),
            });
        } else if let Some(activity) = all.last_mut() {
            activity.ways.extend(played(activity.name, line));
        }
    }
    all
}

/// `asks | hands | does | choice | seen in | source`
fn played(name: &'static str, line: &'static str) -> Option<Way> {
    let (is_together, line) = marked(line);
    let fields: Vec<_> = line.split(" | ").collect();
    let [asks, hands, does, choice, seen_in, _source] = fields[..] else {
        return None;
    };
    Some(Way {
        name,
        is_activity: true,
        is_together,
        is_worn_out: is_worn_out(asks, hands, does, choice),
        asks,
        hands,
        size: "part",
        does,
        choice,
        seen_in: if seen_in == "-" { "" } else { seen_in },
        copy: "",
    })
}

/// The activity that a part of a game is about: `the heavy bag` is boxing.
fn activity_of(part: &str) -> Option<&'static Activity> {
    let wanted = words(part);
    let score = |it: &Activity| {
        wanted
            .iter()
            .filter(|word| it.words.iter().any(|own| is_same_word(word, own)))
            .count()
    };
    activities()
        .iter()
        .rev()
        .max_by_key(|it| score(it))
        .filter(|it| score(it) > 0)
}

/// `fry` is `frying` and `mop` is `mopping`, but `fire` is not `fireworks`, and `car` is not `card`.
fn is_same_word(a: &str, b: &str) -> bool {
    let others = plain(b);
    plain(a).iter().any(|word| others.contains(word))
}

/// What the word may be without its ending: `baking` is `bak` or `bake`, `mopping` is `mopp`, `moppe` or `mop`.
fn plain(word: &str) -> Vec<String> {
    let mut all = vec![word.to_owned()];
    for ending in ["ing", "ers", "er", "ed", "es", "s"] {
        let Some(short) = word.strip_suffix(ending).filter(|it| it.len() > 2) else {
            continue;
        };
        all.extend([short.to_owned(), format!("{short}e")]);
        if let Some(start) = short.strip_suffix('i') {
            all.push(format!("{start}y"));
        }
        let mut last = short.chars().rev();
        if last.next() == last.next() {
            all.push(short[..short.len() - 1].to_owned());
        }
    }
    all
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
    /// The genre of the game. Without one, a single part is shown in many.
    pub genre: Option<String>,
    /// Also ways that need other people, a voice or the whole body.
    pub is_together: bool,
    /// How many ways for each part.
    pub many: Option<usize>,
    pub seed: u64,
}

#[derive(Debug)]
pub struct Dealt {
    pub part: String,
    /// No activity we know: its ways are for anything.
    pub is_unknown: bool,
    /// The first ones of all parts are the most different from each other.
    pub ways: Vec<Way>,
    /// For each way a genre that asks the same, when the wish names none.
    pub genres: Vec<&'static Genre>,
    /// Makes any of them another game.
    pub twist: &'static str,
}

impl fmt::Display for Dealt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.part.is_empty() {
            writeln!(f, "{}", self.part)?;
        }
        if self.is_unknown {
            writeln!(
                f,
                "  (no activity we know, so these are ways for anything; try a plain English word for what the player does, such as cooking)"
            )?;
        }
        for (i, way) in self.ways.iter().enumerate() {
            writeln!(f, "  {}. {way}", i + 1)?;
            if let Some(genre) = self.genres.get(i) {
                writeln!(f, "     as {}: {}", genre.name, genre.tension)?;
            }
        }
        writeln!(f, "  twist: {}", self.twist)
    }
}

/// What is dealt, as a page to read.
pub fn page(wish: &Wish) -> Result<String> {
    let genre = wish.genre.as_deref().map(genre).transpose()?;
    Ok(told(&deal(wish)?, genre))
}

/// With what to do next: for several parts a plan to build from, as whoever only gets a choice often takes none.
fn told(dealt: &[Dealt], genre: Option<&Genre>) -> String {
    let all: Vec<_> = dealt.iter().map(ToString::to_string).collect();
    let next = if dealt.len() > 1 && !dealt[0].part.is_empty() {
        format!(
            "Your plan, the first way of each part. Save it as plan.json before you write any code:\n\n{}\n\nBend each `does` to your story, but keep what it asks and what the hands do. Fill in `gives`: what this part makes that the next one uses. You may take another way from above, not one that came to your mind first. Then `game-mcp ideas --check plan.json`, and build what the plan says (guide: ideas).{}",
            plan(dealt),
            to_copy(dealt)
        )
    } else {
        "Bend one of each to fit the story, in one sentence: what do the hands do, what is there to decide? Then compare the plan, and build one until it is fun (guide: ideas). Another seed gives others.".to_owned()
    };
    format!(
        "{}{}\n{next}",
        genre.map_or_else(String::new, |it| format!("{it}\n")),
        all.join("\n")
    )
}

/// What plays already: how to take it, and what of it is not in the plan.
fn to_copy(dealt: &[Dealt]) -> String {
    let is_planned = |way: &Way| dealt.iter().any(|it| it.ways[0].copy == way.copy);
    let others: Vec<_> = ready::all()
        .filter(|way| !is_planned(way))
        .map(|way| format!("\n- {}: {}", way.copy, way.does))
        .collect();
    let others = if others.is_empty() {
        String::new()
    } else {
        format!(
            "\n\nAlso ready to copy, when one fits a part better:{}",
            others.join("")
        )
    };
    format!(
        "\n\nA part with `copy` plays already, and its choice was measured. Take it with `game-mcp guide <file> --copy-to <game folder>`, give it your own words, picture and numbers, and do not write it anew (guide: parts).{others}"
    )
}

/// The files of `kit/` that the plan is made from.
pub fn copies(dealt: &[Dealt]) -> impl Iterator<Item = &'static str> {
    let first = dealt.iter().filter_map(|it| it.ways.first());
    first.map(|way| way.copy).filter(|copy| !copy.is_empty())
}

/// The first way of each part, as `Plan` reads it.
pub fn plan(dealt: &[Dealt]) -> String {
    let part = |it: &Dealt| {
        let way = it.ways.first()?;
        let text = |text: &str| serde_json::Value::from(text).to_string();
        Some(format!(
            r#"  {{"name": {}, "asks": "{}", "hands": "{}",
   "does": {},
   "choice": {},{}
   "gives": ""}}"#,
            text(&it.part),
            way.asks,
            way.hands,
            text(way.does),
            text(way.choice),
            if way.copy.is_empty() {
                String::new()
            } else {
                format!("\n   \"copy\": \"{}\",", way.copy)
            }
        ))
    };
    let parts: Vec<_> = dealt.iter().filter_map(part).collect();
    format!("{{\"parts\": [\n{}\n]}}", parts.join(",\n"))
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
    let genre = wish.genre.as_deref().map(genre).transpose()?;
    let is_alone = wish.parts.len() == 1;
    let many = wish.many.unwrap_or(if is_alone { ALONE } else { CHOICES });
    ensure!(
        (1..=MOST_CHOICES).contains(&many),
        "1 to {MOST_CHOICES} ways for each part"
    );
    let is_whole = wish.parts.is_empty();
    let parts = if is_whole {
        vec![String::new(); 5]
    } else {
        wish.parts.clone()
    };
    let is_wanted = |way: &Way| {
        let is_avoided = |word: &String| word == way.asks || word == way.hands;
        (wish.is_together || !way.is_together) && !wish.avoid.iter().any(is_avoided)
    };
    let mut left: Vec<Way> = ways()
        .iter()
        .copied()
        .filter(|way| (way.size == "game") == is_whole || (!is_whole && way.size == "loop"))
        .filter(is_wanted)
        .collect();
    let activities: Vec<_> = parts.iter().map(|part| activity_of(part)).collect();
    let names: Vec<_> = activities.iter().map(|it| it.map(|it| it.name)).collect();
    let ready = if is_whole {
        vec![None; parts.len()]
    } else {
        // The story counts too, as few think of another seed.
        let seed = wish.seed ^ name_number(&wish.about);
        ready::share_out(&names, seed, is_wanted)
    };
    // Known from the start, so that no part before them gets the same.
    let mut promised: Vec<Way> = ready.iter().copied().flatten().collect();
    let mut hands: Vec<(Vec<Way>, Vec<Way>)> = activities
        .iter()
        .zip(ready)
        .map(|(activity, ready)| {
            let played = activity.map_or_else(Vec::new, |it| it.ways.clone());
            let played = played.into_iter().filter(is_wanted);
            (ready.into_iter().chain(played).collect(), Vec::new())
        })
        .collect();
    // A loop, not a map: each choice depends on what is dealt already.
    for _ in 0..many {
        let mut dealt = std::mem::take(&mut promised);
        for (played, own) in &mut hands {
            let cost = |way: &Way| {
                let asked = genre.is_none_or(|it| it.asks.iter().any(|word| word == way.asks));
                let alike = 4 * alike(way, &dealt) + 3 * alike(way, own);
                // How games play this very thing comes first, but not a second time the same.
                let other = 8 * u32::from(!way.is_activity)
                    + 10 * u32::from(!asked)
                    + 6 * u32::from(way.is_worn_out);
                // One that plays already comes before all others.
                let is_new = way.copy.is_empty();
                (
                    is_new,
                    alike + other,
                    mix(wish.seed ^ mix(name_number(way.does))),
                )
            };
            let best = |from: &[Way]| {
                let all = from.iter().enumerate();
                all.map(|(i, way)| (cost(way), i)).min()
            };
            let (here, any) = (best(played), best(&left));
            let way = match (here, any) {
                (Some((cost, i)), other) if other.is_none_or(|(least, _)| cost <= least) => {
                    played.swap_remove(i)
                }
                (_, Some((_, i))) => left.swap_remove(i),
                _ => bail!(
                    "there are not so many ways: ask for fewer with `many`, for fewer parts, or avoid less"
                ),
            };
            if way.copy.is_empty() {
                dealt.push(way);
            }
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
        .map(|((part, (_, ways)), twist)| Dealt {
            is_unknown: !is_whole && activity_of(&part).is_none(),
            part,
            genres: if genre.is_none() && (is_alone || is_whole) {
                genres_for(&ways, wish.seed)
            } else {
                Vec::new()
            },
            ways,
            twist: twists[twist].split(" |").next().unwrap_or_default(),
        })
        .collect())
}

/// What whoever has no idea makes, such as a press at the right moment. It is dealt last.
fn is_worn_out(asks: &str, hands: &str, does: &str, choice: &str) -> bool {
    let is_press = asks == "timing" && ["tap", "hold"].contains(&hands);
    is_press || worn_out(&format!("{does} {choice}")).next().is_some()
}

/// For each way another genre, one that asks the same as long as there is one left.
fn genres_for(ways: &[Way], seed: u64) -> Vec<&'static Genre> {
    let mut left: Vec<_> = genres().iter().collect();
    left.sort_by_key(|it| mix(seed ^ mix(name_number(&it.name))));
    let place = |left: &[&Genre], way: &Way| {
        let rank = |it: &Genre| it.asks.iter().position(|word| word == way.asks);
        let fitting = left.iter().enumerate();
        fitting
            .min_by_key(|(i, it)| (rank(it).unwrap_or(usize::MAX), *i))
            .map_or(0, |(i, _)| i)
    };
    ways.iter()
        .map(|way| {
            let i = place(&left, way);
            left.remove(i)
        })
        .collect()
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
        .filter(|word| word.len() > 2)
        .map(str::to_lowercase)
        .collect()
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
    /// What the player does, in one sentence.
    #[serde(default)]
    pub does: String,
    /// What the player has to decide in it.
    #[serde(default)]
    pub choice: String,
    /// What it makes that the next part uses.
    #[serde(default)]
    pub gives: String,
    /// The file of `kit/` it is made from.
    #[serde(default)]
    pub copy: String,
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
        for part in &self.parts {
            // No name in a command: the plan may be a stranger's, and a command is there to be copied.
            findings.extend(worn_out(&format!("{} {}", part.does, part.choice)).map(|worn| {
                format!(
                    "{}: \"{}\" is what everybody makes first. Build something else, for example: {}",
                    part.name,
                    worn.what,
                    worn.instead.join("; or ")
                )
            }));
        }
        findings.extend(self.played_already());
        // The last one gives the result.
        let before_last = self.parts.iter().take(all - 1);
        let alone: Vec<_> = before_last
            .filter(|part| part.gives.trim().is_empty())
            .map(|part| part.name.as_str())
            .collect();
        if !alone.is_empty() {
            findings.push(format!(
                "nothing comes out of {} that the next part uses: say it in `gives`, or they are games beside each other",
                alone.join(", ")
            ));
        }
        findings
    }

    /// Where a part is made anew that could be copied. Whoever copies one knows of them, and may write the rest.
    fn played_already(&self) -> Option<String> {
        let is_game = self.parts.len() >= ready::SEVERAL;
        if !is_game || self.parts.iter().any(|it| !it.copy.is_empty()) {
            return None;
        }
        self.parts.iter().find_map(|part| {
            let way = ready::of(activity_of(&part.name)?.name)?;
            // One that asks the same may well be as good.
            (way.asks != part.asks).then(|| format!(
                "{}: this plays already, and its choice was measured: {} ({}). Put \"copy\": \"{}\" in this part and bend that file to the story (guide: parts)",
                part.name, way.copy, way.does, way.copy
            ))
        })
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
        for way in all {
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
            let first: BTreeSet<_> = dealt.iter().map(|it| it.ways[0].asks).collect();
            assert_eq!(first.len(), 5, "seed {seed}: {dealt:?}");
            for it in &dealt {
                let places: BTreeSet<_> = it.ways.iter().map(|it| (it.asks, it.hands)).collect();
                assert_eq!(places.len(), CHOICES, "seed {seed}: {it}");
                names.extend(it.ways.iter().map(|it| it.does));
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
                .map(|it| it.does)
                .collect()
        };
        assert_eq!(names(1), names(1));
        assert_ne!(names(1), names(2));
        let whole = deal(&Wish::default()).unwrap();
        assert!(
            whole
                .iter()
                .flat_map(|it| &it.ways)
                .all(|it| it.size == "game")
        );
    }

    #[test]
    fn every_activity_is_played_in_many_ways() {
        let all = activities();
        assert!(all.len() >= 48);
        for it in all {
            assert!(it.ways.len() >= 6, "{} has {}", it.name, it.ways.len());
            let places: BTreeSet<_> = it.ways.iter().map(|way| (way.asks, way.hands)).collect();
            assert_eq!(places.len(), it.ways.len(), "{} has one twice", it.name);
            for way in &it.ways {
                known(way.asks).and(known(way.hands)).unwrap();
            }
        }
        let lines = lines(ACTIVITIES).filter(|line| !line.starts_with('='));
        assert_eq!(
            lines.count(),
            all.iter().map(|it| it.ways.len()).sum::<usize>()
        );
        for (part, found) in [
            ("the heavy bag", "punching/boxing training"),
            ("barbell", "weight lifting"),
            ("cook for the guests", "cooking"),
            ("a taxi ride at night", "driving"),
            ("gym", "weight lifting"),
            ("feed the dog", "caring for an animal"),
        ] {
            assert_eq!(activity_of(part).map(|it| it.name), Some(found), "{part}");
        }
        for (words, is_one) in [
            ("fry frying fried fries", true),
            ("mop mopping mops mopped", true),
            ("rescue rescuing rescued", true),
            ("fire fireworks", false),
            ("car card carpet care", false),
            ("ship shop", false),
        ] {
            let words: Vec<_> = words.split(' ').collect();
            let all = words[1..].iter().map(|word| is_same_word(words[0], word));
            assert!(all.clone().all(|same| same == is_one), "{words:?}");
        }
        for part in ["xylophone zoo", "a card game", "fireworks", "carpet"] {
            assert!(activity_of(part).is_none(), "{part}");
        }
    }

    #[test]
    fn an_idea_of_our_own_names_no_game() {
        let own: Vec<_> = lines(ACTIVITIES)
            .filter(|line| line.ends_with(" | new"))
            .collect();
        assert!(own.len() > 20);
        for line in own {
            assert!(line.ends_with(" | - | new"), "{line}");
        }
    }

    #[test]
    fn several_parts_end_in_a_plan_that_only_lacks_what_they_give() {
        for seed in 0..50 {
            let page = page(&five(seed)).unwrap();
            let (from, to) = (
                page.find("{\"parts\"").unwrap(),
                page.rfind("]}").unwrap() + 2,
            );
            let plan = Plan::read(&page[from..to]).unwrap();
            assert_eq!(plan.parts.len(), 5);
            assert!(plan.parts.iter().all(|it| !it.does.is_empty()));
            let presses = deal(&five(seed)).unwrap();
            assert!(
                !presses.iter().any(|it| it.ways[0].is_worn_out),
                "seed {seed}"
            );
            let findings = plan.findings();
            assert_eq!(findings.len(), 1, "seed {seed}: {findings:?}");
            assert!(findings[0].starts_with("nothing comes out of"));
        }
    }

    #[test]
    fn what_everybody_makes_first_is_told_from_the_words_of_a_plan() {
        let findings = |does: &str| {
            let plan = format!(
                r#"{{"parts": [{{"name": "oil", "asks": "risk", "hands": "hold", "does": "{does}", "choice": "now or later"}}]}}"#
            );
            Plan::read(&plan).unwrap().findings()
        };
        // Two plans of a small model that had passed.
        for does in [
            "holds to pour oil into the lamp; release in the green band, overfill spills",
            "taps who waits before their patience is gone",
        ] {
            let told = findings(does);
            assert!(
                told.len() == 1
                    && told[0].starts_with("oil: \"")
                    && told[0].contains("Build something else"),
                "{told:?}"
            );
        }
        assert_eq!(
            findings("trades green tomatoes for a song of the band"),
            [""; 0]
        );
        // Nothing that is dealt first for a part may be refused afterwards.
        for activity in activities() {
            let name = activity.name.to_owned();
            for seed in 0..2 {
                let dealt = deal(&Wish {
                    parts: vec![name.clone(), "xylophone".to_owned()],
                    seed,
                    ..Wish::default()
                });
                let plan = Plan::read(&plan(&dealt.unwrap())).unwrap();
                let told = plan.findings();
                assert!(!told.iter().any(|it| it.contains("everybody")), "{told:?}");
            }
        }
    }

    #[test]
    fn one_player_at_a_phone_is_not_dealt_a_game_for_two() {
        let mut wish = five(1);
        let is_for_two = |wish: &Wish| {
            let dealt = deal(wish).unwrap();
            let mut all = dealt.into_iter().flat_map(|it| it.ways);
            all.any(|way| way.is_together)
        };
        for seed in 0..100 {
            wish.seed = seed;
            assert!(!is_for_two(&wish), "seed {seed}");
        }
        wish.is_together = true;
        assert!((0..100).any(|seed| {
            wish.seed = seed;
            is_for_two(&wish)
        }));
        let mut every = ways()
            .iter()
            .chain(activities().iter().flat_map(|it| &it.ways));
        assert!(every.all(|way| way.is_together || way.hands != "speak"));
    }

    #[test]
    fn an_unknown_activity_is_told() {
        let page = |part: &str| {
            let parts = vec![part.to_owned()];
            page(&Wish {
                parts,
                ..Wish::default()
            })
        };
        assert!(page("masak").unwrap().contains("no activity we know"));
        assert!(!page("cooking").unwrap().contains("no activity we know"));
    }

    #[test]
    fn one_activity_becomes_many_games() {
        let mut wish = Wish {
            parts: vec!["barbell".to_owned()],
            seed: 1,
            ..Wish::default()
        };
        for seed in 0..100 {
            wish.seed = seed;
            let dealt = deal(&wish).unwrap().remove(0);
            let asks: BTreeSet<_> = dealt.ways.iter().map(|it| it.asks).collect();
            let genres: BTreeSet<_> = dealt.genres.iter().map(|it| &it.name).collect();
            assert!(asks.len() >= 6 && genres.len() == ALONE, "{dealt}");
            let of_games = dealt.ways.iter().filter(|it| it.is_activity).count();
            assert!(of_games >= 6, "only {of_games}: {dealt}");
        }
        wish.genre = Some("horror".to_owned());
        wish.many = Some(3);
        let dealt = deal(&wish).unwrap().remove(0);
        let horror = genre("horror").unwrap();
        assert!(dealt.genres.is_empty());
        assert!(
            dealt
                .ways
                .iter()
                .all(|it| horror.asks.iter().any(|word| word == it.asks))
        );
        let page = told(&[dealt], Some(horror));
        assert!(page.starts_with("horror") && page.contains("worn out") && page.len() < 6000);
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
        assert_eq!(same.len(), 1 + 1 + 1 + 4 + 1 + 1, "{same:#?}");
        assert!(same[0].starts_with("bag, rope are one game in 2 pictures"));
        let good = Plan::read(
            r#"{"parts": [
                {"name": "match", "asks": "people", "hands": "swipe", "choice": "feint or strike", "gives": "money for a hen"},
                {"name": "chicken", "asks": "steer", "hands": "move", "choice": "cut off the way", "gives": "quick legs"},
                {"name": "weights", "asks": "risk", "hands": "place", "choice": "one more plate"}]}"#,
        );
        assert_eq!(good.unwrap().findings(), [""; 0]);
        assert!(Plan::read(r#"{"parts": []}"#).is_err());
    }
}
