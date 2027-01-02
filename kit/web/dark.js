// A part of a game that plays already: find what is hidden in the dark. In the dark you hear where it ticks, but not
// well; with the lamp you see, but the lamp burns down and hears nothing. Copy it, change words, numbers and picture,
// keep the choice. A cellar, a wreck, a cave, an attic, a wood at night. Guide: parts.
//
//   const it = dark({ seed: 7, oil: 5 });    // oil: seconds of light, from the part before
//   step(it, { finger, held, pressed });     // 60 times a second; finger: { x, y } or null; Sets of KeyboardEvent.code
//   draw(it, pen);                           // a 2D canvas, 390 wide and 700 high
//   if (it.over) next(it.kept, it.found);
//
// The choice: listen once more, or light the lamp now; and the thing that ticks often, or the one that is worth more.

const TOP = 70, BOTTOM = 660, NARROW = 30, WIDE = 78;
const TICKS = [[100, 1], [110, 1], [120, 1], [170, 2], [180, 2], [190, 2], [290, 5], [310, 5]];      // steps between two ticks, and the worth

const roll = it => { it.dice = it.dice * 48271 % 2147483647; return it.dice / 2147483647; };

export function dark({ seed = 1, seconds = 40, oil = 5 } = {}) {
  const it = { dice: Math.floor(Math.abs(seed)) % 2147483646 + 1, left: seconds * 60, oil: oil * 60, full: oil * 60, kept: 0, found: [], hidden: [], rings: [], lamp: null, hand: { x: 195, y: 365 }, says: 'Hear it tick? Hold a place to light it.', over: false, finger: true };
  for (let i = 0; i < 5; i++) roll(it);
  for (const [every, worth] of TICKS) it.hidden.push({ x: 35 + roll(it) * 320, y: TOP + 35 + roll(it) * (BOTTOM - TOP - 70), every, worth, next: Math.floor(roll(it) * every), lit: 0 });
  return it;
}

/** The lamp opens while it stays in one place, and burns more the wider it is. */
function light(it, at) {
  if (!at || it.oil <= 0) { it.lamp = null; return; }
  const moved = it.lamp ? Math.hypot(at.x - it.lamp.x, at.y - it.lamp.y) : 0;
  const size = it.lamp ? Math.max(NARROW, Math.min(WIDE, it.lamp.size + 0.9 - moved * 0.8)) : NARROW;
  it.lamp = { x: at.x, y: at.y, size };
  it.oil = Math.max(0, it.oil - 0.6 - 1.4 * (size - NARROW) / (WIDE - NARROW));
}

function listen(it) {
  for (const ring of it.rings) ring.age++;
  it.rings = it.rings.filter(ring => ring.age < 50);
  for (const thing of it.hidden) {
    if (thing.next-- > 0) continue;
    thing.next = thing.every;
    // From somewhere near it: who hears it three times knows better.
    if (!it.lamp) it.rings.push({ x: thing.x + (roll(it) - 0.5) * 190, y: thing.y + (roll(it) - 0.5) * 190, worth: thing.worth, age: 0 });
  }
}

function see(it) {
  for (const thing of it.hidden) {
    const isLit = it.lamp && Math.hypot(thing.x - it.lamp.x, thing.y - it.lamp.y) < it.lamp.size;
    thing.lit = isLit ? thing.lit + 1 : 0;
    if (thing.lit < 14) continue;
    it.kept += thing.worth; it.found.push(thing); it.says = `Found: ${thing.worth}`;
  }
  it.hidden = it.hidden.filter(thing => !it.found.includes(thing));
}

export function step(it, { finger = null, held = new Set() } = {}) {
  if (it.over) return;
  if (!finger) it.finger = false;                                  // one that is still down from the part before does not count
  const on = code => Number(held.has(code)), { hand } = it;
  hand.x = Math.max(10, Math.min(380, hand.x + (on('ArrowRight') - on('ArrowLeft')) * 4));
  hand.y = Math.max(TOP, Math.min(BOTTOM, hand.y + (on('ArrowDown') - on('ArrowUp')) * 4));
  const isTouched = finger && !it.finger;
  if (isTouched) Object.assign(hand, { x: finger.x, y: finger.y });
  light(it, isTouched || held.has('Space') ? hand : null);
  listen(it); see(it);
  if (!--it.left || !it.hidden.length || it.oil <= 0) it.over = true;
}

export function draw(it, pen) {
  const text = (says, x, y, size = 17, colour = '#eee') => { pen.fillStyle = colour; pen.font = `${size}px sans-serif`; pen.textAlign = 'center'; pen.fillText(says, x, y); };
  const disc = (x, y, size, colour) => { pen.beginPath(); pen.arc(x, y, size, 0, 7); pen.fillStyle = colour; pen.fill(); };
  pen.fillStyle = '#0b0c10'; pen.fillRect(0, 0, 390, 700);
  if (it.lamp) {
    pen.save(); pen.beginPath(); pen.arc(it.lamp.x, it.lamp.y, it.lamp.size, 0, 7); pen.clip();
    pen.fillStyle = '#5a5138'; pen.fillRect(0, 0, 390, 700);
    pen.fillStyle = '#6b6144'; for (let x = 0; x < 390; x += 52) for (let y = TOP; y < 700; y += 52) pen.fillRect(x + (y / 52 % 2) * 20, y, 30, 30);
    for (const thing of it.hidden) disc(thing.x, thing.y, 8 + thing.worth * 2, '#ffe28a');
    pen.restore();
  }
  // A large slow ring is a large thing. In a game with sound: a deep tick, from its side.
  for (const ring of it.rings) { pen.beginPath(); pen.arc(ring.x, ring.y, 6 + ring.age * (0.3 + ring.worth * 0.16), 0, 7); pen.strokeStyle = `rgba(190, 215, 255, ${0.75 * (1 - ring.age / 50)})`; pen.lineWidth = 1 + ring.worth * 0.7; pen.stroke(); }
  if (!it.lamp) { pen.strokeStyle = '#4b505b'; pen.lineWidth = 2; pen.strokeRect(it.hand.x - 7, it.hand.y - 7, 14, 14); }
  pen.fillStyle = '#1b1d23'; pen.fillRect(0, 0, 390, 50);
  text(`Found ${it.kept}`, 60, 32); text(`${Math.ceil(it.left / 60)} s`, 345, 32);
  pen.fillStyle = '#3a3f49'; pen.fillRect(130, 20, 150, 12); pen.fillStyle = '#e0b64a'; pen.fillRect(130, 20, 150 * it.oil / it.full, 12);
  text(it.says, 195, 688, 15);
}
