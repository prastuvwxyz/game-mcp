# A 2D figure: a hero or an enemy, drawn and moved

`game-mcp figure boss.json run.png --move run`, in a shell, draws a figure on two legs with all frames in one .png. No image generator, no drawing program. A picture of the hero is there already: **guide trace**.

Do not draw a body: `"body"` gives one, with muscles, a face from the side, and a natural way to stand. `"pieces"` dress it: clothes, armour and weapons with a sharp outline, ready for all moves. Then draw, in `"parts"`, only what nobody else has: **guide figure-parts**.

```json
{
  "line": 0,
  "body": {"build": "heavy", "sex": "man", "of": "black"},
  "materials": {
    "black": {"kind": "metal", "colour": "#0a0a0c"},
    "cloth": {"kind": "cloth", "colour": "#3a4046"},
    "fire": {"kind": "glow", "colour": "#ff9a3a"}
  },
  "pieces": [
    {"kind": "cloak", "of": "cloth", "wide": 1.2, "torn": 0.9},
    {"kind": "helmet", "of": "black"},
    {"kind": "horns", "of": "black", "long": 1.2, "curve": 0.8},
    {"kind": "pauldron", "of": "black", "long": 1.8, "wide": 1.3},
    {"kind": "axe", "of": "black", "edge": "fire", "wide": 1.3},
    {"kind": "eye", "of": "fire"}
  ],
  "parts": [
    {"name": "broken spear in its back", "on": "chest", "behind": true, "shapes": [
      {"of": "black", "points": [[330, 262, 1], [176, 72, 1], [188, 66, 1], [186, 48, 1], [202, 58, 1], [352, 244, 1]]}]}
  ]
}
```

`game-mcp figure boss.json look.png --style silhouette --height 900 --ground "#5b7a8c"`, look at it, then add `--move run`. `--ground` is only for looking: without it a black figure is not seen; leave it out for the game.

`build`: `slim`, `athletic`, `heavy` (a boss). `sex`: `man`, `woman`. `of`: the material closest to the skin. Leave out `joints`, `far_joints` and `stance`. The near arm gets a light line where it lies on the body; any other black part on black needs `lines` of its own, or nobody sees it: let it reach over the edge. In a style with colours (`"line": 1.7`, or leave it out) give each piece a material of its own.

## Pieces

`of` is the material; `long` and `wide` (0.3 to 3, 1 as it is) change the outline; `torn` (0 to 1) the end of cloth; `curve` (-1 to 1) bends; `edge` is a second material for the edge of a blade or the gem. Later ones lie over earlier ones.

| Where | `kind` |
|---|---|
| head | `hood` (with a collar; `long` is its point), `hair`, `ponytail`, `helmet`, `horns` (`curve`), `crest`, `eye` |
| body | `cloak` (behind), `scarf` (flies), `coat` (from the waist; `long` 2 to the feet), `cuirass` |
| arms, legs | `pauldron` (above 1 `long` it gets a spike), `bracer`, `greave`; both sides, or `"side": "near"` |
| weapon | `sword` (`curve` 0.8 a katana; `long` 0.45 a dagger), `spear`, `axe`, `hammer`, `staff` |

The weapon decides how it moves: a `sword` is behind in a run (in front with a heavy body) and cuts; a `spear` is level in both hands and stabs; an `axe` or `hammer` is dragged and comes down with both hands; a `staff` stands upright. For a weapon of your own say it with `"hold": "blade"`, `"spear"`, `"heavy"` or `"staff"` beside `body`.

## Make it its own

1. **Say the figure in three shapes** before you begin: hood, torn cloak, long spear. Make these three larger than is real, 1.3 to 1.8, and leave other pieces away: all pieces at once look like nobody.
2. **Change every piece you take**: `long`, `wide`, `torn`, `curve`. Two figures of one game differ in build, in the outline of the head, and in the weapon.
3. **Add one part of your own** that breaks the outline: a feather, a chain, a banner on the back, a lantern on the belt. Torn and metal ends have corners, `[x, y, 1]`.
4. **One colour that glows**, in two places: the eye and the weapon.
5. Nothing thinner than 10. For `silhouette` only the outline, `lines` and what glows are seen; `cloth` is grey, use it behind.
6. Look at `run`, `attack` and `die` too, each on a `--ground`.

## Moves and styles

Moves: `idle`, `walk`, `run`, `jump` (on the spot: the game lifts it), `flip` (the second jump, once over in the air), `attack`, `rise` and `spin` (the second and third blow of a combo), `aerial` (a blow in the air), `plunge` (down out of the second jump), `thrust` (out of a dash), `cleave` (out of a run), `dash`, `hurt`, `die` (its last frame stays). A `heavy` body moves heavily, the others take long steps and lunge; `"manner": "light"` or `"heavy"` says it otherwise. `--trail` draws the way of the blade behind a blow. `--trail-points` tells it as `blade` instead, for a game that draws it with its own light. Without `--move`: one picture as it stands. `--height` is the figure in pixels: 256 for a phone, 460 for a large hero. Look at `--height 900` while you work. A move has 12 to 24 pictures, which stutters on a screen that shows 60 a second: `--frames` gives more of the same move, `seconds` × 60 and at most 64; when they do not fit in one sheet, take fewer or a smaller height.

`--style` draws the same recipe in another look, with other proportions, line, light and surface: `realistic`, `semi-realistic` (default), `stylized`, `chibi`, `anime`, `comic`, `cartoon`, `painted`, `8-bit`, `16-bit`, `pixel`, `1-bit`, `flat`, `low-poly`, `clay`, `paper`, `ink`, `silhouette`. One style for everything in a game. For the pixel styles take a height that is a multiple of 48 (8-bit), 110 (16-bit), 160 (pixel) or 150 (1-bit), and show it with the nearest filter.

## Show it

It prints `columns`, `rows`, `frames`, `width`, `height`, `seconds`, `looped`, `foot` and `lands`.

- Frame `n` is at column `n % columns`, row `floor(n / columns)`.
- `foot` is the place in every frame that stands on the ground: put it on the position of the actor, or moves jump when they change. Its place differs between moves.
- `air` of a jump: the frames in which it leaves the ground, is highest, and lands. In the air choose the frame by the speed upwards, not by the time, or a short jump and a long one look wrong: guide combat.
- `ahead`, when it is there, is how far a lunge carries it in each frame. Draw it that much further back and move the actor by what it grows: then the feet stay where they landed, and a combo has no jump.
- `lands` is the frame of the blow: sound, spark (guide effect) and damage belong there.
- To look to the left, turn the sprite around (`scale.x = -1`).
- In a 3D world: guide 2.5d, `kit/web/paper.js`.
- Speed over the ground: in one `run` about 2.7 times the leg from hip to ankle, in one `walk` 1.5 times, or the feet slide.
