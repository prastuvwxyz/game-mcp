# Choose one look, and how to make it

One style for the whole game, written down before the second asset: palette, line, light, size of a pixel or a face. Beautiful is mostly the same everywhere, not expensive.

Cannot draw: low-poly, flat, silhouette or 1-bit. Pixels: 16 px tiles and 16 to 32 colours. Never first: drawn frame by frame, or realistic.

## 3D

| Style | How in three.js | Looks cheap when |
|---|---|---|
| **Low-poly** | `flatShading: true`, one palette in vertex colours, roughness 0.9, sky light, sun, coloured fog | faces of random size, pure green and pure grey, grey light |
| **Toon** | `MeshToonMaterial` with a `gradientMap` of 2 or 3 steps and `NearestFilter`; outline: a copy, `side: BackSide`, 2 cm larger | ragged shadow edges (smooth the normals), lines that change width, noise |
| **Voxel** | one size of cube, one colour each, darker in inner corners; join faces, never one mesh per cube | rotated cubes, other sizes, no dark corners |
| **PS1** | draw at 320x240 and enlarge with `NearestFilter`; textures 64 to 128 px, nearest; short fog; `RetroPassNode` wobbles for you | modern smooth text on top, too much wobble |
| **Clay, toy** | rounded thick shapes, roughness 0.5, large soft light, strong shadow where things touch, blur far and near | sharp edges, blur over the hero |
| **Painted** | light and brush strokes in the texture, hardly any light in the scene | strong lamps against painted light |
| **Stylised real** | simple shapes, real materials, big details only; warm sun, cool sky | the same roughness everywhere |
| **Realistic** | guide realistic | one weak asset |
| **Silhouette, minimal** | `MeshBasicMaterial`, 1 to 4 colours, fog as depth | empty instead of simple |
| **Isometric** | `OrthographicCamera`, turned 45, tilted 30 degrees (2:1) or 35.26; top, left and right side each their own brightness | things hidden behind walls |
| **Pixel figures in 3D** (guide 2.5d) | sprites with `NearestFilter` that take light and cast a shadow (`alphaTest`), lamps, blur far away | pixels of two sizes, no shadow under the figure |
| **Ink, painting** | a filter over the picture (Kuwahara, paper) with strokes that stay on the things | the filter swims when the camera moves |

## 2D

| Style | How | Looks cheap when |
|---|---|---|
| **8-bit** | 16 px tiles, up to 4 colours a figure, walk of 2 to 4 frames, scale by whole numbers | pixels of different sizes, soft shadows |
| **16-bit** | ramps that change hue (shadow to blue, light to yellow), walk 6 to 8 frames | every edge black, shading like a pillow |
| **Pixels with light** | the above, normal maps, lamps, glow; effects at the size of the pixels | glow hides the figure |
| **Flat** | SVG or code, 5 colours, the same corners and line width, movement by easing | mixed icons from three shops |
| **Cut-out** | a figure of 10 to 25 parts on bones; move the pelvis first | all parts move alike, feet slide |
| **Drawn by hand** | 12 drawings a second, 3 of each still pose so the line lives | drawings moved by the computer between frames |
| **Painted** | still backgrounds in 4 to 6 layers, all with light from one side | a sharp figure on a blurred picture |
| **Paper** | cut shapes, paper grain, small shadow, 3 to 6 poses | the same grain on everything |
| **Silhouette** | black in front, lighter with distance, a thin light edge | danger as black as the ground |
| **1-bit** | two colours, dots in a pattern that stays on the world | the pattern crawls, unreadable text |
| **Visual novel** | one body, 6 to 12 faces in layers, blinking | the face is another one in each picture |
| **Rendered from 3D** | orthographic camera, one light, 8 directions by script, no antialias at the edge | plastic, dark edges, light that turns along |

Isometric 2D is drawn 2:1 (26.565 degrees) and sorted by x + y + height.

## Fits the game

| Game | Start with |
|---|---|
| Puzzle, casual, web | flat, low-poly |
| Horror, story | PS1, silhouette, 1-bit |
| RPG, farm | 16-bit, low-poly, pixel figures in 3D |
| Action | toon, pixels with light, cut-out |
| Builder, simulator | isometric low-poly, stylised real |
| Shooter, driving | stylised real before realistic |

## Lock it

1. Make one screen, not a menu: hero, enemy, ground, one house, one effect. Look at it on the phone.
2. Write the rules in `docs/art.md`: palette with codes, 3 rules for shape, light, size of a pixel, 3 things that are forbidden.
3. Every new asset stands next to the hero in that screen: `play … shot:a`, then `look:hero`.
4. Do not copy another game's figures or name its style as yours. A look is free; characters, logos and names are not ("HD-2D" is a trademark).
