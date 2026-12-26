// Finds a way through examples/lantern: every firefly from left to right, then the door. Returns the keys for a script.
import { solve } from './solve.js';
import { flies, start, step } from './rules.js';

const move = (x, y, jump, dash, held) => ({ x, y, jump, dash, held });
const MOVES = [move(1, 0, false, false, true), move(1, 0, true, false, true), move(1, 0, false, true, true), move(0, 0, true, false, true), move(-1, 0, false, false, true), move(-1, 0, true, false, true), move(0, -1, true, false, false), move(0, 0, false, false, false)];
const HOLD = 8; // steps of one move

function play(from, input) {
  const game = structuredClone(from);
  for (let i = 0; i < HOLD; i++) step(game, { ...input, jump: input.jump && i === 0, dash: input.dash && i === 0 });
  return game.falls ? null : game;
}
const same = ({ hero, found }) => [hero.x.toFixed(1), hero.y.toFixed(1), Math.round(hero.vy / 3), hero.canDash, found.map(Number).join('')].join();

export function wayHome() {
  let game = start();
  const moves = [], missing = [], go = (won, score) => {
    const way = solve({ start: game, moves: MOVES, play, won, score, same, width: 200, rounds: 120 });
    way?.forEach(input => { game = play(game, input); moves.push(input); });
    return Boolean(way);
  };
  for (const [i, fly] of [...flies.entries()].sort(([, a], [, b]) => a.x - b.x || a.y - b.y)) {
    if (!game.found[i] && !go(it => it.found[i] && it.hero.ground, it => -Math.hypot(it.hero.x - fly.x, it.hero.y - fly.y))) missing.push(fly);
  }
  if (!go(it => it.scene === 'won', it => it.hero.x + it.hero.y * 0.3)) missing.push('the door');
  return { missing, keys: moves.length ? script(moves) : '' };
}

function script(moves) {
  let down = [];
  return moves.map(({ x, y, jump, dash, held }) => {
    const want = [x > 0 && 'ArrowRight', x < 0 && 'ArrowLeft', y < 0 && 'ArrowDown', held && 'KeyK'].filter(Boolean);
    const keys = [...down.filter(k => !want.includes(k)).map(k => `release:${k}`), ...want.filter(k => !down.includes(k)).map(k => `hold:${k}`), jump && 'press:Space', dash && 'press:KeyX', `step:${HOLD}`];
    down = want;
    return keys.filter(Boolean).join(' ');
  }).join(' ');
}
