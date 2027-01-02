// Kinds of players for the parts of the kit that play already: what does each of them get on average?
import * as haggle from './haggle.js';
import * as dare from './dare.js';
import * as sneak from './sneak.js';
import * as doubt from './doubt.js';
import * as stow from './stow.js';
import * as tend from './tend.js';
import * as dark from './dark.js';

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

// ---- doubt: how many of the signs that are seen fit the place?
const SEEN_AT = { harbour: ['wet', 'sandy', 'net', 'rough'], hills: ['dusty', 'muddy', 'basket', 'stained'], town: ['dry', 'clean', 'case', 'soft'] };
const fits = who => who.seen.filter(sign => SEEN_AT[who.claims].includes(who.signs[sign])).length;
const judges = habit => mean(seed => {
  const it = doubt.doubt({ seed });
  for (let i = 0; i < 20_000 && !it.over; i++) { if (!it.wait) habit(it, it.line[0]); doubt.step(it); }
  return it.kept;
});
/** Asks where much can be lost, and weighs each sign. */
function weighs(it, who) {
  const fit = fits(who), not = who.seen.length - fit, yes = 0.55 * 0.6 ** fit * 0.4 ** not, no = 0.45 * 0.2 ** fit * 0.8 ** not, honest = yes / (yes + no);
  if (it.questions && who.seen.length < 4 && who.worth >= 3 && honest > 0.12 && honest < 0.93) return doubt.act(it, 'ask');
  return doubt.act(it, (2 * honest - 1) * (who.worth + 1) > 0 ? 'in' : 'away');
}

// ---- stow
const packs = habit => mean(seed => { const it = stow.stow({ seed }); while (!it.over) habit(it, it.line[0]); return it.kept; });
const places = (it, thing) => Array.from({ length: 7 - thing.wide }, (_, x) => ({ x, y: stow.rests(it, thing, x) })).filter(place => place.y >= 0);
const drops = (it, place) => place ? stow.drop(it, place.x) : stow.leave(it);
/** Leaves what is worth little for its size, turns it, keeps iron off the glass, and makes no holes. */
function fitsIn(it, thing) {
  const all = [false, true].flatMap(turned => {
    if (turned) stow.turn(it);
    const found = places(it, thing).map(({ x, y }) => {
      const under = stow.under(it, thing, x, y), breaks = thing.kind === 'iron' ? under.filter(other => other.kind === 'glass' && !other.broken).reduce((all, other) => all + other.worth, 0) : 0;
      const holes = Array.from({ length: thing.wide }, (_, i) => i).filter(i => y + thing.high < 5 && !under.some(other => x + i >= other.x && x + i < other.x + other.wide)).length;
      return { x, turned, breaks, good: y - holes * 2 - breaks };
    });
    if (turned) stow.turn(it);
    return found;
  });
  const best = all.filter(place => place.breaks < thing.worth / 2).sort((a, b) => b.good - a.good)[0];
  if (!best || thing.worth / (thing.wide * thing.high) < 0.9) return stow.leave(it);
  if (best.turned) stow.turn(it);
  return stow.drop(it, best.x);
}

// ---- tend
const tends = habit => mean(seed => {
  const it = tend.tend({ seed });
  for (let i = 0; i < 5000 && !it.over; i++) { const waits = !it.wait && habit(it) === 'sleep'; tend.step(it, { pressed: new Set(waits ? ['Enter'] : []) }); }
  return it.kept;
});
const lacks = beast => beast.hunger >= beast.cold ? 'bowl' : 'blanket', wants = beast => !beast.gone && beast.hunger + beast.cold > 0;
const helps = (it, i) => i >= 0 && wants(it.beasts[i]) ? tend.give(it, lacks(it.beasts[i]), i) : 'sleep';
const first = name => it => { const i = it.beasts.findIndex(beast => beast.name === name), one = it.beasts[i]; return helps(it, wants(one) && Math.max(one.hunger, one.cold) > 1 ? i : it.beasts.findIndex(wants)); };
/** Tries every way to give the things of tonight, and looks one evening ahead. */
function looksAhead(it) {
  const ways = it.beasts.flatMap((_, i) => [['bowl', i], ['blanket', i]]), frost = Number(it.frost[it.evening]), gone = it.beasts.filter(beast => beast.gone).length;
  const plans = list => list.length === it.left ? [list] : ways.flatMap((way, n) => n >= (list.at(-1) ?? 0) ? plans([...list, n]) : []);
  const worth = plan => it.beasts.reduce((sum, beast, i) => {
    if (beast.gone) return sum;
    const less = (what, need) => Math.max(0, need - 2 * plan.filter(n => ways[n][0] === what && ways[n][1] === i).length);
    const hunger = less('bowl', beast.hunger), cold = less('blanket', beast.cold), later = [hunger + beast.eats, cold + beast.feels + frost + gone];
    const got = hunger <= 1 && cold <= 1 ? beast.gives * (it.wanted[it.evening] === i ? 6 : 1) : 0, soon = it.wanted[it.evening + 1] === i ? 2 : 0;
    return sum + got - later.reduce((all, need) => all + need * 0.5 + Math.max(0, need - 1) * soon, 0) - (Math.max(...later) > 5 ? (beast.ill ? 12 : 4) : 0);
  }, 0);
  const best = plans([]).map(plan => ({ plan, worth: worth(plan) })).sort((a, b) => b.worth - a.worth)[0].plan;
  const [what, i] = ways[best.find(n => wants(it.beasts[ways[n][1]]) && it.beasts[ways[n][1]][ways[n][0] === 'bowl' ? 'hunger' : 'cold']) ?? 0], left = it.left;
  tend.give(it, what, i);
  return it.left === left && !it.wait ? helps(it, it.beasts.findIndex(wants)) : undefined;
}

// ---- dark: lights where it has heard the same tick so many times
const seeks = times => mean(seed => {
  const it = dark.dark({ seed }); let heard = [], goal = null, left = 0, kept = 0;
  while (!it.over) {
    heard.push(...it.rings.filter(ring => ring.age === 0));
    if (goal && (left-- < 0 || it.kept !== kept)) { heard = heard.filter(ring => ring.worth !== goal.worth || Math.hypot(ring.x - goal.x, ring.y - goal.y) > 125); goal = null; dark.step(it); continue; }
    if (!goal) for (const ring of heard) {
      const near = heard.filter(other => other.worth === ring.worth && Math.hypot(other.x - ring.x, other.y - ring.y) < 135);
      if (near.length < times) continue;
      goal = { x: near.reduce((sum, other) => sum + other.x, 0) / near.length, y: near.reduce((sum, other) => sum + other.y, 0) / near.length, worth: ring.worth }; left = 60; kept = it.kept; break;
    }
    dark.step(it, { finger: goal });
  }
  return it.kept;
});

export const habits = () => ({
  doubt: {
    nothing: judges(() => {}),
    fixed: { 'believes all': judges(it => doubt.act(it, 'in')), 'sends all away': judges(it => doubt.act(it, 'away')), 'goes by the first sign': judges((it, who) => doubt.act(it, fits(who) ? 'in' : 'away')) },
    clever: judges(weighs),
  },
  stow: {
    nothing: packs(it => stow.leave(it)),
    fixed: { 'takes all, from the left': packs((it, thing) => drops(it, places(it, thing)[0])), 'takes all, lowest place': packs((it, thing) => drops(it, places(it, thing).sort((a, b) => b.y - a.y)[0])) },
    clever: packs(fitsIn),
  },
  tend: {
    nothing: tends(() => 'sleep'),
    fixed: { 'goat first': tends(first('Goat')), 'cow first': tends(first('Cow')), 'hen first': tends(first('Hen')) },
    clever: tends(looksAhead),
  },
  dark: { nothing: mean(seed => { const it = dark.dark({ seed }); while (!it.over) dark.step(it); return it.kept; }), fixed: { 'lights at the first tick': seeks(1) }, clever: seeks(4) },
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
