# Terrain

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
