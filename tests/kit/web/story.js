// A long fight with random buttons: the input, and what happened. The C# rules must tell the same story.
import { Fighter, exchange } from './fight.js';
import { sideOf, reaches, sweeps, aim, Turns, Bar, Numbers } from './melee.js';
import { random } from './make.js';

export const moves = {
  slash: { before: 5, active: 3, after: 10, level: 0, damage: 8, push: 1, cancel: { from: 6, to: 17, on: 'hit', into: { light: 'slash2', dodge: 'dodge' } } },
  slash2: { before: 6, active: 3, after: 12, level: 1, damage: 9, push: 1, cancel: { from: 7, to: 20, on: 'touch', into: { light: 'finish', heavy: 'smash' } } },
  finish: { before: 9, active: 4, after: 26, level: 3, damage: 15, push: 5 },
  smash: { before: 14, active: 4, after: 22, level: 2, damage: 20, push: 4, armour: 1, guard: 30, poise: 45 },
  grab: { before: 10, active: 2, after: 24, level: 2, damage: 12, unblockable: true, cancel: { from: 0, to: 6, on: 'any', into: { dodge: 'dodge' } } },
};
export const starts = { light: 'slash', heavy: 'smash', grab: 'grab' };

export function story(seed, steps) {
  const rng = random(seed), input = [], told = [];
  const make = () => ['a', 'b', 'c'].map((id, i) => new Fighter({ id, moves, starts, hp: 160, poise: i * 30, guard: 25, chip: i === 1 ? 0.2 : 0 }));
  let all = make();
  for (let n = 0; n < steps; n++) {
    if (all.filter(f => f.state !== 'dead').length < 2) all = make();
    // Now a brawl, now a while in which guard and poise come back.
    const isQuiet = n % 400 > 250, isTapping = n % 700 > 400;
    const now = { press: all.map(() => (rng() < (isQuiet ? 0.03 : 0.12) ? rng.pick(['light', 'light', 'heavy', 'grab', 'dodge']) : '')), guard: all.map(f => (rng() < (isTapping ? 0.12 : 0.04) ? !f.guarding : f.guarding)), sides: Array.from({ length: 9 }, () => rng.pick(isQuiet && rng() < 0.93 ? [''] : ['front', 'front', 'front', 'back', ''])) };
    input.push(now);
    all.forEach((f, i) => { f.guarding = now.guard[i]; if (now.press[i]) f.press(now.press[i]); });
    for (const f of all) f.step();
    const blows = exchange(all, (from, to) => now.sides[all.indexOf(from) * 3 + all.indexOf(to)] || false);
    told.push([...all.map(f => [f.state, f.move ?? '', f.at, f.hp, f.poise, f.guard, f.stop, f.combo, f.window].join(' ')), ...blows.map(b => [b.from, b.to, b.move, b.kind, b.damage, b.push, b.stop, b.combo, b.isLast ? 'last' : ''].join(' '))].join(' | '));
  }
  return { moves, starts, input, told };
}

/** The same for kit/web/melee.js: places, turns, health bars and numbers at random. */
export function around(seed, steps) {
  const rng = random(seed), input = [], told = [], turns = new Turns(2, 40), bar = new Bar(), numbers = new Numbers(4, 45), names = ['a', 'b', 'c', 'd'];
  const at = () => ({ x: rng() * 5 - 2.5, y: rng() * 5 - 2.5, angle: rng() * 14 - 7 }), short = n => n.toFixed(6).replace(/^-(0\.0+)$/, '$1');
  for (let n = 0; n < steps; n++) {
    const now = { places: [at(), at(), at(), at()], blade: Array.from({ length: 8 }, () => rng() * 4 - 2), ask: rng.pick(names), rank: rng.whole(0, 9), begin: rng() < 0.2 ? rng.pick(names) : '', give: rng() < 0.1 ? rng.pick(names) : '', share: rng() < 0.05 ? rng() : -1, hit: rng() < 0.3 ? rng.pick(names) : '', amount: rng.whole(1, 30) };
    input.push(now);
    const [me, ...others] = now.places, aimed = aim(me, others), asked = turns.ask(now.ask, now.rank);
    if (now.begin) turns.begin(now.begin);
    if (now.give) turns.give(now.give);
    if (now.share >= 0) bar.set(now.share);
    if (now.hit) numbers.add(now.hit, now.amount);
    turns.step(); bar.step(); numbers.step();
    told.push([...others.map(it => `${sideOf(me, it)} ${reaches(me, it) || 'no'} ${sweeps(now.blade.slice(0, 4), now.blade.slice(4), it)}`), others.indexOf(aimed.target), short(aimed.angle), asked, names.filter(id => turns.has(id)).join(''), short(bar.now), short(bar.late), ...numbers.all.map(it => [it.to, it.amount, it.age, it.hits, it.lane].join(' '))].join(' | '));
  }
  return { input, told };
}
