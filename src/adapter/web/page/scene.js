// Finds what the game draws, in three.js, PixiJS and Phaser, and draws it once more.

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

