# Build a game in small, tested steps

Do one step at a time. A step is done when it was played and looked at, not when the code is written.

1. **One sentence.** What does the player do, again and again, and why is it fun? Pick the genre (guide: genres).
2. **Ideas, before any code.** Run this now and alone, before you read on or write a file, with your own words, one `--part` for each activity (on MCP: the tool `ideas`):

   `game-mcp ideas "a small gym" --part lifting --part boxing --part repairing --save my-game`

   It writes **a game that runs already**, from title to end, and its plan. Play it once, then change it: bend each part to the story, and fill the pages that are empty. Do not begin another game beside it (guide: parts). Do not build what came to your mind first: it is what everybody makes. In a trial small models made these again and again, and judges mostly gave them 1 or 2 of 5 for surprise: **tap when the marker is in the green band, serve the queue before its patience ends, give the right change, hold a button until it is full, wipe it clean.**

   Fill in for each part **what it gives to the next one** (what was repaired is what can be trained on). A part that gives nothing is a minigame beside the game. Check the plan with `game-mcp ideas --check plan.json` (guide: ideas).
3. **Grey box.** With `--save` you have it, steps 3 and 4 both. Else: Plain boxes, one level, no art. Keep the rules (speed, damage, score) in plain functions with a fixed step and a seeded random; drawing only reads them. That makes every later step testable. Where the files go: guide code.
4. **Hook.** Add it now (guide: hook). Without one, game-mcp still sees text and named objects, so give objects names.
5. **Play it.** `open`, then `play` with `press:Enter step:60 shot:start` (in a shell: `game-mcp play <folder> press:Enter step:60 shot:start`). A finger that holds: `touch:1,195,700 step:60 lift:1`; `tap` is only a short one. Look at the picture. Check errors and nonfinite.
   **Then `game-mcp check <folder>`** (guide: check; on MCP `sweep` with an empty script), now and after every change of the game. It needs no script and no bot, and finds what `play` cannot see: a crash between two frames, a button that a finger cannot press, a night that whoever does nothing survives. Repair every problem and answer every note before you go on. A clean check says that the game runs, not that it is good: then answer its `not_checked`, one by one, and change what fails.
6. **Write down what must hold** as expects: can start, can score, can lose, can start again. Keep the script; it is your test from now on.
7. **Tune.** `set` a value in the running game, play, look, repeat. Put the value you like in the code.
8. **Balance** (guide: balance). Write a bot that plays, and `sweep` it over 20 seeds (in a shell: `game-mcp play <folder> --bot bot.js bot:7200 --seeds 20 --win won`): how often does it win? Then the choices: `--seeds 20 --choices first,second --score coins` in place of `--win`. If both pay the same, or one always wins, the player has nothing to decide.
9. **Art, one thing at a time** (guides: styles, make, look, light, terrain). Build one, `sheet:its-name`, look at all sides, repair, look again. Only then the next. At the end `sheet` for all, then `shot` for the whole. Working is not the same as good to look at.
10. **Measure** after every large addition, not at the end (guide: optimise).
11. **HUD, settings, screens** (guides: hud, hudlook, settings, screens): `game-mcp hud <genre> --folder hud`, then `hud layout` on `size:390x844` and `size:1280x720`, with a shot of each.
12. **By hand.** `play` moves time itself (`wait:` and `bot:3600,live` at normal speed), so timing and sound are not tested, and the real loop and keys only by `check`. Run `game-mcp app <folder>` (a Mac app; Unity too) or `game-mcp serve <folder>` (a browser), and play a minute.
13. **Online**, if at all (guide: online): decide it before step 3. It changes who runs the rules.

## What went wrong in small games

- The last tap of the game also closed the result. Let the end screen take a tap only after half a second.
- The player was done, and had to wait for the clock. Let him end a part early.
- The clock stood still inside a part, so nothing pressed and everything could be stored.
- The number to guess was always the middle of the range shown.
- Every start gave the same game: take the seed from the clock when the address names none.

## Is it good to look at?

Look at a shot of the title, of play, of winning and of losing. Every no is work to do.

- Is the hero the first thing you see, and at least an eighth of the picture high?
- Is no large part of the picture empty? Something near, something in the middle, something far.
- Does all of it belong together: few colours, one kind of line, one kind of light?
- Do dangers, rewards and walkable ground look different at once, also in grey?
- Does everything alive move a little when nothing happens? Does a jump, a hit, a coin show and sound?
- Is the title drawn for this game, and not text in a dark box? Does no text cover the hero?

## Is each thing good?

A whole scene hides what is odd in it. In a trial two games were rated 2 of 5 by their first player, who named a water dispenser, a headscarf and the parcels; both builders had looked at whole scenes only. For every row of `sheet`:

- Would a stranger say what it is, from this picture alone? Compare with a photograph in your mind: which three parts make it that thing (dispenser: bottle, body, two taps and a tray)? All there?
- Is every part joined to the next? Straps, handles, hats and labels float or sink in most often.
- Right size beside the hero, right from the back too, and no part cut by another?
- One family: the same rounding, the same few colours, as much detail as its neighbours?
- Variants differ in outline, not only in colour.

Write down what is wrong for each before you repair, or you will find nothing.

## When something is wrong

- Nothing on screen: `inspect`. Each object says why it is NOT SEEN.
- Black: guide light. Slow: `measure`. Falls through the floor or floats: `inspect` the object, line `ground`.
- Happens sometimes: `sweep` (`--seeds 20`) finds a seed that fails; open with that seed and it fails every time.

A machine can tell you that it works. Whether it is fun, a person has to say: let someone play at steps 3, 7 and 9.
