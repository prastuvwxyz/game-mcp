// Blows, stun and dodging, in whole steps of 1/60 s. `before` is what the victim sees coming.

export class Fighter {
  state = 'free'; at = 0; left = 0; stop = 0; move = null; struck = []; wish = null;
  constructor({ id, moves = {}, starts = {}, hp = 100, poise = 0, buffer = 10, dodge = {} }) {
    Object.assign(this, { id, moves, starts, hp, poise, buffer, most: { hp, poise }, dodge: { steps: 30, from: 2, to: 20, ...dodge } });
  }
  get phase() {
    if (this.state !== 'attack') return null;
    const { before, active } = this.moves[this.move];
    return this.at < before ? 'before' : this.at < before + active ? 'active' : 'after';
  }
  get isSafe() { return this.state === 'dodge' && this.at >= this.dodge.from && this.at < this.dodge.to; }

  /** Pressed too early, a button waits a few steps. */
  press(button) { this.wish = { button, left: this.buffer }; }

  /** For everyone, before `exchange`. */
  step() {
    if (this.stop > 0) { this.stop--; return; }
    this.at++;
    if (this.state === 'dead') return;
    const move = this.moves[this.move], long = this.state === 'attack' ? move.before + move.active + move.after : this.state === 'dodge' ? this.dodge.steps : this.left;
    if (this.state !== 'free' && this.at >= long) this.enter('free');
    if (!this.wish) return;
    const { button } = this.wish, next = this.state === 'free' ? (button === 'dodge' ? button : this.starts[button]) : this.at >= move?.cancel?.from ? move.cancel.into[button] : null;
    if (next) { this.wish = null; this.enter(next === 'dodge' ? next : 'attack', 0, next); } else if (--this.wish.left < 0) this.wish = null;
  }
  enter(state, left = 0, move = null) { Object.assign(this, { state, left, move, at: 0, struck: [] }); }
}

/** All blows of this step. `touches(from, to, move)` says whether one reaches. A swing hits a body once. */
export function exchange(fighters, touches) {
  const blows = fighters.filter(it => it.phase === 'active' && it.stop === 0).flatMap(from => fighters
    .filter(to => to !== from && to.state !== 'dead' && !to.isSafe && !from.struck.includes(to.id) && touches(from, to, from.move))
    .map(to => ({ from, to, move: from.moves[from.move] })));
  return blows.map(({ from, to, move }) => {
    from.struck.push(to.id);
    to.hp = Math.max(0, to.hp - move.damage);
    to.poise -= move.damage;
    from.stop = to.stop = move.stop ?? 4;
    if (to.hp === 0) to.enter('dead');
    else if (to.poise <= 0) { to.poise = to.most.poise; to.enter('stun', move.stun ?? 18); }
    return { from: from.id, to: to.id, damage: move.damage, push: move.push ?? 0, stop: from.stop, isLast: to.hp === 0 };
  });
}
