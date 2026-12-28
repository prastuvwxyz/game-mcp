// What the outside may call, as `window.__gameMcp`.

/** Panels that slide or fade in by CSS do so in real time. A picture is taken when they are there. */
const panelsAtRest = () => Promise.race([
  Promise.allSettled(document.getAnimations().filter(it => it.playState === 'running' && Number.isFinite(it.effect?.getComputedTiming().endTime)).map(it => it.finished)),
  new Promise(done => real.setTimeout(done, 1000)),
]).then(() => null);

/** Waits, in real time, until the page has answered a new size. */
async function settle() {
  await new Promise(done => real.setTimeout(done, 150));
  if (!hooked() && !isTaped) await step(1);
}

/** Chrome says a wheel has turned or a finger has moved before the page knows. `expectInput` listens, `inputSeen` waits for it, but not for ever. */
let input = Promise.resolve();
const expectInput = kind => {
  input = new Promise(done => { addEventListener(kind, () => done(), { capture: true, once: true, passive: true }); real.setTimeout(done, 1000); });
};

const isReady = () => document.readyState === 'complete' && loading <= 0 && quiet > AT_REST;

const api = {
  expectInput, inputSeen: () => input, pad: (button, how) => (how === 'press' ? pads.press(button) : pads.hold(button, how === 'down')), stick: pads.stick, hooked, hasHook, tapeResult: () => player.result(), settle, clickPoint, canType, layout, hide, isOwn, monkeySees, advance, look, sheet, panelsAtRest, watchMotion, endMotion, judgeSteps, network, path, step, stepUnseen, inspect, set, measure, speed, redraw, brief, guess, careless, hasty, botKeys, botPlay, botStop, hudNow, hudWords, hudWithoutWords,
  /** A bot that forgot to `return` stands still, which looks like a game that does not work. */
  botNote: () => (botAnswer === 'none' ? 'the bot never returned anything, so no key was pressed: its code is the body of a function and must return the keys (guide: bot)' : null),
  keep: (simplifier, wanted, how) => keepOf({ simplifier, search, materials, nameOf, things: () => window.game?.things ?? {} }, wanted, how),
  ready: isReady, start: newStart({ now: real.now, later: real.setTimeout, round, isReady: () => isReady() || (hooked() && document.readyState === 'complete' && loading <= 0) }),
  parts: () => { try { return main(); } catch { return {}; } },
};
Object.defineProperty(window, '__gameMcp', { value: Object.freeze(api) });
if (tape) player = newPlayer(tape, { read: valuesNow, pads });
if (recording) record();

