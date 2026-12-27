// Proof for puzzles: there is a way, this is the shortest one, there is no way, there is exactly one answer. Guide: puzzle.
// kit/web/solve.js is for games of skill: it finds a way soon, but proves nothing.

/**
 * Tries everything, nearest first, so the first way found is the shortest.
 *   prove({ start, won: s => ..., same: s => text, moves: s => [{ name: 'left', state: next }, ...], lost: s => ... })
 * `moves` returns new states and leaves the old one alone. `same`: equal text for states that are equal for the rest of the game;
 * sort boxes that are alike, or each order counts as another state. `lost`: surely lost, such as a box in a corner; saves most of the work.
 * Returns { way: names or null, isSure, states }. way null and isSure: there is no way. isSure false: gave up at `limit` states.
 */
export function prove({ start, moves, won, same, lost = () => false, limit = 200_000 }) {
  if (won(start)) return { way: [], isSure: true, states: 1 };
  if (lost(start)) return { way: null, isSure: true, states: 1 };
  const seen = new Set([same(start)]);
  let edge = [{ state: start, name: null, before: null }];
  while (edge.length) {
    const next = [];
    for (const from of edge) for (const { name, state } of moves(from.state)) {
      const id = same(state);
      if (seen.has(id)) continue;
      const here = { state, name, before: from };
      if (won(state)) return { way: names(here), isSure: true, states: seen.size + 1 };
      if (seen.size >= limit) return { way: null, isSure: false, states: seen.size };
      seen.add(id);
      if (!lost(state)) next.push(here);
    }
    edge = next;
  }
  return { way: null, isSure: true, states: seen.size };
}

function names(end) {
  const way = [];
  for (let at = end; at.before; at = at.before) way.push(at.name);
  return way.reverse();
}

/**
 * For puzzles to fill in (sudoku, nonogram, lights): does it have exactly one answer?
 *   answers({ start, done: s => ..., choices: s => [next, ...] })
 * `choices` picks ONE open place and returns a new state for each value that still fits there; no value fits: []. The place with the fewest values makes it fast.
 * Returns { found: at most `stop` answers, isSure, states }. One answer: found.length === 1 && isSure.
 */
export function answers({ start, choices, done, stop = 2, limit = 200_000 }) {
  const found = [], waiting = [start];
  let states = 0;
  while (waiting.length && found.length < stop) {
    if (states === limit) return { found, isSure: false, states };
    const state = waiting.pop();
    states++;
    if (done(state)) found.push(state);
    else waiting.push(...choices(state).toReversed());
  }
  return { found, isSure: true, states };
}
