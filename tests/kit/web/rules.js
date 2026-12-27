// Movement, RPG, economy and shop with random input, and what happened. The C# rules must tell the same.
import { platformer } from './move.js';
import { stat, damage, needed, gain, Effects, advance, saves } from './rpg.js';
import { economy } from './economy.js';
import * as shop from './shop.js';
import { runs } from './stand.js';
import { random } from './make.js';

const short = n => n.toFixed(6).replace(/^-(0\.0+)$/, '$1');
const SLOPES = { '/': [0, 1], '\\': [1, 0], a: [0, 0.5], b: [0.5, 1], c: [1, 0.5], d: [0.5, 0] };

/** Random rooms of 14 by 9 with a wall around; rows from the top. */
export function walk(seed, rooms, steps) {
  const rng = random(seed), input = [], told = [], step = platformer({ dash: { speed: 14, time: 0.15, wait: 0.2 } });
  for (let r = 0; r < rooms; r++) {
    const rows = Array.from({ length: 9 }, (_, y) => Array.from({ length: 14 }, (_, x) => (y === 0 || y === 8 || x === 0 || x === 13 ? '#' : rng() < 0.75 ? ' ' : rng.pick(['#', '#', '-', '/', '\\', 'a', 'b', 'c', 'd']))).join(''));
    const solid = (x, y) => { const it = rows[8 - y]?.[x] ?? '#'; return it === '#' ? true : it === ' ' ? false : it === '-' ? 'oneway' : SLOPES[it]; };
    const body = { x: 6.2, y: 4, w: 0.6, h: 0.9, vx: 0, vy: 0 }, keys = [];
    let now = { x: 0, y: 0, jump: false, held: false, dash: false };
    for (let n = 0; n < steps; n++) {
      const isJump = rng() < 0.06;
      now = { x: rng() < 0.06 ? rng.pick([-1, 0, 1, 1, -1]) : now.x, y: rng() < 0.05 ? rng.pick([-1, 0, 0, 1]) : now.y, jump: isJump, held: isJump || (now.held && rng() < 0.93), dash: rng() < 0.03 };
      keys.push(now);
      const hit = step(body, now, 1 / 60, solid);
      told.push([short(body.x), short(body.y), short(body.vx), short(body.vy), ...[body.ground, hit.left, hit.right, hit.up, hit.jumped, hit.dashed].map(it => (it ? 1 : 0))].join(' '));
    }
    input.push({ rows, keys });
  }
  return { input, told };
}

export function hero(seed, steps) {
  const rng = random(seed), input = [], told = [], me = { hp: 0 }, effects = new Effects(), quest = { steps: [{ event: 'wolf', count: 3 }, { event: 'home' }, { event: 'wolf', count: 1 }] };
  let one = { level: 1, xp: 0 }, progress = null;
  for (let n = 0; n < steps; n++) {
    const now = { base: rng.whole(1, 90), changes: Array.from({ length: rng.whole(0, 4) }, () => ({ add: rng.whole(-9, 20), percent: rng.whole(-30, 60) })), armour: rng.whole(-20, 300), xp: rng.whole(0, 400), effect: rng() < 0.1 ? rng.pick(['fire', 'ice', 'heal']) : '', left: rng() * 3, every: 0.1 + rng() * 0.5, dt: rng() < 0.05 ? 1.7 : 1 / 60, event: rng.pick(['wolf', 'home', 'cat']) };
    input.push(now);
    const strong = stat(now.base, now.changes); one = gain(one, now.xp);
    if (now.effect) effects.add({ id: now.effect, left: now.left, every: now.every, tick: it => { it.hp += now.effect === 'heal' ? 2 : -1; } });
    effects.update(me, now.dt); progress = advance(quest, progress, now.event);
    told.push([strong, damage(strong, now.armour), needed(one.level), one.level, one.xp, me.hp, ...['fire', 'ice', 'heal'].map(id => (effects.has(id) ? 1 : 0)), progress.step, progress.count, progress.done ? 1 : 0].join(' '));
    if (progress.done) progress = null;
  }
  return { input, told };
}

/** What is loaded after a new version, and after a save that was cut off. */
export function kept() {
  const store = new Map(), box = { getItem: key => store.get(key) ?? null, setItem: (key, text) => store.set(key, text) }, told = [];
  const first = saves(box, 'hero', 1), second = saves(box, 'hero', 2, { 1: data => `${data}+` }), look = it => told.push(it.load() ?? 'nothing'), cut = () => store.set('hero', store.get('hero').slice(0, -3));
  look(first); first.save('one'); look(first); first.save('two'); look(second); second.save('three'); look(second); look(first);
  cut(); look(second); second.save('four'); look(second); cut(); look(second); told.push(store.has('hero.unread') ? 'unread' : 'none');
  return told;
}

/** Four shops: sound, with a fault in the price, that takes no money, and where money piles up. */
export function shops() {
  return ['sound', 'dear', 'free', 'rich'].map(kind => {
    const things = [['hen', 10, 1.15, 0.3], ['cow', 150, 1.14, 3], ['barn', 2400, 1.13, 25]], price = (s, i) => things[i][1] * things[i][2] ** s.owned[i];
    const found = economy({
      start: () => ({ money: 5, owned: [0, 0, 0], gem: false }), money: s => s.money,
      earn(s, seconds) { s.money += seconds * (0.5 + things.reduce((sum, it, i) => sum + it[3] * s.owned[i], 0)) * (kind === 'rich' ? 40 : 1) * (s.gem ? 2 : 1); },
      away(s, seconds) { s.money += Math.min(seconds, 3600) * 0.1; },
      offers: s => [...things.map(([id, , , gain], i) => ({ id, price: price(s, i), gain })).filter((_, i) => kind !== 'rich' || s.owned[i] < 4), ...(s.gem ? [] : [{ id: 'gem', price: 2, real: true }])],
      buy(s, id) { if (id === 'gem') { s.gem = true; return; } const i = things.findIndex(it => it[0] === id), cost = price(s, i); if (kind !== 'free' && s.money < cost) return; s.owned[i]++; s.money -= cost * (kind === 'dear' ? 1.5 : 1); },
      goals: { hen: s => s.owned[0] > 0, cow: s => s.owned[1] > 0, barn: s => s.owned[2] > 0, five: s => s.owned[2] >= 5 },
    }, { days: 2 });
    return [...found.problems, ...Object.entries(found.buyers).map(([name, it]) => `${name} ${Object.values(it.goals).map(at => at ?? 'never').join(' ')} ${it.played} ${it.bought}`)];
  });
}

/** Shelves, a queue and a book, hit by random hands. */
export function counter(seed, steps) {
  const it = { dice: seed }, slots = [3, 5, 8, 5].map(room => ({ item: null, count: 0, room })), queue = [], book = shop.newBook(100), told = [], ITEMS = ['egg', 'tea', 'rice'], NOTES = [1, 2, 5, 10, 20, 50];
  for (let n = 0; n < steps; n++) {
    const item = shop.pick(it, ITEMS), many = Math.floor(shop.roll(it) * 7), sum = Math.floor(shop.roll(it) * 120);
    const did = [shop.put(slots, item, many), shop.take(slots, shop.pick(it, ITEMS), Math.floor(shop.roll(it) * 6), shop.roll(it) < 0.7), shop.space(slots, item), shop.count(slots, item)];
    const came = shop.join(queue, { id: n, patience: 1 + shop.roll(it) * 9 }, 4), gone = shop.wait(queue, 1).map(who => who.id);
    const paid = shop.pay(book, sum, item);
    if (!paid) shop.earn(book, sum, 'sales');
    if (n % 9 === 8) shop.closeDay(book, 3);
    told.push([...did, came ? 1 : 0, `gone ${gone.join(' ')}`, queue.map(who => who.id).join(' '), paid ? 1 : 0, book.money, book.day, Object.entries(book.lines).map(([why, all]) => `${why} ${all}`).join(' '), book.past.map(day => day.money).join(' '), slots.map(slot => `${slot.item ?? '-'} ${slot.count}`).join(' '), shop.notes(sum, NOTES).join(' '), shop.handed(sum + 1, NOTES).join(' ')].join(' | '));
  }
  return told;
}
export const stands = () => runs().flatMap(({ fault, problems, keepers }) => [...problems.map(it => `${fault}: ${it}`), ...Object.entries(keepers).map(([name, it]) => `${fault} ${name} ${it.days} ${it.isOver ? 'over' : 'open'} ${it.actions} ${it.money.join(' ')}`)]);
