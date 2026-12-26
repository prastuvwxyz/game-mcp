// Can someone of this size walk there? Put in front of page.js, in the same function. Knows three.js objects, not the page.
// The scene is cut into cells, each with the floors and the walls in it; then the shortest ways from the walker.

const any = (set, test) => { for (const it of set) if (test(it)) return true; return false; };

/** For each goal: `points` where the way turns and its `length`, or the `nearest` place and what is missing, `up` and to the `side`. */
function findWays(scene, walker, goals, { radius, height, climb }) {
  const box = o => {
    let whole = null;
    o.traverse(m => {
      if (!m.geometry) return;
      const holder = m.isInstancedMesh || m.isSkinnedMesh ? m : m.geometry;
      if (!holder.boundingBox) holder.computeBoundingBox();
      const one = holder.boundingBox.clone().applyMatrix4(m.matrixWorld);
      whole = whole ? whole.union(one) : one;
    });
    const at = o.getWorldPosition(o.position.clone());
    return whole ?? { min: at, max: at };
  };
  const body = box(walker), start = { x: (body.min.x + body.max.x) / 2, y: body.min.y, z: (body.min.z + body.max.z) / 2 };
  const places = goals.map(goal => ({ goal, box: box(goal) }));
  // The area looked at: around everything, with room to walk around it.
  const all = [body, ...places.map(p => p.box)], edge = (axis, end, pick) => pick(...all.map(b => b[end][axis]));
  let x0 = edge('x', 'min', Math.min), x1 = edge('x', 'max', Math.max), z0 = edge('z', 'min', Math.min), z1 = edge('z', 'max', Math.max);
  const room = Math.max(10, (x1 - x0 + z1 - z0) / 4);
  [x0, x1, z0, z1] = [x0 - room, x1 + room, z0 - room, z1 + room];
  const cell = Math.max(radius, (x1 - x0) / 250, (z1 - z0) / 250), wide = Math.ceil((x1 - x0) / cell) + 1, deep = Math.ceil((z1 - z0) / cell) + 1;
  // Cells are laid so that the walker stands in the middle of one.
  x0 = start.x - Math.round((start.x - x0) / cell) * cell;
  z0 = start.z - Math.round((start.z - z0) / cell) * cell;
  const floors = Array.from({ length: wide * deep }, () => []), solid = Array.from({ length: wide * deep }, () => new Set());
  const apart = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
  const mark = v => {
    const i = Math.round((v[0] - x0) / cell), k = Math.round((v[2] - z0) / cell);
    if (i >= 0 && k >= 0 && i < wide && k < deep) solid[i + wide * k].add(v[1]);
  };

  const own = new Set();
  for (const o of [walker, ...goals]) o.traverse(it => own.add(it));
  function triangle(a, b, c) {
    const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], size = Math.hypot(...n);
    if (size < 1e-12) return;
    if (Math.abs(n[1]) / size >= 0.7) { // flatter than 45 degrees: a floor, seen from above
      const i0 = Math.max(0, Math.ceil((Math.min(a[0], b[0], c[0]) - x0) / cell)), i1 = Math.min(wide - 1, Math.floor((Math.max(a[0], b[0], c[0]) - x0) / cell));
      const k0 = Math.max(0, Math.ceil((Math.min(a[2], b[2], c[2]) - z0) / cell)), k1 = Math.min(deep - 1, Math.floor((Math.max(a[2], b[2], c[2]) - z0) / cell));
      for (let k = k0; k <= k1; k++) for (let i = i0; i <= i1; i++) {
        const x = x0 + i * cell - a[0], z = z0 + k * cell - a[2], area = u[0] * v[2] - u[2] * v[0];
        const p = (x * v[2] - z * v[0]) / area, q = (z * u[0] - x * u[2]) / area;
        if (p >= -1e-9 && q >= -1e-9 && p + q <= 1 + 1e-9) floors[i + wide * k].push(a[1] + p * u[1] + q * v[1]);
      }
    } else wall([a, b, c]);
  }
  /** Marks every cell a wall passes, also when it is thinner than a cell: cut in half until small, and what is outside the area is left out. */
  const fine = Math.max(cell / 8, Math.min(cell / 2, (height - climb) / 2));
  function wall(whole) {
    const todo = [whole];
    while (todo.length) {
      const [a, b, c] = todo.pop();
      if (Math.max(a[0], b[0], c[0]) < x0 - cell || Math.min(a[0], b[0], c[0]) > x0 + wide * cell || Math.max(a[2], b[2], c[2]) < z0 - cell || Math.min(a[2], b[2], c[2]) > z0 + deep * cell) continue;
      const ab = apart(a, b), bc = apart(b, c), ca = apart(c, a), longest = Math.max(ab, bc, ca);
      if (longest <= fine) { mark(a); mark(b); mark(c); continue; }
      const [p, q, r] = longest === ab ? [a, b, c] : longest === bc ? [b, c, a] : [c, a, b];
      const half = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (p[2] + q[2]) / 2];
      todo.push([p, half, r], [half, q, r]);
    }
  }
  scene.traverse(m => {
    const p = m.geometry?.attributes?.position;
    // Someone who walks is not a wall.
    if (!m.isMesh || m.isSkinnedMesh || own.has(m) || !p) return;
    for (let up = m; up; up = up.parent) if (!up.visible) return;
    const index = m.geometry.index, count = index?.count ?? p.count, one = m.matrixWorld.clone();
    for (let copy = 0; copy < (m.isInstancedMesh ? m.count : 1); copy++) {
      if (m.isInstancedMesh) { m.getMatrixAt(copy, one); one.premultiply(m.matrixWorld); }
      const e = one.elements, corner = i => {
        const v = index ? index.getX(i) : i, x = p.getX(v), y = p.getY(v), z = p.getZ(v);
        return [e[0] * x + e[4] * y + e[8] * z + e[12], e[1] * x + e[5] * y + e[9] * z + e[13], e[2] * x + e[6] * y + e[10] * z + e[14]];
      };
      for (let i = 0; i + 2 < count; i += 3) triangle(corner(i), corner(i + 1), corner(i + 2));
    }
  });

  const ring = Math.ceil(radius / cell - 0.51), reach = [];
  for (let k = -ring; k <= ring; k++) for (let i = -ring; i <= ring; i++) if (Math.hypot(i, k) * cell <= radius + cell * 0.25) reach.push([i, k]);
  /** Is there room to stand at this height, for the whole body? */
  const fits = (i, k, y) => reach.every(([di, dk]) => {
    const x = i + di, z = k + dk;
    if (x < 0 || z < 0 || x >= wide || z >= deep) return true;
    const hits = h => h > y + climb + 0.01 && h < y + height;
    return !any(solid[x + wide * z], hits) && !floors[x + wide * z].some(hits);
  });
  const nodes = new Map(), idOf = (i, k, y) => `${i},${k},${Math.round(y * 20)}`;
  const si = Math.round((start.x - x0) / cell), sk = Math.round((start.z - z0) / cell);
  const under = floors[si + wide * sk].filter(y => y <= start.y + climb + 0.1 && y >= start.y - height).sort((a, b) => b - a)[0];
  if (under === undefined) throw new Error('the walker does not stand on anything');
  // Shortest first, in buckets by length: enough order for a search that visits everything.
  const buckets = [], put = (cost, id) => { (buckets[Math.floor(cost / cell * 2)] ??= []).push(id); };
  nodes.set(idOf(si, sk, under), { i: si, k: sk, y: under, cost: 0, from: null });
  put(0, idOf(si, sk, under));
  for (let b = 0; b < buckets.length; b++) for (const id of buckets[b] ?? []) {
    const here = nodes.get(id);
    if (here.done) continue;
    here.done = true;
    for (let dk = -1; dk <= 1; dk++) for (let di = -1; di <= 1; di++) {
      const i = here.i + di, k = here.k + dk;
      if ((!di && !dk) || i < 0 || k < 0 || i >= wide || k >= deep) continue;
      const long = cell * Math.hypot(di, dk);
      for (const y of floors[i + wide * k]) {
        if (Math.abs(y - here.y) > Math.max(climb, long) + 0.01) continue;
        if (Math.abs(y - here.y) > climb + 0.01) { // a slope is fine, a ledge between two large cells is not
          const low = Math.min(y, here.y) + climb, high = Math.max(y, here.y) + 0.01, ledge = h => h > low && h <= high;
          if (any(solid[i + wide * k], ledge) || any(solid[here.i + wide * here.k], ledge)) continue;
        }
        const nextId = idOf(i, k, y), cost = here.cost + Math.hypot(long, y - here.y);
        if ((nodes.get(nextId)?.cost ?? Infinity) <= cost) continue;
        if (!fits(i, k, y) || (di && dk && !(fits(i, here.k, here.y) && fits(here.i, k, here.y)))) continue;
        nodes.set(nextId, { i, k, y, cost, from: id });
        put(cost, nextId);
      }
    }
  }
  const visited = [...nodes.values()], spot = n => ({ x: x0 + n.i * cell, y: n.y, z: z0 + n.k * cell });
  const least = (list, by) => list.reduce((best, n) => (best && by(best) <= by(n) ? best : n), null);
  const ways = places.map(({ goal, box: b }) => {
    const side = n => Math.hypot(Math.max(0, b.min.x - (x0 + n.i * cell), x0 + n.i * cell - b.max.x), Math.max(0, b.min.z - (z0 + n.k * cell), z0 + n.k * cell - b.max.z));
    const up = n => Math.max(0, b.min.y - n.y - height, n.y - b.max.y - climb);
    const end = least(visited.filter(n => side(n) <= radius + cell && up(n) === 0), n => n.cost);
    if (!end) {
      const n = least(visited, it => side(it) + up(it));
      return { goal, nearest: spot(n), up: up(n), side: side(n) };
    }
    const way = [];
    for (let n = end; n; n = nodes.get(n.from)) way.push(n);
    way.reverse();
    const turns = way.filter((n, i) => !i || i === way.length - 1 || n.i - way[i - 1].i !== way[i + 1].i - n.i || n.k - way[i - 1].k !== way[i + 1].k - n.k);
    return { goal, length: end.cost, points: turns.map(spot) };
  });
  return { cell, ways };
}

