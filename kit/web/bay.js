// The page where a machine is put together, for kit/web/screens.js: the names stand around it, a line goes from each to
// its part (deck.js draws both), what fits lies below. The rules are in rig.js. It needs war.css.
import { SLOTS, carries, changes, fit, gives, goes, power, refuse, weight, withPart } from './rig.js';
import { make } from './screens.js';

export const WORDS = {
  en: { slots: { head: 'Head', core: 'Core', left: 'Left arm', right: 'Right arm', legs: 'Legs', back: 'Back' }, stats: { armour: 'Armour', damage: 'Damage', speed: 'Speed', range: 'Range' }, weight: 'Weight', power: 'Power', fit: 'Fit it', fitted: 'Fitted', why: { weight: 'Too heavy for these legs', power: 'The core gives too little power', slot: 'Does not go there' } },
  id: { slots: { head: 'Kepala', core: 'Inti', left: 'Lengan kiri', right: 'Lengan kanan', legs: 'Kaki', back: 'Punggung' }, stats: { armour: 'Armor', damage: 'Daya rusak', speed: 'Kecepatan', range: 'Jangkauan' }, weight: 'Bobot', power: 'Daya', fit: 'Pasang', fitted: 'Terpasang', why: { weight: 'Terlalu berat untuk kaki ini', power: 'Daya dari inti tidak cukup', slot: 'Tidak cocok di situ' } },
};
/** On which side of the picture: the machine looks at you, so its right arm is on your left. */
const PLACES = { right: 'a', head: 'a', legs: 'a', left: 'b', back: 'b', core: 'b' };

/** `parts()`: all that is owned. `picture(part)`: its picture. `state.slot` and `state.part` say what is looked at; `show(rig)` puts a rig on the platform. */
export function bay({ rig, parts, picture, state, show = () => {}, changed = () => {}, words = WORDS.en }) {
  state.slot ??= 'right';
  return (page, screens) => {
    const { slot } = state, list = parts().filter(it => goes(it, slot)), part = list.find(it => it.id === state.part) ?? rig[slot], isOn = part.id === rig[slot].id, why = isOn ? null : refuse(rig, slot, part), next = withPart(rig, slot, part), again = () => screens.draw(); show(next);
    const names = ['a', 'b'].map(side => make('div', { className: `names ${side}` }, ...SLOTS.filter(it => PLACES[it] === side).map(it => { const el = make('button', { key: `slot-${it}`, onclick: () => { state.slot = it; state.part = null; again(); } }, make('small', { textContent: words.slots[it] }), make('b', { textContent: (it === slot ? part : rig[it]).name })); el.dataset.slot = it; el.setAttribute('aria-pressed', it === slot); return el; })));
    const gauge = (name, now, then, most) => { const el = make('div', { className: `gauge ${then > most ? 'over' : ''}` }, make('span', { textContent: name }), make('u'), make('b', { textContent: `${then} / ${most}` })); el.style.cssText = `--now:${Math.min(1, now / most)};--then:${Math.min(1, then / most)}`; return el; };
    const tray = make('div', { className: 'tray' }, ...list.map(it => { const isWorn = it.id === rig[slot].id, bad = isWorn ? null : refuse(rig, slot, it), el = make('button', { key: it.id, about: [it.name, isWorn && words.fitted, bad && words.why[bad]].filter(Boolean).join(', '), onclick: () => { state.part = it.id; again(); } }, make('i'), make('span', { textContent: it.name }), isWorn ? make('em', { textContent: '●' }) : bad ? make('em', { className: 'bad', textContent: '✕' }) : null); el.firstChild.style.backgroundImage = `url(${picture(it)})`; el.setAttribute('aria-pressed', it.id === part.id); return el; }));
    const rows = changes(rig, slot, part).filter(it => it.now || it.then).map(it => make('li', { className: it.by > 0 ? 'better' : it.by < 0 ? 'worse' : '' }, make('span', { textContent: words.stats[it.stat] }), make('b', { textContent: it.by ? `${it.then} ${it.by > 0 ? '▲' : '▼'}${Math.abs(it.by)}` : it.then })));
    page.append(...names, make('div', { className: 'gauges' }, gauge(words.weight, weight(rig), weight(next), carries(next)), gauge(words.power, power(rig), power(next), gives(next))),
      make('div', { className: 'below' }, tray, make('div', { className: 'detail' }, make('h3', { textContent: part.name }), make('ul', {}, ...rows), why ? make('p', { className: 'why', textContent: words.why[why] }) : null, make('button', { className: 'main', key: 'do', disabled: isOn || !!why, textContent: isOn ? words.fitted : words.fit, onclick: () => { fit(rig, slot, part); changed(); again(); } }))));
  };
}
