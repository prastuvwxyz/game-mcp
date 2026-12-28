// Pages for kit/web/screens.js in a game of fear: the case where things must fit, the plan of the house, what was read.
// The rules are in pack.js, the case itself is painted by casetable.js, or by you: `.pack` is where its boxes lie.
//
//     { id: 'case', name: 'Case', icon: 'bag', draw: pages.pack({ pack, recipes, use: item => null, about: item => ({ name, text }), words }) }
import { combine, fits, move, recipe, size, take, tidy } from './pack.js';
import { make } from './screens.js';

export const WORDS = {
  en: { use: 'Use', move: 'Move', turn: 'Turn', combine: 'Combine', drop: 'Drop', tidy: 'Tidy up', with: 'With what?', back: 'Leave it', set: 'Put down', useless: 'That does not go together', full: 'No room', taken: 'Something lies there', empty: 'Empty. Every box counts.', choose: 'What do you need?', nothing: 'Nothing read yet.', here: 'You are here' },
  id: { use: 'Pakai', move: 'Pindah', turn: 'Putar', combine: 'Gabung', drop: 'Tinggalkan', tidy: 'Rapikan', with: 'Dengan apa?', back: 'Biarkan', set: 'Letakkan', useless: 'Keduanya tidak cocok', full: 'Tidak muat', taken: 'Sudah ada barang di situ', empty: 'Kosong. Tiap kotak berharga.', choose: 'Apa yang kamu butuhkan?', nothing: 'Belum ada yang dibaca.', here: 'Kamu di sini' },
};

/** `use(item)` gives null when it was used up, 'kept' when it stays, else why not. `state` is what casetable.js looks at. */
export function pack({ pack: own, recipes = [], use, about, left = () => {}, words = WORDS.en, state = {}, side = () => null }) {
  Object.assign(state, { pack: own, chosen: null, lifted: null });
  const find = id => own.items.find(it => it.id === id);
  return (page, screens) => {
    const again = why => { screens.draw(); if (why) screens.say(words[why] ?? why); }, act = (textContent, key, onclick, more = {}) => make('button', { textContent, key, onclick, ...more });
    const item = find(state.chosen), { lifted } = state, isMixing = state.mixing && item;
    const board = make('div', { className: 'pack' }); board.style.setProperty('--wide', own.wide); board.style.setProperty('--high', own.high);
    const put = (el, x, y, w, h) => { el.style.cssText = `left:${x / own.wide * 100}%;top:${y / own.high * 100}%;width:${w / own.wide * 100}%;height:${h / own.high * 100}%`; return el; };
    const set = () => { const why = move(own, lifted.id, lifted.x, lifted.y, lifted.turned); if (!why) state.lifted = null; again(why); };
    const lift = (it, isHeld) => { state.chosen = it.id; state.mixing = false; state.lifted = { id: it.id, x: it.x, y: it.y, turned: !!it.turned, isHeld }; };
    const shift = (dx, dy, turned = lifted.turned) => { const [w, h] = size({ ...find(lifted.id), turned }); Object.assign(state.lifted, { turned, x: Math.max(0, Math.min(own.wide - w, lifted.x + dx)), y: Math.max(0, Math.min(own.high - h, lifted.y + dy)) }); screens.draw(); };
    for (const it of own.items) {
      const isUp = lifted?.id === it.id, at = isUp ? { ...it, ...lifted } : it, el = put(make('button', { key: it.id, className: 'lying', about: [about(it).name, it.count].filter(Boolean).join(', ') }, it.count > 1 || it.most ? make('b', { textContent: it.count }) : null), at.x, at.y, ...size(at));
      el.setAttribute('aria-pressed', it.id === state.chosen); if (isUp) el.dataset.fits = fits(own, it, lifted.x, lifted.y, lifted.turned); if (isMixing && it !== item) el.toggleAttribute('data-goes', !!recipe(recipes, item, it));
      el.onclick = () => { if (state.dragged) { state.dragged = false; return; } if (isUp) set(); else if (isMixing && it !== item) { const why = combine(own, item.id, it.id, recipes); state.mixing = false; if (!why) state.chosen = own.items.at(-1).id; again(why); } else { state.lifted = null; state.chosen = it.id; again(); } };
      // Drawn with a finger or the mouse: up after a few points, down where it is let go, or back.
      el.onpointerdown = e => { if (isMixing) return; const box = board.getBoundingClientRect(), cell = box.width / own.wide, from = [e.clientX, e.clientY], was = isUp ? [lifted.x, lifted.y] : [it.x, it.y]; el.setPointerCapture(e.pointerId);
        el.onpointermove = m => { const dx = (m.clientX - from[0]) / cell, dy = (m.clientY - from[1]) / cell; if (!state.dragged && Math.hypot(dx, dy) < 0.25) return; if (!state.dragged) { if (isUp) state.lifted.isHeld = true; else lift(it, true); state.dragged = true; } const [w, h] = size({ ...it, turned: state.lifted.turned }); Object.assign(state.lifted, { x: Math.max(0, Math.min(own.wide - w, Math.round(was[0] + dx))), y: Math.max(0, Math.min(own.high - h, Math.round(was[1] + dy))) }); put(el, state.lifted.x, state.lifted.y, w, h); el.dataset.fits = fits(own, it, state.lifted.x, state.lifted.y, state.lifted.turned); };
        el.onpointerup = el.onpointercancel = e_ => { el.onpointermove = null; if (!state.dragged) return; const { x, y, turned } = state.lifted, why = e_.type === 'pointercancel' ? null : move(own, it.id, x, y, turned); state.lifted = null; setTimeout(() => { state.dragged = false; again(why); }); }; };
      board.append(el);
    }
    const what = item && about(item), hand = make('div', { className: 'detail' });
    if (lifted) hand.append(make('h3', { textContent: what.name }), make('div', { className: 'ways' }, ...[['left', -1, 0, '←'], ['up', 0, -1, '↑'], ['down', 0, 1, '↓'], ['right', 1, 0, '→']].map(([id, dx, dy, sign]) => act(sign, id, () => shift(dx, dy), { about: id }))), make('div', { className: 'acts' }, act(words.set, 'set', set), act(words.turn, 'turn', () => shift(0, 0, !lifted.turned)), act(words.back, 'back', () => { state.lifted = null; again(); })));
    else if (item) hand.append(make('div', { className: 'photo' }), make('h3', { textContent: what.name }), make('p', { textContent: isMixing ? words.with : what.text }), make('div', { className: 'acts' }, ...(isMixing ? [act(words.back, 'mix', () => { state.mixing = false; again(); })] : [
      what.canUse === false ? null : act(words.use, 'use', () => { const why = use(item); if (why === null) take(own, item.id); if (!find(item.id)) state.chosen = null; again(why === 'kept' ? null : why); }), act(words.move, 'move', () => { lift(item); screens.draw(); }), recipes.some(it => it.of.includes(item.kind)) ? act(words.combine, 'mix', () => { state.mixing = true; again(); }) : null, act(words.drop, 'drop', () => { left(take(own, item.id, item.count)); state.chosen = null; again(); })]).filter(Boolean)));
    else hand.append(make('p', { textContent: own.items.length ? words.choose : words.empty }));
    page.append(make('div', { className: 'store' }, board, make('div', { className: 'bar-line' }, act(words.tidy, 'tidy', () => { state.lifted = null; again(tidy(own)); }))), hand); const more = side(); if (more) page.append(more);
  };
}
