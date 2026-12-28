// A bright arena: the hero on a stage, the skills a way over hills, the quests posters, the shop a show. For
// kit/web/screens.js; see camp.js for what `views` and `paint` are.
import { any, glow, isLight, mix, shape } from './brush.js';

export const views = { bag: [0, 0], skills: [1, 0], quests: [2, 0], shop: [3, 0] };
/** Where a skill stands, in percent: the way goes from the left to the right. */
export const spot = (it, wide, high) => [(it.y + 0.5) / high * 100, (it.x + 0.5) / wide * 100 + (it.y % 2 ? 5 : -5)];

export function paint(pen, w, h, [at], time, { paper, accent, second }, [bx, by, bw, bh]) {
  const u = Math.min(w, h * 1.4) / 1000, flat = w < h, hue = isLight(paper) ? mix(second, '#3b1d86', 0.62) : mix(paper, second, 0.3), deep = mix(hue, '#070316', 0.62), cx = w * 0.5, cy = h * (flat ? 0.36 : 0.44);
  // Rays that turn slowly, bright in the middle.
  pen.fillStyle = hue; pen.fillRect(0, 0, w, h); const far = Math.hypot(w, h), turn = time * 0.05 + at * 0.35;
  for (let i = 0; i < 18; i++) { const a = turn + i * Math.PI / 9; shape(pen, mix(hue, '#ffffff', 0.09), [cx, cy], [cx + Math.cos(a) * far, cy + Math.sin(a) * far], [cx + Math.cos(a + 0.17) * far, cy + Math.sin(a + 0.17) * far]); }
  glow(pen, cx, cy, h * 0.75, mix(second, '#ffffff', 0.35), 0.5);
  const rim = pen.createRadialGradient(cx, cy, h * 0.35, cx, cy, far * 0.62); rim.addColorStop(0, 'transparent'); rim.addColorStop(1, deep); pen.fillStyle = rim; pen.fillRect(0, 0, w, h);
  // Dots that shrink, as in print.
  pen.fillStyle = mix(deep, accent, 0.18); for (let y = 0; y < 9; y++) for (let x = 0; x < 16; x++) { const r = (9 - y) * 1.25 * u * Math.max(0, 1 - x / 16) * 1.5; if (r < 0.6) continue; const px = (x + (y % 2) / 2) * 25 * u, py = y * 22 * u; pen.beginPath(); pen.arc(px, h - py, r, 0, 7); pen.arc(w - px, py, r, 0, 7); pen.fill(); }
  const pages = [stage, hills, wall, steps];
  pages.forEach((draw, i) => { if (Math.abs(at - i) < 0.999) { pen.save(); pen.translate((i - at) * w, 0); draw(pen, { w, h, u, flat, time, hue, deep, accent, second, bx, by, bw, bh }); pen.restore(); } });
  // Only over the stage: paper behind a word cannot be read.
  for (let i = 0; i < 34; i++) { const t = (time * (0.03 + any(i) * 0.04) + any(i + 60)) % 1, x = (0.24 + any(i + 20) * 0.44 + Math.sin(time * 0.6 + i) * 0.012) * w, y = (0.13 + t * 0.5) * h, s = (5 + any(i + 9) * 7) * u, lean = Math.sin(time * 2.4 + i * 2); pen.fillStyle = [accent, '#ffffff', mix(second, '#ffffff', 0.3)][i % 3]; pen.globalAlpha = 0.8 * Math.min(1, t * 8, (1 - t) * 5); pen.save(); pen.translate(x, y); pen.rotate(i + time * 0.7); pen.fillRect(-s, -s * 0.45 * lean, s * 2, s * 0.9 * lean); pen.restore(); } pen.globalAlpha = 1;
}

function disc(pen, x, y, r, high, top, side) {
  pen.fillStyle = side; pen.beginPath(); pen.ellipse(x, y + high, r, r * 0.26, 0, 0, Math.PI); pen.lineTo(x - r, y); pen.ellipse(x, y, r, r * 0.26, 0, Math.PI, 0, true); pen.fill(); pen.fillStyle = top; pen.beginPath(); pen.ellipse(x, y, r, r * 0.26, 0, 0, 7); pen.fill();
}
/** The hero stands here; the things lie on the band below. */
function stage(pen, { w, h, u, flat, time, deep, accent, second, bx, by, bw, bh }) {
  const x = bx + bw * 0.5, y = by + bh * (flat ? 0.505 : 0.745), r = flat ? w * 0.4 : bw * 0.21;
  for (const side of [-1, 1]) { const a = side * (0.34 + Math.sin(time * 0.5 + side) * 0.05); pen.save(); pen.globalAlpha = 0.2; shape(pen, '#ffffff', [x - side * w * 0.36, -20], [x + r * 0.75 + a * 40, y], [x - r * 0.75 + a * 40, y]); pen.restore(); }
  pen.fillStyle = 'rgb(0 0 0 / .35)'; pen.beginPath(); pen.ellipse(x, y + r * 0.34, r * 1.3, r * 0.3, 0, 0, 7); pen.fill();
  disc(pen, x, y + r * 0.12, r * 1.18, r * 0.13, mix(second, '#ffffff', 0.12), mix(second, deep, 0.5)); disc(pen, x, y, r, r * 0.12, mix(accent, '#ffffff', 0.5), mix(accent, deep, 0.35)); pen.fillStyle = mix(accent, '#ffffff', 0.15); pen.beginPath(); pen.ellipse(x, y, r * 0.84, r * 0.21, 0, 0, 7); pen.fill();
  for (let i = 0; i < 15; i++) { const a = Math.PI * (i + 0.5) / 15, on = Math.floor(time * 3 + i) % 3 === 0; pen.fillStyle = on ? '#fff6c2' : mix(second, '#ffffff', 0.45); pen.beginPath(); pen.arc(x + Math.cos(a) * r * 1.18, y + r * 0.185 + Math.sin(a) * r * 0.305, r * 0.025, 0, 7); pen.fill(); }
  const t = by + bh * (flat ? 0.835 : 0.8); shape(pen, deep, [0, t + 14 * u], [w, t - 10 * u], [w, h], [0, h]); shape(pen, accent, [0, t + 14 * u], [w, t - 10 * u], [w, t - 3 * u], [0, t + 21 * u]);
}
/** Hills for the way of the skills. */
function hills(pen, { w, h, u, time, hue, deep, second }) {
  for (const [y, high, long, c] of [[0.34, 60, 0.9, mix(hue, '#ffffff', 0.13)], [0.5, 80, 1.3, mix(second, hue, 0.45)], [0.68, 60, 1, mix(second, deep, 0.35)], [0.76, 26, 0.7, deep]]) { pen.fillStyle = c; pen.beginPath(); pen.moveTo(0, h); for (let i = 0; i <= 40; i++) pen.lineTo(i / 40 * w, h * y + Math.sin(i / 40 * 7 * long + y * 20) * high * u); pen.lineTo(w, h); pen.fill(); }
  for (let i = 0; i < 6; i++) { const x = ((any(i) + time * 0.006 * (1 + any(i + 3))) % 1.2 - 0.1) * w, y = h * (0.13 + any(i + 7) * 0.2), s = (0.6 + any(i + 5) * 0.7) * u; pen.fillStyle = 'rgb(255 255 255 / .22)'; pen.beginPath(); for (const [dx, dy, r] of [[-40, 6, 24], [-10, -10, 34], [28, 0, 28], [54, 8, 18]]) { pen.moveTo(x + dx * s + r * s, y + dy * s); pen.arc(x + dx * s, y + dy * s, r * s, 0, 7); } pen.fill(); }
}
/** A wall of posters under a string of lamps. */
function wall(pen, { w, h, u, flat, time, deep, accent, by, bh }) {
  const y = by + bh * (flat ? 0.19 : 0.15), line = x => y + Math.sin(x * Math.PI) * 34 * u; pen.strokeStyle = deep; pen.lineWidth = 4 * u; pen.beginPath(); for (let i = 0; i <= 30; i++) pen.lineTo(i / 30 * w, line(i / 30 * 3 % 1)); pen.stroke();
  for (let i = 0; i < 24; i++) { const x = (i + 0.5) / 24, on = Math.sin(time * 2 + i * 1.7) > -0.5, px = x * w, py = line(x * 3 % 1) + 11 * u; if (on) glow(pen, px, py, 46 * u, '#ffe28a', 0.6); pen.fillStyle = on ? '#fff3bf' : mix(accent, deep, 0.5); pen.beginPath(); pen.arc(px, py, 8 * u, 0, 7); pen.fill(); }
  const t = by + bh * (flat ? 0.55 : 0.67); pen.fillStyle = deep; shape(pen, deep, [0, t + 14 * u], [w, t - 10 * u], [w, h], [0, h]);
}
/** Two steps on which the prizes stand. */
function steps(pen, { w, u, flat, deep, accent, second, bx, by, bw, bh }) {
  const [l, r] = flat ? [0.02, 0.98] : [0.02, 0.655], L = bx + bw * l, R = bx + bw * r, [a, b, c] = (flat ? [0.385, 0.605, 0.64] : [0.475, 0.815, 0.87]).map(it => by + bh * it);
  const step = (x0, x1, y0, y1, colour) => { shape(pen, mix(colour, '#ffffff', 0.35), [x0 + 26 * u, y0 - 26 * u], [x1 - 26 * u, y0 - 26 * u], [x1, y0], [x0, y0]); pen.fillStyle = mix(colour, deep, 0.25); pen.fillRect(x0, y0, x1 - x0, y1 - y0); pen.fillStyle = mix(accent, '#ffffff', 0.2); pen.fillRect(x0, y0, x1 - x0, 5 * u); };
  pen.fillStyle = 'rgb(0 0 0 / .3)'; pen.fillRect(L - 6 * u, c, R - L + 12 * u, 16 * u); step(L + bw * 0.03, R - bw * 0.03, a, b, second); step(L, R, b, c, mix(second, deep, 0.25));
  glow(pen, (L + R) / 2, a - bh * 0.15, (R - L) * 0.5, '#ffffff', 0.28);
}
