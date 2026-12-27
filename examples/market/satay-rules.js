// The satay stand: an idle game. No picture here; kit/web/economy.js plays days of it in a test.
import { Big, affordable, price } from './big.js';

export const THINGS = [
  { id: 'fan', name: 'Fan', does: 'keeps the coals red', base: 10, growth: 1.15, earns: 0.4 },
  { id: 'nephew', name: 'Nephew', does: 'turns the skewers', base: 120, growth: 1.15, earns: 3.2 },
  { id: 'grill', name: 'Long grill', does: 'forty skewers at once', base: 1500, growth: 1.14, earns: 26 },
  { id: 'cart', name: 'Cart', does: 'goes from street to street', base: 20000, growth: 1.14, earns: 210 },
  { id: 'corner', name: 'Corner shop', does: 'tables, and a queue', base: 270000, growth: 1.14, earns: 1700 },
  { id: 'ship', name: 'Kitchen ship', does: 'feeds a whole harbour', base: 5e6, growth: 1.14, earns: 14000 },
];
const DOUBLES = 25, AWAY = 8 * 3600, ASLEEP = 0.25, FIRST_SAUCE = 3e8;

export const newStand = () => ({ version: 1, money: Big.of(12), total: Big.of(0), sauce: 0, owned: Object.fromEntries(THINGS.map(it => [it.id, 0])), skewers: 0, saved: 0 });

const bonus = stand => 1 + stand.sauce * 0.1;
/** What one kind earns in a second. Every 25 of a kind double it. */
export const earns = (stand, { id, earns: each }) => Big.of(2).power(Math.floor(stand.owned[id] / DOUBLES)).times(stand.owned[id] * each * bonus(stand));
export const rate = stand => THINGS.reduce((sum, it) => sum.plus(earns(stand, it)), Big.of(0));
/** A skewer sold by hand: a little of the rate too, so tapping stays worth it. */
export const skewer = stand => rate(stand).times(0.08).plus(bonus(stand));

const add = (stand, money) => { stand.money = stand.money.plus(money); stand.total = stand.total.plus(money); return money; };
export const pass = (stand, seconds) => add(stand, rate(stand).times(seconds));
export function sell(stand) { stand.skewers++; return add(stand, skewer(stand)); }

export const cost = (stand, it, count = 1) => price(it, stand.owned[it.id], count);
export const most = (stand, it) => affordable(stand.money, it, stand.owned[it.id]);
export function buy(stand, id, count = 1) {
  const it = THINGS.find(thing => thing.id === id), bill = cost(stand, it, count);
  if (!(count > 0) || !stand.money.isAtLeast(bill)) return false;
  stand.money = stand.money.minus(bill); stand.owned[id] += count;
  return true;
}
/** Starting over gives sauce, and each spoon of it a tenth more of everything. */
export const sauceFor = stand => Math.max(0, Math.floor(stand.total.over(FIRST_SAUCE).number() ** 0.4 * 10 * Number(stand.total.isAtLeast(FIRST_SAUCE))) - stand.sauce);
export function startOver(stand) {
  const more = sauceFor(stand);
  if (!more) return 0;
  const { total, sauce } = stand;
  Object.assign(stand, newStand(), { sauce: sauce + more, total });
  return more;
}

export const save = (stand, now) => JSON.stringify({ ...stand, saved: now });
/** Back after a while: a quarter of the rate, for at most eight hours. */
export function load(text, now) {
  const it = JSON.parse(text), stand = { ...it, money: Big.of(it.money), total: Big.of(it.total) };
  const seconds = Math.min(AWAY, Math.max(0, now - it.saved) / 1000);
  return { stand, seconds, earned: pass(stand, seconds * ASLEEP) };
}

/** For kit/web/economy.js. */
export const forEconomy = {
  start: newStand,
  copy: stand => ({ ...stand, owned: { ...stand.owned } }), // structuredClone would take the sums away from Big
  earn: (stand, seconds) => { pass(stand, seconds); for (let i = 0; i < 2; i++) sell(stand); },
  away: (stand, seconds) => pass(stand, Math.min(AWAY, seconds) * ASLEEP),
  money: stand => stand.money.number(),
  offers: stand => THINGS.map(it => ({ id: it.id, price: cost(stand, it).number(), gain: rate({ ...stand, owned: { ...stand.owned, [it.id]: stand.owned[it.id] + 1 } }).minus(rate(stand)).number() })),
  buy: (stand, id) => { if (!buy(stand, id)) throw new Error('not enough'); },
  goals: { ...Object.fromEntries(THINGS.map(it => [it.id, stand => stand.owned[it.id] > 0])), sauce: stand => sauceFor(stand) > 0 },
};
