// The rules of the duel: who moves, who attacks, who wins. No drawing, and only whole steps, so a seed always gives the same fight.

import { Fighter, exchange } from './fight.js';
import { Bar, Numbers, Turns, aim, reaches } from './melee.js';
import { random } from './make.js';

export const HALF = 7;
// The combo goes on in the air too: a hero that starts the same blow again and again feels stiff.
const KNIGHT = {
  slash: { before: 5, active: 3, after: 10, level: 0, damage: 8, push: 0.6, range: 1.7, arc: 2, step: 0.05, cancel: { from: 6, to: 17, on: 'any', into: { light: 'slash2', dodge: 'dodge' } } },
  slash2: { before: 6, active: 3, after: 12, level: 1, damage: 10, push: 0.8, range: 1.7, arc: 2, step: 0.05, cancel: { from: 7, to: 20, on: 'any', into: { light: 'finish', dodge: 'dodge' } } },
  finish: { before: 9, active: 4, after: 26, level: 3, damage: 18, push: 4, range: 1.9, arc: 2.6, step: 0.09, cancel: { from: 10, to: 38, on: 'touch', into: { dodge: 'dodge' } } },
  smash: { before: 16, active: 4, after: 24, level: 2, damage: 24, push: 3, range: 2, arc: 1.2, step: 0.06, guard: 40, poise: 45 },
};
// Each enemy has an answer: a chop can be blocked or parried, a slam (a red ring on the ground) only dodged.
const RAIDER = { chop: { before: 30, active: 4, after: 34, level: 1, damage: 22, push: 1.5, range: 1.6, arc: 1.4, step: 0.03, open: 60 } };
const BRUTE = { slam: { before: 44, active: 4, after: 44, level: 2, damage: 30, push: 4, range: 2.4, arc: 6.3, step: 0.02, unblockable: true, armour: 2 }, chop: { ...RAIDER.chop, before: 36, damage: 28, range: 1.9 } };
export const SETS = { KNIGHT, RAIDER, BRUTE };
const WAVES = [['raider', 'raider'], ['raider', 'raider', 'raider'], ['brute', 'raider', 'raider']];

const body = (fighter, kind, x, y, angle) => ({ id: fighter.id, kind, fighter, x, y, angle, vx: 0, vy: 0, goX: 0, goY: 0, bar: new Bar(), rest: 0, side: 1, plan: null });

export class Duel {
  steps = 0; wave = 0; pause = 60; people = []; numbers = new Numbers(); turns = new Turns(2); blows = [];
  constructor(seed) {
    this.rng = random(seed);
    this.hero = body(new Fighter({ id: 'hero', moves: KNIGHT, starts: { light: 'slash', heavy: 'smash' }, hp: 100, guard: 60 }), 'hero', 0, 2, -Math.PI / 2);
    this.people.push(this.hero);
  }
  get scene() { return this.hero.fighter.state === 'dead' ? 'lost' : this.wave > WAVES.length ? 'won' : 'play'; }
  get enemies() { return this.people.filter(p => p !== this.hero && p.fighter.state !== 'dead'); }

  /** `keys`: { x, y, light, heavy, dodge, block }. The first two are a direction, the buttons are true on the step they go down. */
  step(keys) {
    if (this.scene !== 'play') return;
    this.steps++;
    this.#wave();
    this.#hero(keys);
    for (const enemy of this.enemies) this.#enemy(enemy);
    for (const p of this.people) p.fighter.step();
    this.turns.step();
    this.#move();
    this.blows = exchange(this.people.map(p => p.fighter), (from, to, move) => {
      const a = this.#body(from.id), b = this.#body(to.id);
      return a.kind !== 'hero' && b.kind !== 'hero' ? false : reaches(a, b, from.moves[move]); // enemies do not hurt each other
    });
    for (const blow of this.blows) this.#land(blow);
    for (const p of this.people) { p.bar.set(p.fighter.hp / p.fighter.most.hp); p.bar.step(); }
    this.numbers.step();
    this.people = this.people.filter(p => p === this.hero || p.fighter.state !== 'dead' || p.fighter.at++ < 60);
  }

  #body(id) { return this.people.find(p => p.id === id); }
  #wave() {
    if (this.enemies.length || --this.pause > 0) return;
    this.pause = 60;
    const kinds = WAVES[this.wave++];
    if (!kinds) return;
    this.hero.fighter.hp = Math.min(100, this.hero.fighter.hp + (this.wave > 1 ? 25 : 0)); // a breath between two waves
    kinds.forEach((kind, i) => {
      const angle = -Math.PI / 2 + (i - (kinds.length - 1) / 2) * 0.9 + this.rng() * 0.3, isBrute = kind === 'brute';
      const fighter = new Fighter({ id: `${kind} ${this.wave}.${i + 1}`, moves: isBrute ? BRUTE : RAIDER, starts: isBrute ? { slam: 'slam', chop: 'chop' } : { chop: 'chop' }, hp: isBrute ? 130 : 55, poise: isBrute ? 90 : 60 });
      const it = body(fighter, kind, Math.cos(angle) * HALF * 0.85, Math.sin(angle) * HALF * 0.85, angle + Math.PI);
      it.side = this.rng() < 0.5 ? -1 : 1; it.rest = 30 + i * 25;
      this.people.push(it);
    });
  }

  #hero(keys) {
    const me = this.hero, f = me.fighter, long = Math.hypot(keys.x, keys.y), way = long ? Math.atan2(keys.y, keys.x) : me.angle;
    f.guarding = Boolean(keys.block);
    const button = keys.dodge ? 'dodge' : keys.heavy ? 'heavy' : keys.light ? 'light' : null;
    const [was, at] = [f.state, f.move];
    if (button) f.press(button);
    if (f.state !== was || f.move !== at || f.at === 0) { // something begins: only now it may turn
      if (f.state === 'attack') me.angle = aim({ x: me.x, y: me.y, angle: way }, this.enemies).angle;
      if (f.state === 'dodge') me.angle = way;
    }
    if (f.stop > 0) return;
    const run = f.state === 'free' && long ? 0.078 : 0; // a tenth of a second to full speed, and to stand still
    me.goX += ((run && Math.cos(way) * run) - me.goX) * 0.3; me.goY += ((run && Math.sin(way) * run) - me.goY) * 0.3;
    if (f.state === 'free') { if (long) me.angle = way; me.x += me.goX; me.y += me.goY; } else if (f.state !== 'block') me.goX = me.goY = 0;
    if (f.state === 'block') { // looks at the nearest while it blocks
      const [near] = this.enemies.sort((a, b) => Math.hypot(a.x - me.x, a.y - me.y) - Math.hypot(b.x - me.x, b.y - me.y));
      if (near) me.angle = Math.atan2(near.y - me.y, near.x - me.x);
      if (long) { me.x += Math.cos(way) * 0.025; me.y += Math.sin(way) * 0.025; }
    }
    if (f.state === 'dodge' && f.at < 18) { me.x += Math.cos(me.angle) * 0.16; me.y += Math.sin(me.angle) * 0.16; }
  }

  #enemy(it) {
    const f = it.fighter, { hero } = this, dx = hero.x - it.x, dy = hero.y - it.y, far = Math.hypot(dx, dy) || 1e-9;
    if (f.state === 'stun' || f.state === 'open') { this.turns.give(it.id); it.plan = null; it.rest = Math.max(it.rest, 15); }
    if (f.state !== 'free' || f.stop > 0) return;
    if (this.turns.has(it.id) && it.plan === 'done') { this.turns.give(it.id); it.plan = null; it.rest = 50 + this.rng.whole(0, 50); }
    it.angle = Math.atan2(dy, dx);
    if (it.rest > 0) it.rest--;
    const mine = it.rest === 0 && this.turns.ask(it.id, far), near = mine ? 1.35 : 3.2, pace = mine ? 0.05 : 0.03;
    if (mine && far < 1.6) {
      this.turns.begin(it.id); it.plan = 'done';
      f.press(it.kind === 'brute' && this.rng() < 0.6 ? 'slam' : 'chop');
      return;
    }
    const go = far > near + 0.2 ? 1 : far < near - 0.2 ? -1 : 0, round = mine ? 0 : it.side * 0.6;
    it.x += (dx * go - dy * round) / far * pace; it.y += (dy * go + dx * round) / far * pace;
  }

  #move() {
    for (const p of this.people) {
      const f = p.fighter;
      if (f.stop > 0) continue;
      if (f.phase && f.phase !== 'after') { const { step } = f.moves[f.move]; p.x += Math.cos(p.angle) * step; p.y += Math.sin(p.angle) * step; }
      p.x += p.vx; p.y += p.vy; p.vx *= 0.82; p.vy *= 0.82;
      for (const other of this.people) { // nobody stands in another
        const dx = p.x - other.x, dy = p.y - other.y, far = Math.hypot(dx, dy), room = p.kind === 'brute' || other.kind === 'brute' ? 1.1 : 0.85;
        if (other === p || other.fighter.state === 'dead' || f.state === 'dead' || f.state === 'dodge' || far >= room || far < 1e-9) continue;
        p.x += dx / far * (room - far) / 2; p.y += dy / far * (room - far) / 2;
      }
      const out = Math.hypot(p.x, p.y);
      if (out > HALF) { p.x *= HALF / out; p.y *= HALF / out; }
    }
  }

  #land(blow) {
    const from = this.#body(blow.from), to = this.#body(blow.to), dx = to.x - from.x, dy = to.y - from.y, far = Math.hypot(dx, dy) || 1;
    to.vx += dx / far * blow.push * 0.09; to.vy += dy / far * blow.push * 0.09;
    if (blow.damage) this.numbers.add(blow.to, blow.damage, blow.to === 'hero' ? 'hurt' : 'hit');
    if (blow.isLast) this.turns.give(blow.to);
  }

  get told() {
    const tell = p => ({ x: +p.x.toFixed(2), y: +p.y.toFixed(2), hp: p.fighter.hp, does: p.fighter.move ?? p.fighter.state, phase: p.fighter.phase, at: p.fighter.at });
    return { steps: this.steps, wave: this.wave, attackers: this.enemies.filter(p => p.fighter.phase === 'before' || p.fighter.phase === 'active').length, hero: { ...tell(this.hero), guard: this.hero.fighter.guard }, enemies: this.enemies.map(p => ({ id: p.id, ...tell(p), needs: p.fighter.phase === 'before' ? (p.fighter.moves[p.fighter.move].unblockable ? 'dodge' : 'block') : null, hits: p.fighter.phase === 'before' ? p.fighter.moves[p.fighter.move].before - p.fighter.at : null })) };
  }
}
