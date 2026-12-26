//! Who walks where, and what the walker can reach.

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

use super::report::{MAX_LIST_ITEMS, clip};

/// The size of who walks, in the units of the game.
#[derive(Debug, Clone, Copy)]
pub struct Walker {
    pub radius: f64,
    pub height: f64,
    /// The highest edge the walker steps onto.
    pub step: f64,
}

impl Default for Walker {
    fn default() -> Self {
        Self {
            radius: 0.4,
            height: 1.8,
            step: 0.4,
        }
    }
}

/// Who walks where. Checked once, here, so every engine can rely on it.
#[derive(Debug, Clone)]
pub struct Walk {
    from: String,
    to: String,
    walker: Walker,
}

impl Walk {
    /// `from` is an `#id` or name of one object; `to` an `#id`, or part of a name: all that match are tried.
    pub fn new(from: &str, to: &str, walker: Walker) -> Result<Self> {
        ensure!(
            !from.is_empty() && !to.is_empty(),
            "path needs an object to start from and one to go to"
        );
        ensure!(
            [walker.radius, walker.height, walker.step]
                .iter()
                .all(|n| (0.01..=1000.0).contains(n)),
            "radius, height and step must be 0.01 to 1000"
        );
        Ok(Self {
            from: from.to_owned(),
            to: to.to_owned(),
            walker,
        })
    }

    pub fn from(&self) -> &str {
        &self.from
    }

    pub fn to(&self) -> &str {
        &self.to
    }

    pub fn walker(&self) -> Walker {
        self.walker
    }
}

/// What a walker can reach, nearest first, and what it cannot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paths {
    pub from: String,
    pub count: String,
    pub reached: Vec<Reached>,
    pub not_reached: Vec<NotReached>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reached {
    pub to: String,
    pub length: f64,
    /// The points where the way turns.
    pub way: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NotReached {
    pub to: String,
    /// How near the walker came.
    pub nearest: String,
    pub missing: String,
}

impl Paths {
    pub fn all_reached(&self) -> bool {
        self.not_reached.is_empty()
    }

    /// Reads the JSON an engine wrote. The game chose the names in it, so every part is capped.
    pub(crate) fn parse(text: &str) -> Result<Self> {
        let paths: Self = serde_json::from_str(text)?;
        Ok(Self {
            from: clip(&paths.from),
            count: clip(&paths.count),
            reached: paths
                .reached
                .into_iter()
                .take(MAX_LIST_ITEMS)
                .map(|it| Reached {
                    to: clip(&it.to),
                    way: clip(&it.way),
                    ..it
                })
                .collect(),
            not_reached: paths
                .not_reached
                .into_iter()
                .take(MAX_LIST_ITEMS)
                .map(|it| NotReached {
                    to: clip(&it.to),
                    nearest: clip(&it.nearest),
                    missing: clip(&it.missing),
                })
                .collect(),
            note: clip(&paths.note),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_is_checked_when_it_is_made() {
        assert!(Walk::new("hero", "coin", Walker::default()).is_ok());
        assert!(Walk::new("", "coin", Walker::default()).is_err());
        for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let walker = Walker {
                radius,
                ..Walker::default()
            };
            assert!(Walk::new("hero", "coin", walker).is_err(), "{radius}");
        }
    }
}
