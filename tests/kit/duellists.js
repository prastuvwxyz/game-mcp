// Ways to play examples/duel, to see that care wins and that no lazy way does.
import { Duel } from './rules.js';

const nearest = d => d.enemies.map(p => ({ p, dx: p.x - d.hero.x, dy: p.y - d.hero.y })).map(it => ({ ...it, far: Math.hypot(it.dx, it.dy) })).sort((a, b) => a.far - b.far)[0];
const towards = d => { const it = nearest(d); return it && it.far > 1.3 ? { x: it.dx / it.far, y: it.dy / it.far } : { x: 0, y: 0 }; };
const every = (n, d) => d.steps % n === 0;
/** Sees everything `late` steps after it happened, as a person does. */
export const careful = (late = 0) => {
  const seen = [];
  return d => {
    seen.push(d.enemies.filter(p => p.fighter.phase === 'before' && Math.hypot(p.x - d.hero.x, p.y - d.hero.y) < 3.2).map(p => ({ hits: p.fighter.moves[p.fighter.move].before - p.fighter.at - late, dodge: p.fighter.moves[p.fighter.move].unblockable })));
    if (seen.length <= late) return { x: 0, y: 0 };
    const threats = seen.shift(), slam = threats.find(t => t.dodge && t.hits < 5), chop = threats.find(t => !t.dodge && t.hits < 8), soon = threats.some(t => t.hits < 26);
    if (slam) { const it = nearest(d) ?? { dx: 0, dy: 1 }; return { x: -it.dx, y: -it.dy, dodge: true }; }
    // In the middle of a blow there is no time to block, but a blow that landed can end in a dodge.
    if (chop) return { x: 0, y: 0, block: true, dodge: d.hero.fighter.phase !== null && chop.hits < 6 };
    return { ...towards(d), light: !soon && every(5, d) && nearest(d)?.far < 2 };
  };
};
export const WAYS = {
  careful: () => careful(0),
  person: () => careful(15), // a quarter of a second late
  nothing: () => () => ({ x: 0, y: 0 }),
  mash: () => d => ({ ...towards(d), light: every(4, d) }),
  heavy: () => d => ({ ...towards(d), heavy: every(4, d) }),
  block: () => () => ({ x: 0, y: 0, block: true }),
  dodge: () => d => ({ ...towards(d), dodge: every(6, d), light: every(6, d) && d.steps % 12 === 0 }),
};
export function trial(way, fights, most = 60 * 180) {
  const all = { won: 0, lost: 0, play: 0 }; let steps = 0, attackers = 0, late = Infinity;
  for (let seed = 1; seed <= fights; seed++) {
    const d = new Duel(seed), play = WAYS[way]();
    while (d.scene === 'play' && d.steps < most) {
      d.step(play(d));
      attackers = Math.max(attackers, d.turns.taken);
      for (const b of d.blows) if (b.to === 'hero') late = Math.min(late, d.people.find(p => p.id === b.from).fighter.moves[b.move].before);
    }
    all[d.scene]++; steps += d.steps;
  }
  return { ...all, seconds: Math.round(steps / fights / 60), attackers, sign: late };
}
