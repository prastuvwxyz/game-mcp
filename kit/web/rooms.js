// Two pages for kit/web/screens.js in a game of fear: the plan of the house as the hero draws it, and what was read.
import { WORDS } from './case.js';
import { make } from './screens.js';

const shaky = (pen, x, y, w, h, i) => { const off = k => Math.sin(i * 7.3 + k * 2.1) * 1.6; pen.beginPath(); pen.moveTo(x + off(1), y + off(2)); pen.lineTo(x + w + off(3), y + off(4)); pen.lineTo(x + w + off(5), y + h + off(6)); pen.lineTo(x + off(7), y + h + off(8)); pen.closePath(); };

/** Rooms seen are drawn, the others are not there. `known()` gives { seen: Set, clear: Set }: what still holds something is red. */
export function plan({ house, known, hero, goal = () => null, words = WORDS.en }) {
  return page => {
    const { rooms, doors } = house, { seen, clear } = known(), x0 = Math.min(...rooms.map(r => r.x)), z0 = Math.min(...rooms.map(r => r.z)), wide = Math.max(...rooms.map(r => r.x + r.w)) - x0, deep = Math.max(...rooms.map(r => r.z + r.d)) - z0;
    const sheet = make('div', { className: 'paper plan' }), canvas = make('canvas'), pad = 1.3, s = 64, pen = canvas.getContext('2d'); canvas.width = (wide + pad * 2) * s; canvas.height = (deep + pad * 2) * s; const at = (x, z) => [(x - x0 + pad) * s, (z - z0 + pad) * s];
    sheet.style.aspectRatio = canvas.width / canvas.height; pen.lineJoin = pen.lineCap = 'round';
    rooms.forEach((r, i) => { const [x, y] = at(r.x, r.z), isSeen = seen.has(r.id); shaky(pen, x, y, r.w * s, r.d * s, i); pen.fillStyle = !isSeen ? 'transparent' : clear.has(r.id) ? 'rgb(52 92 120 / .3)' : 'rgb(178 42 30 / .34)'; pen.fill(); pen.setLineDash(isSeen ? [] : [6, 16]); pen.strokeStyle = isSeen ? '#2b2118' : 'rgb(43 33 24 / .4)'; pen.lineWidth = isSeen ? 6 : 3; pen.stroke(); pen.setLineDash([]); });
    for (const it of doors) if (it.between.some(id => seen.has(id))) { const [x, y] = at(it.x, it.z), w = s * 0.55, h = s * 0.16; pen.fillStyle = it.lock ? '#a02418' : it.isOpen ? '#efe4c8' : '#2b2118'; pen.save(); pen.translate(x, y); if (!it.isAlong) pen.rotate(Math.PI / 2); pen.fillRect(-w, -h, w * 2, h * 2); if (it.lock) { pen.strokeStyle = '#a02418'; pen.lineWidth = 7; pen.beginPath(); pen.moveTo(-w * 0.7, -w * 0.7); pen.lineTo(w * 0.7, w * 0.7); pen.moveTo(w * 0.7, -w * 0.7); pen.lineTo(-w * 0.7, w * 0.7); pen.stroke(); } pen.restore(); }
    const room = house.roomAt(hero.x, hero.z), end = goal();
    if (end) { const [x, y] = at(end.x, end.z); pen.strokeStyle = '#b3241a'; pen.lineWidth = 7; pen.beginPath(); pen.ellipse(x, y, s * 0.75, s * 0.6, 0.2, 0.3, 6.9); pen.stroke(); }
    if (room) { const [x, y] = at(hero.x, hero.z); pen.save(); pen.translate(x, y); pen.rotate(hero.turn); pen.fillStyle = '#17130e'; pen.beginPath(); pen.moveTo(0, -s * 0.42); pen.lineTo(s * 0.3, s * 0.3); pen.lineTo(0, s * 0.14); pen.lineTo(-s * 0.3, s * 0.3); pen.fill(); pen.restore(); }
    sheet.append(canvas, ...rooms.filter(r => seen.has(r.id)).map(r => { const el = make('span', { textContent: r.name }); el.style.cssText = `left:${(r.x + r.w / 2 - x0 + pad) / (wide + pad * 2) * 100}%;top:${(r.z + (r.d > 3.5 ? r.d * 0.28 : r.d / 2) - z0 + pad) / (deep + pad * 2) * 100}%`; return el; }));
    canvas.setAttribute('role', 'img'); canvas.setAttribute('aria-label', room ? `${words.here}: ${room.name}` : ''); page.append(sheet);
  };
}

/** `all()`: [{ id, name, text, hand }], the newest first. What was found lies on the left, one sheet is read. */
export function notes({ all, words = WORDS.en }) {
  let chosen = null;
  return (page, screens) => {
    const list = all(), it = list.find(a => a.id === chosen) ?? list[0]; if (!it) { page.append(make('div', { className: 'detail none' }, make('p', { textContent: words.nothing }))); return; }
    it.isRead = true; const heap = make('div', { className: 'heap' }, ...list.map((a, i) => { const el = make('button', { key: a.id, textContent: a.name, onclick: () => { chosen = a.id; screens.draw(); } }); el.style.setProperty('--lean', `${[-2.5, 1.6, -0.8, 2.4][i % 4]}deg`); el.setAttribute('aria-pressed', a === it); return el; }));
    const sheet = make('article', { className: `paper ${it.hand ? 'hand' : ''}` }, make('h3', { textContent: it.name }), ...it.text.split('\n').map(line => make('p', { textContent: line }))); sheet.dataset.rolls = ''; sheet.tabIndex = 0; page.append(heap, sheet);
  };
}
