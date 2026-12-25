# game-mcp

Lets an AI agent play a browser game: open it, press keys, move time forward, read the state, and look at a screenshot. Works from a shell or over MCP.

![The example arena](docs/arena.png)

**Status: 0.1, early.** Browser games work (three.js, Canvas, or anything else that draws to a page). **Unity is planned and not supported yet.**

## Why

A screenshot does not prove a game works, and real time makes every run different. game-mcp stops the clock. Time moves only when the agent says `step`, so the same seed and script give the same result, and a bug can be replayed.

## Install

Needs Rust and Chrome or Chromium.

```sh
cargo install --git https://github.com/prastuvwxyz/game-mcp
```

## Use it from a shell

```sh
git clone https://github.com/prastuvwxyz/game-mcp && cd game-mcp
game-mcp play examples/arena --seed 7 press:Enter step:240 hold:ArrowRight step:40 shot:play
```

It prints `scene`, `state`, `errors`, `nonfinite` (state values that are NaN or Infinity) and the screenshot paths as JSON. Exit code 0 means clean, 1 means the run failed, 3 means the game ran but reported errors.

| Action | Meaning |
|---|---|
| `press:Enter` | Key down for one step. Keys are `KeyboardEvent.code` values |
| `hold:ArrowRight`, `release:ArrowRight` | Key held until released |
| `tap:640,360` | A real pointer press and release |
| `step:60` | Move the game 60 steps, usually one second |
| `shot:name` | Screenshot |

The target is a folder with an `index.html`, or a localhost URL such as your dev server.

## Use it over MCP

```sh
claude mcp add game -- game-mcp mcp
```

Three tools: `open`, `play` (takes the same script, returns screenshots as images) and `close`.

## What your game must provide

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

## Limits

- It checks that a game works, not that it is fun.
- WebGL is drawn in software so pictures match between machines. It says nothing about frame rate.
- Only folders and localhost can be opened, and a game that navigates elsewhere is refused. The game's own code still runs in that browser and can reach the network, so open games you trust.
- While a folder is open, other programs on the same machine can read its files through a random localhost port. Hidden files such as `.env` are not served.

## Credits

The `window.game` contract is adapted from [Claude Code Game Studios](https://github.com/Donchitos/Claude-Code-Game-Studios). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

MIT licensed.
