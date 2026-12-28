# Make a model from a recipe

`game-mcp model make sword.json sword.glb` makes a light, closed model with colours, and with bones and clips when it moves. It takes about a second and needs no Blender. Good for weapons, items, props, trees, rocks and simple monsters. Not for a hero with a face and hands, or for cloth: see `guide character`.

## Work in this order

1. Write the recipe with 2 to 5 large shapes. Sizes are metres and whole widths; y is up, the front looks to +z, the ground is y = 0.
2. Make it and **open the .preview.png next to the .glb**: front, half, side, back, then four moments of each clip.
3. Is the silhouette clear at the size it has in the game? Only then add small things.
4. Repair what `findings` says. Exit code 3 means there is something.

| Finding | What to do |
|---|---|
| away from the recipe | more `triangles`, more `detail` for that part, or a simpler other part |
| a face in the same place | let one part stand out a little; else it flickers |
| edges shared by more than two triangles | two shapes touch in a line: let them overlap or keep them apart |

To copy from, in `examples/models/`: sword, dagger, axe, bow, staff, shield, helmet, mail, glove, boot, ring, amulet, potion, chest, barrel, lantern, rock, tree, conifer, bush, slime, bat, spider (eight legs with knees), golem (lifts an arm and slams), serpent (one skin that bends), mimic (a chest that bites).

```json
{ "triangles": 900,
  "parts": [
    { "name": "body", "colour": "#46d07c", "rough": 0.2, "joint": [0, 0, 0], "shapes": [
      { "form": "ball", "at": [0, 0.3, 0], "size": [0.9, 0.7, 0.8] },
      { "form": "limb", "at": [0, 0.5, 0], "to": [0, 0.8, 0], "size": [0.3, 0.05], "blend": 0.15 } ] },
    { "name": "eye", "colour": "#1b1420", "rough": 0.1, "twin": true, "parent": "body",
      "shapes": [{ "form": "ball", "at": [0.17, 0.36, 0.37], "size": [0.1, 0.13, 0.06] }] } ],
  "clips": { "Idle": { "seconds": 1.6, "moves": [{ "part": "body", "stretch": [0.05, -0.07, 0.05] }] } } }
```

## Shapes

| `form` | `size` | Also |
|---|---|---|
| `ball` | width, height, depth | |
| `box` | width, height, depth | `round`: radius of the edges; `top`: width of the top as a share, 0 is a point |
| `cylinder` | width, height, depth | the same, and `sides`: 4 is a pyramid or blade, 6 a crystal |
| `limb` | thickness at `at`, thickness at `to` | `through`: `[[x, y, z], ...]`, places it bends round through: bow, horn, tail, spider leg |
| `ring` | width, thickness, depth | lies flat |

Every shape: `turn` in degrees, `blend` (metres it melts into the ones before it), `cut` (takes away), `keep` (of what came before, only what is also in this shape stays), `mirror` (also on the other side), `around` (this many around the y axis), `colour`.

## Parts

- `metal`, `rough`, `glow`: 0 to 1. `flat`: facets, for rocks and crystals. `bumps`: `{ "size": 0.3, "depth": 0.05, "seed": 1 }`.
- `cover`: `{ "colour": "#6f9a44", "from": 0.6 }` colours what looks up: moss, snow, dust.
- `twin` makes arms, legs, wings, ears and eyes in pairs, called `wing_L` and `wing_R`.
- `parent` and `joint`: what it hangs on, and the point it turns around.
- `bend`: more places after the joint where the part bends, in order: `"joint": [0, 0.1, 0], "bend": [[0, 0.4, 0], [0, 0.7, 0.1]]`. The surface stays in one piece. Use it for knees, elbows, necks, tails, tongues; without it a limb is a stick on a hinge. A child hangs on the nearest bone.
- `--triangles 240` makes the same recipe simpler, for far away or in crowds.
- `detail` above 1 gives a part more triangles. `split` on the model: a material for each part, so wind can move only the leaves.

## Clips

A move has `turn`, `shift`, `stretch`, `beats` in the clip, `late` as a share of a beat, and a `wave`:

| `wave` | For |
|---|---|
| `swing` | both sides: walking, flying, breathing |
| `push` | one side and back, soft: a jump, a lid |
| `strike` | a slow wind-up, a fast blow that lands at half the beat, a stop, and back. `back` is the wind-up as a share (0.35); -3 lifts an arm far up the same way before it comes down |
| `stay` | to the far end and stays there: a fall. Do not loop it |

The output says when a strike `lands`, in seconds: play the sound, the spark (`guide effect`) and the damage then.

Naming `leg` moves both like a mirror; name `leg_L` and `leg_R` with `late` 0 and 0.5 to walk. A part with `bend` shares the turn among its bones; `tail_2` or `leg_L_2` is one bone. `trail` lets each next bone start later (0.03 in a blow, 0.12 in a slow sway).

**Never move all parts at the same moment**: that is what looks like a robot. The body leads, the arm follows with `late` 0.02, the head 0.04, a tail with `trail`.

## What makes it look made with care

- One idea for each thing, larger than life: a big lock, a thick blade, large eyes.
- A monster rests ready to act: bent forward, head low in front of the shoulders, knees or elbows out. Upright with hanging arms is a statue.
- It has a face that wants something: an open mouth with teeth of different lengths, brows that slant down to the middle.
- Break the outline and the mirror: horns, crystals on one shoulder only, a bite out of a shield, notches in a blade.
- An item shows how it was made and used: planks, rivets, a cord round the handle, claw marks.
- A mouth, a pupil, a badge: a part of its own. A small dark place cut into a large part needs many triangles and still looks torn.
- Two or three main colours, one bright one for what matters. Neighbours differ in lightness, not only in hue.
- A blade is what two very large balls share (`keep`): sharp all round, thick in the middle. Its outline is a third `keep`. A bowl or a shield is a ball with a slightly shifted one cut out.
- Few large bumps, not many even ones: from game distance even folds look like stripes.
- A shape that ends inside another is right. Two faces in the same place flicker: let one stand out by a millimetre or more.
- Already done for you: corners and undersides are darker (`shade`, 0.6), and each part goes from its colour at the top to a deeper one at its foot, red to purple, yellow to orange, green to teal (`fade`, 0.6). So give a part its light colour. That is what the best free packs do instead of a detailed texture.
- Thicker than real: a grip as wide as a hand is long, a blade like a plank, a staff with a head as large as a fist or two. Thin things vanish on a phone.
- Triangles that good packs use: a small item 250 to 800, a weapon 400 to 1900, a monster 1800 to 5000.

## A picture of it

`game-mcp model picture sword.json sword.png --turn=20,10,-45 --size 256 --line 0.015`: the thing alone, nothing behind it, for a bag, a shop, a card, or a 2D game. `--turn` is around, down, sideways: long things lie across the corner, a boot is seen from the side.

## In the game

One mesh, one material, one draw call. The colours are in the corners (`COLOR_0`): three.js shows them by itself; in Unity use glTFast, whose shaders read them, because Unity's own Lit shader does not. Many of one kind: instancing (`guide optimise`).
