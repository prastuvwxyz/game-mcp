# Check: find where it breaks, without a script or a bot

`game-mcp check <folder>` (on MCP: `sweep` with an empty script). Run it after every step that changed the game, and before you say that it works. It takes about half a minute.

It plays the game's **own loop**, with real keys and fingers, as a person does:

- **keys**: 4 games at 1280x720 with random keys, and with the keys the game names on the screen (`Done (D)`)
- **fingers**: 4 games at 390x844 that tap, rest and drag, most often on something written
- **nobody**: 1 game that is started and then left alone, four times as long

Then the quickest of them plays again with the same presses, at another time of the day and once more after the end: is it another game? And the end of each activity is played without pressing: was it the same? At last each activity is played another way: does that change where the next begins, beside the score?

| It tells | What to do |
|---|---|
| an error, or "the game stands still" | run the command it gives; `shot:broken` shows the screen. Repair, check again |
| a finger never got past a scene, keys did | the button does not listen to `pointerdown`, or only to a key |
| only keys got to a scene | a note: try that way by finger yourself, or `--seconds 300` |
| whoever does nothing wins, or reads something kind | the rules count only mistakes; count what was done |
| every fresh start is the same game | take the seed from the clock when the address has none (guide: hook). Right for one fixed world or puzzle |
| the game after the end is the first one again | a new seed for each game, such as `seed + 1` |
| a finger, or keys, changed nothing in the last 15 seconds of an activity | it says which one. Nothing left to do: end it then. Else make it playable that way, and name the key on the screen |
| words run off the side of the screen | break the line, or a smaller size; try it at 360 wide too |
| the activities do not matter for each other | let one hand something on that the next has to work with: what is left over, burnt or broken, who was treated badly. A total of coins at the end is not enough |
| the screen says "in the green band", "patience", "right change", "wipe" | what everybody makes first. Rebuild that part from one of the ways it gives; another wording is the same game |

**A clean check says that the game runs, not that it is good.** `not_checked` asks what no check can tell, for each activity by its name. Answer each question from the rules in your code, and change what fails; then check again.

`choices` names buttons between which the player chooses, with the command that compares them: `game-mcp check <folder> --choices "Take,Refuse" --score coins` (MCP: `sweep` with an empty script, `choices` and `score`). Somebody touches only one of them, ten games each, one to two minutes. It fails when all end alike, or when one is best without looking at anything. A thing that is free, such as looking at a coin before taking it, is always done: let it cost time or trust.

`--seconds 90` how long each plays, `--seeds 4` how many games, `--win dawn` the scene of a won game when it is not `won`.

## Why not only `play`?

With a hook, `play` calls `step(600)` and the game draws once, at the end. A person sees every frame between. In a trial a price screen drew a shopper who came one step later: `play` found nothing wrong, and the game froze in every browser. `play <folder> --own-loop` runs any script the way a person's browser does.

## What it cannot tell

Whether it is fun, fair or understood. A monkey does not know the rules, so it seldom gets to the end of a game that asks for skill: for that write a bot (guide: bot), then balance.

A game without a hook is checked for errors only, as its scenes have no names (guide: hook).
