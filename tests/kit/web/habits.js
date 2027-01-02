// Kinds of players for the parts of the kit that play already: what does each of them get on average?
import * as haggle from './haggle.js';
import * as dare from './dare.js';
import * as sneak from './sneak.js';

const GAMES = 60;
const mean = play => Math.round(Array.from({ length: GAMES }, (_, i) => play((i + 1) * 7919)).reduce((a, b) => a + b) / GAMES * 10) / 10;

const PRESS = ['Digit1', 'Digit2', 'Digit3'], TAKE = ['KeyQ', 'KeyW', 'KeyE'];

function sells(habit, goods = 4) {
  return mean(seed => {
    const it = haggle.haggle({ seed, goods });
    for (let i = 0; i < 20_000 && !it.over; i++) { if (!it.wait) habit(it, it.line[0]); haggle.step(it); }
    return it.coins;
  });
}
function asks(it, price) {
  while (it.price < price) haggle.act(it, 'more');
  while (it.price > price && it.price > it.line[0].bid) haggle.act(it, 'less');
  haggle.act(it, 'ask');
}
/** Keeps things for the rich, begins high, and goes on only while the eyes stay on the thing. */
function reads(it, guest) {
  const spare = it.line.length > it.goods, isRichBehind = it.line.slice(1, 4).some(other => other.coat === 'fur');
  if (spare && guest.coat !== 'fur' && it.heard >= (guest.coat === 'patched' ? 8 : 11) && (guest.coat === 'patched' || isRichBehind)) return haggle.act(it, 'away');
  if (guest.asked && !(guest.wants && guest.patience > 1)) return haggle.act(it, 'take');
  guest.asked = guest.asked ? Math.max(guest.bid + 1, guest.asked - 2) : Math.max(guest.bid + 1, Math.min({ patched: 7, plain: 10, fur: 17 }[guest.coat], it.heard + 5));
  return asks(it, guest.asked);
}

function dares(habit) {
  return mean(seed => {
    const it = dare.dare({ seed }), own = { at: 0 };
    while (!it.over) { const held = new Set(), pressed = new Set(); habit(it, held, pressed, own); dare.step(it, { held, pressed }); }
    return it.kept;
  });
}
const holds = seconds => (it, held, pressed, own) => {
  for (let i = 0; i < 3 && it.things[own.at].cracks > 1; i++) own.at = (own.at + 1) % 3;
  if (it.things[own.at].strain < seconds) return held.add(PRESS[own.at]);
  pressed.add(TAKE[own.at]); own.at = (own.at + 1) % 3;
};
/** Works on the calmest, lets the others settle, and takes what is large. */
function settles(it, held, pressed) {
  let best = -1, least = 0.5;
  it.things.forEach((thing, i) => {
    if (thing.got >= 9) pressed.add(TAKE[i]);
    if (thing.cracks < 2 && dare.shakes(thing) - thing.got * 0.05 < least) { least = dare.shakes(thing) - thing.got * 0.05; best = i; }
  });
  if (best >= 0) held.add(PRESS[best]);
}

/** `runs` tells when; each stops a quarter of a second after the humming does. */
function sneaks(most, runs) {
  return mean(seed => {
    const it = sneak.sneak({ seed }); let quiet = 0, seen = 0;
    while (!it.over) {
      const { hero } = it, load = it.bag.reduce((all, thing) => all + thing.worth, 0);
      quiet = it.guard === 'hums' ? 0 : quiet + 1;
      const next = it.things.toSorted((a, b) => Math.hypot(a.x - hero.x, a.y - hero.y) - Math.hypot(b.x - hero.x, b.y - hero.y))[0];
      const goal = load >= most || !next || it.left < 240 && load ? { x: hero.x, y: 660 } : next;
      const far = Math.hypot(goal.x - hero.x, goal.y - hero.y) || 1, reach = runs(it) ? Math.max(far, 150) : Math.min(far, 90);
      const isStill = quiet > 14 || it.seen !== seen; seen = it.seen;
      sneak.step(it, { finger: isStill ? null : { x: hero.x + (goal.x - hero.x) / far * reach, y: hero.y + (goal.y - hero.y) / far * reach } });
    }
    return it.kept;
  });
}

export const habits = () => ({
  haggle: {
    nothing: sells(() => {}),
    fixed: { 'takes every offer': sells(it => haggle.act(it, 'take')), 'asks for the most each time': sells(it => asks(it, it.heard + 5)), 'asks for half more': sells((it, guest) => asks(it, Math.round(guest.bid * 1.5))) },
    clever: sells(reads),
  },
  'haggle with six': {
    nothing: sells(() => {}, 6),
    fixed: { 'takes every offer': sells(it => haggle.act(it, 'take'), 6), 'asks for half more': sells((it, guest) => asks(it, Math.round(guest.bid * 1.5)), 6) },
    clever: sells(reads, 6),
  },
  dare: {
    nothing: dares(() => {}),
    fixed: { 'never takes': dares((it, held) => held.add(PRESS[0])), 'counts to one and a half': dares(holds(1.5)), 'counts to two and a half': dares(holds(2.5)) },
    clever: dares(settles),
  },
  sneak: {
    nothing: mean(seed => { const it = sneak.sneak({ seed }); while (!it.over) sneak.step(it); return it.kept; }),
    fixed: { 'always slow': sneaks(6, () => false), 'always runs': sneaks(6, () => true), 'one thing at a time': sneaks(1, it => it.noise < 0.35) },
    clever: sneaks(6, it => it.noise < 0.35),
  },
});
