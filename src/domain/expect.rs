//! `expect:score>=10`: a check on the game at that point of the script.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

/// Longer ones first, so `>=` is not read as `>`.
const OPERATORS: [(&str, Operator); 7] = [
    (">=", Operator::AtLeast),
    ("<=", Operator::AtMost),
    ("!=", Operator::Differs),
    ("==", Operator::Equals),
    (">", Operator::Above),
    ("<", Operator::Below),
    ("=", Operator::Equals),
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Operator {
    AtLeast,
    AtMost,
    Differs,
    Equals,
    Above,
    Below,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expect {
    /// As written, for the message.
    text: String,
    path: String,
    operator: Operator,
    value: Value,
}

impl Expect {
    pub(crate) fn parse(text: &str) -> Result<Self> {
        let usage = "use expect:<path><operator><value>, such as expect:hero.hp>=1; in a shell, put quotes around it";
        let at = text.find(['<', '>', '=', '!']).context(usage)?;
        let (path, rest) = text.split_at(at);
        let (operator, value) = OPERATORS
            .iter()
            .find_map(|(sign, operator)| Some((*operator, rest.strip_prefix(sign)?)))
            .context(usage)?;
        // `!==` would otherwise compare with the text "=7", and always pass.
        ensure!(
            !path.is_empty() && !value.is_empty() && !value.starts_with('='),
            usage
        );
        let value = literal(value);
        ensure!(
            value.is_number() || matches!(operator, Operator::Equals | Operator::Differs),
            "only numbers can be compared with < and >"
        );
        Ok(Self {
            text: text.to_owned(),
            path: path.to_owned(),
            operator,
            value,
        })
    }

    /// What is wrong, or `None` when the game is as expected. A path that does not exist is always wrong:
    /// a typo must not pass, not even with `!=`.
    pub(crate) fn check(&self, scene: &Value, state: &Value) -> Option<String> {
        let Some(actual) = find(scene, state, &self.path) else {
            return Some(format!("{}: there is no {}", self.text, self.path));
        };
        let numbers = actual.as_f64().zip(self.value.as_f64());
        let equal = numbers.map_or(actual == self.value, |(a, b)| a == b);
        let holds = match self.operator {
            Operator::Equals => equal,
            Operator::Differs => !equal,
            Operator::AtLeast => numbers.is_some_and(|(a, b)| a >= b),
            Operator::AtMost => numbers.is_some_and(|(a, b)| a <= b),
            Operator::Above => numbers.is_some_and(|(a, b)| a > b),
            Operator::Below => numbers.is_some_and(|(a, b)| a < b),
        };
        (!holds).then(|| format!("{}: {} is {actual}", self.text, self.path))
    }
}

/// A number, true, false or null; anything else is text.
fn literal(text: &str) -> Value {
    serde_json::from_str(text)
        .ok()
        .filter(|value: &Value| !value.is_object() && !value.is_array())
        .unwrap_or_else(|| text.into())
}

/// `scene` is the scene. Everything else is a path in the state, with `length` for the size of a list.
pub(crate) fn find(scene: &Value, state: &Value, path: &str) -> Option<Value> {
    if path == "scene" {
        return Some(scene.clone());
    }
    path.split('.')
        .try_fold(state.clone(), |value, name| match &value {
            Value::Array(items) if name == "length" => Some(items.len().into()),
            Value::Array(items) => items.get(name.parse::<usize>().ok()?).cloned(),
            _ => value.get(name).cloned(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn check(text: &str) -> Option<String> {
        let state = json!({
            "score": 7, "x": 1.5, "name": "ann", "won": false, "target": null,
            "hero": { "hp": 3 }, "enemies": [{ "hp": 1 }, { "hp": 2 }],
        });
        Expect::parse(text).unwrap().check(&json!("play"), &state)
    }

    #[test]
    fn a_game_as_expected_passes() {
        for text in [
            "score=7",
            "score==7.0",
            "score>=7",
            "score<=7",
            "score>6",
            "score<8",
            "score!=8",
            "x>1",
            "name=ann",
            "won=false",
            "target=null",
            "scene=play",
            "scene!=over",
            "hero.hp>0",
            "enemies.length=2",
            "enemies.1.hp=2",
        ] {
            assert_eq!(check(text), None, "{text}");
        }
    }

    #[test]
    fn a_difference_names_the_real_value() {
        assert_eq!(check("score>=10").unwrap(), "score>=10: score is 7");
        assert_eq!(
            check("scene=over").unwrap(),
            "scene=over: scene is \"play\""
        );
        for text in [
            "score!=7",
            "score>7",
            "score<7",
            "name=7",
            "name>1",
            "target>=0",
        ] {
            assert!(check(text).is_some(), "{text}");
        }
    }

    #[test]
    fn a_path_that_does_not_exist_never_passes() {
        for text in [
            "scores=7",
            "scores!=7",
            "hero.mp!=1",
            "enemies.2.hp!=1",
            "score.a!=1",
        ] {
            assert!(check(text).unwrap().contains("there is no"), "{text}");
        }
    }

    #[test]
    fn a_broken_check_is_refused_before_play() {
        for text in [
            "",
            "score",
            "score>=",
            ">=1",
            "score!7",
            "name>ann",
            "score===7",
            "score!==7",
        ] {
            assert!(Expect::parse(text).is_err(), "{text}");
        }
    }
}
