//! What everybody makes first, how to know it by its words, and what to make in its place.
//!
//! Twelve games of a small model were read: eleven wrote it on the screen, as "Tap when the marker is in the green
//! band" or "Give the exact change". Advice in a guide changed nothing; a finding with something to build does.

/// A way of playing that players have seen too often.
#[derive(Debug)]
pub struct Worn {
    pub what: &'static str,
    /// Words that give it away, in a plan and on the screen.
    signs: &'static [&'static str],
    /// A word that gives it away only beside one of these, in the same line.
    together: &'static [(&'static str, &'static [&'static str])],
    /// The same job in a game, played another way.
    pub instead: [&'static str; 3],
}

const ALL: [Worn; 4] = [
    Worn {
        what: "stop it in the green band",
        signs: &[
            "marker is",
            "sweet spot",
            "reaches the line",
            "green part",
            "until it is full",
        ],
        // Its colour changes from game to game: green, grey, light, golden.
        together: &[
            (
                "band",
                &[
                    "tap", "press", "hold", "let go", "release", "stop", "keep", "missed", "raise",
                ],
            ),
            ("zone", &["tap", "press", "let go", "stop"]),
            ("in the green", &["tap", "press", "let go", "stop"]),
            ("in green", &["tap", "press", "let go", "stop"]),
            ("let go", &["line", "lines", "before", "spills"]),
        ],
        instead: [
            "several things at once on places of different heat, load or wind: choose what goes where and what to move first, with no moment to hit",
            "push on for more, and lose it all when you go too far: no bar, only signs such as smoke, a creak or a shaking hand, and another limit each time (plays already: kit/web/dare.js)",
            "one small supply for several needs: what gets more now is missing later",
        ],
    },
    Worn {
        what: "serve the queue before its patience ends",
        signs: &[
            "patience runs",
            "patience drains",
            "patience ends",
            "patience is gone",
            "before their patience",
            "out of patience",
            "serve fast",
            "serve the queue",
            "tap a customer",
            "tap the customer",
            "waiting customer",
        ],
        together: &[],
        instead: [
            "guests hint at what they want and do not say it: read them, offer something, and remember who liked what",
            "fewer portions than guests: choose who gets one, and each of them comes back later with a favour or a grudge (close to it, and plays already: kit/web/tend.js)",
            "no queue: set out the table before they come, then watch who stops, who walks on, and rearrange it",
        ],
    },
    Worn {
        what: "give the right change",
        signs: &[
            "right change",
            "wrong change",
            "correct change",
            "exact change",
            "change due",
            "give change",
            "exact sum",
        ],
        together: &[],
        instead: [
            "haggle: name a price, read the face, and know that the next guest has heard it (plays already: kit/web/haggle.js)",
            "some coins are false: compare weight, sound and edge, then take, refuse or pass them on",
            "guests ask to pay tomorrow: whom do you trust, and what do you do when one does not come?",
        ],
    },
    Worn {
        what: "wipe it clean",
        signs: &[
            "to wipe",
            "wipe it",
            "wipe the",
            "wipes it",
            "wipes the",
            "to scrub",
            "scrub the",
        ],
        together: &[],
        instead: [
            "mop yourself out of the room: no step on the wet floor, and the last tile is at the door",
            "the cloth gets dirty and spreads it: when to rinse, and where to begin",
            "something small was lost under the dirt: clean only where it may be, before the light goes",
        ],
    },
];

/// Those that these words speak of.
pub fn worn_out(said: &str) -> impl Iterator<Item = &'static Worn> {
    let said = plain(said);
    ALL.iter().filter(move |worn| worn.is_in(&said))
}

impl Worn {
    /// `said` is plain.
    fn is_in(&self, said: &str) -> bool {
        let has = |words: &&str| said.contains(&format!(" {words} "));
        let mut pairs = self.together.iter();
        self.signs.iter().any(has)
            || pairs.any(|(word, beside)| has(word) && beside.iter().any(has))
    }
}

/// Whole words, small letters, one space between and around them.
fn plain(text: &str) -> String {
    let small = text.to_lowercase();
    let words = small.split(|c: char| !c.is_alphanumeric());
    let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
    format!(" {} ", words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(said: &str) -> Vec<&'static str> {
        worn_out(said).map(|it| it.what).collect()
    }

    #[test]
    fn it_is_known_by_what_the_screens_of_the_trial_said() {
        for (said, what) in [
            (
                "Hold a pan. Let go at the golden band.",
                "stop it in the green band",
            ),
            (
                "Hold to raise the weight into the band.",
                "stop it in the green band",
            ),
            (
                "Tap when the marker is in the green band.",
                "stop it in the green band",
            ),
            (
                "HOLD to pour. Let go between the two lines.",
                "stop it in the green band",
            ),
            (
                "Tap a customer to serve. Patience runs out.",
                "serve the queue before its patience ends",
            ),
            ("Change due: 7", "give the right change"),
            ("Drag to wipe", "wipe it clean"),
        ] {
            assert_eq!(of(said), [what], "{said}");
        }
        // Of games that two judges found fresh.
        for said in [
            "The queue listens too: a high price makes the next ones wary",
            "Hold to build steam, let go to blow.",
            "Too high costs patience.",
            "Four jobs: grill, serve, till, wipe.",
            "A fox hides in the green forest",
            "Drag them out to change your mind.",
            "Trade green tomatoes for a song of the band",
            "Two rhythms: the band plays, you clap",
            "Hold for steam. Let go to blow. Three blasts left",
        ] {
            assert!(of(said).is_empty(), "{said}: {:?}", of(said));
        }
    }

    #[test]
    fn what_to_make_instead_is_not_worn_out_itself() {
        for worn in &ALL {
            for instead in worn.instead {
                assert!(of(instead).is_empty(), "{instead}");
            }
        }
    }
}
