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
  const { width, height } = file, tiles = Array(width * height).fill(0), solid = Array(width * height).fill(false), objects = [];
  if (file.infinite) throw new Error('turn off Infinite in the map properties, then export again');
  const all = layers => layers.flatMap(layer => (layer.type === 'group' ? all(layer.layers) : [layer]));
  for (const layer of all(file.layers)) {
    if (layer.type === 'tilelayer') {
      if (typeof layer.data === 'string') throw new Error('export with Tile Layer Format: CSV');
      layer.data.forEach((raw, i) => {
        const tile = (raw & 0x1fffffff) >>> 0; // the highest bits say how it is turned
        if (!tile) return;
        if (layer.name === 'solid') solid[i] = true; else tiles[i] = tile;
      });
    } else if (layer.type === 'objectgroup') {
      for (const { name, type, gid, x, y, height: tall = 0, properties = [] } of layer.objects) {
        objects.push({ name: name || type, x: x / file.tilewidth, y: (gid ? y - tall : y) / file.tileheight, /* a picture is placed by its lower edge */ ...Object.fromEntries(properties.map(p => [p.name, p.value])) });
      }
    }
  }
  return finish(width, height, tiles, solid, objects);
}

function finish(width, height, tiles, solid, objects) {
  const inside = (x, y) => x >= 0 && y >= 0 && x < width && y < height;
  return {
    width, height, objects,
    tile: (x, y) => (inside(x, y) ? tiles[y * width + x] : null),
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

/** The map in squares, so far ones need not be drawn or loaded: [{ x, y, width, height }]. */
export function pieces(map, size = 16) {
  const all = [];
  for (let y = 0; y < map.height; y += size) for (let x = 0; x < map.width; x += size) {
    all.push({ x, y, width: Math.min(size, map.width - x), height: Math.min(size, map.height - y) });
  }
  return all;
}
