//! Short written help an agent reads when it needs it, so it costs nothing until then.

use anyhow::{Context, Result};

const TOPICS: [(&str, &str, &str); 8] = [
    (
        "workflow",
        "from idea to a tested game, step by step",
        include_str!("../guide/workflow.md"),
    ),
    (
        "hook",
        "the window.game / GameHook contract, with code",
        include_str!("../guide/hook.md"),
    ),
    (
        "genres",
        "what to build first and what to test: action, platformer, RPG, MMO, puzzle, racing, strategy...",
        include_str!("../guide/genres.md"),
    ),
    (
        "online",
        "multiplayer: who decides, which APIs, messages, tests with several players, load",
        include_str!("../guide/online.md"),
    ),
    (
        "2d",
        "sprites, pixels, layers, cameras",
        include_str!("../guide/2d.md"),
    ),
    (
        "light",
        "a black, flat or slow picture",
        include_str!("../guide/light.md"),
    ),
    (
        "terrain",
        "heights, tiles, standing on the ground",
        include_str!("../guide/terrain.md"),
    ),
    (
        "optimise",
        "budgets, what to measure, which fix first",
        include_str!("../guide/optimise.md"),
    ),
];

/// One topic, or the list of topics when `topic` is empty.
pub fn read(topic: &str) -> Result<String> {
    let list = || {
        TOPICS
            .map(|(name, about, _)| format!("{name}: {about}"))
            .join("\n")
    };
    if topic.is_empty() {
        return Ok(list());
    }
    TOPICS
        .iter()
        .find(|(name, ..)| *name == topic)
        .map(|(.., text)| (*text).to_owned())
        .with_context(|| format!("no topic {topic}; there are:\n{}", list()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_topic_is_listed_and_short() {
        let list = read("").unwrap();
        for (name, _, text) in TOPICS {
            assert!(list.contains(name));
            assert_eq!(read(name).unwrap(), text);
            assert!(text.len() < 7000, "{name} is {} bytes", text.len());
        }
        assert!(read("nope").unwrap_err().to_string().contains("online:"));
    }
}
