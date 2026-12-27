/**
 * The HUD of a game from a plan and a skin (`game-mcp hud <genre> --folder hud`): bars, numbers, icons, buttons and
 * messages at their places, inside the safe area of a phone. It touches the page only when a value has changed.
 *
 *     const hud = new Hud(document.body, plan, { press: id => input.key(id, true), release: id => input.key(id, false) });
 *     // once in every step, with the time of the game, so that a test sees the same:
 *     hud.step(1 / 60, { health: { now: 62, most: 100 }, score: 1250, ammo: { now: 7, most: 30 }, dash: { wait: 0.4 } });
 *     hud.say('Wave 3');  hud.warn('health');  hud.lead('goal', x, y);  hud.hide(true);
 *
 * A thing with `when: "changed"` goes away when nothing happened to it for `rest` seconds, and is back at once.
 * Your own drawing for one thing: `draw: { health(el, value) { … } }`. A bar needs no colour to be understood: it has
 * an icon, and its number. The page also needs `kit/web/hud.css`, and the `skin.css` that the command writes.
 */
const SIDES = { t: 'top', m: 'middle', b: 'bottom' };

const compact = n => (Math.abs(n) < 1e4 ? String(Math.round(n)) : new Intl.NumberFormat('en', { notation: 'compact', maximumSignificantDigits: 3 }).format(n));
const clock = s => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;

export class Hud {
  things = new Map(); time = 0; #waiting = []; #told = 0;

  constructor(into, plan, { press = () => {}, release = () => {}, draw = {}, rest = 4 } = {}) {
    Object.assign(this, { plan, draw, rest });
    this.root = into.appendChild(document.createElement('div'));
    this.root.className = 'hud';
    this.places = Object.fromEntries(['tl', 'tc', 'tr', 'ml', 'mc', 'mr', 'bl', 'bc', 'br'].map(at => {
      const el = this.root.appendChild(document.createElement('div'));
      el.className = `${SIDES[at[0]]} ${at[1]}`;
      return [at, el];
    }));
    for (const it of plan.elements) if (this.places[it.place]) this.#add(it, press, release);
    this.words = this.places.tc.appendChild(document.createElement('div'));
    this.words.className = 'thing'; this.words.dataset.gone = ''; this.words.setAttribute('role', 'status');
  }

  #add(it, press, release) {
    const isButton = it.form === 'button', el = document.createElement(isButton ? 'button' : 'div');
    el.className = `thing ${it.size ?? ''} ${it.first ? 'first' : ''} ${it.bare ? 'bare' : ''}`; el.id = `hud-${it.id}`; if (it.icon) el.dataset.icon = it.icon;
    if (it.icon) { const icon = el.appendChild(document.createElement('i')); icon.style.backgroundImage = `var(--${isButton ? it.first ? 'main' : 'key' : 'icon'}-${it.icon})`; }
    const own = { it, el, shown: null, changed: 0, late: 1, text: null, bar: null };
    if (it.form === 'bar') { own.bar = el.appendChild(document.createElement('div')); own.bar.className = `bar ${it.second ? 'second' : ''}`; own.bar.append(document.createElement('b'), document.createElement('b')); }
    if (isButton) {
      own.wait = el.appendChild(document.createElement('u'));
      const down = on => e => { e.preventDefault(); if (on) el.setPointerCapture?.(e.pointerId); el.toggleAttribute('data-down', on); el.classList.toggle('let', !on); (on ? press : release)(it.id); };
      el.onpointerdown = down(true); el.onpointerup = el.onpointercancel = down(false);
    }
    own.text = el.appendChild(document.createElement('span'));
    if (it.form === 'pips') { own.pips = own.text; own.icon = el.firstChild; }
    if (isButton) own.text.textContent = it.label;
    el.setAttribute('aria-label', it.label);
    this.places[it.place].append(el); this.things.set(it.id, own);
  }

  /** `values` by id: a number, a text, `{ now, most }`, `{ wait: 0..1 }` for a button, `null` for not there. */
  step(dt, values = {}) {
    this.time += dt;
    for (const [id, own] of this.things) {
      const value = values[id], { it, el } = own;
      if (value !== undefined) this.#show(own, value);
      if (own.bar && own.late > own.share) { own.late = this.time - own.changed > 0.35 ? Math.max(own.share, own.late - dt * 1.2) : own.late; own.bar.style.setProperty('--late', own.late); }
      if (it.when === 'changed') { const rests = this.time - own.changed > this.rest && !own.low; if (rests !== own.rests) el.toggleAttribute('data-rest', own.rests = rests); }
    }
    if (this.#told && this.time > this.#told) { this.words.dataset.gone = ''; this.#told = 0; }
    if (!this.#told && this.#waiting.length) { const text = this.#waiting.shift(); this.words.textContent = text; delete this.words.dataset.gone; this.#told = this.time + Math.max(1.5, 0.8 + text.length * 0.06); }
  }

  #show(own, value) {
    const { it, el } = own, now = value?.now ?? value, most = value?.most, key = `${now}|${most}|${value?.wait}`;
    if (key === own.shown && !(value === Object(value) && this.draw[it.id])) return;
    const first = own.shown === null; own.shown = key; own.changed = this.time;
    el.toggleAttribute('data-gone', value === null);
    if (value === null) return;
    if (this.draw[it.id]) { this.draw[it.id](el, value); return; }
    if (it.form === 'button') { own.wait.style.setProperty('--wait', value.wait ?? 0); el.setAttribute('aria-disabled', !!value.wait); return; }
    if (own.bar) {
      const before = own.share; own.share = Math.max(0, Math.min(1, now / most)); own.fell = before - own.share > 0.04; if (first || own.share > own.late) own.late = own.share;
      own.bar.style.setProperty('--share', own.share); own.bar.style.setProperty('--late', own.late);
      own.low = !!it.low && own.share <= it.low; el.classList.toggle('low', own.low);
    }
    if (own.pips) { own.icon.hidden = true; own.pips.replaceChildren(...Array.from({ length: most ?? now }, (_, i) => { const pip = own.icon.cloneNode(); pip.hidden = false; pip.classList.toggle('gone', i >= now); return pip; })); return; }
    if (it.form === 'sign') return;
    own.text.textContent = it.form === 'time' ? clock(now) : typeof now !== 'number' ? now : most !== undefined && it.form !== 'bar' ? `${compact(now)}/${compact(most)}` : compact(now);
    if (!first && (own.fell || it.form === 'number')) { el.classList.remove('pop'); void el.offsetWidth; el.classList.add('pop'); }
  }

  /** One message at a time, each for as long as it takes to read. */
  say(text) { if (this.#waiting.length < 4) this.#waiting.push(text); }
  /** Look here, even when it rested. */
  warn(id) { const own = this.things.get(id); own.changed = this.time; own.el.classList.add('pop'); }
  /** A sign for a place in the world; at the edge, with an arrow, when that is outside. x and y in pixels. */
  lead(id, x, y) {
    let el = this.things.get(`lead ${id}`);
    if (!el) { el = this.root.appendChild(document.createElement('div')); el.className = 'lead thing bare'; el.innerHTML = '<i style="background-image:var(--icon-pin)"></i>'; this.things.set(`lead ${id}`, el = { el, it: {}, shown: '' }); }
    const edge = 48, dx = x - innerWidth / 2, dy = y - innerHeight / 2, far = Math.max(Math.abs(dx) / (innerWidth / 2 - edge), Math.abs(dy) / (innerHeight / 2 - edge), 1), out = far > 1;
    el.el.firstChild.style.cssText = `background-image:var(--icon-${out ? 'arrow' : 'pin'});transform:rotate(${out ? Math.atan2(dy, dx) + Math.PI / 2 : 0}rad)`;
    el.el.style.transform = `translate(${innerWidth / 2 + dx / far}px,${innerHeight / 2 + dy / far}px) translate(-50%,-50%)`;
  }
  /** For a film or a menu. */
  hide(away) { this.root.toggleAttribute('data-away', away); }
}
