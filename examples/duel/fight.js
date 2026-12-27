// Attack, combo, block, parry, dodge, stun, in whole steps of 1/60 s: the same fight on every machine.
// The game says who touches whom, and moves people. In C#: kit/unity/Fight.cs. kit/web/combo.js checks moves.

/** Stun of the victim by a hit or behind a block, and how long both freeze. */
export const LEVELS = [
  { stun: 12, block: 9, stop: 3 }, // light
  { stun: 16, block: 13, stop: 6 },
  { stun: 21, block: 18, stop: 9 }, // heavy
  { stun: 32, block: 22, stop: 13 }, // the last of a combo
];

/**
 * One body in a fight. `moves` is data:
 *   slash: { before: 5, active: 3, after: 10, level: 0, damage: 8, push: 1,
 *            cancel: { from: 6, to: 17, on: 'hit', into: { light: 'slash2', dodge: 'dodge' } } }
 * `before` is what the victim sees coming. `on`: 'hit', 'touch' (a block too) or 'any'. Also `unblockable`, `armour` (levels that
 * do not stop it), `guard` and `poise` (what it takes from those), `open` (steps lost when parried).
 * `starts`: which move a button begins, { light: 'slash' }.
 */
export class Fighter {
  state = 'free'; at = 0; left = 0; stop = 0; move = null; struck = []; result = null; combo = 0;
  guarding = false; wish = null; window = 0; calm = 999; rest = 999;
  constructor({ id, moves = {}, starts = {}, hp = 100, guard = 50, poise = 0, buffer = 8, parry = 10, chip = 0, dodge = {}, levels = LEVELS }) {
    Object.assign(this, { id, moves, starts, hp, guard, poise, buffer, parry, chip, levels, most: { hp, guard, poise }, dodge: { steps: 26, from: 2, to: 14, ...dodge } });
    for (const [name, m] of Object.entries(moves)) {
      if (![m.before, m.active, m.after].every(Number.isInteger) || m.before < 0 || m.active < 1 || m.after < 0 || !levels[m.level]) throw new Error(`move ${name}: whole steps, 1 or more active, a real level`);
      for (const next of Object.values(m.cancel?.into ?? {})) if (next !== 'dodge' && !moves[next]) throw new Error(`move ${name}: no move ${next}`);
    }
  }
  get phase() {
    if (this.state !== 'attack') return null;
    const { before, active } = this.moves[this.move];
    return this.at < before ? 'before' : this.at < before + active ? 'active' : 'after';
  }
  get isSafe() { return this.state === 'dodge' && this.at >= this.dodge.from && this.at < this.dodge.to; }

  /** Too early, a button waits `buffer` steps; the newest wins. To block: `guarding = true`. */
  press(button) { this.wish = { button, left: this.buffer }; this.#listen(); }

  /** For everyone, before `exchange`. */
  step() {
    if (this.state === 'dead') return;
    if (this.stop > 0) { this.stop--; return; } // the button waits too
    this.at++; this.calm++; this.rest++;
    if (this.calm > 150) this.poise = this.most.poise;
    if (this.calm > 90 && this.state !== 'block') this.guard = Math.min(this.most.guard, this.guard + 0.5);
    const { state, at } = this, move = this.moves[this.move];
    if (state === 'attack' ? at >= move.before + move.active + move.after : state === 'dodge' ? at >= this.dodge.steps : state === 'block' ? at >= this.left && !this.guarding : state !== 'free' && at >= this.left) this.#enter('free');
    this.#listen();
    if (this.state === 'free' && this.guarding) {
      this.window = this.rest < 30 ? this.parry >> 1 : this.parry; // tapping block gives half
      this.rest = 0;
      this.#enter('block');
    }
    if (this.wish && --this.wish.left < 0) this.wish = null;
  }

  #enter(state, left = 0, move = null) {
    if (state !== 'stun') this.combo = 0;
    Object.assign(this, { state, left, move, at: 0, struck: [], result: null });
    if (state === 'stun' || state === 'open' || state === 'dead') this.wish = null;
  }
  #listen() {
    if (!this.wish || this.stop > 0) return;
    const { button } = this.wish;
    let next = null;
    if (this.state === 'free' || (this.state === 'block' && this.at >= this.left)) next = button === 'dodge' ? 'dodge' : this.starts[button];
    else if (this.state === 'attack') {
      const { cancel } = this.moves[this.move];
      if (cancel && this.at >= cancel.from && this.at <= cancel.to && (cancel.on === 'any' || (cancel.on === 'touch' ? this.result : this.result === 'hit'))) next = cancel.into[button];
    }
    if (!next) return;
    this.wish = null;
    this.#enter(next === 'dodge' ? next : 'attack', 0, next);
  }

  /** For `exchange`. `isFacing`: the blow comes from where the victim looks. */
  static hit(from, name, to, isFacing) {
    const move = from.moves[name], level = from.levels[move.level], told = (kind, damage = 0) => ({ from: from.id, to: to.id, move: name, kind, damage, push: kind === 'hit' || kind === 'block' ? move.push ?? 0 : 0, stop: level.stop, combo: to.combo, isLast: to.state === 'dead' });
    const freeze = () => { from.stop = to.stop = level.stop; };
    if (to.state === 'block' && isFacing && !move.unblockable) {
      if (to.at < to.window) {
        if (from.state !== 'dead') from.#enter('open', move.open ?? 40);
        to.#enter('free'); to.rest = 999; freeze();
        return told('parry');
      }
      from.result ??= 'block'; to.calm = 0;
      to.guard -= move.guard ?? move.damage;
      if (to.guard <= 0) { to.guard = to.most.guard; to.#enter('open', 70); freeze(); return told('break'); }
      const damage = Math.min(to.hp - 1, Math.floor(move.damage * to.chip)); // never kills
      to.hp -= damage; to.left = to.at + level.block; to.window = 0; freeze();
      return told('block', damage);
    }
    from.result = 'hit';
    const damage = Math.max(1, Math.floor(move.damage * (10 - Math.min(5, to.combo)) / 10 + 0.5)); // a tenth less for each hit of a combo
    to.hp = Math.max(0, to.hp - damage); to.calm = 0;
    if (to.hp === 0) { to.#enter('dead'); freeze(); return told('hit', damage); }
    const armour = to.phase === 'active' ? to.moves[to.move].armour ?? 0 : 0;
    if (to.state !== 'stun' && to.poise > 0) to.poise -= move.poise ?? 10 * (move.level + 1);
    if (armour > move.level || (to.state !== 'stun' && to.poise > 0)) { from.stop = level.stop; return told('armour', damage); }
    to.poise = to.most.poise; to.combo++;
    to.#enter('stun', level.stun); freeze();
    return told('hit', damage);
  }
}

/**
 * All blows of this step, after everyone's `step`. `touches(from, to, move)`: false, or the side of the victim, 'front' or 'back'.
 * One swing hits a body once; two at the same step both get hurt. Returns what happened, to show and to push.
 */
export function exchange(fighters, touches) {
  const blows = [];
  for (const from of fighters) {
    if (from.phase !== 'active' || from.stop > 0) continue;
    for (const to of fighters) {
      if (to === from || to.state === 'dead' || to.isSafe || from.struck.includes(to.id)) continue;
      const side = touches(from, to, from.move);
      if (side) blows.push([from, from.move, to, side !== 'back']);
    }
  }
  for (const [from, , to] of blows) from.struck.push(to.id);
  return blows.flatMap(blow => (blow[2].state === 'dead' ? [] : [Fighter.hit(...blow)]));
}
