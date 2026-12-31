//! Somebody who presses and touches without knowing the game, to find where it breaks.
//!
//! Small models wrote games whose own bots passed and which froze for a person. A monkey needs no bot: it presses
//! keys, touches what is written on the screen, and is the same for the same seed.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    ending,
    random::Dice,
    report::{clip, clip_all},
};

/// What nearly every game listens to.
const USUAL_KEYS: [&str; 13] = [
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "ArrowDown",
    "KeyA",
    "KeyD",
    "KeyW",
    "KeyS",
    "Digit1",
    "Digit2",
    "Digit3",
    "Digit4",
    "KeyE",
];
/// Whoever does nothing goes on after this many steps in which nothing at all moved: a card that waits to be read.
const PATIENCE: u32 = 150;
/// The same when only something unseen moved, such as a clock inside the game.
const LONG_PATIENCE: u32 = 3600;
/// Steps after each act in the first scene, when games are compared.
const START_TURN: u32 = 30;
const MOST_SCENES: usize = 50;
const MOST_WORDS: usize = 1000;
const MOST_ENTRIES: usize = 200;
const MOST_LINES: usize = 50;

/// What a monkey does beside pressing at random.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Habit {
    Free,
    /// From this step on it does nothing, to see whether what it did mattered.
    RestsFrom(u32),
    /// Presses drawn from this seed, the same ones again in each game, to see whether the games differ.
    SameEachGame(u32),
    /// Presses drawn from this seed, the same ones again in each activity, but others in the one named here: does
    /// that change what comes after it? Until the first game is over.
    OtherwiseIn(u32, Option<String>),
    /// Touches some buttons whenever they are there and never the others, until the game is over.
    Chooses(Choice),
}

/// Some of the buttons between which a player chooses, by the words on them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub takes: Vec<String>,
    pub leaves: Vec<String>,
    /// The scene of a won game, when it is not called so.
    pub win: Option<String>,
}

impl Choice {
    /// Half of its touches go to these buttons; the rest does the other work of the game.
    fn next(&self, monkey: &mut Monkey, seen: &Seen) -> (Act, u32) {
        let is = |spot: &Spot, name: &str| button(&spot.says).eq_ignore_ascii_case(name);
        let is_taken = |spot: &Spot| self.takes.iter().any(|name| is(spot, name));
        let takes: Vec<_> = seen.spots.iter().filter(|it| is_taken(it)).collect();
        let is_left = |spot: &Spot| self.leaves.iter().any(|name| is(spot, name));
        let is_asked = !takes.is_empty() || seen.spots.iter().any(is_left);
        if !is_asked {
            return monkey.next(seen);
        }
        if !takes.is_empty() && monkey.dice.below(2) == 0 {
            let spot = takes[monkey.dice.below(takes.len())];
            return (Act::Tap((spot.x, spot.y)), monkey.steps(4, 30));
        }
        // Only on something written: a touch anywhere could hit what it leaves.
        let others: Vec<_> = seen.spots.iter().filter(|it| !is_left(it)).collect();
        if others.is_empty() {
            return (Act::Nothing, monkey.steps(4, 30));
        }
        let spot = others[monkey.dice.below(others.len())];
        (Act::Tap((spot.x, spot.y)), monkey.steps(4, 30))
    }
}

/// Without the numbers, as a clock changes them anyway.
fn plain(says: &str) -> String {
    clip(says).chars().filter(|c| !c.is_ascii_digit()).collect()
}

/// A number for a text, the same one every time.
fn mark(text: &str) -> u32 {
    text.bytes().fold(0, |mark: u32, it| {
        mark.wrapping_mul(31).wrapping_add(it.into())
    })
}

/// The name of a button without the key it tells: `Take (T)` is `Take`.
pub fn button(says: &str) -> &str {
    let line = says.lines().next().unwrap_or_default();
    line.split('(').next().unwrap_or_default().trim()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Hands {
    Keys,
    Fingers,
    /// Starts the game and then lets it run.
    Nobody,
}

/// What the monkey sees between two acts.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Seen {
    pub scene: Option<String>,
    /// Words on the screen, and where their middle is.
    pub spots: Vec<Spot>,
    pub width: f64,
    pub height: f64,
    /// Whether the game still asks for a next frame or waits for a timer.
    pub asks: bool,
    pub errors: usize,
    /// Another one whenever anything in the state is another.
    pub state: u32,
    /// The state itself as JSON, empty when it is too long.
    pub whole_state: String,
    /// Whether the game looked for a seed in its address: something in it is left to chance.
    pub asked_seed: bool,
    /// Another one whenever anything is drawn in another place.
    pub picture: u32,
    /// Words that run off the side of the screen.
    pub cut: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Spot {
    pub says: String,
    pub x: f64,
    pub y: f64,
}

/// One act, and how many steps the game runs with it.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    Press(String),
    Hold(String),
    Tap((f64, f64)),
    /// A finger that stays down.
    Rest((f64, f64)),
    Drag((f64, f64), (f64, f64)),
    Nothing,
}

pub struct Monkey {
    dice: Dice,
    hands: Hands,
    /// What Nobody read last, and for how many steps.
    same: (String, u32),
    /// The same for the state behind it.
    still: (u32, u32),
    pushed: u32,
}

impl Monkey {
    pub fn new(hands: Hands, seed: u32) -> Self {
        Self {
            dice: Dice::new(seed.into(), hands as u64),
            hands,
            same: (String::new(), 0),
            still: (0, 0),
            pushed: 0,
        }
    }

    pub fn next(&mut self, seen: &Seen) -> (Act, u32) {
        match self.hands {
            Hands::Keys => self.with_keys(seen),
            Hands::Fingers => self.with_fingers(seen),
            Hands::Nobody => self.waiting(seen),
        }
    }

    fn with_keys(&mut self, seen: &Seen) -> (Act, u32) {
        let named = named_keys(&seen.spots);
        let key = match self.dice.below(10) {
            0..=2 => ["Enter", "Space"][self.dice.below(2)].to_owned(),
            3..=5 if !named.is_empty() => named[self.dice.below(named.len())].clone(),
            _ => USUAL_KEYS[self.dice.below(USUAL_KEYS.len())].to_owned(),
        };
        if self.dice.below(3) == 0 {
            (Act::Hold(key), self.steps(10, 70))
        } else {
            (Act::Press(key), self.steps(4, 30))
        }
    }

    fn with_fingers(&mut self, seen: &Seen) -> (Act, u32) {
        let at = self.place(seen);
        match self.dice.below(10) {
            0..=6 => (Act::Tap(at), self.steps(4, 30)),
            7..=8 => (Act::Rest(at), self.steps(10, 80)),
            _ => (Act::Drag(at, self.anywhere(seen)), self.steps(4, 20)),
        }
    }

    /// Most often on something written, as buttons are.
    fn place(&mut self, seen: &Seen) -> (f64, f64) {
        if seen.spots.is_empty() || self.dice.below(5) == 0 {
            return self.anywhere(seen);
        }
        let spot = &seen.spots[self.dice.below(seen.spots.len())];
        (spot.x, spot.y)
    }

    fn anywhere(&mut self, seen: &Seen) -> (f64, f64) {
        let mut part = || f64::from(self.dice.between(0.02, 0.98));
        (
            (part() * seen.width).round(),
            (part() * seen.height).round(),
        )
    }

    fn waiting(&mut self, seen: &Seen) -> (Act, u32) {
        const LOOK_EVERY: u32 = 30;
        let now = format!("{:?} {}", seen.scene, seen.said().join(" "));
        if now != self.same.0 {
            self.same = (now, 0);
        }
        if seen.state != self.still.0 {
            self.still = (seen.state, 0);
        }
        self.same.1 += LOOK_EVERY;
        self.still.1 += LOOK_EVERY;
        let waits = self.same.1.min(self.still.1) > PATIENCE || self.same.1 > LONG_PATIENCE;
        if !waits {
            return (Act::Nothing, LOOK_EVERY);
        }
        (self.same.1, self.still.1) = (0, 0);
        self.pushed += 1;
        // The button that goes on is most often the last thing written.
        let last = seen.spots.last().filter(|_| self.pushed.is_multiple_of(2));
        let go_on = last.map_or_else(
            || Act::Press("Enter".to_owned()),
            |it| Act::Tap((it.x, it.y)),
        );
        (go_on, LOOK_EVERY)
    }

    fn steps(&mut self, low: usize, high: usize) -> u32 {
        u32::try_from(low + self.dice.below(high - low)).unwrap_or(1)
    }
}

impl Seen {
    pub fn said(&self) -> Vec<&str> {
        self.spots.iter().map(|it| it.says.as_str()).collect()
    }
}

/// Keys that the game itself names: `Done (D)` is `KeyD`, `press 3` is `Digit3`.
fn named_keys(spots: &[Spot]) -> Vec<String> {
    let keys: BTreeSet<_> = spots
        .iter()
        .flat_map(|spot| spot.says.split(|c: char| !c.is_ascii_alphanumeric()))
        .filter_map(|word| match word.as_bytes() {
            [letter @ b'A'..=b'Z'] => Some(format!("Key{}", *letter as char)),
            [digit @ b'0'..=b'9'] => Some(format!("Digit{}", *digit as char)),
            _ => None,
        })
        .collect();
    keys.into_iter().collect()
}

/// What came of it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Walked {
    pub hands: Hands,
    pub steps: u32,
    /// The scenes in the order they came first.
    pub scenes: Vec<String>,
    /// Where and when the first error was seen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broke: Option<Moment>,
    /// From here on the game asked for no more frames, whatever was pressed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub froze: Option<Moment>,
    /// The words on the screen in the newest scene, when it was left or the walk ended. For Nobody that is most often
    /// the end of the game: later a new one begins, with scenes that are known.
    pub said: Vec<String>,
    /// Whether the newest scene was left for one that was known.
    pub ended: bool,
    /// Everything it read on the way.
    #[serde(skip)]
    pub read: BTreeSet<String>,
    #[serde(skip)]
    pub asked_seed: bool,
    #[serde(skip)]
    pub looks: Vec<Look>,
    #[serde(skip)]
    pub entries: Vec<Entry>,
    /// Words that ran off the side, without their numbers, and how often they were seen so.
    #[serde(skip)]
    pub cut: BTreeMap<String, u32>,
}

/// The begin of an activity, and what the game had in its state then.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub step: u32,
    pub activity: String,
    /// The words without their numbers.
    pub words: String,
    pub state: Value,
}

/// What there was to see at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub step: u32,
    pub scene: Option<String>,
    /// The first words on the screen without their numbers: most often what it is about.
    pub heading: String,
    pub says: String,
    /// The words it touched then.
    pub touched: Option<String>,
    pub state: u32,
    pub picture: u32,
    /// In which game, from 1; 0 is before the first.
    pub game: usize,
}

impl Look {
    /// Whether the game was the same then and there, whatever was touched.
    pub fn shows(&self, other: &Self) -> bool {
        let of = |it: &Self| (it.step, it.state);
        of(self) == of(other) && self.scene == other.scene && self.says == other.says
    }

    /// Often several activities share one scene, so its heading counts too.
    pub fn activity(&self) -> String {
        let scene = self.scene.as_deref().unwrap_or_default();
        format!("{scene}: {}", self.heading)
    }

    pub fn words(&self) -> String {
        plain(&self.says)
    }
}

impl Walked {
    /// Whether it ever touched the button of this name.
    pub fn has_touched(&self, name: &str) -> bool {
        let touched = self.looks.iter().filter_map(|it| it.touched.as_deref());
        touched.map(button).any(|it| it.eq_ignore_ascii_case(name))
    }

    /// What there was to see in the first, second, … game.
    pub fn game(&self, number: usize) -> impl Iterator<Item = &Look> {
        self.looks.iter().filter(move |look| look.game == number)
    }

    /// The ends of all stays in a scene: from `last` steps before it was left, to then.
    pub fn ends(&self, last: u32) -> impl Iterator<Item = (&Look, &Look)> {
        self.looks
            .chunk_by(|a, b| a.scene == b.scene)
            .filter_map(move |stay| {
                let to = stay.last()?;
                let from = stay.iter().rfind(|look| look.step + last <= to.step)?;
                // Something runs in the game, or it is a card that waits to be read.
                (from.state != to.state).then_some((from, to))
            })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Moment {
    pub step: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
}

/// A monkey with a habit, and what came of its acts so far.
pub struct Walk {
    monkey: Monkey,
    habit: Habit,
    track: Track,
    done: u32,
    /// How long it goes on.
    steps: u32,
    /// How many games had begun, and whether it was at the first scene.
    place: (usize, bool),
}

impl Walk {
    pub fn new(monkey: Monkey, habit: Habit, steps: u32) -> Self {
        let hands = monkey.hands;
        let monkey = match habit {
            Habit::SameEachGame(seed) => Monkey::new(hands, seed),
            _ => monkey,
        };
        Self {
            monkey,
            habit,
            track: Track::new(hands),
            done: 0,
            steps,
            place: (0, true),
        }
    }

    /// What it does next and for how many steps; nothing at the end of the walk.
    pub fn next(&mut self, seen: &Seen) -> Option<(Act, u32)> {
        if !self.track.sees(seen, self.done) || self.done >= self.steps {
            return None;
        }
        let place = (self.track.games, self.track.is_at_start());
        let (act, turn) = match &self.habit {
            Habit::Free => self.monkey.next(seen),
            Habit::RestsFrom(from) => {
                let (act, turn) = self.monkey.next(seen);
                let rests = self.done >= *from;
                (if rests { Act::Nothing } else { act }, turn)
            }
            Habit::SameEachGame(_) if place.0 > 2 => return None,
            Habit::SameEachGame(seed) => {
                // Again from the first press, on coming to the start and on leaving it.
                if place != self.place {
                    self.monkey = Monkey::new(self.monkey.hands, *seed);
                }
                let (act, turn) = self.monkey.next(seen);
                // Each game is to begin at the same distance from the press that began it.
                (act, if place.1 { START_TURN } else { turn })
            }
            Habit::OtherwiseIn(..) if place.0 > 1 => return None,
            Habit::OtherwiseIn(seed, activity) => {
                if let Some(entry) = self.track.new_entry() {
                    let is_other = activity.as_ref() == Some(&entry.activity);
                    let seed = seed.wrapping_add(mark(&entry.activity));
                    // Any other seed will do.
                    let seed = if is_other { !seed } else { seed };
                    self.monkey = Monkey::new(self.monkey.hands, seed);
                }
                self.monkey.next(seen)
            }
            Habit::Chooses(choice) => {
                let is_over = |scene| ending::is_end(scene, choice.win.as_deref());
                // What it won is read at the end of the first game, before a new one begins.
                if place.0 > 0 && (place.1 || seen.scene.as_deref().is_some_and(is_over)) {
                    return None;
                }
                choice.next(&mut self.monkey, seen)
            }
        };
        self.track.touches(&act, seen);
        self.place = place;
        let turn = turn.min(self.steps - self.done);
        self.done += turn;
        Some((act, turn))
    }

    pub fn end(self) -> Walked {
        self.track.end()
    }
}

/// Follows a walk while it goes on.
struct Track {
    walked: Walked,
    errors: usize,
    /// Whether the game ever ran, and since when it has not asked for a frame.
    ran: bool,
    still: Option<(Moment, u32)>,
    /// How many games began: each time the first scene was left.
    games: usize,
}

impl Track {
    fn new(hands: Hands) -> Self {
        Self {
            walked: Walked {
                hands,
                steps: 0,
                scenes: Vec::new(),
                broke: None,
                froze: None,
                said: Vec::new(),
                ended: false,
                read: BTreeSet::new(),
                asked_seed: false,
                looks: Vec::new(),
                entries: Vec::new(),
                cut: BTreeMap::new(),
            },
            errors: 0,
            ran: false,
            still: None,
            games: 0,
        }
    }

    /// Whether to go on, after `steps` in all.
    fn sees(&mut self, seen: &Seen, steps: u32) -> bool {
        /// So many looks in a row without a frame, with something pressed each time.
        const DEAD: u32 = 8;
        let here = || Moment {
            step: steps,
            scene: seen.scene.as_deref().map(clip),
        };
        if seen.errors > self.errors && self.walked.broke.is_none() {
            self.walked.broke = Some(here());
        }
        self.errors = self.errors.max(seen.errors);
        self.ran |= seen.asks;
        self.still = match self.still.take() {
            _ if seen.asks || !self.ran => None,
            Some((since, looks)) => Some((since, looks + 1)),
            None => Some((here(), 1)),
        };
        self.walked.steps = steps;
        self.reads(seen);
        if let Some((since, DEAD)) = &self.still {
            self.walked.froze = Some(since.clone());
            return false;
        }
        // The page chose these words.
        let scenes = &mut self.walked.scenes;
        if let Some(scene) = &seen.scene.as_deref().map(clip) {
            // Back at the start: for whoever does nothing this game is over.
            if self.walked.hands == Hands::Nobody
                && scenes.len() > 1
                && scenes.first() == Some(scene)
            {
                self.walked.ended = true;
                return false;
            }
            if !scenes.contains(scene) && scenes.len() < MOST_SCENES {
                scenes.push(scene.clone());
                self.walked.ended = false;
            }
        }
        if seen.scene.as_deref().map(clip).as_ref() == self.walked.scenes.last()
            && !self.walked.ended
        {
            self.walked.said = clip_all(seen.said().into_iter().map(str::to_owned).collect());
        } else {
            self.walked.ended = self.walked.scenes.len() > 1;
        }
        true
    }

    /// The activity that began with the newest look.
    fn new_entry(&self) -> Option<&Entry> {
        let entry = self.walked.entries.last()?;
        (entry.step == self.walked.steps).then_some(entry)
    }

    fn touches(&mut self, act: &Act, seen: &Seen) {
        let Act::Tap((x, y)) = act else { return };
        let spot = seen.spots.iter().find(|it| (it.x, it.y) == (*x, *y));
        if let Some(look) = self.walked.looks.last_mut() {
            look.touched = spot.map(|it| clip(&it.says));
        }
    }

    /// Whether the newest look was at the first scene.
    fn is_at_start(&self) -> bool {
        let looks = &self.walked.looks;
        looks.last().map(|look| &look.scene) == looks.first().map(|look| &look.scene)
    }

    fn reads(&mut self, seen: &Seen) {
        let left = MOST_WORDS.saturating_sub(self.walked.read.len());
        // The page chose these words.
        let new = seen.said().into_iter().take(left).map(clip);
        self.walked.read.extend(new);
        self.walked.asked_seed |= seen.asked_seed;
        let scene = seen.scene.as_deref().map(clip);
        let start = self.walked.looks.first().map(|look| &look.scene);
        let before = self.walked.looks.last().map(|look| &look.scene);
        if before == start && start.is_some_and(|start| *start != scene) {
            self.games += 1;
        }
        let says = clip(&seen.said().join(" "));
        self.walked.looks.push(Look {
            step: self.walked.steps,
            scene,
            heading: seen.said().first().map(|it| plain(it)).unwrap_or_default(),
            says,
            touched: None,
            state: seen.state,
            picture: seen.picture,
            game: self.games,
        });
        self.enters(seen);
        self.finds_cut(seen);
    }

    fn finds_cut(&mut self, seen: &Seen) {
        let known = &mut self.walked.cut;
        // A loop, not a map: it counts and stops at a limit.
        for it in seen.cut.iter().map(|it| plain(it)) {
            if known.len() < MOST_LINES || known.contains_key(&it) {
                *known.entry(it).or_default() += 1;
            }
        }
    }

    fn enters(&mut self, seen: &Seen) {
        let Some(look) = self.walked.looks.last() else {
            return;
        };
        let activity = look.activity();
        let known = self.walked.entries.last();
        if known.is_some_and(|it| it.activity == activity)
            || self.walked.entries.len() >= MOST_ENTRIES
        {
            return;
        }
        self.walked.entries.push(Entry {
            step: look.step,
            activity,
            words: look.words(),
            // Not told or cut off: then nothing is known of it.
            state: serde_json::from_str(&seen.whole_state).unwrap_or_default(),
        });
    }

    fn end(self) -> Walked {
        self.walked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(scene: &str, says: &[&str]) -> Seen {
        let spot = |(i, says): (usize, &&str)| Spot {
            says: (*says).to_owned(),
            x: 100.0,
            y: 50.0 * (i + 1) as f64,
        };
        Seen {
            scene: Some(scene.to_owned()),
            spots: says.iter().enumerate().map(spot).collect(),
            width: 390.0,
            height: 844.0,
            asks: true,
            errors: 0,
            state: 0,
            whole_state: String::new(),
            asked_seed: false,
            picture: 0,
            cut: Vec::new(),
        }
    }

    #[test]
    fn the_same_seed_does_the_same_and_finds_the_named_keys_and_the_buttons() {
        let screen = seen("price", &["Prices", "Done (Q)"]);
        let acts = |hands, seed| {
            let mut monkey = Monkey::new(hands, seed);
            (0..200).map(|_| monkey.next(&screen).0).collect::<Vec<_>>()
        };
        assert_eq!(acts(Hands::Keys, 1), acts(Hands::Keys, 1));
        assert_ne!(acts(Hands::Keys, 1), acts(Hands::Keys, 2));
        assert!(acts(Hands::Keys, 1).contains(&Act::Press("KeyQ".to_owned())));
        let touched = acts(Hands::Fingers, 1);
        assert!(touched.contains(&Act::Tap((100.0, 100.0))));
        let is_inside = |(x, y): &(f64, f64)| (0.0..390.0).contains(x) && (0.0..844.0).contains(y);
        assert!(touched.iter().all(|act| match act {
            Act::Tap(at) | Act::Rest(at) => is_inside(at),
            Act::Drag(from, to) => is_inside(from) && is_inside(to),
            _ => false,
        }));
    }

    #[test]
    fn nobody_only_goes_on_when_nothing_happens() {
        let mut monkey = Monkey::new(Hands::Nobody, 1);
        let card = seen("intro", &["Round 1", "Go"]);
        let acts: Vec<_> = (0..12).map(|_| monkey.next(&card).0).collect();
        assert_eq!(acts.iter().filter(|act| **act != Act::Nothing).count(), 2);
        // Something moves that is not written: only much later.
        for state in 1..100 {
            let hub = Seen {
                state,
                ..card.clone()
            };
            assert_eq!(monkey.next(&hub).0, Act::Nothing);
        }
        // A clock that runs is a game that goes on.
        for left in 0..50 {
            let round = seen("round", &[&format!("Time left {left}")]);
            assert_eq!(monkey.next(&round).0, Act::Nothing);
        }
    }

    #[test]
    fn the_end_is_told_and_not_the_new_game_after_it() {
        let mut track = Track::new(Hands::Nobody);
        for (i, (scene, says)) in [
            ("title", "Start"),
            ("night", "Hour 1"),
            ("night", "Hour 6"),
            ("dawn", "No ship was lost"),
            ("night", "Hour 1"),
        ]
        .into_iter()
        .enumerate()
        {
            assert!(track.sees(&seen(scene, &[says]), i as u32 * 30));
        }
        assert!(!track.sees(&seen("title", &["Start"]), 300));
        let walked = track.end();
        assert_eq!(walked.scenes, ["title", "night", "dawn"]);
        assert_eq!(walked.said, ["No ship was lost"]);
        assert!(walked.ended);
    }

    #[test]
    fn a_game_that_stops_asking_for_frames_has_frozen() {
        let mut track = Track::new(Hands::Keys);
        assert!(track.sees(&seen("title", &[]), 0));
        assert!(track.sees(&seen("price", &[]), 30));
        let dead = Seen {
            asks: false,
            errors: 1,
            ..seen("price", &[])
        };
        let went_on = (1..20)
            .take_while(|i| track.sees(&dead, 30 + i * 10))
            .count();
        assert_eq!(went_on, 7);
        let walked = track.end();
        let moment = Some(Moment {
            step: 40,
            scene: Some("price".to_owned()),
        });
        assert_eq!((walked.broke, walked.froze), (moment.clone(), moment));
        assert_eq!(walked.scenes, ["title", "price"]);
        // A page without a loop, such as one of buttons only, never ran.
        let mut track = Track::new(Hands::Fingers);
        let quiet = Seen {
            asks: false,
            ..seen("menu", &[])
        };
        assert!((0..30).all(|i| track.sees(&quiet, i)));
    }

    #[test]
    fn whoever_rests_presses_until_then_and_whoever_repeats_begins_each_game_alike() {
        let acts = |habit: Habit, scenes: &[&str]| -> Vec<Act> {
            let mut walk = Walk::new(Monkey::new(Hands::Fingers, 7), habit, 6000);
            scenes
                .iter()
                .map_while(|scene| Some(walk.next(&seen(scene, &["Start", "Take"]))?.0))
                .collect()
        };
        let (free, rests) = (
            acts(Habit::Free, &["play"; 9]),
            acts(Habit::RestsFrom(60), &["play"; 9]),
        );
        let pressed = rests.iter().take_while(|it| **it != Act::Nothing).count();
        assert!((1..9).contains(&pressed) && rests[..pressed] == free[..pressed]);
        assert!(rests[pressed..].iter().all(|it| *it == Act::Nothing));
        // Two whole games, and at the third it is enough.
        let game = ["title", "play", "play", "play", "over"];
        let again = acts(Habit::SameEachGame(3), &game.repeat(3));
        assert_eq!(again.len(), 11);
        assert_eq!(again[..5], again[5..10]);
    }
}
