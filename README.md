# game-mcp

Lets an AI agent play your game: open it, press keys, move time forward, read the state, and look at a screenshot. One tool for web games (three.js, Canvas) and Unity, from a shell or over MCP.

![The example arena](docs/arena.png)

**Status: 0.3, early.** Web games work. Unity works too, so far run only with Unity 6000.6 on macOS in batch mode, on the example and on one larger game.

## Why

A screenshot does not prove a game works, and real time makes every run different. game-mcp stops the clock. Time moves only when the agent says `step`, so the same seed and script give the same result, and a bug can be replayed.

## Install

Needs Rust. Web games need Chrome or Chromium. Unity games need Unity 6 and the [Unity CLI](https://docs.unity.com/en-us/unity-cli).

```sh
cargo install --git https://github.com/prastuvwxyz/game-mcp
```

## Use it from a shell

```sh
git clone https://github.com/prastuvwxyz/game-mcp && cd game-mcp
game-mcp play examples/arena --seed 7 press:Enter step:240 hold:ArrowRight step:40 shot:play
```

It prints `scene`, `state`, `errors`, `nonfinite` (state values that are NaN or Infinity), `failed` (every `expect` that did not hold) and the screenshot paths as JSON. Exit code 0 means clean, 1 means the run failed, 3 means the game ran but something is wrong.

| Action | Meaning |
|---|---|
| `press:Enter` | Key down for the next step. Keys are `KeyboardEvent.code` values |
| `hold:ArrowRight`, `release:ArrowRight` | Key held until released |
| `tap:640,360` | A real pointer press and release |
| `step:60` | Move the game 60 steps, usually one second |
| `shot:name` | Screenshot |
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

## Use it over MCP

```sh
claude mcp add game -- game-mcp mcp
```

Three tools: `open`, `play` (takes the same script, returns screenshots as images) and `close`.

## What a web game must provide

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

2. Implement `GameMcp.IGame` and call `GameHook.Install(this)` once the game can be driven. It is the same contract as on the web. When `GameHook.Manual` is true, do not move time yourself. Take your seed from `GameHook.Seed(fallback)`.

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

3. Open the project, then play it. `--batchmode` needs no window.

   ```sh
   unity open MyProject --batchmode --until-ready
   game-mcp play MyProject --seed 7 press:Enter step:240 shot:play
   ```

game-mcp enters Play Mode, plays, and leaves Play Mode again. It refuses an Editor that is already playing. In a player build the hook does nothing. [`examples/unity-arena`](examples/unity-arena) has the same rules as the web example.

Unity already has [its own MCP mode](https://docs.unity.com/en-us/unity-cli/replace-mcp-server-unity-cli) for building scenes and editing objects. Use that for editing. game-mcp only plays, and it plays web and Unity games the same way.

## Limits

- It checks that a game works, not that it is fun.
- WebGL is drawn in software so pictures match between machines. It says nothing about frame rate.
- A Unity screenshot has the size of the Game view, so `--width` and `--height` do nothing there. An endless loop in a Unity game hangs the Editor; on the web it is stopped.
- Only folders and localhost can be opened, and a game that navigates elsewhere is refused. The game's own code still runs in that browser and can reach the network, so open games you trust.
- While a folder is open, other programs on the same machine can read its files through a random localhost port. Hidden files such as `.env` are not served.

## Credits

The `window.game` contract is adapted from [Claude Code Game Studios](https://github.com/Donchitos/Claude-Code-Game-Studios). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

MIT licensed.
