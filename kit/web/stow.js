// A part of a game that plays already: more things come than fit in, they fall where you let go, and a heavy one breaks
// the glass under it. Copy it, change words, numbers and picture, keep the choice. A boat, a suitcase, a fridge, an ark,
// a cart before the flood. Guide: parts.
//
//   const it = stow({ seed: 7, things: 18, names: ['wood', 'iron', 'glass'] });   // plain, heavy, fragile
//   step(it, { finger, held, pressed });     // 60 times a second; finger: { x, y } or null; Sets of KeyboardEvent.code
//   draw(it, pen);                           // a 2D canvas, 390 wide and 700 high
//   if (it.over) next(it.kept, it.inside);   // inside: what came along, with `kind` and `broken`: what can be used now
//
// The choice: what stays behind, as you see the next two; and the good place now, or kept for the glass to come.

const WIDE = 6, HIGH = 5, CELL = 48, LEFT = 51, TOP = 378;
const SHAPES = [[1, 1], [2, 1], [1, 2], [2, 2], [3, 1], [1, 3], [2, 1]];
const KINDS = { wood: 1, iron: 1.6, glass: 2.6 };                  // worth for each square
const LEAVE = [268, 130, 108, 76];

const roll = it => { it.dice = it.dice * 48271 % 2147483647; return it.dice / 2147483647; };
const pick = (it, list) => list[Math.floor(roll(it) * list.length)];

export function stow({ seed = 1, things = 18, names = ['wood', 'iron', 'glass'] } = {}) {
  const it = { names, dice: Math.floor(Math.abs(seed)) % 2147483646 + 1, kept: 0, line: [], inside: [], at: 2, says: 'Drag it over the hold and let go. Tap it to turn.', over: false, finger: true, grip: null };
  for (let i = 0; i < 5; i++) roll(it);
  for (let i = 0; i < things; i++) {
    const [wide, high] = pick(it, SHAPES), kind = pick(it, ['wood', 'wood', 'iron', 'iron', 'glass']);
    it.line.push({ kind, wide, high, worth: Math.round(wide * high * KINDS[kind] * (0.3 + roll(it) * 1.5)) || 1, broken: false });
  }
  return it;
}

const covers = (thing, x, y) => x >= thing.x && x < thing.x + thing.wide && y >= thing.y && y < thing.y + thing.high;
const isFree = (it, thing, x, y) => x >= 0 && x + thing.wide <= WIDE && y + thing.high <= HIGH && !it.inside.some(other => x < other.x + other.wide && other.x < x + thing.wide && y < other.y + other.high && other.y < y + thing.high);

/** How deep this thing falls here, counted from the top; -1 when there is no room. */
export function rests(it, thing, x) {
  let y = -1;
  while (isFree(it, thing, x, y + 1)) y++;
  return y;
}
/** What lies right under it there. */
export const under = (it, thing, x, y) => it.inside.filter(other => Array.from({ length: thing.wide }, (_, i) => x + i).some(column => covers(other, column, y + thing.high)));

export function turn(it) { const thing = it.line[0]; if (thing) [thing.wide, thing.high] = [thing.high, thing.wide]; }

export function leave(it) {
  if (it.over) return;
  it.line.shift(); it.says = 'It stays behind.'; it.over = !it.line.length;
}

export function drop(it, x) {
  const thing = it.line[0];
  if (it.over) return;
  const y = rests(it, thing, x);
  if (y < 0) { it.says = 'No room there. Another place, or leave it.'; return; }
  const broken = thing.kind === 'iron' ? under(it, thing, x, y).filter(other => other.kind === 'glass' && !other.broken) : [];
  for (const other of broken) { other.broken = true; it.kept -= other.worth; }
  it.inside.push(Object.assign(thing, { x, y })); it.kept += thing.worth;
  it.says = broken.length ? `The ${it.names[2]} under it breaks!` : `${thing.worth} on board.`;
  it.line.shift(); it.over = !it.line.length;
}

const column = (thing, x) => Math.max(0, Math.min(WIDE - thing.wide, Math.round((x - LEFT) / CELL - thing.wide / 2)));

export function step(it, { finger = null, pressed = new Set() } = {}) {
  if (it.over) return;
  if (finger && !it.finger) it.grip = { ...finger, moved: false };     // one that is still down from the part before does not count
  if (finger && it.grip) {
    it.grip.moved ||= Math.hypot(finger.x - it.grip.x, finger.y - it.grip.y) > 12;
    it.last = finger; it.at = column(it.line[0], finger.x);
  }
  if (!finger && it.grip) {
    const { x, y } = it.last, [left, top, wide, high] = LEAVE, { moved } = it.grip;
    it.grip = null;
    if (x > left && y > top && x < left + wide && y < top + high) leave(it);
    else if (!moved && y < TOP) turn(it);
    else if (y >= TOP - 40) drop(it, it.at);
  }
  it.finger = Boolean(finger);
  for (const code of pressed) {
    if (it.over) break;
    if (code === 'ArrowLeft') it.at = Math.max(0, it.at - 1);
    if (code === 'ArrowRight') it.at++;
    if (code === 'ArrowUp') turn(it);
    it.at = Math.min(it.at, WIDE - it.line[0].wide);
    if (code === 'Space' || code === 'Enter') drop(it, it.at);
    if (code === 'ArrowDown') leave(it);
  }
}

export function draw(it, pen) {
  const text = (says, x, y, size = 17, colour = '#eee') => { pen.fillStyle = colour; pen.font = `${size}px sans-serif`; pen.textAlign = 'center'; pen.fillText(says, x, y); };
  const box = (x, y, w, h, colour) => { pen.fillStyle = colour; pen.fillRect(x, y, w, h); };
  const shown = (thing, x, y, cell) => {
    box(x + 2, y + 2, thing.wide * cell - 4, thing.high * cell - 4, { wood: '#8a7358', iron: '#68717d', glass: thing.broken ? '#4c5a5e' : '#9fd6de' }[thing.kind]);
    text(thing.broken ? '×' : String(thing.worth), x + thing.wide * cell / 2, y + thing.high * cell / 2 + cell / 8, cell * 0.42, '#15171b');
  };
  box(0, 0, 390, 700, '#23262d');
  text(`On board ${it.kept}`, 80, 34); text(`Still to come ${it.line.length}`, 290, 34);
  text(it.says, 195, 78, 16);
  box(LEFT - 6, TOP, WIDE * CELL + 12, HIGH * CELL + 6, '#3a3f49'); box(LEFT, TOP, WIDE * CELL, HIGH * CELL, '#1a1c21');
  for (const thing of it.inside) shown(thing, LEFT + thing.x * CELL, TOP + thing.y * CELL, CELL);
  text(`${it.names[1]} breaks ${it.names[2]} under it`, 195, 660, 14, '#9aa0ab');
  if (it.over) return;
  const [thing, ...next] = it.line, y = rests(it, thing, it.at);
  box(...LEAVE, '#4b505b'); text('Leave it', LEAVE[0] + 54, LEAVE[1] + 45);
  next.slice(0, 2).forEach((other, i) => shown(other, 16 + i * 86, 130, 26));
  text('next', 90, 116, 13, '#9aa0ab');
  if (y >= 0) { pen.strokeStyle = '#fff'; pen.lineWidth = 2; pen.strokeRect(LEFT + it.at * CELL + 2, TOP + y * CELL + 2, thing.wide * CELL - 4, thing.high * CELL - 4); }
  shown(thing, it.grip ? it.last.x - thing.wide * CELL / 2 : LEFT + it.at * CELL, it.grip ? it.last.y - thing.high * CELL / 2 : 372 - thing.high * CELL, CELL);
}
