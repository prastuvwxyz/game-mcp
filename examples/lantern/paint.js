// The picture: painted once from the map, in small pixels. The rules know nothing of this file.

import { quarters } from './map.js';
import { random } from './make.js';
import { world } from './rules.js';

export const TILE = 16;
const dice = random(3), HALF = TILE / 2, EARTH = new Set(['earth', 'up', 'down', 'up1', 'up2', 'down1', 'down2']);
const INK = { dirt: '#5b3a52', deep: '#472c47', stone: '#75506a', grass: '#6fae74', light: '#a5d67e', under: '#3f6f66', wood: '#a86f4a', plank: '#d59b62', dark: '#6b4238' };
export const sheet = (width, height) => { const it = document.createElement('canvas'); it.width = width; it.height = height; return [it, it.getContext('2d')]; };

/** The whole level as one picture. Each earth tile is put together from four quarters, so only five kinds are drawn. */
export function paintLevel(hasThorns = true) {
  const [picture, pen] = sheet(world.width * TILE, world.height * TILE);
  // For joining, a slope is earth too. Rows go down here, as in a picture.
  const map = { tile: (x, y) => (x < 0 || x >= world.width || y >= world.height ? null : EARTH.has(world.tile(x, world.height - 1 - y)) ? 'earth' : 'air') };
  const dot = (color, x, y, w = 1, h = 1) => { pen.fillStyle = color; pen.fillRect(x, y, w, h); };
  for (let y = 0; y < world.height; y++) for (let x = 0; x < world.width; x++) {
    const kind = world.tile(x, world.height - 1 - y), px = x * TILE, py = y * TILE, shape = world.shapes[kind];
    if (kind === 'plank') {
      dot(INK.dark, px, py + 1, TILE, 5); dot(INK.wood, px, py, TILE, 4); dot(INK.plank, px, py, TILE, 2); dot(INK.dark, px + 7, py, 1, 4);
      if (world.tile(x - 1, world.height - 1 - y) !== 'plank' || world.tile(x + 1, world.height - 1 - y) !== 'plank') dot(INK.dark, px + 6, py + 5, 3, 4);
    }
    if (!EARTH.has(kind)) continue;
    const top = i => (Array.isArray(shape) ? Math.round((1 - shape[0] - (shape[1] - shape[0]) * (i + 0.5) / TILE) * TILE) : 0);
    for (let i = 0; i < TILE; i++) dot(INK.dirt, px + i, py + top(i), 1, TILE - top(i));
    for (let n = 0; n < 5; n++) { const i = dice.whole(1, 13), j = dice.whole(5, 14); if (j > top(i) + 3) dot(dice() < 0.6 ? INK.deep : INK.stone, px + i, py + j, dice.whole(1, 3), 1); }
    if (Array.isArray(shape)) { for (let i = 0; i < TILE; i++) grass(dot, px + i, py + top(i)); continue; }
    quarters(map, x, y).forEach((quarter, i) => {
      const right = i === 1 || i === 2, low = i > 1, qx = px + (right ? HALF : 0), qy = py + (low ? HALF : 0), edge = right ? qx + HALF - 1 : qx;
      if (quarter === 'side' || quarter === 'outer') { dot(INK.deep, right ? edge - 1 : edge, qy, 2, HALF); dot(INK.stone, right ? edge - 2 : edge + 2, qy + dice.whole(1, 5), 1, 2); }
      if (quarter === 'level' || quarter === 'outer') { if (low) dot(INK.deep, qx, qy + HALF - 2, HALF, 2); else for (let k = 0; k < HALF; k++) grass(dot, qx + k, qy); }
      if (quarter === 'inner' && !low) dot(INK.under, right ? qx + HALF - 3 : qx, qy, 3, 2);
      if (quarter === 'outer') pen.clearRect(edge, low ? qy + HALF - 1 : qy, 1, 1);
    });
  }
  if (hasThorns) for (const { x, y } of world.thorns) thorns(dot, x * TILE, (world.height - 1 - y) * TILE);
  return picture;
}
function grass(dot, x, y) {
  const long = dice.whole(3, 5);
  dot(INK.under, x, y, 1, long + 1); dot(INK.grass, x, y, 1, long); dot(INK.light, x, y, 1, 1);
  if (dice() < 0.22) dot(INK.grass, x, y - dice.whole(1, 3), 1, 3);
}
function thorns(dot, x, y) {
  for (const [at, tall] of [[1, 8], [5, 11], [9, 7], [12, 10]]) for (let i = 0; i < tall; i++) { const wide = Math.ceil((tall - i) / 4); dot(i > tall - 3 ? '#ffd0c2' : '#c64f6b', x + at + Math.floor((3 - wide) / 2), y + TILE - 1 - i, wide, 1); }
}

/** Dusk, a low sun and three rows of hills, each slower than the one before it. */
export function paintSky(width, height) {
  const [sky, pen] = sheet(width, height), bands = ['#2a2150', '#3d2a63', '#5a3673', '#80447c', '#ab567c', '#d6717a', '#f0967a', '#fbbf86'];
  bands.forEach((color, i) => { pen.fillStyle = color; pen.fillRect(0, Math.round(height * i / bands.length * 0.86), width, height); });
  pen.fillStyle = '#ffe3a8'; pen.beginPath(); pen.arc(width * 0.7, height * 0.66, 17, 0, 7); pen.fill();
  pen.fillStyle = '#fff'; for (let i = 0; i < 40; i++) pen.fillRect(dice.whole(0, width), dice.whole(0, height * 0.38), 1, 1);
  const hills = [['#8c4d7e', 0.56, 26, 0.12], ['#623c70', 0.68, 20, 0.25], ['#43305f', 0.82, 14, 0.42]].map(([color, at, tall, speed], n) => {
    const [row, brush] = sheet(width * 2, height); brush.fillStyle = color;
    for (let x = 0; x < width * 2; x++) { // whole waves only, so the end meets the beginning
      const turn = x / width * Math.PI, y = height * at - tall * (0.5 * Math.sin(turn * 3 + n * 2) + 0.35 * Math.sin(turn * 7 + n) + 0.15 * Math.sin(turn * 17));
      brush.fillRect(x, Math.round(y), 1, height);
      if (n === 2 && x % 9 === 0) { const high = dice.whole(9, 20); for (let i = 0; i < high; i++) { const wide = Math.ceil(i / 2.6); brush.fillRect(x - wide, Math.round(y) - high + i + 3, wide * 2 + 1, 1); } }
    }
    return { row, speed };
  });
  return { sky, hills };
}

/** The keeper, 10 by 21 pixels, drawn from what the rules say. `pen` stands between the feet and looks to the right. */
export function paintHero(pen, { ground, vx, vy, dashing, time, stride, canDash }) {
  const dot = (color, x, y, w, h) => { pen.fillStyle = color; pen.fillRect(Math.round(x), Math.round(y), w, h); }, isFast = Math.abs(vx) > 1;
  const swing = ground ? (isFast ? Math.sin(stride) : 0) : vy > 0 ? 0.9 : -0.5, bob = ground ? (isFast ? Math.abs(Math.cos(stride)) * 1.6 : Math.sin(time * 0.06) * 0.6) : 0, lean = dashing ? 3 : isFast ? 1 : 0;
  for (const way of [-1, 1]) { const lift = ground && isFast ? Math.max(0, Math.cos(stride) * way) * 2.5 : ground ? 0 : way > 0 ? 3 : 1; dot('#2b2140', way * 2 - 1.5 + swing * way * 3, -5 - lift, 3, 5); dot('#1b1530', way * 2 - 1.5 + swing * way * 3, -1 - lift, 4, 1); }
  const y = -bob;
  for (let i = 0; i < 9; i++) { const wide = 5 + Math.floor(i / 2); dot(i < 7 ? '#3f6ea8' : '#2f4f86', -wide / 2 - (8 - i) * -lean / 8 - 0.5, y - 13 + i, wide + 1, 1); } // cloak
  dot('#4c82c0', -4 + lean, y - 20, 9, 8); dot('#4c82c0', -3 + lean, y - 21, 7, 1); dot('#3f6ea8', -5 + lean, y - 17, 2, 5); dot('#3f6ea8', -6 + lean, y - 20, 2, 2); // hood
  dot('#ffdcb5', 0 + lean, y - 18, 5, 5); if (time % 190 > 6) { dot('#2b2140', 1 + lean, y - 16, 1, 2); dot('#2b2140', 4 + lean, y - 16, 1, 2); } dot('#f2a48c', 2 + lean, y - 14, 1, 1);
  const hang = ground ? -swing * 1.5 : vy > 0 ? -2 : 3, [lx, ly] = [6 + lean, y - 9 - Math.max(0, hang)]; // the lantern swings against the step
  dot('#3f6ea8', 2 + lean, y - 11, 4, 2); dot('#6b4238', lx - hang, ly + 1, 1, 2); dot('#6b4238', lx - 1 - hang, ly + 3, 4, 1); dot(canDash ? '#ffe28a' : '#8fb4d8', lx - 1 - hang, ly + 4, 4, 4); dot('#6b4238', lx - 1 - hang, ly + 8, 4, 1);
  return { x: lx + 1 - hang, y: ly + 6 }; // where the light is
}
