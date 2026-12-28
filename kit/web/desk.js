// What lies on the desk of kit/web/sketch.js.
import { shape } from './brush.js';

export function mug(pen, x, y, r, colour) { pen.fillStyle = 'rgb(20 8 2 / .35)'; pen.beginPath(); pen.arc(x + r * 0.12, y + r * 0.16, r, 0, 7); pen.fill(); for (const [s, c] of [[1, colour], [0.86, '#fff8ea'], [0.8, '#5b3420'], [0.52, '#6d4128']]) { pen.fillStyle = c; pen.beginPath(); pen.arc(x, y, r * s, 0, 7); pen.fill(); } }
export function pencil(pen, x, y, long, lean, colour) { pen.save(); pen.translate(x, y); pen.rotate(lean); const s = long / 260; for (const [a, b, c] of [[0, 26, '#e58f8f'], [26, 38, '#b9bec8'], [38, 220, colour]]) { pen.fillStyle = c; pen.fillRect(a * s, -9 * s, (b - a) * s, 18 * s); } shape(pen, '#efd3a5', [220 * s, -9 * s], [252 * s, 0], [220 * s, 9 * s]); shape(pen, '#33302e', [243 * s, -3 * s], [252 * s, 0], [243 * s, 3 * s]); pen.restore(); }
