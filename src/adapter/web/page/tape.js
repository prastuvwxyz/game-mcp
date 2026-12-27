// Records what a person does, with the frame it came in, and plays it back in the same frames.
// Runs inside the function that page.js closes. Works because page.js owns the clock and the dice.

const TAPE = { version: 1, every: 60, values: 400, saves: 1_000_000, save: 10_000 };
const POINTER = ['pointerdown', 'pointermove', 'pointerup', 'pointercancel', 'gotpointercapture', 'lostpointercapture'];
const MOUSE = ['mousedown', 'mousemove', 'mouseup', 'click', 'dblclick', 'contextmenu', 'wheel'];
const TOUCH = ['touchstart', 'touchmove', 'touchend', 'touchcancel'];
const PAGE = ['focusin', 'input', 'change', 'blur', 'focus', 'visibilitychange', 'pointerlockchange', 'resize'];
/** These come from the browser's own clock, so the tape says when. */
const UNTIMED = ['transitionend', 'animationend', 'ended'];

/** `#id`, or the way down from the page: `html>1>0`. */
function spotOf(it) {
  if (it === window) return 'window';
  if (it === document || !it?.parentElement) return it === document.documentElement ? 'html' : 'document';
  if (it.id && document.getElementById(it.id) === it) return `#${it.id}`;
  return `${spotOf(it.parentElement)}>${[...it.parentElement.children].indexOf(it)}`;
}
function atSpot(spot) {
  if (spot === 'window') return window;
  if (spot === 'document') return document;
  const [first, ...way] = spot.split('>');
  return way.reduce((it, i) => it?.children[i], first === 'html' ? document.documentElement : document.getElementById(first.slice(1))) ?? null;
}

const pick = (from, names) => Object.fromEntries(names.filter(name => from[name]).map(name => [name, from[name]]));
const HELD = ['ctrlKey', 'shiftKey', 'altKey', 'metaKey'];
const AT = ['clientX', 'clientY', 'screenX', 'screenY', 'movementX', 'movementY', 'button', 'buttons', 'detail', ...HELD];
const FINGER = ['identifier', 'clientX', 'clientY', 'screenX', 'screenY', 'pageX', 'pageY', 'radiusX', 'radiusY', 'force'];

/** What has to be known to make this event again. */
function detailOf(event) {
  const { type } = event;
  if (type.startsWith('key')) return pick(event, ['key', 'code', 'location', 'repeat', 'keyCode', ...HELD]);
  if (POINTER.includes(type)) return pick(event, [...AT, 'pointerId', 'pointerType', 'isPrimary', 'pressure', 'width', 'height']);
  if (type === 'wheel') return pick(event, [...AT, 'deltaX', 'deltaY', 'deltaMode']);
  if (MOUSE.includes(type)) return pick(event, AT);
  if (TOUCH.includes(type)) {
    const list = touches => [...touches].map(touch => ({ ...pick(touch, FINGER), on: spotOf(touch.target) }));
    return { touches: list(event.touches), targetTouches: list(event.targetTouches), changedTouches: list(event.changedTouches) };
  }
  if (type === 'input' || type === 'change') return { value: event.target.value };
  if (type === 'visibilitychange') return { hidden: document.hidden };
  if (type === 'pointerlockchange') return { on: document.pointerLockElement && spotOf(document.pointerLockElement) };
  if (type === 'resize') return { width: innerWidth, height: innerHeight };
  if (type === 'transitionend') return pick(event, ['propertyName', 'elapsedTime']);
  if (type === 'animationend') return pick(event, ['animationName', 'elapsedTime']);
  return {};
}

const WRITTEN = 'input:not([type=checkbox],[type=radio],[type=file],[type=password]),select,textarea';

/** Does it once more. */
function again(type, spot, detail) {
  const target = atSpot(spot) ?? document.body, all = { bubbles: true, cancelable: true, composed: true, view: window, ...detail };
  if (type.startsWith('key')) return target.dispatchEvent(new KeyboardEvent(type, all));
  if (POINTER.includes(type)) return target.dispatchEvent(new PointerEvent(type, all));
  if (type === 'wheel') return target.dispatchEvent(new WheelEvent(type, all));
  if (MOUSE.includes(type)) return target.dispatchEvent(new (type === 'click' ? PointerEvent : MouseEvent)(type, all));
  if (TOUCH.includes(type)) {
    const list = touches => touches.map(({ on, ...touch }) => new Touch({ identifier: 0, ...touch, target: atSpot(on) ?? document.body }));
    return target.dispatchEvent(new TouchEvent(type, { ...all, touches: list(detail.touches), targetTouches: list(detail.targetTouches), changedTouches: list(detail.changedTouches) }));
  }
  if (type === 'focusin') return target.focus?.({ preventScroll: true });
  if (type === 'input' || type === 'change') {
    for (let it = Object.getPrototypeOf(target); it; it = Object.getPrototypeOf(it)) { // the browser's own setter: some libraries put theirs over it
      const set = Object.getOwnPropertyDescriptor(it, 'value')?.set;
      if (set) { set.call(target, detail.value); break; }
    }
    return target.dispatchEvent(type === 'input' ? new InputEvent(type, all) : new Event(type, all));
  }
  if (type === 'visibilitychange') {
    Object.defineProperty(document, 'hidden', { configurable: true, get: () => detail.hidden });
    Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => (detail.hidden ? 'hidden' : 'visible') });
  }
  if (type === 'pointerlockchange') Object.defineProperty(document, 'pointerLockElement', { configurable: true, get: () => detail.on && atSpot(detail.on) });
  if (type === 'transitionend') return target.dispatchEvent(new TransitionEvent(type, all));
  if (type === 'animationend') return target.dispatchEvent(new AnimationEvent(type, all));
  return target.dispatchEvent(new Event(type, { bubbles: type !== 'blur' && type !== 'focus' && type !== 'ended' }));
}

/** Every number, word and yes or no in it, by its path. */
function valuesOf(state) {
  const out = {}, open = new Set();
  let left = TAPE.values;
  (function add(value, path) {
    if (left <= 0) return;
    if (typeof value === 'number') { out[path] = Number.isFinite(value) ? Math.round(value * 1e4) / 1e4 : String(value); left--; return; }
    if (typeof value === 'string' || typeof value === 'boolean' || value === null) { out[path] = typeof value === 'string' ? value.slice(0, 80) : value; left--; return; }
    if (typeof value !== 'object' || open.has(value)) return;
    open.add(value);
    for (const [key, it] of Object.entries(value)) add(it, path ? `${path}.${key}` : key);
    open.delete(value);
  })(state, '');
  return out;
}

/** By its name, or because it looks like a signed login. Tapes are kept with the code, and secrets are not. */
const SECRET = /token|secret|passw|auth(?!ors?\b)|session|jwt|api.?key|credential|cookie/i;
/** One of these words anywhere in its name or in it, or a signed login. When in doubt it is a secret. */
const isSecret = (name, value) => SECRET.test(name) || SECRET.test(value) || /eyJ[\w-]+\.[\w-]+\./.test(value);

/** The part of the page that takes the keys, also inside closed components, which `closed` knows. */
function whoTypes(event, closed) {
  let it = event.composedPath()[0];
  for (let root; (root = closed.get(it) ?? it?.shadowRoot)?.activeElement;) it = root.activeElement;
  return it;
}

function addressNow() {
  const url = new URL(location.href);
  for (const [name, value] of [...url.searchParams]) if (isSecret(name, value)) url.searchParams.delete(name);
  return url.pathname + url.search + (isSecret('', url.hash) ? '' : url.hash);
}

/** `read` gives the values now, `played` the frames so far. */
function newRecorder({ seed, played, read, realTime }) {
  const closed = new WeakMap(), { attachShadow } = Element.prototype;
  Element.prototype.attachShadow = function (options) {
    const root = attachShadow.call(this, options);
    if (options?.mode === 'closed') closed.set(this, root);
    return root;
  };
  // A component whose closed root came with the page's HTML asks for it here.
  const { attachInternals } = HTMLElement.prototype;
  HTMLElement.prototype.attachInternals = function () {
    const internals = attachInternals.call(this);
    if (internals.shadowRoot) closed.set(this, internals.shadowRoot);
    return internals;
  };
  const leftOut = [], events = [], marks = [], checks = [], began = performance.now();
  const start = {
    path: addressNow(),
    seed, width: innerWidth, height: innerHeight, touch: navigator.maxTouchPoints > 0,
    saves: savesNow(),
  };
  let known = {}, due = TAPE.every, isOn = true, label = null, ours = null, buttons = [];

  function savesNow() {
    const saves = Object.entries({ ...localStorage }).filter(([key, value]) => {
      if (isSecret(key, value)) leftOut.push(key.slice(0, 40));
      return !leftOut.includes(key.slice(0, 40));
    });
    return JSON.stringify(saves).length > TAPE.saves ? [] : saves;
  }
  const note = event => {
    if (!isOn || !event.isTrusted || event.target === ours) return;
    const { type, target } = event;
    if (type.startsWith('key') && whoTypes(event, closed)?.type === 'password') return;
    if ((type === 'blur' || type === 'focus') && target !== window) return; // focusin tells that
    if ((type === 'input' || type === 'change') && !target.matches?.(WRITTEN)) return; // the click does that
    if (type === 'click' && target.labels && clicked && [...target.labels].includes(clicked)) return; // the click on its label does that
    if (type === 'click') { clicked = target.closest?.('label'); realTime(() => { clicked = null; }); }
    events.push([played(), type, spotOf(target), detailOf(event)]);
  };
  let clicked = null;
  for (const type of ['keydown', 'keyup', ...POINTER, ...MOUSE, ...TOUCH, ...PAGE, ...UNTIMED]) {
    addEventListener(type, event => {
      if (isOn && event.isTrusted && (event.code === 'F8' || event.code === 'F9')) {
        event.preventDefault();
        event.stopImmediatePropagation();
        if (type === 'keydown' && !event.repeat) (event.code === 'F8' ? mark : finish)();
        return;
      }
      note(event);
    }, { capture: true, passive: false });
  }

  // The game is told by our own event, in the frame that is on the tape.
  for (const type of ['gamepadconnected', 'gamepaddisconnected']) addEventListener(type, event => { if (event.isTrusted) event.stopImmediatePropagation(); }, true);

  const today = realTime.date(), name = new Date(today - new Date(today).getTimezoneOffset() * 60_000).toISOString().slice(0, 19).replace('T', '-').replaceAll(':', '');
  let sending = Promise.resolve();
  function save(isDone) {
    const body = JSON.stringify({ version: TAPE.version, title: document.title, ...start, frames: played(), marks, checks, events });
    sending = sending.catch(() => {}).then(() => realTime.fetch(`/__game-mcp/tape?name=${name}${isDone ? '&done' : ''}`, { method: 'POST', body })).then(async answer => {
      if (!answer.ok) throw new Error(await answer.text());
      return answer.text();
    });
    return sending;
  }
  function mark() { marks.push(played()); say(`bug ${marks.length} marked`); save(false).catch(problem); }
  function finish() {
    isOn = false;
    for (const it of buttons) it.remove();
    say('saving, and playing it once to see if it comes out the same');
    save(true).then(text => say(`${text}. ${leftOut.length ? `Not on the tape, as they may hold secrets: ${leftOut.join(', ')}. ` : ''}Reload the page to record again`), problem);
  }
  const problem = error => say(`NOT saved: ${error.message}`);
  const say = text => { if (label) label.textContent = text; };

  function show() {
    ours = document.createElement('div');
    ours.style.cssText = 'position:fixed;bottom:4px;left:50%;transform:translateX(-50%);z-index:2147483647;pointer-events:none';
    const inside = ours.attachShadow({ mode: 'closed' });
    inside.innerHTML = '<style>div{font:11px system-ui;color:#fff;background:#0009;border-radius:6px;padding:2px 6px;display:flex;gap:6px;align-items:center;max-width:94vw}b{color:#f55}button{pointer-events:auto;font:inherit;padding:1px 6px;white-space:nowrap}</style><div><b>●</b><span></span><button>F8 bug</button><button>F9 save</button></div>';
    label = inside.querySelector('span');
    const [bug, done] = inside.querySelectorAll('button');
    buttons = [inside.querySelector('b'), bug, done];
    for (const [button, run] of [[bug, mark], [done, finish]]) {
      button.tabIndex = -1;
      button.addEventListener('mousedown', event => event.preventDefault()); // the game keeps the keys
      button.addEventListener('click', () => { if (isOn) run(); });
    }
    document.documentElement.append(ours);
  }

  return {
    show,
    /** What the gamepads say from this frame on. */
    pads(list) { if (isOn) events.push([played(), 'gamepad', 'window', list]); },
    /** After every frame. */
    look() {
      const now = played();
      if (!isOn) return;
      if (now % 300 === 0) say(`${Math.round((performance.now() - began) / 1000)} s`);
      if (now % 600 === 0) save(false).catch(problem);
      // What came after this frame is already in the values, but is played back before the next one: compare then.
      if (now < due || events.at(-1)?.[0] === now) return;
      due = now + TAPE.every;
      const values = read(), changed = Object.entries(values).filter(([path, value]) => known[path] !== value), gone = Object.keys(known).filter(path => !(path in values));
      checks.push([now, Object.fromEntries(changed), gone]);
      known = values;
    },
  };
}

/** The other way round: gives the events back in their frames, and compares. */
function newPlayer(tape, { read, pads }) {
  let next = 0, check = 0, compared = 0, different = null;
  const known = {}, holds = new Map();
  localStorage.clear();
  for (const [key, value] of tape.saves) localStorage.setItem(key, value);
  // A made-up finger or mouse cannot be captured or lock the pointer; the tape already says what came of it.
  Element.prototype.setPointerCapture = function (id) { holds.set(id, this); };
  Element.prototype.releasePointerCapture = id => { holds.delete(id); };
  Element.prototype.hasPointerCapture = function (id) { return holds.get(id) === this; };
  Element.prototype.requestPointerLock = async () => {};
  document.exitPointerLock = () => {};
  for (const type of UNTIMED) addEventListener(type, event => { if (event.isTrusted) event.stopImmediatePropagation(); }, true);
  const say = value => (value === undefined ? 'nothing' : JSON.stringify(value));

  return {
    /** Before the frame that follows `played`. A new window size is not for the page to make. */
    act(played) {
      for (; next < tape.events.length && tape.events[next][0] <= played; next++) {
        const [, type, spot, detail] = tape.events[next];
        if (type === 'resize') continue;
        if (type === 'gamepad') { pads.set(detail); continue; }
        again(type, spot, detail);
        if (type === 'pointerup' || type === 'pointercancel') holds.delete(detail.pointerId);
      }
    },
    look(played) {
      const now = tape.checks[check];
      if (!now || now[0] !== played) return;
      check++;
      const [, changed, gone] = now, values = read();
      Object.assign(known, changed);
      for (const path of gone) delete known[path];
      if (different) return;
      compared += Object.keys(known).length;
      const wrong = [...new Set([...Object.keys(known), ...Object.keys(values)])].filter(path => {
        const [a, b] = [known[path], values[path]];
        return typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) > 1e-3 : a !== b;
      });
      if (wrong.length) different = `at step ${played} (${(played / 60).toFixed(1)} s): ${wrong.slice(0, 4).map(path => `${path} is ${say(values[path])}, on the tape ${say(known[path])}`).join('; ')}${wrong.length > 4 ? `; and ${wrong.length - 4} more` : ''}`;
    },
    result: () => ({ checks: check, compared, different }),
  };
}
