//! Ways that play already: a file of `kit/` to copy, whose choice was measured.
//!
//! In six blind trials `check` made the games of a small model sounder and not more fun. What decides that is which
//! activity it builds, and it builds what is put into its plan.

use super::Way;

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

static ALL: [Ready; 3] = [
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
];

pub fn all() -> impl Iterator<Item = &'static Way> {
    ALL.iter().map(|it| &it.way)
}

/// Those that can be this activity.
pub fn of(activity: &str) -> impl Iterator<Item = Way> {
    let fits = move |it: &&Ready| it.plays.contains(&activity);
    ALL.iter().filter(fits).map(|it| it.way)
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
        assert!(!plan.contains("sneak.js\""));
        assert!(page.contains("Also ready to copy"), "{page}");
        assert!(page.contains("kit/web/sneak.js: fetches"));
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
