// Light for flat, dark figures on a 2D canvas: they stay black, the blow is the lamp. Colours come from the theme of the game.
// Sheets are those of `game-mcp figure`, drawn without a trail; `--trail-points` gives `blade` for `wayOf`. Lengths in pixels, times in seconds.

const mix = (a, b, q) => a.map((n, i) => n + (b[i] - n) * q);
/** A lamp has one colour, [r, g, b]. 0 is its deep end, 0.6 the colour itself, 1 its nearly white heart. */
export function tone(colour, q, alpha = 1) {
  const own = q < 0.6 ? mix(colour.map(n => n * 0.28), colour, q / 0.6) : mix(colour, [255, 255, 255], (q - 0.6) / 0.4 * 0.86);
  return `rgba(${own.map(Math.round)},${alpha})`;
}

/** Short lights. `add` where a blow lands, `step` each frame; `near` is the one that counts for a figure. */
export class Lamps {
  all = [];
  add(x, y, colour, power = 1, life = 0.5) { this.all.push({ x, y, colour, power, life, age: 0 }); }
  step(dt) { for (const l of this.all) l.age += dt; this.all = this.all.filter(l => l.age < l.life); }
  strength(l) { return l.power * (1 - l.age / l.life) ** 2; }
  near(x, y, reach) {
    let best = null;
    for (const l of this.all) { const power = this.strength(l) * Math.max(0, 1 - Math.hypot(l.x - x, l.y - y) / reach); if (power > (best?.power ?? 0)) best = { x: l.x, y: l.y, colour: l.colour, power }; }
    return best;
  }
}

/** The part of a move in which the blade is fast, in points of `sheet.blade`: from, to. */
export function cutOf(sheet) {
  if (sheet.lands == null) return [0, 0]; // no blow
  const pace = sheet.blade.map((b, i, all) => (i ? Math.hypot(b[2] - all[i - 1][2], b[3] - all[i - 1][3]) : 0)), lands = sheet.lands * 4;
  // Close to the blow: drawing back can be as fast.
  const early = Math.max(0, lands - 12), near = pace.slice(early, lands + 5), most = Math.max(...near);
  let from = early + near.indexOf(most), to = from;
  while (from > 0 && pace[from - 1] > most * 0.22) from--;
  while (to < pace.length - 1 && pace[to + 1] > most * 0.22) to++;
  return [from, to];
}

/**
 * The way the blade went, for frame `n`, on the screen: `x`, `y` is the foot, `scale` the size, `side` -1 when it looks left.
 * Null when there is nothing to see. `power` is how fast it is, `tip` where it is.
 */
export function wayOf(sheet, n, x, y, scale, side = 1, seconds = 0.22) {
  if (!sheet.blade?.length) return null;
  const [start, end] = sheet.cut ??= cutOf(sheet), now = n * 4, long = Math.min(end - start, seconds / sheet.seconds * sheet.frames * 4) || 1;
  const from = Math.max(now - long, start), to = Math.min(now, end), dots = [], at = i => sheet.blade[Math.max(0, Math.min(sheet.blade.length - 1, i))];
  if (to - from < 1.5) return null;
  for (let i = 0; i <= 40; i++) {
    const t = from + (to - from) * i / 40, k = Math.floor(t), f = t - k, [a, b, c, d] = [at(k - 1), at(k), at(k + 1), at(k + 2)];
    const p = [0, 1, 2, 3].map(j => 0.5 * (2 * b[j] + (c[j] - a[j]) * f + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * f * f + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * f ** 3) * scale);
    dots.push([[x + p[0] * side, y + p[1]], [x + p[2] * side, y + p[3]]]);
  }
  const over = Math.max(0, (now - end) / long);
  return { dots, over, tip: dots.at(-1)[1], power: 0.7 * Math.max(0, 1 - over) };
}

/** One leaf along the way: its outer edge at `out` (1 is the tip), `wide` of the blade, thin at both ends. */
function leaf(g, way, out, wide, first, last, power) {
  const n = way.dots.length - 1, a = Math.round(first * n), b = Math.round(last * n), up = [], down = [];
  for (let i = a; i <= b; i++) {
    const [root, tip] = way.dots[i], q = (i - a) / (b - a), w = wide * q ** power * Math.min(1, (1 - q) * (way.over ? 9 : 26) + (way.over ? 0 : 0.55)) * Math.max(0, 1 - way.over) ** 0.7;
    const edge = mix(root, tip, out);
    up.push(edge); down.unshift(mix(edge, [edge[0] + root[0] - tip[0], edge[1] + root[1] - tip[1]], w));
  }
  const curve = p => { for (let i = 1; i < p.length - 1; i++) g.quadraticCurveTo(...p[i], (p[i][0] + p[i + 1][0]) / 2, (p[i][1] + p[i + 1][1]) / 2); g.lineTo(...p.at(-1)); };
  g.beginPath(); g.moveTo(...up[0]); curve(up); g.lineTo(...down[0]); curve(down); g.closePath(); g.fill();
}

/** Many thin leaves, so that light falls off without a step. The wide, deep part goes `behind` the figures, the sharp heart in front. */
export function drawTrail(g, way, colour, behind) {
  g.save();
  if (behind) { g.globalCompositeOperation = 'lighter'; for (let i = 0; i < 12; i++) { const q = i / 11; g.fillStyle = tone(colour, 0.12 + q * 0.38, 0.1); leaf(g, way, 1, 0.92 - 0.74 * q, 0.03 + 0.1 * q, 1, 1.25 + q * 0.3); } }
  else for (let i = 0; i < 7; i++) { const q = i / 6; g.fillStyle = tone(colour, 0.6 + q * 0.4, 0.16 + q * 0.8); leaf(g, way, 1, 0.17 - 0.125 * q, 0.1 + 0.22 * q, 1, 1.3); }
  g.restore();
}

const pad = globalThis.document?.createElement('canvas');
/** Light on the edge of a figure that looks at the lamp: its shape, without the same shape moved away from the lamp. */
export function rim(g, image, sheet, n, x, y, scale, side, lamp, tall, power = lamp.power) {
  const { width: w, height: h, foot } = sheet, dx = lamp.x - x, dy = lamp.y - (y - tall * scale / 2), far = Math.hypot(dx, dy) || 1, from = [n % sheet.columns * w, Math.floor(n / sheet.columns) * h, w, h];
  if (pad.width < w || pad.height < h) { pad.width = Math.max(pad.width, w); pad.height = Math.max(pad.height, h); }
  const p = pad.getContext('2d');
  for (const [wide, alpha, heat] of [[tall / 42, 0.42, 0.45], [tall / 110, 1, 0.93]]) {
    p.globalCompositeOperation = 'source-over'; p.clearRect(0, 0, pad.width, pad.height); p.drawImage(image, ...from, 0, 0, w, h);
    p.globalCompositeOperation = 'source-in'; p.fillStyle = tone(lamp.colour, heat); p.fillRect(0, 0, w, h);
    p.globalCompositeOperation = 'destination-out'; p.drawImage(image, ...from, -dx / far * side * wide, -dy / far * wide, w, h);
    g.save(); g.globalCompositeOperation = 'lighter'; g.globalAlpha = Math.min(1, power * alpha); g.translate(x, y); g.scale(side * scale, scale);
    g.drawImage(pad, 0, 0, w, h, -foot[0], -foot[1], w, h); g.restore();
  }
}
