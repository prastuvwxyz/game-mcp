// A part of a game that plays already: sell a few things to more guests than you have things, and each has heard what
// the last one paid. Copy it, change words, numbers and picture, keep the choice. Guide: parts.
//
//   const it = haggle({ seed: 7, goods: 4 });            // goods, 3 to 6: from the part before, such as what was repaired
//   step(it, { finger, held, pressed });                 // 60 times a second; finger: { x, y } or null; Sets of KeyboardEvent.code
//   draw(it, pen);                                       // a 2D canvas, 390 wide and 700 high
//   if (it.over) next(it.coins, it.angry);               // angry: guests who left in anger; let them come back later
//
// The choice: take what is offered, ask for more, or send somebody away because a richer one stands behind.

const COATS = { patched: [4, 8], plain: [7, 12], fur: [12, 22] };   // what one in this coat can pay, from and to
const LEAP = 5;                                                     // nobody pays this much more than the last one did
const BUTTONS = { take: [20, 610, 110, 70], ask: [140, 610, 110, 70], away: [260, 610, 110, 70], less: [20, 530, 110, 64], more: [260, 530, 110, 64] };
const KEYS = { Enter: 'ask', Space: 'take', Escape: 'away', ArrowLeft: 'less', ArrowRight: 'more' };

const roll = it => { it.dice = it.dice * 48271 % 2147483647; return it.dice / 2147483647; };
const between = (it, from, to) => from + Math.floor(roll(it) * (to - from + 1));

/** With fewer than twice as many guests as goods, nobody is worth sending away, and the choice is gone. */
export function haggle({ seed = 1, goods = 4, guests = goods * 2, heard = 5 } = {}) {
  const it = { dice: Math.floor(Math.abs(seed)) % 2147483646 + 1, goods, coins: 0, heard, angry: 0, price: heard + 2, line: [], wait: 0, says: '', over: false, finger: true };
  for (let i = 0; i < 5; i++) roll(it);
  const coats = Object.keys(COATS);
  for (let i = 0; i < guests; i++) {
    const coat = coats[Math.min(2, Math.floor(roll(it) * 2.7))];
    it.line.push({ coat, purse: between(it, ...COATS[coat]), patience: between(it, 2, 3), bid: 0, mood: 0, wants: true });
  }
  meet(it);
  return it;
}

/** What the guest in front would pay. Never show it: the face tells. */
export const limit = it => Math.min(it.line[0].purse, it.heard + LEAP);

function meet(it) {
  const guest = it.line[0];
  if (!guest || !it.goods) { it.over = true; return; }
  guest.bid = Math.max(1, Math.round(limit(it) * (0.45 + roll(it) * 0.25)));
  it.price = guest.bid + 3;
  it.says = `I give you ${guest.bid}.`;
}

function leave(it, says) { it.says = says; it.wait = 50; }

function sell(it, price) {
  it.coins += price; it.goods--; it.heard = price;
  it.line[0].mood = 1;
  leave(it, `${price}. Done!`);
}

export function act(it, what) {
  const guest = it.line[0];
  if (it.over || it.wait) return;
  if (what === 'less') it.price = Math.max(guest.bid, it.price - 1);
  if (what === 'more') it.price++;
  if (what === 'take') sell(it, guest.bid);
  if (what === 'away') leave(it, 'Well, then not.');
  if (what !== 'ask') return;
  const most = limit(it), over = it.price - most;
  if (over <= 0) { sell(it, it.price); return; }
  guest.patience -= over > most * 0.5 ? 2 : 1;
  guest.mood = -Math.min(1, 0.3 + over / most);
  guest.wants = over <= 3;                       // the mouth says no, but the eyes stay on the thing: it was close
  if (guest.patience <= 0) { it.angry++; leave(it, 'You rob me!'); return; }
  guest.bid = Math.min(most, guest.bid + Math.max(1, Math.round((most - guest.bid) * 0.4)));
  it.says = `${it.price}? No. ${guest.bid}.`;
  it.price = Math.max(guest.bid + 1, it.price - 1);
}

export function step(it, { finger = null, pressed = new Set() } = {}) {
  if (it.wait && !--it.wait) { it.line.shift(); meet(it); }
  for (const code of pressed) if (KEYS[code]) act(it, KEYS[code]);
  // A finger that is still down from the part before does not count.
  if (finger && !it.finger) for (const [name, [x, y, w, h]] of Object.entries(BUTTONS)) if (finger.x >= x && finger.x <= x + w && finger.y >= y && finger.y <= y + h) act(it, name);
  it.finger = Boolean(finger);
}

export function draw(it, pen) {
  const text = (says, x, y, size = 18, colour = '#eee') => { pen.fillStyle = colour; pen.font = `${size}px sans-serif`; pen.textAlign = 'center'; pen.fillText(says, x, y); };
  const box = (x, y, w, h, colour) => { pen.fillStyle = colour; pen.fillRect(x, y, w, h); };
  const coat = { patched: '#6b6258', plain: '#64788a', fur: '#a5823f' };
  box(0, 0, 390, 700, '#23262d');
  text(`Coins ${it.coins}`, 70, 34); text(`To sell ${it.goods}`, 195, 34); text(`Last paid ${it.heard}`, 318, 34);
  // Those who wait can be seen: whom to keep a thing for?
  it.line.slice(1, 4).forEach((guest, i) => { box(262 + i * 42, 104, 32, 60, coat[guest.coat]); pen.beginPath(); pen.arc(278 + i * 42, 90, 14, 0, 7); pen.fillStyle = '#d8b79a'; pen.fill(); });
  if (it.line.length > 4) text(`+${it.line.length - 4}`, 350, 190, 15);
  const guest = it.line[0];
  if (guest) {
    box(95, 300, 160, 150, coat[guest.coat]);
    pen.beginPath(); pen.arc(175, 245, 66, 0, 7); pen.fillStyle = '#d8b79a'; pen.fill();
    const down = guest.wants ? 9 : -3, aside = guest.wants ? 5 : -11;
    for (const x of [150, 200]) {
      pen.beginPath(); pen.arc(x, 235, 12, 0, 7); pen.fillStyle = '#fff'; pen.fill();
      pen.beginPath(); pen.arc(x + aside * 0.6, 235 + down * 0.6, 5, 0, 7); pen.fillStyle = '#222'; pen.fill();
    }
    pen.strokeStyle = '#4a3325'; pen.lineWidth = 4;
    pen.beginPath(); pen.moveTo(150, 275); pen.quadraticCurveTo(175, 275 + guest.mood * 18, 200, 275); pen.stroke();
    pen.beginPath(); pen.moveTo(136, 214 + guest.mood * 4); pen.lineTo(162, 214 - guest.mood * 7); pen.moveTo(214, 214 + guest.mood * 4); pen.lineTo(188, 214 - guest.mood * 7); pen.stroke();
  }
  box(0, 440, 390, 260, '#3a3f49'); box(165, 408, 60, 42, '#c9c9c9');
  text(it.says, 195, 484, 22);
  if (it.over) return;
  const words = { take: `Take ${guest?.bid}`, ask: `Ask ${it.price}`, away: 'Send away', less: '−', more: '+' };
  for (const [name, [x, y, w, h]] of Object.entries(BUTTONS)) { box(x, y, w, h, it.wait ? '#4b505b' : '#dcdcdc'); text(words[name], x + w / 2, y + h / 2 + 7, name.length === 4 && name !== 'take' && name !== 'away' ? 30 : 18, '#1d1f24'); }
  text(String(it.price), 195, 574, 34);
}
