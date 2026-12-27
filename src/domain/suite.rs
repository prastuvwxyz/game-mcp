//! `game-mcp.toml`: what a team checks in its game, the same on every computer.

use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

/// The whole file. An unknown word is an error: a check with a typo would say nothing, for ever.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suite {
    #[serde(default)]
    pub game: Common,
    #[serde(default, rename = "check")]
    pub checks: Vec<Check>,
    #[serde(default)]
    pub tapes: Tapes,
    #[serde(default)]
    pub snapshots: Snapshots,
    pub models: Option<Models>,
}

/// What holds for every check that does not say otherwise.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Common {
    /// Where the game is, seen from the file; without it, beside the file.
    pub folder: Option<String>,
    /// The address, for a game with a server of its own.
    pub url: Option<String>,
    /// The command that starts the game's own server.
    pub server: Option<String>,
    #[serde(flatten)]
    pub play: Play,
}

/// How the game is opened and who plays.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Play {
    pub bot: Option<String>,
    pub seed: Option<u32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub touch: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub name: String,
    pub script: String,
    pub seeds: Option<u32>,
    /// The scene of a won game: skill has to matter.
    pub win: Option<String>,
    pub players: Option<usize>,
    /// Play it in Safari too. Left out where there is no Safari.
    #[serde(default)]
    pub safari: bool,
    #[serde(flatten)]
    pub play: Play,
}

/// How the tapes in `tapes/` are played.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tapes {
    pub script: String,
}

impl Default for Tapes {
    fn default() -> Self {
        Self {
            script: "tape".to_owned(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshots {
    /// So many of 100 points of a picture may differ.
    pub percent: f64,
}

impl Default for Snapshots {
    fn default() -> Self {
        Self { percent: 0.02 }
    }
}

/// The budget of every model in the game's folder.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Models {
    pub triangles: Option<usize>,
    pub materials: Option<usize>,
    pub texture: Option<u32>,
}

impl Suite {
    pub fn parse(text: &str) -> Result<Self> {
        let suite: Self = toml::from_str(text)?;
        let mut names = BTreeSet::new();
        // A loop, not a map: each check may fail.
        for check in &suite.checks {
            let name = &check.name;
            // Its pictures are kept under this name.
            let file = file_name(name).context("a check needs a name")?;
            ensure!(names.insert(file), "two checks have the name `{name}`");
            ensure!(
                check.win.is_none() || check.seeds.is_some(),
                "`{name}` has win without seeds"
            );
            ensure!(
                check.players.is_none() || check.seeds.is_none(),
                "`{name}` has seeds and players; one of them"
            );
        }
        let percent = suite.snapshots.percent;
        ensure!(
            (0.0..=100.0).contains(&percent),
            "snapshots.percent is 0 to 100"
        );
        ensure!(
            suite.game.server.is_none() || suite.game.url.is_some(),
            "with a server, give game.url too"
        );
        Ok(suite)
    }
}

impl Play {
    /// What is not said here is as in `common`.
    pub fn or(&self, common: &Self) -> Self {
        Self {
            bot: self.bot.clone().or_else(|| common.bot.clone()),
            seed: self.seed.or(common.seed),
            width: self.width.or(common.width),
            height: self.height.or(common.height),
            touch: self.touch.or(common.touch),
        }
    }
}

/// The first file of a team that has none yet.
pub fn first() -> &'static str {
    r#"# What `game-mcp test` checks. Words: `game-mcp guide team`.

[[check]]
name = "The game starts and moves"
script = "step:60 look shot:start step:120"
"#
}

/// A name for files: `The first room` becomes `the-first-room`.
pub fn file_name(name: &str) -> Result<String> {
    let words: Vec<String> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    (!words.is_empty())
        .then(|| words.join("-"))
        .with_context(|| format!("`{name}` has no letters"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_takes_what_it_does_not_say_from_the_game() {
        let suite = Suite::parse(
            r#"
            game = { width = 800, bot = "bot.js" }
            [[check]]
            name = "On a phone"
            script = "layout"
            width = 390
            touch = true
        "#,
        )
        .unwrap();
        let play = suite.checks[0].play.or(&suite.game.play);
        assert_eq!(
            (play.width, play.height, play.touch),
            (Some(390), None, Some(true))
        );
        assert_eq!(play.bot.as_deref(), Some("bot.js"));
        assert_eq!(suite.tapes.script, "tape");
        assert!(Suite::parse(first()).is_ok());
    }

    #[test]
    fn a_typo_is_told() {
        let check = |more: &str| format!("[[check]]\nname = 'a'\nscript = 'step'\n{more}");
        assert!(Suite::parse(&check("")).is_ok());
        for (bad, told) in [
            (check("wdith = 3"), "wdith"),
            ("[game]\nsedd = 1".to_owned(), "sedd"),
            ("[chekc]".to_owned(), "chekc"),
            (check("win = 'won'"), "win without seeds"),
            (format!("{0}{0}", check("")), "two checks"),
            ("[game]\nserver = 'x'".to_owned(), "game.url"),
            ("[snapshots]\npercent = 101".to_owned(), "0 to 100"),
        ] {
            let error = format!("{:#}", Suite::parse(&bad).expect_err(&bad));
            assert!(error.contains(told), "{bad}: {error}");
        }
    }
}
