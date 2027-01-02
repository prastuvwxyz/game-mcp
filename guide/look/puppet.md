# Puppet: a picture you have stands and breathes

`game-mcp puppet hero.json idle.png`, in a shell, cuts a drawn figure into parts, fills in what lies hidden behind each, and bends them around their joints. Nothing is drawn anew, so the hero stays the one of the picture. Out comes one .png with all frames of a breath, without the background.

Only a picture you may use. First **guide trace**: get the background away and look at the result. Without a picture: **guide figure**.

```json
{
  "picture": {"file": "hero.png", "crop": [330, 60, 1010, 1420], "detail": 7, "without": [[600, 1428]], "keep": []},
  "parts": [
    {"name": "cape", "on": "chest", "moves": "sways", "joint": [560, 330], "areas": [[[709, 425], [980, 600], [980, 1080], [731, 890]]]},
    {"name": "legs", "on": "hips", "moves": "stands", "joint": [560, 760], "foot": [560, 1240], "areas": [[[391, 765], [724, 790], [830, 1390], [320, 1390]]]},
    {"name": "hips", "moves": "breathes", "joint": [560, 1380], "loose": 0.4},
    {"name": "chest", "on": "hips", "moves": "breathes", "joint": [560, 505], "areas": [[[446, 247], [705, 215], [692, 478], [457, 496]]]},
    {"name": "head", "on": "chest", "moves": "turns", "joint": [570, 235], "areas": [[[575, 18], [654, 138], [565, 249], [508, 157]]]},
    {"name": "arm", "on": "chest", "moves": "hangs", "joint": [700, 300], "areas": [[[712, 184], [870, 495], [804, 770], [704, 715], [660, 330]]]}
  ]
}
```

`picture`: `file` beside the recipe, the rest as in `game-mcp trace`, with places of the whole picture. **All places in `parts` are those of the traced figure**: `game-mcp trace` with the same options and a .png as second file, without `--height`, gives the picture to read them from.

## Parts

From the back to the front: cape, legs, hips, chest, head, the arm in front.

- `areas`: outlines around the part, roughly, 8 to 25 places. The cut follows the lines of the picture by itself. Be exact only where the part lies on another one of the same colour. Two areas for a cape seen on both sides.
- One part has no `areas`: it takes what the others leave. Best the hips.
- `on`: the part that carries it. `joint`: where it hangs on that part, inside of both.
- `loose`: how much it moves, 0 to 4, 1 as it is. Heavy armour 0.6, a long thin cape 1.5.

| `moves` | For |
|---|---|
| `breathes` | chest: rises and widens above its `joint`, the waist. Hips: `joint` on the ground, `loose` 0.4 |
| `stands` | legs, and an arm that leans on a sword or a staff: `foot` is the place that stays, `joint` goes along with the body |
| `turns` | head |
| `hangs` | an arm that hangs down |
| `sways` | cape, sash, long hair: the `joint` is at its top |
| nothing | goes along with `on`. Without `on` it stays: a sword with its point on the ground |

## Look at it

1. `--parts --ground "#7896a5"`: each part alone, one in each frame. A piece of armour on the cape: that area is too wide. Something is missing: a later part took it.
2. Then the breath, `--height 1300 --frames 6`, on a strong colour. Look at the edges of the cloth, at the armpit, below the belt.
3. Feet and whatever touches the ground must not move at all. If they do, `foot` is too high.
4. A dark splinter that swings with the cloth: move the outline of the cloth 5 to 10 pixels away from the armour.

It is for small moves in place, not for a walk or a blow: what a side view needs is not in a picture from the front. One picture from the side has all moves: **guide puppet-side**. So has a picture for each part: **guide puppet-parts**.

## Show it

**In a web game, live.** `game-mcp puppet hero.json hero-live.png --live --height 1200` writes all parts in one picture, and `hero-live.json` beside it. `kit/web/puppet.js` bends them anew for every picture of the screen: 60 or 120 in a second, sharp, and a tenth of the size of a sheet.

```js
const hero = puppet({ data, picture });               // the .json, and the loaded .png
hero.draw(seconds);                                   // once for each picture of the screen
context.drawImage(hero.canvas, x - hero.foot[0], y - hero.foot[1]);
```

Each figure needs a WebGL context, and a browser gives about 16: let the ones of a crowd share one `puppet`. `height` makes a smaller canvas. In three.js give `hero.canvas` to `kit/web/paper.js`.

**Elsewhere, as a sheet**, without `--live`. A breath takes 3.2 seconds, so 24 frames are 8 in a second: enough for a small figure, a large one looks jerky. It prints `columns`, `rows`, `frames`, `width`, `height`, `seconds`, `looped` and `foot`. Frame `n` is at column `n % columns`, row `floor(n / columns)`; put `foot` on the position of the actor. More with `--frames 96`.
