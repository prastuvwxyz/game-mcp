# game-mcp

Lets an AI agent play your game: open it, press keys, move time forward, see what is in the scene and why something is missing, try values, and measure. One tool for web games (three.js, PixiJS, Phaser, Canvas) and Unity, 2D and 3D, from a shell or over MCP. The game needs no changes.

![The example arena](docs/arena.png)

**Status: 0.7, early.** Unity has so far been run only with Unity 6000.6 on macOS in batch mode, with the built-in render pipeline.

## Why

A screenshot does not prove a game works, and real time makes every run different. game-mcp stops the clock. Time moves only when the agent says `step`, so the same seed and script give the same result, and a bug can be replayed.

## Install

Needs Rust. Web games need Chrome or Chromium; with [`chrome-headless-shell`](https://googlechromelabs.github.io/chrome-for-testing/) on the PATH it starts quicker, and no icon comes and goes in the Dock of a Mac. Unity games need Unity 6 and the [Unity CLI](https://docs.unity.com/en-us/unity-cli).

```sh
cargo install --git https://github.com/prastuvwxyz/game-mcp
```

## Use it from a shell

```sh
git clone https://github.com/prastuvwxyz/game-mcp && cd game-mcp
game-mcp play examples/arena --seed 7 press:Enter step:240 hold:ArrowRight step:40 shot:play
```

It prints `scene`, `state`, `errors`, `nonfinite` (state values that are NaN or Infinity), `passed` (how many `expect`s held), `failed` (every one that did not) and the screenshot paths as JSON. Exit code 0 means clean, 1 means the run failed, 3 means the game ran but something is wrong.

| Action | Meaning |
|---|---|
| `press:Enter` | Key down for one step. Keys are `KeyboardEvent.code` values |
| `hold:ArrowRight`, `release:ArrowRight` | Key held until released |
| `tap:640,360` | A real pointer press and release; a finger with `--touch` |
| `click:Start+game`, `click:#start` | Click what a person would call this; fails when it is covered, disabled or outside the screen. `+` is a space. Web only |
| `type:Ann` | Write into the field that has the cursor, or press the keys when there is none, web only |
| `touch:1,120,280`, `lift:1` | Finger 1 goes down, or moves when it is down; then up. Several fingers at once, web only |
| `step:60` | Move the game 60 steps, usually one second |
| `bot:3600` | Let a bot play until the scene changes, 3600 steps at most |
| `sheet` | Pictures of every thing alone, large, from four sides; `sheet:chair` shows one from six. Look, repair, look again, then the next (`guide workflow`). Web only |
| `look:hero` | Does the picture look right? Light, colours, flicker, shadows, textures, asset licences, and whether the hero stands out (`guide look`). Web only |
| `keep:gold` | Remember it; every later `keep:gold` fails when it changed. With several players, what all have together |
| `reload` | Load the page again, as when a player comes back: only the save is left. Web only |
| `bot:3600,live` | The same at normal speed, for a game with a server. With `--players 4`, all four play it together |
| `move:x,y`, `drag:x1,y1,x2,y2`, `wheel:120` | Pointer, web only |
| `size:390x844` | Another screen size |
| `shot:name` | Screenshot |
| `watch` | From here on, check everything that moves in every step: does it jump, rush, blink, tremble, slide its feet, fall out of the world, or stand in another of its kind? Told at `watch:end` or the end of the script. `watch:picture` also looks for flashes; `watch:-arrow` leaves out what may jump. Web only |
| `restart`, `restart:3000` | The game's server crashes and comes back after so many real milliseconds; start it with `--server "<command>"`. Web only |
| `tape`, `tape:1` | Play a recording to its end, or to two seconds before its first marked bug. Fails when the game is not as it was; `tape:free` does not compare. See `guide tape`. Web only |
| `layout` | Check the buttons, fields and words on the page: cut off, covered, on top of each other, too small. Web only |
| `hud`, `hud:-font` | Can the words over the game be read on this very picture, does the camera of a phone hide any, do thumbs reach the buttons, does anything flash? `-kind` for what is meant so. Chrome only |
| `sight:grey`, `sight:no-green`, `sight:blurred`, `sight:usual` | The next shots as these eyes see them. Chrome only |
| `wait:500` | Let 500 real milliseconds pass at normal speed, for a game with a server |
| `until:players>=2` | Run at normal speed until this holds, 10 seconds at most |
| `away:3000` | The tab is hidden for 3 real seconds; with several players the others play on. Web only |
| `player:2` | The next actions are the second player's (`--players 2`), web only |
| `net:200`, `net:offline`, `net:online` | Slow or cut the network, web only |
| `expect:score>=10` | Check the game at this point |

The target is a web game's folder (with an `index.html`), a localhost URL such as your dev server, or a Unity project's folder.

### Turn a script into a test

```sh
game-mcp play examples/arena --seed 7 "press:Enter step:1 expect:scene=play step:900 expect:score>=10 expect:hero.hp>0"
```

The exit code says whether it passed, so this line works as a test in CI. A failed check says what it found: `score>=10: score is 7`.

- The left side is `scene`, or a path in the state: `hero.hp`, `enemies.0.x`, `enemies.length`.
- The operators are `=`, `!=`, `>`, `>=`, `<` and `<=`. The value has no spaces.
- A field that does not exist always fails, so a typo cannot pass.
- The script keeps going after a failed check, so one run shows everything that is wrong.
- In a shell, keep the quotes: without them `>` writes to a file.

### Look, measure, compare

```sh
game-mcp inspect examples/arena press:Enter step:60              # the scene as a tree
game-mcp inspect examples/arena press:Enter step:60 --find hero  # one object in full
game-mcp check examples/arena                                   # where does it break? no script, no bot
game-mcp measure examples/arena press:Enter --steps 300          # time, draw calls, leaks, findings
game-mcp ideas "a small gym" --part "heavy bag" --part "work"   # ways to play that differ from each other
game-mcp ideas "a farm" --part feeding --part selling --part mending --save my-game   # a small game that runs, to be changed
game-mcp ideas --part barbell --genre horror          # one activity, many games
game-mcp play my-game --bot bot.js bot:7200 --seeds 20 --choices fair,greedy --score coins   # does the choice matter?
game-mcp model keep my-game --thing hero --file hero.glb         # a thing that code makes at every start, as a light file
game-mcp speed examples/forest press:Enter step:60               # how long it takes to start, fps on your graphics card, and what takes the time
game-mcp play examples/arena press:Enter step:900 --seeds 20     # 20 seeds: who fails, how numbers spread
game-mcp path examples/arena press:Enter step:60 --from hero --to enemies   # can it walk there?
game-mcp serve examples/village                                  # play it yourself in a browser
game-mcp serve examples/village --phone                          # play it on your phone: how soon it starts, and does it stay smooth?
game-mcp serve examples/forest                                   # arrows walk, 1 to 4 time of day, R rain
sh examples/island/make.sh && game-mcp serve examples/island   # makes its models first; WASD, J, Space, E
game-mcp serve examples/world                                    # arrows drive, Space faster, L levels of detail
game-mcp serve examples/duel                                     # WASD, J attack, U heavy, K block, L dodge
game-mcp serve examples/lantern                                  # arrows, Space jump, X dash, V flat or deep
game-mcp serve examples/market                                   # four stalls: puzzle, cards, idle, rhythm
game-mcp app examples/village                                    # make it a Mac app, and open it
game-mcp guide techniques                                        # short how-tos, and code to copy
```

`inspect` says where each object is on the screen, and why one is `NOT SEEN`: hidden parent, zero scale, outside the view, wrong layer, missing shader. For one object it also says whether it stands on the ground, floats, or is sunk in the terrain.

A bot is a few lines of code that look at the state and say which keys are down, so it reacts where a script cannot. With `--seeds` you see how often it wins and how long that takes (`game-mcp guide bot`):

```sh
game-mcp play examples/arena press:Enter step:1 bot:7200 --bot examples/bots/arena.js --seeds 20
```

`path` walks the 3D scene as it is, with your walker's size: which coins, doors or enemies can be reached, how far, by which way, and where it gets stuck. Exit code 3 when one cannot be reached, so a level can be checked in CI. It knows walking and steps, not jumps. In Unity the level needs 3D colliders.

`measure` names the cause with its fix: no light, shadows that are off, a terrain in one huge mesh, repeated meshes, growing geometry, too many socket messages.

`set` (over MCP) tries a value in the running game. What the game itself writes every frame is overwritten at once; change its source value instead.

### Play it yourself

```sh
game-mcp app my-game
```

This makes `my-game/Build/<name>.app` and opens it: a window of its own, started with a double click, without a terminal, browser or Unity Editor. Run it again after a change. It works for a web game's folder and for a Unity project, on a Mac.

- A web game takes a moment. The app holds a copy of the folder, without hidden files and `node_modules`.
- A Unity game takes from 20 seconds to a few minutes. Close the project's Editor first. A project without scenes in its build list works too, if it has the game-mcp package.
- The app is signed for your own Mac only. To give it to others, sign it with an Apple developer account.

## Online games

```sh
game-mcp play http://localhost:3000 --players 2 "until:players=2 player:2 hold:KeyD wait:1000 player:1 net:200 expect:others.0.x>0"
```

Each player has a browser of its own. Up to 8; for hundreds, let bots talk to your server (`game-mcp guide online`).

### Make a 3D model

```sh
game-mcp model make examples/models/chest.json chest.glb   # and chest.preview.png: all sides, and its clips
```

![Trees, slimes, a bat, a chest, a sword and potions, each made from a recipe](docs/models.jpg)

![A golem that lifts its fist, a serpent, a bat, a slime, a spider, a mimic, a sword, an axe, a bow, a shield, a staff and barrels, made the same way](docs/monsters.jpg)

A recipe is a short JSON file: simple forms that melt into each other or cut each other, colours, and moves. Out comes a closed, light .glb with bones and clips, for any engine, in one or two seconds and without Blender. Everything in these pictures is made so; the recipes are in [`examples/models`](examples/models). `game-mcp guide make` explains how to write one. It is for weapons, items, props, plants and simple monsters, not for a hero with a face and hands.

### Make a terrain

```sh
game-mcp terrain examples/terrains/island.json my-game/island   # tiles as .glb, and preview.png
```

![An island from a recipe: cliffs, a beach, a path up to the snow, with trees and stones made by `model make`](docs/terrain.jpg)

Hills, cliffs, flat places, paths, water and snow from a few lines of JSON. Out come tiles for near and far that fit each other without gaps, and the ground as numbers: `kit/web/terrain.js` tells how high it is, what it is and where one can stand, on the same triangles that are drawn. It says when a place cannot be reached on foot. `game-mcp guide terrain` explains it.

### Check a 3D model

```sh
game-mcp model check body.glb hair.glb boots.glb          # the parts of one character
game-mcp model check sword.glb --for unity --triangles 2000
```

It reads the files only; no browser or engine starts. It prints triangles, pieces, size, bones and textures, and `findings` with a fix for each: small holes, vertices without a bone, a missing UV map, a normal map that shows triangles or dents, too many triangles, bones that differ between parts. Exit code 3 means something needs repair. It cannot say whether the model looks good. `game-mcp guide character` explains how to build a character from parts, in 3D and 2D.

### Draw a 2D figure

```sh
game-mcp figure examples/figure/knight.json run.png --move run
game-mcp trace hero.png hero.svg
game-mcp puppet hero.json hero-live.png --live
```

A hero or an enemy from a short recipe of shapes and materials, on a ready body with clothes, armour and weapons to choose and change, or all your own, standing, running or striking, as one .png with all frames, in 18 styles from `realistic` to `8-bit` (`--style`). Line, light, wear and motion come from the tool, so it looks the same whichever AI model writes the recipe, and no image generator is needed: `game-mcp guide figure`.

`trace` and `puppet` start from a picture you have: from the front it breathes (`game-mcp guide puppet`), and from the side it has the same 15 moves, out of one picture (`game-mcp guide puppet-side`) or a picture for each part (`game-mcp guide puppet-parts`).

### Make a HUD and the settings

```sh
game-mcp hud racing                                             # what belongs there, where, what goes wrong; settings, screens
game-mcp hud racing --folder looks --look all && game-mcp serve looks   # 30 looks to choose from
game-mcp hud racing --folder my-game/hud --look asphalt
```

![The same HUD in twelve of its thirty looks](docs/hud.jpg)

40 genres, for a computer, a television and a phone held both ways. With `--folder` it writes a HUD and a settings menu that work, in one of 30 looks after the most downloaded games: glass, a sports channel, stickers, neon, a notebook, pixels. `--look all` shows them beside each other. For a world of its own, `--style comic --thing sign` draws frames of wood, tickets or ink. A plan in JSON says what is where. `--has speech,online` decides which of 179 settings the game needs, with the rules of the stores. `hud` in a script then looks at your running game: can the words be read on this very picture, does a phone's camera hide any? `game-mcp guide hud`, `hudlook`, `settings` and `screens` explain it.

A game with loot, skills and quests (`action rpg`, `looter`, `mmorpg`) gets all its screens too, as a small game to play and to take apart. The screens are a place, not windows, and each look has its own of four: a camp at night, a bright arena, a hangar, a sketchbook. By the fire the skills are stars, in the book they grow on a tree. `--hero my.png` puts your hero there; the things are drawn from recipes with `game-mcp model picture`. `game-mcp guide deep` explains it.

![The bag in a camp and in an arena, the shop in a hangar, the skills in a sketchbook](docs/deep.jpg)

Three more games have a 3D world and menus of their own: `horror` (a case where things must fit, a plan, a heart on a monitor), `"open world crime"` (a phone with a garage and messages, a wheel of tools, stars) and `"faction war"` (a machine of parts, a table with the land, an exchange between players). `game-mcp guide worlds` explains them.

![A dark corridor and the case; a street at night with the phone; a war of three nations and the machine](docs/worlds.jpg)

### Draw an effect

```sh
game-mcp effect slash slash.png --colours '#ffffff,#ffe45c,#ff7a1a'
```

![A sword swings, hits a slime, and both raise dust](docs/effects.jpg)

Hit, dust, slash, lightning, flame or burst, as one .png with all frames, for any engine. It prints the columns, rows and seconds to show it with; `game-mcp guide effect` has the code, also for the trail behind a blade.

### Make sounds

```sh
game-mcp sound cut guns/ --to takes                       # long recordings, cut into single shots
game-mcp sound make recipe.json my-game/sounds            # layers that land on one moment, in many versions
game-mcp sound check my-game/sounds --like takes          # what differs from real ones, and what to do about it
```

It reads .wav, .ogg, .mp3 and .flac. Real recordings give the body; wind, fire, sparks, water and magic can be made from numbers. `kit/sounds/` has recipes for guns, a bow and eight spells, and `guide recordings` says where free recordings are. While the game runs, `kit/web/sound.js` puts each sound together from piles of clips, so the same one hardly comes twice, and `kit/web/blows.js` knows 14 weapons on 11 materials; `cues.js` guns, spells, steps and creatures; `mixer.js` the volumes, near and far, and the echo of a cave. `game-mcp guide sound` explains it, with the mistakes we made. No recordings are in this repository.

### Music

```sh
game-mcp music make kit/music/chip.json music/
game-mcp music ideas "hide from a ghost in an old hotel" --save .
```

`ideas` deals directions that are far apart, out of 26 styles, each as a recipe that already sounds; every third one is from another world. `kit/music/instruments.sh` fetches the free recordings they need.

A recipe names the players, the chords and what each one plays, bar by bar. Out come layers that a game turns up and down while they play, for every part: menu, walk, fight, danger, boss. Real recordings of instruments give the body, and made waves the electronic ones. The same recipe always gives the same music. `kit/web/music.js` changes the part at the next bar, brings in one layer after the other with a combo, and lets a last blow fall on the beat. `make` also prints how loud each player is and what sounds like a machine. No model that makes music is needed. See `game-mcp guide music`.

## Use it over MCP

```sh
claude mcp add game -- game-mcp mcp
```

| Tool | Does |
|---|---|
| `open`, `close` | Start a web or Unity game, paused at its first frame |
| `play` | Run a script; returns state, errors and screenshots |
| `inspect` | The scene as text, or one object in full |
| `path` | Which objects a walker can reach, and by which way |
| `set` | Try a value in the running game: position, colour, light, speed |
| `measure` | Time, draw calls, traffic, leaks, and findings with fixes |
| `speed` | Web: how long the game takes to start, fps on the real graphics card, what takes the time, and which of two builds is faster |
| `eval` | JavaScript or C# inside the game |
| `sweep` | One script or bot, many seeds: how often it wins, how the numbers spread |
| `model` | Check .glb and .gltf files: triangles, bones, textures, holes, a bad normal map, and whether parts fit one skeleton |
| `ideas` | Ways to play that differ from each other |
| `guide` | Short how-tos and code to copy, read only when needed |

The whole tool list is about 8 KB. Unity's own MCP mode lists 205 tools in 167 KB (measured with `unity mcp`, version 1.4.0, no filters).

## Techniques and code to copy

`game-mcp guide kit/web/path.js --copy-to my-game/kit` puts a file in your game. `game-mcp guide` lists short pages: build workflow, genres, online, 2D, light, terrain, optimisation, and `techniques`, which says what solves which problem and when you do not need it.

[`kit/`](kit) has the code for the common ones, to copy into your own game, each file on its own: [`kit/web`](kit/web) in plain JavaScript without dependencies, [`kit/unity`](kit/unity) with the rules in C#, [`kit/server`](kit/server) for a server. There is path finding and flow fields, enemy states and sight, platform movement, combat, camera and hit feel, seeded worlds and loot, RPG stats and saves, online prediction, maps from text or Tiled, rain and post-processing. The rules are tested in a real browser.

[`examples/village`](examples/village) is one map drawn flat and in 3D, and the look of a scene built up in eight stages. Keys 1 to 8, V for 2D. The pages `guide scene` and `guide look` explain them.

![One map, then model, base colour, texture, shading, lighting, fog, rain and post-processing](examples/village/stages.jpg)

[`examples/forest`](examples/forest) is a realistic place for `WebGPURenderer`: layered ground, a lake, grass and trees in one wind, four times of day, rain, and a light version for phones. `guide realistic` explains it, and `guide styles` has 24 other looks in 3D and 2D.

![The forest in the morning light, in the evening, in rain, and its light version](examples/forest/forest.jpg)

[`examples/island`](examples/island) is a small adventure in which every model is made by game-mcp from recipes: the island, the knight, the monsters, the trees, the effects. `sh examples/island/make.sh` makes them in a few seconds; nothing is downloaded, and no model is in this repository. `?hero=./made/hero/name.glb` plays it with a hero of your own.

![A knight in his village, a slime on the forest path, and the golem that guards the chest](docs/island.jpg)

[`examples/world`](examples/world) is four square kilometres that never hold more than 20 MB of tiles, with trees that get simpler the further away they are: 0.4 million triangles instead of 27. `guide heavy` explains it.

[`examples/duel`](examples/duel) is a fight against three waves, with combo, parry, dodge and heavy blows. `guide combat` explains it. Its rules, `kit/web/fight.js` and `kit/web/melee.js`, are there in C# for Unity too, and a test plays both side by side.

![Left a parry at the last moment, right the blows after it](examples/duel/duel.jpg)

[`examples/lantern`](examples/lantern) is a small 2D platform game on plain canvas: slopes, planks to jump through, dash, tiles that join, light in the dark. The level is text. A test lets `kit/web/solve.js` find a way to every firefly, and plays its keys in the page. Key V shows the same level in 2.5D: the earth gets depth, light and shadow, and the drawn keeper stands in it. The rules do not change. `guide 2.5d` explains it.

![A keeper with a lantern on a hill at dusk, and dashing over a pit](examples/lantern/lantern.jpg)

![The same level with depth: blocks of earth, planks, fire and a forest behind](examples/lantern/deep.jpg)

[`examples/market`](examples/market) is a night market with four stalls, one for each kind of game that lives by its rules: crates to push, a shadow play with cards, a satay stand that earns while you are away, and a gong to hit on the beat. Tests prove that every room can be solved, let a bot play 300 games of cards to see which card wins too often, and play three days of the satay stand in a moment. `guide puzzle`, `cards`, `idle` and `rhythm` explain how.

![Four stalls under bulbs, and two leather puppets on a lit screen above a hand of cards](examples/market/market.jpg)

[`examples/shop`](examples/shop) is a corner shop seen from above: fill the bag, give change, decide who may pay later, and pay the rent in the evening. A test lets four keepers run it for thirty days in a moment (`kit/web/days.js`): the good one lives, who does nothing loses it, nobody gets stuck. Then it plays two days in the page, key by key. `guide simulator` explains it.

![The shop with two shelves, a queue at the counter and a scooter outside, and the book in the evening](examples/shop/shop.jpg)

[`examples/wallet`](examples/wallet) sells hats to a fox, for gems and pretend money, with a small server in Rust that decides: `cargo run --example wallet`. Tests click twice, send the bank's message twenty times at once, cut the line, kill the server and ask for the money back; everything counts once. `guide wallet`, `money` and `stores` explain it.

![The fox with scarf, hat and lantern, the things and packs for sale, and the book of what came in and went out](examples/wallet/wallet.jpg)

A gamepad works too: `pad:a`, `stick:left,1,0`, and it is on a person's tape. `kit/web/input.js` turns keys, gamepad and screen buttons into actions; `examples/lantern` uses it.

## One command for a team, and for CI

`game-mcp test <folder>` runs the checks in [`game-mcp.toml`](examples/arena/game-mcp.toml): scripts, bots, seeds, recorded tapes, budgets of models. It compares pictures with the ones the team agreed on, and writes `report/index.html` with before, now and the difference in red, and short videos where a script says `video:<name>`. On GitHub the short text stands on the page of the run. `guide team` has the workflow file.

## The hook, optional

An ordinary web game works as it is. game-mcp replaces the page's clock and random numbers, so time moves only on `step`, and finds the scene of three.js (r118 or later), PixiJS (7.3 or later) or Phaser (kept in `window.game`). The state is then the text on the page and the named objects.

With a hook the agent sees your real state, and steps are much faster.

Set `window.game` when the page is ready:

```js
window.game = {
  get scene() { return scene; },          // 'title', 'play', ...
  get state() { return state; },          // plain data
  press(code) { /* key down for one step */ },
  hold(code, on) { /* key down or up */ },
  step(n = 1) { /* run n fixed steps, then draw */ },
};
```

With `?manual=1` in the address, do not start your own loop. With `?seed=<n>`, seed your random numbers from it. [`examples/arena`](examples/arena) is a small three.js game that does all of this.

## Unity

1. In your project, add Unity's own package, then this one:

   ```sh
   unity pipeline install
   ```

   In `Packages/manifest.json`: `"com.prastuvwxyz.game-mcp": "https://github.com/prastuvwxyz/game-mcp.git?path=/unity"`

   That is enough to play it. An ordinary game is stepped one frame at a time, 60 a second, with physics and scripts as usual. Keys and taps need the Input System package; the old `Input` class cannot be driven.

2. Better, but optional: implement `GameMcp.IGame` and call `GameHook.Install(this)` once the game can be driven. It is the same contract as on the web. When `GameHook.Manual` is true, do not move time yourself. Take your seed from `GameHook.Seed(fallback)`.

   ```csharp
   public sealed class MyGame : MonoBehaviour, IGame
   {
       public string Scene => _scene;
       public object State => _state;                  // public fields are reported
       public void Press(string code) { /* ... */ }
       public void Hold(string code, bool on) { /* ... */ }
       public void Tap(float x, float y) { /* ... */ }
       public void Step(int count) { /* run count fixed steps now */ }

       void Awake() => GameHook.Install(this);
       void Update() { if (!GameHook.Manual) { /* your normal loop */ } Draw(); }
   }
   ```

3. Play it. A closed project is opened without a window and closed again afterwards, which takes a while. For many runs, open it once yourself:

   ```sh
   unity open MyProject --batchmode --until-ready
   game-mcp play MyProject --seed 7 press:Enter step:240 shot:play
   ```

game-mcp enters Play Mode, plays, and leaves Play Mode again. It refuses an Editor that is already playing. In a player build the hook does nothing. [`examples/unity-arena`](examples/unity-arena) has the same rules as the web example.

Unity already has [its own MCP mode](https://docs.unity.com/en-us/unity-cli/replace-mcp-server-unity-cli) for building scenes and editing objects. Use that for editing. game-mcp never saves a change, and works the same way for web and Unity.

## Limits

- It checks that a game works, not that it is fun.
- WebGL is drawn in software so pictures match between machines. Only `speed`, and `--gpu`, use the real graphics card. What `speed` says is about your machine, not a phone.
- Without a hook, a web worker, a CSS animation, a video or sound keeps its own time. WebRTC and WebTransport are not counted or slowed.
- `--safari` plays a script in Safari on a Mac, for a folder with a hook. It opens a window, and does less than Chrome: `guide team`.
- In Unity `click` and `layout` know Unity UI (uGUI and TextMesh Pro), not UI Toolkit, and `look` checks materials, textures and light, not the picture itself. The gamepad, touch and videos are for the web. A tape holds keys and taps, of a game with a hook.
- A Unity screenshot has the size of the Game view, so `--width` and `--height` do nothing there; use `size`. An endless loop in a Unity game hangs the Editor; on the web it is stopped.
- Only folders and localhost can be opened, and a game that navigates elsewhere is refused. The game's own code still runs in that browser and can reach the network, so open games you trust. `eval` runs any code the agent writes, in the page or in your Editor.
- `serve --phone` opens the folder to everyone in the same Wi-Fi until you stop it. Nothing else is ever open to other computers.
- While a folder is open, other programs on the same machine can read its files through a random localhost port. Hidden files such as `.env` are not served.

## Credits

The `window.game` contract is adapted from [Claude Code Game Studios](https://github.com/Donchitos/Claude-Code-Game-Studios). The idea of finding the scene through the three.js devtools event comes from [threejs-devtools-mcp](https://github.com/DmitriyGolub/threejs-devtools-mcp). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

MIT licensed.
