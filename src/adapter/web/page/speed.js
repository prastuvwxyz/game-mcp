// How long one picture takes until the graphics card is done with it, and what for. A cause is tried, not guessed:
// one thing is left out, and the time without it is compared. Runs inside the function that page.js closes.

const SPEED = {
  warm: 400, // ms: a card at rest runs slowly
  batch: 40, // ms of pictures for one reading, so the clock's own steps do not matter
  rounds: 5, // with and without, in turn
  long: 14_000, // ms: then the rest is left untried
  kinds: 16,
  least: { ms: 0.1, share: 0.05 }, // a smaller difference is not worth a word
  busy: 0.5, // half of the readings are slower than the fastest by this share
  pixels: 0.6, // costs less than this at a quarter of the pixels: it is the pixels
};

/** `tools`: { views(), only(list), canvas(), main, redraw, stepUnseen, hasHook, outputOf, kindOf, typeOf, nameOf, trianglesOf, materials, place, isThree, round, now }. */
async function speedOf(tools, withCauses) {
  const { main, redraw, round, now } = tools, three = tools.isThree(), began = now();
  /** The fastest first. Whatever else the machine does can only make a reading slower, so the fastest is the truest. */
  const fastest = list => list.toSorted((a, b) => a - b);
  redraw();
  const canvas = tools.canvas();
  if (!canvas) throw new Error('nothing is drawn yet: no canvas on the page');
  const renderer = three ? main().renderer : null, device = renderer?.backend?.device;
  const gl = device ? null : renderer?.getContext?.() ?? canvas.getContext('webgl2') ?? canvas.getContext('webgl'), dot = new Uint8Array(4);
  /** Reading one dot has to wait for everything before it. */
  async function done() {
    if (device) { await device.queue.onSubmittedWorkDone(); return; }
    if (!gl) { canvas.getContext('2d')?.getImageData(0, 0, 1, 1); return; }
    const kind = gl.READ_FRAMEBUFFER ?? gl.FRAMEBUFFER, before = gl.getParameter(gl.READ_FRAMEBUFFER_BINDING ?? gl.FRAMEBUFFER_BINDING);
    gl.bindFramebuffer(kind, null);
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, dot);
    gl.bindFramebuffer(kind, before);
  }
  let many = 1;
  async function time() {
    const start = now();
    for (let i = 0; i < many; i++) redraw();
    await done();
    return (now() - start) / many;
  }

  let rules = null;
  if (tools.hasHook()) {
    const start = now();
    for (let i = 0; i < 20; i++) await tools.stepUnseen(1);
    rules = (now() - start) / 20;
  }
  for (const start = now(); now() - start < SPEED.warm;) await time();
  many = Math.min(60, Math.max(1, Math.ceil(SPEED.batch / Math.max(0.1, await time()))));
  const base = [];
  for (let i = 0; i < SPEED.rounds * 2; i++) base.push(await time());
  const sorted = fastest(base), [picture] = sorted, spread = sorted[sorted.length >> 1] - picture;

  /** How much faster it is without something; 0 when that cannot be told from noise. `leaveOut` does it and gives back the way to undo it. */
  async function saved(leaveOut, whole = picture) {
    const all = [], without = [];
    for (let i = 0; i < SPEED.rounds; i++) {
      all.push(await time());
      const undo = leaveOut();
      try {
        redraw(); await done(); // what has to be made new only once
        without.push(await time());
      } finally { undo(); redraw(); await done(); }
    }
    const [quick, second] = fastest(without), [slow] = fastest([...all, whole]);
    return second < slow ? slow - quick : 0;
  }
  const card = device ? [device.adapterInfo?.vendor, device.adapterInfo?.architecture, device.adapterInfo?.description].filter(Boolean).join(' ') || 'WebGPU' : gl ? String(gl.getParameter(gl.getExtension('WEBGL_debug_renderer_info')?.UNMASKED_RENDERER_WEBGL ?? gl.RENDERER)) : 'none, a 2D canvas';
  const frame = picture + (rules ?? 0), percent = part => `${Math.round(part / frame * 100)} %`;
  const out = { card, size: [canvas.width, canvas.height], frame_ms: round(frame), fps: Math.round(1000 / frame), rules_ms: rules === null ? null : round(rules), picture_ms: round(picture), spread_ms: round(spread) };
  if (/swiftshader|llvmpipe|software|basic render/i.test(card)) out.note = 'no graphics card was found: the processor draws, so fps says nothing about a player\'s machine';
  if (spread > Math.max(SPEED.least.ms, picture * SPEED.busy)) out.busy = 'the readings are far apart: something else keeps this machine busy. Close it and measure again';
  if (!withCauses) return out;
  const causes = out.causes = [];
  if (rules > Math.max(1, frame / 4)) causes.push({ what: 'rules', saves_ms: round(rules), share: percent(rules), why: 'the game\'s own code in one step, without drawing', fix: 'guide optimise: a grid instead of everything against everything, fewer new objects, work spread over several steps' });
  if (!three) return out;

  const { scene, camera } = main(), counts = gain => gain > Math.max(SPEED.least.ms, picture * SPEED.least.share);
  const add = (what, gain, why, fix) => causes.push({ what, saves_ms: round(gain), share: percent(gain), why, fix });

  const lights = [];
  scene.traverseVisible(o => { if (o.isLight && o.castShadow && o.shadow?.autoUpdate) lights.push(o); });
  if (lights.length && renderer.shadowMap?.enabled) {
    const gain = await saved(() => { for (const { shadow } of lights) shadow.autoUpdate = false; return () => { for (const { shadow } of lights) shadow.autoUpdate = true; }; });
    if (counts(gain)) add('shadows', gain, `${lights.length} ${lights.length === 1 ? 'light draws' : 'lights draw'} everything again for ${lights.length === 1 ? 'its' : 'their'} shadow`, 'one light with shadows; castShadow only on large things; a smaller shadow.camera; shadow.autoUpdate = false when nothing moves');
  }

  const views = tools.views(), best = main(), others = views.filter(v => v.scene !== scene).length;
  if (others) {
    const gain = await saved(() => tools.only([{ ...best, depth: 0, target: null, output: tools.outputOf(renderer) }]));
    if (counts(gain)) add('effects', gain, `${others} more passes over the picture`, 'fewer passes; blur and dark corners at half the size; a switch in the settings');
  }

  /** Half as wide and half as high, also the pictures in between that are as large as the screen. */
  const smaller = () => {
    const ratio = renderer.getPixelRatio(), { width, height } = canvas, targets = [...new Set(views.map(v => v.target))].filter(t => t?.setSize && !t.isCubeRenderTarget && t.width === width && t.height === height);
    renderer.setPixelRatio(ratio / 2);
    for (const t of targets) t.setSize(width >> 1, height >> 1);
    return () => { renderer.setPixelRatio(ratio); for (const t of targets) t.setSize(width, height); };
  };
  out.saves_at_half_size_ms = round(await saved(smaller));

  const kinds = new Map();
  scene.traverseVisible(o => {
    if (!o.geometry || !o.material) return;
    const kind = tools.kindOf(o), it = kinds.get(kind) ?? { name: tools.nameOf(o), type: tools.typeOf(o), things: [], triangles: 0, area: 0 }, seen = o.isInstancedMesh ? null : tools.place(o, camera);
    it.things.push(o); it.triangles += tools.trianglesOf(o);
    it.area += !seen || seen.outside ? 0 : seen.screen ? seen.screen.w * seen.screen.h : Infinity;
    kinds.set(kind, it);
  });
  const all = [...kinds.values()], first = (by, count) => all.toSorted((a, b) => by(b) - by(a)).slice(0, count);
  const triangles = first(it => it.triangles, 6), often = first(it => it.things.length, 5), large = first(it => it.area, 5);
  // The likely ones first, as a slow game leaves no time for all.
  const likely = out.saves_at_half_size_ms > picture / 3 ? [...large, ...triangles, ...often] : [...triangles, ...often, ...large];
  const tried = [...new Set([...likely, ...all.length <= SPEED.kinds ? all : []])];
  const hide = ({ things }) => () => {
    const masks = things.map(o => o.layers.mask);
    for (const o of things) o.layers.mask = 0; // not `visible`: its children stay
    return () => things.forEach((o, i) => { o.layers.mask = masks[i]; });
  };
  const blamed = [];
  let left = tried.length;
  for (const it of tried) {
    if (now() - began > SPEED.long) break;
    left--;
    const gain = await saved(hide(it));
    if (counts(gain)) blamed.push({ ...it, gain });
  }
  if (left) out.not_tried = `${left} kinds of things: the game is too slow to try them all`;
  blamed.sort((a, b) => b.gain - a.gain);
  for (const it of blamed.slice(0, 5)) {
    const undo = smaller();
    let small;
    try { redraw(); await done(); small = await saved(hide(it), Infinity); } finally { undo(); redraw(); await done(); }
    const many = it.things.length, name = many > 1 ? `${it.name} (${many} times)` : it.name, m = tools.materials(it.things[0])[0];
    const looks = [m.type, m.transparent && 'see-through', m.transmission > 0 && 'glass'].filter(Boolean).join(', ');
    // 0: too small to tell. Then the whole picture says whether pixels are dear in this game.
    const isPixels = small > 0 ? small < it.gain * SPEED.pixels : out.saves_at_half_size_ms > picture / 3;
    if (isPixels) add(name, it.gain, `its pixels: ${looks}`, m.transparent ? 'less see-through area on top of each other; alphaTest instead of transparent' : 'a simpler material or shader, fewer textures and lights; draw it only where it is seen');
    else if (many >= 100 && it.triangles / many < 5000) add(name, it.gain, `${many} draw calls`, 'one InstancedMesh, or merge what never moves');
    else add(name, it.gain, `${it.triangles} triangles`, 'fewer triangles, and simpler ones far away: guide heavy');
  }
  causes.sort((a, b) => b.saves_ms - a.saves_ms);
  return out;
}

