# Scenes and maps, 2D and 3D

A **scene** is everything in one place at one time: map, things, lights, camera, sounds. A game is a few scenes: title, village, fight, end. A **map** is the ground plan inside it: where the floor, the walls and the things are.

## 2D or 3D?

| | 2D | 3D |
|---|---|---|
| Position | x, y | x, y, z |
| A thing is | a sprite: pictures in a row | a model with textures and a skeleton |
| The map is | tiles in layers | blocks, a terrain, or modelled parts |
| The camera | slides and zooms | has a place, a direction, an angle of view |
| Light | mostly painted | computed |
| Work for one figure | hours | days |
| Tools | Tiled or LDtk for maps, Aseprite for sprites | Blender for models, Unity or code for scenes |

2D rules with a 3D picture are often the best start: the map is flat data, only the drawing has height. `examples/village` draws one map both ways (key V). In between lies 2.5D: guide 2.5d.

## The map is data

Keep it apart from the drawing. Then the same map draws the picture, stops the hero, and finds the way (kit/web/map.js):

```js
const map = readMap([
  '########',
  '#@..T..#',
  '#..~~.C#',
  '########',
], { '#': { tile: 'wall', solid: true }, '~': { tile: 'water', solid: true }, '.': {}, T: { object: 'tree', solid: true }, C: { object: 'chest' }, '@': { object: 'hero' } }, 'grass');
findPath(map.free, map.find('hero')[0], map.find('chest')[0]);   // kit/web/path.js
```

For large maps draw in Tiled, export JSON, and use `readTiled`. Layers: ground, decoration, `solid`, objects.

**Tiles that join.** Grass beside water needs edges and corners. `edges(map, x, y)` gives 16 cases, enough for paths and pipes. For ground with inner corners `joined(map, x, y)` gives one of 47, in the order of `CASES`. Without 47 pictures: draw five quarter tiles and ask `quarters(map, x, y)` which goes where.

**Turned tiles.** Tiled can flip and turn a tile. `source(map.turn(x, y), u, v)` says which point of the picture belongs at each corner; without it they are drawn unturned.

## Step by step

1. **On paper.** Where does the player start, where do they want to go, what is in the way? One loop, one landmark that is seen from afar, one secret.
2. **Text map or grey boxes.** Walk it. Too long, too empty, lost? Change it now, it costs a minute.
3. **Sizes.** Hero 1.8 high, door 2.2, corridor at least 2 wide, a step 0.3. For 2D: one tile is 16 or 32 px, the hero one or two tiles.
4. **Things.** Place enemies, chests, lamps as objects in the map, not in code. Each kind has one model or sprite and one piece of code (Unity: a prefab).
5. **Can it be done?** `path` from the hero to every chest and door. For a map made by code: `sweep` over many seeds.
6. **Replace the boxes** by real tiles or models, one kind at a time. Collision stays simple boxes.
7. **Look**, in the order of guide look: colours, textures, light, fog.
8. **Lead the eye.** Light and bright colours where to go, dark where not. A path, a lamp, a sound.
9. **Many things.** Same tiles in one InstancedMesh or tilemap. Large maps in pieces (`pieces`), only the near ones drawn.
10. **Changing scenes.** Fade out, remove the old scene and free its memory, load, fade in. Keep hp and inventory outside the scene. `measure` before and after going there and back: nothing may have grown.

## Unity

Scene file = one scene; prefab = one kind of thing; Tilemap with Rule Tiles for 2D; ProBuilder for grey boxes; Terrain for land; Addressables or additive scenes for large worlds; Cinemachine for the camera.

## Who does what

Building: you, an editor, or an agent that writes the map text and the code. game-mcp opens the result, walks it, looks at it, and says what is wrong.
