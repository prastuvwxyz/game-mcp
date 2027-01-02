# Puppet from one side view: one picture walks, jumps and strikes

One picture of the whole figure from the side is enough for all 15 moves. `game-mcp puppet` cuts it along its own lines; you say roughly where each piece is, and what lies hidden behind the ones in front. Only pictures you may use. Read **guide puppet-parts** first: pieces, pins, looking at it and showing it are the same.

## The picture

- From the side, looks to the right, arm hanging, standing straight.
- On one plain colour that is nowhere in the figure: green for most. On white or cream, light hair and white cloth go away with the ground.
- The weapon apart, beside the figure. In the hand it hides the hand and the leg.
- A second view from the front on the same sheet gives the far arm.

## The recipe

```json
{
  "manner": "heavy", "hold": "blade",
  "picture": {"file": "side.png", "detail": 8, "without": [[108, 1087]]},
  "drawn": {"neck": [365, 305], "shoulder": [283, 425], "elbow": [255, 640], "wrist": [306, 858], "waist": [385, 700],
            "hip": [368, 870], "knee": [352, 1222], "ankle": [318, 1596], "weapon": [[330, 922], [1293, 1434]]},
  "joints": {"neck": [365, 305], "shoulder": [283, 425], "elbow": [255, 640], "wrist": [306, 858], "waist": [385, 700],
             "hip": [368, 870], "knee": [356, 1222], "ankle": [250, 1583], "weapon": [[330, 922], [1293, 1434]]},
  "far_joints": {"shoulder": [395, 420], "elbow": [425, 632], "wrist": [490, 836], "hip": [384, 868], "knee": [452, 1213], "ankle": [470, 1583]},
  "pieces": [
    {"name": "cape", "on": "chest", "cloth": true, "pins": [[262, 345], [200, 1180]], "areas": [[[215, 380], [80, 880], [35, 1145], [172, 1350], [285, 1215], [250, 840]]],
     "under": [{"like": [190, 950], "line": 5, "points": [[240, 335, 1], [330, 335, 1], [330, 800, 1], [286, 1180, 1], [143, 900, 1]]}]},
    {"name": "far shin", "on": "shin", "of": "near shin", "side": "far", "light": 0.8},
    {"name": "near shin", "on": "shin", "areas": [[[255, 1255], [345, 1245], [405, 1365], [385, 1560], [308, 1622], [225, 1355]]],
     "under": [{"like": [310, 1215], "line": 6, "points": [[426, 1224], [356, 1294], [286, 1224], [356, 1154]]}]},
    {"name": "chest", "on": "chest", "areas": []},
    {"name": "sword", "on": "weapon", "picture": {"file": "sword.png"}, "pins": [[248, 560], [90, 1680]]},
    {"name": "forearm", "on": "forearm", "areas": [[[200, 640], [312, 640], [343, 850], [260, 862], [150, 715]]], "round": [[255, 640, 62]]},
    {"name": "upper arm", "on": "upper_arm", "areas": [[[190, 470], [290, 334], [385, 420], [312, 640], [200, 640]]], "round": [[255, 640, 62]]}
  ]
}
```

All places are those of the traced picture, `crop` taken off: `game-mcp trace side.png look.png` with the same options shows it.

- `drawn`: the joints as the picture stands. `joints`: as it shall stand, here with this leg back; each bone as long as in `drawn`. Without `drawn` they are the same.
- `areas`: outlines around the piece, 8 to 25 places, on the black line or a little outside. The cut finds the line by itself. Exactly one piece has `[]`: it takes what is left, best the chest.
- `under`: what the pieces in front hide, drawn below the piece. `like` is a place of the picture that has the colour, `line` the width of the dark line, `points` as in **guide figure-parts**: `[x, y]` soft, `[x, y, 1]` sharp. The first lies lowest. A piece with only `under` is hidden whole: the pelvis.
- `round`: `[x, y, how far]` around a joint without armour. Both pieces with the same joint get all that is drawn there, so the arm bends without a gap. As far as the arm is wide there, half.
- `of`: the same as another piece, for the far leg.
- No `pins` are needed but for cloth, and for a plate that `follows`: where it hangs, and a place below.

## What is hidden

Ask for each piece: what is seen when the arm is up, the leg forward, the cape away?

- Chest: the whole back and side, its bands going on, a dark hole where the arm is.
- Belt, scarf and skirt plate: on behind the arm, with the same bands and folds.
- Thigh: up to the hip, round. Shin and foot: a round dark piece of cloth in the joint, as wide as the leg.
- Cape: up to the neck and all the way behind the body. Long hair: the same, as narrow as its ends.
- A skirt and its lining: two pieces with the same `pins`, one behind the legs. Then they swing as one.
- A weapon that is in the hand in the picture: its grip behind the hand, and the leg and the skirt behind the blade.

## Look at it

1. `--still`: it must look like the picture. A splinter that is missing or floats: some outline is too narrow there, and the one with `[]` took it.
2. `--parts`: a strip of another piece at an edge: move that outline to the line.
3. `--move attack --frames 9`: the arm is up, so all that was hidden is seen. Then `run`, `flip`, `die`.
