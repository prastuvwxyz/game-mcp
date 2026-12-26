// The page: camera, light, dust, sound, input, the loop, and the window.game hook.

import { Shake, Spring, follow } from './feel.js';
import { Input } from './input.js';
import { STEP, flies, start, step, world } from './rules.js';
import { TILE, paintHero, paintLevel, paintSky, sheet } from './paint.js';

const params = new URLSearchParams(location.search), canvas = document.querySelector('canvas'), screen = canvas.getContext('2d');
const card = document.querySelector('#card'), told = document.querySelector('#told'), level = paintLevel();
/** The keeper in one colour, left behind by a dash. */
const [shadow, ink] = sheet(28, 28);
ink.translate(14, 26); paintHero(ink, { ground: false, vx: 7, vy: 0, dashing: true, time: 100, stride: 0, canDash: true }); ink.globalCompositeOperation = 'source-in'; ink.fillStyle = '#8fd0ff'; ink.fillRect(-14, -26, 28, 28);
let pen, small, sky, WIDE = 0, TALL = 0, dark, shade;

let scene = 'title', game = start(), steps = 0, camera = null, bits = [], ghosts = [], scarf = [], stride = 0, look = 0;
const squash = new Spring(1, { speed: 5, bounce: 0.35 }), shake = new Shake({ far: 5 });
const input = new Input({
  left: ['ArrowLeft', 'KeyA', 'pad:left'], right: ['ArrowRight', 'KeyD', 'pad:right'], up: ['ArrowUp', 'KeyW', 'pad:up'], down: ['ArrowDown', 'KeyS', 'pad:down'],
  jump: ['Space', 'KeyZ', 'KeyK', 'pad:a'], dash: ['KeyX', 'ShiftLeft', 'ShiftRight', 'KeyL', 'pad:x', 'pad:rb', 'pad:rt'], start: ['Enter', 'Tap', 'pad:start', 'pad:a'], deep: ['KeyV', 'pad:y'],
});
squash.goal = 1;
const px = x => x * TILE, py = y => (world.height - y) * TILE;

// ---- Sound: short tones, only after the first key
let audio = null;
function tone(from, to, time, { type = 'triangle', loud = 0.12, wait = 0 } = {}) {
  if (!audio) return;
  const at = audio.currentTime + wait, voice = audio.createOscillator(), gain = audio.createGain();
  voice.type = type; voice.frequency.setValueAtTime(from, at); voice.frequency.exponentialRampToValueAtTime(to, at + time);
  gain.gain.setValueAtTime(loud, at); gain.gain.exponentialRampToValueAtTime(0.001, at + time);
  voice.connect(gain).connect(audio.destination); voice.start(at); voice.stop(at + time);
}

// ---- What the rules told, made visible
function puff(x, y, count, color, { speed = 1, up = 0.4, life = 22, size = 2 } = {}) {
  for (let i = 0; i < count; i++) { const way = (i / Math.max(1, count - 1) - 0.5) * 2; bits.push({ x, y, vx: way * speed * (0.6 + (i * 7 % 5) / 8), vy: -up * (0.4 + (i * 3 % 4) / 4), life: life - i % 5, most: life, color, size: size + i % 2 }); }
}
function show(now, hero) {
  const x = px(hero.x + hero.w / 2), y = py(hero.y);
  if (now.jumped) { squash.value = 0.72; puff(x, y, 6, '#e9d3c0', { speed: 0.9 }); tone(260, 520, 0.12); }
  if (now.landed > 5) { squash.value = 1.3; puff(x, y, now.landed > 14 ? 10 : 5, '#e9d3c0', { speed: 1.3, up: 0.3 }); tone(130, 70, 0.07, { type: 'sine', loud: 0.2 }); }
  if (now.dashed) { squash.value = 0.8; shake.add(0.35); puff(x, y - 10, 8, '#bfe6ff', { speed: 0.8, up: 0.6 }); tone(700, 180, 0.16, { type: 'sawtooth', loud: 0.05 }); }
  if (now.found !== null) { const n = game.found.filter(Boolean).length; puff(px(flies[now.found].x + 0.5), py(flies[now.found].y + 0.5), 12, '#ffe58a', { speed: 1.6, up: 1.2, life: 34 }); tone(660 * 1.06 ** n, 660 * 1.06 ** n, 0.12); tone(990 * 1.06 ** n, 990 * 1.06 ** n, 0.2, { wait: 0.08 }); }
  if (now.lit) { puff(px(game.fire.x + 0.5), py(game.fire.y + 0.6), 14, '#ffb45a', { speed: 1.2, up: 1.6, life: 36 }); tone(330, 495, 0.25); }
  if (now.fell) { shake.add(0.7); puff(x, y - 10, 18, '#8fc3ff', { speed: 2.2, up: 1.4, life: 30, size: 3 }); tone(300, 60, 0.35, { type: 'square', loud: 0.06 }); }
  if (now.won) [523, 659, 784, 1047].forEach((f, i) => tone(f, f, 0.3, { wait: i * 0.11 }));
}

function play() {
  if (scene !== 'play') {
    if (input.pressed('start') || (scene === 'title' && input.pressed('jump'))) { game = start(); scene = 'play'; bits = []; ghosts = []; scarf = []; camera = null; }
    steps++; return;
  }
  const stick = input.stick('left'), wasFell = game.gone > 0;
  const now = step(game, {
    x: stick.x || input.held('right') - input.held('left'), y: Math.abs(stick.y) > 0.5 ? -Math.sign(stick.y) : input.held('up') - input.held('down'),
    jump: input.pressed('jump'), held: input.held('jump'), dash: input.pressed('dash'),
  });
  steps++;
  const { hero } = game; show(now, hero);
  if (wasFell && !game.gone) { scarf = []; squash.value = 0.6; }
  stride += Math.abs(hero.vx) * STEP * 3.4;
  if (hero.ground && Math.abs(hero.vx) > 5 && steps % 9 === 0) puff(px(hero.x + 0.3), py(hero.y), 2, '#cdb3a8', { speed: 0.4, up: 0.25, life: 14, size: 1 });
  if (hero.dashing > 0 && steps % 2 === 0) ghosts.push({ x: hero.x, y: hero.y, face: hero.face, left: 14 });
  ghosts = ghosts.filter(it => --it.left > 0);
  bits = bits.filter(it => { it.x += it.vx; it.y += it.vy; it.vy += 0.05; it.vx *= 0.95; return --it.life > 0; });
  squash.update(STEP);
  // The scarf: points on a string that hang and trail behind.
  const neck = { x: px(hero.x + hero.w / 2) - hero.face * 3, y: py(hero.y) - 12 };
  if (!scarf.length) scarf = Array.from({ length: 7 }, (_, i) => ({ x: neck.x - i * hero.face * 2, y: neck.y + i, px: neck.x - i * hero.face * 2, py: neck.y + i }));
  Object.assign(scarf[0], neck);
  for (const [i, p] of scarf.entries()) {
    if (!i) continue;
    const vx = (p.x - p.px) * 0.86, vy = (p.y - p.py) * 0.86, before = scarf[i - 1]; [p.px, p.py] = [p.x, p.y];
    p.x += vx - hero.face * 0.12; p.y += vy + 0.14 + Math.sin(steps * 0.18 + i) * 0.09;
    const dx = p.x - before.x, dy = p.y - before.y, far = Math.hypot(dx, dy) || 1; if (far > 2.6) { p.x = before.x + dx / far * 2.6; p.y = before.y + dy / far * 2.6; }
  }
  if (game.scene === 'won') scene = 'won';
}

// ---- Picture
/** The keeper with the scarf, feet at (x, y) of `on`. Returns where the lantern is. */
function heroPicture(on, x, y) {
  const { hero } = game, [ox, oy] = [x - Math.round(px(hero.x + hero.w / 2)), y - Math.round(py(hero.y))];
  on.lineCap = 'round'; on.strokeStyle = '#e8643c';
  scarf.forEach((p, i) => { if (!i) return; const q = scarf[i - 1]; on.lineWidth = 4 - i * 0.35; on.beginPath(); on.moveTo(Math.round(q.x + ox), Math.round(q.y + oy)); on.lineTo(Math.round(p.x + ox), Math.round(p.y + oy)); on.stroke(); });
  on.save(); on.translate(x, y); on.scale(hero.face * squash.value, 2 - squash.value);
  const lamp = paintHero(on, { ...hero, dashing: hero.dashing > 0, canDash: hero.canDash !== false, time: steps, stride });
  on.restore();
  return { x: x + lamp.x * hero.face, y: y + lamp.y };
}
// The same game with depth: key V, or ?deep. Loaded only then, so the flat game stays small.
let deep = null, built = null;
async function turn(isDeep) {
  if (isDeep && !built) { const { Deep } = await import('./depth.js'); built ??= new Deep(); }
  deep = isDeep ? built : null;
  built?.show(isDeep);
  fit();
}
const glow = (x, y, far, strength) => { const light = shade.createRadialGradient(x, y, 0, x, y, far); light.addColorStop(0, `rgba(0,0,0,${strength})`); light.addColorStop(0.45, `rgba(0,0,0,${strength * 0.55})`); light.addColorStop(1, 'rgba(0,0,0,0)'); shade.fillStyle = light; shade.fillRect(x - far, y - far, far * 2, far * 2); };
const halo = (x, y, far, color) => { const light = pen.createRadialGradient(x, y, 0, x, y, far); light.addColorStop(0, color); light.addColorStop(1, `${color.slice(0, 7)}00`); pen.globalCompositeOperation = 'lighter'; pen.fillStyle = light; pen.fillRect(x - far, y - far, far * 2, far * 2); pen.globalCompositeOperation = 'source-over'; };
function moveCamera() {
  const { hero } = game;
  look = follow(look, scene === 'play' ? hero.face * 26 + hero.vx * 3 : 0, 0.35, STEP);
  const goal = { x: px(hero.x + hero.w / 2) + look - WIDE / 2, y: py(hero.y) - TALL * 0.62 };
  camera ??= { ...goal };
  camera.x = follow(camera.x, goal.x, 0.07, STEP); camera.y = follow(camera.y, goal.y, hero.ground ? 0.1 : 0.22, STEP);
  camera.x = Math.max(0, Math.min(level.width - WIDE, camera.x)); camera.y = Math.min(level.height - TALL, camera.y);
}
function draw() {
  if (deep) { deep.draw({ game, steps, bits, ghosts, shadow, eye: { x: camera.x + WIDE / 2, y: camera.y + TALL * 0.62 }, hero: heroPicture, jolt: shake.update(STEP) }); words(); return; }
  const { hero } = game, jolt = shake.update(STEP), cx = Math.round(camera.x + jolt.x), cy = Math.round(camera.y + jolt.y), at = (x, y) => [Math.round(px(x) - cx), Math.round(py(y) - cy)];
  pen.drawImage(sky.sky, 0, 0);
  for (const { row, speed } of sky.hills) { const x = -Math.round(cx * speed) % row.width, y = Math.round((level.height - TALL - cy) * speed * 0.3); pen.drawImage(row, x, y); pen.drawImage(row, x + row.width, y); }
  const [dx, dy] = at(world.door.x, world.door.y); drawDoor(dx, dy);
  pen.drawImage(level, -cx, -cy);
  shade.globalCompositeOperation = 'source-over'; shade.clearRect(0, 0, WIDE, TALL); shade.fillStyle = 'rgba(32,20,66,0.5)'; shade.fillRect(0, 0, WIDE, TALL); shade.globalCompositeOperation = 'destination-out';
  for (const fire of world.fires) drawFire(...at(fire.x, fire.y), game.fire.x >= fire.x);
  flies.forEach((fly, i) => {
    if (game.found[i]) return;
    const [x, y] = at(fly.x + 0.5, fly.y + 0.5), fx = x + Math.round(Math.sin(steps * 0.05 + i) * 3), fy = y + Math.round(Math.sin(steps * 0.083 + i * 2) * 3), wide = steps % 8 < 4 ? 3 : 2;
    if (x < -40 || x > WIDE + 40) return;
    glow(fx, fy, 34, 0.9); halo(fx, fy, 15, '#ffd86a99'); pen.fillStyle = '#ffffffaa'; pen.fillRect(fx - wide - 1, fy - 3, wide, 2); pen.fillRect(fx + 2, fy - 3, wide, 2); pen.fillStyle = '#ffe58a'; pen.fillRect(fx - 1, fy - 2, 3, 4); pen.fillStyle = '#fffbe0'; pen.fillRect(fx, fy, 1, 2);
  });
  for (const it of ghosts) { const [x, y] = at(it.x + 0.3, it.y); pen.globalAlpha = it.left / 24; pen.save(); pen.translate(x, y); pen.scale(it.face, 1); pen.drawImage(shadow, -14, -26); pen.restore(); pen.globalAlpha = 1; }
  if (!game.gone) {
    const [x, y] = at(hero.x + hero.w / 2, hero.y), lamp = heroPicture(pen, x, y), lx = lamp.x, ly = lamp.y; glow(lx, ly, 84 + Math.sin(steps * 0.13) * 3, 1); halo(lx, ly, 20, '#ffc96a88');
  }
  for (const it of bits) { pen.globalAlpha = Math.min(1, it.life / it.most * 1.6); pen.fillStyle = it.color; pen.fillRect(Math.round(it.x - cx), Math.round(it.y - cy), it.size, it.size); } pen.globalAlpha = 1;
  glow(dx + 8, dy - 12, 46, 0.8);
  pen.drawImage(dark, 0, 0);
  screen.imageSmoothingEnabled = false; screen.drawImage(small, 0, 0, canvas.width, canvas.height);
  words();
}
function words() {
  const count = game.found.filter(Boolean).length;
  write(told, scene === 'title' ? '' : `Fireflies ${count} of ${flies.length}`);
  write(card, { title: '<b>Lantern</b>\nArrows or WASD: walk     Space: jump     X or Shift: dash\nDown and jump: drop through a plank     V: flat or deep\n\nEnter or tap', play: '', won: `<b>${count === flies.length ? 'All home' : 'Home'}</b>\n${count} of ${flies.length} fireflies, ${(game.steps * STEP).toFixed(1)} s, ${game.falls} ${game.falls === 1 ? 'fall' : 'falls'}\n\nEnter or tap: again` }[scene]);
}
const written = new Map(), write = (box, text) => { if (written.get(box) !== text) { written.set(box, text); box.innerHTML = text; } };
function drawDoor(x, y) {
  pen.fillStyle = '#3a2845'; pen.fillRect(x - 3, y - 27, 22, 27); pen.fillRect(x - 1, y - 30, 18, 3); pen.fillStyle = '#ffcf7d'; pen.fillRect(x, y - 24, 16, 24); pen.fillStyle = '#fff0c4'; pen.fillRect(x + 3, y - 21, 10, 21); halo(x + 8, y - 12, 34, '#ffc96a77');
}
function drawFire(x, y, isLit) {
  pen.fillStyle = '#5b3a52'; pen.fillRect(x + 2, y - 3, 12, 3); pen.fillStyle = '#8a5a4a'; pen.fillRect(x + 4, y - 5, 8, 2);
  if (!isLit) return;
  const tall = 10 + Math.round(Math.sin(steps * 0.3) * 2); [['#f0713c', 6, tall], ['#ffb45a', 4, tall - 3], ['#fff0b0', 2, tall - 6]].forEach(([color, wide, high]) => { for (let i = 0; i < high; i++) { const w = Math.max(1, Math.round(wide * (1 - i / high))); pen.fillStyle = color; pen.fillRect(x + 8 - Math.floor(w / 2) + Math.round(Math.sin(steps * 0.2 + i * 0.5) * i / 9), y - 6 - i, w, 1); } });
  glow(x + 8, y - 10, 70, 1); halo(x + 8, y - 10, 26, '#ff9a4888');
}

function fit() {
  // About 17 tiles across on any screen, in whole pixels of the picture.
  const ratio = Math.min(devicePixelRatio, 2); canvas.width = innerWidth * ratio; canvas.height = innerHeight * ratio;
  const zoom = Math.max(1, Math.round(Math.max(canvas.width / 320, canvas.height / 224)));
  WIDE = Math.ceil(canvas.width / zoom); TALL = Math.min(level.height, Math.ceil(canvas.height / zoom));
  [small, pen] = sheet(WIDE, TALL); [dark, shade] = sheet(WIDE, TALL); sky = paintSky(WIDE, TALL); deep?.fit(); camera = null; moveCamera(); draw();
}
function tick() { input.read(); if (input.pressed('deep')) turn(!deep); play(); input.end(); moveCamera(); }

// ---- Input
const wake = () => { audio ??= params.get('manual') === '1' ? null : new AudioContext(); };
addEventListener('keydown', e => { if (['Space', 'ArrowUp', 'ArrowDown'].includes(e.code)) e.preventDefault(); if (!e.repeat) { wake(); input.key(e.code, true); } });
addEventListener('keyup', e => input.key(e.code, false));
addEventListener('blur', () => input.clear());
addEventListener('pointerdown', () => { wake(); if (scene !== 'play') input.hit.add('Tap'); });
for (const button of document.querySelectorAll('button')) {
  button.addEventListener('pointerdown', e => { e.preventDefault(); input.key(button.dataset.key, true); });
  for (const end of ['pointerup', 'pointercancel', 'pointerleave']) button.addEventListener(end, () => input.key(button.dataset.key, false));
}
addEventListener('resize', fit);
fit();
if (params.has('deep')) await turn(true);

if (params.get('manual') !== '1') {
  let last = performance.now(), owed = 0;
  const frame = now => {
    owed += Math.min((now - last) / 1000, 0.25); last = now;
    while (owed >= STEP) { tick(); owed -= STEP; }
    draw(); requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
window.game = {
  get scene() { return scene; },
  get state() { const { hero } = game; return { view: deep ? 'deep' : 'flat', x: +hero.x.toFixed(2), y: +hero.y.toFixed(2), ground: Boolean(hero.ground), canDash: hero.canDash !== false, fireflies: game.found.filter(Boolean).length, falls: game.falls, steps: game.steps }; },
  press(code) { input.hit.add(code); },
  hold(code, on) { if (on) input.down.add(code); else input.down.delete(code); },
  step(n = 1) { for (let i = 0; i < n; i++) tick(); draw(); },
};
