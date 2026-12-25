// Can this level be won, and with which keys? Searches the rules themselves, without drawing.

/**
 * Tries every move from the best states so far, keeps the best `width`, and goes on. Returns the moves that win, or null.
 *   solve({
 *     start: newGame(),
 *     moves: [{ keys: 'hold:ArrowRight step:10', input: { x: 1 } }, ...],
 *     play: (state, move) => { const next = structuredClone(state); for (let i = 0; i < 10; i++) step(next, move.input); return next.hp > 0 ? next : null; }, // null: lost
 *     won: state => state.scene === 'won',
 *     score: state => state.coins * 100 + state.x,          // higher is nearer to winning
 *     same: state => `${state.x.toFixed(1)},${state.y.toFixed(1)},${state.coins}`, // equal text: no need to try both
 *   })
 * Join the `keys` of the moves for a game-mcp script. null means not found with this width and these moves, which is no proof that there is no way.
 */
export function solve({ start, moves, play, won, score, same, width = 300, rounds = 500 }) {
  if (won(start)) return [];
  const seen = new Set([same(start)]);
  let best = [{ state: start, move: null, before: null }];
  for (let round = 0; round < rounds && best.length; round++) {
    const next = [];
    for (const from of best) for (const move of moves) {
      const state = play(from.state, move);
      if (!state) continue;
      const here = { state, move, before: from };
      if (won(state)) return way(here);
      const id = same(state);
      if (seen.has(id)) continue;
      seen.add(id);
      next.push({ ...here, score: score(state) });
    }
    best = next.sort((a, b) => b.score - a.score).slice(0, width);
  }
  return null;
}

function way(end) {
  const moves = [];
  for (let at = end; at.before; at = at.before) moves.unshift(at.move);
  return moves;
}
