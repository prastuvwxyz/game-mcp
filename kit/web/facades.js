// The surfaces of a city at night, painted on a canvas: walls with windows, some of them lit, and a street with its lines.
import * as THREE from 'three';

export const dice = seed => () => (seed = seed * 48271 % 2147483647) / 2147483647;

/** Two pictures: the wall, and what shines in it. */
export function windows(roll) { // 8 by 16 of them: most are dark, the lit ones are not all alike
  const make = () => { const it = document.createElement('canvas'); it.width = 256; it.height = 512; return [it, it.getContext('2d')]; }, [face, pen] = make(), [light, glow] = make(); pen.fillStyle = '#fff'; pen.fillRect(0, 0, 256, 512); glow.fillStyle = '#000'; glow.fillRect(0, 0, 256, 512);
  for (let y = 0; y < 16; y++) for (let x = 0; x < 8; x++) { const isLit = roll() < 0.42, a = x * 32 + 6, b = y * 32 + 7; pen.fillStyle = '#39404f'; pen.fillRect(a, b, 20, 18); pen.fillStyle = 'rgb(0 0 0 / .25)'; pen.fillRect(a - 2, b + 18, 24, 3); if (isLit) { glow.fillStyle = ['#ffc56e', '#ffd99a', '#8fd6ff', '#ff9ad0'][Math.floor(roll() * roll() * 4)]; glow.globalAlpha = 0.45 + roll() * 0.55; glow.fillRect(a, b, 20, 18); glow.globalAlpha = 1; if (roll() < 0.4) { glow.fillStyle = 'rgb(0 0 0 / .5)'; glow.fillRect(a, b, 20, 5 + roll() * 9); } } }
  return [face, light].map(it => { const map = new THREE.CanvasTexture(it); map.wrapS = map.wrapT = THREE.RepeatWrapping; map.colorSpace = THREE.SRGBColorSpace; map.anisotropy = 4; return map; });
}

export function road(pitch, wide) { // one block with half a street on each side
  const px = 1024, s = px / pitch, it = document.createElement('canvas'), pen = it.getContext('2d'), half = wide / 2 * s, roll = dice(5); it.width = it.height = px; pen.fillStyle = '#20222c'; pen.fillRect(0, 0, px, px);
  for (let i = 0; i < 900; i++) { pen.fillStyle = `rgb(${roll() < 0.5 ? '0 0 0' : '120 125 150'} / ${roll() * 0.12})`; pen.fillRect(roll() * px, roll() * px, 4 + roll() * 40, 2 + roll() * 5); }
  const walk = 3 * s; pen.fillStyle = '#4b4d5c'; pen.fillRect(half, half, px - half * 2, px - half * 2); pen.fillStyle = '#33343f'; pen.fillRect(half + walk, half + walk, px - (half + walk) * 2, px - (half + walk) * 2); pen.strokeStyle = '#6a6c7d'; pen.lineWidth = 3; pen.strokeRect(half, half, px - half * 2, px - half * 2);
  pen.fillStyle = '#e8b83a'; for (const at of [0, px - 4]) { pen.fillRect(at, half + 20, 4, px - half * 2 - 40); pen.fillRect(half + 20, at, px - half * 2 - 40, 4); } pen.fillStyle = '#c9ccd8'; for (let i = 0; i < 9; i++) for (const lane of [half / 2, px - half / 2]) { const a = half + 30 + i * (px - half * 2 - 60) / 9; pen.fillRect(lane - 2, a, 4, 34); pen.fillRect(a, lane - 2, 34, 4); }
  for (let i = 0; i < 6; i++) for (const [x, y, w, h] of [[8 + i * half / 6, half + 2, half / 11, 24], [px - half + 8 + i * half / 6, px - half - 26, half / 11, 24], [half + 2, 8 + i * half / 6, 24, half / 11], [px - half - 26, px - half + 8 + i * half / 6, 24, half / 11]]) pen.fillRect(x, y, w, h);
  const map = new THREE.CanvasTexture(it); map.colorSpace = THREE.SRGBColorSpace; map.wrapS = map.wrapT = THREE.RepeatWrapping; map.anisotropy = 8; return map;
}

/** Eight shops in a row, lit from inside: shelves, a door, who stands there, a name in light. */
export function shops(roll) {
  const it = document.createElement('canvas'), pen = it.getContext('2d'), W = 256, H = 190, names = ['BAR', '24H', 'NOODLE', 'HOTEL', 'VINYL', 'PAWN', 'PIZZA', 'ARCADE'], tones = ['#ff4f7b', '#ffd27a', '#ff8a3c', '#7fd8ff', '#b884ff', '#ffc04d', '#ff6a4a', '#4dffc3']; it.width = W * 8; it.height = H;
  names.forEach((name, i) => { const x = i * W, tone = tones[i], isShut = i === 5, g = pen.createLinearGradient(0, 40, 0, H); pen.fillStyle = '#14121f'; pen.fillRect(x, 0, W, H); g.addColorStop(0, isShut ? '#1c1a28' : tone); g.addColorStop(1, '#2a1626'); pen.globalAlpha = isShut ? 1 : 0.62; pen.fillStyle = g; pen.fillRect(x + 8, 52, W - 16, H - 64); pen.globalAlpha = 1;
    if (isShut) { pen.strokeStyle = '#2f2c40'; pen.lineWidth = 3; for (let y = 58; y < H - 12; y += 9) { pen.beginPath(); pen.moveTo(x + 8, y); pen.lineTo(x + W - 8, y); pen.stroke(); } } else {
      for (let row = 0; row < 3; row++) for (let k = 0; k < 11; k++) { pen.fillStyle = `rgb(20 8 24 / ${0.35 + roll() * 0.5})`; const high = 8 + roll() * 17; pen.fillRect(x + 16 + k * 14, 88 + row * 32 - high, 10, high); if (!k) pen.fillRect(x + 14, 88 + row * 32, 158, 3); }
      pen.fillStyle = 'rgb(12 5 18 / .85)'; for (let k = 0; k < 2; k++) { const px = x + 40 + roll() * 110; pen.beginPath(); pen.arc(px, 100, 9, 0, 7); pen.fill(); pen.beginPath(); pen.roundRect(px - 13, 110, 26, 70, 8); pen.fill(); } }
    pen.strokeStyle = '#0c0a14'; pen.lineWidth = 7; pen.strokeRect(x + 8, 52, 170, H - 60); pen.strokeRect(x + 186, 52, 60, H - 52); pen.fillStyle = 'rgb(255 255 255 / .07)'; pen.beginPath(); pen.moveTo(x + 60, 52); pen.lineTo(x + 100, 52); pen.lineTo(x + 50, H - 10); pen.lineTo(x + 14, H - 10); pen.fill();
    pen.font = '900 34px system-ui'; pen.textAlign = 'center'; pen.shadowColor = tone; pen.shadowBlur = 16; pen.fillStyle = isShut ? '#4b4760' : '#fff'; pen.fillText(name, x + W / 2, 37); pen.shadowBlur = 0; });
  const map = new THREE.CanvasTexture(it); map.colorSpace = THREE.SRGBColorSpace; map.wrapS = THREE.RepeatWrapping; map.anisotropy = 4; return map;
}
