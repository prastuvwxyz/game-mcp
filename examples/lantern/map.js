// A map as data: text you can read, or a file from Tiled. The same data draws the picture, stops the hero, and finds the way.

/**
 *   const map = readMap(['####', '#@T#', '####'], { '#': { tile: 'wall', solid: true }, '@': { object: 'hero' }, T: { object: 'tree', solid: true } }, 'grass');
 * An object stands on the `floor` tile, unless its sign names another `tile`.
 */
export function readMap(rows, signs, floor) {
  const width = rows[0].length, tiles = [], solid = [], objects = [];
  rows.forEach((row, y) => {
    if (row.length !== width) throw new Error(`row ${y} has ${row.length} signs, not ${width}`);
    [...row].forEach((sign, x) => {
      const it = signs[sign];
      if (!it) throw new Error(`no meaning for "${sign}" at ${x},${y}`);
      tiles.push(it.tile ?? floor);
      solid.push(Boolean(it.solid));
      if (it.object) objects.push({ name: it.object, x, y });
    });
  });
  return finish(width, rows.length, tiles, solid, objects);
}

/** From Tiled's JSON export. Tile layers are laid over each other; one called `solid` blocks. Object layers give the objects. */
export function readTiled(file) {
  const { width, height } = file, tiles = Array(width * height).fill(0), solid = Array(width * height).fill(false), turns = Array(width * height).fill(0), objects = [];
  if (file.infinite) throw new Error('turn off Infinite in the map properties, then export again');
  const all = layers => layers.flatMap(layer => (layer.type === 'group' ? all(layer.layers) : [layer]));
  for (const layer of all(file.layers)) {
    if (layer.type === 'tilelayer') {
      if (typeof layer.data === 'string') throw new Error('export with Tile Layer Format: CSV');
      layer.data.forEach((raw, i) => {
        const tile = (raw & 0x1fffffff) >>> 0; // the highest bits say how it is turned
        if (!tile) return;
        if (layer.name === 'solid') solid[i] = true; else [tiles[i], turns[i]] = [tile, raw >>> 29];
      });
    } else if (layer.type === 'objectgroup') {
      for (const { name, type, gid, x, y, height: tall = 0, properties = [] } of layer.objects) {
        objects.push({ name: name || type, x: x / file.tilewidth, y: (gid ? y - tall : y) / file.tileheight, /* a picture is placed by its lower edge */ ...Object.fromEntries(properties.map(p => [p.name, p.value])) });
      }
    }
  }
  return finish(width, height, tiles, solid, objects, turns);
}

function finish(width, height, tiles, solid, objects, turns = []) {
  const inside = (x, y) => x >= 0 && y >= 0 && x < width && y < height;
  return {
    width, height, objects,
    tile: (x, y) => (inside(x, y) ? tiles[y * width + x] : null),
    /** How a tile is turned in Tiled, for `source`. 0: not at all. */
    turn: (x, y) => (inside(x, y) ? turns[y * width + x] ?? 0 : 0),
    /** Outside the map nobody walks. Fits path.js; for move.js use (x, y) => !map.free(x, y). */
    free: (x, y) => inside(x, y) && !solid[y * width + x],
    find: name => objects.filter(o => o.name === name),
  };
}

/** Which neighbours are the same, as a number from 0 to 15 (up 1, right 2, down 4, left 8): picks the right corner or edge picture. */
export function edges(map, x, y) {
  const tile = map.tile(x, y);
  return [[0, -1], [1, 0], [0, 1], [-1, 0]].reduce((sum, [dx, dy], i) => sum + (map.tile(x + dx, y + dy) === tile ? 1 << i : 0), 0);
}

/** Which point of the tile's picture belongs at (x, y) of a turned tile. All from 0 to 1, y down. Use it for the four corners. */
export function source(turn, x, y) {
  if (turn & 4) x = 1 - x;
  if (turn & 2) y = 1 - y;
  return turn & 1 ? [y, x] : [x, y];
}

const AROUND = [[0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [-1, -1]];
/** All eight neighbours as bits: up 1, then clockwise 2, 4 ... 128. A corner counts only when both sides beside it do, which leaves 47 cases. */
function around(map, x, y, beyond) {
  const tile = map.tile(x, y), same = AROUND.map(([dx, dy]) => { const it = map.tile(x + dx, y + dy); return it === null ? beyond : it === tile; });
  return same.reduce((sum, is, i) => sum + (is && (i % 2 === 0 || (same[i - 1] && same[(i + 1) % 8])) ? 1 << i : 0), 0);
}
/** The 47 cases in order: the picture for `CASES[i]` is number i of your tile set. */
export const CASES = [...Array(256).keys()].filter(n => [1, 3, 5, 7].every(i => !(n >> i & 1) || ((n >> (i - 1) & 1) && (n >> ((i + 1) % 8) & 1))));
/** Which of the 47 pictures joins this tile to its neighbours. `beyond`: does the ground go on outside the map? */
export const joined = (map, x, y, beyond = true) => CASES.indexOf(around(map, x, y, beyond));
/**
 * The same without drawing 47 pictures: each quarter is one of five. [upper left, upper right, lower right, lower left], each
 * 'full', 'inner' (only the corner is missing), 'side' (open to the left or right), 'level' (open above or below) or 'outer' (both).
 */
export function quarters(map, x, y, beyond = true) {
  const bits = around(map, x, y, beyond), has = i => bits >> i & 1;
  return [[0, 6, 7], [0, 2, 1], [4, 2, 3], [4, 6, 5]].map(([level, side, corner]) => (has(level) ? (has(side) ? (has(corner) ? 'full' : 'inner') : 'side') : has(side) ? 'level' : 'outer'));
}

/** The map in squares, so far ones need not be drawn or loaded: [{ x, y, width, height }]. */
export function pieces(map, size = 16) {
  const all = [];
  for (let y = 0; y < map.height; y += size) for (let x = 0; x < map.width; x += size) {
    all.push({ x, y, width: Math.min(size, map.width - x), height: Math.min(size, map.height - y) });
  }
  return all;
}
