# Parts of a 2D figure: what you draw yourself

Guide figure gives a body and pieces to dress it. This page is for the part that makes a figure its own, and for a figure with another body: an animal on two legs, a view from the front.

You write **edges and materials**. The tool does the rest the same way each time: line, light from one side, folds, cracks with fire, wear, shadows, springs, waving cloth.

## Your own parts: on a dummy that stands straight

The dummy looks to the right, and **everything lies around the line x = 400**: head, body, one arm that hangs straight down, one leg that stands straight. Front is x above 400, back is below. The tool puts your shapes on both arms and legs, turns them into the pose, and makes them as wide as the build. So one drawing fits all builds.

| On | y from, to | Back, front (x) | Turns at |
|---|---|---|---|
| head | 10, 160 | 345, 475; the nose at 485, 105; the eye at 455, 88 | neck 400, 165 |
| chest | 180, 470 | shoulders 270, 505 at y 220; waist 330, 485 at y 400 | waist 400, 400 |
| pelvis | 385, 585 | 295, 505 | |
| upper_arm | 186, 392 | 370, 434 | shoulder 400, 222 |
| forearm | 362, 536 | 376, 425; wrist 386, 415 | elbow 400, 380 |
| hand | 512, 586 | 380, 428 | wrist 400, 524 |
| thigh | 478, 796 | 341, 461 at the top; 367, 441 at the knee | hip 400, 520 |
| shin | 742, 964 | calf 357, 436 at y 808; ankle 380, 418 | knee 400, 765 |
| foot | 932, 1012 | 366, 500; the ground is y 1012 | ankle 400, 953 |

- What is worn goes 5 to 20 over these edges, or nobody sees it.
- A **weapon** lies level, the hand holds it at 400, 560, and its tip points to the right: a sword from 350 to 870. What reaches further to the left is behind the hand, as with a spear. The pose lowers it.
- A **cape** is on the chest, long hair and a hood's tail on the head, both with `"behind": true` and `cloth`: `[held, free end]`, two places, as `[[350, 190], [250, 880]]`. Let it reach back past x 250, or the legs hide it.
- A skirt or coat: on the pelvis, with `cloth`, and `"above": "thigh"`.

## A whole figure of your own

Without `body` the recipe has `joints`, and parts for every bone. The figure **stands upright, seen from the side, looks to the right, and its arm hangs down**. All places are in one drawing, for example 1000 high; x to the right, y down.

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
| `lines`, `studs`, `folds` | cuts, rivets, folds of cloth from where it is pulled to where it ends. Three or more places make a soft curve; each is `[x, y]`, without a 1 |
| `patch`, `cut` | on a shape, `"cut": true`: only colour on what is there; a hole |
| `veins` | cracks with fire that you place yourself, for a stone with `cracks`: lines that meet |
| `hang` | on a part, not a shape: it swings from this place, `[430, 440]`: hip plates, belt ends, a lantern |
| `cloth` | on a part: `[held, free end]`, two places: cape, scarf, long hair. It bends and waves. A part hangs or is cloth, not both |
| `behind` | behind the whole body: a cape |
| `own_build` | beside `joints`, `true`: the figure is drawn with the large head and short legs of its style already, and `--style cartoon` or `chibi` gives it line and tones but leaves its build |
| `above` | in front of that bone: a hip plate `"above": "thigh"`, a shoulder plate `"above": "upper_arm"` |

`"view": "front"` looks at us, or away from us, straight or half turned; it has `idle`, `walk`, `run`, `attack`, `hurt` and `die`. For a game with four directions make three recipes: side, front, and back (the front without a face, the cape last); left is the side in a mirror, and the back is shown in a mirror so that the weapon stays in the same hand. Give it a `stance`, or it stands like a soldier: `{"down": 15, "side": 12, "lean": 4, "head": 4}` sinks the hip, puts it over one leg, and leans chest and head; feet and the hand on the weapon stay. List the parts from back to front. The near side is the left of the picture: a part for both sides is drawn there and mirrored. A half turn needs `far_joints` (shoulder, elbow, wrist, hip, knee, ankle) of the other arm and leg; from the front draw both sides (`side`), from the side a part for both is put on each. From the side the figure then stands as it is drawn, also with a bent arm, and every move starts and ends there.

**What lies in front**: from back to front `behind`, the far arm and leg, pelvis, foot, shin, thigh, chest, head, weapon, forearm, hand, upper arm. Only on the same bone the later one covers the earlier. `"above": "upper_arm"` brings a beard, a belt or a lantern in front of all; `findings` name a part that nobody sees. `weapon` is where the hand holds it, and its tip; draw it lying to the right.

## Make it good

1. **Silhouette first.** Head 1/7 of the height (a hero), shoulders twice as wide as the head, legs half of the height. One shape nobody else has: a horn, a huge blade, a torn cape.
2. **Dark under-layer, then plates.** On each bone one dark shape for the body, then 2 to 4 plates that overlap like roof tiles.
3. **Reach over the joint.** Shapes of both bones cover the joint, or a gap opens when it bends; the command says which (`findings`, exit 3).
4. **Sharp corners** on metal and stone, soft points on flesh and cloth. Torn cloth: points of different length and distance.
5. **Three colours and one that glows.** Dark for most, one strong for cloth, a little gold at the edges, fire at the eyes and the weapon.
6. Small things are lost at 256 pixels: nothing thinner than 1/100 of the height.

`findings` name what to repair; the picture is written all the same.

Whole ones: [`examples/figure`](https://github.com/prastuvwxyz/game-mcp/tree/main/examples/figure), from the side and from the front.

