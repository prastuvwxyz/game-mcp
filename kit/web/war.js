// A war of three nations over a few places: soldiers that march, shoot and come back, places that are taken by standing
// there, a score. The rules only: no picture. The same dice, the same war.
//
//     const war = new War({ places: [{ id: 'A', x: 0, z: 0 }], bases: { iron: [x, z], light: …, wild: … }, each: 24 });
//     const seen = war.step(dt, [{ nation: 'iron', x, z, weight: 4 }]);   // [{ shot: [from, to] }, { taken: 'A', by }, { fell: soldier }]
//     war.hurt(soldier, 30, 'iron');  war.score.iron;  war.left

export const NATIONS = ['iron', 'light', 'wild'];
const far = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);

export class War {
  time = 0; score = Object.fromEntries(NATIONS.map(it => [it, 0])); winner = null;

  constructor({ places, bases, each = 24, reach = 13, sight = 34, lasts = 480, wins = 1000, seed = 5 }) {
    Object.assign(this, { bases, reach, sight, lasts, wins }); let a = seed; this.roll = () => (a = a * 48271 % 2147483647) / 2147483647;
    this.places = places.map(it => ({ ...it, owner: null, by: null, share: 0 })); // `share`: how far it is taken `by` whom
    this.men = NATIONS.flatMap(nation => Array.from({ length: each }, (_, i) => { const it = { id: `${nation}${i}`, nation, turn: 0, pace: 0, wait: this.roll() * 2, down: 0 }; this.#rise(it); return it; }));
  }
  get left() { return Math.max(0, this.lasts - this.time); }
  #rise(it) { const [x, z] = this.bases[it.nation]; Object.assign(it, { x: x + (this.roll() - 0.5) * 34, z: z + (this.roll() - 0.5) * 34, health: 40, down: 0, foe: null }); this.#send(it); }
  /** Mostly to a place that is not theirs and near, but not all to the same one. */
  #send(it) { const all = this.places.map(p => [far(p, it) * (0.6 + this.roll() * 0.9) + (p.owner === it.nation ? 130 : 0), p]).sort((a, b) => a[0] - b[0]); it.goal = all[0][1]; it.off = [(this.roll() - 0.5) * 20, (this.roll() - 0.5) * 20]; }

  hurt(it, much, by) { if (it.down > 0) return false; it.health -= much; it.hit = 0.12; if (it.health > 0) return false; it.down = 7; this.score[by] += 2; return true; }

  step(dt, heroes = []) {
    const seen = []; if (this.winner) return seen; this.time += dt; const near = new Map(); // soldiers by squares of the field, so that nobody asks all others
    const key = (x, z) => `${Math.floor(x / this.sight)},${Math.floor(z / this.sight)}`; for (const it of this.men) if (it.down <= 0) { const k = key(it.x, it.z); if (!near.has(k)) near.set(k, []); near.get(k).push(it); }
    for (const it of this.men) {
      if (it.hit > 0) it.hit -= dt; if (it.down > 0) { it.down -= dt; if (it.down <= 0) this.#rise(it); continue; } it.wait -= dt;
      if (it.wait <= 0) { it.wait = 0.8 + this.roll() * 0.9; let best = null, least = this.sight; for (let i = -1; i < 2; i++) for (let k = -1; k < 2; k++) for (const o of near.get(key(it.x + i * this.sight, it.z + k * this.sight)) ?? []) if (o.nation !== it.nation && o.down <= 0) { const d = far(o, it); if (d < least) { least = d; best = o; } } for (const h of heroes) if (h.nation !== it.nation && far(h, it) < Math.min(least, this.sight)) { best = h; least = far(h, it); } it.foe = best; if (best) { seen.push({ shot: [it, best] }); if (this.roll() < 0.55) { if (best.id) { if (this.hurt(best, 11, it.nation)) seen.push({ fell: best, by: it.nation }); } else seen.push({ hero: best, much: 5, from: it }); } } if (it.goal.owner === it.nation && this.roll() < 0.12) this.#send(it); }
      const to = { x: it.goal.x + it.off[0], z: it.goal.z + it.off[1] }, d = far(to, it), isFighting = it.foe && far(it.foe, it) < this.sight * 0.72, goes = d > 2 && !isFighting; it.pace += ((goes ? 1 : 0) - it.pace) * Math.min(1, dt * 5);
      const look = isFighting ? it.foe : to; if (isFighting || goes) { const want = Math.atan2(look.x - it.x, -(look.z - it.z)); it.turn += Math.atan2(Math.sin(want - it.turn), Math.cos(want - it.turn)) * Math.min(1, dt * 6); } if (goes) { it.x += (to.x - it.x) / d * 6.2 * dt; it.z += (to.z - it.z) / d * 6.2 * dt; }
    }
    for (const p of this.places) {
      const many = Object.fromEntries(NATIONS.map(n => [n, 0])); for (const it of this.men) if (it.down <= 0 && far(it, p) < this.reach) many[it.nation]++; for (const h of heroes) if (far(h, p) < this.reach) many[h.nation] += h.weight ?? 3;
      const [[first, a], [, b]] = Object.entries(many).sort((x, y) => y[1] - x[1]), push = Math.min(4, a - b) / 4 * dt / 6; p.isFought = a > 0 && b > 0; if (push <= 0) continue;
      if (p.by === first) { if (p.share < 1) { p.share = Math.min(1, p.share + push); if (p.share === 1 && p.owner !== first) { p.owner = first; this.score[first] += 25; seen.push({ taken: p, by: first }); } } } else { p.share -= push * 1.4; if (p.share <= 0) { p.share = 0; p.by = first; if (p.owner) { seen.push({ lost: p, by: p.owner }); p.owner = null; } } }
    }
    for (const p of this.places) if (p.owner) this.score[p.owner] += dt * 0.8;
    const first = [...NATIONS].sort((a, b) => this.score[b] - this.score[a])[0]; if (this.score[first] >= this.wins || this.left <= 0) { this.winner = first; seen.push({ won: first }); }
    return seen;
  }
}
