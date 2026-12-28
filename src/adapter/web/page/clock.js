// Time: the game's own hook, or, when `window.__gameMcpDrive` holds a seed, a clock that moves only on step().

// ---- The clock, only for a game without window.game
const seed = window.__gameMcpDrive;
const FRAME = 1000 / 60;
let now = 0, order = 0;
const frames = new Map(), timers = new Map();
/** Set while a person is recorded or played back: then nothing may depend on real time. */
const recording = Boolean(window.__gameMcpRecord) && window === window.top, tape = window.__gameMcpTape, isTaped = recording || Boolean(tape);
delete window.__gameMcpTape; // it holds saves; nothing else in the page needs it
/** The game runs its own loop although it has a hook, as for a person. */
const isOwn = Boolean(window.__gameMcpOwn);
let played = 0, player = null;
if (seed !== undefined) {
  // For its own loop a game gets no seed: it must find one, as for a person, and may take the time.
  const start = Date.UTC(2026, 0, 1) + (window.__gameMcpOwn ? seed * 3_723_457 : 0), RealDate = Date;
  window.Date = class extends RealDate {
    constructor(...args) { if (args.length) super(...args); else super(start + now); }
    static now() { return Math.floor(start + now); }
  };
  performance.now = () => now;
  let a = seed >>> 0;
  Math.random = () => { // mulberry32
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  if (isTaped) {
    crypto.getRandomValues = list => { const bytes = new Uint8Array(list.buffer, list.byteOffset, list.byteLength); bytes.forEach((_, i) => { bytes[i] = Math.random() * 256; }); return list; };
    crypto.randomUUID = () => '10000000-1000-4000-8000-100000000000'.replace(/[018]/g, c => (c ^ (Math.floor(Math.random() * 16) >> (c / 4))).toString(16));
    Object.defineProperty(Event.prototype, 'timeStamp', { configurable: true, get: () => now });
  }
  window.requestAnimationFrame = run => { frames.set(++order, run); return order; };
  window.cancelAnimationFrame = id => frames.delete(id);
  const later = repeat => (run, ms = 0, ...args) => {
    if (typeof run !== 'function') throw new TypeError('a timer needs a function');
    const wait = Math.max(repeat ? 1 : 0, Number(ms) || 0), id = ++order;
    timers.set(id, { run, args, due: now + wait, every: repeat ? wait : 0 });
    if (wait === 0 && !(isTaped && played)) real.setTimeout(runTimers); // "right after this" is not a matter of time
    return id;
  };
  window.setTimeout = later(false);
  window.setInterval = later(true);
  window.clearTimeout = window.clearInterval = id => { timers.delete(id); };
}

const guarded = (run, ...args) => { try { run(...args); } catch (error) { reportError(error); } };

function runTimers() {
  for (;;) {
    let next = null;
    for (const [id, timer] of timers) {
      if (timer.due <= now && (!next || timer.due < next.timer.due)) next = { id, timer };
    }
    if (!next) return;
    if (next.timer.every) next.timer.due += next.timer.every;
    else timers.delete(next.id);
    guarded(next.timer.run, ...next.timer.args);
  }
}

const pads = newPads();
const { port1, port2 } = new MessageChannel();
/** Lets promises and messages of the game run, as they do between two real frames. */
const breathe = () => new Promise(done => { port1.onmessage = done; port2.postMessage(0); });

/** What a person waits for: with a tape, a file must arrive in the same frame every time. */
async function arrived() {
  for (let i = 0; i < 1000 && (loading > 0 || real.now() - changed < 50); i++) await new Promise(done => real.setTimeout(done, 10));
}

async function frame() {
  player?.act(played);
  if (isTaped) await arrived(); // also what those acts asked for
  played++;
  now += FRAME;
  runTimers();
  const due = [...frames.values()];
  frames.clear();
  for (const run of due) guarded(run, now);
  await breathe();
  player?.look(played);
}

const hasHook = () => ['press', 'hold', 'step'].every(name => typeof window.game?.[name] === 'function');
/** Moved by its hook. With a tape a game runs its own loop, as it did for the person. */
const hooked = () => !isTaped && !isOwn && hasHook();

// ---- A person's play, for tape.js
function valuesNow() {
  try { return valuesOf(stateNow()); } catch { return {}; } // before the first scene is there
}
function stateNow() {
  if (hasHook()) return { scene: window.game.scene, ...window.game.state };
  const things = hasThree() ? threeThings() : isFlat() ? flatThings() : [];
  return Object.fromEntries(things.filter(it => it.parent === undefined).map((it, i) => [`${i} ${it.name.replace(/^#\S+ /, '')}`, { x: it.x, y: it.y, z: it.z }]));
}

/** Runs the game at normal speed for a person. */
async function record() {
  const address = new URL(location.href);
  if (!address.searchParams.has('seed')) {
    address.searchParams.set('seed', seed);
    history.replaceState(history.state, '', address);
  }
  const recorder = newRecorder({ seed, played: () => played, read: valuesNow, realTime: Object.assign(run => real.setTimeout(run), { date: real.date, fetch: real.fetch }) });
  while (!api.ready()) await new Promise(done => real.setTimeout(done, 50));
  recorder.show();
  let last = real.now(), owed = FRAME;
  for (;;) {
    await new Promise(real.frame);
    owed = Math.min(owed + real.now() - last, 6 * FRAME); // a stall never fast-forwards the game
    last = real.now();
    // A little early is on time: a screen's frames are never exactly 1/60 s.
    for (; owed >= FRAME - 3; owed -= FRAME) {
      const change = pads.look();
      if (change) recorder.pads(change);
      await frame();
      endFrame();
      recorder.look();
    }
  }
}

async function step(count, drawAll = false) {
  if (hooked()) { advance(count); return; }
  for (let i = 1; i <= count; i++) {
    skipping = !drawAll && !watchesPicture && i < count;
    try { await frame(); } finally { skipping = false; }
    pads.release();
    const drew = drawn.length > 0;
    motion?.look();
    endFrame();
    if (i === count && !drew) redraw();
  }
}

/** Moves a game with a hook. While it is watched, one step at a time, and only the last one is drawn. */
function advance(count) {
  if (pads.isPressed()) {
    advanceBy(1);
    pads.release();
    if (count === 1) return;
    count--;
  }
  advanceBy(count);
}
function advanceBy(count) {
  if (!motion) { window.game.step(count); endFrame(); return; }
  const outer = skipping;
  try {
    for (let i = 1; i <= count; i++) {
      skipping = !watchesPicture && (outer || i < count);
      window.game.step(1);
      endFrame();
      motion.look();
    }
  } finally { skipping = outer; }
}

