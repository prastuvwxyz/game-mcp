// A part of a game that plays already: people say where they come from, and some of them lie. What can be seen of them
// fits or does not, and a sign alone may deceive. Copy it, change words, numbers and picture, keep the choice. A gate,
// a border, an inn, a masked ball, a ward of patients. Guide: parts.
//
//   const it = doubt({ seed: 7, questions: 9 });     // questions: from the part before
//   step(it, { finger, held, pressed });             // 60 times a second; finger: { x, y } or null; Sets of KeyboardEvent.code
//   draw(it, pen);                                   // a 2D canvas, 390 wide and 700 high
//   if (it.over) next(it.kept, it.hurt, it.fooled);  // hurt: honest ones sent away; fooled: liars let in, who are inside now
//
// The choice: believe, send away, or spend one of few questions; and for whom, as some have much to give and to take.

const PLACES = {
  harbour: { coat: 'wet', shoes: 'sandy', bag: 'net', hands: 'rough' },
  hills: { coat: 'dusty', shoes: 'muddy', bag: 'basket', hands: 'stained' },
  town: { coat: 'dry', shoes: 'clean', bag: 'case', hands: 'soft' },
};
const FITS = 0.6;                                                 // so often a sign tells where somebody was
const BUTTONS = { in: [14, 612, 114, 70], ask: [138, 612, 114, 70], away: [262, 612, 114, 70] };
const KEYS = { Enter: 'in', Space: 'ask', Escape: 'away', Digit1: 'in', Digit2: 'ask', Digit3: 'away' };

const roll = it => { it.dice = it.dice * 48271 % 2147483647; return it.dice / 2147483647; };
const pick = (it, list) => list[Math.floor(roll(it) * list.length)];
const other = (it, name) => pick(it, Object.keys(it.places).filter(place => place !== name));

/** `places`: your own, each with the same four signs. */
export function doubt({ seed = 1, people = 9, questions = 9, places = PLACES } = {}) {
  const it = { places, dice: Math.floor(Math.abs(seed)) % 2147483646 + 1, kept: 0, hurt: 0, fooled: 0, questions, line: [], wait: 0, says: '', over: false, finger: true };
  for (let i = 0; i < 5; i++) roll(it);
  const marks = Object.keys(Object.values(places)[0]);
  for (let i = 0; i < people; i++) {
    const from = pick(it, Object.keys(places)), lies = roll(it) < 0.45;
    const signs = Object.fromEntries(marks.map(sign => [sign, places[roll(it) < FITS ? from : other(it, from)][sign]]));
    it.line.push({ claims: lies ? other(it, from) : from, lies, worth: pick(it, [1, 2, 3, 6, 9]), signs, seen: [pick(it, marks)] });
  }
  greet(it);
  return it;
}

function greet(it) {
  if (it.line.length) it.says = `"I come from the ${it.line[0].claims}."`; else it.over = true;
}

export function act(it, what) {
  const who = it.line[0];
  if (it.over || it.wait) return;
  if (what === 'ask') {
    const hidden = Object.keys(who.signs).filter(sign => !who.seen.includes(sign));
    if (!it.questions || !hidden.length) { it.says = it.questions ? 'There is no more to see.' : 'No more questions today.'; return; }
    it.questions--; who.seen.push(pick(it, hidden)); it.says = `"Look then: my ${who.seen.at(-1)}."`;
    return;
  }
  if (what === 'in') {
    it.kept += who.lies ? -who.worth : who.worth; it.fooled += Number(who.lies);
    it.says = who.lies ? `A liar! ${who.worth} are gone.` : `Honest. ${who.worth} for the house.`;
  } else {
    it.kept += who.lies ? 1 : -1; it.hurt += Number(!who.lies);
    it.says = who.lies ? 'He runs. It was a lie.' : 'It was true. He will tell others.';
  }
  it.wait = 70;
}

export function step(it, { finger = null, pressed = new Set() } = {}) {
  if (it.wait && !--it.wait) { it.line.shift(); greet(it); }
  for (const code of pressed) if (KEYS[code]) act(it, KEYS[code]);
  // A finger that is still down from the part before does not count.
  if (finger && !it.finger) for (const [name, [x, y, w, h]] of Object.entries(BUTTONS)) if (finger.x >= x && finger.x <= x + w && finger.y >= y && finger.y <= y + h) act(it, name);
  it.finger = Boolean(finger);
}

export function draw(it, pen) {
  const text = (says, x, y, size = 17, colour = '#eee', align = 'center') => { pen.fillStyle = colour; pen.font = `${size}px sans-serif`; pen.textAlign = align; pen.fillText(says, x, y); };
  const box = (x, y, w, h, colour) => { pen.fillStyle = colour; pen.fillRect(x, y, w, h); };
  const who = it.line[0];
  box(0, 0, 390, 700, '#23262d');
  text(`Kept ${it.kept}`, 60, 32); text(`Questions ${it.questions}`, 195, 32); text(`Waiting ${Math.max(0, it.line.length - 1)}`, 325, 32);
  // What is known of each place, for all to see. That it does not always fit is what makes it hard.
  Object.entries(it.places).forEach(([name, signs], row) => {
    const y = 72 + row * 30;
    box(10, y - 20, 370, 27, who?.claims === name ? '#4a5160' : '#2c3038');
    text(name, 18, y, 15, '#d9c36a', 'left');
    Object.values(signs).forEach((sign, i) => text(sign, 130 + i * 68, y, 14));
  });
  if (!who) { text(it.says, 195, 400, 19); return; }
  box(125, 270, 140, 190, '#64788a');
  pen.beginPath(); pen.arc(195, 228, 44, 0, 7); pen.fillStyle = '#d8b79a'; pen.fill();
  for (const x of [180, 210]) { pen.beginPath(); pen.arc(x, 224, 4, 0, 7); pen.fillStyle = '#222'; pen.fill(); }
  // The purse: how much there is to win and to lose.
  for (let i = 0; i < who.worth; i++) { pen.beginPath(); pen.arc(300 + i % 3 * 24, 300 + Math.floor(i / 3) * 24, 9, 0, 7); pen.fillStyle = '#d9c36a'; pen.fill(); }
  Object.keys(who.signs).forEach((sign, i) => {
    const isSeen = who.seen.includes(sign);
    box(14, 226 + i * 58, 100, 48, isSeen ? '#dcdcdc' : '#363b45');
    text(sign, 64, 244 + i * 58, 13, isSeen ? '#555' : '#8a8f99'); text(isSeen ? who.signs[sign] : '?', 64, 265 + i * 58, 17, isSeen ? '#111' : '#8a8f99');
  });
  text(it.says, 195, 530, 20);
  for (const [name, label] of [['in', 'Let in'], ['ask', 'Ask'], ['away', 'Send away']]) { const [x, y, w, h] = BUTTONS[name]; box(x, y, w, h, it.wait || name === 'ask' && !it.questions ? '#4b505b' : '#dcdcdc'); text(label, x + w / 2, y + 42, 18, '#1d1f24'); }
}
