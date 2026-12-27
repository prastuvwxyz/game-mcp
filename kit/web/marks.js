// What is drawn over the figures for a moment, flat and with an outline, on any 2D canvas. How much of it a blow gets: kit/web/impact.js.

const out = t => 1 - (1 - t) ** 3, dice = n => { const s = Math.sin(n * 127.1) * 43758.5453; return s - Math.floor(s); };

/** The pictures of an effect change 13 times a second, while the figures move at full speed. Smooth effects look made by a machine. */
export const HAND = 13;

const LIVES = { ring: 0.3, cut: 0.24, focus: 0.24, streaks: 0.3, feet: 0.24, puff: 0.42, hoop: 0.36, ripple: 0.6, roar: 0.46, stone: 0.75, glint: 0.32 };

/**
 * All that is drawn over the figures for a moment: flat, in one colour with an outline. Nothing fades; it becomes thin or small, and is
 * gone. `add` when it happens, `step` with the time that really passes, `draw` last.
 */
export class Marks {
  all = []; #count = 0;
  /** `kind`: ring, cut (the blade through the body), focus (from the edge of the screen to a heavy blow), streaks (behind a dash), feet (a landing), puff (three clouds under a second jump), hoop (a flat ring in the air), ripple (water), roar, stone (jumps once), glint. */
  add(kind, x, y, { colour = '#fff', line = '#0c1216', size = 1, reach = 64, angle = 0, side = 1, life = LIVES[kind], under = false } = {}) {
    if (!life) throw new Error(`no mark ${kind}`);
    this.all.push({ kind, x, y, colour, line, size, reach, angle, side, life, under, age: 0, seed: ++this.#count });
  }
  step(dt) { for (const m of this.all) m.age += dt; this.all = this.all.filter(m => m.age < m.life); }
  draw(g, under = false) {
    for (const m of this.all) {
      if (m.under !== under) continue;
      const at = Math.floor(m.age * HAND), held = Math.min(0.92, at / HAND / m.life);
      g.save(); g.translate(m.x, m.y); g.lineJoin = 'round'; g.lineCap = 'round';
      const path = new Path2D(); PAINT[m.kind](path, m, m.kind === 'stone' ? m.age / m.life : held, at);
      g.strokeStyle = m.line; g.lineWidth = (5.5 - 4 * held) * m.size; if (m.line) g.stroke(path);
      g.fillStyle = m.colour; g.fill(path); g.restore();
    }
  }
}

const put = (path, points) => { points.forEach(([x, y], i) => (i ? path.lineTo(x, y) : path.moveTo(x, y))); path.closePath(); };
/** A thorn, wide at `from`. */
const thorn = (path, angle, from, to, wide) => { const c = Math.cos(angle), s = Math.sin(angle); put(path, [[c * from - s * wide, s * from + c * wide], [c * to, s * to], [c * from + s * wide, s * from - c * wide]]); };
/** A ring in pieces, each thick in its middle; `flat` 1 is round, less lies on the ground. */
function pieces(path, m, at, far, thick, count, flat = 1, from = 0, turn = 6.283) {
  for (let i = 0; i < count; i++) {
    const long = turn / count * (0.5 + 0.42 * dice(m.seed + i * 7)), start = from + turn * (i + 0.2 * dice(m.seed + at * 5 + i)) / count, out2 = [], inner = [];
    for (let k = 0; k <= 8; k++) { const a = start + long * k / 8, w = thick * Math.sin(Math.PI * k / 8); out2.push([Math.cos(a) * (far + w), Math.sin(a) * (far + w) * flat]); inner.unshift([Math.cos(a) * (far - w * 0.5), Math.sin(a) * (far - w * 0.5) * flat]); }
    put(path, [...out2, ...inner]);
  }
}

const PAINT = {
  ring: (p, m, t, at) => pieces(p, m, at, (14 + (m.reach - 14) * out(t)) * m.size, 11 * (1 - t) * m.size, t < 0.3 ? 3 : 6),
  cut(p, m, t) {
    // There at once, then it only becomes thin.
    const long = m.reach * m.size, wide = 13 * m.size * (1 - t), c = Math.cos(m.angle), s = Math.sin(m.angle);
    put(p, [[-long, 0], [-long * 0.2, -wide], [long * 1.1, 0], [long * 0.25, wide]].map(([x, y]) => [x * c - y * s, x * s + y * c]));
  },
  focus(p, m, t, at) {
    const n = 16;
    for (let i = 0; i < n; i++) { const a = (i + 0.8 * dice(m.seed + i * 3 + at * 17)) / n * 6.283, near = (170 + 120 * dice(m.seed + i + at * 5) + 160 * t) * m.size; thorn(p, a, 1500 * m.size, near, (26 + 40 * dice(i + at)) * m.size); }
  },
  streaks(p, m, t, at) {
    for (let i = 0; i < 8; i++) { const y = (-24 - 180 * dice(m.seed + i)) * m.size, x = -m.side * (20 + 130 * dice(m.seed + i * 7 + at)) * m.size, long = (120 + 190 * dice(i + 3)) * (1 - t * 0.6) * m.size, w = (3 + 5 * dice(i)) * (1 - t) * m.size; put(p, [[x, y - w], [x - m.side * long, y], [x, y + w]]); }
  },
  feet(p, m, t) { for (let i = 0; i < 8; i++) { const a = -0.1 - i / 7 * 2.94, far = (26 + 62 * out(t)) * m.size; thorn(p, a, far, far + 46 * (1 - t) * m.size, 6 * (1 - t * 0.6) * m.size); } },
  puff(p, m, t, at) {
    for (let i = 0; i < 3; i++) { const x = (i - 1) * (18 + 46 * out(t)) * m.size, y = (8 + 20 * out(t) + 6 * dice(m.seed + i)) * m.size, r = (i === 1 ? 17 : 22) * (t < 0.25 ? 0.75 : 1.15 - t) * m.size; for (const [dx, dy, q] of [[-0.6, 0.15, 0.7], [0.55, 0.2, 0.75], [0, -0.35, 0.85]]) { p.moveTo(x + dx * r + q * r, y + dy * r); p.arc(x + dx * r, y + dy * r, q * r * (0.9 + 0.2 * dice(at + i)), 0, 7); } }
  },
  hoop: (p, m, t, at) => pieces(p, m, at, (16 + (m.reach - 16) * out(t)) * m.size, 9 * (1 - t) * m.size, 5, 0.26),
  ripple(p, m, t, at) { for (const late of [0, 0.25]) if (t > late) pieces(p, m, at, m.reach * out((t - late) / (1 - late)) * m.size, 7 * (1 - t) * m.size, 4, 0.2); },
  roar(p, m, t, at) { for (let i = 0; i < 3; i++) { const q = t * 1.5 - i * 0.22; if (q > 0 && q < 1) for (const side of [0, Math.PI]) pieces(p, m, at, (50 + 210 * out(q)) * m.size, 15 * (1 - q) * m.size, 1, 1, side - 0.6, 1.5); } },
  stone(p, m, t) {
    // Up and down, once more at 35 % of the height, then small.
    const way = 0.62, first = t < way, q = first ? t / way : (t - way) / (1 - way), high = (first ? 1 : 0.35) * 4 * q * (1 - q);
    const x = m.side * m.reach * out(t) * m.size, y = -high * (34 + 60 * dice(m.seed)) * m.size, r = (4 + 6 * dice(m.seed + 9)) * m.size * (t > 0.8 ? (1 - t) * 5 : 1), a = t * 9 * m.side;
    put(p, [0, 1.3, 2.7, 4.1].map((b, i) => { const far = r * (0.7 + 0.6 * dice(m.seed + i)); return [x + Math.cos(a + b) * far, y + Math.sin(a + b) * far]; }));
  },
  glint(p, m, t) { for (let i = 0; i < 4; i++) thorn(p, i * 1.5708 + t, 0, m.reach * m.size * (1 - t), 9 * m.size * (1 - t)); },
};

/**
 * The picture that stops the breath: for one step of the hand the field is white, all figures black, and black thorns point at the
 * blow; for the next all is turned around. Draw the field with this, then the figures in `figures`. Ask `Flashes` first.
 */
export function impactFrame(g, wide, high, x, y, step, size = 1) {
  const [field, figures] = step % 2 ? ['#0a0d0f', '#ffffff'] : ['#ffffff', '#0a0d0f'];
  g.fillStyle = field; g.fillRect(-wide, -high, wide * 3, high * 3);
  g.save(); g.translate(x, y); g.fillStyle = figures;
  for (let i = 0; i < 22; i++) { const p = new Path2D(); thorn(p, (i + 0.7 * dice(i + step * 9)) / 22 * 6.283, wide * 1.6, (230 + 130 * dice(i * 5 + step)) * size, (30 + 60 * dice(i + 2)) * size); g.fill(p); }
  g.restore();
  return figures;
}
