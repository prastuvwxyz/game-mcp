//! What each genre does to play: where its pressure comes from, its rules, and what is worn out.

use std::{fmt, sync::LazyLock};

use anyhow::{Context, Result};
use serde::Deserialize;

static GENRES: LazyLock<Vec<Genre>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("genres.json")).expect("a test reads this file")
});

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Genre {
    #[serde(rename = "genre")]
    pub name: String,
    /// What the player came for.
    pub feels: String,
    pub r#loop: String,
    /// Where the pressure comes from.
    pub tension: String,
    pub asks: Vec<String>,
    pub decides: Vec<String>,
    pub rules: Vec<String>,
    /// Everyday activities as this genre plays them.
    turns_an_activity: Vec<String>,
    pub worn_out: Vec<String>,
    pub fresh: Vec<String>,
    /// How to test that a prototype has the point of it.
    pub check: String,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "for who doubts a line of the file")
    )]
    sources: Vec<String>,
}

pub fn genres() -> &'static [Genre] {
    &GENRES
}

/// By name or the start of a word in it: `horror`, `idle`, `merge`. (`rts` is not in `sports`.)
pub fn genre(name: &str) -> Result<&'static Genre> {
    let wanted = name.trim().to_lowercase();
    let names = || genres().iter().map(|it| it.name.as_str());
    genres()
        .iter()
        .find(|it| {
            let name = it.name.to_lowercase();
            let starts_word = |at: usize| !name[..at].ends_with(char::is_alphanumeric);
            wanted.len() > 1 && name.match_indices(&wanted).any(|(at, _)| starts_word(at))
        })
        .with_context(|| {
            format!(
                "no genre is called {name}; there are {}",
                names().collect::<Vec<_>>().join(", ")
            )
        })
}

impl fmt::Display for Genre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}: {}", self.name, self.feels)?;
        writeln!(f, "  repeats: {}", self.r#loop)?;
        writeln!(f, "  pressure: {}", self.tension)?;
        for (title, lines) in [
            ("the player decides", &self.decides),
            ("rules", &self.rules),
            ("activities in it", &self.turns_an_activity),
            ("worn out", &self.worn_out),
            ("fresher", &self.fresh),
        ] {
            writeln!(f, "  {title}:")?;
            for line in lines {
                writeln!(f, "  - {line}")?;
            }
        }
        writeln!(f, "  test it: {}", self.check)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_genre_is_whole() {
        assert!(genres().len() >= 30);
        for it in genres() {
            let lists = [
                &it.decides,
                &it.rules,
                &it.turns_an_activity,
                &it.worn_out,
                &it.fresh,
            ];
            assert!(lists.iter().all(|list| list.len() >= 2), "{}", it.name);
            assert!(it.rules.len() >= 4 && !it.sources.is_empty(), "{}", it.name);
            assert!((3..=5).contains(&it.asks.len()), "{}", it.name);
            for word in &it.asks {
                super::super::known(word).unwrap();
            }
        }
    }

    #[test]
    fn a_genre_is_found_by_a_part_of_its_name() {
        for (asked, found) in [
            ("horror", "horror"),
            ("Idle", "idle"),
            ("merge", "match"),
            ("casual", "hyper-casual"),
        ] {
            assert!(genre(asked).unwrap().name.starts_with(found), "{asked}");
        }
        for unknown in ["", "rts", "art"] {
            assert!(genre(unknown).is_err(), "{unknown}");
        }
        let error = genre("opera").unwrap_err().to_string();
        assert!(error.contains("cozy"), "{error}");
    }
}
