# Check: find where it breaks, without a script or a bot

`game-mcp check <folder>` (on MCP: `sweep` with an empty script). Run it after every step that changed the game, and before you say that it works. It takes about half a minute.

It plays the game's **own loop**, with real keys and fingers, as a person does:

- **keys**: 4 games at 1280x720 with random keys, and with the keys the game names on the screen (`Done (D)`)
- **fingers**: 4 games at 390x844 that tap, rest and drag, most often on something written
- **nobody**: 1 game that is started and then left alone, four times as long

| It tells | What to do |
|---|---|
| an error, or "the game stands still" | run the command it gives; `shot:broken` shows the screen. Repair, check again |
| a finger never got past a scene, keys did | the button does not listen to `pointerdown`, or only to a key |
| only keys got to a scene | a note: try that way by finger yourself, or `--seconds 300` |
| whoever does nothing wins, or reads something kind | the rules count only mistakes; count what was done |
| the screen says "in the green band", "patience", "right change", "wipe" | what everybody makes first. Rebuild that part from one of the ways it gives; another wording is the same game |

`--seconds 90` how long each plays, `--seeds 4` how many games, `--win dawn` the scene of a won game when it is not `won`.

## Why not only `play`?

With a hook, `play` calls `step(600)` and the game draws once, at the end. A person sees every frame between. In a trial a price screen drew a shopper who came one step later: `play` found nothing wrong, and the game froze in every browser. `play <folder> --own-loop` runs any script the way a person's browser does.

## What it cannot tell

Whether it is fun, fair or understood. A monkey does not know the rules, so it seldom gets to the end of a game that asks for skill: for that write a bot (guide: bot), then balance.

A game without a hook is checked for errors only, as its scenes have no names (guide: hook).
