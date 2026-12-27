// Around a fight: who is touched, whom a blow goes for, whose turn it is to attack, and health and damage on the screen.
// Places are { x, y } on the ground with an `angle` in radians. In 3D pass { x: it.x, y: it.z }. The same in C#: kit/unity/Melee.cs.

const turned = angle => Math.atan2(Math.sin(angle), Math.cos(angle));

/** Which side of `it` faces `me`: 'front' within `block`, the whole angle that a block covers. */
export const sideOf = (me, it, block = 2.1) => (Math.abs(turned(Math.atan2(me.y - it.y, me.x - it.x) - it.angle)) <= block / 2 ? 'front' : 'back');

/** A blow in an arc before `me`, from the middle of one to the edge of the other. False, or the side it lands on. */
export function reaches(me, it, { range = 1.5, arc = 1.8, body = 0.4 } = {}) {
  const dx = it.x - me.x, dy = it.y - me.y, far = Math.hypot(dx, dy);
  if (far > range + body) return false;
  // A wide body is hit by its edge too, and one that stands inside `me` always.
  const wide = far <= body ? Math.PI : Math.asin(body / far);
  return Math.abs(turned(Math.atan2(dy, dx) - me.angle)) <= arc / 2 + wide ? sideOf(me, it) : false;
}

/** Did a blade pass through a round body between two steps? `was` and `now` are [x, y, x, y] of hilt and tip. A fast blade skips nobody. */
export function sweeps(was, now, it, body = 0.4) {
  const corners = [[was[0], was[1]], [was[2], was[3]], [now[2], now[3]], [now[0], now[1]]];
  const cross = ([ax, ay], [bx, by]) => (bx - ax) * (it.y - ay) - (by - ay) * (it.x - ax);
  const inside = tri => { const s = tri.map((p, i) => cross(p, tri[(i + 1) % 3])); return s.some(v => v !== 0) && (s.every(v => v >= 0) || s.every(v => v <= 0)); };
  if (inside([corners[0], corners[1], corners[2]]) || inside([corners[0], corners[2], corners[3]])) return true;
  return corners.some(([ax, ay], i) => {
    const [bx, by] = corners[(i + 1) % 4], dx = bx - ax, dy = by - ay, long = dx * dx + dy * dy;
    const t = long ? Math.max(0, Math.min(1, ((it.x - ax) * dx + (it.y - ay) * dy) / long)) : 0;
    return Math.hypot(ax + dx * t - it.x, ay + dy * t - it.y) <= body;
  });
}

/**
 * Helps a blow to land: the best target in front, and the angle to strike at, turned towards it by `turn` at most.
 * `me.angle` is where the player points; pointing elsewhere always wins. Against people keep `turn` small and the same for all.
 */
export function aim(me, others, { range = 2.5, field = 1.05, turn = 0.8 } = {}) {
  let target = null, best = Infinity, off = 0;
  for (const it of others) {
    const far = Math.hypot(it.x - me.x, it.y - me.y), side = turned(Math.atan2(it.y - me.y, it.x - me.x) - me.angle);
    const score = far / range + Math.abs(side) / field;
    if (it === me || far > range || Math.abs(side) > field || score >= best) continue;
    [target, best, off] = [it, score, side];
  }
  return { target, angle: me.angle + Math.max(-turn, Math.min(turn, off)) };
}

/** Whose turn it is: at most `limit` attack at once, the others wait or circle. One that never gives its turn back loses it after `most` steps. */
export class Turns {
  #left = new Map();
  constructor(limit = 2, most = 180) { this.limit = limit; this.most = most; }
  get taken() { return this.#left.size; }
  has(id) { return this.#left.has(id); }
  /** `rank`: smaller is better placed. A better one takes the turn of one that has not begun (`begin`). */
  ask(id, rank = 0) {
    if (this.has(id)) return true;
    if (this.taken >= this.limit) {
      const worst = [...this.#left].filter(([, t]) => !t.begun).sort((a, b) => b[1].rank - a[1].rank)[0];
      if (!worst || worst[1].rank <= rank) return false;
      this.#left.delete(worst[0]);
    }
    this.#left.set(id, { rank, begun: false, left: this.most });
    return true;
  }
  /** The attack is seen from now on: nobody takes this turn away. */
  begin(id) { const turn = this.#left.get(id); if (turn) turn.begun = true; }
  /** After the attack, when hurt, and when dead. */
  give(id) { this.#left.delete(id); }
  step() { for (const [id, turn] of this.#left) if (--turn.left <= 0) this.#left.delete(id); }
}

/** Health in two layers: `now` falls at once, `late` waits and then follows, so one sees how much a blow took. Both from 0 to 1. */
export class Bar {
  now = 1; late = 1; wait = 0;
  set(share) {
    if (share < this.now) this.wait = 24;
    this.now = Math.max(0, Math.min(1, share));
    if (this.late < this.now) this.late = this.now;
  }
  step() { if (this.wait > 0) this.wait--; else this.late = Math.max(this.now, this.late - 0.012); }
}

/** Damage numbers. Hits on one body within 18 steps become one number, so a crowd stays readable; the oldest go first. */
export class Numbers {
  all = []; #count = 0;
  constructor(most = 20, life = 45) { this.most = most; this.life = life; }
  add(to, amount, kind = 'hit') {
    const old = this.all.find(n => n.to === to && n.kind === kind && n.age < 18);
    if (old) { old.amount += amount; old.age = 0; old.hits++; return old; }
    // `lane` -1, 0 or 1: two numbers beside each other do not cover each other.
    const made = { to, amount, kind, age: 0, hits: 1, lane: this.#count++ % 3 - 1 };
    this.all.push(made);
    if (this.all.length > this.most) this.all.shift();
    return made;
  }
  step() { for (const n of this.all) n.age++; this.all = this.all.filter(n => n.age < this.life); }
}
