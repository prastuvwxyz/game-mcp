# Record a person, and play it again as a test

For a web game that runs in the browser alone; for Unity see below. The person needs nothing but this:

`game-mcp serve <folder> --record`, open the address in **Chrome**, play.

- **F8** marks a bug, just after seeing it. **F9** saves and at once plays the tape, to see if it comes out the same. There are buttons for both.
- The tape goes to `tapes/<date>.json` in the game's folder. Give it a name that says what it shows, and keep it with the code.

## Play it

A tape is opened like a game: `open` with the file as target, or `game-mcp play tapes/stuck.json tape`.

- `tape`: to the end. Fails when the game is not as it was: every second all values of `window.game` (without a hook, where the things in the scene are) are compared, and the first difference is told.
- `tape:1`: to two seconds before the first mark. Then look closely: `tape:1 step:60 shot:a step:30 shot:b step:30 shot:c`
- `tape:free`: do not compare. For after a change that is meant to play differently, with your own checks: `watch tape:free expect:hero.hp>0`
- Every `step` plays the tape too.

## In Unity

The game needs a `GameHook` (guide: hook). Menu **game-mcp, Record a play**, click into the Game view, play. **F8** or the button marks a bug. Stopping Play Mode saves `tapes/<date>.json` in the project; **F9** or the button saves earlier. While it is recorded the game gets its keys and its steps from the recorder, as from game-mcp, so its own reading of the keyboard is off.

`game-mcp play tapes/stuck.json tape`, `tape:1` and `tape:free` work as above. On the tape are keys and taps, not the mouse on its way, a gamepad, or what PlayerPrefs held: start from a new game. What moves by physics or real time instead of `Step` comes out differently.

## From a bug to a test

1. Play to the mark and find what shows the bug: a number, or a finding of `watch`.
2. Write that as a check, and see it **fail**: `tape:free expect:stuck=false`. A check that never failed proves nothing.
3. Fix the game. The check must now hold.
4. Tapes in CI: `for t in tapes/*.json; do game-mcp play $t watch tape:free || exit 1; done`

After a change of speed or level the person's keys lead somewhere else. Record again; do not bend the game to an old tape.

## What makes a tape differ

- Real time in the rules: a video, `audio.currentTime`, a worker that answers when it likes. Count steps.
- A server: its answers are not on the tape. Record the game without one, or use `bot:<steps>,live` (guide: online).
- Another browser: Safari calculates `Math.sin` a little differently.
- IndexedDB starts empty. `localStorage` is on the tape, but not what is named or looks like a login, token or secret, and no keys pressed in a password field. That is a guess, and other words you type **are** on it: play with a test account, and look into a tape before you hand it on.
- A gamepad is on the tape, looked at once a frame and rounded to 0.01. The game must ask `navigator.getGamepads()` in every frame, not keep an old answer.
