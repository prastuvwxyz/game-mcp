// Surfaces that were used: painted once on a canvas, laid over walls, floors and tables of three.js.
import * as THREE from 'three';

/** Worn stuff: `paint(pen, size, dice)` on a square, laid `many` times over the thing. */
export function worn(colour, paint, { many = 1, size: px = 256, seed = 7 } = {}) {
  const canvas = document.createElement('canvas'), pen = canvas.getContext('2d'); let a = seed; const dice = () => (a = a * 48271 % 2147483647) / 2147483647;
  canvas.width = canvas.height = px; pen.fillStyle = colour; pen.fillRect(0, 0, px, px); paint?.(pen, px, dice);
  for (let i = 0; i < px * 9; i++) { pen.fillStyle = `rgb(${dice() < 0.5 ? '0 0 0' : '255 240 210'} / ${dice() * 0.07})`; pen.fillRect(dice() * px, dice() * px, 1 + dice() * 2, 1 + dice() * 2); }
  const it = new THREE.CanvasTexture(canvas); it.colorSpace = THREE.SRGBColorSpace; it.wrapS = it.wrapT = THREE.RepeatWrapping; it.repeat.set(many, many); it.anisotropy = 4; return it;
}

/** For `worn`: a table or a floor of wood. */
export const planks = (pen, px, dice) => { for (let i = 0; i < 4; i++) { const y = i * px / 4; pen.fillStyle = `rgb(20 10 4 / ${0.1 + dice() * 0.3})`; pen.fillRect(0, y, px, px / 4); pen.fillStyle = 'rgb(0 0 0 / .7)'; pen.fillRect(0, y, px, 2); for (let k = 0; k < 14; k++) { pen.strokeStyle = `rgb(10 4 0 / ${dice() * 0.35})`; pen.beginPath(); const at = y + dice() * px / 4; pen.moveTo(0, at); pen.bezierCurveTo(px * 0.3, at + dice() * 8, px * 0.6, at - dice() * 8, px, at); pen.stroke(); } }
  for (const [x, y, r] of [[0.7, 0.3, 0.09], [0.2, 0.75, 0.07]]) { pen.strokeStyle = 'rgb(20 6 2 / .4)'; pen.lineWidth = 3; pen.beginPath(); pen.arc(px * x, px * y, px * r, 0, 5.6); pen.stroke(); } };

/** Tiles with dark joints, one of them broken; and a wall, painted up to the shoulder, with what ran down it. */
export const tiles = (pen, px, dice) => { const n = 4, s = px / n; for (let i = 0; i < n * n; i++) { pen.fillStyle = `rgb(0 0 0 / ${dice() * 0.22})`; pen.fillRect(i % n * s, Math.floor(i / n) * s, s, s); } pen.strokeStyle = 'rgb(0 0 0 / .55)'; pen.lineWidth = 3; for (let i = 0; i <= n; i++) { pen.beginPath(); pen.moveTo(i * s, 0); pen.lineTo(i * s, px); pen.moveTo(0, i * s); pen.lineTo(px, i * s); pen.stroke(); } pen.lineWidth = 1.5; pen.beginPath(); pen.moveTo(s * 1.1, s * 2); pen.lineTo(s * 1.5, s * 2.5); pen.lineTo(s * 1.4, s * 3); pen.moveTo(s * 1.5, s * 2.5); pen.lineTo(s * 2, s * 2.7); pen.stroke(); stains(pen, px, dice, 5); };
export const paintedWall = (lower, line) => (pen, px, dice) => { pen.fillStyle = lower; pen.fillRect(0, px * 0.55, px, px * 0.45); pen.fillStyle = line; pen.fillRect(0, px * 0.54, px, px * 0.018); pen.fillStyle = 'rgb(0 0 0 / .45)'; pen.fillRect(0, px * 0.95, px, px * 0.05);
  for (let i = 0; i < 16; i++) { const x = dice() * px, y = dice() * px * 0.5, long = dice() * px * 0.5, g = pen.createLinearGradient(0, y, 0, y + long); g.addColorStop(0, 'rgb(30 18 8 / .3)'); g.addColorStop(1, 'transparent'); pen.fillStyle = g; pen.fillRect(x, y, 2 + dice() * 9, long); }
  for (let i = 0; i < 9; i++) { pen.fillStyle = 'rgb(58 52 44 / .8)'; pen.beginPath(); const x = dice() * px, y = px * (0.1 + dice() * 0.8), r = 4 + dice() * 14; for (let k = 0; k < 9; k++) pen.lineTo(x + Math.cos(k * 0.7) * r * (0.5 + dice()), y + Math.sin(k * 0.7) * r * (0.4 + dice() * 0.8)); pen.fill(); } };
export const stains = (pen, px, dice, many) => { for (let i = 0; i < many; i++) { const x = dice() * px, y = dice() * px, r = px * (0.05 + dice() * 0.16), g = pen.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, 'rgb(18 8 4 / .4)'); g.addColorStop(0.8, 'rgb(18 8 4 / .25)'); g.addColorStop(1, 'transparent'); pen.fillStyle = g; pen.fillRect(x - r, y - r, 2 * r, 2 * r); } };
