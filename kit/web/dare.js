// A part of a game that plays already: press three things for all they give, and one push too many loses it. There is no
// bar: each shakes in its own way, and you get to know them. Copy it, change words, numbers and picture, keep the
// choice. Kettles, balloons, cows to milk, engines, beasts to feed, ropes. Guide: parts.
//
//   const it = dare({ seed: 7, seconds: 40 });
//   step(it, { finger, held, pressed });     // 60 times a second; finger: { x, y } or null; Sets of KeyboardEvent.code
//   draw(it, pen);                           // a 2D canvas, 390 wide and 700 high
//   if (it.over) next(it.kept, it.things);   // kept: what was won; things with `cracks`: let them matter in the next part
//
// The choice: one more push, let it settle while you work on another, or take it now. And which one to trust.

const NAMES = ['Ada', 'Bo', 'Cleo'];
const X = [70, 195, 320], Y = 330, TAKE = [0, 560, 130, 80];
const PUSH = ['Digit1', 'Digit2', 'Digit3'], GET = ['KeyQ', 'KeyW', 'KeyE'];

const roll = it => { it.dice = it.dice * 48271 % 2147483647; return it.dice / 2147483647; };

export function dare({ seed = 1, seconds = 40, names = NAMES } = {}) {
  const it = { dice: Math.floor(Math.abs(seed)) % 2147483646 + 1, left: seconds * 60, kept: 0, lost: 0, things: [], says: 'Hold one of them. Take it before it bursts.', over: false, finger: true };
  for (let i = 0; i < 5; i++) roll(it);
  // One is strong, one is weak; one frets long before the end, one says nothing until it is nearly too late.
  const strong = mixed(it, [2, 2.8, 3.8]), frets = mixed(it, [0.35, 0.55, 0.75]);
  it.things = names.map((name, i) => ({ name, strong: strong[i], frets: frets[i], strain: 0, got: 0, limit: 0, cracks: 0, held: false, rest: 0 }));
  it.things.forEach(thing => renew(it, thing));
  return it;
}

function mixed(it, list) {
  const left = [...list];
  return list.map(() => left.splice(Math.floor(roll(it) * left.length), 1)[0]);
}

function renew(it, thing) {
  thing.strain = 0; thing.got = 0; thing.rest = 30;
  thing.limit = thing.strong * (0.85 + roll(it) * 0.3) * (1 - thing.cracks * 0.3);
}

/** How much it shakes, 0 to 1. The only sign there is; each begins at another moment. */
export const shakes = thing => Math.max(0, (thing.strain / thing.limit - thing.frets) / (1 - thing.frets));

export function take(it, i) {
  const thing = it.things[i];
  if (!thing || it.over || thing.got < 0.5) return;
  const worth = Math.round(thing.got);
  it.kept += worth; it.says = `${thing.name}: ${worth} kept`;
  renew(it, thing);
}

export function step(it, { finger = null, held = new Set(), pressed = new Set() } = {}) {
  if (it.over) return;
  const isNew = finger && !it.finger;
  if (isNew) it.grip = finger.y < TAKE[1] - 20 ? X.findIndex(x => Math.abs(x - finger.x) < 62) : -1;
  if (isNew && finger.y >= TAKE[1]) take(it, Math.min(2, Math.floor(finger.x / 130)));
  if (!finger) it.grip = -1;
  it.finger = Boolean(finger);           // one that is still down from the part before does not count
  GET.forEach((code, i) => { if (pressed.has(code)) take(it, i); });
  it.things.forEach((thing, i) => {
    if (thing.rest) { thing.rest--; return; }
    thing.held = thing.cracks < 2 && (it.grip === i || held.has(PUSH[i]));
    if (thing.held) {
      thing.strain += 1 / 60;
      thing.got += (1 + thing.got * 0.45) / 60;             // the longer, the faster: that is what tempts
      if (thing.strain >= thing.limit) burst(it, thing);
    } else thing.strain = Math.max(0, thing.strain - 0.3 / 60);    // it settles, but slowly, and the day is short
  });
  if (!--it.left) { it.things.forEach((_, i) => take(it, i)); it.over = true; }
}

function burst(it, thing) {
  it.lost += Math.round(thing.got); thing.cracks++;
  it.says = thing.cracks < 2 ? `${thing.name} bursts! It holds less from now on.` : `${thing.name} is broken.`;
  renew(it, thing);
}

export function draw(it, pen) {
  const text = (says, x, y, size = 18, colour = '#eee') => { pen.fillStyle = colour; pen.font = `${size}px sans-serif`; pen.textAlign = 'center'; pen.fillText(says, x, y); };
  pen.fillStyle = '#23262d'; pen.fillRect(0, 0, 390, 700);
  text(`Kept ${it.kept}`, 80, 36, 22); text(`${Math.ceil(it.left / 60)} s`, 320, 36, 22);
  text(it.says, 195, 90, 17);
  it.things.forEach((thing, i) => {
    const much = shakes(thing), size = 26 + Math.min(34, thing.got * 4);
    const x = X[i] + Math.sin(it.left * 1.9 + i) * much * 9, y = Y + Math.cos(it.left * 2.3 + i) * much * 5;
    pen.beginPath(); pen.arc(x, y, size, 0, 7);
    pen.fillStyle = thing.cracks > 1 ? '#3b3e46' : thing.held ? '#e0e0e0' : '#a9adb5'; pen.fill();
    pen.strokeStyle = '#23262d'; pen.lineWidth = 3;
    for (let c = 0; c < thing.cracks; c++) { pen.beginPath(); pen.moveTo(x - 14 + c * 22, y - size); pen.lineTo(x - 4 + c * 14, y - 4); pen.lineTo(x - 12 + c * 20, y + 12); pen.stroke(); }
    text(thing.name, X[i], 440, 20); text(`${i + 1}`, X[i], 466, 14, '#8a8f99');
    if (thing.cracks > 1) return;
    pen.fillStyle = thing.got >= 0.5 ? '#dcdcdc' : '#4b505b'; pen.fillRect(X[i] - 54, TAKE[1], 108, 70);
    text(`Take ${Math.round(thing.got)}`, X[i], TAKE[1] + 42, 20, '#1d1f24');
  });
}
