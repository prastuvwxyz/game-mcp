// Stats, levels, effects over time, quests and saves. Plain data in, plain data out.

/** base, then everything that adds, then the sum of all percentages: the order of equipping never matters. */
export function stat(base, changes) {
  const add = changes.reduce((sum, c) => sum + (c.add ?? 0), 0), percent = changes.reduce((sum, c) => sum + (c.percent ?? 0), 0);
  return Math.max(0, (base + add) * (1 + percent / 100));
}

/** Armour that always helps and never makes anyone immortal: at `armour = half`, damage is halved. */
export const damage = (attack, armour, half = 100) => attack * half / (half + Math.max(0, armour));

/** Experience to go from this level to the next. */
export const needed = (level, { first = 100, grow = 1.5 } = {}) => Math.round(first * level ** grow);

export function gain(hero, xp, curve) {
  let { level, xp: have } = hero;
  if (!Number.isFinite(xp) || xp < 0) throw new Error(`cannot gain ${xp} xp`);
  have += xp;
  while (have >= needed(level, curve)) { have -= needed(level, curve); level++; }
  return { ...hero, level, xp: have };
}

/** Poison, burning, healing. Each effect: { id, left, every, tick(me) }. The same id starts again instead of piling up. */
export class Effects {
  #all = new Map();
  add(effect) {
    if (!(effect.every > 0)) throw new Error(`effect ${effect.id} needs \`every\` above 0`);
    this.#all.set(effect.id, { wait: effect.every, ...effect });
  }
  has(id) { return this.#all.has(id); }
  update(me, dt) {
    for (const [id, effect] of this.#all) {
      effect.wait -= Math.min(dt, effect.left); // after a long frame, no more ticks than it had left
      effect.left -= dt;
      while (effect.wait <= 1e-9) { effect.tick(me); effect.wait += effect.every; }
      if (effect.left <= 1e-9) this.#all.delete(id);
    }
  }
}

/** A quest is steps with { event, count }. Feed it what happens; `done` is true exactly once. */
export function advance(quest, progress, event) {
  const { step = 0, count = 0 } = progress ?? {}, now = quest.steps[step];
  if (!now || now.event !== event) return { step, count, done: false };
  if (count + 1 < (now.count ?? 1)) return { step, count: count + 1, done: false };
  return { step: step + 1, count: 0, done: step + 1 === quest.steps.length };
}

/**
 * Saves with a version. `upgrades[n]` turns a save of version n into n + 1, so old players keep their game.
 * The last good save stays until the new one is written, and one that cannot be read is kept as `<name>.unread`.
 */
export function saves(store, name, version, upgrades = {}) {
  for (let v = 1; v < version; v++) if (!upgrades[v]) throw new Error(`no upgrade from version ${v}`);
  const read = key => {
    try {
      const save = JSON.parse(store.getItem(key));
      if (!save || save.version > version) return null;
      let { data } = save;
      for (let v = save.version; v < version; v++) data = upgrades[v](data);
      return data;
    } catch { return null; }
  };
  return {
    save(data) {
      const old = store.getItem(name);
      if (old) store.setItem(read(name) !== null ? `${name}.last` : `${name}.unread`, old);
      store.setItem(name, JSON.stringify({ version, data }));
    },
    load: () => read(name) ?? read(`${name}.last`),
  };
}
