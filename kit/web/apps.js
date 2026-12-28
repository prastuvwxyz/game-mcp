// More apps for the phone of kit/web/phone.js: messages with work, the bank, the garage. Needs apps.css.
import { make } from './screens.js';

/** Work comes as messages. `all()`: [{ id, who, face, colour, lines: ['…'], pay, state: 'new' | 'taken' | 'done' }]. */
export function messages({ all, take, words }) {
  let chosen = null;
  return (page, screens) => {
    const list = all(), it = list.find(a => a.id === chosen) ?? list.find(a => a.state === 'taken') ?? list.find(a => a.state === 'new') ?? list[0]; it.isRead = true;
    const people = make('div', { className: 'people' }, ...list.map(a => { const el = make('button', { key: a.id, about: a.who, onclick: () => { chosen = a.id; screens.draw(); } }, make('i', { textContent: a.face }), a.isRead ? null : make('b', { className: 'dot', textContent: '1' })); el.style.setProperty('--app', a.colour); el.setAttribute('aria-pressed', a === it); return el; }));
    const talk = make('div', { className: 'talk' }, make('h4', { textContent: it.who }), ...it.lines.map(line => make('p', { textContent: line })), it.state === 'new' ? null : make('p', { className: 'mine', textContent: words.yes }), it.state === 'done' ? make('p', { textContent: words.paid(it.pay) }) : null); talk.dataset.rolls = '';
    page.append(people, talk, it.state === 'new' ? make('button', { className: 'main', key: 'do', onclick: () => { const why = take(it.id); screens.draw(); if (why) screens.say(why); } }, `${words.take} · $${it.pay}`) : make('p', { className: 'way' }, make('b', { textContent: it.state === 'done' ? words.done : words.now })));
  };
}

/** What came in and what went out; the newest first. */
export const bank = ({ money, all, words }) => page => { page.append(make('div', { className: 'sum' }, make('span', { textContent: words.have }), make('b', { textContent: `$${money().toLocaleString()}` })), Object.assign(make('ul', { className: 'moves' }, ...all().slice(0, 12).map(it => make('li', { className: it.much < 0 ? 'out' : 'in' }, make('span', { textContent: it.what }), make('b', { textContent: `${it.much < 0 ? '−' : '+'}$${Math.abs(it.much).toLocaleString()}` })))))); };

/** The car itself is seen behind the phone. `parts()`: [{ id, name, level, most, price }]; `paints`: ['#d9303e', …]. */
export function garage({ parts, paints, paint, buy, now, words }) {
  return (page, screens) => {
    const row = make('div', { className: 'paints' }, ...paints.map((colour, i) => { const el = make('button', { key: `paint${i}`, about: `${words.paint} ${i + 1}`, onclick: () => { paint(colour); screens.draw(); } }); el.style.setProperty('--app', colour); el.setAttribute('aria-pressed', colour === now()); return el; }));
    const list = make('div', { className: 'parts' }, ...parts().map(it => { const isFull = it.level >= it.most, el = make('button', { key: it.id, disabled: isFull, onclick: () => { const why = buy(it.id); screens.draw(); if (why) screens.say(why); } }, make('span', { textContent: it.name }), make('b', { textContent: isFull ? words.full : `$${it.price}` }), make('u')); el.style.setProperty('--level', it.level / it.most); return el; })); page.append(row, list);
  };
}
