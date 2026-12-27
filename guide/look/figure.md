# A 2D figure from shapes

`game-mcp figure knight.json run.png --move run`, in a shell, draws a hero, enemy or animal on two legs from a recipe, with all frames in one .png. No image generator, no drawing program.

**For a person begin with guide body**: a ready body, on which you draw only clothes and weapon. This page is for all words of a recipe, and for a figure with another body.

You write **edges and materials**. The tool does the rest the same way each time: line, light from one side, hammered metal, folds, cracks with fire in them, wear, shadows of one part on the next, steps, springs, waving cloth. So spend your words on the silhouette and on many small plates, not on colours for light and shadow.

Moves: `idle`, `walk`, `run`, `jump` (on the spot: the game lifts it), `flip` (the second jump, once over in the air), `attack`, `rise` and `spin` (the second and third blow of a combo), `aerial` (a blow in the air), `plunge` (down out of the second jump), `thrust` (out of a dash), `cleave` (out of a run), `dash`, `hurt`, `die` (its last frame stays). `"manner": "light"` in the recipe is for one who is slim and fast: long steps, a lunge instead of a chop; without it all is heavy, for a knight or a boss. `--trail` draws the way of the blade behind a blow. `--trail-points` tells it as `blade` instead, for a game that draws it with its own light. Without `--move`: one picture as it stands. `--height` is the figure in pixels: 256 for a phone, 460 for a large hero. Look at `--height 900` while you work.

## Styles

`--style` draws the same recipe in another look, with other proportions, line, light and surface: `realistic`, `semi-realistic` (default), `stylized`, `chibi`, `anime`, `comic`, `cartoon`, `painted`, `8-bit`, `16-bit`, `pixel`, `1-bit`, `flat`, `low-poly`, `clay`, `paper`, `ink`, `silhouette`. One style for everything in a game. For the pixel styles take a height that is a multiple of 48 (8-bit), 110 (16-bit), 160 (pixel) or 150 (1-bit), and show it with the nearest filter.

## Recipe

The figure **stands upright, seen from the side, looks to the right, and its arm hangs down**. All places are in one drawing, for example 1000 high; x to the right, y down.

```json
{
  "materials": {
    "steel": {"kind": "metal", "colour": "#4b4850", "wear": 0.7},
    "cape": {"kind": "cloth", "colour": "#9c2024"},
    "lava": {"kind": "stone", "colour": "#4a4043", "cracks": "#ff7a1c"}
  },
  "joints": {"neck": [318,208], "shoulder": [280,268], "elbow": [272,402], "wrist": [280,528],
    "waist": [302,440], "hip": [300,512], "knee": [306,728], "ankle": [296,915],
    "weapon": [[288,566], [800,566]]},
  "parts": [
    {"name": "greave", "on": "shin", "shapes": [
      {"of": "steel", "points": [[262,700,1], [300,690], [348,700,1], [334,872], [326,930,1], [270,930,1], [248,804]],
       "ridge": [[318,700], [306,924]], "lines": [[[268,868], [300,884], [330,868]]]}]}
  ]
}
```

| Word | Meaning |
|---|---|
| `kind` | metal, cloth, stone, leather, skin, hair, glow (shines by itself) |
| `points` | around the shape; `[x, y]` soft, `[x, y, 1]` a sharp corner |
| `on` | pelvis, chest, head, upper_arm, forearm, hand, weapon, thigh, shin, foot |
| `side` | for arms and legs: near, far, or both (default). The far one is made darker |
| `ridge` | an edge across a plate: one half to the light, one away |
| `trim` | a raised band: `{"of": "gold", "width": 8, "along": [2, 5]}`, from point 2 to point 5 |
| `lines`, `studs`, `folds` | cuts, rivets, folds of cloth from where it is pulled to where it ends. Three or more places make a soft curve |
| `patch`, `cut` | on a shape, `"cut": true`: only colour on what is there; a hole |
| `veins` | cracks with fire that you place yourself, for a stone with `cracks`: lines that meet |
| `hang` | this part swings from that place: hip plates, belt ends |
| `cloth` | `[held, free end]`: cape, scarf, long hair. It bends and waves |
| `behind` | behind the whole body: a cape |
| `above` | in front of that bone: a hip plate `"above": "thigh"`, a shoulder plate `"above": "upper_arm"` |

`"view": "front"` looks at us, or away from us, straight or half turned; it has `idle`, `walk`, `run`, `attack`, `hurt` and `die`. For a game with four directions make three recipes: side, front, and back (the front without a face, the cape last); left is the side in a mirror, and the back is shown in a mirror so that the weapon stays in the same hand. Give it a `stance`, or it stands like a soldier: `{"down": 15, "side": 12, "lean": 4, "head": 4}` sinks the hip, puts it over one leg, and leans chest and head; feet and the hand on the weapon stay. List the parts from back to front. The near side is the left of the picture: a part for both sides is drawn there and mirrored. A half turn needs `far_joints` (shoulder, elbow, wrist, hip, knee, ankle) of the other arm and leg; from the front draw both sides (`side`), from the side a part for both is put on each. From the side the figure then stands as it is drawn, also with a bent arm, and every move starts and ends there.

Later shapes lie in front of earlier ones. `weapon` is where the hand holds it, and its tip; draw it lying to the right.

## Make it good

1. **Silhouette first.** Head 1/7 of the height (a hero), shoulders twice as wide as the head, legs half of the height. One shape nobody else has: a horn, a huge blade, a torn cape.
2. **Dark under-layer, then plates.** On each bone one dark shape for the body, then 2 to 4 plates that overlap like roof tiles.
3. **Reach over the joint.** Shapes of both bones cover the joint, or a gap opens when it bends; the command says which (`findings`, exit 3).
4. **Sharp corners** on metal and stone, soft points on flesh and cloth. Torn cloth: points of different length and distance.
5. **Three colours and one that glows.** Dark for most, one strong for cloth, a little gold at the edges, fire at the eyes and the weapon.
6. Small things are lost at 256 pixels: nothing thinner than 1/100 of the height.

`findings` name what to repair; the picture is written all the same.

Whole ones: [`examples/figure`](https://github.com/prastuvwxyz/game-mcp/tree/main/examples/figure), from the side and from the front.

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
