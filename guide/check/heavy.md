# Heavy models and large worlds

`examples/world`: four square kilometres, about 2,000 trees around you, never more than 20 MB of tiles. Key L leaves out the levels of detail: 27 million triangles instead of 0.4, and hardly any difference to see.

## In this order

1. **Measure**: `measure` names the heaviest things, `look` says how large the textures are in memory and which model has too many triangles for its size on the screen, `game-mcp model check hero.glb` reads the file.
2. **Make the files smaller**, before the game.
3. **Levels of detail** for what stands there many times, `kit/web/lod.js`.
4. **Load in tiles** only when the world does not fit: `kit/web/world.js`. A game of one valley does not need it.

## Things that code makes

A model that JavaScript builds costs that time at every start, and on a phone many times more. Keep it once:

```sh
game-mcp model keep my-game until:scene=play --thing hero --file my-game/model/hero.glb
game-mcp model keep my-game until:scene=play --thing room --still --file my-game/model/room.glb   # one mesh for each material
```

- `--thing`: a name in `window.game.things` (guide hook) or in the scene. `--still` is for all that never moves; what turns or walks is kept by itself. Bones and `userData` stay, functions do not.
- `--share 0.25` of the triangles is enough, but no point of the surface moves more than `--error 0.001` units. Thin layers, such as a sleeve over a shirt, show specks when `--error` is larger than their thickness.
- `notes` says what the file does not hold: shaders, and textures other than colour and normal. After loading put your own materials there by `material.name`.
- Look before and after: `game-mcp play my-game ... sheet:hero`. Keep the code that made it, and write the two lines above into a script.

## Files: gltf-transform

Keep the model as it came; make the small one from it each time. `npm install -g @gltf-transform/cli`

```sh
gltf-transform dedup rock.gltf a.glb && gltf-transform weld a.glb b.glb
gltf-transform resize b.glb c.glb --width 1024 --height 1024
gltf-transform webp c.glb d.glb --quality 82
gltf-transform meshopt d.glb rock.web.glb --level high          # loader.setMeshoptDecoder(MeshoptDecoder)
gltf-transform simplify b.glb rock.far.glb --ratio 0.1 --error 0.02
```

Tried with six scanned rocks: 1.93 MB became 0.70 MB with the same 63,000 triangles; the far model has 6,300.

- `simplify` stops at the error or the ratio, whichever comes first: look at the number of triangles afterwards.
- `optimize` does all in one, but joins parts and loses names. For heroes add `--join false --flatten false --simplify false --palette false`.
- **WebP and JPEG are small only on the way.** In memory a 2048 picture takes 22 MB whatever its file. KTX2 stays small there too, about a quarter or less: `gltf-transform etc1s` for colour, `uastc` for normal maps. It needs KTX-Software, and `KTX2Loader` in the game. (Not tried here.)
- Unity: Mesh Compression and Read/Write off in the model's import settings, ASTC for phones, Crunch only for downloads.

## Levels of detail

```js
await MeshoptSimplifier.ready;                                   // three/addons/libs/meshopt_simplifier.module.js
const less = share => [{ geometry: simpler(THREE, MeshoptSimplifier, crown, share), material }];
const trees = lod(THREE, { most: 6000, levels: [
  { parts: [{ geometry: crown, material }], to: 25 }, { parts: less(0.2), to: 60 }, { parts: less(0.03), to: 110 },
  { ...picture(THREE, renderer, [{ geometry: crown, material }]), to: 270 },     // two triangles
] });
scene.add(trees.object);
trees.put('tile 3,4', spots); trees.update(camera.position);     // take('tile 3,4') when it goes
```

- The change must happen where fog, size or movement hides it. See it jump? Move `to` further out, or keep more triangles.
- Triangles on the screen should be larger than about 2 pixels; smaller ones cost much and show nothing.
- Heroes, faces and hands: levels made by hand, or in Blender. Machines spoil them first.
- Unity: LOD Group, or Mesh LOD (Unity 6.2 and later) made at import; Speed Tree and Terrain do their own.

## A world in tiles

```js
const world = new World({ size: 80, near: 3.4, far: 4.4, limit: 20e6, load, free, weigh: tile => tile.bytes });
world.update(hero.x, hero.z, { x: speed.x * 1.5, z: speed.z * 1.5 });   // each step
if (world.has(next.x, next.z)) hero.position.copy(next);                // never walk into nothing
```

- `free` must `dispose()` the geometry, material and textures of the tile. Forgotten: `measure` over a long drive shows geometries or textures that only grow.
- `far` larger than `near`, or a player on a border loads the same tile again and again.
- Fog ends before the last tile: (`near` - 1) × `size` is a good first try.
- One tile takes less than about 4 ms to build. Heavier: a Worker, or files made beforehand.
- What the player changed is saved by tile, not inside the tile's things: those are thrown away.
- Beyond about 5 km numbers get too coarse and things tremble: move the world, not the player, back to 0 now and then.
- `isFull` is true: tiles too heavy or limit too low. Phones: 100 to 200 MB for everything is already a lot.
- Unity: scenes loaded additively, or Addressables, one for each tile; release the handle.

## Check it

```sh
game-mcp play my-game hold:ArrowUp step:3000 "expect:megabytes<=20" "expect:failed=0"
game-mcp measure my-game hold:ArrowUp --steps 1000        # geometries and textures: before and after
```
