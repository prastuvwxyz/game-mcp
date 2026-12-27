# Terrain

Two ways: let `game-mcp terrain` make a stylised one from a recipe, or write your own `height(x, z)` (from "Heights" on; textured and realistic: `kit/web/ground.js`).

## Make one from a recipe

`game-mcp terrain island.json my-game/island` writes tiles as .glb, in the colours of `game-mcp model make`, and the ground as numbers. Open `preview.png`: from above (front is below), then three sides. To copy from: `island.json`, `canyon.json` in `examples/terrains/`.

```json
{ "size": 256, "seed": 4, "water": 0, "island": 45,
  "hills": { "size": 110, "height": 16 },
  "steps": { "height": 5, "open": 0.3 },
  "mounds": [{ "at": [-45, -50], "radius": 60, "height": 18 }],
  "flats": [{ "name": "village", "at": [-10, 45], "radius": 15 }, { "name": "tower", "at": [-45, -50], "radius": 10 }],
  "paths": [{ "through": [[-10, 45], [-40, 20], [-45, -50]], "width": 4 }] }
```

| Field | What it does |
|---|---|
| `size`, `tile`, `cell` | metres on a side: all, one tile (64), between two corners of the ground (2). 0, 0 is the middle |
| `hills` | `size` from one hill to the next, and `height` |
| `steps` | level ground with cliffs between. `open`: how much of the rims is a slope to walk up |
| `mounds` | a hill, or with `height` below 0 a hole or lake |
| `flats` | level places with a name: start, village, arena |
| `paths` | through these places; a ramp where there is a cliff. At least one `cell` wide |
| `water`, `island`, `snow` | the height of the water, how wide the shore of an island is, where snow begins |
| `colours`, `flat` | grass, cliff, sand, path, snow, shallow, deep; facets everywhere |

Begin with the places a player goes to and the paths between them, then hills. The finding `nobody can walk from start to tower` (exit code 3) needs a path or a larger `open`. A path may begin on one listed before it.

In the game, with `kit/web/terrain.js`, `kit/web/world.js` and three.js:

```js
const land = await loadTerrain('./island');
const world = new World({ size: land.tile, near: 3, load, free, weigh: it => it?.bytes ?? 0, limit: 20e6 });
async function load(x, z) {
  const name = land.name(x, z);
  if (!name) return null;
  const { scene: tile } = await loader.loadAsync(`./island/${name}.glb`); // `${name}.far.glb`: a quarter of the triangles
  tile.position.set(x * land.tile, 0, z * land.tile);
  scene.add(tile);
  return { tile, bytes: land.tiles[name].bytes };
}
function free(it) { if (it) { scene.remove(it.tile); it.tile.traverse(o => { o.geometry?.dispose(); o.material?.dispose(); }); } }
hero.y = land.height(hero.x, hero.z);              // null beside the terrain
if (!land.free(next.x, next.z)) stop();            // a cliff or deep water
const trees = land.scatter({ count: 200, apart: 5, random }); // draw them with InstancedMesh or kit/web/lod.js
```

`land.at(x, z).kind` (grass, cliff, sand, path, snow) picks the sound of steps and the dust. The water ends with the last tile: lay a large plane in the colour `deep` a little below it, or hide the end in fog.

## Heights

- One function `height(x, z)`, from noise with a seed or from an image. Mesh, collision, trees and enemies all ask it. Two sources drift apart, and feet sink in.
- Add noise in layers: large hills, half the size at half the height, and so on, four or five times. Flatten where the game happens: arenas, roads, spawn points.
- Limit steepness: what is steeper than the hero can climb is a wall. Say so with colour (rock, not grass).

## Drawing (web)

- One big mesh is drawn whole even when one corner is seen. Split into tiles, 32 to 64 quads on a side, each a mesh, so tiles outside the view cost nothing.
- Far tiles with half or a quarter of the quads; hide cracks between them with a short skirt hanging down at the edges.
- Compute normals from `height`, not per tile, or the seams show.
- Grass, trees and rocks: InstancedMesh, one per tile. Fade them out by distance; fog hides the end of the world.
- When walking, reuse tiles instead of making new ones. `measure` while walking: geometries must not grow.

## Drawing (Unity)

- Terrain settings (docs.unity.com, Other Settings): Pixel Error, higher is cheaper and less exact, 5 to 10 is common; Draw Instanced on; Base Map, Detail and Tree Distance as short as looks right.
- Several terrains side by side, set as neighbours, for a large world. Load them as you go.
- Physics needs a Terrain Collider.

## Check

- `inspect` a character or tree: `ground: stands on`, `floats 0.4 above`, `sunk 0.2 into`. In Unity the ground needs a collider.
- `sweep` a walk over many seeds: does the hero ever fall below the world? `expect:hero.y>-1`
- `shot` from the player's eyes, not from above. That is where bumps, seams and empty horizons show.
