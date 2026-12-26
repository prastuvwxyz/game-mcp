// The ground that `game-mcp terrain` made: how high it is and what it is, on the same triangles that are drawn. Knows no engine.

/** `const terrain = await loadTerrain('./island')` */
export async function loadTerrain(folder) {
  const get = async name => { const answer = await fetch(new URL(`${folder.replace(/\/$/, '')}/${name}`, document.baseURI)); if (!answer.ok) throw new Error(`${answer.url}: ${answer.status}`); return answer; };
  const [data, bytes] = await Promise.all([get('terrain.json').then(it => it.json()), get('terrain.bin').then(it => it.arrayBuffer())]);
  return new Terrain(data, bytes);
}

export class Terrain {
  #heights; #moved; #kinds; #cells;

  constructor(data, bytes) {
    /** `size`, `tile`, `cell`, `low`, `high`, `water`, `flats` with `name`, `at` and `radius`, and `tiles` with their bytes. */
    Object.assign(this, data);
    this.#cells = Math.round(data.size / data.cell);
    const points = (this.#cells + 1) ** 2;
    if (bytes.byteLength !== points * 4 + this.#cells ** 2) throw new Error('terrain.bin does not belong to terrain.json');
    this.#heights = new Uint16Array(bytes, 0, points);
    this.#moved = new Int8Array(bytes, points * 2, points * 2);
    this.#kinds = new Uint8Array(bytes, points * 4);
  }

  /** `{ height, kind, up }`: kind is grass, cliff, sand, path or snow; up is 1 on level ground and 0.7 at 45 degrees. Null beside the terrain. */
  at(x, z) {
    const cells = this.#cells, cell = n => Math.floor((n + this.size / 2) / this.cell), i = cell(x), j = cell(z);
    // Corners stand a little beside their places, so the triangle may belong to the next cell. Its own is tried first.
    for (let k = 0; k < 9; k++) {
      const n = (k + 4) % 9, cx = i + n % 3 - 1, cz = j + Math.floor(n / 3) - 1;
      if (cx < 0 || cz < 0 || cx >= cells || cz >= cells) continue;
      const found = this.#inCell(cx, cz, x, z);
      if (found) return found;
    }
    return null;
  }

  height(x, z) { return this.at(x, z)?.height ?? null; }

  /** Can somebody stand here: not too steep, and not in water deeper than `wade`. */
  free(x, z, { up = 0.7, wade = 0.6 } = {}) {
    const it = this.at(x, z);
    return Boolean(it) && it.up >= up && (this.water === null || it.height > this.water - wade);
  }

  /** What a tile is called: `${name}.glb`, and `${name}.far.glb` with a quarter of the triangles. Put it at `x * tile, 0, z * tile`. Null beside the terrain. */
  name(x, z) { return `${x}_${z}` in this.tiles ? `${x}_${z}` : null; }

  /** Places for trees, stones or enemies, always the same: `random` gives 0 to 1. `where(it, x, z)` says yes or no. */
  scatter({ count, random, where = it => it.kind === 'grass' && it.up > 0.9, apart = 0, edge = 2 }) {
    const places = [], wide = this.size - edge * 2, near = new Map(), key = (a, b) => `${a},${b}`;
    const square = n => Math.floor(n / (apart || 1));
    for (let tries = count * 12; tries > 0 && places.length < count; tries--) {
      const x = (random() - 0.5) * wide, z = (random() - 0.5) * wide, it = this.at(x, z);
      if (!it || (this.water !== null && it.height < this.water) || !where(it, x, z)) continue;
      if (apart) {
        const a = square(x), b = square(z);
        let isFree = true;
        for (let i = -1; i <= 1; i++) for (let j = -1; j <= 1; j++) for (const p of near.get(key(a + i, b + j)) ?? []) if (Math.hypot(p.x - x, p.z - z) < apart) isFree = false;
        if (!isFree) continue;
        near.set(key(a, b), [...near.get(key(a, b)) ?? [], { x, z }]);
      }
      places.push({ x, y: it.height, z, turn: random() * Math.PI * 2 });
    }
    return places;
  }

  #point(i) {
    const row = this.#cells + 1, slid = k => this.#moved[i * 2 + k] / 127 * this.cell / 4;
    return { x: i % row * this.cell - this.size / 2 + slid(0), y: this.low + this.#heights[i] / 65535 * (this.high - this.low), z: Math.floor(i / row) * this.cell - this.size / 2 + slid(1) };
  }

  #inCell(cx, cz, x, z) {
    const row = this.#cells + 1, a = cz * row + cx, b = a + 1, c = a + row, d = c + 1, what = this.#kinds[cz * this.#cells + cx];
    const halves = what & 64 ? [[a, c, d], [a, d, b]] : [[a, c, b], [b, c, d]];
    for (let half = 0; half < 2; half++) {
      const [p, q, r] = halves[half].map(i => this.#point(i));
      const area = (s, t) => (s.x - x) * (t.z - z) - (s.z - z) * (t.x - x);
      const parts = [area(q, r), area(r, p), area(p, q)], all = parts[0] + parts[1] + parts[2];
      if (parts.some(n => n / all < -1e-6)) continue;
      const height = (parts[0] * p.y + parts[1] * q.y + parts[2] * r.y) / all;
      const u = [q.x - p.x, q.y - p.y, q.z - p.z], v = [r.x - p.x, r.y - p.y, r.z - p.z];
      const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
      return { height, up: n[1] / Math.hypot(...n), kind: this.kinds[what >> half * 3 & 7] };
    }
    return null;
  }
}
