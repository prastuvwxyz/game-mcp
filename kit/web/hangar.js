// A dark hall of machines: things float in cells of light, the skills are a reactor, the quests a planet, the shop a wall
// of glass. For kit/web/screens.js; see camp.js for what `views` and `paint` are.
import { any, glow, isLight, mix, shape } from './brush.js';

export const views = { bag: [0, 0], skills: [1, 0], quests: [2, 0], shop: [3, 0] };
/** Where a skill stands, in percent: the first in the middle, each next one a ring farther out. */
export const spot = (it, wide, high) => { const r = it.y ? 20 + (it.y - 1) / Math.max(1, high - 2) * 24 : 0, a = ((it.x + 0.5) / wide - 0.5) * Math.PI * 1.36 + it.y * 0.5 - Math.PI / 2 - 0.4; return [50 + Math.cos(a) * r, 50 + Math.sin(a) * r]; };

export function paint(pen, w, h, [at], time, { paper, accent, second }, [bx, by, bw, bh]) {
  const u = Math.min(w, h * 1.4) / 1000, flat = w < h, dark = isLight(paper) ? mix(second, '#05080f', 0.88) : mix(paper, '#05080f', 0.35), light = mix(second, '#ffffff', 0.15), floor = h * (flat ? 0.5 : 0.62), mid = w * (0.5 - (at % 1) * 0);
  const back = pen.createLinearGradient(0, 0, 0, h); back.addColorStop(0, mix(dark, '#000000', 0.35)); back.addColorStop(floor / h, mix(dark, light, 0.16)); back.addColorStop(floor / h + 0.01, mix(dark, light, 0.1)); back.addColorStop(1, mix(dark, '#000000', 0.5)); pen.fillStyle = back; pen.fillRect(0, 0, w, h);
  // Pillars and strips of light that pass by when the camera moves.
  for (let i = -2; i < 14; i++) { const x = (i * 0.17 - at * 0.55) * w; if (x < -w * 0.2 || x > w * 1.2) continue; shape(pen, mix(dark, '#000000', 0.25), [x, 0], [x + 74 * u, 0], [x + 58 * u, floor], [x + 16 * u, floor]); pen.fillStyle = i % 3 ? mix(dark, light, 0.4) : accent; pen.fillRect(x + 34 * u, h * 0.05, 4 * u, floor - h * 0.12); if (i % 3 === 0) glow(pen, x + 36 * u, floor * 0.5, 170 * u, accent, 0.22 + 0.04 * Math.sin(time * 2 + i)); }
  // The floor: lines to one point, and lines across that come nearer.
  pen.strokeStyle = mix(dark, light, 0.42); pen.lineWidth = 1.2 * u; pen.beginPath(); for (let i = -16; i <= 16; i++) { pen.moveTo(mid + i * 26 * u - at * 30 * u, floor); pen.lineTo(mid + i * 190 * u - at * 220 * u, h); } for (let i = 0; i < 9; i++) { const t = (i + 1) / 9, y = floor + (h - floor) * t * t; pen.moveTo(0, y); pen.lineTo(w, y); } pen.stroke();
  glow(pen, mid, floor, w * 0.5, light, 0.13);
  for (let i = 0; i < 40; i++) { const t = (time * (0.02 + any(i) * 0.03) + any(i + 5)) % 1; pen.globalAlpha = 0.5 * Math.sin(t * Math.PI); pen.fillStyle = light; pen.fillRect(any(i + 30) * w, h * (1 - t), 2 * u, 2 * u); } pen.globalAlpha = 1;
  [bay, reactor, planet, rack].forEach((draw, i) => { if (Math.abs(at - i) < 0.999) { pen.save(); pen.translate((i - at) * w, 0); pen.globalAlpha = 1 - Math.abs(at - i); draw(pen, { w, h, u, flat, time, dark, light, accent, x: bx, y: by, bw, bh }); pen.restore(); } });
}

const ring = (pen, x, y, r, tilt, colour, wide, from = 0, to = 7) => { pen.strokeStyle = colour; pen.lineWidth = wide; pen.beginPath(); pen.ellipse(x, y, r, r * tilt, 0, from, to); pen.stroke(); };

/** Rings of light under the hero, and a beam that goes over them. */
function bay(pen, { h, u, flat, time, light, accent, x, y, bw, bh }) {
  const cx = x + bw * (flat ? 0.5 : 0.765), cy = y + bh * (flat ? 0.465 : 0.93), r = bw * (flat ? 0.3 : 0.15);
  glow(pen, cx, cy, r * 1.7, accent, 0.5); for (const [s, wide] of [[1.15, 2], [1, 5], [0.72, 1.5]]) ring(pen, cx, cy, r * s, 0.24, mix(accent, '#ffffff', 0.25), wide * u); for (let i = 0; i < 3; i++) ring(pen, cx, cy, r * 1.32, 0.24, light, 4 * u, time * 0.5 + i * 2.1, time * 0.5 + i * 2.1 + 0.9);
  const up = pen.createLinearGradient(0, cy - h * 0.62, 0, cy); up.addColorStop(0, 'transparent'); up.addColorStop(1, mix('transparent', accent, 0.3)); shape(pen, up, [cx - r * 1.25, cy - h * 0.7], [cx + r * 1.25, cy - h * 0.7], [cx + r, cy], [cx - r, cy]);
}
/** Rings around a bright middle: each is one step of the skills. */
function reactor(pen, { u, flat, time, dark, light, accent, x, y, bw, bh }) {
  const cx = x + bw * (flat ? 0.5 : 0.34), cy = y + bh * (flat ? 0.4 : 0.54), W = bw * (flat ? 0.92 : 0.6), H = bh * (flat ? 0.44 : 0.8); glow(pen, cx, cy, Math.max(W, H) * 0.6, accent, 0.4 + 0.05 * Math.sin(time * 3));
  for (let i = 1; i <= 3; i++) { const s = 0.16 + i * 0.24, a = time * (i % 2 ? 0.12 : -0.09); pen.strokeStyle = mix(dark, light, 0.55); pen.lineWidth = 1.5 * u; pen.beginPath(); pen.ellipse(cx, cy, W / 2 * s, H / 2 * s, 0, 0, 7); pen.stroke(); for (let k = 0; k < 4; k++) { pen.strokeStyle = k ? light : accent; pen.lineWidth = 5 * u; pen.beginPath(); pen.ellipse(cx, cy, W / 2 * s, H / 2 * s, 0, a + k * 1.57, a + k * 1.57 + 0.35); pen.stroke(); } }
  pen.strokeStyle = light; pen.lineWidth = 1.5 * u; pen.beginPath(); for (let i = 0; i < 72; i++) { const a = i * Math.PI / 36, long = i % 6 ? 1.03 : 1.08; pen.moveTo(cx + Math.cos(a) * W * 0.46, cy + Math.sin(a) * H * 0.46); pen.lineTo(cx + Math.cos(a) * W * 0.46 * long, cy + Math.sin(a) * H * 0.46 * long); } pen.globalAlpha *= 0.5; pen.stroke();
}
/** A globe of points that turns; the places of the quests are pinned on it by the page. */
function planet(pen, { u, flat, time, dark, light, accent, x, y, bw, bh }) {
  const cx = x + bw * (flat ? 0.5 : 0.35), cy = y + bh * (flat ? 0.39 : 0.55), r = Math.min(bw * (flat ? 0.4 : 0.3), bh * (flat ? 0.22 : 0.37)); glow(pen, cx, cy, r * 1.6, light, 0.4); pen.fillStyle = mix(dark, light, 0.14); pen.beginPath(); pen.arc(cx, cy, r, 0, 7); pen.fill();
  for (let i = 0; i < 1100; i++) { const v = 1 - 2 * (i + 0.5) / 1100, a = i * 2.39996, land = Math.sin(a * 3 + v * 4) + Math.sin(v * 5 + a * 2) > -0.35, s = Math.sqrt(1 - v * v), t = a + time * 0.12, z = Math.sin(t) * s; if (z < 0) continue; pen.globalAlpha = (0.25 + z * 0.75) * (land ? 1 : 0.28); pen.fillStyle = land ? light : mix(light, dark, 0.4); pen.beginPath(); pen.arc(cx + Math.cos(t) * s * r, cy + v * r, (land ? 3.6 : 1.7) * u * (0.5 + z * 0.6), 0, 7); pen.fill(); } pen.globalAlpha = 1;
  ring(pen, cx, cy, r * 1.02, 1, mix(light, '#ffffff', 0.4), 2 * u); ring(pen, cx, cy, r * 1.32, 0.3, accent, 2 * u, time * 0.3, time * 0.3 + 4.6); ring(pen, cx, cy, r * 1.45, 0.34, light, 1.2 * u);
}
/** Cells of glass, lit from above. */
function rack(pen, { u, flat, dark, light, accent, x, y, bw, bh }) {
  const [l, t, r, b] = flat ? [0.03, 0.2, 0.97, 0.625] : [0.04, 0.17, 0.62, 0.84], L = x + bw * l, T = y + bh * t, W = bw * (r - l) / 4, H = bh * (b - t) / 2;
  for (let i = 0; i < 8; i++) { const a = L + (i % 4) * W + 5 * u, c = T + Math.floor(i / 4) * H + 5 * u, ww = W - 10 * u, hh = H - 10 * u, g = pen.createLinearGradient(0, c, 0, c + hh); g.addColorStop(0, mix(dark, light, 0.5)); g.addColorStop(0.5, mix(dark, light, 0.16)); g.addColorStop(1, mix(dark, '#000000', 0.4)); shape(pen, g, [a + 14 * u, c], [a + ww, c], [a + ww, c + hh - 14 * u], [a + ww - 14 * u, c + hh], [a, c + hh], [a, c + 14 * u]); pen.fillStyle = i % 3 ? light : accent; pen.fillRect(a + 18 * u, c, ww - 36 * u, 3 * u); shape(pen, 'rgb(255 255 255 / .06)', [a + ww * 0.55, c], [a + ww * 0.8, c], [a + ww * 0.45, c + hh], [a + ww * 0.2, c + hh]); }
}
