// examples/shop without its picture: thirty days with four keepers and six seeds, and two days as a script of keys for the page.
import { days } from './days.js';
import { IDS, NOTES, act, choices, first, forDays, start, step } from './rules.js';

const best = shop => choices(shop).toSorted((a, b) => b.worth - a.worth)[0];
const FIXED = { sorry: 'Space', back: 'Backspace', give: 'Enter', open: 'Enter', yes: 'KeyY', no: 'KeyN' };
function keyFor(shop, what) {
  const [name, id] = what.split(':');
  if (name === 'note') return `Digit${NOTES.filter(it => it < first(shop).paid).indexOf(Number(id)) + 1}`;
  return FIXED[name] ?? `Digit${IDS.indexOf(id) + 1}`;
}
/** Two days, one key every half second; upgrades have no key, so none is bought. */
function played() {
  const shop = start(1), keys = ['press:Enter'];
  let wait = 0;
  const press = what => { if (wait) keys.push(`step:${wait}`); wait = 0; keys.push(`press:${keyFor(shop, what)}`); act(shop, what); };
  while (!(shop.book.day === 2 && shop.scene === 'evening')) {
    const it = choices(shop).filter(one => !one.id.startsWith('buy')).toSorted((a, b) => b.worth - a.worth)[0];
    if (it) press(it.id);
    if (shop.scene === 'evening') continue;
    for (let i = 0; i < 30 && shop.scene === 'open'; i++) { step(shop, 1 / 60); wait++; }
  }
  if (wait) keys.push(`step:${wait}`);
  return { keys: keys.join(' '), after: { day: shop.book.day, money: shop.book.money, stars: shop.stars, debts: shop.debts.length, ...shop.today } };
}
function bought() {
  const shop = start(1), list = [];
  while (shop.book.day <= 30 && shop.scene !== 'over') { const it = best(shop); if (it) { act(shop, it.id); if (it.id.startsWith('buy')) list.push(`${it.id} on day ${shop.book.day}`); } for (let i = 0; i < 4; i++) step(shop, 0.25); }
  return list;
}
export function keepers() {
  const all = [1, 2, 3, 4, 5, 6].map(seed => days(forDays, { days: 30, seed, dayLong: 400 }));
  return { problems: all.flatMap(it => it.problems), idle: all.filter(it => !it.keepers.idle.isOver).length, bought: bought(), ...played() };
}
