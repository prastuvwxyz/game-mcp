//! The play script: whitespace-separated actions such as `press:Enter hold:ArrowRight step:60 shot:run`.

use anyhow::{Context, Result, bail, ensure};

use crate::expect::Expect;

/// Ten minutes of play at 60 steps a second. A bigger number is almost always a typo.
pub const MAX_STEPS: u32 = 36_000;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// The key goes down for one step.
    Press(String),
    /// The key stays down until released.
    Hold(String),
    Release(String),
    /// A real pointer press and release, in CSS pixels.
    Tap(f64, f64),
    /// Advance the game this many fixed steps.
    Step(u32),
    /// Take a screenshot under this name.
    Shot(String),
    /// Compare the game with what it should be now.
    Expect(Expect),
}

/// Parses a whole script, so a typo at the end is reported before anything runs.
pub fn parse(script: &str) -> Result<Vec<Action>> {
    script
        .split_whitespace()
        .map(|word| parse_action(word).with_context(|| format!("bad action `{word}`")))
        .collect()
}

fn parse_action(word: &str) -> Result<Action> {
    let (verb, value) = word.split_once(':').unwrap_or((word, ""));
    Ok(match verb {
        "press" => Action::Press(key(value)?),
        "hold" => Action::Hold(key(value)?),
        "release" => Action::Release(key(value)?),
        "tap" => {
            let (x, y) = value.split_once(',').context("use tap:<x>,<y>")?;
            let (x, y): (f64, f64) = (x.parse()?, y.parse()?);
            ensure!(
                x.is_finite() && y.is_finite() && x >= 0.0 && y >= 0.0,
                "coordinates must be zero or more"
            );
            Action::Tap(x, y)
        }
        "step" if value.is_empty() => Action::Step(1),
        "step" => {
            let steps = value.parse().context("use step:<count>")?;
            ensure!(
                (1..=MAX_STEPS).contains(&steps),
                "step count must be 1 to {MAX_STEPS}"
            );
            Action::Step(steps)
        }
        "shot" => {
            // The name becomes a file name, so it must not be able to leave the output folder.
            ensure!(
                !value.is_empty()
                    && value
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
                "use shot:<name> with letters, digits, - or _"
            );
            Action::Shot(value.to_owned())
        }
        "expect" => Action::Expect(Expect::parse(value)?),
        _ => bail!("unknown action; use press, hold, release, tap, step, shot or expect"),
    })
}

fn key(value: &str) -> Result<String> {
    ensure!(
        !value.is_empty() && value.chars().all(|c| c.is_ascii_alphanumeric()),
        "use a KeyboardEvent.code such as ArrowRight or Space"
    );
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_action() {
        assert_eq!(
            parse("press:Enter hold:ArrowRight step:60 release:ArrowRight\n tap:12,34.5 step shot:end-1").unwrap(),
            [
                Action::Press("Enter".into()),
                Action::Hold("ArrowRight".into()),
                Action::Step(60),
                Action::Release("ArrowRight".into()),
                Action::Tap(12.0, 34.5),
                Action::Step(1),
                Action::Shot("end-1".into()),
            ]
        );
        assert_eq!(parse("  ").unwrap(), []);
    }

    #[test]
    fn rejects_bad_actions() {
        for bad in [
            "jump",
            "press",
            "press:a'b",
            "step:0",
            "step:-1",
            "step:36001",
            "tap:1",
            "tap:NaN,1",
            "tap:-1,1",
            "shot",
            "shot:../x",
            "shot:a/b",
            "expect:score",
        ] {
            assert!(parse(bad).is_err(), "{bad} should be rejected");
        }
    }

    #[test]
    fn names_the_bad_action() {
        let error = format!("{:#}", parse("step:1 fly:3").unwrap_err());
        assert!(error.contains("fly:3"), "{error}");
    }
}
