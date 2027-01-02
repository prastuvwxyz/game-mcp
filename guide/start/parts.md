# Parts that play already

| File | The player | Decides | Gives on |
|---|---|---|---|
| `kit/web/haggle.js` | sells a few things to guests who have heard what the last one paid; the eyes tell how close a price was | take it, ask for more, or keep the thing for the rich one behind | `coins`, `angry` |
| `kit/web/dare.js` | pushes three things on; each shakes in its own way before it bursts | one more, let it settle while another is worked on, or take it; which to trust | `kept`, `things` with `cracks` |
| `kit/web/sneak.js` | fetches things behind somebody who hums, goes quiet and turns | slow or loud; home now or one more | `kept`, `seen` |
| `kit/web/doubt.js` | hears where people come from, and sees signs that fit or do not; some lie | believe, send away, or spend a question; the rich ones can take most | `kept`, `hurt`, `fooled` |
| `kit/web/stow.js` | packs things that fall where they are let go; iron breaks glass under it | what stays behind; the good place now, or for the glass to come | `kept`, `inside` |
| `kit/web/tend.js` | has too little for three creatures each evening | who is asked for tonight, who tomorrow, who will not last | `kept`, `beasts` |
| `kit/web/dark.js` | hears things tick in the dark, and has a little oil | listen once more or light the lamp; near and small, or large | `kept`, `found` |

**Begin with a game that runs:**

`game-mcp ideas "a night at an inn" --part "check in" --part "cook supper" --part "keep watch" --save my-game`

It writes a whole game: title, each part, what one gives to the next, the end, finger and keys, and the hook. Parts that play already are in it, and the others are pages for you to fill. **Change that game, do not begin another.** Play it once before you touch it. Every file is an ES module, so open it with `game-mcp serve my-game`, not from the disk.

Thousands of games by several kinds of players were counted: who pays attention gets from a quarter more to twice as much as the best fixed habit, and whoever does nothing gets nothing. **So keep the rules, and change the rest.**

## Make it yours

1. **Words and picture.** Kettles, cows, balloons, engines: all are `dare.js`. A cook, a teacher, a cat: all are `sneak.js`. A border, an inn, a masked ball: `doubt.js`. A suitcase, an ark: `stow.js`. Plants in a drought, patients: `tend.js`. A wreck, an attic: `dark.js`. Rewrite `draw` and `says`; no grey circle stays. But keep the signs: the eyes, the shaking, the humming, the thin body, the ticking. Without them it is luck.
2. **Join them.** `gets` in main.js says what the part before has made possible, and the player reads it: `['Rooms to let', share => 3 + Math.round(3 * share)]`, with `share` from 0 to 1. Give it the name of a thing in your story, and let more of it help: in a trial whoever did well in one part was punished in the next. More can be handed on: a thing with cracks, a watchman who was warned (`nerves` of `sneak.js`).
3. **One rule of your own**, from the story: a guest who was sent away comes back, one beast wakes the others, the watchman can be fed.
4. **Play with the numbers last**, and then compare habits again (guide: balance).

The plan of `ideas` may put one where its words do not fit at first sight. Bend it: checking in is `haggle.js` (who gets the last rooms, and for how much?), a night patrol is `sneak.js` from the other side.

Never print the answer: no limit, no bar, no "it bursts soon".

## main.js

```js
import { play } from './play.js';
import * as tend from './tend.js';
import * as own2 from './own2.js';

play({
  title: 'A night at the inn',
  intro: 'The snow has closed the pass. Keep everybody alive until morning.',
  parts: [
    {
      name: 'The sick room', about: 'Too little for all. Look who is thin and who trembles.',
      rules: tend,
      gets: ['Hours', share => 5 + Math.round(2 * share)],
      make: (seed, much) => tend.tend({ seed, evenings: much, names: ['Child', 'Smith', 'Monk'], gives: ['soup', 'coal'] }),
      won: it => it.kept, full: 120,                    // what a good player gets: play it and see
    },
    // …
  ],
  ends: ['Nobody will speak of it.', 'Most of them saw the sun.', 'All of them, and they paid.'],   // worst to best
});
```

`doubt.js` takes `places`, each with the same four signs; `dare.js`, `tend.js` and `stow.js` take `names`. Change them all: a judge laughed at a goat, a cow and a hen that were fed in a museum.

## A part of your own

`own2.js` has the form of the others: `make`, `step(it, { finger, held, pressed })` 60 times a second, `draw(it, pen)` on 390 by 700, and `it.over` at its end. `it` is plain data, with the dice in it. Let it have a choice of the same kind as its neighbours: two good players do different things, and what is right changes from minute to minute. Then compare habits with somebody who pays attention.

Another part of the kit: `game-mcp guide kit/web/dark.js --copy-to my-game`. In Unity the rules are about fifty lines without a picture; write them in C# as they stand.
