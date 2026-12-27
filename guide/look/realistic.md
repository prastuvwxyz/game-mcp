# A realistic place

`examples/forest` is one: a lake, a path, grass, trees, four times of day, rain. `game-mcp serve examples/forest`; keys 1 to 4, R; `?light` is the version for phones. Realistic is the most expensive style: one weak thing spoils it. Guide styles has cheaper ones.

## Order

1. **Light first.** A sky picture (HDR) for `scene.environment`, one sun from the same side as the sun in that picture, a weak sky light. Look at a grey ball and a grey floor before any texture. If that looks wrong, textures will not save it.
2. **Tone mapping**: `AgXToneMapping` is calm, `ACESFilmicToneMapping` has more contrast. Once, at the very end.
3. **Ground** from 3 or 4 layers, `kit/web/ground.js`. Scanned pictures 1K, 2 to 4 metres each. Where layers meet, the higher stones win; a soft fade looks like paint.
4. **Large things**: rocks, trees, walls. Sink them a little, turn each one, scale from 0.7 to 1.4, put them in groups.
5. **Small things**: grass, ferns, pebbles. Their root has the colour of the ground, or they seem to float.
6. **Movement**: one wind for everything (`wind` in `kit/web/grass.js`), slow gusts, water.
7. **Air**: fog in the colour of the low sky, denser in the morning and in rain.
8. **Finish** last and weak: dark corners between things (AO), glow, a little contrast.

## Code (three.js, WebGPURenderer; it falls back to WebGL 2 by itself)

```js
import * as THREE from 'three/webgpu'; import * as TSL from 'three/tsl';
const time = TSL.uniform(0), wet = TSL.uniform(0), blow = wind(TSL, time); // your steps set time.value, so a test sees the same picture
scene.add(ground(THREE, TSL, { height, wet, layers: [
  { map, normal, size: 2.4, weight: at => at.noise.add(0.6) },                         // grass
  { map: rock, normal: rockN, size: 4, weight: at => TSL.smoothstep(0.86, 0.7, at.flat).mul(1.6) }, // steep places
] }));
scene.add(water(THREE, TSL, { height, time, level: -0.5 }));
scene.add(grass(THREE, TSL, { count: 40000, height, blow, random, where: r => [r() * 40 - 20, r() * 40 - 20] })); // or null: nothing there
scene.add(trees(THREE, TSL, { spots, blow, random }));                                 // spots: { x, y, z, scale, turn }
const light = day(THREE, TSL, scene, { sky, turn: 34 });                               // each step: light.set(hour, hero.position, rain)
const finish = post(THREE, TSL, renderer, scene, camera, { ao, bloom });               // finish.render() instead of renderer.render
```

`game-mcp guide kit/web/ground.js --copy-to my-game/kit`; also `kit/web/grass.js`, `kit/web/tree.js`, `kit/web/day.js`, `kit/web/look-gpu.js`.

## Light that does not move: bake it

Light that bounces from wall to wall makes rooms look real, and is too slow to work out in each frame.

- **Rooms**: Blender, Cycles, bake Diffuse without Color into a second UV map (nothing may overlap), save as HDR or EXR, use it as `lightMap` (its `channel` is 1). In Unity: mark things Static, Lighting window, Generate Lighting; Light Probes or Adaptive Probe Volumes for what moves.
- **Outside with a moving sun**: do not bake light; only the dark corners (`aoMap`).
- `look` finds light painted into a base colour (`painted`): it belongs in the light map.

## Buildings: trim sheet

One 2K picture of strips (plinth, planks, moulding, metal edge). Each part's UVs lie on a strip, and long parts repeat along it. A whole street then has one material, few draws and the same detail everywhere. Round every edge that catches light a little (bevel 1 to 3 cm); perfectly sharp edges look like a computer.

## Phone version

Measure on the phone itself. The forest: 3.6 million triangles in full, 0.5 million light.

| Less of | Full | Light |
|---|---|---|
| Pixels | `setPixelRatio` up to 2 | 1.25 |
| Grass | 42,000 tufts | 7,000, only near the player |
| Trees | 210 | 85, fewer and larger leaves |
| Shadow map | 2048 | 1024; small plants cast none |
| Finish | AO, glow | none: no second picture |

## Unity (URP)

Terrain with Terrain Layers (mask maps give the height blend), Terrain Detail or instanced grass, Shader Graph with a wind node, Physical sky or HDRI Volume, Volume with Tonemapping, SSAO as renderer feature, Bloom. LOD Groups on trees and rocks.

## Looks cheap when

- everything has the same scale, or the texture is blurry near by: compare with a person of 1.8 m, use `look`
- ground is too bright: grass is about 90 to 120 of 255, dry earth 110 to 140
- green too strong: real leaves are darker and more yellow than you think
- nothing is dirty, worn or lying around; no foreground in the picture
- people: faces and hands need a professional; keep them far, or helmeted

## Assets

[Poly Haven](https://polyhaven.com/license) and [ambientCG](https://docs.ambientcg.com/license/) are CC0. Take the 1K version, save colour pictures as JPEG or KTX2, and write each file in `ASSETS.md`: from where, licence, date.
