//! Keys by their web code (`KeyboardEvent.code`), translated for Chrome.

use anyhow::{Result, bail};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Key {
    pub code: String,
    /// `KeyboardEvent.key` on a US keyboard.
    pub key: String,
    /// The old `keyCode`, which many games still read.
    pub number: u32,
}

const NAMED: [(&str, &str, u32); 26] = [
    ("Space", " ", 32),
    ("Enter", "Enter", 13),
    ("Escape", "Escape", 27),
    ("Tab", "Tab", 9),
    ("Backspace", "Backspace", 8),
    ("Delete", "Delete", 46),
    ("ArrowLeft", "ArrowLeft", 37),
    ("ArrowUp", "ArrowUp", 38),
    ("ArrowRight", "ArrowRight", 39),
    ("ArrowDown", "ArrowDown", 40),
    ("ShiftLeft", "Shift", 16),
    ("ShiftRight", "Shift", 16),
    ("ControlLeft", "Control", 17),
    ("ControlRight", "Control", 17),
    ("AltLeft", "Alt", 18),
    ("AltRight", "Alt", 18),
    ("Home", "Home", 36),
    ("End", "End", 35),
    ("PageUp", "PageUp", 33),
    ("PageDown", "PageDown", 34),
    ("Comma", ",", 188),
    ("Period", ".", 190),
    ("Slash", "/", 191),
    ("Minus", "-", 189),
    ("Equal", "=", 187),
    ("Backquote", "`", 192),
];

pub(crate) fn find(code: &str) -> Result<Key> {
    let made = |key: &str, number: u32| Key {
        code: code.to_owned(),
        key: key.to_owned(),
        number,
    };
    if let Some((_, key, number)) = NAMED.iter().find(|(name, ..)| *name == code) {
        return Ok(made(key, *number));
    }
    let only = |prefix: &str| {
        let mut rest = code.strip_prefix(prefix)?.chars();
        rest.next().filter(|_| rest.next().is_none())
    };
    if let Some(letter) = only("Key").filter(char::is_ascii_uppercase) {
        let lower = letter.to_ascii_lowercase().to_string();
        return Ok(made(&lower, u32::from(letter)));
    }
    if let Some(digit) = only("Digit").filter(char::is_ascii_digit) {
        return Ok(made(&digit.to_string(), u32::from(digit)));
    }
    if let Some(n @ 1..=12) = code.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()) {
        return Ok(made(code, 111 + n));
    }
    bail!("unknown key {code}; use a KeyboardEvent.code such as KeyW, Digit1, ArrowLeft or Space")
}

/// The key that writes this character on a US keyboard, if one does without a second key.
pub(crate) fn writes(letter: char) -> Option<Key> {
    let code = match letter {
        'a'..='z' | 'A'..='Z' => format!("Key{}", letter.to_ascii_uppercase()),
        '0'..='9' => format!("Digit{letter}"),
        _ => NAMED
            .iter()
            .find(|(_, key, _)| key.chars().eq([letter]))
            .map(|(code, ..)| (*code).to_owned())?,
    };
    let key = find(&code).ok()?;
    Some(Key {
        key: letter.to_string(),
        ..key
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_have_the_values_a_browser_sends() {
        for (code, key, number) in [
            ("KeyW", "w", 87),
            ("Digit1", "1", 49),
            ("ArrowLeft", "ArrowLeft", 37),
            ("F5", "F5", 116),
        ] {
            let found = find(code).unwrap();
            assert_eq!((found.key.as_str(), found.number), (key, number));
        }
        for bad in ["w", "Keyw", "KeyWW", "Digit", "F13", ""] {
            assert!(find(bad).is_err(), "{bad}");
        }
    }
}
