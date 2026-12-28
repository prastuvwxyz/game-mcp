// Where a blow lands: a burst of fire or a splash of water, in the air or on the ground, drawn anew for every picture of the screen.

import { FLAME, WAVE } from './blade-paint.js';
import { BURST } from './burst-paint.js';
import { SPLASH } from './splash-paint.js';
import { painter, dice, DROP, drop } from './painter.js';

/** Seconds until it is gone. */
export const LASTS = 0.62;
/** What the canvas shows around the place of the blow, in sizes: left and right, above, below. */
const SIDE = 1.5, ABOVE = 1.75, BELOW = 1.6;

/**
 * One is enough for all blows of a kind. `size`: how far it reaches, in pixels: the length of the blade is a good one.
 *   const burst = hitLight({ size: 300, kind: 'fire' });
 *   if (burst.draw(seconds since the blow, { seed, low: true })) context.drawImage(burst.canvas, x - burst.foot[0], y - burst.foot[1]);  // in front of the figures
 * `low`: it stands on the ground at x, y. `way`: the direction of the blow, [x, y] with y downwards: more flies there.
 * Like `bladeLight` it needs a WebGL context of its own.
 */
export function hitLight({ size, kind = 'fire', colours = kind === 'water' ? WAVE : FLAME }) {
  const water = kind === 'water', canvas = document.createElement('canvas'), wide = canvas.width = Math.ceil(size * SIDE * 2), tall = canvas.height = Math.ceil(size * (ABOVE + BELOW)), foot = [wide / 2, size * ABOVE];
  const { gl, build, use, show, dispose } = painter(canvas, colours), land = build(water ? SPLASH : BURST), drops = build(DROP);
  const field = [[0, 0], [1, 0], [0, 1], [1, 0], [1, 1], [0, 1]].flatMap(([a, b]) => [a * wide, b * tall, (a * wide - foot[0]) / size, (foot[1] - b * tall) / size, 0]);

  function flying(age, seed, low, way) {
    const values = [], count = water ? 44 : 40;
    for (let i = 0; i < count; i++) {
      const own = n => dice(seed * 733 + i * 37 + n), life = 0.25 + own(1) * 0.35, share = age / life;
      if (share >= 1) continue;
      const turn = low ? Math.PI * (0.06 + 0.88 * own(2)) : Math.PI * 2 * own(2), pace = size * (0.9 + own(3) * 2.2), fall = size * (water ? 5.5 : 1.6);
      const go = [Math.cos(turn) * pace + way[0] * size * 1.2, -Math.sin(turn) * pace * (low ? 1.15 : 1) + way[1] * size * 1.2], x = foot[0] + go[0] * age, y = foot[1] + go[1] * age + fall * age * age / 2;
      const room = Math.min(1, Math.max(0, Math.min(x, y, wide - x, tall - y) / size * 6 - 1.4));
      if (!room || low && y > foot[1] + size * 0.12 || Math.hypot(x - foot[0], y - foot[1]) < size * 0.42) continue; // first it is inside the flash
      const now = [go[0], go[1] + fall * age], thick = size * (water ? 0.014 + own(4) ** 3 * 0.045 : 0.009 + own(4) ** 3 * 0.024) * (1 - share ** 3) * room, speed = Math.hypot(...now) / size;
      drop(values, x, y, now, thick, thick * (water ? 1.3 + speed * 0.5 : 2 + speed * 1.5), 1 - share);
    }
    return values;
  }

  return {
    canvas, foot,
    /** False when it is over: there is nothing to copy. */
    draw(age, { seed = 1, low = false, way = [0, 0] } = {}) {
      if (age < 0 || age >= LASTS) return false;
      gl.clear(gl.COLOR_BUFFER_BIT);
      use(land, { age, seed: dice(seed) * 40, low: low ? 1 : 0 }); show(field);
      use(drops, { water: water ? 1 : 0 }); show(flying(age, seed, low, way));
      return true;
    },
    dispose,
  };
}
