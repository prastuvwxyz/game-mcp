// Rules of a card game without a picture: effects that set off effects, piles of cards, and which card wins too often. Guide: cards.

/**
 * One place that carries out every effect, in one order. Effects are data, so a card is data too:
 *   const rules = resolver({
 *     effects: { hit(state, { to, amount }) { state[to].hp -= amount; }, draw(state, { count }) { draw(state, count); } },
 *     triggers: state => state.relics,  // [{ on: 'hit', if: (state, it) => it.to === 'me', then: (state, it) => [{ do: 'hit', to: 'enemy', amount: 1 }] }]
 *     over: state => state.enemy.hp <= 0,
 *   });
 *   const log = rules(state, card.effects);
 * What an effect returns, and what it sets off, comes right after it, before all that waits. `over` drops the rest.
 * The log holds each effect as it was done, with `by`: the number of the one that caused it, or null. An effect may write on `it` what came of it, such as `it.took = 4`: that is in the log too.
 * The picture plays the log; it decides nothing.
 */
export function resolver({ effects, triggers = () => [], over = () => false, most = 1000 }) {
  return (state, first) => {
    const waiting = first.map(it => ({ it, by: null })), log = [];
    while (waiting.length && !over(state)) {
      if (log.length === most) throw new Error(`effects without an end: ${log.slice(-6).map(it => it.do).join(', ')}`);
      const { it, by } = waiting.shift(), effect = effects[it.do];
      if (!effect) throw new Error(`no effect is called ${it.do}`);
      const done = { ...it, by }, number = log.push(done) - 1;
      const more = [...(effect(state, done) ?? [])];
      for (const trigger of triggers(state)) if (trigger.on === done.do && (trigger.if?.(state, done) ?? true)) more.push(...trigger.then(state, done));
      waiting.unshift(...more.map(next => ({ it: next, by: number })));
    }
    return log;
  };
}

/** A die that is kept in `state.seed` (a whole number), so a copy or a save of the state goes on with the same luck. 0 to 1. */
export function roll(state) {
  state.seed = (state.seed % 2147483646 + 1) * 48271 % 2147483647;
  return (state.seed - 1) / 2147483646;
}
export function shuffle(state, cards) {
  for (let i = cards.length - 1; i > 0; i--) { const j = Math.floor(roll(state) * (i + 1)); [cards[i], cards[j]] = [cards[j], cards[i]]; }
  return cards;
}

/** Piles in the state: `deck`, `hand`, `used`. Takes up to `count` cards, and shuffles the used ones in when the deck is empty. Returns the cards. */
export function draw(state, count, most = 10) {
  const taken = [];
  while (taken.length < count && state.hand.length < most) {
    if (!state.deck.length) {
      if (!state.used.length) break;
      state.deck = shuffle(state, state.used); state.used = [];
    }
    const card = state.deck.pop();
    state.hand.push(card); taken.push(card);
  }
  return taken;
}

/**
 * How much more often is a game won with a card than without it? `games`: [{ cards: ['bash', ...], isWon }], from bots. Best card first.
 * `gain`: 0.1 is ten games in a hundred. `isSure`: more than chance (two standard errors). With many cards some seem sure by luck: play those again.
 */
export function worth(games) {
  const names = [...new Set(games.flatMap(it => it.cards))];
  const rate = list => (list.length ? list.filter(it => it.isWon).length / list.length : 0), spread = (p, n) => p * (1 - p) / n;
  return names.map(name => {
    const having = games.filter(it => it.cards.includes(name)), others = games.filter(it => !it.cards.includes(name));
    if (!others.length) return { name, games: having.length, wins: rate(having), gain: 0, error: 1, isSure: false };
    // Few games prove little, also when all were won: a win and a loss are added to both sides (Agresti and Caffo).
    const safe = list => (rate(list) * list.length + 1) / (list.length + 2);
    const error = Math.sqrt(spread(safe(having), having.length + 2) + spread(safe(others), others.length + 2));
    return { name, games: having.length, wins: rate(having), gain: rate(having) - rate(others), error, isSure: Math.abs(safe(having) - safe(others)) > 2 * error };
  }).sort((a, b) => b.gain - a.gain);
}
