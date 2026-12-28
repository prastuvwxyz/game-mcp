// For kit/web/hud.js in a war of nations: who leads and how long still, who holds which place, what is said. Needs war.css.
//
//     draw: { nations: score({ nations, mine: 'iron' }), chat: talk() }
//     hud.step(dt, { nations: { score: war.score, left: war.left, wins: 1000, places: war.places }, chat: lines })
const put = (into, tag, className) => Object.assign(into.appendChild(document.createElement(tag)), { className });
const set = (el, name, value) => { if (el.style.getPropertyValue(name) !== value) el.style.setProperty(name, value); }, text = (el, it) => { if (el.textContent !== it) el.textContent = it; };

/** `nations`: { iron: { name, colour, sign } }: the sign tells them apart without their colour. Mine stands first and is larger. */
export const score = ({ nations, mine }) => (el, { score: all, left, wins, places }) => {
  if (!el.war) { el.replaceChildren(); el.classList.add('widget', 'war'); const row = put(el, 'div', 'sides'); el.war = { sides: Object.fromEntries([mine, ...Object.keys(nations).filter(it => it !== mine)].map(id => { const it = put(row, 'div', id === mine ? 'mine' : ''); it.style.setProperty('--tone', nations[id].colour); put(it, 'i', '').textContent = nations[id].sign; return [id, [it, put(it, 'b', '')]]; })), time: put(el, 'time', ''), places: put(el, 'div', 'places') }; }
  const most = Math.max(...Object.values(all)); for (const [id, [it, b]] of Object.entries(el.war.sides)) { text(b, String(Math.floor(all[id]))); set(it, '--share', (all[id] / wins).toFixed(3)); it.classList.toggle('leads', all[id] === most && most > 0); }
  text(el.war.time, `${Math.floor(left / 60)}:${String(Math.floor(left % 60)).padStart(2, '0')}`); const row = el.war.places; while (row.children.length < places.length) put(row, 'b', '');
  places.forEach((p, i) => { const it = row.children[i], who = p.owner ?? p.by; text(it, p.id); set(it, '--tone', who ? nations[who].colour : '#8a93a5'); set(it, '--share', p.share.toFixed(2)); it.className = `${p.owner ? 'held' : ''} ${p.isFought ? 'fought' : ''}`; it.title = p.owner ? nations[p.owner].name : ''; });
};

/** `lines`: [{ id, on: 'nation' | 'team' | 'all', who, text }], the last ones shown. A channel is told by its sign, too. */
export const talk = ({ most = 4, signs = { nation: '⚑', team: '♦', all: '●' } } = {}) => (el, lines) => {
  if (!el.lines) { el.replaceChildren(); el.classList.add('widget', 'talk'); el.lines = new Map(); el.setAttribute('role', 'log'); }
  const shown = lines.slice(-most); for (const [id, it] of el.lines) if (!shown.some(l => l.id === id)) { it.remove(); el.lines.delete(id); }
  for (const l of shown) if (!el.lines.has(l.id)) { const it = put(el, 'p', `on-${l.on}`); put(it, 'i', '').textContent = signs[l.on]; put(it, 'b', '').textContent = l.who; put(it, 'span', '').textContent = l.text; el.lines.set(l.id, it); }
};
