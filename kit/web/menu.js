/**
 * A menu for the settings of kit/web/settings.js: with keys, gamepad, mouse and touch, a line of help for each entry,
 * and every change to be seen at once. It needs kit/web/hud.css and skin.css.
 *
 *     const menu = new SettingsMenu(document.body, settings, { title: 'Settings', close: () => resume(), act: id => … });
 *     menu.open();        // from the title AND from the pause
 *     menu.go('down');    // up, down, left, right, ok, back, next, before: from your gamepad, when `pressed`
 *
 * `language` is 'en' or 'id'; `words` holds the menu's own words in any other: on, off, back, reset, press.
 */
const make = (tag, props = {}, ...inside) => { const el = Object.assign(document.createElement(tag), props); el.append(...inside); return el; };

const WORDS = {
  en: { on: 'On', off: 'Off', back: 'Back', reset: 'Reset this page', press: 'Press a key' },
  id: { on: 'Nyala', off: 'Mati', back: 'Kembali', reset: 'Atur ulang halaman ini', press: 'Tekan tombol' },
};

/** Only then is it taken back: another window, or a question beside this one, may have it. */
const isNowhere = () => !document.activeElement || document.activeElement === document.body;

export class SettingsMenu {
  constructor(into, settings, { title = 'Settings', language = 'en', words = {}, close = () => {}, act = () => {} } = {}) {
    Object.assign(this, { settings, close, act, title, words: { ...WORDS[language], ...words } });
    this.groups = [...new Set(settings.list.map(it => it.group))]; this.group = this.groups[0];
    this.root = into.appendChild(make('div', { className: 'menu', hidden: true }));
    this.root.setAttribute('role', 'dialog'); this.root.setAttribute('aria-modal', 'true'); this.root.tabIndex = -1;
    // A click beside everything takes the focus away, and with it the keys: it stays in the menu.
    this.root.addEventListener('focusout', () => queueMicrotask(() => { if (!this.root.hidden && isNowhere()) this.root.focus({ preventScroll: true }); })); this.root.setAttribute('aria-label', title);
    // The finger that opened the menu is still down: its click must not choose what appeared under it.
    this.root.addEventListener('pointerdown', () => { this.touched = true; });
    this.root.addEventListener('click', e => { if (e.detail && !this.touched) { e.stopPropagation(); e.preventDefault(); } }, true);
    this.root.addEventListener('keydown', e => {
      const how = { ArrowUp: 'up', ArrowDown: 'down', Escape: 'back', KeyQ: 'before', KeyE: 'next' }[e.code];
      if (this.asks) { e.preventDefault(); this.asks(e.code); } else if (how) { e.preventDefault(); this.go(how); }
      e.stopPropagation();
    });
  }

  open() { this.touched = false; this.from = document.activeElement; this.root.hidden = false; this.#draw(); this.#stops()[0]?.focus(); }
  shut() { this.asks = null; this.root.hidden = true; this.from?.focus?.(); this.close(); }

  /** Away with it, for good. */
  remove() { this.root.remove(); }

  go(how) {
    this.asks?.(null);
    const at = document.activeElement, all = this.#stops(), i = all.indexOf(at), turn = how === 'next' ? 1 : -1;
    if (how === 'back') return this.shut();
    if (how === 'up' || how === 'down') return all[(i + (how === 'down' ? 1 : -1) + all.length) % all.length]?.focus();
    if (how === 'next' || how === 'before') { this.group = this.groups[(this.groups.indexOf(this.group) + turn + this.groups.length) % this.groups.length]; this.#draw(); return this.#stops()[0]?.focus(); }
    if (how === 'ok') return at?.click();
    if (at?.type === 'range') { at[how === 'right' ? 'stepUp' : 'stepDown'](); at.dispatchEvent(new Event('input')); } else if (at?.closest('.row')) at.click();
  }
  #stops() { return [...this.root.querySelectorAll('.row button,.row input'), ...this.root.querySelectorAll('.ends button')]; }

  #draw() {
    this.asks = null;
    const { settings: all, words } = this;
    const tabs = make('div', { className: 'tabs' }, ...this.groups.map(name => { const tab = make('button', { textContent: name, onclick: () => { this.group = name; this.#draw(); this.root.querySelector('[aria-selected=true]').focus(); } }); tab.setAttribute('role', 'tab'); tab.setAttribute('aria-selected', name === this.group); return tab; }));
    tabs.setAttribute('role', 'tablist');
    const page = make('div', { className: 'page' }, ...all.list.filter(it => it.group === this.group).map(it => this.#row(it)));
    this.root.replaceChildren(tabs, page, make('div', { className: 'ends' }, make('button', { textContent: words.back, onclick: () => this.shut() }), make('button', { className: 'quiet', textContent: words.reset, onclick: () => { all.reset(this.group); this.#draw(); this.#stops()[0]?.focus(); } })));
    tabs.querySelector('[aria-selected=true]').scrollIntoView({ block: 'nearest', inline: 'center' });
  }

  #row(it) {
    const { settings: all, words } = this, value = () => all.get(it.id), out = make('output');
    const say = () => { const now = it.form === 'action' ? '' : value(); out.textContent = it.form === 'slider' ? (it.to >= 100 ? `${now}%` : now) : it.form === 'switch' ? (now ? words.on : words.off) : it.form === 'keys' ? now.join(' / ') : now; };
    let control;
    if (it.form === 'slider') control = make('input', { type: 'range', min: it.from, max: it.to, step: it.step, value: value(), oninput: () => { all.set(it.id, +control.value); say(); } });
    else if (it.form === 'action') control = make('button', { textContent: it.name, onclick: () => this.act(it.id) });
    else control = make('button', { onclick: () => {
      if (it.form === 'switch') all.set(it.id, !value());
      else if (it.form === 'choice') all.set(it.id, it.options[(it.options.indexOf(value()) + 1) % it.options.length]);
      else { out.textContent = words.press; this.asks = code => { this.asks = null; if (code && code !== 'Escape') all.set(it.id, [code]); say(); }; return; }
      say();
    } }, out);
    if (it.form === 'switch') { control.setAttribute('role', 'switch'); const click = control.onclick; control.onclick = () => { click(); control.setAttribute('aria-checked', value()); }; control.setAttribute('aria-checked', value()); }
    if (it.form === 'keys') control.onblur = () => this.asks?.(null); // gone elsewhere: the next key is no answer
    control.setAttribute('aria-label', it.name); say();
    return make('div', { className: 'row' }, make('span', { textContent: it.form === 'action' ? '' : it.name }), make('div', { className: 'value' }, control, ...(it.form === 'slider' ? [out] : [])), ...(it.about ? [make('small', { textContent: it.about })] : []));
  }
}
