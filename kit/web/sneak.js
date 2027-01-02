// A part of a game that plays already: fetch things behind the back of somebody who turns around. Running is loud:
// he turns sooner and with less warning. Whoever moves while he looks is seen, unless a box hides them. Copy it, change words, numbers
// and picture, keep the choice. A cook who steals cake, a child out of bed, a mouse, a thief. Guide: parts.
//
//   const it = sneak({ seed: 7, seconds: 45 });
//   step(it, { finger, held, pressed });     // 60 times a second; finger: { x, y } or null; Sets of KeyboardEvent.code
//   draw(it, pen);                           // a 2D canvas, 390 wide and 700 high
//   if (it.over) next(it.kept, it.seen);     // kept: what was brought home; seen: how often, so he is warned the next time
//
// The choice: slow and quiet or quick and loud, and go home now or fetch one more, as all that is carried can be lost.

const HOME = 610, GUARD = { x: 195, y: 70 };
const SLOW = 1.1, FAST = 3;

const roll = it => { it.dice = it.dice * 48271 % 2147483647; return it.dice / 2147483647; };

export function sneak({ seed = 1, seconds = 45, nerves = 0 } = {}) {
  const it = { dice: Math.floor(Math.abs(seed)) % 2147483646 + 1, left: seconds * 60, hero: { x: 195, y: 650, speed: 0 }, bag: [], kept: 0, seen: 0, nerves, guard: 'hums', turn: 150, noise: 0, things: [], boxes: [], says: 'Bring things home. Be still when he looks.', over: false, finger: true };
  for (let i = 0; i < 5; i++) roll(it);
  // The nearer to him, the more it is worth.
  for (const [y, worth] of [[480, 1], [460, 1], [440, 1], [340, 2], [320, 2], [300, 2], [200, 5], [180, 5], [160, 5]]) it.things.push({ x: 40 + roll(it) * 310, y, worth });
  for (const y of [520, 390, 250]) it.boxes.push({ x: 60 + roll(it) * 270, y });
  return it;
}

/** A box between the hero and him. */
export const hidden = it => it.boxes.some(box => Math.abs(box.x - it.hero.x) < 30 && it.hero.y > box.y && it.hero.y < box.y + 62);

/** Where the hero is led: by a finger, near for slow and far for fast, or by the arrows, with Shift to run. */
function lead(it, finger, held) {
  const { hero } = it, on = code => Number(held.has(code));
  let x = on('ArrowRight') - on('ArrowLeft'), y = on('ArrowDown') - on('ArrowUp'), fast = on('ShiftLeft') || on('ShiftRight');
  if (finger && it.led) { x = finger.x - hero.x; y = finger.y - hero.y; fast = Math.hypot(x, y) > 110; }
  const far = Math.hypot(x, y);
  if (!far || finger && it.led && far < 5) { hero.speed = 0; return; }
  hero.speed = (fast ? FAST : SLOW) * (1 - Math.min(0.5, it.bag.length * 0.12));
  hero.x = Math.max(15, Math.min(375, hero.x + x / far * hero.speed));
  hero.y = Math.max(120, Math.min(680, hero.y + y / far * hero.speed));
  if (fast) it.noise = Math.min(1, it.noise + 1 / 75);        // a short dash is forgiven, a long run is not
}

/** He hums, goes quiet for a moment, looks, and hums again. */
function watch(it) {
  it.noise = Math.max(0, it.noise - 1 / 240);
  if (it.guard === 'hums') it.turn -= it.noise;                 // he turns sooner,
  if (--it.turn > 0) return;
  if (it.guard === 'hums') { it.guard = 'quiet'; it.turn = 38 - it.noise * 30; }    // and warns shorter
  else if (it.guard === 'quiet') { it.guard = 'looks'; it.turn = 50 + roll(it) * 60; }
  else { it.guard = 'hums'; it.turn = Math.max(70, 130 + roll(it) * 170 - it.nerves * 25); }
}

export function step(it, { finger = null, held = new Set() } = {}) {
  if (it.over) return;
  if (finger && !it.finger) it.led = true;                      // one that is still down from the part before does not count
  if (!finger) it.led = false;
  it.finger = Boolean(finger);
  watch(it);
  lead(it, finger, held);
  const { hero } = it;
  if (it.guard === 'looks' && hero.speed && hero.y < HOME && !hidden(it)) {
    it.says = it.bag.length ? 'Seen! All you carried is gone.' : 'Seen!';
    it.things.push(...it.bag); it.bag = []; it.seen++; it.nerves++;
    hero.x = 195; hero.y = 650; it.led = false; it.turn = Math.max(it.turn, 40);
  }
  const near = it.things.find(thing => Math.hypot(thing.x - hero.x, thing.y - hero.y) < 24);
  if (near) { it.things.splice(it.things.indexOf(near), 1); it.bag.push(near); it.says = `${sum(it.bag)} in the bag. Heavier now.`; }
  if (hero.y > HOME && it.bag.length) { it.kept += sum(it.bag); it.says = `${sum(it.bag)} brought home.`; it.bag = []; }
  if (!--it.left || !it.things.length && !it.bag.length) it.over = true;
}

const sum = bag => bag.reduce((all, thing) => all + thing.worth, 0);

export function draw(it, pen) {
  const text = (says, x, y, size = 18, colour = '#eee') => { pen.fillStyle = colour; pen.font = `${size}px sans-serif`; pen.textAlign = 'center'; pen.fillText(says, x, y); };
  const disc = (x, y, size, colour) => { pen.beginPath(); pen.arc(x, y, size, 0, 7); pen.fillStyle = colour; pen.fill(); };
  const looks = it.guard === 'looks';
  pen.fillStyle = looks ? '#4a3034' : '#23262d'; pen.fillRect(0, 0, 390, 700);
  pen.fillStyle = '#39424e'; pen.fillRect(0, HOME, 390, 90);
  text(`Home ${it.kept}`, 60, 30); text(`Bag ${sum(it.bag)}`, 195, 30); text(`${Math.ceil(it.left / 60)} s`, 340, 30);
  disc(GUARD.x, GUARD.y, 24, looks ? '#e2b79a' : '#5b4636');
  if (looks) for (const x of [-9, 9]) disc(GUARD.x + x, GUARD.y + 4, 4, '#111');
  if (it.guard === 'hums') text(it.noise > 0.5 ? '♪ ?' : '♪', GUARD.x + 44 + Math.sin(it.left / 9) * 5, GUARD.y - 8, 24);
  for (const thing of it.things) disc(thing.x, thing.y, 7 + thing.worth * 2, '#d9c36a');
  for (const box of it.boxes) { pen.fillStyle = '#7b808a'; pen.fillRect(box.x - 32, box.y - 22, 64, 34); }
  disc(it.hero.x, it.hero.y, 13 + it.bag.length * 2, hidden(it) ? '#7fa6c9' : '#f0f0f0');
  text(it.says, 195, 690, 15);
}
