// A land of six-sided places that nations hold, and its page for kit/web/screens.js: a table of light (deck.js draws it).
//
//     const land = sectors({ rings: 3, owner: (q, r) => 'iron' });   land.list  // [{ id, q, r, x, z, owner, yield }]
//     land.next(it)                                                    // its neighbours;  land.isFront(it): somebody else is beside it
import { make } from './screens.js';

const AROUND = [[1, 0], [1, -1], [0, -1], [-1, 0], [-1, 1], [0, 1]];
export function sectors({ rings = 3, owner, names = [] }) {
  const list = []; for (let q = -rings; q <= rings; q++) for (let r = Math.max(-rings, -q - rings); r <= Math.min(rings, -q + rings); r++) list.push({ id: `${q},${r}`, q, r, x: Math.sqrt(3) * (q + r / 2), z: 1.5 * r, owner: owner(q, r), name: names[list.length % names.length] ?? `${q},${r}`, yields: 1 + ((q * 7 + r * 13 + 60) % 4) });
  const by = new Map(list.map(it => [it.id, it])), next = it => AROUND.map(([q, r]) => by.get(`${it.q + q},${it.r + r}`)).filter(Boolean);
  return { list, by, next, isFront: it => next(it).some(o => o.owner !== it.owner), share: nation => list.filter(it => it.owner === nation).length / list.length };
}

/** `nations`: { iron: { name, colour, sign } }. Only what lies beside ours can be fought over, and only that can be chosen. `go(sector)` sends the hero there. */
export function theatre({ land, nations, mine, state, when = () => '', go, words }) {
  return (page, screens) => {
    const front = land.list.filter(it => land.isFront(it) && it.owner !== mine && land.next(it).some(o => o.owner === mine)); const it = front.find(a => a.id === state.sector) ?? front[0]; state.sector = it?.id;
    const spots = front.map(a => { const el = make('button', { key: `at-${a.id}`, className: 'spot', about: `${a.name}, ${nations[a.owner].name}`, onclick: () => { state.sector = a.id; screens.draw(); } }, make('i', { textContent: '⚔' })); el.dataset.sector = a.id; el.setAttribute('aria-pressed', a === it); return el; });
    const shares = make('div', { className: 'shares' }, ...Object.entries(nations).map(([id, n]) => { const el = make('div', {}, make('b', { textContent: `${n.sign} ${Math.round(land.share(id) * 100)}%` }), make('span', { textContent: n.name })); el.style.cssText = `flex:${land.share(id)};--tone:${n.colour}`; return el; }));
    if (!it) { page.append(make('div', { className: 'land' }), shares, make('div', { className: 'detail' }, make('p', { textContent: words.peace ?? '' }))); return; } // nothing beside ours is left
    const owner = nations[it.owner], card = make('div', { className: 'detail' }, make('small', { textContent: `${owner.sign} ${owner.name}` }), make('h3', { textContent: it.name }), make('ul', {}, make('li', {}, make('span', { textContent: words.yields }), make('b', { textContent: '◆'.repeat(it.yields) })), make('li', {}, make('span', { textContent: words.beside }), make('b', { textContent: [...new Set(land.next(it).map(o => nations[o.owner].sign))].join(' ') })), make('li', {}, make('span', { textContent: words.next }), make('b', { textContent: when(it) }))), make('button', { className: 'main', key: 'do', textContent: words.go, onclick: () => go(it, screens) })); card.style.setProperty('--tone', owner.colour);
    page.append(make('div', { className: 'land' }, ...spots), shares, card);
  };
}
