// The page with what the hero wears and carries, for kit/web/screens.js. The rules are in gear.js.
//
//     tabs: [{ id: 'bag', name: 'Bag', icon: 'bag', draw: bag({ hero, slots, words, level: () => 7, use: item => … }) }]
//
// slots: [{ id: 'weapon', icon: 'sword', name: 'Weapon' }], the first half stands left of the hero, the rest right.
// `figure(el)` puts your hero in the middle: a canvas, a picture. Without it, a sign.
import { add, compare, sort, takeOff, takeOut, total, verdict, wear } from './gear.js';
import { make, sign } from './screens.js';

const MARKS = { better: '▲', worse: '▼', mixed: '◆', same: '' };
export const WORDS = {
  en: { wear: 'Wear', off: 'Take off', use: 'Use', drop: 'Drop', sort: 'Sort', empty: 'Nothing here yet. Enemies drop things.', choose: 'Choose a thing to see what it changes.', worn: 'Worn', level: 'Level', full: 'The bag is full', needs: 'Learn the one before it first', points: 'Not enough points', money: 'Not enough coins', slot: 'Cannot be worn', better: 'better', worse: 'worse', mixed: 'better and worse', same: '', undo: 'Undo', back: 'Back', fresh: 'new', rarity: ['Common', 'Good', 'Rare', 'Epic', 'Legend'], stats: { attack: 'Attack', armour: 'Armour', health: 'Health', speed: 'Speed', luck: 'Luck' } },
  id: { wear: 'Pakai', off: 'Lepas', use: 'Gunakan', drop: 'Buang', sort: 'Urutkan', empty: 'Belum ada barang. Musuh menjatuhkannya.', choose: 'Pilih barang untuk melihat perubahannya.', worn: 'Dipakai', level: 'Level', full: 'Tas penuh', needs: 'Pelajari yang sebelumnya dulu', points: 'Poin kurang', money: 'Koin kurang', slot: 'Tidak bisa dipakai', better: 'lebih baik', worse: 'lebih buruk', mixed: 'ada naik, ada turun', same: '', undo: 'Batalkan', back: 'Kembali', fresh: 'baru', rarity: ['Biasa', 'Bagus', 'Langka', 'Epik', 'Legenda'], stats: { attack: 'Serangan', armour: 'Armor', health: 'Nyawa', speed: 'Kecepatan', luck: 'Hoki' } },
};

/** A thing in its box. Rarity is told by colour and by the number of small signs; better or worse by a form. */
export function tile(item, { words, mark = 'same', chosen = false, onclick, key, price }) {
  const { rarity = 0 } = item, el = make('button', { className: 'tile', icon: item.icon, key, onclick, about: [item.name, words.rarity[rarity], words[mark], item.isNew && words.fresh, price].filter(Boolean).join(', ') },
    make('u'), item.count > 1 ? make('b', { textContent: item.count }) : null, mark === 'same' ? null : make('em', { textContent: MARKS[mark], className: mark }), item.isNew ? make('s') : null, price === undefined ? null : make('small', { icon: 'coin' }, price));
  el.dataset.rarity = rarity; el.style.setProperty('--many', rarity); el.setAttribute('aria-pressed', chosen); return el;
}

/** What it is, and what it changes: a bar for what is, with what comes on top or goes. The longest fills its row. */
export function detail(item, worn, words, ...acts) {
  const all = compare(worn, item), most = Math.max(1, ...all.map(it => Math.max(it.now, it.then)));
  const rows = all.map(({ stat, now, then, by }) => { const bar = make('u'), el = make('li', { className: by > 0 ? 'better' : by < 0 ? 'worse' : '' }, make('span', { textContent: words.stats[stat] ?? stat }), bar, make('b', { textContent: worn && by ? `${then} ${by > 0 ? '▲' : '▼'}${Math.abs(by)}` : `${then}` })); bar.style.cssText = `--least:${Math.min(now, then) / most};--most:${Math.max(now, then) / most}`; return el; });
  const el = make('div', { className: 'detail' }, make('div', { className: 'photo', icon: item.icon }), make('header', {}, make('h3', { textContent: item.name }), make('p', { textContent: [words.rarity[item.rarity ?? 0], item.level && `${words.level} ${item.level}`].filter(Boolean).join(' · ') })), item.about ? make('p', { textContent: item.about }) : null, rows.length ? make('ul', {}, ...rows) : null, make('div', { className: 'acts' }, ...acts));
  el.dataset.rarity = item.rarity ?? 0; return el;
}

export function bag({ hero, slots, words = WORDS.en, level = () => Infinity, use = () => {}, changed = () => {}, figure, base = {} }) {
  let chosen = null, dropped = null;
  const kinds = slots.map(it => it.id);
  return (page, screens) => {
    const act = done => () => { const why = done(); if (!why) { chosen = null; changed(); } screens.draw(); if (why) screens.say(words[why] ?? why); };
    const pick = (id, item) => () => { if (item) item.isNew = false; chosen = id; screens.draw(); };
    const slot = ({ id, icon, name }) => {
      const item = hero.worn[id];
      if (item) return tile(item, { words, key: `worn-${id}`, chosen: chosen === `worn-${id}`, onclick: pick(`worn-${id}`) });
      const el = make('div', { className: 'tile empty', title: name }, sign(icon)); el.setAttribute('aria-label', name); return el;
    };
    const half = Math.ceil(slots.length / 2), middle = make('div', { className: 'figure' });
    if (figure) figure(middle); else middle.append(sign('person'));
    const grid = make('div', { className: 'grid' }, ...hero.bag.map(it => tile(it, { words, key: it.id, chosen: chosen === it.id, mark: kinds.includes(it.kind) ? verdict(hero.worn[it.kind], it) : 'same', onclick: pick(it.id, it) })), ...Array.from({ length: hero.room - hero.bag.length }, () => make('div', { className: 'tile empty' })));
    grid.dataset.rolls = '';
    const item = hero.bag.find(it => it.id === chosen), worn = chosen?.startsWith('worn-') && hero.worn[chosen.slice(5)], quiet = (textContent, done, key) => make('button', { className: 'quiet', textContent, key, onclick: act(done) });
    const side = item ? detail(item, hero.worn[item.kind], words,
      kinds.includes(item.kind) ? make('button', { textContent: words.wear, key: 'do', onclick: act(() => wear(hero, item.id, kinds, level())) }) : item.kind === 'use' ? make('button', { textContent: words.use, key: 'do', onclick: act(() => { use(takeOut(hero, item.id)); }) }) : null,
      quiet(words.drop, () => { dropped = takeOut(hero, item.id); }, 'drop'))
      : worn ? detail(worn, null, words, quiet(words.off, () => takeOff(hero, worn.kind), 'do'))
      : make('div', { className: 'detail none' }, make('p', { textContent: hero.bag.length ? words.choose : words.empty }), dropped ? quiet(`${words.undo}: ${dropped.name}`, () => { const why = add(hero, dropped); if (!why) dropped = null; return why; }, 'undo') : null);
    page.append(
      make('div', { className: 'doll' }, make('div', {}, ...slots.slice(0, half).map(slot)), middle, make('div', {}, ...slots.slice(half).map(slot)),
        make('ul', { className: 'sums' }, ...Object.entries(base).map(([stat, from]) => make('li', {}, make('span', { textContent: words.stats[stat] ?? stat }), make('b', { textContent: total(hero, stat, from) }))))),
      make('div', { className: 'store' }, make('div', { className: 'bar-line' }, make('span', { textContent: `${hero.bag.length} / ${hero.room}` }), make('button', { className: 'quiet', textContent: words.sort, key: 'sort', onclick: () => { sort(hero); screens.draw(); } })), grid), side);
  };
}
