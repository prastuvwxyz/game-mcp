// A part of a game that plays already: three creatures, and every evening too little for all. Whoever is well gives,
// and each night somebody asks for what one of them gives; whoever is neglected falls ill, and then goes. Copy it, change words, numbers and picture,
// keep the choice. Beasts in winter, plants in a drought, patients, children. Guide: parts.
//
//   const it = tend({ seed: 7, evenings: 7, names: ['Goat', 'Cow', 'Hen'], gives: ['bowl', 'blanket'] });
//   step(it, { finger, held, pressed });     // 60 times a second; finger: { x, y } or null; Sets of KeyboardEvent.code
//   draw(it, pen);                           // a 2D canvas, 390 wide and 700 high
//   if (it.over) next(it.kept, it.beasts);   // beasts: who is `gone`, and how close the others are: they can help later
//
// The choice: who gets it tonight. The one that is asked for now, the one for tomorrow, or the one that will not last;
// they warm each other, so whoever is lost is missed.

const X = [70, 195, 320], HOUSE = 300;
const GIVES = { bowl: [30, 560, 150, 84], blanket: [210, 560, 150, 84] }, SLEEP = [255, 500, 105, 44];
const KEYS = { Digit1: ['bowl', 0], Digit2: ['bowl', 1], Digit3: ['bowl', 2], KeyQ: ['blanket', 0], KeyW: ['blanket', 1], KeyE: ['blanket', 2] };
const MOST = 5;                                                   // so hungry or cold is ill

const roll = it => { it.dice = it.dice * 48271 % 2147483647; return it.dice / 2147483647; };

export function tend({ seed = 1, evenings = 7, things = 4, names = ['Goat', 'Cow', 'Hen'], gives = ['bowl', 'blanket'] } = {}) {
  const it = { labels: { bowl: gives[0], blanket: gives[1] }, dice: Math.floor(Math.abs(seed)) % 2147483646 + 1, evening: 1, evenings, each: things, left: things, kept: 0, frost: [], wanted: [], beasts: [], wait: 0, says: `Take ${gives[0]} or ${gives[1]}, then one of them.`, over: false, finger: true, grip: null };
  for (let i = 0; i < 5; i++) roll(it);
  for (let i = 0; i <= evenings + 1; i++) { it.frost.push(roll(it) < 0.35); it.wanted.push(Math.floor(roll(it) * 3)); }
  const kinds = [{ name: names[0], eats: 1, feels: 1, gives: 2 }, { name: names[1], eats: 2, feels: 1, gives: 3 }, { name: names[2], eats: 1, feels: 2, gives: 3 }];
  while (kinds.length) it.beasts.push({ ...kinds.splice(Math.floor(roll(it) * kinds.length), 1)[0], hunger: 2, cold: 2, ill: false, gone: false });
  return it;
}

export function give(it, what, i) {
  const beast = it.beasts[i];
  if (it.over || it.wait || !beast || beast.gone) return;
  const need = what === 'bowl' ? 'hunger' : 'cold';
  if (!beast[need]) { it.says = `${beast.name} does not want it.`; return; }
  beast[need] = Math.max(0, beast[need] - 2); it.left--;
  it.says = `${beast.name}: ${it.labels[what]}.`;
  if (!it.left) it.wait = 45;
}

/** Whether it is well enough to give something tonight. */
export const isWell = beast => !beast.gone && beast.hunger <= 1 && beast.cold <= 1;

function night(it) {
  const told = [];
  for (const beast of it.beasts.filter(other => !other.gone)) {
    if (isWell(beast)) { beast.ill = false; const got = beast.gives * (it.beasts[it.wanted[it.evening]] === beast ? 6 : 1); it.kept += got; told.push(`${beast.name} gives ${got}`); }
    // They warm each other: an empty place makes it colder for the rest.
    beast.hunger += beast.eats; beast.cold += beast.feels + Number(it.frost[it.evening]) + it.beasts.filter(other => other.gone).length;
    if (Math.max(beast.hunger, beast.cold) <= MOST) continue;
    if (beast.ill) { beast.gone = true; told.push(`${beast.name} is gone`); } else { beast.ill = true; told.push(`${beast.name} is ill`); }
    beast.hunger = Math.min(MOST, beast.hunger); beast.cold = Math.min(MOST, beast.cold);
  }
  it.says = told.join(', ') || 'Nobody was well enough to give.';
  it.evening++; it.left = it.each;
  it.over = it.evening > it.evenings || it.beasts.every(beast => beast.gone);
}

const inside = ({ x, y }, [left, top, wide, high]) => x >= left && x <= left + wide && y >= top && y <= top + high;

export function step(it, { finger = null, pressed = new Set() } = {}) {
  if (it.over) return;
  if (it.wait && !--it.wait) night(it);
  for (const code of pressed) if (KEYS[code]) give(it, ...KEYS[code]);
  if (pressed.has('Enter') && !it.wait) it.wait = 20;
  // A finger that is still down from the part before does not count.
  if (finger && !it.finger) {
    it.grip = Object.keys(GIVES).find(name => inside(finger, GIVES[name])) ?? it.grip;
    if (inside(finger, SLEEP) && !it.wait) it.wait = 20;
  }
  // Dragged there, or one touched after the other.
  if (!finger && it.finger && it.grip && it.at.y < SLEEP[1]) give(it, it.grip, X.findIndex(x => Math.abs(x - it.at.x) < 62));
  if (finger) it.at = finger;
  it.finger = Boolean(finger);
  it.time = (it.time ?? 0) + 1;
}

export function draw(it, pen) {
  const text = (says, x, y, size = 17, colour = '#eee') => { pen.fillStyle = colour; pen.font = `${size}px sans-serif`; pen.textAlign = 'center'; pen.fillText(says, x, y); };
  const box = (x, y, w, h, colour) => { pen.fillStyle = colour; pen.fillRect(x, y, w, h); };
  const disc = (x, y, size, colour) => { pen.beginPath(); pen.arc(x, y, size, 0, 7); pen.fillStyle = colour; pen.fill(); };
  box(0, 0, 390, 700, '#23262d');
  text(`Evening ${Math.min(it.evening, it.evenings)} of ${it.evenings}`, 90, 34); text(`Got ${it.kept}`, 320, 34);
  text(it.frost[it.evening] ? 'Frost tonight' : 'A mild night', 195, 74, 18, it.frost[it.evening] ? '#9fd6de' : '#b9b28f');
  text(it.says, 195, 116, 16);
  it.beasts.forEach((beast, i) => {
    box(X[i] - 58, HOUSE - 130, 116, 220, '#2f343d');
    if (beast.gone) { text('gone', X[i], HOUSE, 17, '#8a8f99'); return; }
    // No bars: thin and open-mouthed when hungry, trembling and blue when cold.
    const x = X[i] + Math.sin(it.time * 1.3 + i) * Math.max(0, beast.cold - 1) * 1.1, wide = 42 - beast.hunger * 5;
    pen.beginPath(); pen.ellipse(x, HOUSE + 20, wide, 34, 0, 0, 7); pen.fillStyle = beast.ill ? '#7d8a6a' : ['#c9a27e', '#c2a48a', '#b3a59a', '#9aa5b0', '#86a3c0', '#74a0cf'][beast.cold]; pen.fill();
    disc(x, HOUSE - 34, 24, '#d8c3a5'); disc(x - 8, HOUSE - 38, 3, '#222'); disc(x + 8, HOUSE - 38, 3, '#222');
    pen.beginPath(); pen.ellipse(x, HOUSE - 23, 7, 1 + beast.hunger * 1.7, 0, 0, 7); pen.fillStyle = '#6b3a32'; pen.fill();
    text(beast.name, X[i], HOUSE + 80, 18);
    if (it.wanted[it.evening] === i) text('★ tonight', X[i], HOUSE - 104, 17, '#e0b64a');
    else if (it.wanted[it.evening + 1] === i && it.evening < it.evenings) text('tomorrow', X[i], HOUSE - 104, 14, '#9a8a5a');
  });
  text(`${it.left} left to give tonight`, 130, 528); box(...SLEEP, '#4b505b'); text('Sleep', SLEEP[0] + 52, 528);
  for (const [name, place] of Object.entries(GIVES)) { box(...place, it.wait ? '#4b505b' : it.grip === name ? '#d9c36a' : '#dcdcdc'); text(it.labels[name], place[0] + 75, place[1] + 48, 20, '#1d1f24'); }
  if (it.grip && it.finger) disc(it.at.x, it.at.y, 26, '#d9c36a');
}
