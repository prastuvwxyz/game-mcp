// A sketchbook on a desk: the hero is glued in, the things are stickers, the skills grow on a tree, the quests are a list,
// the shop is a page of a catalogue. For kit/web/screens.js; see camp.js for what `views` and `paint` are.
import { any, mix, shape } from './brush.js';
import { mug, pencil } from './desk.js';

export const views = { bag: [0, 0], skills: [1, 0], quests: [2, 0], shop: [3, 0] };
/** Where a skill stands, in percent: the first at the trunk, all others above it. */
export const spot = (it, wide, high) => [50 + ((it.x + 0.5) / wide - 0.5) * 100 * (0.72 + it.y * 0.1), 100 - (it.y + 0.5) / high * 100];

export function paint(pen, w, h, [at], time, { accent, second }, [bx, by, bw, bh]) {
  const u = Math.min(w, h * 1.4) / 1000, flat = w < h, wood = mix('#7a4d31', second, 0.12);
  pen.fillStyle = wood; pen.fillRect(0, 0, w, h);
  for (let i = 0; i < 6; i++) { const y = i * h / 6; pen.fillStyle = `rgb(40 20 8 / ${0.05 + any(i) * 0.14})`; pen.fillRect(0, y, w, h / 6); pen.fillStyle = 'rgb(30 14 6 / .5)'; pen.fillRect(0, y, w, 2 * u); pen.strokeStyle = 'rgb(40 20 8 / .16)'; pen.lineWidth = 1.5 * u; for (let k = 0; k < 5; k++) { const v = y + (k + 0.6) * h / 32; pen.beginPath(); pen.moveTo(0, v); pen.bezierCurveTo(w * 0.3, v + any(i * 9 + k) * 22 * u, w * 0.6, v - any(i + k * 7) * 22 * u, w, v); pen.stroke(); } }
  const [l, t, r, b] = flat ? [0.025, 0.172, 0.975, 0.99] : [0.035, 0.13, 0.965, 0.975], L = bx + bw * l, T = by + bh * t, W = bw * (r - l), H = bh * (b - t);
  if (!flat) { mug(pen, w * 0.25, h * 0.01, 74 * u, accent); pencil(pen, w * 0.66, h * 0.085, 190 * u, -0.07, accent); }
  pen.fillStyle = 'rgb(20 8 2 / .38)'; pen.fillRect(L + 9 * u, T + 14 * u, W, H); for (let i = 3; i >= 0; i--) { pen.fillStyle = i % 2 ? '#d9cfba' : '#efe6d3'; pen.fillRect(L - i * 2.5 * u, T + i * 2.5 * u, W + i * 5 * u, H); }
  const page = Math.round(at), turned = at - Math.floor(at), pages = [glued, grown, listed, cut], how = { L, T, W, H, u, flat, time, accent, second };
  sheet(pen, how); pen.save(); pen.beginPath(); pen.rect(L, T, W, H); pen.clip(); pages[Math.min(3, Math.max(0, page))](pen, how); pen.restore();
  // The leaf that is turned over just now.
  if (turned > 0.01 && turned < 0.99) { const c = Math.cos(turned * Math.PI), x = flat ? L : L + W / 2, wide = (flat ? W : W / 2) * c, lift = Math.sin(turned * Math.PI) * 60 * u; shape(pen, c > 0 ? '#fffaf0' : '#efe5d0', [x, T], [x + wide, T - lift], [x + wide, T + H - lift * 0.4], [x, T + H]); }
}

function sheet(pen, { L, T, W, H, u, flat }) {
  pen.fillStyle = '#fbf6ea'; pen.fillRect(L, T, W, H); pen.fillStyle = 'rgb(70 90 120 / .17)'; for (let y = 1; y < H / (24 * u); y++) for (let x = 1; x < W / (24 * u); x++) pen.fillRect(L + x * 24 * u, T + y * 24 * u, 2 * u, 2 * u);
  if (flat) return; const m = L + W / 2, fold = pen.createLinearGradient(m - 60 * u, 0, m + 60 * u, 0); fold.addColorStop(0, 'transparent'); fold.addColorStop(0.5, 'rgb(70 45 20 / .33)'); fold.addColorStop(1, 'transparent'); pen.fillStyle = fold; pen.fillRect(m - 60 * u, T, 120 * u, H);
  for (let y = 0; y < 15; y++) { const v = T + H * (y + 0.5) / 15; pen.fillStyle = '#4a3a2c'; for (const d of [-15, 15]) { pen.beginPath(); pen.arc(m + d * u, v, 4 * u, 0, 7); pen.fill(); } pen.strokeStyle = '#a9adb5'; pen.lineWidth = 4 * u; pen.beginPath(); pen.moveTo(m - 15 * u, v); pen.quadraticCurveTo(m, v - 13 * u, m + 15 * u, v); pen.stroke(); }
}
/** A line drawn by hand: twice, and never quite straight. */
function drawn(pen, u, colour, wide, ...points) { pen.strokeStyle = colour; pen.lineWidth = wide * u; pen.lineCap = pen.lineJoin = 'round'; for (const k of [0, 1]) { pen.beginPath(); points.forEach(([x, y], i) => pen.lineTo(x + (any(i + k * 31 + x) - 0.5) * 3.4 * u, y + (any(i + k * 57 + y) - 0.5) * 3.4 * u)); pen.stroke(); } }
const tape = (pen, x, y, s, lean, colour) => { pen.save(); pen.translate(x, y); pen.rotate(lean); pen.globalAlpha *= 0.75; pen.fillStyle = colour; pen.fillRect(-46 * s, -13 * s, 92 * s, 26 * s); pen.restore(); };

/** Behind the hero: a circle of colour, and scribbles. */
function glued(pen, { L, T, W, H, u, flat, accent, second }) {
  const x = L + W * (flat ? 0.5 : 0.245), y = T + H * (flat ? 0.22 : 0.45), r = flat ? H * 0.17 : H * 0.34; pen.strokeStyle = mix(second, '#fbf6ea', 0.35); pen.lineWidth = 13 * u; pen.lineCap = pen.lineJoin = 'round'; pen.beginPath(); for (let i = 0; i <= 52; i++) { const s = i / 52 * 2 - 1, half = Math.sqrt(Math.max(0, 1 - s * s)) * r * (0.96 + any(i) * 0.1), d = i % 2 ? 1 : -1; pen.lineTo(x + d * half * 0.9 + s * r * 0.42, y + s * r * 0.9 - d * half * 0.42); } pen.stroke();
  tape(pen, L + W * (flat ? 0.2 : 0.62), T + H * (flat ? 0.45 : 0.03), u, -0.05, mix(accent, '#ffffff', 0.45)); tape(pen, L + W * (flat ? 0.8 : 0.9), T + H * (flat ? 0.45 : 0.03), u, 0.07, mix(accent, '#ffffff', 0.45));
}
/** A tree for the skills: a trunk, and leaves around the places where they grow. */
function grown(pen, { L, T, W, H, u, flat, time, second }) {
  const x = L + W * (flat ? 0.5 : 0.325), foot = T + H * (flat ? 0.56 : 0.965), high = H * (flat ? 0.5 : 0.86), wide = W * (flat ? 0.46 : 0.3), leaf = mix('#6f9a4c', second, 0.25);
  for (let i = 0; i < 150; i++) { const a = any(i) * 6.28, s = Math.sqrt(any(i + 200)), px = x + Math.cos(a) * s * wide + Math.sin(time * 0.8 + i) * 2 * u, py = foot - high * 0.66 + Math.sin(a) * s * high * 0.36; pen.globalAlpha = 0.4; pen.fillStyle = i % 3 ? leaf : mix(leaf, '#e9d98a', 0.5); pen.beginPath(); pen.ellipse(px, py, 26 * u, 15 * u, a, 0, 7); pen.fill(); } pen.globalAlpha = 1;
  shape(pen, '#8a5f3f', [x - 40 * u, foot], [x - 16 * u, foot - high * 0.16], [x - 13 * u, foot - high * 0.62], [x + 13 * u, foot - high * 0.62], [x + 16 * u, foot - high * 0.16], [x + 44 * u, foot]); drawn(pen, u, '#3b2a1e', 2.5, [x - 40 * u, foot], [x - 16 * u, foot - high * 0.16], [x - 13 * u, foot - high * 0.6]); drawn(pen, u, '#3b2a1e', 2.5, [x + 44 * u, foot], [x + 16 * u, foot - high * 0.16], [x + 13 * u, foot - high * 0.6]); drawn(pen, u, '#3b2a1e', 3, [x - wide, foot], [x, foot + 2 * u], [x + wide, foot]);
}
/** Lines to write on, with a red one at the side. */
function listed(pen, { L, T, W, H, u, flat }) {
  pen.fillStyle = 'rgb(70 120 190 / .3)'; for (let y = T + H * 0.09; y < T + H * (flat ? 0.52 : 1); y += 46 * u) pen.fillRect(L, y, flat ? W : W * 0.48, 1.6 * u); pen.fillStyle = 'rgb(210 60 60 / .45)'; pen.fillRect(L + 52 * u, T, 2 * u, flat ? H * 0.52 : H);
}
/** Dashed lines to cut along, and scissors. */
function cut(pen, { L, T, W, H, u, flat }) {
  const x = L + W * (flat ? 0.03 : 0.02), y = T + H * (flat ? 0.05 : 0.05), ww = W * (flat ? 0.94 : 0.46) / 3, hh = H * (flat ? 0.477 : 0.79) / 3; pen.setLineDash([9 * u, 7 * u]); pen.strokeStyle = '#8b8375'; pen.lineWidth = 2 * u; pen.beginPath(); for (let i = 0; i <= 3; i++) { pen.moveTo(x + i * ww, y); pen.lineTo(x + i * ww, y + 3 * hh); pen.moveTo(x, y + i * hh); pen.lineTo(x + 3 * ww, y + i * hh); } pen.stroke(); pen.setLineDash([]);
  pen.save(); pen.translate(x + ww, y + hh * 0.35); pen.strokeStyle = '#4a4e58'; pen.lineWidth = 4 * u; for (const d of [-1, 1]) { pen.beginPath(); pen.ellipse(d * 9 * u, -21 * u, 7 * u, 9 * u, 0, 0, 7); pen.moveTo(d * 5 * u, -13 * u); pen.lineTo(-d * 7 * u, 22 * u); pen.stroke(); } pen.restore();
}
