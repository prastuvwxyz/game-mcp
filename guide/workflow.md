# Build a game in small, tested steps

Do one step at a time. A step is done when it was played and looked at, not when the code is written.

1. **One sentence.** What does the player do, again and again, and why is it fun? Pick the genre (guide: genres).
2. **Grey box.** Plain boxes, one level, no art. Keep the rules (speed, damage, score) in plain functions with a fixed step and a seeded random; drawing only reads them. That makes every later step testable. Where the files go: guide code.
3. **Hook.** Add it now (guide: hook). Without one, game-mcp still sees text and named objects, so give objects names.
4. **Play it.** `open`, then `play` with `press:Enter step:60 shot:start`. Look at the picture. Check errors and nonfinite.
5. **Write down what must hold** as expects: can start, can score, can lose, can start again. Keep the script; it is your test from now on.
6. **Tune.** `set` a value in the running game, play, look, repeat. Put the value you like in the code.
7. **Balance** (guide: balance). Write a bot that plays and `sweep` it over 20 seeds or more: how often does it win? A minimum and maximum far apart mean luck decides.
8. **Art, light, terrain** (guides: 2d, look, light, terrain). After each asset: `shot`, and `inspect` for NOT SEEN. Then judge the picture with the list below. Working is not the same as good to look at.
9. **Measure** after every large addition, not at the end (guide: optimise).
10. **Other screens.** `size:390x844 shot:phone` and `size:1280x720 shot:wide`.
11. **By hand.** `play` moves time itself, so the real loop, keyboard and sound are not tested. Run `game-mcp app <folder>` (a Mac app; Unity too) or `game-mcp serve <folder>` (a browser), and play a minute.
12. **Online**, if at all (guide: online): decide it before step 2. It changes who runs the rules.

## Is it good to look at?

Look at a shot of the title, of play, of winning and of losing. Every no is work to do.

- Is the hero the first thing you see, and at least an eighth of the picture high?
- Is no large part of the picture empty? Something near, something in the middle, something far.
- Does all of it belong together: few colours, one kind of line, one kind of light?
- Do dangers, rewards and walkable ground look different at once, also in grey?
- Does everything alive move a little when nothing happens? Does a jump, a hit, a coin show and sound?
- Is the title drawn for this game, and not text in a dark box? Does no text cover the hero?

## When something is wrong

- Nothing on screen: `inspect`. Each object says why it is NOT SEEN.
- Black: guide light. Slow: `measure`. Falls through the floor or floats: `inspect` the object, line `ground`.
- Happens sometimes: `sweep` finds a seed that fails; open with that seed and it fails every time.

A machine can tell you that it works. Whether it is fun, a person has to say: let someone play at steps 2, 6 and 8.
