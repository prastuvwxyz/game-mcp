//! Short written help an agent reads when it needs it, so it costs nothing until then.

use anyhow::{Context, Result};

const TOPICS: [(&str, &str, &str); 22] = [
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
        "scene",
        "2D or 3D, how a scene and a map are made, step by step, and with which tools",
        include_str!("../guide/scene.md"),
    ),
    (
        "look",
        "model, base colour, texture, shading, light, fog, rain, post-processing: what each is, order, code",
        include_str!("../guide/look.md"),
    ),
    (
        "kit/map.js",
        "code: a map from text or Tiled, for drawing, walls and path finding",
        include_str!("../kit/map.js"),
    ),
    (
        "kit/look.js",
        "code: rain and post-processing for three.js",
        include_str!("../kit/look.js"),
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
    (
        "techniques",
        "which technique solves which problem, and when you do not need it",
        include_str!("../guide/techniques.md"),
    ),
    (
        "feel",
        "movement, camera, animation, sound, menus, players with other needs",
        include_str!("../guide/feel.md"),
    ),
    (
        "kit/path.js",
        "code: A*, straight ways, flow field for crowds",
        include_str!("../kit/path.js"),
    ),
    (
        "kit/ai.js",
        "code: state machine, choice by score, sight, arrive, keep apart, aim ahead",
        include_str!("../kit/ai.js"),
    ),
    (
        "kit/space.js",
        "code: who is near, reusing objects",
        include_str!("../kit/space.js"),
    ),
    (
        "kit/move.js",
        "code: collision with tiles, platform jump",
        include_str!("../kit/move.js"),
    ),
    (
        "kit/feel.js",
        "code: smooth follow, spring, curves, shake, hit stop",
        include_str!("../kit/feel.js"),
    ),
    (
        "kit/make.js",
        "code: seeded random, loot, hills, dungeon",
        include_str!("../kit/make.js"),
    ),
    (
        "kit/rpg.js",
        "code: stats, levels, effects, quests, saves with versions",
        include_str!("../kit/rpg.js"),
    ),
    (
        "kit/net.js",
        "code: prediction, drawing others, sending changes, rate limit",
        include_str!("../kit/net.js"),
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
