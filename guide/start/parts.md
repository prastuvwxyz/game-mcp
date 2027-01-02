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

`game-mcp guide kit/web/dare.js --copy-to my-game`, one for each part that it fits. Thousands of games by several kinds of players were counted: who pays attention gets from a quarter more to twice as much as the best fixed habit, and whoever does nothing gets nothing. **So keep the rules, and change the rest.**

## Make it yours

1. **Words and picture.** Kettles, cows, balloons, engines: all are `dare.js`. A cook, a teacher, a cat: all are `sneak.js`. A border, an inn, a masked ball: `doubt.js`. A suitcase, an ark: `stow.js`. Plants in a drought, patients: `tend.js`. A wreck, an attic: `dark.js`. Rewrite `draw` and `says`; no grey circle stays. But keep the signs: the eyes, the shaking, the humming, the thin body, the ticking. Without them it is luck.
2. **Join them.** What one gives must change the next: `goods: kept` for the guests, `nerves: seen` for the watchman, a thing with cracks is sold for less. A sum at the end is no joint.
3. **One rule of your own**, from the story: a guest who was sent away comes back, one beast wakes the others, the watchman can be fed.
4. **Play with the numbers last**, and then compare habits again (guide: balance).

The plan of `ideas` may put one where its words do not fit at first sight. Bend it: checking in is `haggle.js` (who gets the last rooms, and for how much?), a night patrol is `sneak.js` from the other side.

In Unity: the rules are about fifty lines without a picture; write them in C# as they stand, and draw your own.

Never print the answer: no limit, no bar, no "it bursts soon".

## Put them in a game

All have the same form, so `main.js` is short. They are modules: `<script type="module" src="main.js"></script>` is the only script of the page, and your own files use `import` and `export` too. Each is drawn 390 wide and 700 high.

```js
import * as Dare from './dare.js';
import * as Haggle from './haggle.js';
const params = new URLSearchParams(location.search), first = Number(params.get('seed') ?? Date.now());
const pen = document.querySelector('canvas').getContext('2d');     // <canvas width="390" height="700">
const held = new Set(), pressed = new Set();
let finger = null, lifted = false, scene = 'title', part = null, kept = 0, coins = 0, wait = 0, seed = first;

const at = e => { const box = pen.canvas.getBoundingClientRect(); return { x: (e.clientX - box.left) * 390 / box.width, y: (e.clientY - box.top) * 700 / box.height }; };
addEventListener('pointerdown', e => { finger = at(e); lifted = false; });
addEventListener('pointermove', e => { if (finger) finger = at(e); });
for (const name of ['pointerup', 'pointercancel']) addEventListener(name, () => { lifted = true; });
addEventListener('keydown', e => { if (!e.repeat) window.game.hold(e.code, true); });
addEventListener('keyup', e => window.game.hold(e.code, false));

const go = (name, made = null) => { scene = name; part = made; wait = 30; };
function update() {
  if (wait) wait--;                                                // half a second in which the last tap does nothing
  const input = { finger, held, pressed }, goes = !wait && (finger || pressed.has('Enter'));
  if (scene === 'title' && goes) go('dare', Dare.dare({ seed }));
  else if (scene === 'dare') { Dare.step(part, input); if (part.over) { kept = part.kept; go('between'); } }
  else if (scene === 'between' && goes) go('haggle', Haggle.haggle({ seed, goods: Math.max(3, Math.min(6, Math.round(kept / 15))) }));
  else if (scene === 'haggle') { Haggle.step(part, input); if (part.over) { coins = part.coins; go('over'); } }
  else if (scene === 'over' && goes) { seed++; go('title'); }              // another day, not the same one again
  pressed.clear();
  if (lifted) { finger = null; lifted = false; }                   // only now: a quick tap is over before a step has seen it
}
```

`scene` and `state` for the hook: `{ ...part, kept, coins }`. Say between two parts what was won and what it does for the next one. Sell 3 to 6 things: with more it takes too long, and with one there is nothing to weigh. The CSS: `canvas { touch-action: none; width: min(100vw, 56vh); }`.
