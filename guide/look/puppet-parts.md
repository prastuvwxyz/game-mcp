# Puppet from parts: a drawn figure walks, jumps and strikes

A sheet with the parts of a figure seen from the side, each alone on a plain background, becomes a figure with all 15 moves of **guide figure**. In a shell. Only pictures you may use. One picture of the whole figure from the side, cut by the tool: **guide puppet-side**. From the front it can only breathe: **guide puppet**.

```json
{
  "manner": "heavy", "hold": "blade",
  "joints": {"neck": [491, 287], "shoulder": [450, 332], "elbow": [436, 434], "wrist": [474, 529], "waist": [487, 428],
             "hip": [496, 500], "knee": [478, 645], "ankle": [443, 787], "weapon": [[483, 552], [880, 763]]},
  "far_joints": {"shoulder": [545, 321], "elbow": [555, 417], "wrist": [621, 496], "hip": [510, 497], "knee": [548, 638], "ankle": [543, 785]},
  "pieces": [
    {"name": "cape", "on": "chest", "cloth": true, "picture": {"file": "parts.png", "crop": [2330, 48, 268, 751]}, "pins": [[134, 26], [134, 739]], "at": [[452, 292], [425, 622]]},
    {"name": "far thigh", "on": "thigh", "side": "far", "light": 0.7, "picture": {"file": "parts.png", "crop": [1075, 813, 194, 425]}, "pins": [[94, 72], [94, 337]]},
    {"name": "chest", "on": "chest", "picture": {"file": "parts.png", "crop": [1107, 46, 398, 364]}, "pins": [[227, 327], [234, 70]], "at": [[487, 428], [491, 287]]},
    {"name": "sword", "on": "weapon", "picture": {"file": "sword.png"}, "pins": [[137, 1142], [152, 17]]}
  ]
}
```

It looks to the right. `joints` as in **guide figure-parts**, in any unit: the figure as it stands, the hand already on the weapon. `far_joints`: the arm and the leg behind it.

## Pieces

From the back to the front: cape and long hair, far arm, far leg, front of a skirt, pelvis, near leg, belt, chest, head, weapon, hand, forearm, upper arm.

- `picture`: `file` beside the recipe, `crop`, `detail`, `without`, `keep`: **guide trace**. Its background goes away by itself; a hole that stays pale needs a place in `without`, in the whole picture.
- `on`: pelvis, chest, head, upper_arm, forearm, hand, thigh, shin, foot, weapon. `side`: near or far.
- `pins`: two places, **counted from the corner of `crop`**, that come to the two places in `at`. Without `at`: the two joints of an arm, a leg or the weapon (hand, tip). That sets size and turn. `wide` changes only the width, 1.2 is stouter, -1 mirrors it.
- `area`: an outline, counted from the same corner; only what lies in it is used. One picture may give two pieces: a scarf behind the head and again in front.
- `light`: 0.7 for the far side.
- `cloth`: bends and waves, held at the first place, free at the second. Hair on the head, a cape on the chest, a skirt on the pelvis. Lining and skirt take the same `pins` and `at`, or they part.
- `follows`: a plate over the thigh goes this far along with it, 0.5. `hangs`: swings from its first place.

## Joints without a gap

- Skin at a knee or an elbow: end both pieces in a half circle around the joint, by `area`, as wide as the leg is there. Then it bends like one leg.
- A shoulder: its pin is the middle of the hole or the stump of the chest, and the ball of the arm is a little larger.
- Cut away the dark or grey edge at the end of a piece, or a line runs across the leg.
- The hand holds the weapon: a fist, drawn after the weapon. An open hand looks as if the weapon floats.
- The top of hair: rounded, and behind the head.

## Look at it

1. `game-mcp puppet hero.json still.png --still --height 900 --ground "#7896a5"`: do the parts meet? `--parts` shows each alone.
2. `--move run --frames 9`, then `attack`, `jump`, `flip`, `plunge`, `die`: these bend it most. All moves: `game-mcp puppet --help`.
3. A gap at a joint: move the pin, not the joint. Everything too long or short: move the joint.

## Show it

`game-mcp puppet hero.json hero.png --live --height 700` writes all parts in one picture and all moves in `hero.json` beside it, so give the recipe another name. `kit/web/puppet.js` draws them as smooth as the screen:

```js
const hero = puppet({ data, picture });
hero.draw(seconds, 'attack');                                             // seconds since the move began
hero.draw(seconds, 'idle', { from: 'run', at: ran, share: since / 0.12 }); // a soft change, from second `ran` of the run
context.drawImage(hero.canvas, x - hero.foot[0], y - hero.foot[1]);
```

`hero.moves.attack` tells `seconds`, `looped`, `lands` (the share at which the blow lands), `air` (leaves the ground, highest, lands) and `ahead`. The game lifts a jump itself. A chain of blows: go on to the next at 0.7. `hero.blade()`: hand and tip as they were drawn last.

## Fire or water behind the blade

`kit/web/blade.js`, with `swing.js`, `blade-paint.js` and `painter.js` beside it, follows the real way of the blade, so it fits every blow of every figure. Flat colours with hard edges, as in anime: tongues that lag behind, foam on a crest, sparks and drops.

```js
import { bladeLight } from './blade.js';
import { swingOf } from './swing.js';
const fire = bladeLight({ hero, kind: 'fire' });               // or 'water'; `colours: { deep, own, hot }` from the figure
const swing = swingOf(hero, 'attack', seconds);                // null when there is nothing to see; before hero.draw
if (swing) { fire.draw(swing, { seed: blow }); context.drawImage(fire.canvas, x - fire.foot[0], y - fire.foot[1]); }
```

Behind the figure. `seed`: another number for each blow. In a chain of blows go on asking for the one before until it is null, with its own seconds: draw and copy one after the other, one `bladeLight` is enough. In the air `{ ground: Infinity }`.

Where it lands: `kit/web/burst.js`, with `burst-paint.js` and `splash-paint.js`. One `hitLight` serves all blows of its kind.

```js
const burst = hitLight({ size: 300, kind: 'fire' });           // or 'water'
if (burst.draw(age, { seed: blow, way: [1, 0] })) context.drawImage(burst.canvas, x - burst.foot[0], y - burst.foot[1]);
```

- Start it at `lands * seconds` of the move, at the place where the blade meets the body: `hero.places(then, move)`, then `hero.blade()`. A third of the figure is large enough, in front of both figures, or it hides who was hit.
- `low: true` stands on the ground, for a blow from above or a heavy one: at the tip, half as large as the figure, behind the figures. Not both at once.
- In the same moment stop figures and swing for 0.06 s, 0.09 s when it is heavy, while the burst goes on; shake the picture a little, and let the other play `hurt`: guide feel.

Elsewhere, without `--live`: one sheet for each `--move`, as **guide figure** says.
