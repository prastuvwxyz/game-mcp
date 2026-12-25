# Build a game in small, tested steps

Do one step at a time. A step is done when it was played and looked at, not when the code is written.

1. **One sentence.** What does the player do, again and again, and why is it fun? Pick the genre (guide: genres).
2. **Grey box.** Plain boxes, one level, no art. Keep the rules (speed, damage, score) in plain functions with a fixed step and a seeded random; drawing only reads them. That makes every later step testable.
3. **Hook.** Add it now (guide: hook). Without one, game-mcp still sees text and named objects, so give objects names.
4. **Play it.** `open`, then `play` with `press:Enter step:60 shot:start`. Look at the picture. Check errors and nonfinite.
5. **Write down what must hold** as expects: can start, can score, can lose, can start again. Keep the script; it is your test from now on.
6. **Tune.** `set` a value in the running game, play, look, repeat. Put the value you like in the code.
7. **Balance.** `sweep` a script over 20 seeds or more. A minimum and maximum far apart mean luck decides.
8. **Art, light, terrain** (guides: 2d, light, terrain). After each asset: `shot`, and `inspect` for NOT SEEN.
9. **Measure** after every large addition, not at the end (guide: optimise).
10. **Other screens.** `size:390x844 shot:phone` and `size:1280x720 shot:wide`.
11. **Online**, if at all (guide: online): decide it before step 2. It changes who runs the rules.

## When something is wrong

- Nothing on screen: `inspect`. Each object says why it is NOT SEEN.
- Black: guide light. Slow: `measure`. Falls through the floor or floats: `inspect` the object, line `ground`.
- Happens sometimes: `sweep` finds a seed that fails; open with that seed and it fails every time.

A machine can tell you that it works. Whether it is fun, a person has to say: let someone play at steps 2, 6 and 8.
