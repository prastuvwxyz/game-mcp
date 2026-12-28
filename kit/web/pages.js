// Pages for kit/web/screens.js: quests and a shop. The rules are in gear.js.
import { buy, cost, sell, verdict, worth } from './gear.js';
import { WORDS, detail, tile } from './bag.js';
import { make } from './screens.js';

const MORE = {
  en: { follow: 'Follow', following: 'Followed', done: 'Done', reward: 'Reward', buy: 'Buy', sell: 'Sell', nothing: 'Nothing to sell.', noQuest: 'No quest. People with a sign over their head have one.', after: 'left after it' },
  id: { follow: 'Ikuti', following: 'Diikuti', done: 'Selesai', reward: 'Hadiah', buy: 'Beli', sell: 'Jual', nothing: 'Tidak ada yang bisa dijual.', noQuest: 'Belum ada misi. Orang dengan tanda di kepalanya punya misi.', after: 'sisa sesudahnya' },
};

/** quests: [{ id, name, icon, on: [0.4, 0.6], about, steps: [{ text, have, need }], reward: [['coin', 120]], isDone }]; `followed()` and `follow(id)`: one at a time. */
export function quests({ all, followed, follow, language = 'en' }) {
  const words = MORE[language]; let chosen = null;
  return (page, screens) => {
    const list = [...all()].sort((a, b) => !!a.isDone - !!b.isDone), it = list.find(a => a.id === (chosen ?? followed())) ?? list[0];
    if (!it) { page.append(make('div', { className: 'detail none' }, make('p', { textContent: words.noQuest }))); return; }
    const rows = make('div', { className: 'list' }, ...list.map(a => { const el = make('button', { key: a.id, icon: a.isDone ? 'check' : a.icon ?? (a.id === followed() ? 'pin' : 'flag'), className: a.isDone ? 'done' : a.id === followed() ? 'followed' : '', onclick: () => { chosen = a.id; screens.draw(); } }, make('span', { textContent: a.name })); el.setAttribute('aria-pressed', a === it); if (a.on) el.style.cssText = `left:${a.on[0] * 100}%;top:${a.on[1] * 100}%`; return el; }));
    rows.dataset.rolls = '';
    page.append(rows, make('div', { className: 'detail' }, it.icon ? make('div', { className: 'photo', icon: it.icon }) : null, make('h3', { textContent: it.name }), make('ul', { className: 'steps' }, ...it.steps.map(s => make('li', { className: s.have >= s.need ? 'better' : '' }, make('span', { textContent: s.text }), make('b', { textContent: s.have >= s.need ? '✓' : `${s.have}/${s.need}` })))), make('p', { textContent: it.about }),
      make('div', { className: 'purse' }, make('span', { textContent: words.reward }), ...it.reward.map(([icon, many]) => make('span', { icon }, many))),
      make('div', { className: 'acts' }, it.isDone ? make('p', { textContent: words.done }) : make('button', { key: 'do', textContent: it.id === followed() ? words.following : words.follow, disabled: it.id === followed(), onclick: () => { follow(it.id); screens.draw(); } }))));
  };
}

/** `stock()` gives what is for sale. Each thing says what it costs and what is left after it. */
export function shop({ hero, stock, slots, language = 'en', changed = () => {} }) {
  const words = { ...WORDS[language], ...MORE[language] }, kinds = slots.map(it => it.id); let side = 'buy', chosen = null;
  return (page, screens) => {
    const isBuying = side === 'buy', all = isBuying ? stock() : hero.bag, item = all.find(it => it.id === chosen) ?? (isBuying && chosen === null ? all[0] : null), price = it => isBuying ? cost(it) : worth(it); // gone: nothing is chosen, or a second click takes the next thing
    const grid = make('div', { className: 'grid' }, ...all.map(it => tile({ ...it, isNew: false }, { words, key: it.id, chosen: it === item, price: price(it), mark: isBuying && kinds.includes(it.kind) ? verdict(hero.worn[it.kind], it) : 'same', onclick: () => { chosen = it.id; screens.draw(); } })));
    grid.dataset.rolls = '';
    const sides = make('div', { className: 'bar-line' }, ...['buy', 'sell'].map(it => { const el = make('button', { className: 'quiet', key: it, textContent: words[it], onclick: () => { side = it; chosen = null; screens.draw(); } }); el.setAttribute('aria-pressed', it === side); return el; }));
    const left = item && (isBuying ? hero.money - cost(item) : hero.money + worth(item)), act = () => { chosen = item.id; const why = isBuying ? buy(hero, { ...item, id: `${item.id}-${hero.bought = (hero.bought ?? 0) + 1}` }) : sell(hero, item.id); if (!why) changed(); screens.draw(); if (why) screens.say(words[why]); };
    page.append(make('div', { className: 'store' }, sides, grid), item ? detail(item, isBuying && kinds.includes(item.kind) ? hero.worn[item.kind] : null, words, make('button', { key: 'do', icon: 'coin', disabled: left < 0, onclick: act }, make('span', { textContent: `${words[side]} · ${price(item)}` })), make('p', { className: left < 0 ? 'why' : '', textContent: left < 0 ? words.money : `${left} ${words.after}` })) : make('div', { className: 'detail none' }, make('p', { textContent: all.length ? words.choose : words.nothing })));
  };
}
