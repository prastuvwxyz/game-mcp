// Checks the moves of kit/web/fight.js before anyone plays them. `levels` is LEVELS from there.

/**
 * What is wrong with a set of moves, as sentences: nothing to see coming, safe on a block, a combo without end.
 * `sign`: the steps an enemy's move must be seen before it hits. 24 is 0.4 s, 36 for a heavy one.
 */
export function mistakes(moves, starts, levels, { sign = 0, safe = 3 } = {}) {
  const found = [], loop = endless(moves, starts, levels);
  for (const [name, m] of Object.entries(moves)) {
    if (m.before < sign) found.push(`${name} is seen for ${m.before} steps before it hits; give it ${sign}`);
    const left = advantage(m, levels, 'block');
    if (left > safe) found.push(`${name} is ${left} steps ahead even when blocked: nobody can answer it`);
  }
  if (loop) found.push(`a combo without end: ${loop.join(' > ')}. Longer \`after\`, a later \`cancel.from\`, or a last move of a higher level`);
  return found;
}

/** Who can act first after the first active step touches: plus is the attacker, in steps. More than +3 on a block is never punished. */
export const advantage = (move, levels, kind = 'hit') => levels[move.level][kind === 'hit' ? 'stun' : 'block'] - move.active - move.after;

/** A combo that never ends, as the names of its moves, or null. Counts time only: push and `poise` may still end it. */
export function endless(moves, starts, levels) {
  const next = Object.fromEntries(Object.entries(moves).map(([name, m]) => {
    const { stun } = levels[m.level], c = m.cancel, soon = c ? Math.max(c.from, m.before + 1) : Infinity, out = [];
    if (c && soon <= c.to) out.push(...Object.values(c.into).filter(to => to !== 'dodge' && soon - m.before + moves[to].before < stun));
    out.push(...Object.values(starts).filter(to => m.active + m.after + moves[to].before < stun));
    return [name, out];
  }));
  const search = (name, way) => {
    if (way.includes(name)) return way.slice(way.indexOf(name));
    for (const to of next[name]) { const loop = search(to, [...way, name]); if (loop) return loop; }
    return null;
  };
  for (const name of Object.keys(moves)) { const loop = search(name, []); if (loop) return loop; }
  return null;
}
