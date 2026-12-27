// What a blow shows, by its weight, on any 2D canvas. The rules of the fight are in kit/fight.js; nothing here changes them.
// Times in seconds, lengths in pixels of a figure 230 high; pass `size` to draw larger. All start in the same step as the blow.

/**
 * One line for each level of kit/fight.js: light, middle, heavy, the last of a combo. Two to four things are read at once, so a
 * light blow has few, and the large ones stay rare. `squash` is how much wider the victim gets, `split` how far its colours part.
 */
export const WEIGHTS = [
  { shiver: 3, white: 0.05, squash: 0.10, cut: 110, sparks: 8, ring: 0, focus: 0, split: 0, zoom: 0.015, shake: 0.2, dim: 0 },
  { shiver: 4, white: 0.07, squash: 0.16, cut: 130, sparks: 12, ring: 64, focus: 0, split: 0, zoom: 0.03, shake: 0.3, dim: 0 },
  { shiver: 5, white: 0.1, squash: 0.22, cut: 150, sparks: 16, ring: 90, focus: 14, split: 8, zoom: 0.06, shake: 0.5, dim: 0 },
  { shiver: 6, white: 0.1, squash: 0.3, cut: 190, sparks: 24, ring: 126, focus: 14, split: 12, zoom: 0.1, shake: 0.6, dim: 0.55 },
];

/** At most three bright flashes in one second: more can harm people. Ask before the whole screen changes. `on = false` for those who want none. */
export class Flashes {
  on = true; #at = [];
  ask(now) {
    this.#at = this.#at.filter(t => now - t < 1);
    if (!this.on || this.#at.length >= 3) return false;
    this.#at.push(now);
    return true;
  }
}

const out = t => 1 - (1 - t) ** 3, dice = n => { const s = Math.sin(n * 127.1) * 43758.5453; return s - Math.floor(s); };

/** Size of a damage number: 0.4, over 1.35, to 1. Gone after 0.73. */
export const pop = age => (age < 0.08 ? 0.4 + 0.95 * (age / 0.08) : age < 0.2 ? 1.35 - 0.35 * ((age - 0.08) / 0.12) : 1);

/** Quick in, slow out: strength of anything with a life, from 1 to 0. */
export const fade = (age, life, hold = 0.2) => Math.max(0, Math.min(1, (1 - age / life) / (1 - hold)));

const LIVES = { ring: 0.24, cut: 0.3, focus: 0.18, streaks: 0.3, feet: 0.22, ripple: 0.7, roar: 0.5, stone: 0.75, glint: 0.4 };

/** All that is drawn over the figures for a moment. `add` when it happens, `step` with the time that really passes, `draw` last. */
export class Marks {
  all = []; #count = 0;
  /** `kind`: ring, cut (the line of the blade through the body), focus (lines around a heavy blow), streaks (behind a dash), feet (a landing), ripple (water), roar, stone (jumps once), glint. */
  add(kind, x, y, { colour = '#fff', size = 1, reach = 64, angle = 0, side = 1, life = LIVES[kind], under = false } = {}) {
    if (!life) throw new Error(`no mark ${kind}`);
    this.all.push({ kind, x, y, colour, size, reach, angle, side, life, under, age: 0, seed: ++this.#count });
  }
  step(dt) { for (const m of this.all) m.age += dt; this.all = this.all.filter(m => m.age < m.life); }
  draw(g, under = false) {
    for (const m of this.all) if (m.under === under) { g.save(); g.translate(m.x, m.y); g.strokeStyle = g.fillStyle = m.colour; g.lineCap = 'round'; PAINT[m.kind](g, m, m.age / m.life); g.restore(); }
  }
}

/** A thin wedge, wide at `from`: straight lines of one width look like wire. */
function wedge(g, angle, from, to, wide) {
  const c = Math.cos(angle), s = Math.sin(angle);
  g.beginPath(); g.moveTo(c * from - s * wide, s * from + c * wide); g.lineTo(c * to, s * to); g.lineTo(c * from + s * wide, s * from - c * wide); g.fill();
}

const PAINT = {
  ring(g, m, t) { g.globalAlpha = 1 - t; g.lineWidth = (9 * (1 - t) + 1) * m.size; g.beginPath(); g.arc(0, 0, (12 + (m.reach - 12) * out(t)) * m.size, 0, 7); g.stroke(); },
  cut(g, m, t) {
    // There in 0.04, then it only becomes thin.
    const long = Math.min(1, m.age / 0.04) * m.reach * m.size, wide = 6 * m.size * (1 - t);
    g.rotate(m.angle); g.beginPath(); g.moveTo(-long, 0); g.quadraticCurveTo(0, -wide, long, 0); g.quadraticCurveTo(0, wide, -long, 0); g.fill();
  },
  focus(g, m) {
    // New places every second frame: they must tremble, not turn.
    const draw = Math.floor(m.age * 30), n = m.reach > 100 ? 18 : 14;
    g.globalAlpha = 0.75;
    for (let i = 0; i < n; i++) { const a = (i + dice(m.seed + i * 3 + draw * 17)) / n * 6.283, far = (150 + 70 * dice(m.seed + i + draw * 5)) * m.size; wedge(g, a, far * 3.4, far, 9 * m.size); }
  },
  streaks(g, m, t) {
    g.globalAlpha = (1 - t) * 0.85;
    for (let i = 0; i < 9; i++) { const y = (-30 - 170 * dice(m.seed + i)) * m.size, x = -m.side * (30 + 150 * dice(m.seed + i * 7)) * m.size; g.fillRect(x, y, -m.side * (70 + 150 * dice(i + 3)) * m.size * (1 - t * 0.5), (1.5 + 1.5 * dice(i)) * m.size); }
  },
  feet(g, m, t) { g.globalAlpha = 1 - t; for (let i = 0; i < 8; i++) { const a = -0.12 - i / 7 * 2.9, far = (24 + 60 * out(t)) * m.size; wedge(g, a, far, far + 34 * (1 - t) * m.size, 2.4 * m.size); } },
  ripple(g, m) {
    for (const late of [0, 0.14]) { const t = (m.age - late) / (m.life - 0.14); if (t <= 0 || t >= 1) continue; g.globalAlpha = (1 - t) * 0.8; g.lineWidth = (4 * (1 - t) + 0.8) * m.size; g.beginPath(); g.ellipse(0, 0, m.reach * out(t) * m.size, m.reach * 0.22 * out(t) * m.size, 0, 0, 7); g.stroke(); }
  },
  roar(g, m) {
    for (let i = 0; i < 4; i++) for (const side of [0, Math.PI]) { const t = (m.age - i * 0.07) / 0.28; if (t <= 0 || t >= 1) continue; g.globalAlpha = 1 - t; g.lineWidth = 6 * m.size * (1 - t) + 1; g.beginPath(); g.arc(0, 0, (40 + 190 * out(t)) * m.size, side - 0.55, side + 0.55); g.stroke(); }
  },
  stone(g, m, t) {
    // Up and down, once more at 35 % of the height, and gone.
    const way = 0.62, first = t < way, q = first ? t / way : (t - way) / (1 - way), high = (first ? 1 : 0.35) * 4 * q * (1 - q);
    g.globalAlpha = t > 0.85 ? (1 - t) / 0.15 : 1; g.translate(m.side * m.reach * out(t) * m.size, -high * (30 + 45 * dice(m.seed)) * m.size); g.rotate(t * 9 * m.side); const r = (2.5 + 4 * dice(m.seed + 9)) * m.size; g.fillRect(-r, -r, 2 * r, 1.6 * r);
  },
  glint(g, m, t) { const far = m.reach * m.size * (1 - t); g.rotate(t); for (let i = 0; i < 4; i++) wedge(g, i * 1.5708, 0, far, 5 * m.size * (1 - t)); },
};

/** Sign of a blow on the ground, `share` 0 to 1 of the time that is left to leave: it fills up, its edge blinks faster, and is still just before it lands. */
export function warn(g, x, y, wide, share, colour = '255,80,40') {
  const flat = wide * 0.2, still = share > 0.86, on = still || Math.sin(share * share * 60) > -0.2;
  g.save(); g.translate(x, y);
  g.fillStyle = `rgba(${colour},.16)`; g.beginPath(); g.ellipse(0, 0, wide, flat, 0, 0, 7); g.fill();
  g.fillStyle = `rgba(${colour},.34)`; g.beginPath(); g.ellipse(0, 0, wide * share, flat * share, 0, 0, 7); g.fill();
  if (on) { g.strokeStyle = `rgba(${colour},${still ? 1 : 0.8})`; g.lineWidth = still ? 5 : 3; g.beginPath(); g.ellipse(0, 0, wide, flat, 0, 0, 7); g.stroke(); }
  g.restore();
}
