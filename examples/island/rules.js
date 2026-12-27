// The rules of the island: walking, monsters, the golem's key and the chest. No drawing, only whole steps, so a seed always gives the same game.
import { Fighter, exchange } from './fight.js';

const HERO = {
  slash: { before: 17, active: 8, after: 18, damage: 12, push: 0.12, range: 1.6, arc: 2.2, go: 0.03, cancel: { from: 26, into: { attack: 'back', dodge: 'dodge' } } },
  back: { before: 8, active: 12, after: 22, damage: 16, push: 0.2, range: 1.7, arc: 2.6, go: 0.04, stop: 6, cancel: { from: 24, into: { attack: 'slash', dodge: 'dodge' } } },
};
/** `wide` is the radius of its body, `sees` how far, `near` from where it strikes. The blow lands when the clip says so. */
export const KINDS = {
  slime: { hp: 30, wide: 0.55, size: 1.1, sees: 9, near: 1.5, pace: 0.035, rest: 70, moves: { strike: { before: 24, active: 6, after: 18, damage: 10, push: 0.15, range: 1.3, arc: 1.6, go: 0.05 } } },
  golem: { hp: 150, wide: 1.1, size: 1.5, sees: 13, near: 2.6, pace: 0.028, rest: 80, poise: 60, moves: { strike: { before: 36, active: 5, after: 31, damage: 28, push: 0.35, range: 2.7, arc: 1.5, go: 0, stop: 8 } } },
};
const FOES = [['slime', -33, 27], ['slime', -36, 12], ['slime', -26, -9], ['slime', -21, -19], ['golem', -44, -44]];
const CHEST = { x: -46, z: -54, angle: 1.35 }, WALK = 0.022, RUN = 0.075;

const turned = a => Math.atan2(Math.sin(a), Math.cos(a));
export const toward = (a, b, most) => a + Math.max(-most, Math.min(most, turned(b - a)));
const far = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);

export class Island {
  steps = 0; over = 0; hasKey = false; opened = -1; events = []; look = -2.4;
  /** `land` is from kit/web/terrain.js, `things` are round: { x, z, wide }. Angles: 0 looks to +x, a quarter turn to +z. */
  constructor(land, things) {
    this.land = land;
    this.things = [...things, { ...CHEST, wide: 0.7 }];
    this.chest = this.#on({ ...CHEST });
    const [x, , z] = land.flats[0].at;
    this.hero = this.#on({ id: 'hero', x: x + 3, z: z + 5, angle: -2.4, speed: 0, wide: 0.35, vx: 0, vz: 0, fighter: new Fighter({ id: 'hero', hp: 100, moves: HERO, starts: { attack: 'slash' } }) });
    this.foes = FOES.map(([kind, x, z], i) => {
      const it = KINDS[kind], id = `${kind} ${i + 1}`;
      return this.#on({ id, kind, x, z, home: { x, z }, angle: i, speed: 0, wide: it.wide, vx: 0, vz: 0, rest: 0, fighter: new Fighter({ id, hp: it.hp, poise: it.poise ?? 0, moves: it.moves, starts: { strike: 'strike' } }) });
    });
  }

  get scene() { return this.hero.fighter.state === 'dead' ? 'lost' : this.opened >= 0 ? 'won' : 'play'; }
  /** Not at once, or who still strikes when it ends never sees the end. */
  get canRestart() { return this.over > 60; }
  get goal() {
    if (this.scene === 'won') return 'The treasure is yours! Once more: Enter, or any button';
    if (this.scene === 'lost') return 'You fell. Try again: Enter, or any button';
    if (!this.hasKey) return 'Follow the path up to the snow. The golem has the key';
    return far(this.hero, this.chest) < 2.2 ? 'Open the chest (E)' : 'You have the key. Open the chest behind the golem';
  }

  /** `keys`: { x, y } a direction on the screen up to length 1, and { attack, dodge, use }, true on the step they go down. */
  step(keys) {
    this.steps++;
    this.events = [];
    const { hero } = this, all = [hero, ...this.foes];
    if (this.scene === 'play') this.#hero(keys); else { hero.speed = 0; this.over++; }
    for (const foe of this.foes) this.#foe(foe);
    for (const it of all) it.fighter.step();
    for (const it of all) this.#move(it);
    const body = id => all.find(it => it.id === id);
    for (const blow of exchange(all.map(it => it.fighter), (from, to, move) => this.#touches(body(from.id), body(to.id), from.moves[move]))) {
      const [from, to] = [body(blow.from), body(blow.to)], away = Math.atan2(to.z - from.z, to.x - from.x);
      const push = blow.push * (to.kind === 'golem' ? 0.2 : 1);
      to.vx += Math.cos(away) * push; to.vz += Math.sin(away) * push;
      this.events.push({ kind: blow.isLast ? 'fall' : 'hit', by: from.id, to: to.id, x: to.x, y: to.y, z: to.z, wide: to.wide });
      if (blow.isLast && to.kind === 'golem') this.hasKey = true;
    }
    this.foes = this.foes.filter(foe => foe.fighter.state !== 'dead' || foe.fighter.at < 110);
  }

  #on(it) { it.y = this.land.height(it.x, it.z); return it; }

  /** Enemies do not hurt each other. */
  #touches(from, to, { range, arc }) {
    if (from !== this.hero && to !== this.hero) return false;
    const way = Math.atan2(to.z - from.z, to.x - from.x), gap = far(from, to) - to.wide;
    return gap <= range && Math.abs(to.y - from.y) < 2 && Math.abs(turned(way - from.angle)) <= arc / 2 + Math.asin(Math.min(1, to.wide / Math.max(to.wide, far(from, to))));
  }

  #hero(keys) {
    const me = this.hero, f = me.fighter, push = Math.min(1, Math.hypot(keys.x, keys.y));
    const way = push > 0.1 ? this.look + Math.atan2(keys.x, -keys.y) : me.angle;
    if (keys.use && this.hasKey && far(me, this.chest) < 2.2) { this.opened = this.steps; this.events.push({ kind: 'open', ...this.chest }); }
    if (keys.dodge) f.press('dodge'); else if (keys.attack) f.press('attack');
    // Turns towards what it strikes at, but only a little, and never away from where the player points.
    if (f.phase === 'before') {
      const [near] = this.foes.filter(it => it.fighter.state !== 'dead' && far(me, it) - it.wide < 2.6).sort((a, b) => far(me, a) - far(me, b));
      const to = near ? Math.atan2(near.z - me.z, near.x - me.x) : way;
      me.angle = toward(me.angle, Math.abs(turned(to - way)) < 1.2 ? to : way, 0.15);
    }
    const want = f.state === 'free' && push > 0.1 ? (push < 0.6 ? WALK : RUN) : 0;
    if (want || (f.state === 'dodge' && f.at < 3)) me.angle = toward(me.angle, way, 0.22);
    me.speed = f.state === 'dodge' ? 0.12 * Math.max(0, 1 - f.at / 34) : me.speed + (want - me.speed) * 0.2;
    // The camera comes round behind who walks sideways, and stays where it is for who walks towards it.
    this.look += Math.sin(me.angle - this.look) * 0.018 * (me.speed / RUN);
  }

  #foe(it) {
    const f = it.fighter, kind = KINDS[it.kind], { hero } = this, away = far(it, hero);
    it.rest = Math.max(0, it.rest - 1);
    it.speed = 0;
    if (f.state !== 'free' || f.stop > 0) return;
    const hunts = this.scene === 'play' && away < kind.sees && far(it.home, hero) < kind.sees * 1.8, goal = hunts ? hero : it.home;
    const off = far(it, goal), way = Math.atan2(goal.z - it.z, goal.x - it.x);
    if (hunts && away - hero.wide < kind.near) {
      it.angle = toward(it.angle, way, 0.08);
      if (it.rest === 0 && Math.abs(turned(way - it.angle)) < 0.3) { f.press('strike'); it.rest = kind.rest + f.moves.strike.before; }
    } else if (off > (hunts ? 0 : 1)) {
      it.angle = toward(it.angle, way, 0.06);
      it.speed = kind.pace;
    }
  }

  #move(it) {
    const f = it.fighter;
    if (f.stop > 0) return;
    const go = f.phase === 'before' || f.phase === 'active' ? f.moves[f.move].go : f.state === 'free' || f.state === 'dodge' ? it.speed : 0;
    this.#walk(it, Math.cos(it.angle) * go + it.vx, Math.sin(it.angle) * go + it.vz);
    it.vx *= 0.85; it.vz *= 0.85;
    if (f.state === 'dead') return;
    const others = [this.hero, ...this.foes].filter(other => other !== it && other.fighter.state !== 'dead');
    for (const other of [...this.things, ...others]) {
      const room = it.wide + other.wide, dx = it.x - other.x, dz = it.z - other.z, away = Math.hypot(dx, dz);
      if (away < room && away > 1e-6) this.#walk(it, dx / away * (room - away), dz / away * (room - away));
    }
  }

  /** Slides along what cannot be walked on: a cliff, deep water. */
  #walk(it, dx, dz) {
    for (const [x, z] of [[dx, dz], [dx, 0], [0, dz]]) {
      if ((x || z) && this.land.free(it.x + x, it.z + z)) { it.x += x; it.z += z; break; }
    }
    this.#on(it);
  }

  get told() {
    const tell = it => ({ x: +it.x.toFixed(2), y: +it.y.toFixed(2), z: +it.z.toFixed(2), angle: +it.angle.toFixed(2), hp: it.fighter.hp, does: it.fighter.state, phase: it.fighter.phase });
    return { steps: this.steps, goal: this.goal, hasKey: this.hasKey, look: +this.look.toFixed(3), hero: tell(this.hero), chest: { x: this.chest.x, z: this.chest.z, isOpen: this.opened >= 0 }, foes: this.foes.map(it => ({ id: it.id, ...tell(it) })) };
  }
}
