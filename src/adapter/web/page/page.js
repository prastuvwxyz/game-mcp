// Runs in the page before the game does. Finds the three.js scene, reads and changes it, and, when
// `window.__gameMcpDrive` holds a seed, replaces the page's clock so that time moves only on step().
(() => {
  if (window.__gameMcp) return;
  const real = {
    now: performance.now.bind(performance),
    setTimeout: window.setTimeout.bind(window),
    frame: window.requestAnimationFrame.bind(window),
    date: Date.now,
    fetch: window.fetch?.bind(window),
  };
  const round = n => (Number.isFinite(n) ? Math.round(n * 1000) / 1000 : String(n));
  const xyz = v => `${round(v.x)},${round(v.y)},${round(v.z)}`;

  // ---- What is still loading. Scripts and styles are covered by document.readyState.
  let loading = 0, changed = real.now();
  /** Breaks since the last change. Not by the clock: a browser that is busy building the first picture is not at rest. */
  let quiet = 0;
  const BREAK = 20, AT_REST = 400 / BREAK;
  (function rest() { quiet++; real.setTimeout(rest, BREAK); })();
  const busy = by => { loading += by; changed = real.now(); quiet = 0; };
  const { fetch } = window;
  // ---- The network: counted for measure, and made slow or cut off for net:<ms> and net:offline.
  const traffic = { requests: 0, sockets: 0, sent: 0, received: 0, sent_bytes: 0, received_bytes: 0 };
  const net = { lag: 0, offline: false };
  const sockets = new Set();
  const weigh = data => (typeof data === 'string' ? data.length : data?.byteLength ?? data?.size ?? 0);
  const lagged = run => (net.lag ? real.setTimeout(run, net.lag) : run());
  if (fetch) {
    window.fetch = async (...args) => {
      busy(1);
      traffic.requests++;
      try {
        if (net.offline) throw new TypeError('Failed to fetch');
        if (net.lag) await new Promise(done => real.setTimeout(done, net.lag));
        return await fetch(...args);
      } finally { busy(-1); }
    };
  }
  const RealSocket = window.WebSocket;
  if (RealSocket) {
    const again = Symbol('delivered late');
    window.WebSocket = class WebSocket extends RealSocket {
      constructor(url, ...rest) {
        super(net.offline ? 'ws://127.0.0.1:1/' : url, ...rest); // nothing listens there, so it fails as it would offline
        sockets.add(this);
        traffic.sockets++;
        let last = 0; // keeps the order when the lag changes
        this.addEventListener('message', event => {
          if (event[again]) return;
          traffic.received++;
          traffic.received_bytes += weigh(event.data);
          const due = Math.max(last, real.now() + net.lag);
          if (due <= real.now()) return;
          last = due;
          event.stopImmediatePropagation();
          const late = new MessageEvent('message', { data: event.data, origin: event.origin });
          late[again] = true;
          real.setTimeout(() => this.dispatchEvent(late), due - real.now());
        });
        this.addEventListener('close', event => {
          sockets.delete(this);
          if (!event.isTrusted || !net.offline || event.code === 1006) return;
          event.stopImmediatePropagation();
          this.dispatchEvent(new CloseEvent('close', { code: 1006, wasClean: false })); // what a lost line looks like
        });
      }
      send(data) {
        traffic.sent++;
        traffic.sent_bytes += weigh(data);
        lagged(() => { if (this.readyState === RealSocket.OPEN) super.send(data); });
      }
    };
  }
  function network(lag, offline) {
    Object.assign(net, { lag, offline });
    if (offline) for (const socket of sockets) socket.close();
    dispatchEvent(new Event(offline ? 'offline' : 'online'));
  }
  const { send } = XMLHttpRequest.prototype;
  XMLHttpRequest.prototype.send = function (...args) {
    busy(1);
    traffic.requests++;
    this.addEventListener('loadend', () => busy(-1), { once: true });
    return send.apply(this, args);
  };
  const src = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src');
  Object.defineProperty(HTMLImageElement.prototype, 'src', {
    ...src,
    set(value) {
      let open = true;
      const done = () => { if (open) { open = false; busy(-1); } };
      busy(1);
      this.addEventListener('load', done, { once: true });
      this.addEventListener('error', done, { once: true });
      src.set.call(this, value);
    },
  });

  // ---- three.js announces every scene and renderer to its devtools. That is the way in.
  const scenes = new Set(), renderers = new Set();
  let views = [], drawn = [], skipping = false, cost = { calls: 0, triangles: 0, renders: 0 };
  const bus = (window.__THREE_DEVTOOLS__ ??= new EventTarget());
  bus.addEventListener('observe', ({ detail: it }) => {
    if (it?.isScene) scenes.add(it);
    else if (typeof it?.render === 'function' && it.domElement) watch(it);
  });

  /** `depth` of a drawing: 0 on its own, 1 and more inside another (WebGPURenderer: shadows, the passes of a RenderPipeline). */
  let depth = 0, replaying = false;
  /** What was drawn inside a scene the last time, for the times it is skipped. */
  const inner = new WeakMap(), since = new WeakMap();
  /** A RenderPipeline changes these around its drawing, because its last pass does their work. */
  const OUTPUT = ['toneMapping', 'outputColorSpace', 'dithering'];
  const outputOf = renderer => Object.fromEntries(OUTPUT.map(key => [key, renderer[key]]));

  /** WebGPURenderer draws passes once a frame, and its frames follow the screen. Several steps between two of those are frames too. */
  function newFrame(renderer, scene) {
    if (!renderer.isWebGPURenderer) return;
    const seen = since.get(renderer) ?? new Set();
    since.set(renderer, seen);
    if (seen.has(scene)) {
      seen.clear();
      if (renderer._animation?.updateFrame) renderer._animation.updateFrame();
      else (renderer._nodes ?? renderer.nodes)?.nodeFrame?.update();
    }
    seen.add(scene);
  }

  function watch(renderer) {
    if (renderers.has(renderer)) return;
    renderers.add(renderer);
    const { render } = renderer;
    renderer.render = function (scene, camera, ...rest) {
      if (replaying) return render.call(this, scene, camera, ...rest);
      const target = renderer.getRenderTarget?.() ?? null, begin = drawn.length;
      drawn.push({ renderer, scene, camera, render, target, depth, face: renderer.getActiveCubeFace?.() ?? 0, level: renderer.getActiveMipmapLevel?.() ?? 0, clear: renderer.autoClear, output: outputOf(renderer) });
      const isKnown = !renderer.isWebGPURenderer || inner.has(scene);
      if (skipping && !target && !depth && isKnown) {
        drawn.push(...inner.get(scene) ?? []);
        // The picture is thrown away anyway. Games read matrices after a render, so keep those right.
        for (const it of drawn.slice(begin)) {
          if (it.scene.matrixWorldAutoUpdate !== false) it.scene.updateMatrixWorld?.();
          if (!it.camera.parent) it.camera.updateMatrixWorld?.();
        }
        return undefined;
      }
      if (!depth) newFrame(renderer, scene);
      // WebGPURenderer adds up until the next frame of the screen; its `calls` is all renders since the start.
      const { drawCalls: calls, triangles } = renderer.info?.render ?? {};
      depth++;
      let result;
      try { result = render.call(this, scene, camera, ...rest); } finally { depth--; }
      const count = renderer.info?.render;
      cost.renders++;
      if (calls === undefined) {
        cost.calls += count?.calls ?? 0;
        cost.triangles += count?.triangles ?? 0;
      } else if (!depth) {
        cost.calls += count.drawCalls - calls;
        cost.triangles += count.triangles - triangles;
      }
      if (!depth) inner.set(scene, drawn.slice(begin + 1));
      return result;
    };
  }

  // ---- 2D engines. PixiJS announces itself as three.js does; Phaser is found when the page keeps its game in a global.
  let pixi = null;
  const told = window.__PIXI_APP_INIT__;
  window.__PIXI_APP_INIT__ = (app, ...rest) => { pixi = app; told?.(app, ...rest); };
  function flat() {
    pixi ??= window.__PIXI_APP__ ?? null;
    if (pixi?.stage) return { engine: 'PixiJS', roots: [pixi.stage], canvas: pixi.canvas ?? pixi.view, draw: () => pixi.render() };
    const phaser = [window.game, window.__PHASER_GAME__, window.phaserGame, window.Game].find(it => it?.scene?.getScenes && it.canvas);
    if (phaser) return { engine: 'Phaser', roots: phaser.scene.getScenes(true), canvas: phaser.canvas, draw: () => {} };
    return null;
  }
  const flatIds = new WeakMap();
  let flatCount = 0;
  const flatId = o => { if (!flatIds.has(o)) flatIds.set(o, ++flatCount); return flatIds.get(o); };
  const flatKids = o => o.sys?.displayList?.list ?? o.children?.list ?? (Array.isArray(o.children) ? o.children : Array.isArray(o.list) ? o.list : []);
  const flatName = o => o.name || o.label || o.sys?.settings?.key || o.texture?.key || '(no name)';
  const flatType = o => (o.sys?.settings && !o.type ? 'Scene' : typeof o.type === 'string' ? o.type : o.constructor?.name ?? 'Object');

  function flatLine(o, canvas) {
    const parts = [`#${flatId(o)}`, flatName(o), flatType(o)];
    if (typeof o.x === 'number') parts.push(`at ${round(o.x)},${round(o.y)}`);
    if (typeof o.text === 'string') parts.push(`"${o.text.slice(0, 60)}"`);
    const why = [];
    if (o.visible === false) why.push('visible is false');
    if (o.alpha === 0) why.push('its alpha is 0');
    if (o.scale?.x === 0 || o.scaleX === 0 || o.scaleY === 0) why.push('its scale is 0');
    if (typeof o.x === 'number' && !(Number.isFinite(o.x) && Number.isFinite(o.y))) why.push('its position is NaN or Infinity');
    const box = !why.length && typeof o.getBounds === 'function' ? o.getBounds() : null;
    if (box && box.width > 0) {
      // Phaser's box is in the world; its camera moves the world on the screen.
      const camera = o.scene?.cameras?.main, zoom = camera?.zoom ?? 1;
      const x = (box.x - (camera?.scrollX ?? 0) * (o.scrollFactorX ?? 1)) * zoom, y = (box.y - (camera?.scrollY ?? 0) * (o.scrollFactorY ?? 1)) * zoom;
      const width = pixi?.screen?.width ?? canvas.width, height = pixi?.screen?.height ?? canvas.height;
      if (x > width || y > height || x + box.width * zoom < 0 || y + box.height * zoom < 0) why.push('it is outside the view');
      else parts.push(`box ${Math.round(x)},${Math.round(y)} ${Math.round(box.width * zoom)}x${Math.round(box.height * zoom)}`);
    }
    if (why.length) parts.push(`NOT SEEN: ${why.join('; ')}`);
    return parts.join(' ');
  }

  function flatAll(roots) {
    const all = [];
    (function add(list) { for (const o of list) { all.push(o); add(flatKids(o)); } })(roots);
    return all;
  }

  function flatSearch(text) {
    const wanted = text.toLowerCase();
    const found = flatAll(flat().roots).filter(o => (text.startsWith('#') ? text === `#${flatId(o)}` : [flatName(o), flatType(o)].some(it => String(it).toLowerCase().includes(wanted))));
    const exact = found.filter(o => flatName(o) === text);
    return exact.length ? exact : found;
  }

  function flatInspect(find, depth, limit) {
    const { engine, roots, canvas } = flat();
    if (find) {
      const found = flatSearch(find);
      if (found.length !== 1) return [found.length ? `${found.length} match` : `nothing matches ${find}`, ...found.slice(0, limit).map(o => flatLine(o, canvas))].join('\n');
      const [o] = found, plain = {};
      for (const key of ['x', 'y', 'rotation', 'scale', 'scaleX', 'scaleY', 'alpha', 'visible', 'tint', 'depth', 'zIndex', 'anchor', 'originX', 'originY', 'width', 'height', 'blendMode', 'text']) if (o[key] !== undefined) plain[key] = brief(o[key], 1);
      if (o.body?.velocity) plain.body = { velocity: [round(o.body.velocity.x), round(o.body.velocity.y)], enabled: o.body.enable ?? null };
      return `${flatLine(o, canvas)}\n${JSON.stringify(plain)}\nchildren: ${flatKids(o).slice(0, 20).map(c => `#${flatId(c)} ${flatName(c)}`).join(', ') || 'none'}`;
    }
    const out = [`${engine}, ${flatAll(roots).length} objects, canvas ${canvas.width}x${canvas.height}`];
    let left = limit;
    (function walk(list, level) {
      const kinds = new Map();
      for (const o of list) { const key = `${flatName(o)} ${flatType(o)}`; kinds.set(key, [...(kinds.get(key) ?? []), o]); }
      for (const [key, same] of kinds) {
        const shown = same.length > 3 ? same.slice(0, 2) : same;
        for (const o of shown) {
          if (left-- <= 0) return;
          out.push('  '.repeat(level) + flatLine(o, canvas));
          if (level < depth) walk(flatKids(o), level + 1);
          else if (flatKids(o).length) out.push(`${'  '.repeat(level + 1)}... ${flatKids(o).length} children`);
        }
        if (same.length > shown.length && left > 0) out.push(`${'  '.repeat(level)}... ${same.length - shown.length} more ${key}`);
      }
    })(roots, 0);
    if (left < 0) out.push(`... stopped at ${limit} objects; give a name to find`);
    return out.join('\n');
  }

  const hasThree = () => scenes.size > 0 || views.length > 0 || drawn.length > 0;
  const isFlat = () => !hasThree() && flat() !== null;

  const size = object => { let n = 0; object.traverse(() => n++); return n; };

  /** The scene with the most in it: a HUD or a post-processing quad is drawn as a scene too. */
  function main() {
    const seen = drawn.length ? drawn : views;
    const best = seen.filter(v => v.scene?.traverse).sort((a, b) => size(b.scene) - size(a.scene) || Boolean(a.target) - Boolean(b.target) || a.depth - b.depth || seen.indexOf(b) - seen.indexOf(a))[0];
    if (best) return best;
    const scene = [...scenes].sort((a, b) => size(b) - size(a))[0];
    if (!scene) throw new Error('no scene found; inspect and set need three.js r118 or later, PixiJS 7.3 or later, or a Phaser game kept in window.game');
    let camera = null;
    scene.traverse(o => { if (o.isCamera) camera ??= o; });
    return { renderer: [...renderers][0], scene, camera };
  }

  /** Before the first step a page may have drawn several times: keep only the last picture. */
  function settleFrame() {
    if (!drawn.length || !hasThree()) return;
    const { scene } = main();
    let from = drawn.findLastIndex(v => v.scene === scene);
    while (drawn[from]?.depth) from--;
    views = drawn.slice(from);
    drawn = [];
  }

  function redraw() {
    settleFrame();
    if (isFlat()) { flat().draw(); return; }
    // All of it, in order: with post-processing the scene is drawn into a texture first, and only the last pass is on the screen.
    const begun = new Set();
    for (const { renderer, scene, camera, render, target, depth: within, face, level, clear, output } of views) {
      if (within) continue; // the drawing around it does it again
      const before = [renderer.getRenderTarget?.(), renderer.getActiveCubeFace?.(), renderer.getActiveMipmapLevel?.()], auto = renderer.autoClear, now = outputOf(renderer), isPipeline = renderer.isWebGPURenderer && size(scene) === 1;
      renderer.setRenderTarget?.(target, face, level);
      // A game that clears by itself did so before its first pass on a target; without it the old picture shines through.
      if (!clear && !begun.has(target)) renderer.clear?.();
      begun.add(target);
      renderer.autoClear = clear;
      if (isPipeline) Object.assign(renderer, output);
      newFrame(renderer, scene);
      replaying = true;
      try { render.call(renderer, scene, camera); } finally { replaying = false; if (isPipeline) Object.assign(renderer, now); }
      renderer.autoClear = auto;
      renderer.setRenderTarget?.(...before);
    }
  }

  /** Remembers what this frame drew, for a frame that draws nothing. Several pictures begin alike: only the last one counts. */
  function endFrame() {
    const [first] = drawn;
    if (first) views = drawn.slice(drawn.findLastIndex(v => !v.depth && v.scene === first.scene && v.camera === first.camera && v.target === first.target));
    drawn = [];
  }

  // ---- The clock, only for a game without window.game
  const seed = window.__gameMcpDrive;
  const FRAME = 1000 / 60;
  let now = 0, order = 0;
  const frames = new Map(), timers = new Map();
  /** Set while a person is recorded or played back: then nothing may depend on real time. */
  const recording = Boolean(window.__gameMcpRecord) && window === window.top, tape = window.__gameMcpTape, isTaped = recording || Boolean(tape);
  delete window.__gameMcpTape; // it holds saves; nothing else in the page needs it
  let played = 0, player = null;
  if (seed !== undefined) {
    const start = Date.UTC(2026, 0, 1), RealDate = Date;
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
  const hooked = () => !isTaped && hasHook();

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

  // ---- What moves, for motion.js
  let motion = null, watchesPicture = false;
  const sizes = new WeakMap(), stem = name => name.replace(/[-_ .:#]*\d+$/, '');

  /** How large it is with all its parts, and whether it is more than a flat sign. Measured once. */
  function sizeOf(root) {
    if (sizes.has(root)) return sizes.get(root);
    let all = null;
    root.traverse(o => {
      if (!o.geometry || o.isInstancedMesh || !o.visible) return;
      if (!o.geometry.boundingBox) o.geometry.computeBoundingBox?.();
      const box = o.geometry.boundingBox?.clone().applyMatrix4(o.matrixWorld);
      if (box && Number.isFinite(box.min.x)) all = all ? all.union(box) : box;
    });
    const sides = all ? ['x', 'y', 'z'].map(k => all.max[k] - all.min[k]) : [0, 0, 0], size = Math.max(...sides);
    const it = { size, high: sides[1], wide: Math.min(sides[0], sides[2]), solid: size > 0 && Math.min(...sides) > size * 0.1 };
    sizes.set(root, it);
    return it;
  }

  /** The feet of what holds a skeleton, by the names of its bones: LeftFoot, foot_l, DEF-foot.R. Helpers for posing are no feet. */
  const feet = new WeakMap(), spot = o => { const e = o.matrixWorld.elements; return { x: e[12], y: e[13], z: e[14] }; };
  function feetOf(root) {
    if (root.isBone || !root.children.some(c => c.isBone)) return undefined;
    if (!feet.has(root)) {
      const all = [];
      root.traverse(o => { if (o.isBone && /foot|ankle/i.test(o.name) && !/ik|pole|ctrl|control|target|end$/i.test(o.name)) all.push(o); });
      feet.set(root, all.length >= 2 ? all.filter(o => !all.includes(o.parent)) : null);
    }
    return feet.get(root)?.map(spot);
  }

  function threeThings() {
    const out = [], { scene } = main();
    (function add(o, parent) {
      const e = o.matrixWorld.elements;
      if (!o.visible || Math.abs(e[0]) + Math.abs(e[1]) + Math.abs(e[2]) < 1e-4) return;
      if (o !== scene && !o.isLight && !o.isCamera) out.push({ key: o.id, parent, name: `#${o.id} ${nameOf(o)}`, kind: o.name ? stem(o.name) : alike(o), ...sizeOf(o), x: e[12], y: e[13], z: e[14], turn: [o.quaternion.x, o.quaternion.y, o.quaternion.z, o.quaternion.w], feet: feetOf(o) });
      for (const child of o.children) add(child, o.id);
    })(scene);
    return out;
  }

  function flatThings() {
    const out = [];
    (function add(list, parent) {
      for (const o of list) {
        if (o.visible === false || o.alpha === 0) continue;
        const at = o.getGlobalPosition?.() ?? o, size = Math.max(Math.abs(o.width ?? o.displayWidth ?? 0), Math.abs(o.height ?? o.displayHeight ?? 0));
        const moves = Number.isFinite(at?.x) && Number.isFinite(at?.y), key = flatId(o);
        // Down is positive here, so a fall is not judged.
        if (moves) out.push({ key, parent, name: `#${key} ${flatName(o)}`, kind: stem(flatName(o)), size, wide: Math.min(Math.abs(o.width ?? o.displayWidth ?? 0), Math.abs(o.height ?? o.displayHeight ?? 0)), solid: size > 0, x: at.x, y: 0, z: at.y });
        add(flatKids(o), moves ? key : parent);
      }
    })(flat().roots);
    return out;
  }

  /** What the hook tells: everything in the state with an x and a y or z. For a bare canvas and for instances. */
  function stateThings(state = window.game?.state) {
    const out = [], known = new Set();
    (function add(value, path, kind) {
      if (!value || typeof value !== 'object' || known.has(value) || out.length > 2000) return;
      known.add(value);
      if (path && Number.isFinite(value.x) && (Number.isFinite(value.y) || Number.isFinite(value.z))) {
        const size = 2 * (value.r ?? value.radius ?? 0) || Math.max(value.w ?? value.width ?? 0, value.h ?? value.height ?? 0) || 1;
        out.push({ key: path, name: path, kind, size, wide: size, solid: true, x: value.x, y: value.z === undefined ? 0 : value.y ?? 0, z: value.z ?? value.y });
        return;
      }
      for (const [key, it] of Object.entries(value)) add(it, `${path}${path && '.'}${Array.isArray(value) && it?.id !== undefined ? `#${it.id}` : key}`, Array.isArray(value) ? path : key);
    })(state, '', '');
    return out;
  }

  const see = document.createElement('canvas');
  function smallPicture(wide, high) {
    const canvas = views.at(-1)?.renderer?.domElement ?? flat()?.canvas ?? [...document.querySelectorAll('canvas')].sort((a, b) => b.width * b.height - a.width * a.height)[0];
    if (!canvas?.width) return null;
    see.width = wide; see.height = high;
    const paint = see.getContext('2d', { willReadFrequently: true });
    paint.imageSmoothingQuality = 'high';
    paint.drawImage(canvas, 0, 0, wide, high);
    return paint.getImageData(0, 0, wide, high).data;
  }

  /** Leaves out what has one of these names, with all its parts. An owner comes before its parts. */
  function without(things, except) {
    const out = new Set(), names = except.map(name => name.toLowerCase());
    return things.filter(it => {
      const isOut = out.has(it.parent) || names.some(name => it.name.toLowerCase().includes(name));
      if (isOut) out.add(it.key);
      return !isOut;
    });
  }

  /** What another engine wrote down, step by step: `{ floor, full, steps: [{ frame, things, state }] }`. */
  function judgeSteps({ floor, full, steps }, except) {
    // A game that draws once a frame leaves its things where they were while many steps are played in one frame,
    // and then they jump. Only things that move within a frame are where the rules have them; else its state is asked.
    const placeOf = step => new Map(step.things.map(({ key, x, y, z }) => [key, `${x},${y},${z}`]));
    const isMoving = steps.some((step, i) => {
      if (step.state === null) return true; // one step is one frame
      if (!i || steps[i - 1].frame !== step.frame) return false;
      const before = placeOf(steps[i - 1]);
      return [...placeOf(step)].some(([key, at]) => before.has(key) && before.get(key) !== at);
    });
    const all = isMoving ? it => it.things.map(one => ({ ...one, parent: one.parent ?? undefined })) : it => stateThings(it.state);
    let now;
    const watched = newMotion(() => without(all(now), except), null);
    for (now of steps) watched.look();
    const found = watched.end(isMoving ? floor : null);
    return sayMotion({ ...found, full: found.full || full }, []);
  }

  /** `picture` also draws every step and looks for a flash in it. `except`: names that may jump, as an arrow that shows the way. */
  function watchMotion(picture, except) {
    const all = hasThree() ? threeThings : isFlat() ? flatThings : stateThings;
    if (all === stateThings && !hasHook()) throw new Error('nothing to watch: the game shows no objects; add a window.game hook with a state (guide: hook)');
    watchesPicture = picture;
    motion = newMotion(() => without(all(), except), picture ? smallPicture : null);
  }

  const find = name => {
    const all = [], low = name.toLowerCase();
    main().scene.traverse(o => all.push(o));
    return all.find(o => `#${o.id}` === name) ?? all.find(o => o.name.toLowerCase() === low) ?? all.find(o => o.name.toLowerCase().includes(low));
  };

  /** Pictures of every thing alone, or of the one that is `wanted`. */
  function sheet(wanted) {
    redraw(); // also finds out what draws the scene
    if (!hasThree() || !views.length) throw new Error('sheet shows the things of a three.js scene that has been drawn; for other games take a shot');
    replaying = true;
    try {
      return sheetOf({ main, view: () => views.find(v => v.scene === main().scene) ?? views[0], redraw: () => { replaying = false; redraw(); }, find, trianglesOf, nameOf, stem, round, things: () => window.game?.things ?? {} }, wanted);
    } finally { replaying = false; }
  }

  /** `hero`: a name or #id of what must stand out, or nothing. `except`: kinds of findings that are meant so. */
  function look(hero, except) {
    return lookAt({ main, redraw, hasPipeline: () => views.some(v => !v.depth && v.output.toneMapping !== v.renderer.toneMapping), read: smallPicture, place, find, ground, textures, materials, nameOf, trianglesOf, isThree: hasThree }, hero, except);
  }

  function endMotion() {
    if (!motion) return null;
    const watched = motion;
    motion = null; watchesPicture = false;
    let floor = null;
    if (hasThree()) main().scene.traverse(o => { if (o.isMesh && !o.isInstancedMesh && o.visible && sizeOf(o).size > 5) floor = Math.min(floor ?? Infinity, (o.geometry.boundingBox ?? (o.geometry.computeBoundingBox(), o.geometry.boundingBox)).clone().applyMatrix4(o.matrixWorld).min.y); });
    const crowds = [];
    if (hasThree()) main().scene.traverse(o => { if (o.isInstancedMesh && o.visible && o.instanceMatrix.version > 1) crowds.push(nameOf(o)); });
    return sayMotion(watched.end(floor), crowds);
  }

  function sayMotion({ steps, full, actors, elsewhere, findings, flashes }, crowds) {
    if (flashes.length) {
      const [{ step, part, x, y }] = flashes, far = n => `${Math.round(n * 100)} %`;
      findings.push(`step ${step} (${(step / 60).toFixed(2)} s): ${far(part)} of the picture flashes for one step, around ${far(x)} from the left and ${far(y)} from the top${flashes.length > 1 ? ` (and ${flashes.length - 1} more)` : ''}`);
    }
    if (steps && !actors) findings.push(`nothing moved in ${steps} steps, so nothing was checked`);
    if (!steps) findings.push('no step was played, so nothing was checked');
    return {
      findings,
      watched: `${actors} things that moved, ${steps} steps${elsewhere.length ? `; put somewhere else at once, right only for a new start: ${elsewhere.slice(0, 3).join(', ')}${elsewhere.length > 3 ? ` and ${elsewhere.length - 3} more` : ''}` : ''}${full ? '; too much moved to keep it all, watch for a shorter time' : ''}${crowds.length ? `; not the instances in ${crowds.slice(0, 5).join(', ')}` : ''}`,
    };
  }

  /** Steps nobody looks at: without a graphics card, drawing takes most of the time. `redraw` before looking. */
  async function stepUnseen(count) {
    skipping = hooked();
    try { await step(count); } finally { skipping = false; }
  }

  // ---- Reading
  const nameOf = o => o.name || '(no name)';
  const materials = o => [o.material ?? []].flat();

  function typeOf(o) {
    for (const kind of ['InstancedMesh', 'SkinnedMesh', 'BatchedMesh', 'Sprite', 'LineSegments', 'Line', 'Points']) {
      if (o[`is${kind}`]) return kind;
    }
    return o.type || 'Object3D';
  }

  function trianglesOf(o) {
    if (!o.geometry || !(o.isMesh || o.isSprite)) return 0;
    const g = o.geometry;
    return Math.floor((g.index?.count ?? g.attributes?.position?.count ?? 0) / 3) * (o.isInstancedMesh ? o.count : 1);
  }

  function paint(o) {
    return materials(o).map(m => `${m.name || m.type}${m.color?.isColor ? ` #${m.color.getHexString()}` : ''}`).join(' + ');
  }

  /** The object's box: its size in the world, and where it lands on the screen. */
  function place(o, camera) {
    if (!o.geometry) return null;
    const holder = o.isInstancedMesh || o.isSkinnedMesh ? o : o.geometry;
    if (o.isInstancedMesh || !holder.boundingBox) holder.computeBoundingBox?.();
    const box = holder.boundingBox;
    if (!box || box.isEmpty()) return null;
    const world = box.clone().applyMatrix4(o.matrixWorld);
    const result = { size: world.max.clone().sub(world.min) };
    if (!camera) return result;
    camera.updateMatrixWorld();
    // To its nearest part: a tile of ground or a merged model often has its own 0 far away.
    result.away = world.distanceToPoint(camera.getWorldPosition(camera.position.clone()));
    const m = camera.matrixWorld.clone().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse).multiply(o.matrixWorld).elements;
    const corners = [];
    for (const x of [box.min.x, box.max.x]) for (const y of [box.min.y, box.max.y]) for (const z of [box.min.z, box.max.z]) {
      const row = i => m[i] * x + m[i + 4] * y + m[i + 8] * z + m[i + 12];
      corners.push({ x: row(0), y: row(1), z: row(2), w: row(3) });
    }
    const all = test => corners.every(test);
    result.outside = all(c => c.x > c.w) ? 'right of the view' : all(c => c.x < -c.w) ? 'left of the view'
      : all(c => c.y > c.w) ? 'above the view' : all(c => c.y < -c.w) ? 'below the view'
      : all(c => c.z < -c.w || c.w <= 0) ? 'behind the camera, or closer than its near plane'
      : all(c => c.z > c.w) ? 'farther than the camera sees' : null;
    if (!result.outside && all(c => c.w > 0)) {
      const canvas = main().renderer.domElement.getBoundingClientRect();
      const px = corners.map(c => canvas.left + (c.x / c.w + 1) / 2 * canvas.width);
      const py = corners.map(c => canvas.top + (1 - c.y / c.w) / 2 * canvas.height);
      const [left, right] = [Math.min(...px), Math.max(...px)], [top, bottom] = [Math.min(...py), Math.max(...py)];
      result.screen = { x: Math.round((left + right) / 2), y: Math.round((top + bottom) / 2), w: Math.round(right - left), h: Math.round(bottom - top) };
    }
    return result;
  }

  /** Every reason this object cannot be seen. */
  function unseen(o, camera, where = place(o, camera)) {
    const why = [];
    if (!o.matrixWorld.elements.every(Number.isFinite)) return ['its position, rotation or scale is NaN or Infinity'];
    for (let up = o; up; up = up.parent) {
      if (!up.visible) { why.push(up === o ? 'visible is false' : `its parent ${nameOf(up)} has visible false`); break; }
    }
    if (o.scale.x === 0 || o.scale.y === 0 || o.scale.z === 0) why.push('its scale is 0');
    const m = materials(o);
    if (m.length && m.every(it => it.visible === false)) why.push('its material has visible false');
    if (m.length && m.every(it => it.transparent && it.opacity === 0)) why.push('its opacity is 0');
    if (camera && o.layers && !o.layers.test(camera.layers)) why.push('the camera does not show its layer');
    if (o.isInstancedMesh && o.count === 0) why.push('it has 0 instances');
    if (where?.outside) why.push(`it is ${where.outside}`);
    if (where?.screen && where.screen.w < 1 && where.screen.h < 1) why.push('it is smaller than a pixel');
    return why;
  }

  function line(o, camera) {
    const parts = [`#${o.id}`, nameOf(o), typeOf(o), `at ${xyz(o.position)}`];
    if (o.isInstancedMesh) parts.push(`${o.count} instances`);
    if (o.isLight) parts.push(`intensity ${round(o.intensity)}`);
    if (o.geometry) {
      parts.push(paint(o));
      const where = place(o, camera), why = unseen(o, camera, where);
      if (why.length) parts.push(`NOT SEEN: ${why.join('; ')}`);
      else if (where?.screen) parts.push(`screen ${where.screen.x},${where.screen.y} ${where.screen.w}x${where.screen.h}`);
    } else if (!o.visible) parts.push('NOT SEEN: visible is false');
    return parts.join(' ');
  }

  const alike = o => [o.name, typeOf(o), o.geometry?.uuid, paint(o), o.children.length].join();

  const TONES = ['none', 'Linear', 'Reinhard', 'Cineon', 'ACESFilmic', 'Custom', 'AgX', 'Neutral'];
  /** What lies over the whole picture: sky, fog, reflections, tone mapping, post-processing. */
  function air(scene, renderer) {
    const { fog, background, environment } = scene, passes = views.filter(v => v.scene !== scene && size(v.scene) <= 3).length;
    return [
      `background ${background ? JSON.stringify(brief(background)) : 'none'}`,
      `fog ${!fog ? 'none' : fog.isFogExp2 ? `${brief(fog.color)} density ${fog.density}` : `${brief(fog.color)} from ${fog.near} to ${fog.far}`}`,
      `environment ${environment ? 'yes' : 'none'}`,
      `tone mapping ${TONES[renderer?.toneMapping] ?? 'none'} at exposure ${round(renderer?.toneMappingExposure ?? 1)}`,
      ...(passes ? [`post-processing ${passes} passes`] : []),
    ].join(', ');
  }

  /** Textures, fog, particles and passes that make a picture wrong or slow. */
  function appearance(renders) {
    const { scene, camera } = main(), out = [], { fog, background } = scene, told = new Set();
    let seen = 0, hidden = 0, drops = 0;
    scene.traverse(o => {
      for (let up = o; up; up = up.parent) if (!up.visible) return;
      if (o.isPoints) drops += o.geometry.attributes.position?.count ?? 0;
      else if (o.isLineSegments) drops += (o.geometry.attributes.position?.count ?? 0) / 2;
      for (const m of materials(o)) {
        for (const kind of ['map', 'emissiveMap']) if (m[kind]?.isTexture && m[kind].colorSpace === '' && !m[kind].isRenderTargetTexture && !m[kind].isDataTexture) told.add(`${nameOf(o)}: its ${kind} is a picture of colours without a color space, so it looks pale; set texture.colorSpace = THREE.SRGBColorSpace`);
        for (const kind of ['normalMap', 'roughnessMap', 'metalnessMap', 'aoMap']) if (m[kind]?.colorSpace === 'srgb') told.add(`${nameOf(o)}: its ${kind} holds numbers, not colours, so the light on it is wrong; set texture.colorSpace = THREE.NoColorSpace`);
      }
      const where = fog && camera && o.isMesh && !o.isInstancedMesh && materials(o).some(m => m.fog !== false) ? place(o, camera) : null;
      if (where && !where.outside) {
        const far = where.away;
        const thick = fog.isFogExp2 ? 1 - Math.exp(-((fog.density * far) ** 2)) : (far - fog.near) / (fog.far - fog.near);
        seen++;
        if (thick > 0.95) hidden++;
      }
    });
    out.push(...[...told].slice(0, 5));
    if (seen >= 4 && hidden / seen > 0.6) out.push(`fog hides ${hidden} of the ${seen} objects in view: move it farther away, or make it thinner`);
    if (fog && background?.isColor && background.getHex() !== fog.color.getHex()) out.push(`the fog is ${brief(fog.color)} and the background ${brief(background)}: far things end in a visible edge; use one colour`);
    if (drops > 50000) out.push(`${Math.round(drops)} particles: 2,000 to 10,000 around the camera look the same`);
    if (renders > 10) out.push(`${renders} render passes a frame: each pass costs the whole screen again; join effects in one pass, blur at a quarter of the size`);
    return out;
  }

  function tree(depth, limit) {
    settleFrame();
    const { scene, camera, renderer } = main(), out = [];
    scene.updateMatrixWorld();
    out.push(`${size(scene)} objects, camera ${camera ? `${nameOf(camera)} ${typeOf(camera)} at ${xyz(camera.position)}` : 'unknown'}, canvas ${renderer?.domElement.width}x${renderer?.domElement.height}`, `look: ${air(scene, renderer)}`);
    let left = limit;
    (function walk(o, level) {
      if (left-- <= 0) return;
      out.push('  '.repeat(level) + line(o, camera));
      if (level >= depth && o.children.length) { out.push(`${'  '.repeat(level + 1)}... ${size(o) - 1} below`); return; }
      const kinds = new Map();
      for (const child of o.children) kinds.set(alike(child), [...(kinds.get(alike(child)) ?? []), child]);
      for (const same of kinds.values()) {
        // Twenty bullets say no more than two.
        const shown = same.length > 3 ? same.slice(0, 2) : same;
        for (const child of shown) walk(child, level + 1);
        if (same.length > shown.length && left > 0) out.push(`${'  '.repeat(level + 1)}... ${same.length - shown.length} more ${nameOf(same[0])} ${typeOf(same[0])}`);
      }
    })(scene, 0);
    if (left < 0) out.push(`... stopped at ${limit} objects; give a name to find`);
    return out.join('\n');
  }

  function search(text) {
    const { scene } = main(), found = [];
    scene.updateMatrixWorld();
    const wanted = text.toLowerCase();
    scene.traverse(o => {
      if (text === `#${o.id}` || (!text.startsWith('#') && [o.name, typeOf(o)].some(it => it.toLowerCase().includes(wanted)))) found.push(o);
    });
    const exact = found.filter(o => o.name === text);
    return exact.length ? exact : found;
  }

  /** A value short enough to read. */
  function brief(value, depth = 2) {
    if (value === null || ['boolean', 'string', 'undefined'].includes(typeof value)) return value ?? null;
    if (typeof value === 'number') return round(value);
    if (typeof value === 'function') return `[function ${value.name}]`;
    if (typeof value !== 'object') return String(value);
    if (value.isColor) return `#${value.getHexString()}`;
    if (value.isObject3D) return `[${typeOf(value)} #${value.id} ${nameOf(value)}]`;
    if (value.isTexture) return `[Texture ${value.name || value.type} ${value.image?.width}x${value.image?.height} ${value.colorSpace || 'no color space'}]`;
    if (typeof value.toArray === 'function') return value.toArray().map(it => (typeof it === 'number' ? round(it) : it));
    if (value._x !== undefined && value._y !== undefined) return [round(value.x), round(value.y)];
    if (depth === 0) return Array.isArray(value) ? `[${value.length} items]` : '[object]';
    if (Array.isArray(value) || ArrayBuffer.isView(value)) return [...value].slice(0, 20).map(it => brief(it, depth - 1));
    if (value instanceof Map || value instanceof Set) return brief([...value], depth);
    return Object.fromEntries(Object.entries(value).slice(0, 40).map(([key, it]) => [key, brief(it, depth - 1)]));
  }

  /** How far the bottom of an object is from what is right below its middle: is it floating, or sunk in the terrain? */
  function ground(o) {
    let where = null; // around all its parts, for a figure made of many
    o.traverse(m => {
      if (!m.isMesh || m.isInstancedMesh || !m.visible || !m.geometry?.attributes?.position) return;
      if (!m.geometry.boundingBox) m.geometry.computeBoundingBox();
      const box = m.geometry.boundingBox.clone().applyMatrix4(m.matrixWorld);
      where = where?.union(box) ?? box;
    });
    if (!where) return null;
    const x = (where.min.x + where.max.x) / 2, z = (where.min.z + where.max.z) / 2, top = where.max.y;
    const own = new Set();
    for (let up = o; up.parent; up = up.parent) if (!up.parent.parent) up.traverse(it => own.add(it));
    let best = null;
    main().scene.traverse(m => {
      const p = m.geometry?.attributes?.position;
      if (!m.isMesh || m.isInstancedMesh || !m.visible || own.has(m) || !p) return;
      const box = (m.geometry.boundingBox ?? (m.geometry.computeBoundingBox(), m.geometry.boundingBox)).clone().applyMatrix4(m.matrixWorld);
      if (x < box.min.x || x > box.max.x || z < box.min.z || z > box.max.z || box.min.y > top) return;
      const e = m.matrixWorld.elements, index = m.geometry.index, count = index?.count ?? p.count;
      const corner = i => {
        const v = index ? index.getX(i) : i, a = p.getX(v), b = p.getY(v), c = p.getZ(v);
        return [e[0] * a + e[4] * b + e[8] * c + e[12], e[1] * a + e[5] * b + e[9] * c + e[13], e[2] * a + e[6] * b + e[10] * c + e[14]];
      };
      for (let i = 0; i + 2 < count; i += 3) {
        const [a, b, c] = [corner(i), corner(i + 1), corner(i + 2)];
        const area = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
        if (Math.abs(area) < 1e-12) continue;
        const u = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / area;
        const v = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / area;
        if (u < -1e-9 || v < -1e-9 || u + v > 1 + 1e-9) continue;
        const y = u * a[1] + v * b[1] + (1 - u - v) * c[1];
        if (y <= top && (!best || y > best.y)) best = { y, on: m };
      }
    });
    if (!best) return 'ground: nothing below it';
    const gap = round(where.min.y - best.y);
    return `ground: ${Math.abs(gap) < 0.01 ? 'stands on' : gap > 0 ? `floats ${gap} above` : `sunk ${-gap} into`} ${nameOf(best.on)} #${best.on.id}`;
  }

  function details(o) {
    const { camera } = main(), where = place(o, camera), path = [];
    for (let up = o; up; up = up.parent) path.unshift(nameOf(up));
    const out = [
      `#${o.id} ${path.join(' / ')} (${typeOf(o)})`,
      `position ${xyz(o.position)}  world ${xyz(o.getWorldPosition(o.position.clone()))}`,
      `rotation ${['x', 'y', 'z'].map(k => round(o.rotation[k] * 180 / Math.PI)).join()} degrees  scale ${xyz(o.scale)}`,
    ];
    if (where) out.push(`size in the world ${xyz(where.size)}`);
    if (o.geometry) {
      const why = unseen(o, camera, where);
      out.push(why.length ? `NOT SEEN: ${why.join('; ')}` : `on screen${where?.screen ? ` at ${where.screen.x},${where.screen.y}, ${where.screen.w}x${where.screen.h} px` : ''} (another object may still cover it)`);
      out.push(`geometry ${o.geometry.type}, ${trianglesOf(o)} triangles; castShadow ${o.castShadow}, receiveShadow ${o.receiveShadow}`);
    }
    const FIELDS = ['color', 'emissive', 'emissiveIntensity', 'roughness', 'metalness', 'opacity', 'transparent', 'side', 'wireframe', 'depthTest', 'depthWrite', 'flatShading', 'map', 'normalMap', 'roughnessMap', 'metalnessMap', 'aoMap', 'emissiveMap', 'alphaMap', 'envMap', 'fog'];
    for (const m of materials(o)) out.push(`material ${m.name || m.type}: ${FIELDS.filter(f => m[f] !== undefined && m[f] !== null).map(f => `${f} ${JSON.stringify(brief(m[f]))}`).join(', ')}`);
    if (o.isLight) out.push(`light color ${brief(o.color)}, intensity ${o.intensity}, distance ${o.distance ?? '-'}, castShadow ${o.castShadow}${o.castShadow && o.shadow ? `, shadow map ${o.shadow.mapSize.x}, bias ${o.shadow.bias}, covers ${round((o.shadow.camera.right ?? 0) - (o.shadow.camera.left ?? 0))} wide from ${o.shadow.camera.near} to ${o.shadow.camera.far}` : ''}${o.target ? `, aims at ${xyz(o.target.getWorldPosition(o.position.clone()))}` : ''}`);
    if (o.parent) {
      const below = ground(o);
      if (below) out.push(below);
    }
    if (o.isCamera) out.push(`camera fov ${o.fov ?? '-'}, aspect ${round(o.aspect ?? NaN)}, near ${o.near}, far ${o.far}, zoom ${o.zoom}`);
    if (Object.keys(o.userData ?? {}).length) out.push(`userData ${JSON.stringify(brief(o.userData))}`);
    if (o.children.length) out.push(`children: ${o.children.slice(0, 20).map(c => `#${c.id} ${nameOf(c)}`).join(', ')}${o.children.length > 20 ? ` and ${o.children.length - 20} more` : ''}`);
    return out.join('\n');
  }

  function inspect(find, depth, limit) {
    if (isFlat()) return flatInspect(find, depth, limit);
    if (!find) return tree(depth, limit);
    const found = search(find), { camera } = main();
    if (!found.length) return `nothing matches ${find}`;
    if (found.length === 1) return details(found[0]);
    return [`${found.length} match`, ...found.slice(0, limit).map(o => line(o, camera)), ...(found.length > limit ? [`... ${found.length - limit} more`] : [])].join('\n');
  }

  // ---- Walking: walk.js searches, this names the objects and writes the answer.
  function path(from, to, radius, height, climb) {
    if (isFlat()) throw new Error('path needs a 3D scene; for 2D search your own map with kit/path.js');
    const { scene } = main(), starts = search(from), called = o => `#${o.id} ${nameOf(o)}`;
    if (starts.length !== 1) throw new Error(starts.length ? `${starts.length} objects match ${from}; use an #id from inspect` : `nothing matches ${from}`);
    const [walker] = starts, found = new Set(search(to));
    // The parts of a thing often carry its name too (fox, fox-head): go to the thing, once.
    // Not so for coin-1 and coin-2 in a group named coin or coins: each is a place to reach.
    const partOfFound = o => {
      for (let up = o.parent; up; up = up.parent) {
        if (found.has(up) && up.name && o.name.startsWith(up.name) && !/\d/.test(o.name.slice(up.name.length))) return true;
      }
      return false;
    };
    const goals = [...found].filter(o => o !== walker && o.visible && !partOfFound(o));
    if (!goals.length) throw new Error(`nothing matches ${to}`);
    scene.updateMatrixWorld();
    const { cell, ways } = findWays(scene, walker, goals, { radius, height, climb });
    const reached = ways.filter(w => w.points).sort((a, b) => a.length - b.length), not = ways.filter(w => !w.points);
    return {
      from: called(walker), count: `${reached.length} of ${ways.length} reached`,
      reached: reached.slice(0, 20).map(({ goal, length, points }) => {
        const every = Math.ceil(points.length / 12);
        return { to: called(goal), length: Math.round(length * 10) / 10, way: points.filter((_, i) => i % every === 0 || i === points.length - 1).map(xyz).join(' > ') };
      }),
      not_reached: not.slice(0, 20).map(({ goal, nearest, up, side }) => ({ to: called(goal), nearest: xyz(nearest), missing: `${up > 0 ? `${round(up)} in height, ` : ''}${round(side)} to the side` })),
      note: `walking only, no jumps; cells of ${round(cell)}`,
    };
  }

  // ---- Changing. Only the running game changes, never a file.
  function set(target, property, value) {
    const two = isFlat(), found = two ? flatSearch(target) : search(target);
    if (found.length !== 1) throw new Error(found.length ? `${found.length} objects match ${target}; use an #id from inspect` : `nothing matches ${target}`);
    const [object] = found, names = property.split('.'), last = names.pop();
    let owner = object;
    for (const name of names) owner = owner?.[name];
    const old = owner?.[last];
    if (old === undefined || typeof old === 'function') throw new Error(`${nameOf(object)} has no property ${property}`);
    const before = JSON.stringify(brief(old));
    if (old?.isColor) old.set(value);
    else if (typeof old?.fromArray === 'function' && Array.isArray(value)) old.fromArray(value);
    else if (old !== null && typeof old !== typeof value) throw new Error(`${property} is a ${old?.isObject3D ? 'object' : Array.isArray(old?.toArray?.()) ? 'list of numbers' : typeof old}, not a ${typeof value}`);
    else owner[last] = value;
    if (two) {
      redraw();
      return `#${flatId(object)} ${flatName(object)} ${property}: ${before} -> ${JSON.stringify(brief(owner[last]))}`;
    }
    let shared = 0;
    if (names[0] === 'material' || last === 'material') {
      for (const m of materials(object)) m.needsUpdate = true;
      main().scene.traverse(o => { if (o !== object && materials(o).some(m => materials(object).includes(m))) shared++; });
    }
    if (object.isCamera) object.updateProjectionMatrix?.();
    redraw();
    return `#${object.id} ${nameOf(object)} ${property}: ${before} -> ${JSON.stringify(brief(owner[last]))}${shared ? ` (shared: ${shared} other objects changed too)` : ''}`;
  }

  // ---- Measuring
  const textures = scene => {
    const all = new Set();
    scene.traverse(o => { for (const m of materials(o)) for (const it of Object.values(m)) if (it?.isTexture) all.add(it); });
    return all;
  };

  function counts() {
    const heap_mb = round((performance.memory?.usedJSHeapSize ?? 0) / 1048576);
    if (isFlat()) return { objects: flatAll(flat().roots).length, heap_mb };
    if (!hasThree()) return { heap_mb };
    const { scene, renderer } = main(), info = renderer?.info;
    return {
      objects: size(scene), geometries: info?.memory?.geometries ?? 0, textures: info?.memory?.textures ?? 0,
      programs: info?.programs?.length ?? 0, heap_mb,
    };
  }

  /** A light that does nothing, or a scene without one, is the usual reason for a black or flat picture. */
  function lighting(scene, renderer, out) {
    const lights = [], needs = [];
    scene.traverse(o => {
      if (o.isLight && o.visible) lights.push(o);
      if (o.isMesh && o.visible && materials(o).some(m => m.isMeshStandardMaterial || m.isMeshPhongMaterial || m.isMeshLambertMaterial || m.isMeshToonMaterial)) needs.push(o);
    });
    const lit = lights.some(l => l.intensity > 0) || scene.environment || needs.some(o => materials(o).some(m => m.envMap));
    if (needs.length && !lit) out.push(`${needs.length} objects need light and there is none: they are black; add a light or scene.environment`);
    const shadows = lights.filter(l => l.castShadow);
    if (shadows.length && renderer?.shadowMap && !renderer.shadowMap.enabled) out.push(`${nameOf(shadows[0])} casts shadows but renderer.shadowMap.enabled is false`);
    if (shadows.length && !needs.some(o => o.receiveShadow)) out.push('a light casts shadows but no object has receiveShadow');
    const local = lights.filter(l => l.isPointLight || l.isSpotLight || l.isRectAreaLight);
    if (local.length > 8) out.push(`${local.length} point, spot and area lights: every lit pixel pays for all of them; bake them, or keep the nearest few`);
    const metal = needs.filter(o => materials(o).some(m => m.metalness > 0.5 && !m.envMap));
    // Since three.js r188 ambient and hemisphere light also shine on metal: flat, no longer black.
    const soft = Number.parseInt(window.__THREE__, 10) >= 188 && lights.some(l => (l.isAmbientLight || l.isHemisphereLight) && l.intensity > 0);
    if (metal.length && !scene.environment) out.push(`${nameOf(metal[0])} is metal and there is no scene.environment: metal looks ${soft ? 'flat' : 'black'} without something to reflect`);
  }

  /** Also for a game that draws without three.js. */
  function growth(before, after, steps, out) {
    for (const kind of ['objects', 'geometries', 'textures', 'programs']) {
      if (after[kind] - before[kind] >= 10) out.push(`${kind} grew from ${before[kind]} to ${after[kind]} in ${steps} steps: if this never stops it is a leak${kind === 'objects' ? '; remove or pool what is gone' : '; dispose() what is gone'}`);
    }
    if (after.heap_mb - before.heap_mb > 20) out.push(`memory grew by ${round(after.heap_mb - before.heap_mb)} MB in ${steps} steps: reuse objects instead of making new ones each step`);
  }

  function online(sent, steps, out) {
    const seconds = steps / 60, rate = sent.sent / seconds;
    if (rate > 30) out.push(`${round(rate)} socket messages sent per second of play: collect the input and send it 20 to 30 times a second`);
    if (sent.received && sent.received_bytes / sent.received > 1200) out.push(`a received message is ${Math.round(sent.received_bytes / sent.received)} bytes on average: send what changed, only to who is near`);
    if (sent.requests / seconds > 1) out.push(`${sent.requests} HTTP requests in ${round(seconds)} seconds of play: load once and keep it, or use the socket`);
  }

  function findings(calls, triangles) {
    const { scene, camera, renderer } = main(), out = [];
    const broken = [], groups = new Map();
    let shadows = 0;
    scene.traverse(o => {
      if (!o.matrixWorld.elements.every(Number.isFinite)) broken.push(`#${o.id} ${nameOf(o)}`);
      if (o.castShadow && o.shadow) { shadows++; if (o.shadow.mapSize.x > 2048) out.push(`shadow map of ${nameOf(o)} is ${o.shadow.mapSize.x} px: try 2048 or less`); }
      if (o.isMesh && !o.isInstancedMesh && !o.isSkinnedMesh && o.visible) {
        const key = `${o.geometry?.uuid} ${materials(o).map(m => m.uuid)}`;
        groups.set(key, [...(groups.get(key) ?? []), o]);
      }
    });
    if (broken.length) out.push(`NaN or Infinity in the transform of ${broken.slice(0, 5).join(', ')}${broken.length > 5 ? ` and ${broken.length - 5} more` : ''}`);
    lighting(scene, renderer, out);
    scene.traverse(o => {
      if (o.visible && o.isMesh && !o.isInstancedMesh && trianglesOf(o) > 200000) out.push(`${nameOf(o)} is one mesh of ${trianglesOf(o)} triangles, drawn whole even when one corner is seen: split terrain into tiles and draw far tiles with fewer triangles`);
    });
    for (const same of groups.values()) if (same.length >= 50) out.push(`${same.length} meshes like ${nameOf(same[0])} share one geometry and material: an InstancedMesh draws them in 1 call`);
    if (calls > 200) out.push(`${calls} draw calls a frame: aim below 200 for phones; merge what never moves, instance what repeats`);
    if (triangles > 5e5) out.push(`${triangles} triangles a frame: aim below 500,000 for phones, or they get warm and slow: guide heavy`);
    if (shadows > 3) out.push(`${shadows} lights cast shadows: each draws the scene again`);
    for (const t of textures(scene)) if (Math.max(t.image?.width ?? 0, t.image?.height ?? 0) > 2048) out.push(`texture ${t.name || t.uuid.slice(0, 8)} is ${t.image.width}x${t.image.height}: 2048 is enough for most, and KTX2 takes less memory`);
    const canvas = renderer?.domElement;
    if (canvas && camera?.isPerspectiveCamera && canvas.clientHeight) {
      const shape = canvas.clientWidth / canvas.clientHeight;
      if (Math.abs(camera.aspect / shape - 1) > 0.02) out.push(`the picture is stretched: camera.aspect is ${round(camera.aspect)}, the canvas is ${round(shape)}; update it on resize`);
    }
    if (canvas && canvas.clientWidth && canvas.width < canvas.clientWidth * 0.9) out.push(`the canvas has ${canvas.width} pixels for ${canvas.clientWidth} on screen: it looks blurry`);
    if (camera?.isPerspectiveCamera && camera.far / camera.near > 1e5) out.push(`camera near ${camera.near} and far ${camera.far} are far apart: close surfaces may flicker; raise near`);
    if (renderer?.getPixelRatio?.() > 2) out.push(`pixel ratio is ${renderer.getPixelRatio()}: cap it at 2`);
    return out;
  }

  async function measure(steps) {
    const before = counts(), times = [], sent = { ...traffic };
    cost = { calls: 0, triangles: 0, renders: 0 };
    for (let i = 0; i < steps; i++) {
      const started = real.now();
      await step(1, true);
      times.push(real.now() - started);
    }
    const after = counts(), sorted = times.toSorted((a, b) => a - b);
    const calls = Math.round(cost.calls / steps), triangles = Math.round(cost.triangles / steps);
    for (const kind of Object.keys(sent)) sent[kind] = traffic[kind] - sent[kind];
    const three = hasThree(), heavy = new Map(), found = [];
    growth(before, after, steps, found);
    online(sent, steps, found);
    if (three) found.push(...findings(calls, triangles), ...appearance(Math.round(cost.renders / steps)));
    if (three) main().scene.traverse(o => {
      if (!trianglesOf(o) || !o.visible) return;
      const it = heavy.get(alike(o)) ?? { name: nameOf(o), type: typeOf(o), objects: 0, triangles: 0 };
      it.objects++; it.triangles += trianglesOf(o);
      heavy.set(alike(o), it);
    });
    return {
      steps,
      step_ms: { median: round(sorted[steps >> 1]), p95: round(sorted[Math.min(steps - 1, Math.floor(steps * 0.95))]), max: round(sorted[steps - 1]), slowest: times.indexOf(sorted[steps - 1]) + 1 },
      ...(!three && { note: 'drawing is counted for three.js only; step_ms holds the rules and, with a hook, the drawing' }),
      ...(three && { draw_calls: calls, triangles, renders: Math.round(cost.renders / steps) }), before, after,
      ...(traffic.requests + traffic.sockets > 0 && { network: { ...sent, open_sockets: sockets.size } }),
      ...(three && { heaviest: [...heavy.values()].sort((a, b) => b.triangles - a.triangles).slice(0, 8) }),
      findings: found,
    };
  }

  /** On a real graphics card, how long a frame takes, and with `causes` what for. */
  const speed = causes => speedOf({
    main, redraw, stepUnseen, outputOf, place, materials, nameOf, typeOf, trianglesOf, round, hasHook, isThree: hasThree, kindOf: alike, now: real.now,
    views: () => views,
    only: list => { const all = views; views = list; return () => { views = all; }; },
    canvas: () => views.at(-1)?.renderer?.domElement ?? flat()?.canvas ?? document.querySelector('canvas'),
  }, causes);

  // ---- What a game without window.game still tells: its text, and its named objects
  function guess() {
    const text = (document.body?.innerText ?? '').replace(/\s+/g, ' ').trim().slice(0, 500), objects = {};
    let scene = null;
    try { ({ scene } = main()); } catch { /* not a three.js game */ }
    let words = '';
    if (isFlat()) {
      const all = flatAll(flat().roots);
      words = all.filter(o => typeof o.text === 'string' && o.visible !== false).map(o => o.text).join(' ');
      for (const o of all.slice(0, 500)) {
        if (o.name || o.label) objects[flatName(o)] ??= { x: o.x, y: o.y, visible: o.visible };
        if (Object.keys(objects).length >= 50) break;
      }
    }
    let left = 50;
    scene?.traverse(o => {
      if (o.name && !(o.name in objects) && left-- > 0) objects[o.name] = { x: o.position.x, y: o.position.y, z: o.position.z, visible: o.visible };
    });
    return { text: `${text} ${words}`.trim().slice(0, 500), objects };
  }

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
    expectInput, inputSeen: () => input, pad: (button, how) => (how === 'press' ? pads.press(button) : pads.hold(button, how === 'down')), stick: pads.stick, hooked, hasHook, tapeResult: () => player.result(), settle, clickPoint, canType, layout, hide, advance, look, sheet, panelsAtRest, watchMotion, endMotion, judgeSteps, network, path, step, stepUnseen, inspect, set, measure, speed, redraw, brief, guess, careless, botKeys, botPlay, botStop,
    /** A bot that forgot to `return` stands still, which looks like a game that does not work. */
    botNote: () => (botAnswer === 'none' ? 'the bot never returned anything, so no key was pressed: its code is the body of a function and must return the keys (guide: bot)' : null),
    ready: isReady, start: newStart({ now: real.now, later: real.setTimeout, round, isReady: () => isReady() || (hooked() && document.readyState === 'complete' && loading <= 0) }),
    parts: () => { try { return main(); } catch { return {}; } },
  };
  Object.defineProperty(window, '__gameMcp', { value: Object.freeze(api) });
  if (tape) player = newPlayer(tape, { read: valuesNow, pads });
  if (recording) record();
})();
