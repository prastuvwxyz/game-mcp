// Lets code play: it looks at the state and says which keys are down.

// ---- A bot: code that looks at the state and says which keys are down.
const memory = {}, down = new Set();
let botScene = null, botAnswer = null;
function botKeys(bot) {
  const { scene, state } = hooked() ? window.game : { state: guess() };
  const answer = bot(JSON.parse(JSON.stringify(state ?? null)), scene ?? null, memory), keys = [answer ?? []].flat();
  botAnswer = botAnswer === 'some' || answer !== undefined ? 'some' : 'none';
  if (!keys.every(key => typeof key === 'string' && /^[a-z0-9]+$/i.test(key))) throw new Error(`the bot must return key codes such as ['ArrowRight'], or nothing; it returned ${JSON.stringify(brief(keys))}`);
  return [...new Set(keys)];
}
function botPress(keys) {
  for (const key of [...down]) if (!keys.includes(key)) { down.delete(key); window.game.hold(key, false); }
  for (const key of keys) if (!down.has(key)) { down.add(key); window.game.press(key); window.game.hold(key, true); }
}
// A person who plays carelessly: sees what the bot sees 0.3 s later, and at one change in five goes on
// with the old keys for half a second. The dice are its own, so the game's stay as they are.
let late = [], did = [], slips = 0, luck = Math.imul(Number(new URLSearchParams(location.search).get('seed') ?? window.__gameMcpDrive ?? 1), 0x9e3779b1) >>> 0;
const careless = bot => (...seen) => {
  late.push([bot(...seen) ?? []].flat());
  if (late.length <= 3) return did;
  const now = late.shift();
  if (slips > 0) { slips--; return did; }
  if (String(now) !== String(did)) {
    luck = (Math.imul(luck, 1664525) + 1013904223) >>> 0;
    if (luck / 4294967296 < 0.2) { slips = 4; return did; }
  }
  return did = now;
};
// A person who presses anything: only which keys there are comes from the bot. One of them for a tenth to half a second, let go, the next.
const known = new Set();
const hasty = bot => (...seen) => {
  for (const key of [bot(...seen) ?? []].flat()) known.add(key);
  if (slips > 0) { slips--; return did; }
  luck = (Math.imul(luck, 1664525) + 1013904223) >>> 0;
  slips = did.length ? 0 : (luck >>> 8) % 5;
  return did = did.length ? [] : [...known].slice(Math.floor(luck / 4294967296 * known.size)).slice(0, 1);
};
/** Also after an error: code that Chrome stops does not reach its `finally`. */
function botStop() { skipping = false; late = []; did = []; slips = 0; botPress([]); }
/** Steps until the bot looks again. A video stops in between, and must not change how the bot plays. */
let botRest = 0;
/** Plays until the scene is another one, or for `steps`. Stops after two seconds of real time, or after `most` steps; call again until `done`. */
function botPlay(bot, steps, every, first, most = steps) {
  const started = real.now();
  if (first) { botScene = window.game.scene; botRest = 0; }
  let played = 0, done = false;
  skipping = true;
  try {
    while (!done && played < most && real.now() - started < 2000) {
      if (!botRest) { botPress(botKeys(bot)); botRest = every; }
      const now = Math.min(botRest, steps - played, most - played);
      advance(now);
      played += now;
      botRest -= now;
      done = played >= steps || window.game.scene !== botScene;
    }
  } finally { skipping = false; }
  if (done) { botStop(); redraw(); }
  return { played, done };
}

