// The rules of a case where things have a size: they must fit, they can be turned, two can become one. No picture here.
//
//     const pack = { wide: 8, high: 5, items: [] };
//     add(pack, { id: 'a1', kind: 'pistol', size: [3, 2] });                      // null, or 'full'
//     move(pack, 'a1', 4, 2, true);                                               // null, or 'taken'
//     combine(pack, 'herb', 'herb2', [{ of: ['green', 'red'], gives: { … } }]);   // null, or 'useless'
//
// An item: { id, kind, size: [w, h], x, y, turned, count, most }. With `most`, what is alike goes on one pile.

export const size = ({ size: [w, h], turned }) => (turned ? [h, w] : [w, h]);

/** Whether it can lie there; itself does not count, so it can move by one. */
export function fits({ wide, high, items }, item, x, y, turned = item.turned) {
  const [w, h] = size({ ...item, turned });
  if (x < 0 || y < 0 || x + w > wide || y + h > high) return false;
  return items.every(it => { if (it.id === item.id) return true; const [a, b] = size(it); return x + w <= it.x || it.x + a <= x || y + h <= it.y || it.y + b <= y; });
}

/** The first free place, turned only when it must be. */
export function room(pack, item) {
  for (const turned of [!!item.turned, !item.turned]) for (let y = 0; y < pack.high; y++) for (let x = 0; x < pack.wide; x++) if (fits(pack, item, x, y, turned)) return { x, y, turned };
  return null;
}

export function add(pack, item) {
  let left = item.count ?? 1; const piles = item.most ? pack.items.filter(it => it.kind === item.kind && it.count < it.most) : [], free = piles.reduce((sum, it) => sum + it.most - it.count, 0);
  const place = left > free ? room(pack, item) : null; if (left > free && !place) return 'full'; // all of it or nothing
  for (const it of piles) { const some = Math.min(left, it.most - it.count); it.count += some; left -= some; }
  if (left) pack.items.push({ ...item, ...place, ...(item.count || item.most ? { count: left } : {}) });
  return null;
}

export function move(pack, id, x, y, turned) {
  const it = pack.items.find(a => a.id === id); if (!it || !fits(pack, it, x, y, turned)) return 'taken';
  Object.assign(it, { x, y, turned }); return null;
}

/** One of the pile, or the thing itself; undefined when it is not there. */
export function take(pack, id, many = 1) {
  const it = pack.items.find(a => a.id === id); if (!it) return undefined;
  if (it.count > many) { it.count -= many; return { ...it, count: many }; }
  pack.items = pack.items.filter(a => a !== it); return it;
}
export const count = (pack, kind) => pack.items.reduce((sum, it) => sum + (it.kind === kind ? it.count ?? 1 : 0), 0);
/** So many of a kind, from the smallest pile on: how many there were. */
export function spend(pack, kind, many) {
  let left = many; for (const it of pack.items.filter(a => a.kind === kind).sort((a, b) => (a.count ?? 1) - (b.count ?? 1))) { if (!left) break; const some = Math.min(left, it.count ?? 1); take(pack, it.id, some); left -= some; } return many - left;
}

export const recipe = (recipes, a, b) => recipes.find(({ of: [one, two] }) => (a.kind === one && b.kind === two) || (a.kind === two && b.kind === one));
/** Two become one. When the new thing finds no room, nothing has happened. */
export function combine(pack, a, b, recipes, id) {
  const [one, two] = [a, b].map(it => pack.items.find(x => x.id === it)), found = one && two && one !== two && recipe(recipes, one, two); if (!found) return 'useless';
  const was = pack.items.map(it => ({ ...it })); take(pack, a); take(pack, b);
  pack.made = (pack.made ?? 0) + 1; const why = add(pack, { ...found.gives, id: id ?? `${a}+${b} ${pack.made}` }); // no name twice: two of one name would be lost as one
   if (why) pack.items = was; return why;
}

/** The largest first. When it cannot be packed that way, all stays where it was. */
export function tidy(pack) {
  const fresh = { ...pack, items: [] }, all = [...pack.items].sort((a, b) => b.size[0] * b.size[1] - a.size[0] * a.size[1] || a.kind.localeCompare(b.kind));
  for (const it of all) { const place = room(fresh, { ...it, turned: false }); if (!place) return 'full'; fresh.items.push({ ...it, ...place }); }
  pack.items = fresh.items; return null;
}
