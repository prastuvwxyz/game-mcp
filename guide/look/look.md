# How a 3D picture is built

`examples/village` shows these eight stages of one scene: keys 1 to 8. Do them in this order; each hides mistakes of the one before.

| Stage | What it is | Do | Common mistake |
|---|---|---|---|
| 1. Model | The shape, made of triangles | Blender, or ready models, as glTF (`.glb`). 1 unit = 1 metre, feet at 0 | Far too many triangles; see `measure` heaviest |
| 2. Base colour | The colour of the surface itself, without light | Few colours, chosen together: ground dull, important things bright | Shadows painted in, so light is there twice |
| 3. Texture | A picture around the model. The UV map says which part goes where | 512 to 2048 px; repeat tiles for ground | Colour pictures need `SRGBColorSpace`; normal and roughness maps must not have it |
| 4. Shading | How the surface answers light: `roughness` (0 mirror, 1 chalk), `metalness` (0 or 1), or steps of light for a cartoon (`MeshToonMaterial`) | Decide the style once, for all things | Everything half shiny looks like plastic |
| 5. Lighting | Sun, sky, lamps, shadows. Changes the picture most | guide light | Even light from everywhere: flat |
| 6. Fog | Far things fade into the colour of the air | Same colour as the sky; begins behind the hero, ends before the end of the world | Another colour than the sky: a visible edge |
| 7. Rain, snow, dust | Particles around the camera, not in the whole world | Weaker sun, darker air, wet ground (lower roughness), sound. The drops alone are the smallest part | One object per drop |
| 8. Post-processing | A filter over the finished picture: bloom, colour, dark corners, blur | Last, weak, with a switch in the settings | Covering bad light; slow on phones |

## Code (three.js)

```js
// 3. Texture: the picture of colours, and the picture of bumps
const map = await new THREE.TextureLoader().loadAsync('wall.png');
map.colorSpace = THREE.SRGBColorSpace;
map.wrapS = map.wrapT = THREE.RepeatWrapping; map.repeat.set(4, 4);
const normalMap = await new THREE.TextureLoader().loadAsync('wall-normal.png'); // no color space
// 4. Shading
const wall = new THREE.MeshStandardMaterial({ map, normalMap, roughness: 0.9, metalness: 0 });
// 6. Fog
scene.background = new THREE.Color('#8fa6bd');
scene.fog = new THREE.Fog('#8fa6bd', 15, 60);
// 7. Rain and 8. post-processing: kit/web/look.js
const drops = rain(THREE, { count: 4000 }); scene.add(drops.object);  // each step: drops.update(dt, camera)
renderer.toneMapping = THREE.ACESFilmicToneMapping;
const finish = post(THREE, renderer, { bloom: 0.6 });                 // instead of renderer.render: finish.render(scene, camera)
```

## Unity

`look` finds things drawn pink, missing meshes and scripts, bumps not imported as a normal map, a colour texture without sRGB, Gamma colour space, light without shadows, and metal with nothing to reflect. Leave a kind out with `look:-gamma`. It does not judge the picture: take a shot.

Fog: Lighting window, Environment. Rain: Particle System (box above the camera, stretched billboards) or VFX Graph. Post-processing: a Global Volume with Bloom, Tonemapping, Color Adjustments, Vignette (URP), switched on at the camera. Shading: Lit shader; Shader Graph for your own. Linear colour space.

## Check with game-mcp

`look:hero` in a script, with the name of what the player must see (web only). A **fault** fails the script and is almost surely a mistake. A **note** is a place to look at with your own eyes. Leave out what is meant so: `look:hero,-exposure,-metal`.

| Kind | Fault | Note |
|---|---|---|
| exposure, flat, colours | a fifth burnt out white, or half of it black | very dark or bright, little contrast, strong colours everywhere |
| hero | same colour as the ground around it | told apart by colour alone |
| flicker | two surfaces in the same place | |
| mipmaps, normal, seam | no mipmaps; not a normal map | green upside down, tiles that do not fit |
| albedo, metal, rough | | base colour near black or white, half metal, one roughness for all |
| painted, curve | colours turned into sRGB twice or never | light painted into the base colour; tone mapping twice |
| glitter | | much changes when the camera moves half a pixel |
| stripes, shadow | | striped, coarse, or away from its object |
| blurry, density, detail, layers, memory, materials | above 512 MB of textures | texture too large or small for its place, too many triangles for its size, see-through layers |
| model, floats | bone weights that do not add up | mirrored bones, a line in the light, a gap above the ground |
| file | a `.glb` or `.gltf` that is cut off, lacks a file, or names an image wrongly | |
| licence | | files without a line in `ASSETS.md`: file, from where, licence, date |

For everything the format asks of a model: [glTF Validator](https://github.khronos.org/glTF-Validator/). Take several views: `look` sees only what the camera sees now. Whether it is beautiful, only a person can say. Guide styles: which look; guide realistic: a natural place.

- `inspect`: the line `look:` shows background, fog, tone mapping and passes; one object shows its material and textures.
- `set`: `hero material.roughness 0.4`, `sun intensity 3`. Then `play` with `shot:a`.
- `measure`: pale or wrong textures, fog that hides everything, too many particles or passes.
- 2D has the same stages: shape, colours, sprite sheet, light painted in or as a layer on top (add or multiply), mist and rain as layers, filters last.
