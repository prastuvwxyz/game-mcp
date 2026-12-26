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

To copy from, in `examples/models/`: sword, axe, bow, staff, shield, potion, chest, barrel, lantern, rock, tree, conifer, bush, slime, bat, spider (eight legs walk), golem.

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
- `detail` above 1 gives a part more triangles. `split` on the model: a material for each part, so wind can move only the leaves.

## Clips

A move goes there and back: `turn`, `shift`, `stretch`, `beats` in the clip, and `late` as a share of a beat. `wave` is `swing` (both sides: walking, flying) or `push` (one side and back: a jump, a bite, a lid). Naming `leg` moves both like a mirror; name `leg_L` and `leg_R` with `late` 0 and 0.5 to walk.

## What makes it look made with care

- One idea for each thing, larger than life: a big lock, a thick blade, large eyes.
- A mouth, a pupil, a badge: a part of its own. A small dark place cut into a large part needs many triangles and still looks torn.
- Two or three main colours, one bright one for what matters. Neighbours differ in lightness, not only in hue.
- A blade is what two very large balls share (`keep`): sharp all round, thick in the middle. Its outline is a third `keep`. A bowl or a shield is a ball with a slightly shifted one cut out.
- Few large bumps, not many even ones: from game distance even folds look like stripes.
- A shape that ends inside another is right. Two faces in the same place flicker: let one stand out by a millimetre or more.
- Corners and undersides are already painted darker (`shade`), so it does not float even without shadows.

## In the game

One mesh, one material, one draw call. The colours are in the corners (`COLOR_0`): three.js shows them by itself; in Unity use glTFast, whose shaders read them, because Unity's own Lit shader does not. Many of one kind: instancing (`guide optimise`).
