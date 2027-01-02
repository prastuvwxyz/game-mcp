// A whole small game from parts that play already: title, one part after the other, what each gives to the next, and the
// end; finger, keys, clock, another day each time, and the hook for game-mcp. `game-mcp ideas … --save my-game` writes a
// main.js that uses it. Guide: parts.
//
//   play({ title, intro, parts: [{ name, about, rules, make, gets, won, full }], ends });
//
// rules: a module with `step(it, input)` and `draw(it, pen)`. make(seed, much): a new one. won(it): what came out of it,
// and `full` is what a good player gets. gets: [what, share => number]: what the part before has made possible, with
// share from 0 to 1; the number comes to `make` as `much`, and the player reads it. ends: from the worst to the best.

const WIDE = 390, HIGH = 700, PAUSE = 30;                          // half a second in which the last tap does nothing

export function play({ title, intro, parts, ends, canvas = document.querySelector('canvas') }) {
  const params = new URLSearchParams(location.search), manual = params.has('manual');
  const pen = canvas.getContext('2d'), held = new Set(), pressed = new Set();
  let seed = Number(params.get('seed') ?? Date.now()), scene = 'title', at = 0, it = null, shares = [], much = 0, wait = 0, finger = null, lifted = false, isOld = false;
  // As many points as the screen has: nothing is blurred.
  const sharp = Math.min(3, window.devicePixelRatio || 1);
  canvas.width = WIDE * sharp; canvas.height = HIGH * sharp;

  const place = e => { const box = canvas.getBoundingClientRect(); return { x: (e.clientX - box.left) * WIDE / box.width, y: (e.clientY - box.top) * HIGH / box.height }; };
  const hold = (code, on) => { if (!on) held.delete(code); else if (!held.has(code)) { held.add(code); pressed.add(code); } };
  addEventListener('pointerdown', e => { finger = place(e); lifted = false; });
  addEventListener('pointermove', e => { if (finger) finger = place(e); });
  for (const name of ['pointerup', 'pointercancel']) addEventListener(name, () => { lifted = true; });
  addEventListener('keydown', e => { if (/^(Arrow|Space)/.test(e.code)) e.preventDefault(); if (!e.repeat) hold(e.code, true); });
  addEventListener('keyup', e => hold(e.code, false));
  addEventListener('blur', () => { held.clear(); lifted = true; });

  // A finger that is still down belongs to the page before: it does nothing here until it was lifted once.
  const go = name => { scene = name; wait = PAUSE; isOld = Boolean(finger); };
  /** What the part before has made possible. The first one gets the middle. */
  const ready = () => { const [, number] = parts[at].gets ?? []; much = number ? number(at ? shares[at - 1] : 0.5) : 0; go('before'); };
  const next = {
    title() { at = 0; shares = []; ready(); },
    before() { it = parts[at].make(seed + at, much); go('play'); },
    after() { at++; if (at < parts.length) ready(); else go('over'); },
    over() { seed += 101; go('title'); },                          // another day, not the same one again
  };

  function step() {
    if (wait) wait--;
    const touch = isOld ? null : finger;
    if (scene === 'play') {
      parts[at].rules.step(it, { finger: touch, held, pressed });
      if (it.over) { shares.push(Math.max(0, Math.min(1, parts[at].won(it) / parts[at].full))); go('after'); }
    } else if (!wait && (touch || pressed.has('Enter') || pressed.has('Space'))) next[scene]();
    pressed.clear();
    if (lifted) { finger = null; lifted = false; isOld = false; }                 // only now: a quick tap is over before a step has seen it
  }

  const text = (says, x, y, size = 18, colour = '#eee') => { pen.fillStyle = colour; pen.font = `${size}px sans-serif`; pen.textAlign = 'center'; pen.fillText(says, x, y); };
  /** Breaks a long text into lines. Gives where the next one goes. */
  function lines(says, y, size = 18, colour = '#eee') {
    pen.font = `${size}px sans-serif`;
    let line = '';
    for (const word of says.split(' ')) {
      if (line && pen.measureText(`${line} ${word}`).width > 330) { text(line, 195, y, size, colour); y += size * 1.4; line = word; } else line = line ? `${line} ${word}` : word;
    }
    text(line, 195, y, size, colour);
    return y + size * 1.4;
  }
  const bar = (share, y) => { pen.fillStyle = '#3a3f49'; pen.fillRect(95, y, 200, 12); pen.fillStyle = '#e0b64a'; pen.fillRect(95, y, 200 * share, 12); };
  const more = says => { if (!wait) text(says, 195, 620, 20, '#e0b64a'); };

  const pages = {
    title() { lines(intro, lines(title, 200, 32) + 30); more('Tap or Enter'); },
    before() {
      const { name, about, gets } = parts[at];
      const y = lines(about, lines(`${at + 1}. ${name}`, 200, 28) + 20);
      if (gets) lines(`${gets[0]}: ${much}`, y + 30, 22, '#e0b64a');
      more('Begin');
    },
    play() { parts[at].rules.draw(it, pen); },
    after() {
      const { name } = parts[at];
      text(name, 195, 230, 26); text(`${Math.round(parts[at].won(it))}`, 195, 300, 44); bar(shares[at], 330);
      more('Go on');
    },
    over() {
      const all = shares.reduce((sum, share) => sum + share, 0) / parts.length;
      const y = lines(ends[Math.min(ends.length - 1, Math.floor(all * ends.length))], 130, 24);
      parts.forEach((part, i) => { text(part.name, 195, y + 40 + i * 64); bar(shares[i], y + 52 + i * 64); });
      more('Another day');
    },
  };
  function draw() {
    pen.setTransform(sharp, 0, 0, sharp, 0, 0);
    pen.fillStyle = '#23262d'; pen.fillRect(0, 0, WIDE, HIGH);
    pages[scene]();
  }

  window.game = {
    get scene() { return scene === 'play' ? parts[at].name : scene; },
    get state() { return { part: at, much, shares, ...(scene === 'play' ? it : {}) }; },
    press(code) { pressed.add(code); }, hold,
    step(n = 1) { for (let i = 0; i < n; i++) step(); draw(); },
  };
  if (manual) { draw(); return; }
  let last = performance.now(), rest = 0;
  requestAnimationFrame(function loop(now) {
    rest += Math.min(0.1, (now - last) / 1000); last = now;
    for (; rest >= 1 / 60; rest -= 1 / 60) step();
    draw();
    requestAnimationFrame(loop);
  });
}
