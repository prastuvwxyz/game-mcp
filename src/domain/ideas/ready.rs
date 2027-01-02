//! Ways that play already: a file of `kit/` to copy, whose choice was measured.
//!
//! In six pairs of games, judged blind, `check` made those of a small model sounder and not more fun. What decides that is which
//! activity it builds, and it builds what is put into its plan.

use super::{Way, name_number};
use crate::domain::random::mix;

/// So many parts make a game, and so many of them play already.
pub const SEVERAL: usize = 3;
const LEAST: usize = 3;

/// A file of `kit/web/` and the activities it can be.
struct Ready {
    way: Way,
    plays: &'static [&'static str],
}

const fn part(
    copy: &'static str,
    asks: &'static str,
    hands: &'static str,
    does: &'static str,
    choice: &'static str,
) -> Way {
    Way {
        name: "",
        is_activity: true,
        asks,
        hands,
        is_together: false,
        is_worn_out: false,
        size: "part",
        does,
        choice,
        seen_in: "",
        copy,
    }
}

static ALL: [Ready; 7] = [
    Ready {
        way: part(
            "kit/web/haggle.js",
            "people",
            "pick",
            "haggles with one guest after another over a few things: names a price, reads the eyes, and the next one has heard what was paid",
            "take the offer, ask for more, or send this one away because a richer one stands behind",
        ),
        plays: &["selling/haggling", "talking/persuading"],
    },
    Ready {
        way: part(
            "kit/web/dare.js",
            "risk",
            "hold",
            "pushes three things on, each with its own temper, and loses what is in one when it bursts; no bar, they only shake",
            "one more push, leave it to settle while another is worked on, or take it now; and which one to trust",
        ),
        plays: &[
            "cooking",
            "baking",
            "serving drinks",
            "caring for an animal",
            "repairing",
            "weight lifting",
            "forging/crafting a weapon",
            "casting spells",
            "mining/digging",
        ],
    },
    Ready {
        way: part(
            "kit/web/sneak.js",
            "stealth",
            "move",
            "fetches things behind the back of somebody who hums, goes quiet and turns around; running is loud",
            "slow and quiet or quick and loud, and go home now or fetch one more, as all that is carried can be lost",
        ),
        plays: &[
            "hiding/sneaking",
            "stealing/pickpocketing",
            "searching a place",
            "hunting/tracking",
        ],
    },
    Ready {
        way: part(
            "kit/web/doubt.js",
            "logic",
            "pick",
            "hears where people say they come from, compares it with what can be seen of them, and some of them lie",
            "believe, send away, or spend one of few questions; and the rich ones have most to give and to take",
        ),
        plays: &["questioning a suspect", "talking/persuading"],
    },
    Ready {
        way: part(
            "kit/web/stow.js",
            "space",
            "drag",
            "packs things of many shapes into a small hold, where they fall down and iron breaks the glass under it",
            "what stays behind, and the good place now or kept for something better that comes next",
        ),
        plays: &[
            "packing/moving house",
            "sorting/warehouse work",
            "delivering",
        ],
    },
    Ready {
        way: part(
            "kit/web/tend.js",
            "care",
            "place",
            "has too little food and warmth for three creatures each evening, and sees from their bodies what they lack",
            "the one that is asked for tonight, the one for tomorrow, or the one that will not last",
        ),
        plays: &[
            "caring for an animal",
            "farming/gardening",
            "healing/surgery",
            "teaching/training",
            "rescuing people/fire fighting",
        ],
    },
    Ready {
        way: part(
            "kit/web/dark.js",
            "search",
            "hold",
            "hears things tick somewhere in the dark, and lights a lamp that burns down",
            "listen once more or spend the light now; the small thing that ticks often or the large one",
        ),
        plays: &["searching a place", "mining/digging", "hunting/tracking"],
    },
];

pub fn all() -> impl Iterator<Item = &'static Way> {
    ALL.iter().map(|it| &it.way)
}

/// The one that can be this activity.
pub fn of(activity: &str) -> Option<&'static Way> {
    let fits = |it: &&Ready| it.plays.contains(&activity);
    ALL.iter().find(fits).map(|it| &it.way)
}

/// For each part, named by its activity, the way that it gets: each way once, first where it fits. A game of several
/// parts gets at least `LEAST`, also where no word fits: in a trial a hotel had none, as `night patrol` is no activity
/// we know, and what was only offered below the plan was not taken.
pub fn share_out(
    parts: &[Option<&str>],
    seed: u64,
    is_wanted: impl Fn(&Way) -> bool,
) -> Vec<Option<Way>> {
    let mut dealt = vec![None; parts.len()];
    let mut left: Vec<&Ready> = ALL.iter().filter(|it| is_wanted(&it.way)).collect();
    left.sort_by_key(|it| mix(seed ^ mix(name_number(it.way.copy))));
    let fits = |it: &Ready, i: usize| parts[i].is_some_and(|name| it.plays.contains(&name));
    // A loop, not a map: a part that has one gets no other.
    left.retain(|it| {
        let place = (0..parts.len()).find(|i| dealt[*i].is_none() && fits(it, *i));
        if let Some(i) = place {
            dealt[i] = Some(it.way);
        }
        place.is_none()
    });
    if parts.len() < SEVERAL {
        return dealt;
    }
    let missing = LEAST.saturating_sub(dealt.iter().flatten().count());
    let mut free: Vec<_> = (0..parts.len()).filter(|i| dealt[*i].is_none()).collect();
    // First those of which we know nothing better.
    free.sort_by_key(|i| parts[*i].is_some());
    for (i, it) in free.into_iter().zip(left).take(missing) {
        dealt[i] = Some(it.way);
    }
    dealt
}

#[cfg(test)]
mod tests {
    use super::{super::*, *};

    fn page_for(parts: &[&str]) -> String {
        page(&Wish {
            about: "a harbour".to_owned(),
            parts: parts.iter().map(|it| (*it).to_owned()).collect(),
            ..Wish::default()
        })
        .unwrap()
    }

    #[test]
    fn each_can_be_an_activity_that_is_known_and_is_not_worn_out() {
        for Ready { way, plays } in &ALL {
            known(way.asks).and(known(way.hands)).unwrap();
            assert!(!is_worn_out(way.asks, way.hands, way.does, way.choice));
            for name in *plays {
                assert!(activities().iter().any(|it| it.name == *name), "{name}");
            }
        }
    }

    #[test]
    fn it_comes_first_in_the_plan_and_only_once() {
        let page = page_for(&["sell tickets", "cook soup", "fry eggs", "swim"]);
        let plan = &page[page.find("{\"parts\"").unwrap()..];
        for file in ["haggle", "dare"] {
            let copy = format!("\"copy\": \"kit/web/{file}.js\"");
            assert_eq!(plan.matches(&copy).count(), 1, "{plan}");
        }
        assert_eq!(plan.matches("\"copy\"").count(), LEAST, "{plan}");
        assert!(page.contains("Also ready to copy"), "{page}");
    }

    #[test]
    fn two_games_do_not_get_the_same_ones() {
        let of = |about: &str| {
            let wish = Wish {
                about: about.to_owned(),
                parts: ["a", "b", "c", "d"].map(|it| format!("{it}xylo")).to_vec(),
                ..Wish::default()
            };
            copies(&deal(&wish).unwrap()).collect::<BTreeSet<_>>()
        };
        let games = ["a hotel", "a farm", "a train", "a circus", "a lighthouse"].map(of);
        assert!(
            games.iter().collect::<BTreeSet<_>>().len() >= 4,
            "{games:?}"
        );
    }

    #[test]
    fn a_game_of_several_parts_has_some_also_where_no_word_fits() {
        for seed in 0..40 {
            let wish = Wish {
                parts: [
                    "checking-in",
                    "carrying-luggage",
                    "night-patrol",
                    "room-service",
                ]
                .map(str::to_owned)
                .to_vec(),
                seed,
                ..Wish::default()
            };
            let dealt = deal(&wish).unwrap();
            let ready = dealt.iter().filter(|it| !it.ways[0].copy.is_empty());
            assert_eq!(ready.count(), LEAST, "seed {seed}");
        }
    }

    #[test]
    fn a_plan_that_leaves_them_out_is_told_one() {
        // A small model got both in its plan, and wrote its own from memory.
        let plan = |copy: &str| {
            let part = |name: &str, asks: &str, hands: &str, copy: &str| {
                format!(
                    r#"{{"name": "{name}", "asks": "{asks}", "hands": "{hands}", "choice": "this or that", "gives": "eggs"{copy}}}"#
                )
            };
            let parts = [
                part("swimming", "search", "pick", ""),
                part("selling-at-dock", "trade", "tap", copy),
                part("repairing-fence", "craft", "drag", ""),
            ];
            let plan = format!(r#"{{"parts": [{}]}}"#, parts.join(","));
            Plan::read(&plan).unwrap().findings()
        };
        let told = plan("");
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(told[0].starts_with("selling-at-dock: this plays already"));
        assert!(told[0].contains(r#""copy": "kit/web/haggle.js""#));
        assert_eq!(plan(r#", "copy": "kit/web/haggle.js""#), [""; 0]);
    }

    #[test]
    fn what_is_avoided_stays_away() {
        let wish = Wish {
            parts: vec!["cook soup".to_owned(), "swim".to_owned()],
            avoid: vec!["risk".to_owned()],
            ..Wish::default()
        };
        assert!(
            deal(&wish)
                .unwrap()
                .iter()
                .all(|it| it.ways[0].copy.is_empty())
        );
    }
}
