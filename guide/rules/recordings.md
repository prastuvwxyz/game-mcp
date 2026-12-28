# Where recordings come from

`kit/sounds/guns.json` and `kit/sounds/spells.json` are designs that people liked: copy one with `guide`, put recordings beside it, and `game-mcp sound make guns.json game/sounds`. No recordings come with them. Each asks for a folder `takes/` with names such as `takes/spark-1.wav`, `takes/spark-2.wav`; .ogg, .mp3 and .flac work too when the recipe says so. One good recording for each name is enough to begin, five to ten are better.

All packs below said CC0 when we read their pages in December 2026. Read the page again, write the pack into `ASSETS.md`, and use nothing that names another licence.

A name alone is a page: `opengameart.org/content/<name>`. `#` stands for the numbers.

| Pack | What we took from it |
|---|---|
| the-free-firearm-sound-library | cut with `sound cut --after 1.8 --apart 0.5` (smg `--apart 0.09 --before 0.03 --after 1.2`): `pistol-shot` 1911, Bersa, Walther, Ruger Mark III; `revolver-shot` 1917, S&W 642, Single Six; `smg-shot` Carl Gustav, PPSh; `rifle-shot`, `snap-shot` AK-47, AR-15, SKS; `sniper-shot` Mosin, Tikka, Arisaka, Savage; `lever-shot` Marlin, 1894; `shotgun-shot` Mossberg, Nova, Model 12 |
| 25-cc0-bang-firework-sfx | `bang` bang_#, cannon_# |
| 95-sfx-pack-beats-warrior-nian | `bang` snd_boss_explosion; `boom` snd_boss_explosion |
| sci-fi-sounds | `bang` explosionCrunch_#; `boom` explosionCrunch_# |
| 100-cc0-metal-and-wood-sfx | `creak-short` wood_squeak_#; `thunk` wood_hammer_#, wood_hit_# |
| 50-rpg-sound-effects | `creak-short` beltHandle#, creak# |
| medieval-sound-effects-weapon-textures | `bow-shot` Longbow, Recurve and Crossbow Shoot, cut with `--after 0.6` |
| 100-cc0-sfx-2 | `thunk` wood_hit_#; `shards` glass_#; `gust` air_# |
| 75-cc0-breaking-falling-hit-sfx | `thunk` wood_hit_02; `shards` glass_falling_#; `glass` glass_breaking_#; `rocks` rock_falling_#; `rockhit` rock_breaking_#, rock_hit_# |
| swish-bamboo-stick-weapon-swhoshes | `heavy-swish` swosh-#; `whoosh` swosh-# |
| wind-hit-time-morph | `heavy-swish` megaswosh1; `gust` megaswosh# |
| electricity-game-sound-pack | `zap` groundhit; `arc` crackleelectricityloop |
| sci-fi-aliens-and-cows-pack | `zap` gun-zap |
| sound-effects-from-monster-rpg-2 | `arcs` Arc; `arc` Arc; `freeze` freeze; `dark` Darkness# |
| electricity-sound-effects-0 | `sparks` continuousspark |
| 150-combat-sound-effects | `fire-impact` Fire Spell Impact; `ice-impact` Ice Spell Impact; `water-impact` Water Spell Impact; `wind-impact` Wind Spell Impact; `earth-impact` Earth Spell Impact; `heal-impact` Healing Spell Impact |
| catching-fire | `ignite` flame_0 |
| 80-cc0-rpg-sfx | `ignite` spell_fire_#; `sizzle` spell_fire_#; `bell` item_gem_# |
| fireball-1 | `fireball` jm-fx-fireball-01 |
| fire-crackling | `burn` fire-1 |
| fireplace-sound-loop | `burn` fire |
| ice-breakingshattering | `ice-break` LedasLuzta, LedasLuzta# |
| freeze-spell-0 | `freeze` freeze |
| 40-cc0-water-splash-slime-sfx | `splash` splash_#; `bubble` bubble_#; `flow` loop_water_# |
| wind | `windbed` wind_Wind, wind_Wind3 |
| moving-boulder | `grind` move_boulder_0 |
| various-sound-effects | `grind` grind_stone |
| impact | `rockhit` qubodupImpactStone |
| breaking-rock | `rockhit` rock_break_0 |
| bell-dingschimes | `bell` bell_ding# |
| random-sfx | `crystal` Crystal_Falls |
| misc-sfx-pack | `choir` HolyAa; `ghost` GhostAaah, GhostOhh, GhostOhh2, GhostOo |
| 3-dark-magic-spells | `dark` fout-# |
| ghost-breath | `breath` ghostbreath |
| nhfea-sound | `breath` sound_as_h_breath |
| 37-hitspunches | `any-punch` hit# |
| kenney.nl/assets/impact-sounds | `any-punch`, `punch` impactPunch_heavy_# |

## The other piles

One layer is enough: `{"versions":8,"level":-21,"layers":[{"way":"play","from":"step-grass","hits":0.03,"long":0.3,"damp":0.5}]}`.

| Piles of `cues.js`, `blows.js`, `ambience.js` | Recordings | `level` |
|---|---|---|
| step-grass, -soil, -sand, -stone, -wood, -snow, -water | fantozzis-footsteps-grasssand-stone, different-steps-on-wood-stone-leaves-gravel-and-mud, 4-dry-snow-steps, 100-cc0-sfx-2 | -21 |
| clash, slice, blade-swing, swish, armour, chain | 20-sword-sound-effects-attacks-and-clashes, 50-rpg-sound-effects, 100-cc0-metal-and-wood-sfx | by peak |
| beast-, undead-, slime-, bug-, man-, woman- | 80-cc0-creature-sfx, 80-cc0-creture-sfx-2, 16-monster-growls, zombies-sound-pack, female-rpg-voice-starter-pack; leave `hits` and `lands` out | -17 |
| menu-, coin, level-up | interface-sounds, 80-cc0-rpg-sfx; leave `hits` and `lands` out | -20 |
| forest, rain, cave, river, fire-bed | forest-bird-sounds, rain-loopable, loopable-dungeon-ambience, fireplace-sound-loop; `start` 0.2, `long` 8 | -24 |
