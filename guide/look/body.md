# A 2D figure on a ready body

Do not draw a body: `"body"` in the recipe gives one, with muscles, a face from the side, and a natural way to stand. You draw only what makes the figure its own: hood, helmet, hair, armour, cape, weapon. Words, styles and moves are those of guide figure.

`"body": {"build": "slim", "sex": "woman", "of": "black"}`. `build`: `slim`, `athletic`, `heavy` (a boss). `sex`: `man`, `woman`. `of`: the material closest to the skin. Leave out `joints`, `far_joints` and `stance`.

## Draw on a dummy that stands straight

It looks to the right, and **everything lies around the line x = 400**: head, body, one arm that hangs straight down, one leg that stands straight. Front is x above 400, back is below. The tool puts your shapes on both arms and legs, turns them into the pose, and makes them as wide as the build. So one drawing fits all builds.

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

## A whole one

```json
{
  "line": 0,
  "body": {"build": "athletic", "sex": "man", "of": "black"},
  "materials": {
    "black": {"kind": "metal", "colour": "#0a0a0c"},
    "cloth": {"kind": "cloth", "colour": "#3a4046"},
    "ice": {"kind": "glow", "colour": "#ff9a3a"}
  },
  "parts": [
    {"name": "cape", "on": "chest", "behind": true, "cloth": [[350, 190], [250, 880]], "shapes": [
      {"of": "cloth", "points": [[330, 180, 1], [440, 180, 1], [420, 420], [380, 640], [345, 820, 1], [325, 770, 1], [290, 900, 1], [268, 800, 1], [215, 860, 1], [235, 700], [270, 480], [290, 260]]}]},
    {"name": "helmet", "on": "head", "shapes": [
      {"of": "black", "points": [[340, 120, 1], [332, 70], [350, 25], [400, 0], [450, 14], [474, 50], [484, 84, 1], [440, 92], [436, 140, 1], [400, 176, 1], [352, 168, 1]]}]},
    {"name": "eye", "on": "head", "shapes": [
      {"of": "ice", "points": [[446, 84, 1], [470, 82, 1], [464, 95, 1]]}]},
    {"name": "shoulder plate", "on": "upper_arm", "shapes": [
      {"of": "black", "points": [[362, 250, 1], [356, 205], [385, 172], [420, 176], [448, 205], [454, 246, 1], [420, 262], [385, 264]]}]},
    {"name": "skirt", "on": "pelvis", "above": "thigh", "cloth": [[400, 440], [390, 700]], "shapes": [
      {"of": "black", "points": [[318, 430, 1], [492, 430, 1], [520, 560], [500, 690, 1], [470, 640, 1], [440, 720, 1], [410, 640, 1], [360, 710, 1], [340, 630, 1], [290, 670, 1], [292, 540]]}]},
    {"name": "sword", "on": "weapon", "shapes": [
      {"of": "black", "points": [[350, 550, 1], [440, 552, 1], [440, 520, 1], [456, 520, 1], [456, 600, 1], [440, 600, 1], [440, 568, 1], [350, 570, 1]]},
      {"of": "black", "points": [[456, 548, 1], [800, 540], [870, 562, 1], [456, 562, 1]]},
      {"of": "ice", "points": [[456, 562, 1], [870, 562, 1], [800, 574], [456, 576, 1]]}]}
  ]
}
```

`game-mcp figure guard.json guard.png --style silhouette --height 900`, look at it, then add `--move run`. The same recipe in steel and red works in the other styles.

## Make it its own

1. **Say the figure in three shapes** before you draw: hood, torn cape, long spear. Each has to be seen in the outline at 100 pixels; make it larger than is real.
2. **For `silhouette`: only the outline counts.** All `metal` or `stone` is black, `cloth` is grey (use it behind), `glow` shines. Lines, folds and ridges are lost; horns, spikes, torn ends and gaps are not. Put corners, `[x, y, 1]`, where cloth is torn and metal ends.
3. **Break the straight line**: points of a torn edge at uneven heights and distances, one shoulder plate larger (`"side": "near"`), a belt end or scarf that flies.
4. **One colour that glows**, in two places: the eye and the weapon.
5. Nothing thinner than 10. The shaft of a spear is 14 thick, its blade 60 wide.
6. Look at `run`, `attack` and `die` too, on a grey ground; a black figure cannot be judged on black.
