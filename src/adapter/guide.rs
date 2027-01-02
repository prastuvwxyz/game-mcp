//! Short written help an agent reads when it needs it, so it costs nothing until then.

use std::{fs, io::Write, path::Path};

use anyhow::{Context, Result};

use crate::domain::ideas::{self, Dealt};

/// A page of `guide/`: its group, its name, and what it is about.
macro_rules! page {
    ($group:literal, $name:literal, $about:literal) => {
        (
            $name,
            $about,
            include_str!(concat!("../../guide/", $group, "/", $name, ".md")),
        )
    };
}

/// A file of `kit/`, for the engine whose folder it is in.
macro_rules! code {
    ($file:literal, $about:literal) => {
        ($file, $about, include_str!(concat!("../../", $file)))
    };
}

#[rustfmt::skip]
const TOPICS: [(&str, &str, &str); 157] = [
    page!("start", "workflow", "from idea to a tested game, step by step"),
    page!("start", "hook", "the window.game / GameHook contract, with code"),
    page!("check", "tape", "record a person playing, and play it again as a test"),
    page!("check", "team", "one command that checks a game, compares pictures and writes a report, also in CI"),
    page!("start", "code", "how to lay out the code: folders, layers, names, tests, saves; three.js and Unity"),
    page!("start", "ideas", "one activity as many games, in any genre; different ways for the parts of a game; is a plan one game in many pictures?"),
    page!("start", "parts", "activities that play already, to copy into a game: haggle, dare, sneak, doubt, stow, tend, dark; how to join them and make them yours"),
    code!("kit/web/play.js", "code: the frame of a small game: title, parts that give something to each other, end, finger, keys, clock and hook"),
    code!("kit/web/haggle.js", "code: a part that plays: sell to guests who have heard the last price, and read their eyes"),
    code!("kit/web/dare.js", "code: a part that plays: push three things on, each with its own temper, before one bursts"),
    code!("kit/web/sneak.js", "code: a part that plays: fetch things behind the back of somebody who turns around"),
    code!("kit/web/doubt.js", "code: a part that plays: who lies about where they come from? Signs that may deceive, and few questions"),
    code!("kit/web/stow.js", "code: a part that plays: pack what falls into a small hold, and leave the rest behind"),
    code!("kit/web/tend.js", "code: a part that plays: three creatures, and each evening too little for all"),
    code!("kit/web/dark.js", "code: a part that plays: find what ticks in the dark, with a lamp that burns down"),
    page!("start", "genres", "what to build first and what to test: action, platformer, RPG, MMO, puzzle, racing, strategy..."),
    page!("rules", "puzzle", "levels that can be solved, proof of it, making levels, undo and hints"),
    code!("kit/web/prove.js", "code: the shortest way through a puzzle, or proof that there is none; is there exactly one answer?"),
    page!("rules", "cards", "effects as data, their order, luck in the state, balance with bots"),
    code!("kit/web/cards.js", "code: effects that set off effects, with a log; piles, a die in the state, which card wins too often"),
    page!("rules", "idle", "prices that grow, numbers without a top, time away"),
    code!("kit/web/big.js", "code: numbers beyond 1e308, how to write them, prices of many, buy all"),
    page!("rules", "rhythm", "the audio as the clock, judging, calibration"),
    code!("kit/web/beat.js", "code: song clock, changes of speed, judging of keys, how late a player is, sounds ahead of time"),
    page!("rules", "sound", "sounds from real recordings that fit what hits what; cut, make, compare without ears"),
    code!("kit/web/sound.js", "code: puts sounds together from piles while the game runs, never twice the same; wakes up after an interruption"),
    page!("rules", "recordings", "free recordings (CC0) for guns, bows, spells, steps, creatures and places: which pack, which files"),
    code!("kit/sounds/guns.json", "recipe: 7 guns, their echo, a bow; layers that people liked, for `game-mcp sound make`"),
    code!("kit/sounds/spells.json", "recipe: cast, flight and hit of fire, ice, lightning, water, wind, earth, light and dark"),
    code!("kit/web/meter.js", "code: how loud each kind of sound is after the mixer, and what is out of order; no ears needed"),
    code!("kit/web/piles.js", "code: which recording comes next, never the same twice in a row; sound.js needs it"),
    code!("kit/web/mixer.js", "code: volumes for effects, music, voice, place and menu; echo of a cave or hut; near and far; music steps back for a voice"),
    code!("kit/web/ambience.js", "code: wind, rain and birds without a loop that is heard; fires and rivers that stand somewhere"),
    code!("kit/web/cues.js", "code: guns, reload, 14 spells, steps on 9 grounds, creatures and menu as data, in time"),
    code!("kit/web/blows.js", "code: 14 weapons on 11 materials as data, in time with the animation; how hard a swing is, from the path of its tip"),
    page!("rules", "music", "a set of music for a game: screens, fight, danger, horror, boss; the recipe, levels without ears, music that answers the player"),
    code!("kit/web/music.js", "code: another part at the next bar, layers that follow a combo, dull with little health, a blow on the beat; needs sound.js"),
    code!("kit/music/chip.json", "recipe: calm, fight and boss without any recording, for `game-mcp music make`"),
    code!("kit/music/instruments.sh", "script: free recordings (CC0) of 63 instruments, only those you name, for `game-mcp music`"),
    code!("kit/music/kingdom.json", "recipe: menu, walk, fight and win for a castle or an inn, on free recordings"),
    page!("release", "online", "multiplayer: who decides, which APIs, messages, tests with several players, load"),
    page!("look", "2d", "sprites, pixels, layers, cameras"),
    page!("look", "2.5d", "a side view with depth, drawn figures in a 3D world, isometric: which one, rules, code"),
    code!("kit/web/paper.js", "code: drawn figures that stand in a 3D world, with light, shadow and 4 or 8 directions; three.js"),
    page!("look", "scene", "2D or 3D, how a scene and a map are made, step by step, and with which tools"),
    page!("look", "look", "model, base colour, texture, shading, light, fog, rain, post-processing: what each is, order, code"),
    page!("look", "character", "a 3D or 2D character made of parts: body, hair, armour, weapons; order, rules, code"),
    page!("look", "figure", "a 2D hero or enemy, no image generator: a ready body, clothes, armour and weapons to choose, 15 moves, 18 styles"),
    page!("look", "figure-parts", "what you draw yourself on a 2D figure: a part of its own, another body, a view from the front"),
    page!("look", "cartoon", "a figure as a cartoon: it is drawn anew, not filtered; how tall, what glows, limbs, light, eyes, and what goes wrong"),
    code!("kit/web/puppet.js", "code: a figure of `game-mcp puppet --live`, bent anew for every picture of the screen"),
    code!("kit/web/blade.js", "code: fire or water that follows the blade of such a figure, drawn as in anime"),
    code!("kit/web/swing.js", "code: the way of that blade in a blow, needed by blade.js"),
    code!("kit/web/blade-paint.js", "code: how the fire and the water look, needed by blade.js"),
    code!("kit/web/burst.js", "code: where a blow lands: a burst of fire or a splash of water, in the air or on the ground"),
    code!("kit/web/burst-paint.js", "code: how the burst looks, needed by burst.js"),
    code!("kit/web/splash-paint.js", "code: how the splash looks, needed by burst.js"),
    code!("kit/web/painter.js", "code: flat colours with hard edges by WebGL, needed by blade.js and burst.js"),
    page!("look", "puppet", "a picture you have stands and breathes: cut into parts with joints"),
    page!("look", "puppet-parts", "pictures of the parts of a figure from the side: walks, runs, jumps and strikes, 15 moves, as smooth as the screen"),
    page!("look", "puppet-side", "one picture of a figure from the side, cut into parts: the same 15 moves, and what is hidden drawn below"),
    page!("look", "trace", "a picture you have becomes shapes, sharp at any size, without its background"),
    page!("look", "make", "a weapon, item, prop, tree or simple monster from a short recipe, with clips; no Blender"),
    page!("look", "effect", "hit, dust, slash, lightning, flame, burst: draw one as a sheet of frames, show it; the trail of a blade"),
    code!("kit/web/map.js", "code: a map from text or Tiled, for drawing, walls and path finding; tiles that join, turned tiles"),
    page!("start", "styles", "24 looks in 3D and 2D: how to make each, which fits the game, what looks cheap"),
    page!("look", "realistic", "a realistic place: ground, water, grass, trees, time of day, baked light, phones"),
    code!("kit/web/look.js", "code: rain and post-processing for three.js"),
    code!("kit/web/ground.js", "code for WebGPURenderer: ground from layers of texture, still water"),
    code!("kit/web/grass.js", "code for WebGPURenderer: wind, and grass that bends in it"),
    code!("kit/web/tree.js", "code for WebGPURenderer: trees with leaves that move"),
    code!("kit/web/day.js", "code for WebGPURenderer: sun, sky, fog and light for every hour"),
    code!("kit/web/look-gpu.js", "code for WebGPURenderer: rain and post-processing"),
    page!("look", "hud", "what a HUD shows, where, how it behaves; how to check that it can be read"),
    page!("look", "hudlook", "a HUD with a look of its own: frames from the world of the game, icons, fonts, motion"),
    page!("rules", "settings", "every setting a game needs, its first value, the menu, saving; what stores and players ask for"),
    page!("rules", "deep", "bag, equipment, skill tree, quests, shop, and a HUD that changes between fight and town"),
    page!("rules", "screens", "title, pause, settings, inventory, shop, dialog, result: what each holds, and how to leave it"),
    code!("kit/web/hud.js", "code: bars, numbers, buttons, messages and signs at the edge, from the plan of `game-mcp hud`"),
    code!("kit/web/hud.css", "code: the layout of that HUD and its menus: safe area, size of text, high contrast"),
    code!("kit/web/alive.js", "code: a HUD that sways, counts, and lets coins fly to their number"),
    code!("kit/web/gear.js", "code: wear, compare, learn, buy, sell: rules without a picture"),
    code!("kit/web/screens.js", "code: the window with tabs: bag, skills, quests, shop"),
    code!("kit/web/screens.css", "code: how that window looks"),
    code!("kit/web/bag.js", "code: what the hero wears and carries, with what each thing changes"),
    code!("kit/web/camp.js", "code: a camp at night as the place of these pages: fire, sky, map, cart"),
    code!("kit/web/campfire.js", "code: its fire, blanket and hill"),
    code!("kit/web/campthings.js", "code: its map and cart"),
    code!("kit/web/arena-phone.css", "code: the same on a phone"),
    code!("kit/web/arena.js", "code: a bright arena as their place: stage, way over hills, posters, steps"),
    code!("kit/web/arena.css", "code: where all lies in the arena"),
    code!("kit/web/hangar-phone.css", "code: the same on a phone"),
    code!("kit/web/hangar.js", "code: a dark hall as their place: cells of light, reactor, planet, glass"),
    code!("kit/web/hangar.css", "code: where all lies in the hall"),
    code!("kit/web/sketch-phone.css", "code: the same on a phone"),
    code!("kit/web/sketch.js", "code: a sketchbook as their place: stickers, a tree, a list, a catalogue"),
    code!("kit/web/sketch.css", "code: where all lies in the book"),
    code!("kit/web/desk.js", "code: what lies on the desk beside the book"),
    code!("kit/web/parts.css", "code: the tree, a price and small screens, the same in every place"),
    code!("kit/web/merchant.js", "code: the hooded merchant of the camp"),
    code!("kit/web/camp.css", "code: where all lies in the camp, also on a phone"),
    code!("kit/web/bag.css", "code: how things, the hero and what changes look"),
    code!("kit/web/brush.js", "code: a camera and small helps for places painted on a canvas"),
    code!("kit/web/skills.js", "code: a tree of skills"),
    code!("kit/web/pages.js", "code: quests and a shop"),
    code!("kit/web/widgets.js", "code: effects, the team, a map, skills with keys, and which of it when"),
    code!("kit/web/widgets.css", "code: how these look"),
    code!("kit/web/stick.js", "code: a stick for a thumb that begins where the thumb lands"),
    code!("kit/web/settings.js", "code: settings that are kept, with first values from the system; loudness; undo by itself"),
    code!("kit/web/menu.js", "code: a settings menu for keys, gamepad, mouse and touch"),
    page!("look", "light", "a black, flat or slow picture"),
    page!("look", "terrain", "an island, hills or a canyon from a short recipe; heights, tiles, standing on the ground"),
    page!("check", "optimise", "budgets, what to measure, which fix first"),
    page!("start", "techniques", "which technique solves which problem, and when you do not need it"),
    page!("rules", "feel", "movement, camera, animation, sound, menus, players with other needs"),
    code!("kit/web/path.js", "code: A*, straight ways, flow field for crowds"),
    page!("check", "check", "find crashes, dead buttons and unearned wins without a script or a bot"),
    page!("check", "bot", "code that reacts and plays: can the game be won, and how often?"),
    page!("rules", "balance", "is it too easy, too hard, or luck? does the economy hold for days? is anything lost or doubled?"),
    code!("kit/web/economy.js", "code: plays an economy for days with five kinds of buyers, and finds dead ends and money that piles up"),
    code!("kit/unity/Economy.cs", "code: the same in C#, for an Edit Mode test in Unity"),
    page!("release", "money", "ways to earn by genre, ads that do no harm, a fair shop, what to count"),
    page!("release", "wallet", "purchases that count once: server, receipts, refunds, and how to test them"),
    code!("kit/server/wallet.rs", "code: gems as a book that only grows, in plain Rust for a server"),
    code!("kit/server/wallet.sql", "code: the same as PostgreSQL tables"),
    page!("release", "stores", "what Google Play, App Store, Steam, web portals and Indonesia ask for"),
    page!("rules", "simulator", "shop and job simulators: queue, shelves, money, the evening, upgrades; what works in Indonesia"),
    code!("kit/web/shop.js", "code: shelves with slots, a queue, whole coins and the book of the day"),
    code!("kit/unity/Shop.cs", "code: the same in C# for Unity"),
    code!("kit/web/days.js", "code: four keepers play 30 days in a moment; finds where a game gets stuck, and saves that go wrong"),
    code!("kit/unity/Days.cs", "code: the same in C#, for an Edit Mode test in Unity"),
    code!("kit/web/solve.js", "code: finds the keys that win a level, or that none were found; for platformers and puzzles"),
    code!("kit/web/ai.js", "code: state machine, choice by score, sight, arrive, keep apart, aim ahead"),
    code!("kit/web/space.js", "code: who is near, reusing objects"),
    page!("check", "heavy", "heavy models, levels of detail, a large world within a limit of memory"),
    code!("kit/web/terrain.js", "code: height, kind and free places on a terrain from `game-mcp terrain`"),
    code!("kit/web/world.js", "code: a large world in tiles, loaded near the player, within a limit"),
    code!("kit/web/lod.js", "code: many copies, simpler the further away, at last a flat picture; three.js"),
    code!("kit/web/move.js", "code: collision with tiles, slopes, one-way floors, platform jump, dash"),
    code!("kit/web/input.js", "code: actions from keys, gamepad and buttons on the screen; dead zone, remapping"),
    code!("kit/unity/Move.cs", "code: the same movement in C# for Unity"),
    code!("kit/web/feel.js", "code: smooth follow, spring, curves, shake, hit stop"),
    page!("rules", "combat", "a fight that feels good and is fair: attack times, combo, parry, turns of the enemies, health; what to test"),
    code!("kit/web/fight.js", "code: attacks as data, combo, block, parry, dodge, stun, in whole steps"),
    code!("kit/unity/Fight.cs", "code: the same fight rules in C# for Unity"),
    code!("kit/web/melee.js", "code: who a blow touches, aim help, whose turn it is to attack, health in two layers, damage numbers"),
    code!("kit/web/impact.js", "code: what a blow shows by its weight, how large its number, the sign before it"),
    code!("kit/web/marks.js", "code: rings, lines, clouds and the impact frame of a blow, drawn flat on a 2D canvas"),
    code!("kit/unity/Melee.cs", "code: the same in C# for Unity"),
    code!("kit/web/combo.js", "code: finds an endless combo and unfair moves before anyone plays"),
    code!("kit/web/effects.js", "code: showing effect sheets, the trail behind a blade (three.js)"),
    code!("kit/web/light.js", "code: dark figures lit by their blows on a 2D canvas: lamps, a shining trail, light on the edge"),
    code!("kit/web/bloom.js", "code: glow, bloom, and a picture that gets smaller when a phone is slow, on a 2D canvas"),
    code!("kit/web/make.js", "code: seeded random, loot, hills, dungeon"),
    code!("kit/web/rpg.js", "code: stats, levels, effects, quests, saves with versions"),
    code!("kit/unity/Rpg.cs", "code: the same in C# for Unity"),
    code!("kit/web/net.js", "code: prediction, drawing others, sending changes, rate limit"),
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

/// The code of a HUD, by the names its page asks for.
pub fn hud_code(with_screens: bool) -> Result<Vec<(&'static str, String)>> {
    let hud = [
        "hud.js",
        "hud.css",
        "settings.js",
        "menu.js",
        "stick.js",
        "alive.js",
    ];
    let screens = [
        "gear.js",
        "screens.js",
        "screens.css",
        "bag.js",
        "camp.js",
        "campfire.js",
        "campthings.js",
        "merchant.js",
        "camp.css",
        "arena.js",
        "arena.css",
        "arena-phone.css",
        "hangar.js",
        "hangar.css",
        "hangar-phone.css",
        "sketch.js",
        "sketch.css",
        "sketch-phone.css",
        "desk.js",
        "parts.css",
        "bag.css",
        "brush.js",
        "skills.js",
        "pages.js",
        "widgets.js",
        "widgets.css",
    ];
    hud.into_iter()
        .chain(screens.into_iter().filter(|_| with_screens))
        .map(|name| Ok((name, read(&format!("kit/web/{name}"))?)))
        .collect()
}

/// Puts a `kit/` file in the folder of a game. Leaves a file that is already there alone.
pub fn copy(topic: &str, folder: &Path) -> Result<String> {
    let (_, name) = topic
        .strip_prefix("kit/")
        .and_then(|file| file.split_once('/'))
        .context("only the code in kit/ can be copied; read the other topics")?;
    let text = read(topic)?;
    fs::create_dir_all(folder)?;
    let path = folder.join(name);
    fs::File::create_new(&path)
        .with_context(|| format!("could not create {}", path.display()))?
        .write_all(text.as_bytes())?;
    Ok(format!("copied to {}", path.display()))
}

/// Puts a game in a folder that is made from these ideas and runs already, with its plan. What is there gets changed,
/// while loose pieces were thrown out. Never overwrites.
pub fn save_plan(about: &str, dealt: &[Dealt], folder: &Path) -> Result<String> {
    fs::create_dir_all(folder)?;
    let plan = ("plan.json".to_owned(), ideas::plan(dealt));
    let own = ideas::files(about, dealt);
    for (name, text) in [plan].iter().chain(&own) {
        let path = folder.join(name);
        fs::File::create_new(&path)
            .with_context(|| format!("could not create {}", path.display()))?
            .write_all(text.as_bytes())?;
    }
    for file in ideas::copies(dealt).chain(["kit/web/play.js"]) {
        copy(file, folder)?;
    }
    let (place, empty) = (
        folder.display(),
        own.iter()
            .filter(|(name, _)| name.starts_with("own"))
            .map(|(name, _)| name.as_str()),
    );
    Ok(format!(
        "Saved in {place}: a game that runs from title to end. Try it now: game-mcp play {place} press:Enter step:60 shot:first\n\
         - main.js: the list of its parts, what each gives to the next, and the words of the story. Begin there.\n\
         - {}: parts that play already. Keep their rules, and rewrite `draw` and the words.\n\
         - still empty, for you to write: {}\n\
         - play.js: title, pauses, end, finger and keys, clock and hook. Leave it as it is.\n\
         - plan.json: fill in `gives`, bend `does`, keep the lines with `copy`.\n\
         Change this game, do not begin another (guide: parts).",
        ideas::copies(dealt)
            .map(|file| file.trim_start_matches("kit/web/"))
            .collect::<Vec<_>>()
            .join(", "),
        empty.collect::<Vec<_>>().join(", "),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_is_saved_once_with_the_code_it_names() {
        let folder = tempfile::tempdir().unwrap();
        let wish = ideas::Wish {
            parts: ["check in", "carry luggage", "night patrol"]
                .map(str::to_owned)
                .to_vec(),
            ..ideas::Wish::default()
        };
        let dealt = ideas::deal(&wish).unwrap();
        save_plan("an inn", &dealt, folder.path()).unwrap();
        let text = fs::read_to_string(folder.path().join("plan.json")).unwrap();
        let plan = ideas::Plan::read(&text).unwrap();
        let named: Vec<_> = plan.parts.iter().filter(|it| !it.copy.is_empty()).collect();
        assert_eq!(named.len(), 3);
        for part in named {
            let name = part.copy.rsplit('/').next().unwrap();
            assert!(folder.path().join(name).exists(), "{name}");
        }
        assert!(
            save_plan("an inn", &dealt, folder.path()).is_err(),
            "never overwrites"
        );
    }

    #[test]
    fn code_is_copied_once_and_only_code() {
        let folder = tempfile::tempdir().unwrap();
        let kit = folder.path().join("kit");
        copy("kit/web/path.js", &kit).unwrap();
        fs::write(kit.join("path.js"), "mine").unwrap();
        assert!(copy("kit/web/path.js", &kit).is_err());
        assert_eq!(fs::read_to_string(kit.join("path.js")).unwrap(), "mine");
        assert!(copy("online", &kit).is_err());
        assert!(copy("kit/web/../../x", &kit).is_err());
    }

    #[test]
    fn every_topic_is_listed_and_short() {
        let list = read("").unwrap();
        for (name, _, text) in TOPICS {
            assert!(list.contains(name));
            assert_eq!(read(name).unwrap(), text);
            // C# needs more words for the same, and a recipe is copied, not read.
            let most = if name.ends_with(".cs") || name.ends_with(".rs") || name.ends_with(".json")
            {
                10_000
            } else {
                7500
            };
            assert!(text.len() < most, "{name} is {} bytes", text.len());
        }
        assert!(read("nope").unwrap_err().to_string().contains("online:"));
    }
}
