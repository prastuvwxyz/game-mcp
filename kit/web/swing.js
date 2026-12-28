// The way of a blade in a blow, from a figure of `puppet.js`: for `blade.js`, or for a light of your own.

/** Seconds until the last of it is gone. */
export const REST = 0.36;
const STEPS = 72;

/** The part of a move in which the blade is fast, in seconds: from, to. Null without a blow. */
export function blowOf(hero, name) {
  const move = hero.moves[name], cuts = hero.blows ??= {};
  if (name in cuts) return cuts[name];
  if (!move.lands || !hero.blade()) return cuts[name] = null;
  const steps = Math.ceil(move.seconds * 120), tips = Array.from({ length: steps + 1 }, (_, i) => { hero.places(i / steps * move.seconds, name); return hero.blade()[1]; });
  const pace = tips.map((p, i) => i ? Math.hypot(p[0] - tips[i - 1][0], p[1] - tips[i - 1][1]) : 0), lands = Math.round(move.lands * steps);
  // Close to the blow: drawing back can be as fast.
  const early = Math.max(0, lands - 18), near = pace.slice(early, lands + 9), most = Math.max(...near);
  let from = early + near.indexOf(most), to = from;
  while (from > 0 && pace[from - 1] > most * 0.2) from--;
  while (to < steps && pace[to + 1] > most * 0.1) to++;
  return cuts[name] = [from, to].map(n => n / steps * move.seconds);
}

/**
 * The way of the blade up to `seconds` of a move, in pixels of `hero.canvas`: `dots` of hand and tip, oldest first; `age` is how long the swing is over.
 * Null before the blow, and `REST` seconds after it; until then it may be asked although the figure does something else already.
 * `ground`: it runs along it and not through it; Infinity in the air. Ask before `hero.draw`: it asks the figure for earlier moments.
 */
export function swingOf(hero, name, seconds, { ground = hero.foot[1] } = {}) {
  const cut = blowOf(hero, name);
  if (!cut || seconds <= cut[0] + 0.01 || seconds > cut[1] + REST) return null;
  const to = Math.min(seconds, cut[1]);
  const dots = Array.from({ length: STEPS + 1 }, (_, i) => { hero.places(cut[0] + (to - cut[0]) * i / STEPS, name); return hero.blade().map(([x, y]) => [x, Math.min(y, ground)]); });
  return { dots, age: Math.max(0, seconds - cut[1]), whole: (to - cut[0]) / (cut[1] - cut[0]) };
}

/** All that the blows of a figure can reach, and `reach` blades around it: left, top, right, bottom in pixels of `hero.canvas`. */
export function boxOf(hero, reach) {
  const box = [Infinity, Infinity, -Infinity, -Infinity];
  for (const name in hero.moves) {
    const cut = blowOf(hero, name);
    for (let i = 0; cut && i <= 24; i++) {
      hero.places(cut[0] + (cut[1] - cut[0]) * i / 24, name);
      const [hand, tip] = hero.blade(), far = Math.hypot(tip[0] - hand[0], tip[1] - hand[1]) * reach;
      for (const [x, y] of [hand, tip]) { box[0] = Math.min(box[0], x - far); box[1] = Math.min(box[1], y - far); box[2] = Math.max(box[2], x + far); box[3] = Math.max(box[3], y + far); }
    }
  }
  if (box[0] === Infinity) throw new Error('No move of this figure has a blow with a weapon.');
  return [Math.floor(box[0]), Math.floor(box[1]), Math.ceil(box[2]), Math.ceil(box[3])];
}
