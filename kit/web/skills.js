// The page with the tree of skills, for kit/web/screens.js. The rules are in gear.js.
import { forget, learn, refuse } from './gear.js';
import { WORDS } from './bag.js';
import { make, sign } from './screens.js';

const MORE = {
  en: { points: 'points', learn: 'Learn', reset: 'Reset points', most: 'Learned', first: 'First', now: 'Now', next: 'Next' },
  id: { points: 'poin', learn: 'Pelajari', reset: 'Reset poin', most: 'Dikuasai', first: 'Dulu', now: 'Sekarang', next: 'Berikutnya' },
};

/** `tree` as in gear.js, with `about: level => text`. x and y count in boxes. */
export function skills({ tree, hero, level = () => Infinity, language = 'en', changed = () => {} }) {
  const words = { ...WORDS[language], short: WORDS[language].points, ...MORE[language] };
  let chosen = tree[0].id;
  return (page, screens) => {
    const wide = Math.max(...tree.map(it => it.x)) + 1, high = Math.max(...tree.map(it => it.y)) + 1, place = it => screens.place?.spot?.(it, wide, high) ?? [(it.x + 0.5) / wide * 100, (it.y + 0.5) / high * 100];
    const lines = tree.flatMap(it => (it.needs ?? []).map(id => { const [x1, y1] = place(tree.find(a => a.id === id)), [x2, y2] = place(it); return `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}"${hero.learned[id] ? ' class="open"' : ''} vector-effect="non-scaling-stroke"/>`; })).join('');
    const board = make('div', { className: 'tree' }); board.style.setProperty('--wide', wide); board.style.setProperty('--high', high);
    board.innerHTML = `<svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">${lines}</svg>`;
    for (const it of tree) {
      const have = hero.learned[it.id] ?? 0, why = refuse(tree, hero, it.id, level()), state = have ? 'has' : why === 'needs' || why === 'level' ? 'shut' : 'open', [x, y] = place(it);
      const el = make('button', { className: `node ${state}`, key: it.id, icon: it.icon, about: `${it.name}, ${have}/${it.most ?? 1}`, onclick: () => { chosen = it.id; screens.draw(); } }, state === 'shut' ? make('em', {}, sign('lock')) : make('b', { textContent: `${have}/${it.most ?? 1}` }));
      el.style.cssText = `left:${x}%;top:${y}%`; el.setAttribute('aria-pressed', it.id === chosen); el.toggleAttribute('data-can', !why); board.append(el);
    }
    const it = tree.find(a => a.id === chosen), have = hero.learned[it.id] ?? 0, most = it.most ?? 1, why = refuse(tree, hero, it.id, level());
    const reason = why === 'needs' ? `${words.first}: ${it.needs.filter(id => !hero.learned[id]).map(id => tree.find(a => a.id === id).name).join(', ')}` : why === 'level' ? `${words.level} ${it.level}` : why === 'points' ? words.short : null;
    const grove = make('div', { className: 'grove' }, board); grove.dataset.rolls = ''; // opened, the finger is on a skill, never on the way back
    page.append(make('div', { className: 'store' }, make('div', { className: 'bar-line' }, make('span', {}, make('b', { textContent: hero.points }), ` ${words.points}`)), grove),
      make('div', { className: 'detail' }, make('header', { icon: it.icon }, make('h3', { textContent: it.name }), make('p', { textContent: `${have} / ${most}` })),
        have ? make('p', {}, make('b', { textContent: `${words.now}: ` }), it.about(have)) : null, have < most ? make('p', {}, make('b', { textContent: `${words.next}: ` }), it.about(have + 1)) : null, reason ? make('p', { className: 'why', textContent: reason }) : null,
        make('div', { className: 'acts' }, make('button', { key: 'do', textContent: why === 'full' ? words.most : words.learn, disabled: !!why, onclick: () => { learn(tree, hero, it.id, level()); changed(); screens.draw(); } }), make('button', { className: 'quiet', textContent: words.reset, key: 'reset', disabled: !Object.keys(hero.learned).length, onclick: () => { forget(tree, hero); changed(); screens.draw(); } }))));
  };
}
