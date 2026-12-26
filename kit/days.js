// Lets four keepers run a shop, a farm or a station for days in a moment, and tells where the game gets stuck. Guide: simulator.

/** What each of them does now: `choices` is a list of { id, worth }, the best first. `every`: seconds between two actions. */
const KEEPERS = {
  good: { every: 1, choose: choices => choices[0] },
  slow: { every: 6, choose: choices => choices[0] },
  /** Taps anything. */
  hasty: { every: 1, choose: (choices, dice) => choices[Math.floor(dice() * choices.length)] },
  /** Only does what the game waits for: choices with `must`. */
  idle: { every: 1, choose: choices => choices.find(it => it.must) },
};
const dice = seed => { let a = seed % 2147483646 + 1; return () => (a = a * 48271 % 2147483647) / 2147483647; };

function run(game, name, { days, seed, tick, dayLong, quiet }) {
  const { every, choose } = KEEPERS[name], random = dice(seed), found = new Map(), byDay = [];
  const copy = game.copy ?? structuredClone, print = game.print ?? JSON.stringify;
  let state = game.start(seed), second = 0, since = 0, rest = 0, still = 0, other = null, actions = 0;
  const tell = (kind, what) => { if (!found.has(kind)) found.set(kind, `${what}, on day ${game.day(state)}`); }; // the first of a kind says enough
  const once = (it, act) => { if (act) game.act(it, act.id); game.step(it, tick); };
  let day = game.day(state), saveAt = random() * dayLong / 2;
  while (game.day(state) <= days && !game.isOver(state)) {
    let act = null;
    rest -= tick;
    const choices = game.choices(state).toSorted((a, b) => (b.worth ?? 0) - (a.worth ?? 0));
    if (rest <= 1e-9) { act = choose(choices, random) ?? null; rest = every; actions += act ? 1 : 0; }
    still = choices.length ? 0 : still + tick;
    if (Math.abs(still - quiet) < tick / 2) tell('quiet', `nothing to do for ${quiet} seconds`);
    // Once a day the game is saved and loaded; both must go on in the same way.
    if (game.save && other === null && since >= saveAt) other = { state: game.load(game.save(state)), left: 20 };
    try {
      if (other?.left > 0) { once(other.state, act); other.left -= tick; }
      once(state, act);
    } catch (error) { tell('error', `${act ? `${act.id}: ` : ''}${error.message}`); break; }
    if (other?.left <= 0 && other.left > -Infinity) { if (print(other.state) !== print(state)) tell('save', 'a loaded game goes on differently'); other.left = -Infinity; }
    second += tick; since += tick;
    const money = game.money(state);
    if (!Number.isSafeInteger(money)) { tell('money', `the money is ${money}`); break; }
    if (money < 0) tell('debt', `the money is ${money}`);
    for (const it of game.check?.(state) ?? []) tell(it, it);
    if (game.day(state) !== day) { byDay.push(money); day = game.day(state); since = 0; other = null; saveAt = random() * dayLong / 2; }
    if (since > dayLong) { tell('long', `the day does not end within ${dayLong} seconds`); break; }
  }
  return { state, found, told: { days: byDay.length, isOver: Boolean(game.isOver(state)), money: byDay, minutes: Math.round(second / 6) / 10, actions, end: print(copy(state)) } };
}

/**
 * `game`: { start(seed), step(state, seconds), choices(state), act(state, id), day(state), money(state), isOver(state), check?(state), save?, load?, copy?, print? }.
 * `check` gives sentences about broken rules. `dayLong`: no day may take longer, in seconds. `quiet`: seconds without anything to do.
 * What is told is a place to look at, not a law. The same `seed` gives the same result.
 */
export function days(game, { days: many = 30, seed = 1, tick = 0.25, dayLong = 900, quiet = 60 } = {}) {
  const options = { days: many, seed, tick, dayLong, quiet }, all = Object.keys(KEEPERS).map(name => ({ name, ...run(game, name, options) }));
  const by = Object.fromEntries(all.map(it => [it.name, it.told])), told = all.flatMap(({ name, found }) => [...found].map(([kind, what]) => ({ name, kind, what })));
  // Who only does what the game waits for has little to do; that is no fault.
  const problems = Object.values(Object.groupBy(told.filter(it => !(it.name === 'idle' && it.kind === 'quiet')), it => it.kind)).map(same => `${same.map(it => it.name).join(', ')}: ${same[0].what}`);
  if (run(game, 'good', options).told.end !== by.good.end) problems.push('the same seed gives another game: something asks Math.random() or the clock');
  if (by.good.isOver) problems.push(`the good keeper loses the shop after ${by.good.days} days`);
  const last = it => it.money.at(-1) ?? 0;
  if (!by.idle.isOver && last(by.idle) >= 0.8 * last(by.good)) problems.push('doing nothing pays about as well as playing');
  return { problems, keepers: Object.fromEntries(Object.entries(by).map(([name, { end, ...rest }]) => [name, rest])) };
}
