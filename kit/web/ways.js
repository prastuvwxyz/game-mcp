// The shortest way along a grid of streets, for the navigation and for who follows you. No picture, no three.js.
// `grid`: { pitch, blocks }: street i lies at i * pitch, both ways.

export function way({ pitch, blocks }, from, to) {
  const hold = i => Math.max(0, Math.min(blocks, i)) * pitch, near = v => hold(Math.round(v / pitch)), two = v => [hold(Math.floor(v / pitch)), hold(Math.ceil(v / pitch))];
  /** On which street it is, where there, and the corners at both ends of its block. */
  const on = it => (Math.abs(it.x - near(it.x)) <= Math.abs(it.z - near(it.z)) ? { x: near(it.x), at: [near(it.x), it.z], ends: two(it.z).map(z => [near(it.x), z]) } : { z: near(it.z), at: [it.x, near(it.z)], ends: two(it.x).map(x => [x, near(it.z)]) });
  const far = (a, b) => Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]), a = on(from), b = on(to); let best = null, least = Infinity;
  if ((a.x !== undefined && a.x === b.x) || (a.z !== undefined && a.z === b.z)) return [a.at, b.at];
  for (const p of a.ends) for (const q of b.ends) { const long = far(a.at, p) + far(p, q) + far(q, b.at); if (long < least) { least = long; best = [a.at, p, a.x === undefined ? [p[0], q[1]] : [q[0], p[1]], q, b.at]; } }
  // Straight on from the first street where it can be: turning at once would be one corner more.
  return best.filter((it, i) => !i || far(it, best[i - 1]) > 0.5).filter((it, i, all) => !i || i === all.length - 1 || !((all[i - 1][0] === it[0] && it[0] === all[i + 1][0]) || (all[i - 1][1] === it[1] && it[1] === all[i + 1][1])));
}
