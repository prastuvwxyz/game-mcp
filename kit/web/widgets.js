/**
 * What a full HUD shows besides bars and numbers: effects with their time, the team, a map, and which of it when. Each is
 * a `draw` for kit/web/hud.js. It needs kit/web/screens.css.
 *
 *     new Hud(document.body, plan, { draw: { buffs: effects(6), team: team(), map: map({ paint, reach: 900 }), skills: hotbar() } })
 *     hud.step(dt, { buffs: [{ id: 'haste', icon: 'wind', left: 4, of: 8 }], team: [{ id: 'ayu', icon: 'person', health: 0.4 }],
 *       map: { x, y, turn, marks: [{ x, y, kind: 'goal' }] } });
 *     const modes = new Modes(hud, { fight: ['boss', 'skill-1'], town: ['money'] });  modes.step(dt, 'town');
 */
const put = (parent, className) => Object.assign(parent.appendChild(document.createElement('div')), { className });
/** Built, never written as HTML: names and signs may come from a server or another player. */
const signed = (icon, ...tags) => { const el = document.createElement('div'), i = el.appendChild(document.createElement('i')); if (/^[\w-]+$/.test(icon)) i.style.backgroundImage = `var(--icon-${icon})`; for (const tag of tags) el.append(document.createElement(tag)); return el; };
const same = (parent, list, fresh) => { // one box for each id, in this order, made once
  const own = parent.boxes ??= new Map(), wanted = new Set(list.map(it => it.id));
  for (const [id, el] of own) if (!wanted.has(id)) { el.remove(); own.delete(id); }
  list.forEach((it, i) => { let el = own.get(it.id); if (!el) own.set(it.id, el = fresh(it)); if (parent.children[i] !== el) parent.insertBefore(el, parent.children[i] ?? null); });
  return own;
};
const host = el => el.host ??= (el.replaceChildren(), el.classList.add('widget'), put(el, ''));
const set = (el, name, value) => { if (el.style.getPropertyValue(name) !== value) el.style.setProperty(name, value); };

/** `of`: how long it lasts; without it, it stays until its cause is gone. The bad ones first, then what ends first; the rest is a number. When they do not fit, the oldest must not vanish silently. */
export const effects = (most = 6) => (el, all) => {
  const box = host(el); box.className = 'effects';
  const list = [...all].sort((a, b) => !!b.bad - !!a.bad || (b.weight ?? 0) - (a.weight ?? 0) || (a.left ?? 1e9) - (b.left ?? 1e9)), shown = list.slice(0, most), more = list.length - shown.length;
  const own = same(box, shown, it => { const el = signed(it.icon, 'b'); el.className = it.bad ? 'bad' : 'good'; el.title = it.name ?? it.id; return el; });
  for (const it of shown) { const el = own.get(it.id), text = it.count > 1 ? it.count : it.of && it.left < 10 ? Math.ceil(it.left) : ''; set(el, '--left', (it.of ? it.left / it.of : 1).toFixed(2)); if (el.lastChild.textContent !== `${text}`) el.lastChild.textContent = text; el.classList.toggle('ends', it.left < 3); }
  box.dataset.more = more > 0 ? `+${more}` : '';
};

/** Who is hurt stands out by itself; who is down gets a sign, not only a grey bar. */
export const team = () => (el, all) => {
  const box = host(el); box.className = 'team';
  const own = same(box, all, it => { const el = signed(it.icon, 'span', 'u'); el.querySelector('span').textContent = it.name ?? it.id; return el; });
  for (const it of all) { const el = own.get(it.id); set(el, '--health', it.health.toFixed(2)); el.classList.toggle('hurt', it.health > 0 && it.health < 0.35); el.classList.toggle('down', it.health <= 0); }
};

/** The skills on a computer: the key on each, a shade while it waits, and another one when only the mana is missing. */
export const hotbar = () => (el, all) => {
  const box = host(el); box.className = 'hotbar';
  const own = same(box, all, it => { const el = signed(it.icon, 'kbd'); el.lastChild.textContent = it.key; return el; });
  for (const it of all) { const el = own.get(it.id); set(el, '--wait', (it.wait ?? 0).toFixed(2)); el.classList.toggle('dry', !!it.isDry); }
};

const FORMS = { // told apart by form too, not by colour alone
  goal: ['#ffd23f', (c, s) => { c.moveTo(0, -s * 1.5); c.lineTo(s, 0); c.lineTo(0, s * 1.5); c.lineTo(-s, 0); }], enemy: ['#ff5468', (c, s) => { c.moveTo(0, -s); c.lineTo(s, s * 0.8); c.lineTo(-s, s * 0.8); }],
  friend: ['#5fd0ff', (c, s) => c.arc(0, 0, s * 0.8, 0, 7)], shop: ['#8fe388', (c, s) => c.rect(-s * 0.8, -s * 0.8, s * 1.6, s * 1.6)],
};
/** Round, north up, the hero in the middle. A goal that is too far stays on the edge. `paint(pen)` draws the ground, in the units of the world. */
export const map = ({ paint = () => {}, reach = 800, size = 96, every = 4 } = {}) => {
  let turn = 0;
  return (el, { x, y, turn: looks = 0, marks = [] }) => {
    const box = host(el); box.className = 'map';
    const canvas = box.canvas ??= box.appendChild(document.createElement('canvas'));
    if (turn++ % every) return; // a map may lag a little; the game may not
    const px = size * 2; if (canvas.width !== px) { canvas.width = canvas.height = px; canvas.style.width = canvas.style.height = `calc(${size}px*var(--hud-scale,1))`; }
    const pen = canvas.getContext('2d'), scale = size / reach;
    pen.setTransform(1, 0, 0, 1, 0, 0); pen.clearRect(0, 0, px, px); pen.save(); pen.translate(size, size); pen.scale(scale, scale); pen.translate(-x, -y); paint(pen); pen.restore();
    for (const mark of [...marks].sort((a, b) => (a.kind === 'goal') - (b.kind === 'goal'))) {
      let dx = (mark.x - x) * scale, dy = (mark.y - y) * scale; const far = Math.hypot(dx, dy), edge = size - 16;
      if (far > edge) { if (mark.kind !== 'goal') continue; dx *= edge / far; dy *= edge / far; }
      const [colour, form] = FORMS[mark.kind]; pen.setTransform(1, 0, 0, 1, size + dx, size + dy); pen.beginPath(); form(pen, 9); pen.closePath(); pen.fillStyle = colour; pen.strokeStyle = '#0a0e1c'; pen.lineWidth = 4; pen.stroke(); pen.fill();
    }
    pen.setTransform(1, 0, 0, 1, size, size); pen.rotate(looks); pen.beginPath(); pen.moveTo(13, 0); pen.lineTo(-9, 9); pen.lineTo(-4, 0); pen.lineTo(-9, -9); pen.closePath(); pen.fillStyle = '#fff'; pen.strokeStyle = '#0a0e1c'; pen.lineWidth = 4; pen.stroke(); pen.fill();
  };
};

/** The same HUD in a fight, on the way and in town: only what helps there. What no mode names is always there. The first
 * mode begins at once and is left only after `calm` seconds, so that nothing flickers between two blows. */
export class Modes {
  now = null; #rest = 0;
  constructor(hud, modes, calm = 2.5) { this.first = Object.keys(modes)[0]; this.calm = calm; this.hud = hud; this.modes = modes; this.named = new Set(Object.values(modes).flat()); }
  step(dt, mode) {
    this.#rest = mode === this.first ? this.calm : this.#rest - dt;
    if (mode === this.now || this.#rest > 0 && this.now === this.first) return;
    this.now = mode; const shown = new Set(this.modes[mode]);
    for (const [id, { el }] of this.hud.things) { const off = this.named.has(id) && !shown.has(id); el.toggleAttribute('data-off', off); el.inert = off; }
  }
}
