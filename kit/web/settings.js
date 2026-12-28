/**
 * The settings of a game: kept on this device, with good first values. The menu for them is kit/web/menu.js.
 * The list comes from `game-mcp hud <genre> --folder hud` (`plan.settings`); leave out what your game does not do.
 *
 *     const settings = new Settings(plan.settings, { key: 'my-game' });
 *     settings.on((id, value) => { if (id === 'music') music.gain.value = settings.loudness('music'); });
 *     if (settings.get('shake')) …
 *
 * One entry: `{ id, group, name, about, form: 'switch' | 'slider' | 'choice' | 'keys' | 'action', value, from, to, step, options }`.
 * A slider from 0 to 100 is shown in percent. For `keys` the value is a list of codes, as in kit/web/input.js.
 */
const wants = query => globalThis.matchMedia?.(query).matches ?? false;
/** What the player has told the phone or computer already, they need not tell again. */
const FROM_SYSTEM = {
  motion: () => (wants('(prefers-reduced-motion: reduce)') ? true : undefined),
  contrast: () => (wants('(prefers-contrast: more)') ? true : undefined),
};

/** Even asking for it fails where a page may keep nothing, such as in a frame of another site. */
function kept() { try { return globalThis.localStorage; } catch { return null; } }

export class Settings {
  #values = {}; #listeners = new Set(); #tried = new Map();

  constructor(list, { key = 'settings', store = kept(), page = globalThis.document?.documentElement } = {}) {
    Object.assign(this, { list, key, store, page });
    this.by = new Map(list.map(it => [it.id, it]));
    let saved = {};
    // A save from an older version, or a broken one, must not stop the game.
    try { saved = JSON.parse(store?.getItem(key)) ?? {}; } catch { /* first values */ }
    for (const it of list) this.#values[it.id] = this.#fit(it, saved[it.id]) ?? this.first(it.id);
    this.#toPage();
  }

  first(id) { const it = this.by.get(id); return structuredClone(FROM_SYSTEM[id]?.() ?? it.value); }
  get(id) { if (!this.by.has(id)) throw new Error(`no setting ${id}`); return this.#values[id]; }
  on(listener) { this.#listeners.add(listener); return () => this.#listeners.delete(listener); }

  /** What the player chooses. It ends a try of the same setting. */
  set(id, value) { const fit = this.#fitting(id, value); clearTimeout(this.#tried.get(id)?.back); this.#tried.delete(id); this.#put(id, fit); }

  #fitting(id, value) {
    const fit = this.#fit(this.by.get(id), value);
    if (fit === undefined) throw new Error(`${id} cannot be ${JSON.stringify(value)}`);
    return fit;
  }

  #put(id, fit) {
    this.#values[id] = fit;
    // What is only tried is not kept: who closes the game in the dark gets the old one back.
    const sure = { ...this.#values, ...Object.fromEntries([...this.#tried].map(([it, { before }]) => [it, before])) };
    try { this.store?.setItem(this.key, JSON.stringify(sure)); } catch { /* full, or private: it holds until the page closes */ }
    this.#toPage();
    for (const listener of this.#listeners) listener(id, fit);
  }

  /** For what can make the screen unusable: goes back by itself unless the returned function is called in time. */
  attempt(id, value, seconds = 15) {
    const fit = this.#fitting(id, value), old = this.#tried.get(id), before = old ? old.before : this.get(id); clearTimeout(old?.back);
    const own = { before, back: setTimeout(() => this.set(id, before), seconds * 1000) };
    this.#tried.set(id, own); this.#put(id, fit);
    return () => { if (this.#tried.get(id) === own) this.set(id, this.get(id)); };
  }

  /** One group, or all. Never the language, who cannot read the menu cannot find it again, and never the keys along with it. */
  reset(group) { for (const it of this.list) if ((!group || it.group === group) && !['action', 'keys'].includes(it.form) && it.id !== 'language') this.set(it.id, this.first(it.id)); }

  /** 0 to 1 for a GainNode. The ear hears half at a tenth, so the slider is squared, and the total volume counts too. */
  loudness(id) { const part = it => (this.by.has(it) ? this.get(it) / 100 : 1); return (part(id) * (id === 'volume' ? 1 : part('volume'))) ** 2; }

  #fit(it, value) {
    if (value === undefined || value === null) return undefined;
    if (it.form === 'switch') return typeof value === 'boolean' ? value : undefined;
    if (it.form === 'slider') return Number.isFinite(value) ? Math.min(it.to, Math.max(it.from, value)) : undefined;
    if (it.form === 'choice') return it.options.includes(value) ? value : undefined;
    return Array.isArray(value) ? value : undefined;
  }

  #toPage() {
    if (!this.page) return;
    const { style, dataset } = this.page, has = id => this.by.has(id);
    if (has('hud-size')) style.setProperty('--hud-scale', this.get('hud-size') / 100);
    if (has('text-size')) style.setProperty('--text-scale', this.get('text-size') / 100);
    if (has('motion')) dataset.motion = this.get('motion') ? 'less' : 'full';
    if (has('contrast')) dataset.contrast = this.get('contrast') ? 'high' : 'usual';
    if (has('plain-font')) dataset.font = this.get('plain-font') ? 'plain' : 'own';
  }
}
