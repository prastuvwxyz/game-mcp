# The same checks for everybody

`game-mcp test <folder>` runs what the file `game-mcp.toml` in it says, for a web game or a Unity project. `--start` writes a first file. Keep it with the code: then every person, every agent and CI check the same.

```toml
[game]                       # for every check that says nothing else
bot = "tests/bot.js"         # plays at bot:<steps> (guide: bot)
width = 800
height = 450
# seed, touch; folder = "dist" when the game is not beside this file
# url = "http://localhost:3000/" and server = "npm start" for a game with its own server

[[check]]
name = "The first room can be won"
script = "press:Enter watch bot:3600 expect:scene=won shot:end"

[[check]]
name = "On a phone"
script = "layout press:Enter step:60 layout shot:start"
width = 390
height = 844
touch = true

[[check]]
name = "Skill matters"
script = "press:Enter bot:3600"
seeds = 10                   # each with another seed
win = "won"                  # also played carelessly and idle (guide: balance)

[[check]]
name = "The menu"
script = "press:Enter step:60 layout shot:menu"
safari = true                # in Safari too, on a Mac; elsewhere it is left out

[tapes]
script = "watch tape:free"   # how tapes/*.json are played; without this: "tape" (guide: tape)

[snapshots]
percent = 0.02               # so much of a picture may look different

[models]                     # every .glb and .gltf in the game: whole, and within this
triangles = 10000
texture = 1024
```

A word that is not known is an error, so a typo is not a check that never speaks. Paths start at the folder of the file.

## What you get

- In the terminal: one line for each check, and what was wrong. It ends with 0 when all passed, 3 when not.
- `report/index.html`: the same with all pictures. Put `report/` into `.gitignore`.
- `--only phone` runs the checks with that word in their name.

## Pictures

Every `shot:<name>` is compared with `snapshots/<system>/<check>/<name>.png`. Nothing there yet is only a note.

1. Look at the new picture in the report. Is it right?
2. `game-mcp test <folder> --accept` keeps the new ones; add `--only` to keep fewer.
3. Commit `snapshots/`. In a review everybody sees what changed.

Letters are drawn differently on Linux and on a Mac, so each system has its own pictures. For CI take those from its report. Take pictures of quiet moments: a menu, the first second of a level, each hero. A picture of the middle of a fight changes with every change of a number.

## Videos

`video:<name>` takes a short video from there to `video:end`, 30 seconds at most: `press:Enter video:boss bot:900 video:end`. It lands in the report and plays in every browser and on GitHub. It runs smoothly however slowly it was drawn, so it says nothing about speed, and has no sound. Web only. It is for people: an agent looks at a few shots instead. Videos are not compared.

## Safari

Every browser on an iPhone draws with Safari's engine. `game-mcp play <folder> … --safari` plays the script there: a window opens for as long as it runs, one at a time. Allow it once with `safaridriver --enable`. The game needs a `window.game` hook. Tapes, touch, videos, the network and several players stay with Chrome.

`Math.sin` and its kind differ in the last digits, so after a minute numbers are close, not equal: write `expect:hero.hp>0`, not a long number. A server that compares states bit by bit must not let two browsers calculate the same thing. A Mac is not a phone: try memory, sound after the first touch, and the notch on a real one.

## On GitHub

```yaml
name: Game
on: [push, pull_request]
permissions:
  contents: read
env:
  GAME_MCP: <the commit of game-mcp your team uses>
jobs:
  test:
    runs-on: ubuntu-latest     # Chrome is there
    steps:
      - uses: actions/checkout@v4
      - uses: actions/cache@v4
        with: { path: ~/.cargo/bin/game-mcp, key: "game-mcp-${{ env.GAME_MCP }}" }
      - run: test -x ~/.cargo/bin/game-mcp || cargo install --locked --git https://github.com/prastuvwxyz/game-mcp --rev "$GAME_MCP"
      - run: game-mcp test .
      - uses: actions/upload-artifact@v4
        if: always()
        with: { name: report, path: report }
```

The page of the run shows the short text. Everybody uses the same version of game-mcp: the one that stands here.

## Working together

- One bug, one check that failed before the fix. A tape of the person who saw it is the quickest one.
- Whoever changes a rule on purpose also changes its check, in the same pull request.
- A check that fails now and then is broken: it waits for real time, or the game rolls dice without the seed. Repair it the same day, or people stop reading red.
- Under three minutes, or nobody waits for it. Long sweeps with many seeds belong into a run at night.
- The file can start a program (`server`). Read a stranger's file before you run it, as with any script.
