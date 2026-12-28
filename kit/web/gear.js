// What a hero wears, learns and buys: rules without a picture. Plain data, so a save is JSON.stringify(hero).
//
// hero: { money, room, bag: [item], worn: { weapon: item }, points, learned: { fire: 2 } }
// item: { id, name, kind: 'weapon', icon, rarity: 0 to 4, level, price, stats: { attack: 12 }, isNew, count }
// Every act gives null when it was done, or the reason why not, as a word: 'full', 'money', 'level', 'needs', 'points'.

const at = (hero, id) => hero.bag.findIndex(it => it.id === id);

/** What changes with this item instead of the worn one: every stat of both, the largest change first. */
export function compare(worn, item) {
  return [...new Set([...Object.keys(worn?.stats ?? {}), ...Object.keys(item?.stats ?? {})])]
    .map(stat => { const now = worn?.stats[stat] ?? 0, then = item?.stats[stat] ?? 0; return { stat, now, then, by: then - now }; })
    .sort((a, b) => Math.abs(b.by) - Math.abs(a.by));
}

/** 'better' only when nothing gets worse: an arrow up that hides a loss is a lie. Else 'worse', 'mixed' or 'same'. */
export function verdict(worn, item) {
  const by = compare(worn, item).map(it => it.by), up = by.some(it => it > 0), down = by.some(it => it < 0);
  return up && down ? 'mixed' : up ? 'better' : down ? 'worse' : 'same';
}

export const total = (hero, stat, base = 0) => Object.values(hero.worn).reduce((sum, it) => sum + (it?.stats[stat] ?? 0), base);

/** Into the bag; the same thing that can be counted goes on its pile. */
export function add(hero, item) {
  const pile = item.count && hero.bag.find(it => it.name === item.name && it.count);
  if (pile) { pile.count += item.count; pile.isNew = true; return null; }
  if (hero.bag.length >= hero.room) return 'full';
  hero.bag.push({ ...item, isNew: true }); return null;
}

/** Puts it on; the old one takes its place in the bag, so this works with a full bag too. */
export function wear(hero, id, slots, level = Infinity) {
  const i = at(hero, id), item = hero.bag[i];
  if (!item || !slots.includes(item.kind)) return 'slot';
  if ((item.level ?? 0) > level) return 'level';
  const old = hero.worn[item.kind];
  hero.bag.splice(i, 1, ...(old ? [old] : [])); hero.worn[item.kind] = { ...item, isNew: false };
  return null;
}

export function takeOff(hero, kind) {
  if (!hero.worn[kind]) return 'slot';
  if (hero.bag.length >= hero.room) return 'full';
  hero.bag.push(hero.worn[kind]); delete hero.worn[kind]; return null;
}

/** Takes one from a pile, or the thing itself. Gives it back, for undoing. */
export function takeOut(hero, id) {
  const i = at(hero, id), item = hero.bag[i];
  if (!item) return null;
  if (item.count > 1) { item.count--; return { ...item, count: 1 }; }
  return hero.bag.splice(i, 1)[0];
}

const ORDER = { new: it => (it.isNew ? 0 : 1), rarity: it => -it.rarity, kind: it => it.kind };
/** Only when the player asks: a bag that sorts itself is a bag nobody knows. */
export function sort(hero, by = 'rarity') {
  const key = ORDER[by];
  hero.bag = hero.bag.map((it, i) => [it, i]).sort(([a, i], [b, j]) => (key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : b.rarity - a.rarity || i - j)).map(([it]) => it);
}

// ---- A tree: [{ id, name, icon, x, y, needs: ['fire'], most: 3, level: 5, cost: 1 }]
/** null when it can be learned now. */
export function refuse(tree, hero, id, level = Infinity) {
  const node = tree.find(it => it.id === id), have = hero.learned[id] ?? 0;
  if (have >= (node.most ?? 1)) return 'full';
  if ((node.needs ?? []).some(it => !hero.learned[it])) return 'needs';
  if ((node.level ?? 0) > level) return 'level';
  return hero.points < (node.cost ?? 1) ? 'points' : null;
}
export function learn(tree, hero, id, level) {
  const why = refuse(tree, hero, id, level);
  if (!why) { hero.points -= tree.find(it => it.id === id).cost ?? 1; hero.learned[id] = (hero.learned[id] ?? 0) + 1; }
  return why;
}
/** All points back. Nobody should have to begin again because of one wrong choice. */
export function forget(tree, hero) {
  for (const node of tree) hero.points += (hero.learned[node.id] ?? 0) * (node.cost ?? 1);
  hero.learned = {};
}

// ---- A shop: things for coins of the game. For real money: guide wallet.
/** A pile costs as much as all in it. */
export const cost = item => item.price * (item.count ?? 1);
export function buy(hero, item) {
  if (hero.money < cost(item)) return 'money';
  const why = add(hero, item);
  if (!why) hero.money -= cost(item);
  return why;
}
/** What the shop pays: a quarter, rounded down, so buying and selling never makes money. */
export const worth = item => Math.floor(item.price / 4);
export function sell(hero, id) {
  const item = takeOut(hero, id);
  if (!item) return 'slot';
  hero.money += worth(item); return null;
}
