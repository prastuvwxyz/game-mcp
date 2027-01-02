/**
 * The window over the game with its tabs: bag, skills, quests, shop. One of each: a way in, a way out, a place where the
 * finger was. For keyboard, stick, mouse and touch. The pages are in bag.js and pages.js. It needs kit/web/screens.css.
 *
 *     const screens = new Screens(document.body, { tabs: [{ id: 'bag', name: 'Bag', icon: 'bag', draw, news: () => 2 }], purse: () => [['coin', 120]], close: () => { … } });
 *     screens.open('bag');      // the game stands still while screens.isOpen
 *     screens.go('left');       // for a gamepad: up, down, left, right, ok, back, next, before
 *
 * `draw(page, screens)` fills the page anew each time. What can be pressed gets a `key`, so the finger stays where it was.
 */
import { live } from './brush.js';

export function make(tag, props = {}, ...kids) {
  const el = document.createElement(tag), { icon, key, about, ...rest } = props;
  Object.assign(el, rest); el.append(...kids.filter(it => it !== null && it !== undefined && it !== false));
  if (icon) el.prepend(sign(icon));
  if (key) el.dataset.key = key;
  if (about) el.setAttribute('aria-label', about);
  return el;
}
/** A thing has its own picture when there is one, else the sign. */
export function sign(icon) { const el = document.createElement('i'); el.style.backgroundImage = `var(--thing-${icon}, var(--icon-${icon}))`; el.dataset.icon = icon; return el; }

const HOW = { ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right', Escape: 'back', KeyQ: 'before', KeyE: 'next' };

export class Screens {
  isOpen = false; #keys = {}; #touched = false; #said = 0;

  constructor(into, { tabs, place, purse = () => [], close = () => {}, words = {}, isCalm = () => false }) {
    Object.assign(this, { tabs, place, purse, close, isCalm, words: { close: 'Close', ...words } }); this.at = tabs[0].id;
    this.root = into.appendChild(make('div', { className: 'menu screens', hidden: true }));
    this.root.setAttribute('role', 'dialog'); this.root.setAttribute('aria-modal', 'true'); this.root.tabIndex = -1;
    // A click beside everything takes the focus away, and with it the keyboard: it stays in the window. But another window may have it.
    this.root.addEventListener('focusout', () => queueMicrotask(() => { if (this.isOpen && (document.activeElement ?? document.body) === document.body) this.root.focus({ preventScroll: true }); }));
    this.root.addEventListener('pointerdown', () => { this.#touched = true; });
    // The finger that opened it is still down: its click must not choose what appeared under it.
    this.root.addEventListener('click', e => { if (e.detail && !this.#touched) { e.stopPropagation(); e.preventDefault(); } }, true);
    this.root.addEventListener('keydown', e => { if (e.repeat && (e.code === 'Enter' || e.code === 'Space')) e.preventDefault(); const how = HOW[e.code]; if (how) { e.preventDefault(); this.go(how); } e.stopPropagation(); });
    this.root.addEventListener('focusin', e => { const { key } = e.target.dataset; if (key) this.#keys[this.at] = key; });
  }

  open(id = this.at) {
    const isNew = !this.isOpen; if (isNew) this.from = document.activeElement;
    this.#touched = false; this.isOpen = true; this.root.hidden = false; this.show(id); if (this.place && isNew) live(this);
  }
  shut() { this.isOpen = false; this.root.hidden = true; this.from?.focus?.(); this.close(); }
  /** Away with it, for good. */
  remove() { this.isOpen = false; this.root.remove(); }
  show(id) { this.at = id; this.draw(); this.root.querySelector('.sheet').classList.add('new'); }

  draw() {
    const tab = this.tabs.find(it => it.id === this.at), page = make('div', { className: `sheet ${tab.id}` }), rolled = [...this.root.querySelectorAll('[data-rolls]')].map(it => it.scrollTop);
    const tabs = make('div', { className: 'tabs' }, ...this.tabs.map(it => {
      const news = it.news?.(), el = make('button', { icon: it.icon, about: news ? `${it.name}, ${news}` : it.name, onclick: () => this.show(it.id) }, make('span', { textContent: it.name }), news ? make('b', { className: 'dot', textContent: news > 9 ? '9+' : news }) : null);
      el.setAttribute('role', 'tab'); el.setAttribute('aria-selected', it.id === tab.id); return el;
    }));
    tabs.setAttribute('role', 'tablist'); this.root.setAttribute('aria-label', tab.name);
    this.say_ = make('div', { className: 'said', hidden: true }); this.say_.setAttribute('role', 'status');
    this.root.dataset.page = tab.id;
    this.root.replaceChildren(...(this.place ? [this.canvas ??= make('canvas')] : []), make('div', { className: 'head' }, make('h2', { textContent: tab.name }), tabs, make('div', { className: 'purse' }, ...this.purse().map(([icon, many]) => make('span', { icon }, many.toLocaleString()))), make('button', { className: 'shut', about: this.words.close, onclick: () => this.shut() }, '✕')), page, this.say_);
    tab.draw(page, this);
    this.root.querySelectorAll('[data-rolls]').forEach((it, i) => { it.scrollTop = rolled[i] ?? 0; }); this.paint?.();
    const stops = this.#stops(), last = this.#keys[this.at], was = last && stops.find(it => it.dataset.key === last);
    (was ?? stops.find(it => it.closest('[data-rolls]')) ?? stops.find(it => it.dataset.key) ?? stops[0])?.focus({ preventScroll: !was });
  }

  /** What could not be done, and why, where the player looks. */
  say(text) { this.say_.textContent = text; this.say_.hidden = false; clearTimeout(this.#said); this.#said = setTimeout(() => { this.say_.hidden = true; }, 2200); }

  #stops() { return [...this.root.querySelectorAll('button:not(:disabled)')].filter(it => it.offsetParent); }

  go(how) {
    if (how === 'back') return this.shut();
    if (how === 'ok') return document.activeElement?.click();
    if (how === 'next' || how === 'before') { const i = this.tabs.findIndex(it => it.id === this.at); return this.show(this.tabs[(i + (how === 'next' ? 1 : -1) + this.tabs.length) % this.tabs.length].id); }
    // To the nearest one that way; what lies beside the line counts double, and what is more beside than ahead not at all.
    const at = document.activeElement?.getBoundingClientRect(), [dx, dy] = { up: [0, -1], down: [0, 1], left: [-1, 0], right: [1, 0] }[how];
    let best = null, least = Infinity;
    for (const it of this.#stops()) {
      const box = it.getBoundingClientRect(), x = box.x + box.width / 2 - at.x - at.width / 2, y = box.y + box.height / 2 - at.y - at.height / 2, along = x * dx + y * dy, beside = Math.max(0, Math.abs(x * dy + y * dx) - (dx ? box.height : box.width) / 2), far = along + 2 * beside;
      if (along > 4 && beside < along && far < least) { least = far; best = it; }
    }
    best?.focus();
  }
}
