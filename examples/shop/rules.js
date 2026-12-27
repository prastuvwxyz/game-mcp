// Corner shop: the rules. People queue, ask, pay, want change; in the evening the rent is due. No picture here.
import { closeDay, count, earn, handed, join, newBook, notes, pay, pick, put, roll, space, take, wait } from './shop.js';

/** `cost`: what the shop pays. `asked`: how often people want it. */
export const GOODS = {
  crackers: { name: 'Crackers', cost: 1000, price: 2000, asked: 4 },
  coffee: { name: 'Coffee', cost: 1000, price: 2500, asked: 4 },
  noodles: { name: 'Noodles', cost: 2000, price: 3500, asked: 5 },
  soap: { name: 'Soap', cost: 3000, price: 5000, asked: 2 },
  eggs: { name: 'Eggs', cost: 9500, price: 14000, asked: 3 },
  rice: { name: 'Rice', cost: 11000, price: 16000, asked: 3 },
};
export const IDS = Object.keys(GOODS);
export const NOTES = [500, 1000, 2000, 5000, 10000, 20000, 50000, 100000];
/** Each of them takes one chore away, or lets more people in. */
export const UPGRADES = {
  shelf: { name: 'Second shelf', does: 'Twice the room for everything', price: 70000 },
  lamp: { name: 'Bright sign', does: 'More people find the shop', price: 150000 },
  code: { name: 'Pay by phone', does: 'Most people need no change', price: 250000 },
  scooter: { name: 'Delivery', does: 'Order while the shop is open', price: 400000 },
  helper: { name: 'Nephew Adi', does: 'Puts goods into the bag', price: 600000 },
};
export const DAY = 150, SPOTS = 5, PACK = 4;
const NAMES = ['Bu Rina', 'Pak Danu', 'Mbak Sari', 'Mas Bayu', 'Bu Tuti', 'Pak Jaka', 'Dek Nia', 'Mas Eko', 'Bu Lastri', 'Pak Umar'];
const WALK = 1.6, PATIENCE = 42, DELIVERY = 14, LATE = 2, LEND = 0.13;

export const rent = day => Math.min(60000, 15000 + day * 2000);

export function start(seed = 1) {
  return {
    version: 1, dice: seed % 2147483646 + 1, scene: 'open', time: 0, next: 1.5, serial: 0, stars: 3, late: 0, unpaid: 0,
    book: newBook(40000), slots: IDS.map(item => ({ item, count: 4, room: 8 })), queue: [], owned: [], coming: [], debts: [],
    today: { served: 0, lost: 0 }, helper: 0,
  };
}
export const has = (shop, id) => shop.owned.includes(id);
export const total = bag => Object.entries(bag).reduce((sum, [id, many]) => sum + GOODS[id].price * many, 0);
/** Who is served now: the first one, once they have come in. */
export const first = shop => (shop.queue[0]?.walk === 0 ? shop.queue[0] : null);
export const missing = person => IDS.filter(id => (person.wants[id] ?? 0) > (person.bag[id] ?? 0));

function arrive(shop) {
  const wants = {}, kinds = 1 + Math.floor(roll(shop) * 2.6), basket = IDS.flatMap(id => Array(GOODS[id].asked).fill(id));
  for (let i = 0; i < kinds; i++) { const id = pick(shop, basket); wants[id] = Math.min(4, (wants[id] ?? 0) + (GOODS[id].price < 6000 ? 1 + Math.floor(roll(shop) * 3) : 1)); }
  const person = { id: ++shop.serial, name: pick(shop, NAMES), look: Math.floor(roll(shop) * 1000), wants, bag: {}, stage: 'ask', walk: WALK, patience: PATIENCE, paid: 0, given: 0 };
  return join(shop.queue, person, SPOTS) ? [{ kind: 'arrive', person }] : [];
}
const rate = (shop, by) => { shop.stars = Math.max(0.5, Math.min(5, Math.round((shop.stars + by) * 100) / 100)); };

/** The bag is ready: how will they pay? */
function ready(shop, person) {
  const sum = total(person.bag);
  if (!sum) { shop.queue.shift(); shop.today.lost++; rate(shop, -0.25); return [{ kind: 'leave', person, mood: 'sad' }]; }
  if (roll(shop) < LEND && sum <= 40000) { person.stage = 'lend'; return [{ kind: 'lend', person, sum }]; }
  person.paid = has(shop, 'code') && roll(shop) < 0.8 ? sum : pick(shop, handed(sum, NOTES).slice(0, 5));
  if (person.paid === sum) return done(shop, person, sum);
  person.stage = 'change';
  return [{ kind: 'pays', person, sum }];
}
function done(shop, person, sum) {
  if (sum) earn(shop.book, sum, 'Sales');
  shop.queue.shift(); shop.today.served++;
  const short = IDS.some(id => (person.wants[id] ?? 0) > (person.bag[id] ?? 0));
  rate(shop, short ? -0.08 : person.patience > PATIENCE * 0.5 ? 0.09 : 0.03);
  return [{ kind: 'served', person, sum }];
}

/** Everything the player can do. What makes no sense now is refused with `no`. */
const ACTS = {
  /** good:<id>: from the shelf into the bag. */
  good(shop, id) {
    const person = first(shop);
    if (!person || person.stage !== 'ask') return [{ kind: 'no' }];
    if (!missing(person).includes(id)) { person.patience -= 2; return [{ kind: 'no', why: `${person.name} does not want that`, person }]; }
    if (!take(shop.slots, id)) return [{ kind: 'no', why: `${GOODS[id].name}: none left` }];
    person.bag[id] = (person.bag[id] ?? 0) + 1;
    return [{ kind: 'bag', id, person }, ...(missing(person).length ? [] : ready(shop, person))];
  },
  /** That is all there is. */
  sorry(shop) {
    const person = first(shop);
    return person?.stage === 'ask' ? ready(shop, person) : [{ kind: 'no' }];
  },
  /** note:<value>: onto the counter, for the change. */
  note(shop, value) {
    const person = first(shop);
    if (person?.stage !== 'change' || !NOTES.includes(Number(value))) return [{ kind: 'no' }];
    person.given += Number(value);
    return [{ kind: 'note', person }];
  },
  back(shop) { const person = first(shop); if (person) person.given = 0; return []; },
  /** Hands over the change. Too little: they complain. Too much: they are glad. */
  give(shop) {
    const person = first(shop);
    if (person?.stage !== 'change' || !person.given) return [{ kind: 'no' }];
    const sum = total(person.bag), right = person.paid - sum, more = person.given - right;
    if (more < 0) { person.given = 0; person.patience -= 6; return [{ kind: 'no', why: `${person.name}: that is too little!`, person }]; }
    if (more > 0 && !pay(shop.book, Math.min(more, shop.book.money), 'Wrong change')) return [{ kind: 'no' }];
    return [...(more ? [{ kind: 'mistake', person, sum: more }] : []), ...done(shop, person, sum)];
  },
  /** yes, no: pay later? Most come back within three days. */
  yes(shop) {
    const person = first(shop);
    if (person?.stage !== 'lend') return [{ kind: 'no' }];
    const sum = total(person.bag);
    shop.debts.push({ name: person.name, sum, day: shop.book.day + 1 + Math.floor(roll(shop) * 3), isGood: roll(shop) < 0.85 });
    rate(shop, 0.1);
    return [{ kind: 'lent', person, sum }, ...done(shop, person, 0)];
  },
  no(shop) {
    const person = first(shop);
    if (person?.stage !== 'lend') return [{ kind: 'no' }];
    for (const [id, many] of Object.entries(person.bag)) put(shop.slots, id, many);
    shop.queue.shift(); shop.today.lost++; rate(shop, -0.12);
    return [{ kind: 'leave', person, mood: 'sad' }];
  },
  /** order:<id>: four, or what fits; in the evening at once, by day with the scooter. */
  order(shop, id) {
    if (!canOrder(shop, id)) return [{ kind: 'no' }];
    const many = pack(shop, id);
    pay(shop.book, GOODS[id].cost * many, 'Goods');
    if (shop.scene === 'evening') { put(shop.slots, id, many); return [{ kind: 'stock', id }]; }
    shop.coming.push({ id, many, left: DELIVERY });
    return [{ kind: 'ordered', id }];
  },
  buy(shop, id) {
    if (shop.scene !== 'evening' || !UPGRADES[id] || has(shop, id) || !pay(shop.book, UPGRADES[id].price, 'The shop')) return [{ kind: 'no' }];
    shop.owned.push(id);
    if (id === 'shelf') for (const slot of shop.slots) slot.room *= 2;
    return [{ kind: 'bought', id }];
  },
  /** Opens the shop the next morning. */
  open(shop) {
    if (shop.scene !== 'evening') return [{ kind: 'no' }];
    closeDay(shop.book);
    Object.assign(shop, { scene: 'open', time: 0, next: 1.5, today: { served: 0, lost: 0 } });
    return [{ kind: 'open' }];
  },
};
export const act = (shop, what) => { const [name, id] = what.split(':'); return ACTS[name]?.(shop, id) ?? [{ kind: 'no' }]; };

const onTheWay = (shop, id) => shop.coming.reduce((sum, it) => sum + (it.id === id ? it.many : 0), 0);
/** How many the next order brings. */
export const pack = (shop, id) => Math.min(PACK, space(shop.slots, id) - onTheWay(shop, id));
export const canOrder = (shop, id) => Boolean(GOODS[id]) && (shop.scene === 'evening' || (shop.scene === 'open' && has(shop, 'scooter'))) && pack(shop, id) > 0 && shop.book.money >= GOODS[id].cost * pack(shop, id);

/** Seconds until the next one comes: more stars, more people; most at noon and after work. */
function gap(shop) {
  const hour = shop.time / DAY, rush = 1 + 0.7 * Math.exp(-(((hour - 0.4) / 0.1) ** 2)) + 0.9 * Math.exp(-(((hour - 0.8) / 0.1) ** 2));
  return (0.6 + roll(shop) * 0.8) * 14 / (0.55 + shop.stars * 0.17) / rush / (has(shop, 'lamp') ? 1.45 : 1);
}
function evening(shop) {
  const told = [{ kind: 'evening' }];
  for (const debt of shop.debts.filter(it => it.day <= shop.book.day)) {
    shop.debts.splice(shop.debts.indexOf(debt), 1);
    if (debt.isGood) earn(shop.book, debt.sum, 'Paid back'); else shop.unpaid += debt.sum;
    told.push({ kind: 'debt', debt });
  }
  if (pay(shop.book, rent(shop.book.day), 'Rent')) shop.late = 0; else shop.late++;
  for (const it of shop.coming.splice(0)) put(shop.slots, it.id, it.many);
  shop.scene = shop.late >= LATE ? 'over' : 'evening';
  return told;
}

export function step(shop, seconds) {
  if (shop.scene !== 'open') return [];
  const told = [];
  shop.time += seconds;
  if (shop.time < DAY && (shop.next -= seconds) <= 0) { told.push(...arrive(shop)); shop.next += gap(shop); }
  for (const it of shop.coming) it.left -= seconds;
  for (const it of shop.coming.filter(one => one.left <= 0)) { shop.coming.splice(shop.coming.indexOf(it), 1); put(shop.slots, it.id, it.many); told.push({ kind: 'stock', id: it.id }); }
  shop.queue.forEach((it, i) => { it.walk = Math.max(0, it.walk - seconds); if (i === 0 && it.walk === 0) it.patience += seconds * 0.35; }); // who is served waits more gladly
  for (const person of wait(shop.queue, seconds)) {
    for (const [id, many] of Object.entries(person.bag)) put(shop.slots, id, many);
    shop.today.lost++; rate(shop, -0.2);
    told.push({ kind: 'leave', person, mood: 'angry' });
  }
  const person = first(shop);
  if (has(shop, 'helper') && person?.stage === 'ask' && (shop.helper += seconds) >= 1.2) {
    shop.helper = 0;
    const id = missing(person).find(it => count(shop.slots, it) > 0);
    if (id) told.push(...act(shop, `good:${id}`));
  }
  if (shop.time >= DAY && !shop.queue.length) told.push(...evening(shop));
  return told;
}

/** For kit/web/days.js: everything one can do now, and how good it is. */
export function choices(shop) {
  if (shop.scene === 'evening') {
    const { money } = shop.book, need = rent(shop.book.day + 1);
    const orders = IDS.filter(id => canOrder(shop, id)).map(id => ({ id: `order:${id}`, worth: money - GOODS[id].cost * PACK > need * 0.5 ? 5 + space(shop.slots, id) / 10 : 0 }));
    const upgrades = Object.keys(UPGRADES).filter(id => !has(shop, id) && money >= UPGRADES[id].price).map(id => ({ id: `buy:${id}`, worth: money - UPGRADES[id].price > need + 40000 ? 9 : 0 }));
    return [...orders, ...upgrades, { id: 'open', worth: 1, must: true }];
  }
  const list = shop.scene === 'open' && has(shop, 'scooter') ? IDS.filter(id => canOrder(shop, id)).map(id => ({ id: `order:${id}`, worth: count(shop.slots, id) + onTheWay(shop, id) < 4 ? 6 : 0 })) : [];
  const person = first(shop);
  if (person?.stage === 'ask') {
    const there = missing(person).filter(id => count(shop.slots, id) > 0);
    list.push(...there.map(id => ({ id: `good:${id}`, worth: 5 })), { id: 'sorry', worth: there.length ? 0 : 5 });
  }
  if (person?.stage === 'change') {
    const left = person.paid - total(person.bag) - person.given;
    list.push(...(left > 0 ? [{ id: `note:${notes(left, NOTES)[0]}`, worth: 5 }] : []), { id: 'give', worth: left === 0 ? 6 : 0 }, { id: 'back', worth: left < 0 ? 6 : 0 });
  }
  if (person?.stage === 'lend') list.push({ id: 'yes', worth: 5 }, { id: 'no', worth: 1 });
  return list;
}
/** Sentences about what must never be. */
export function check(shop) {
  const told = [];
  for (const { item, count: many, room } of shop.slots) if (!(Number.isInteger(many) && many >= 0 && many <= room)) told.push(`${many} ${item} on a shelf for ${room}`);
  if (new Set(shop.queue.map(it => it.id)).size !== shop.queue.length) told.push('somebody stands in the queue twice');
  if (shop.queue.some(it => it.walk > WALK || it.patience > PATIENCE)) told.push('somebody never leaves');
  if (shop.queue.some(it => IDS.some(id => (it.bag[id] ?? 0) > (it.wants[id] ?? 0)))) told.push('more in the bag than asked for');
  if (!(shop.stars >= 0.5 && shop.stars <= 5)) told.push(`${shop.stars} stars`);
  return told;
}
export const save = shop => JSON.stringify(shop), load = text => JSON.parse(text);
/** The whole game for kit/web/days.js. */
export const forDays = { start, step, choices, act, check, save, load, day: shop => shop.book.day, money: shop => shop.book.money, isOver: shop => shop.scene === 'over' };
