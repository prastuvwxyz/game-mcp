// Path finding on a grid. A* for one walker, a flow field for a crowd with one goal.
// `free(x, y)` says whether a cell can be walked on; keep it false outside the map.

/** The cells from start to goal, both included, or null when there is no way. */
export function findPath(free, start, goal, { diagonal = true, limit = 100000 } = {}) {
  if (!free(start.x, start.y) || !free(goal.x, goal.y)) return null;
  const key = (x, y) => `${x},${y}`;
  const guess = (x, y) => distance(Math.abs(goal.x - x), Math.abs(goal.y - y), diagonal);
  const cost = new Map([[key(start.x, start.y), 0]]), from = new Map(), done = new Set();
  const open = new Heap();
  open.push(guess(start.x, start.y), start);
  while (open.size && done.size < limit) {
    const here = open.pop(), id = key(here.x, here.y);
    if (done.has(id)) continue;
    done.add(id);
    if (here.x === goal.x && here.y === goal.y) {
      const path = [here];
      while (from.has(key(path[0].x, path[0].y))) path.unshift(from.get(key(path[0].x, path[0].y)));
      return path;
    }
    for (const next of around(free, here, diagonal)) {
      const nextId = key(next.x, next.y), total = cost.get(id) + next.cost;
      if (total >= (cost.get(nextId) ?? Infinity)) continue;
      cost.set(nextId, total);
      from.set(nextId, here);
      open.push(total + guess(next.x, next.y), { x: next.x, y: next.y });
    }
  }
  return null;
}

/** Drops every cell that can be skipped by walking straight, so walkers do not zigzag. */
export function straighten(free, path) {
  if (path.length < 3) return path;
  const kept = [path[0]];
  for (let i = 1; i < path.length - 1; i++) {
    if (!clear(free, kept.at(-1), path[i + 1])) kept.push(path[i]);
  }
  return [...kept, path.at(-1)];
}

/** True when nothing blocks the straight line between two cells, corners included. */
export function clear(free, a, b) {
  const dx = Math.abs(b.x - a.x), dy = Math.abs(b.y - a.y), sx = Math.sign(b.x - a.x), sy = Math.sign(b.y - a.y);
  let { x, y } = a, side = dx - dy; // above 0 the line leaves the cell sideways, below 0 up or down
  while (x !== b.x || y !== b.y) {
    if (!free(x, y)) return false;
    if (side === 0) {
      // Exactly over a corner: both cells beside it must be free.
      if (!free(x + sx, y) || !free(x, y + sy)) return false;
      x += sx; y += sy; side += 2 * (dx - dy);
    } else if (side > 0) { x += sx; side -= 2 * dy; } else { y += sy; side += 2 * dx; }
  }
  return free(x, y);
}

/**
 * One search from the goal gives every cell its next step: for hundreds of walkers to one place.
 * Returns next(x, y) -> the cell to go to, or null at the goal and where there is no way.
 */
export function flowField(free, goal, { diagonal = true, limit = 100000 } = {}) {
  const key = (x, y) => `${x},${y}`;
  const cost = new Map([[key(goal.x, goal.y), 0]]), towards = new Map(), done = new Set(), open = new Heap();
  open.push(0, goal);
  while (open.size && done.size < limit) {
    const here = open.pop(), id = key(here.x, here.y);
    if (done.has(id)) continue;
    done.add(id);
    for (const next of around(free, here, diagonal)) {
      const nextId = key(next.x, next.y), total = cost.get(id) + next.cost;
      if (total >= (cost.get(nextId) ?? Infinity)) continue;
      cost.set(nextId, total);
      towards.set(nextId, here);
      open.push(total, { x: next.x, y: next.y });
    }
  }
  return (x, y) => towards.get(key(x, y)) ?? null;
}

const distance = (dx, dy, diagonal) => (diagonal ? Math.max(dx, dy) + (Math.SQRT2 - 1) * Math.min(dx, dy) : dx + dy);

function* around(free, { x, y }, diagonal) {
  for (const [dx, dy] of [[1, 0], [0, 1], [-1, 0], [0, -1]]) {
    if (free(x + dx, y + dy)) yield { x: x + dx, y: y + dy, cost: 1 };
  }
  if (!diagonal) return;
  for (const [dx, dy] of [[1, 1], [-1, 1], [-1, -1], [1, -1]]) {
    // Not through the gap between two walls that touch at a corner.
    if (free(x + dx, y + dy) && free(x + dx, y) && free(x, y + dy)) yield { x: x + dx, y: y + dy, cost: Math.SQRT2 };
  }
}

/** Smallest first; equal ones in the order they came, so the same map gives the same path. */
class Heap {
  #items = [];
  #count = 0;
  get size() { return this.#items.length; }
  #before(a, b) { return a.rank - b.rank || a.order - b.order; }
  push(rank, value) {
    const items = this.#items;
    let i = items.push({ rank, order: this.#count++, value }) - 1;
    for (let up; i > 0 && this.#before(items[i], items[up = (i - 1) >> 1]) < 0; i = up) [items[i], items[up]] = [items[up], items[i]];
  }
  pop() {
    const items = this.#items, top = items[0], last = items.pop();
    if (items.length) {
      items[0] = last;
      for (let i = 0; ;) {
        let least = i;
        for (const child of [2 * i + 1, 2 * i + 2]) if (child < items.length && this.#before(items[child], items[least]) < 0) least = child;
        if (least === i) break;
        [items[i], items[least]] = [items[least], items[i]];
        i = least;
      }
    }
    return top.value;
  }
}
