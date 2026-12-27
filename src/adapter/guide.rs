//! Short written help an agent reads when it needs it, so it costs nothing until then.

use std::{fs, io::Write, path::Path};

use anyhow::{Context, Result};

const TOPICS: [(&str, &str, &str); 79] = [
    (
        "workflow",
        "from idea to a tested game, step by step",
        include_str!("../../guide/workflow.md"),
    ),
    (
        "hook",
        "the window.game / GameHook contract, with code",
        include_str!("../../guide/hook.md"),
    ),
    (
        "tape",
        "record a person playing, and play it again as a test",
        include_str!("../../guide/tape.md"),
    ),
    (
        "team",
        "one command that checks a game, compares pictures and writes a report, also in CI",
        include_str!("../../guide/team.md"),
    ),
    (
        "code",
        "how to lay out the code: folders, layers, names, tests, saves; three.js and Unity",
        include_str!("../../guide/code.md"),
    ),
    (
        "genres",
        "what to build first and what to test: action, platformer, RPG, MMO, puzzle, racing, strategy...",
        include_str!("../../guide/genres.md"),
    ),
    (
        "puzzle",
        "levels that can be solved, proof of it, making levels, undo and hints",
        include_str!("../../guide/puzzle.md"),
    ),
    (
        "kit/prove.js",
        "code: the shortest way through a puzzle, or proof that there is none; is there exactly one answer?",
        include_str!("../../kit/prove.js"),
    ),
    (
        "cards",
        "effects as data, their order, luck in the state, balance with bots",
        include_str!("../../guide/cards.md"),
    ),
    (
        "kit/cards.js",
        "code: effects that set off effects, with a log; piles, a die in the state, which card wins too often",
        include_str!("../../kit/cards.js"),
    ),
    (
        "idle",
        "prices that grow, numbers without a top, time away",
        include_str!("../../guide/idle.md"),
    ),
    (
        "kit/big.js",
        "code: numbers beyond 1e308, how to write them, prices of many, buy all",
        include_str!("../../kit/big.js"),
    ),
    (
        "rhythm",
        "the audio as the clock, judging, calibration",
        include_str!("../../guide/rhythm.md"),
    ),
    (
        "kit/beat.js",
        "code: song clock, changes of speed, judging of keys, how late a player is, sounds ahead of time",
        include_str!("../../kit/beat.js"),
    ),
    (
        "online",
        "multiplayer: who decides, which APIs, messages, tests with several players, load",
        include_str!("../../guide/online.md"),
    ),
    (
        "2d",
        "sprites, pixels, layers, cameras",
        include_str!("../../guide/2d.md"),
    ),
    (
        "2.5d",
        "a side view with depth, drawn figures in a 3D world, isometric: which one, rules, code",
        include_str!("../../guide/2.5d.md"),
    ),
    (
        "kit/paper.js",
        "code: drawn figures that stand in a 3D world, with light, shadow and 4 or 8 directions; three.js",
        include_str!("../../kit/paper.js"),
    ),
    (
        "scene",
        "2D or 3D, how a scene and a map are made, step by step, and with which tools",
        include_str!("../../guide/scene.md"),
    ),
    (
        "look",
        "model, base colour, texture, shading, light, fog, rain, post-processing: what each is, order, code",
        include_str!("../../guide/look.md"),
    ),
    (
        "character",
        "a 3D or 2D character made of parts: body, hair, armour, weapons; order, rules, code",
        include_str!("../../guide/character.md"),
    ),
    (
        "make",
        "a weapon, item, prop, tree or simple monster from a short recipe, with clips; no Blender",
        include_str!("../../guide/make.md"),
    ),
    (
        "figure",
        "a 2D hero or enemy from a recipe of shapes, drawn and moved: idle, run, attack; no image generator",
        include_str!("../../guide/figure.md"),
    ),
    (
        "effect",
        "hit, dust, slash, lightning, flame, burst: draw one as a sheet of frames, show it; the trail of a blade",
        include_str!("../../guide/effect.md"),
    ),
    (
        "kit/map.js",
        "code: a map from text or Tiled, for drawing, walls and path finding; tiles that join, turned tiles",
        include_str!("../../kit/map.js"),
    ),
    (
        "styles",
        "24 looks in 3D and 2D: how to make each, which fits the game, what looks cheap",
        include_str!("../../guide/styles.md"),
    ),
    (
        "realistic",
        "a realistic place: ground, water, grass, trees, time of day, baked light, phones",
        include_str!("../../guide/realistic.md"),
    ),
    (
        "kit/look.js",
        "code: rain and post-processing for three.js",
        include_str!("../../kit/look.js"),
    ),
    (
        "kit/ground.js",
        "code for WebGPURenderer: ground from layers of texture, still water",
        include_str!("../../kit/ground.js"),
    ),
    (
        "kit/grass.js",
        "code for WebGPURenderer: wind, and grass that bends in it",
        include_str!("../../kit/grass.js"),
    ),
    (
        "kit/tree.js",
        "code for WebGPURenderer: trees with leaves that move",
        include_str!("../../kit/tree.js"),
    ),
    (
        "kit/day.js",
        "code for WebGPURenderer: sun, sky, fog and light for every hour",
        include_str!("../../kit/day.js"),
    ),
    (
        "kit/look-gpu.js",
        "code for WebGPURenderer: rain and post-processing",
        include_str!("../../kit/look-gpu.js"),
    ),
    (
        "light",
        "a black, flat or slow picture",
        include_str!("../../guide/light.md"),
    ),
    (
        "terrain",
        "an island, hills or a canyon from a short recipe; heights, tiles, standing on the ground",
        include_str!("../../guide/terrain.md"),
    ),
    (
        "optimise",
        "budgets, what to measure, which fix first",
        include_str!("../../guide/optimise.md"),
    ),
    (
        "techniques",
        "which technique solves which problem, and when you do not need it",
        include_str!("../../guide/techniques.md"),
    ),
    (
        "feel",
        "movement, camera, animation, sound, menus, players with other needs",
        include_str!("../../guide/feel.md"),
    ),
    (
        "kit/path.js",
        "code: A*, straight ways, flow field for crowds",
        include_str!("../../kit/path.js"),
    ),
    (
        "bot",
        "code that reacts and plays: can the game be won, and how often?",
        include_str!("../../guide/bot.md"),
    ),
    (
        "balance",
        "is it too easy, too hard, or luck? does the economy hold for days? is anything lost or doubled?",
        include_str!("../../guide/balance.md"),
    ),
    (
        "kit/economy.js",
        "code: plays an economy for days with five kinds of buyers, and finds dead ends and money that piles up",
        include_str!("../../kit/economy.js"),
    ),
    (
        "kit/Economy.cs",
        "code: the same in C#, for an Edit Mode test in Unity",
        include_str!("../../kit/Economy.cs"),
    ),
    (
        "money",
        "ways to earn by genre, ads that do no harm, a fair shop, what to count",
        include_str!("../../guide/money.md"),
    ),
    (
        "wallet",
        "purchases that count once: server, receipts, refunds, and how to test them",
        include_str!("../../guide/wallet.md"),
    ),
    (
        "kit/wallet.rs",
        "code: gems as a book that only grows, in plain Rust for a server",
        include_str!("../../kit/wallet.rs"),
    ),
    (
        "kit/wallet.sql",
        "code: the same as PostgreSQL tables",
        include_str!("../../kit/wallet.sql"),
    ),
    (
        "stores",
        "what Google Play, App Store, Steam, web portals and Indonesia ask for",
        include_str!("../../guide/stores.md"),
    ),
    (
        "simulator",
        "shop and job simulators: queue, shelves, money, the evening, upgrades; what works in Indonesia",
        include_str!("../../guide/simulator.md"),
    ),
    (
        "kit/shop.js",
        "code: shelves with slots, a queue, whole coins and the book of the day",
        include_str!("../../kit/shop.js"),
    ),
    (
        "kit/Shop.cs",
        "code: the same in C# for Unity",
        include_str!("../../kit/Shop.cs"),
    ),
    (
        "kit/days.js",
        "code: four keepers play 30 days in a moment; finds where a game gets stuck, and saves that go wrong",
        include_str!("../../kit/days.js"),
    ),
    (
        "kit/Days.cs",
        "code: the same in C#, for an Edit Mode test in Unity",
        include_str!("../../kit/Days.cs"),
    ),
    (
        "kit/solve.js",
        "code: finds the keys that win a level, or that none were found; for platformers and puzzles",
        include_str!("../../kit/solve.js"),
    ),
    (
        "kit/ai.js",
        "code: state machine, choice by score, sight, arrive, keep apart, aim ahead",
        include_str!("../../kit/ai.js"),
    ),
    (
        "kit/space.js",
        "code: who is near, reusing objects",
        include_str!("../../kit/space.js"),
    ),
    (
        "heavy",
        "heavy models, levels of detail, a large world within a limit of memory",
        include_str!("../../guide/heavy.md"),
    ),
    (
        "kit/terrain.js",
        "code: height, kind and free places on a terrain from `game-mcp terrain`",
        include_str!("../../kit/terrain.js"),
    ),
    (
        "kit/world.js",
        "code: a large world in tiles, loaded near the player, within a limit",
        include_str!("../../kit/world.js"),
    ),
    (
        "kit/lod.js",
        "code: many copies, simpler the further away, at last a flat picture; three.js",
        include_str!("../../kit/lod.js"),
    ),
    (
        "kit/move.js",
        "code: collision with tiles, slopes, one-way floors, platform jump, dash",
        include_str!("../../kit/move.js"),
    ),
    (
        "kit/input.js",
        "code: actions from keys, gamepad and buttons on the screen; dead zone, remapping",
        include_str!("../../kit/input.js"),
    ),
    (
        "kit/Move.cs",
        "code: the same movement in C# for Unity",
        include_str!("../../kit/Move.cs"),
    ),
    (
        "kit/feel.js",
        "code: smooth follow, spring, curves, shake, hit stop",
        include_str!("../../kit/feel.js"),
    ),
    (
        "combat",
        "a fight that feels good and is fair: attack times, combo, parry, turns of the enemies, health; what to test",
        include_str!("../../guide/combat.md"),
    ),
    (
        "kit/fight.js",
        "code: attacks as data, combo, block, parry, dodge, stun, in whole steps",
        include_str!("../../kit/fight.js"),
    ),
    (
        "kit/Fight.cs",
        "code: the same fight rules in C# for Unity",
        include_str!("../../kit/Fight.cs"),
    ),
    (
        "kit/melee.js",
        "code: who a blow touches, aim help, whose turn it is to attack, health in two layers, damage numbers",
        include_str!("../../kit/melee.js"),
    ),
    (
        "kit/impact.js",
        "code: what a blow shows by its weight, how large its number, the sign before it",
        include_str!("../../kit/impact.js"),
    ),
    (
        "kit/marks.js",
        "code: rings, lines, clouds and the impact frame of a blow, drawn flat on a 2D canvas",
        include_str!("../../kit/marks.js"),
    ),
    (
        "kit/light.js",
        "code: dark figures lit by their blows on a 2D canvas: lamps, a shining trail, light on the edge",
        include_str!("../../kit/light.js"),
    ),
    (
        "kit/bloom.js",
        "code: glow, bloom, and a picture that gets smaller when a phone is slow, on a 2D canvas",
        include_str!("../../kit/bloom.js"),
    ),
    (
        "kit/Melee.cs",
        "code: the same in C# for Unity",
        include_str!("../../kit/Melee.cs"),
    ),
    (
        "kit/combo.js",
        "code: finds an endless combo and unfair moves before anyone plays",
        include_str!("../../kit/combo.js"),
    ),
    (
        "kit/effects.js",
        "code: showing effect sheets, the trail behind a blade (three.js)",
        include_str!("../../kit/effects.js"),
    ),
    (
        "kit/make.js",
        "code: seeded random, loot, hills, dungeon",
        include_str!("../../kit/make.js"),
    ),
    (
        "kit/rpg.js",
        "code: stats, levels, effects, quests, saves with versions",
        include_str!("../../kit/rpg.js"),
    ),
    (
        "kit/Rpg.cs",
        "code: the same in C# for Unity",
        include_str!("../../kit/Rpg.cs"),
    ),
    (
        "kit/net.js",
        "code: prediction, drawing others, sending changes, rate limit",
        include_str!("../../kit/net.js"),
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

/// Puts a `kit/` file in the folder of a game. Leaves a file that is already there alone.
pub fn copy(topic: &str, folder: &Path) -> Result<String> {
    let name = topic
        .strip_prefix("kit/")
        .context("only the code in kit/ can be copied; read the other topics")?;
    let text = read(topic)?;
    fs::create_dir_all(folder)?;
    let path = folder.join(name);
    fs::File::create_new(&path)
        .with_context(|| format!("could not create {}", path.display()))?
        .write_all(text.as_bytes())?;
    Ok(format!("copied to {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_copied_once_and_only_code() {
        let folder = tempfile::tempdir().unwrap();
        let kit = folder.path().join("kit");
        copy("kit/path.js", &kit).unwrap();
        fs::write(kit.join("path.js"), "mine").unwrap();
        assert!(copy("kit/path.js", &kit).is_err());
        assert_eq!(fs::read_to_string(kit.join("path.js")).unwrap(), "mine");
        assert!(copy("online", &kit).is_err());
        assert!(copy("kit/../../x", &kit).is_err());
    }

    #[test]
    fn every_topic_is_listed_and_short() {
        let list = read("").unwrap();
        for (name, _, text) in TOPICS {
            assert!(list.contains(name));
            assert_eq!(read(name).unwrap(), text);
            // C# needs more words for the same.
            let most = if name.ends_with(".cs") || name.ends_with(".rs") {
                10_000
            } else {
                7500
            };
            assert!(text.len() < most, "{name} is {} bytes", text.len());
        }
        assert!(read("nope").unwrap_err().to_string().contains("online:"));
    }
}
