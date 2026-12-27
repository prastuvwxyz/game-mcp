// A camp at night: the bag lies on a blanket by the fire, the skills are stars, the quests a map, the shop a cart. For
// kit/web/screens.js: `paint(pen, w, h, view, time, colours, box)`. `box`: x, y, width and height of what no camera of a phone covers. `view` is where the camera looks: [0, 0] the fire,
// [0, -1] the sky, [-1, 0] the map, [1, 0] the cart, and all between while it moves.
export const views = { bag: [0, 0], skills: [0, -1], quests: [-1, 0], shop: [1, 0] };

import { any, glow, mix, shape } from './brush.js';
import { blanket, fire, hill } from './campfire.js';
import { cart, chart } from './campthings.js';

/** Cream in the dark is grey: a look with a light ground gets the last light of the day instead of the night. */
const isLight = colour => { const [r, g, b] = (colour.match(/[\da-f]{2}/gi) ?? [0, 0, 0]).map(it => parseInt(it, 16)); return r * 0.3 + g * 0.6 + b * 0.1 > 140; };
const dusk = ({ accent, second }) => ({ paper: mix(second, '#3a2a6e', 0.72), ink: '#fff1d6', accent, second, low: '#ff9d5c' });

export function paint(pen, w, h, [vx, vy], time, look, [bx, by, bw, bh]) {
  const { paper, ink, accent, second, low } = isLight(look.paper) ? dusk(look) : look;
  const u = h / 720, flat = w < h, flicker = 0.9 + 0.1 * Math.sin(time * 9) * Math.sin(time * 5.3), night = mix(paper, '#04060d', 0.55), far = mix(paper, '#3c5a86', 0.35);
  // The sky: seen a little at the fire, whole when the camera looks up.
  const sky = pen.createLinearGradient(0, 0, 0, h); sky.addColorStop(0, night); sky.addColorStop(0.55 - vy * 0.45, far); sky.addColorStop(1, low ? mix(far, low, 0.75) : mix(far, accent, 0.3)); if (low) sky.addColorStop(Math.min(0.9, 0.5 - vy * 0.4), mix(far, low, 0.3)); pen.fillStyle = sky; pen.fillRect(0, 0, w, h);
  for (let i = 0; i < 170; i++) { const x = (any(i) * 1.6 - 0.3) * w - vx * w * 0.08, y = (any(i + 500) * 2 - 1.05) * h - vy * h * 0.75, s = (0.5 + any(i + 900) ** 4 * 2.4) * u; pen.globalAlpha = 0.35 + 0.6 * Math.abs(Math.sin(time * (0.3 + any(i)) + i)); pen.fillStyle = ink; pen.fillRect(x, y, s, s); } pen.globalAlpha = 1;
  // The band of small stars, and figures of stars that nobody can learn.
  if (vy < -0.02) { pen.save(); pen.globalAlpha = Math.min(1, -vy); pen.translate(w * 0.42, h * (0.5 - (1 + vy) * 0.9)); pen.rotate(-0.42); for (let i = 0; i < 26; i++) glow(pen, (any(i) - 0.5) * w * 1.2, (any(i + 30) - 0.5) * h * 0.26, (90 + any(i + 60) * 190) * u, i % 3 ? mix(second, far, 0.35) : mix(accent, far, 0.5), 0.13 * Math.min(1, -vy)); pen.fillStyle = ink; for (let i = 0; i < 420; i++) { const s = (0.6 + any(i + 8) * 1.3) * u; pen.globalAlpha = 0.25 + any(i + 5) * 0.5; pen.fillRect((any(i + 200) - 0.5) * w * 1.3, (any(i + 700) + any(i + 900) - 1) * h * 0.2, s, s); } pen.restore(); }
  const mx = w * (0.225 - vy * 0.63 - vx * 0.12), my = h * ((flat ? 0.33 : 0.29) + vy * 0.02), mr = (flat ? 60 : 118 + vy * 60) * u; glow(pen, mx, my, mr * 3.4, ink, 0.2); pen.save(); pen.translate(mx, my); pen.scale(mr / 40 / u, mr / 40 / u); pen.translate(-mx, -my); pen.fillStyle = mix(ink, far, 0.12); pen.beginPath(); pen.arc(mx, my, 40 * u, 0, 7); pen.fill(); pen.fillStyle = mix(ink, far, 0.3); for (const [x, y, r] of [[-12, -8, 9], [10, 10, 6], [14, -14, 5], [-8, 16, 5]]) { pen.beginPath(); pen.arc(mx + x * u, my + y * u, r * u, 0, 7); pen.fill(); } pen.restore();
  const down = k => -vy * h * k, along = k => -vx * w * k;
  // Mountains, then two rows of firs, each nearer and darker.
  for (const [k, base, high, step, c] of [[0.15, 0.5, 130, 90, mix(far, night, 0.35)], [0.28, 0.56, 80, 60, mix(far, night, 0.62)]]) { const points = [[-10, h * 3]]; for (let i = -2, x; (x = i * step * u) < w * 2; i++) points.push([x + along(k) - w * 0.4 * k, h * base + down(k * 2.6) - (any(i + k * 90) * high + (i % 2 ? 0 : high * 0.6)) * u]); points.push([w + 10, h * 3]); shape(pen, c, ...points); }
  const fir = (x, y, s, c) => { for (const [dy, r] of [[0, 1], [-0.45, 0.78], [-0.85, 0.52]]) shape(pen, c, [x - 26 * s * r, y + dy * 60 * s], [x, y + dy * 60 * s - 74 * s * r], [x + 26 * s * r, y + dy * 60 * s]); };
  for (const [k, base, size, c, n] of [[0.45, 0.6, 1.25, mix(far, night, 0.78), 46], [0.72, 0.65, 2, mix(night, paper, 0.25), 34]]) for (let i = -8; i < n; i++) fir((i + any(i + k * 300) * 0.7) * 62 * size * u + along(k), h * base + down(k * 1.6), size * u * (0.75 + any(i + 40) * 0.5), c);
  // The ground, with the light of the fire on it.
  const gy = h * 0.62 + down(1), fx = w * (flat ? 0.86 : 0.045) + along(1), fy = h * (flat ? 0.4 : 0.95) + down(1), warm = mix(accent, '#ff8a2a', 0.6);
  const ground = pen.createLinearGradient(0, gy, 0, h + down(1)); ground.addColorStop(0, mix(night, '#2b3a2c', 0.45)); ground.addColorStop(1, mix(night, '#1b1a16', 0.5)); pen.fillStyle = ground; pen.fillRect(0, gy, w, h * 2);
  for (let i = 0; i < 90; i++) { const x = (any(i + 60) * 3 - 1) * w + along(1), y = gy + any(i + 80) ** 1.4 * h * 0.4, s = (0.5 + (y - gy) / h * 3) * u; pen.strokeStyle = mix(night, '#5d7a4c', 0.5); pen.lineWidth = 2 * s; pen.beginPath(); for (const [d, high] of [[-7, 7], [-2, 12], [3, 15], [8, 6]]) { pen.moveTo(x + d * s, y); pen.quadraticCurveTo(x + d * s, y - high * 0.6 * s, x + (d + high * 0.35) * s, y - high * s); } pen.stroke(); }
  glow(pen, fx, fy, w * 0.75 * flicker, warm, 0.5); glow(pen, fx, fy - 40 * u, 260 * u, '#ffd27a', 0.55 * flicker);
  if (vx < 0.9 && vx > -0.9 && vy > -0.9) blanket(pen, flat ? [0.03, 0.97, 0.49, 0.8, 0.02] : [0.41, 0.985, 0.2, 0.8, 0.045], bw, bh, bx + along(1), by + down(1), u, { paper, ink, accent, second, night });
  fire(pen, fx, fy, u * (flat ? 0.6 : 1), time, warm);
  if (vx < -0.02) chart(pen, bw, bh, bx + along(1) - w, by + down(1), u, flat);
  if (vx > 0.02) cart(pen, bw, bh, bx + along(1) + w, by + down(1), u, flat, time, { accent, second, night, ink });
  // Sparks rise and go out.
  for (let i = 0; i < 26; i++) { const t = (time * (0.16 + any(i) * 0.2) + any(i + 9)) % 1, x = fx + (any(i + 3) - 0.3) * 130 * u + Math.sin(t * 9 + i) * 16 * u, y = fy - 60 * u - t * 460 * u; pen.globalAlpha = (1 - t) * 0.9; pen.fillStyle = '#ffc463'; pen.beginPath(); pen.arc(x, y, (2.6 - t * 1.6) * u, 0, 7); pen.fill(); } pen.globalAlpha = 1;
  // Somebody small looks up from a hill.
  if (vy < -0.02) hill(pen, w, h, u, h * (1 + (1 + vy) * 0.6), night, warm, flicker);
  const dark = pen.createRadialGradient(w / 2, h * 0.5, h * 0.4, w / 2, h * 0.5, Math.max(w, h) * 0.75); dark.addColorStop(0, 'transparent'); dark.addColorStop(1, 'rgb(2 3 8 / .62)'); pen.fillStyle = dark; pen.fillRect(0, 0, w, h);
}
