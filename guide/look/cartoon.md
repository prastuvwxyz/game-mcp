# A cartoon: drawn anew, not filtered

A cartoon is another design of the same figure: a few large shapes, a build that is overdone, and nothing left but what makes it this figure. A thick line on a detailed drawing is not a cartoon; `trace` copies shapes, it cannot do this. Write a new recipe for `game-mcp figure` (**guide figure-parts**), draw it with `--style cartoon`, and lay it beside a cartoon you know before anybody else sees it.

In this order, and each step takes something away:

1. **Two or three things it is known by**, as a horned helmet, a red scarf, a sword that burns. The rest may go.
2. **The build.** 2 to 4.5 heads high; a realistic figure has 7 to 8. Large: head, hands, feet, weapon, hair. Small: waist, length of the legs. Put `"own_build": true` beside `joints`, or the style makes the head larger a second time.
3. **One simple shape for each part.** A helmet is a ball, a body a pot, an arm a hose.
4. **Three to six colours**, and only one thing that glows besides the eyes. An arm and a sword that both burn fight for the eye: choose one.
5. **The line last**: the style draws it.

## What goes wrong

| It looks | Because | Do |
|---|---|---|
| like a robot with joints | upper and lower limb have a line where they meet | one black `cloth` for arms, legs and shoes: the line cannot be seen, the limb is a hose |
| flat | a cartoon has no light of its own | on each round form three shapes with `"patch": true`: a dark sickle away from the light, a light one towards it, a small glint. Keep them inside 0.965 of the radius, or they cover the line and run onto the cape |
| as if its fire crawled | a stone with `cracks` gets a random pattern on every part, and the parts slide over each other at the elbow | `veins` that you place, a few lines that meet, away from the joints |
| different in every frame | an eye made of two shapes, one over the other | one shape for each eye, with its notch as three sharp points |
| like a sausage | every corner was rounded | sharp corners stay sharp, `[x, y, 1]`: a blade keeps its point |
| jerky | 12 to 24 pictures for a move | `--frames`: `seconds` × 60, at most 64 |

Look at every move, six frames of each, larger than in the game, and at the head beside your reference: a horn that bends the wrong way is seen only there.

A whole one: [`examples/figure/knight-cartoon.json`](https://github.com/prastuvwxyz/game-mcp/blob/main/examples/figure/knight-cartoon.json).
