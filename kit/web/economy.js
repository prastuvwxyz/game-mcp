// Plays the economy of a game for days in a moment, with buyers of several kinds: finds dead ends and money that piles up.
// guide balance shows how to give it a game: { start, earn, away?, copy?, money, offers, buy, goals }.

const RICH = 10, RICH_FOR = 600, MOST_BUYS = 100, WALL = 8;

const least = (list, of) => list.toSorted((a, b) => of(a) - of(b))[0], cheapest = list => least(list, it => it.price);

/** What each buys now, or nothing. */
const BUYERS = {
  greedy: ({ offers, money }) => cheapest(offers.filter(it => it.price <= money)),
  /** Waits for what pays itself back first. */
  saver: ({ offers, money }) => {
    const best = least(offers.filter(it => it.gain > 0), it => it.price / it.gain) ?? cheapest(offers);
    return best?.price <= money ? best : null;
  },
  random: ({ offers, money, dice, second }) => {
    const any = second % 10 === 0 ? offers[Math.floor(dice() * offers.length)] : null;
    return any?.price <= money ? any : null;
  },
  /** Looks into the shop once in ten minutes. */
  lazy: it => (it.second % 600 === 0 ? BUYERS.greedy(it) : null),
};

/** Lehmer's dice, so this file stands alone. */
const dice = seed => { let a = seed % 2147483646 + 1; return () => (a = a * 48271 % 2147483647) / 2147483647; };
const minutes = seconds => Math.round(seconds / 6) / 10;

function play(game, choose, pays, { days, visits, minutes: long, stuck, seed, most }) {
  const state = game.start(), random = dice(seed), problems = new Map(), reached = {}, tried = new Set(), paid = new Set();
  const goals = Object.entries(game.goals), visit = Math.round(long * 60), total = days * visits * visit;
  let second = 0, bought = 0, lastBuy = 0, rich = 0;
  const sale = () => game.offers(state).filter(it => !it.real);
  const now = () => `after ${minutes(second)} minutes of play`;
  const tell = (kind, what) => { if (!problems.has(kind)) problems.set(kind, what); }; // the first of a kind says enough
  const look = () => goals.forEach(([name, is]) => { if (!(name in reached) && is(state)) reached[name] = second; });
  const buy = it => {
    const before = game.money(state);
    game.buy(state, it.id);
    const after = game.money(state), price = it.real ? 0 : it.price;
    if (it.real ? after < before : Math.abs(before - price - after) > 1e-6 * Math.max(1, Math.abs(before))) tell('price', `buying ${it.id} for ${it.price} took ${before - after}`);
    bought++; lastBuy = second;
  };
  look();
  while (second < total && Object.keys(reached).length < goals.length) {
    if (second && second % visit === 0) game.away?.(state, (86400 - visits * visit) / visits);
    game.earn(state, 1);
    second++;
    const money = game.money(state);
    const odd = !Number.isFinite(money) ? money : money > most ? `above ${most === Number.MAX_SAFE_INTEGER ? '2^53, use bigger units,' : most}` : money < 0 ? 'below zero' : null;
    if (odd !== null) { tell('number', `the money is ${odd} ${now()}`); break; }
    const wrong = sale().find(it => !(it.price > 0 && it.price < Infinity));
    if (wrong) { tell('wrong', `${wrong.id} costs ${wrong.price}`); break; }
    for (const it of sale()) {
      if (it.price <= money || tried.has(it.id)) continue;
      tried.add(it.id);
      const copy = (game.copy ?? structuredClone)(state), before = JSON.stringify(copy);
      try { game.buy(copy, it.id); } catch { /* a refusal */ }
      if (JSON.stringify(copy) !== before) tell(`unpaid ${it.id}`, `${it.id} costs ${it.price}, and a player with ${money} can buy it`);
    }
    if (pays) for (const it of game.offers(state).filter(it => it.real && !paid.has(it.id))) { paid.add(it.id); buy(it); }
    let buys = 0;
    while (buys < MOST_BUYS) {
      const it = choose({ offers: sale(), money: game.money(state), dice: random, second });
      if (!it) break;
      buy(it); buys++;
      if (choose === BUYERS.random) break;
    }
    if (buys === MOST_BUYS) { tell('explodes', `${MOST_BUYS} things bought in one second ${now()}`); break; }
    look();
    const prices = sale().map(it => it.price), left = game.money(state);
    rich = left > RICH * Math.max(0, ...prices) ? rich + 1 : 0;
    if (rich === RICH_FOR) tell('piles', `money piles up ${now()}: ${Math.round(left)} in hand, and ${prices.length ? `the dearest thing costs ${Math.max(...prices)}` : 'nothing to buy'}`);
    if (second - lastBuy === stuck * 60) {
      const next = cheapest(sale());
      tell('stuck', `nothing bought for ${stuck} minutes ${now()}: ${Math.round(left * 10) / 10} in hand, ${next ? `the cheapest thing, ${next.id}, costs ${next.price}` : 'nothing on sale'}`);
    }
  }
  look();
  if (choose !== BUYERS.lazy) pace(goals.map(([name]) => [name, reached[name]]), tell); // the lazy one shops by the clock
  return { goals: Object.fromEntries(goals.map(([name]) => [name, name in reached ? minutes(reached[name]) : null])), played: minutes(second), bought, problems };
}

function pace(goals, tell) {
  const times = goals.filter(([, at]) => at !== undefined).map(([name, at], i, all) => ({ name, wait: at - (all[i - 1]?.[1] ?? 0) })), [first] = times, last = times.at(-1);
  times.slice(1).forEach(({ name, wait }, i) => { if (wait > WALL * Math.max(times[i].wait, 60)) tell('wall', `a wall before ${name}: ${minutes(wait)} minutes, and the goal before took ${minutes(times[i].wait)}`); });
  if (times.length > 2 && last.wait < first.wait / 2) tell('faster', `goals come faster and faster: ${first.name} took ${minutes(first.wait)} minutes, and ${last.name} ${minutes(last.wait)} after the one before`);
}

/** One line for a finding of several buyers. */
function merged(buyers) {
  const all = Object.entries(buyers).flatMap(([name, { problems }]) => [...problems].map(([kind, what]) => ({ name, kind, what })));
  return Object.values(Object.groupBy(all, it => it.kind)).map(same => `${same.map(it => it.name).join(', ')}: ${same[0].what}`);
}

/**
 * Times are minutes of play, null for a goal that was not reached. What is told is a place to look at, not a law.
 * `stuck`: minutes without a purchase. `most`: money above it is told; an idle game that need not count single coins may take 1e300. The same `seed` gives the same result.
 */
export function economy(game, { days = 7, visits = 3, minutes: long = 20, stuck = 30, seed = 1, most = Number.MAX_SAFE_INTEGER } = {}) {
  if (!(days > 0 && visits > 0 && long > 0 && visits * long <= 1440)) throw new Error('days, visits and minutes must fit in a day');
  if (!Object.keys(game.goals ?? {}).length) throw new Error('give at least one goal');
  const options = { days, visits, minutes: long, stuck, seed, most }, buyers = Object.fromEntries(Object.entries(BUYERS).map(([name, choose]) => [name, play(game, choose, false, options)]));
  const free = Object.values(buyers);
  if (game.offers(game.start()).some(it => it.real)) buyers.payer = play(game, BUYERS.greedy, true, options);
  const problems = merged(buyers), last = Object.keys(game.goals).at(-1);
  if (free.every(it => it.goals[last] === null)) problems.push(`nobody reaches ${last} in ${days} days without paying`);
  return { problems, buyers: Object.fromEntries(Object.entries(buyers).map(([name, { problems: own, ...rest }]) => [name, rest])) };
}
