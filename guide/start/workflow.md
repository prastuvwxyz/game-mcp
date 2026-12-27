# Build a game in small, tested steps

Do one step at a time. A step is done when it was played and looked at, not when the code is written.

1. **One sentence.** What does the player do, again and again, and why is it fun? Pick the genre (guide: genres). Several activities, or no idea yet: deal them with `ideas` (guide: ideas), so they do not all become the same.
2. **Grey box.** Plain boxes, one level, no art. Keep the rules (speed, damage, score) in plain functions with a fixed step and a seeded random; drawing only reads them. That makes every later step testable. Where the files go: guide code.
3. **Hook.** Add it now (guide: hook). Without one, game-mcp still sees text and named objects, so give objects names.
4. **Play it.** `open`, then `play` with `press:Enter step:60 shot:start`. Look at the picture. Check errors and nonfinite.
5. **Write down what must hold** as expects: can start, can score, can lose, can start again. Keep the script; it is your test from now on.
6. **Tune.** `set` a value in the running game, play, look, repeat. Put the value you like in the code.
7. **Balance** (guide: balance). Write a bot that plays and `sweep` it over 20 seeds or more: how often does it win? A minimum and maximum far apart mean luck decides.
8. **Art, one thing at a time** (guides: styles, make, look, light, terrain). Build one, `sheet:its-name`, look at all sides, repair, look again. Only then the next. At the end `sheet` for all, then `shot` for the whole. Working is not the same as good to look at.
9. **Measure** after every large addition, not at the end (guide: optimise).
10. **HUD, settings, screens** (guides: hud, hudlook, settings, screens): `game-mcp hud <genre> --folder hud`, then `hud layout` on `size:390x844` and `size:1280x720`, with a shot of each.
11. **By hand.** `play` moves time itself (`wait:` and `bot:3600,live` at normal speed), so the real loop, keyboard and sound are not tested. Run `game-mcp app <folder>` (a Mac app; Unity too) or `game-mcp serve <folder>` (a browser), and play a minute.
12. **Online**, if at all (guide: online): decide it before step 2. It changes who runs the rules.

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
- Happens sometimes: `sweep` finds a seed that fails; open with that seed and it fails every time.

A machine can tell you that it works. Whether it is fun, a person has to say: let someone play at steps 2, 6 and 8.
