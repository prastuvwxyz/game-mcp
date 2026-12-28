// The fire of kit/web/camp.js, the blanket beside it, and the hill under the stars.
import { any, glow, mix, shape } from './brush.js';

export function blanket(pen, [l, r, t, b, lean], w, h, x, y, u, { paper, ink, accent, second, night }) {
  const at = (s, d) => [x + w * (l + lean * (1 - d) + (r - l - 2 * lean * (1 - d)) * s) + Math.sin(d * 9 + s * 3) * 2 * u, y + h * (t + (b - t) * d) + Math.sin(s * 14) * 3 * u], edge = d => { const all = []; for (let i = 0; i <= 24; i++) all.push(at(d + (1 - 2 * d) * i / 24, d)); for (let i = 24; i >= 0; i--) all.push(at(d + (1 - 2 * d) * i / 24, 1 - d)); return all; }, cloth = mix(mix(second, paper, 0.72), '#1a1010', 0.25);
  pen.save(); pen.translate(0, 9 * u); shape(pen, 'rgb(0 0 0 / .45)', ...edge(-0.012)); pen.restore();
  for (let i = 0; i <= 40; i++) for (const d of [0, 1]) { const [a, c] = at(i / 40, d); pen.strokeStyle = mix(accent, night, 0.35); pen.lineWidth = 2.5 * u; pen.beginPath(); pen.moveTo(a, c); pen.lineTo(a + (any(i) - 0.5) * 6 * u, c + (d ? 13 : -9) * u); pen.stroke(); }
  shape(pen, cloth, ...edge(0)); shape(pen, mix(accent, cloth, 0.45), ...edge(0.018)); shape(pen, mix(cloth, '#000', 0.12), ...edge(0.03)); shape(pen, cloth, ...edge(0.036));
  pen.globalAlpha = 0.1; pen.strokeStyle = ink; pen.lineWidth = u; for (let i = 1; i < 46; i++) { pen.beginPath(); pen.moveTo(...at(0.03, i / 46)); pen.lineTo(...at(0.97, i / 46)); pen.stroke(); } pen.globalAlpha = 1;
}

export function hill(pen, w, h, u, y, night, warm, flicker) {
  const x = w * 0.33; pen.fillStyle = '#05070d'; pen.beginPath(); pen.moveTo(0, y); pen.quadraticCurveTo(w * 0.18, y - 40 * u, x, y - 66 * u); pen.quadraticCurveTo(w * 0.56, y - 74 * u, w, y - 8 * u); pen.lineTo(w, y + h); pen.lineTo(0, y + h); pen.fill();
  glow(pen, x + 62 * u, y - 72 * u, 130 * u, warm, 0.75 * flicker); pen.fillStyle = '#ffd27a'; pen.beginPath(); pen.moveTo(x + 54 * u, y - 66 * u); pen.lineTo(x + 62 * u, y - (92 + 8 * flicker) * u); pen.lineTo(x + 71 * u, y - 66 * u); pen.fill();
  pen.fillStyle = '#05070d'; pen.beginPath(); pen.arc(x + 3 * u, y - 108 * u, 8 * u, 0, 7); pen.fill(); pen.beginPath(); pen.moveTo(x - 4 * u, y - 100 * u); pen.lineTo(x + 7 * u, y - 100 * u); pen.lineTo(x + 14 * u, y - 60 * u); pen.lineTo(x - 22 * u, y - 60 * u); pen.fill(); pen.strokeStyle = '#05070d'; pen.lineWidth = 3 * u; pen.beginPath(); pen.moveTo(x - 6 * u, y - 82 * u); pen.lineTo(x - 30 * u, y - 60 * u); pen.stroke();
}

export function fire(pen, x, y, u, time, warm) {
  for (const [a, b, c] of [[-46, 34, '#3a2417'], [44, -38, '#4b2e1c'], [0, 50, '#2c1b12']]) { pen.strokeStyle = c; pen.lineWidth = 15 * u; pen.lineCap = 'round'; pen.beginPath(); pen.moveTo(x + a * u, y + 10 * u); pen.lineTo(x + b * u, y - 8 * u); pen.stroke(); }
  for (const [size, colour, late] of [[1, warm, 0], [0.7, '#ffb13d', 1], [0.4, '#fff0b8', 2]]) { pen.fillStyle = colour; pen.beginPath(); pen.moveTo(x - 38 * size * u, y); for (let i = 0; i <= 6; i++) { const s = i / 6, high = Math.sin(s * Math.PI) * (110 + 26 * Math.sin(time * 7 + i * 2 + late)) * size * (i % 2 ? 1 : 0.62); pen.lineTo(x + (s - 0.5) * 76 * size * u + Math.sin(time * 6 + i) * 5 * u, y - high * u); } pen.quadraticCurveTo(x, y + 18 * size * u, x - 38 * size * u, y); pen.fill(); }
}
