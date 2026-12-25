// Worlds, loot and chance from a seed: the same seed, the same game.

/** Numbers from 0 to 1. Use one for the rules and another for effects, or a new spark changes the loot. */
export function random(seed) {
  let a = seed >>> 0;
  const next = () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  next.whole = (low, high) => low + Math.floor(next() * (high - low + 1));
  next.pick = list => list[Math.floor(next() * list.length)];
  next.shuffle = list => {
    const mixed = [...list];
    for (let i = mixed.length - 1; i > 0; i--) { const j = next.whole(0, i); [mixed[i], mixed[j]] = [mixed[j], mixed[i]]; }
    return mixed;
  };
  return next;
}

/** One of [{ weight, ... }], the heavy ones more often. */
export function loot(table, rng) {
  let at = rng() * table.reduce((sum, item) => sum + item.weight, 0);
  return table.find(item => (at -= item.weight) < 0) ?? table.at(-1);
}

/** A chance that grows with every miss and is certain at `sure` tries, so nobody is unlucky forever. */
export function fairChance(chance, sure) {
  let misses = 0;
  return rng => {
    misses++;
    const won = misses >= sure || rng() < chance;
    if (won) misses = 0;
    return won;
  };
}

/** Smooth hills from -1 to 1 for any x, y. `rounds` adds ever smaller detail. */
export function hills(seed, { size = 20, rounds = 4 } = {}) {
  const corner = (x, y) => {
    let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(seed | 0, 1274126177);
    h = Math.imul(h ^ (h >>> 13), 1274126177);
    return ((h ^ (h >>> 16)) >>> 0) / 2147483648 - 1;
  };
  const smooth = t => t * t * t * (t * (t * 6 - 15) + 10), mix = (a, b, t) => a + (b - a) * t;
  const one = (x, y) => {
    const cx = Math.floor(x), cy = Math.floor(y), tx = smooth(x - cx), ty = smooth(y - cy);
    return mix(mix(corner(cx, cy), corner(cx + 1, cy), tx), mix(corner(cx, cy + 1), corner(cx + 1, cy + 1), tx), ty);
  };
  return (x, y) => {
    let sum = 0, all = 0;
    for (let i = 0, part = 1, fine = 1 / size; i < rounds; i++, part /= 2, fine *= 2) { sum += part * one(x * fine + i * 17, y * fine); all += part; }
    return sum / all;
  };
}

/** Rooms joined by corridors. Every room can be reached, because each is joined to the one before. */
export function dungeon(rng, { width = 48, height = 32, rooms = 9, smallest = 4, largest = 9 } = {}) {
  if (largest > Math.min(width, height) - 2) throw new Error('the largest room does not fit in the map');
  const floor = new Set(), made = [], dig = (x, y) => floor.add(`${x},${y}`);
  for (let tries = 0; made.length < rooms && tries < rooms * 40; tries++) {
    const w = rng.whole(smallest, largest), h = rng.whole(smallest, largest);
    const room = { x: rng.whole(1, width - w - 1), y: rng.whole(1, height - h - 1), w, h };
    if (made.some(r => room.x <= r.x + r.w && r.x <= room.x + w && room.y <= r.y + r.h && r.y <= room.y + h)) continue;
    for (let x = 0; x < w; x++) for (let y = 0; y < h; y++) dig(room.x + x, room.y + y);
    room.middle = { x: room.x + (w >> 1), y: room.y + (h >> 1) };
    const last = made.at(-1);
    if (last) {
      const a = last.middle, b = room.middle, sideFirst = rng() < 0.5;
      for (let x = Math.min(a.x, b.x); x <= Math.max(a.x, b.x); x++) dig(x, sideFirst ? a.y : b.y);
      for (let y = Math.min(a.y, b.y); y <= Math.max(a.y, b.y); y++) dig(sideFirst ? b.x : a.x, y);
    }
    made.push(room);
  }
  return { width, height, rooms: made, free: (x, y) => floor.has(`${x},${y}`) };
}
