// Does the picture look right? Reads the drawn picture, the textures and the numbers behind them.
// Runs inside the function that page.js closes. Limits were tried on good scenes and on scenes with one planted mistake.

const LOOK = {
  small: { wide: 320, high: 180 },
  dark: 5, bright: 250, mostDark: 0.5, mostBright: 0.2, night: 25, day: 215, flat: 45,
  flicker: { change: 24, pixels: 0.0004 }, glitter: { change: 60, share: 0.03 }, grey: 128, painted: 0.6,
  hero: { ring: 3, least: 60, apart: 10, contrast: 1.3 },
  shadow: { texel: 0.08, off: 0.1 },
  albedo: { dark: 30, bright: 240, metal: 170 },
  density: 4, blurry: 0.25, layers: 6, materials: 50, memory: { phone: 256, desktop: 512 },
  seam: 3, saturated: 0.65,
};
const REPEAT = 1000, NEAREST = 1003, LINEAR = 1006;

const luma = (d, i) => 0.2126 * d[i] + 0.7152 * d[i + 1] + 0.0722 * d[i + 2];
const linear = c => (c / 255 <= 0.04045 ? c / 255 / 12.92 : ((c / 255 + 0.055) / 1.055) ** 2.4);
const inSrgb = c => 255 * (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);
const partOf = (sorted, part) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * part))];
const percent = part => `${Math.round(part * 100)} %`;

/** Colour as the eye measures it: equal steps look equally far apart. */
function oklab([r, g, b]) {
  const R = linear(r), G = linear(g), B = linear(b);
  const l = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B), m = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B), s = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
}

/** Light, contrast and colour of the whole picture. */
function judgeLight(d, tell) {
  const levels = [], count = d.length / 4;
  let dark = 0, bright = 0, vivid = 0;
  for (let i = 0; i < d.length; i += 4) {
    const y = luma(d, i), most = Math.max(d[i], d[i + 1], d[i + 2]);
    levels.push(y);
    if (y <= LOOK.dark) dark++;
    if (y >= LOOK.bright) bright++;
    vivid += most ? (most - Math.min(d[i], d[i + 1], d[i + 2])) / most : 0;
  }
  levels.sort((a, b) => a - b);
  const middle = partOf(levels, 0.5), range = partOf(levels, 0.95) - partOf(levels, 0.05);
  if (range < 2) tell('fault', 'empty', 'the whole picture has one colour: nothing is drawn, or the camera looks at nothing');
  else {
    if (bright / count > LOOK.mostBright) tell('fault', 'exposure', `${percent(bright / count)} of the picture is burnt out to white: less light, a lower toneMappingExposure, or a tone mapping`);
    if (dark / count > LOOK.mostDark) tell('fault', 'exposure', `${percent(dark / count)} of the picture is black: more light from the sky, or a higher toneMappingExposure`);
    else if (middle < LOOK.night) tell('note', 'exposure', `half of the picture is darker than ${Math.round(middle)} of 255: right for a night only`);
    if (middle > LOOK.day) tell('note', 'exposure', `half of the picture is brighter than ${Math.round(middle)} of 255: right for snow or clouds only`);
    if (range < LOOK.flat) tell('note', 'flat', `light and dark are only ${Math.round(range)} of 255 apart: a stronger sun and a weaker sky, or less fog`);
    if (vivid / count > LOOK.saturated) tell('note', 'colours', `the picture is ${percent(vivid / count)} saturated: keep strong colours for what matters`);
  }
  return `middle brightness ${Math.round(middle)}, light to dark ${Math.round(range)} of 255`;
}

/** Where `a` and `b` differ most, in parts of the width and height, and how many pixels do. */
function difference(a, b, wide, high, change) {
  const cells = new Map(), side = Math.ceil(wide / 40);
  let pixels = 0;
  for (let i = 0; i < a.length; i += 4) {
    if (Math.max(Math.abs(a[i] - b[i]), Math.abs(a[i + 1] - b[i + 1]), Math.abs(a[i + 2] - b[i + 2])) < change) continue;
    pixels++;
    const x = i / 4 % wide, y = Math.floor(i / 4 / wide), key = `${Math.floor(x / side)},${Math.floor(y / side)}`, cell = cells.get(key) ?? { x: 0, y: 0, n: 0 };
    cell.x += x; cell.y += y; cell.n++;
    cells.set(key, cell);
  }
  const most = [...cells.values()].sort((p, q) => q.n - p.n)[0];
  return { share: pixels / (wide * high), at: most && { x: most.x / most.n / wide, y: most.y / most.n / high } };
}

/** The hero against what is right around it. `mask` holds 1 where the hero is. */
function judgeHero(d, mask, wide, high, name, tell) {
  const inside = [], around = [], ring = LOOK.hero.ring;
  for (let y = 0; y < high; y++) for (let x = 0; x < wide; x++) {
    const at = y * wide + x, colour = [d[at * 4], d[at * 4 + 1], d[at * 4 + 2]];
    if (mask[at]) { inside.push(colour); continue; }
    let near = false;
    for (let v = Math.max(0, y - ring); v <= Math.min(high - 1, y + ring) && !near; v++) for (let u = Math.max(0, x - ring); u <= Math.min(wide - 1, x + ring); u++) if (mask[v * wide + u]) { near = true; break; }
    if (near) around.push(colour);
  }
  if (inside.length < LOOK.hero.least || !around.length) return `${name} covers too little of the picture to judge`;
  const mean = list => [0, 1, 2].map(k => list.reduce((sum, c) => sum + c[k], 0) / list.length), a = mean(inside), b = mean(around);
  const p = oklab(a), q = oklab(b), apart = 100 * Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]);
  const light = c => 0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2]) + 0.05, contrast = Math.max(light(a), light(b)) / Math.min(light(a), light(b));
  if (apart < LOOK.hero.apart) tell('fault', 'hero', `${name} is hard to see: its colour is ${Math.round(apart)} from what is around it, and ${LOOK.hero.apart} is little; change its colour or the ground's, or light its edge`);
  else if (contrast < LOOK.hero.contrast) tell('note', 'hero', `only colour sets ${name} apart from the ground, not brightness (${contrast.toFixed(1)} : 1): people who see fewer colours may lose it`);
  return `${name} ${Math.round(apart)} from the ground in colour, ${contrast.toFixed(1)} : 1 in brightness`;
}

/** What a picture on a surface says. `d` is it drawn small, `kind` what it is for. */
function judgeTexture(d, wide, high, { kind, name, repeats, isMetal, tint }, tell) {
  const count = wide * high;
  if (kind === 'normalMap') {
    let blue = 0, long = 0;
    for (let i = 0; i < d.length; i += 4) {
      const [x, y, z] = [0, 1, 2].map(k => d[i + k] / 127.5 - 1);
      blue += z; long += Math.abs(Math.hypot(x, y, z) - 1);
    }
    if (blue / count < 0.4) tell('fault', 'normal', `${name}: its normalMap is not one, it should be mostly light blue`);
    else if (long / count > 0.15) tell('note', 'normal', `${name}: its normalMap has arrows of the wrong length: saved as JPEG, or made smaller without care?`);
    else {
      const side = flipped(d, wide, high);
      if (side) tell('note', 'normal', `${name}: the green of its normalMap looks upside down, so bumps are lit from below; try normalScale.y = -1`);
    }
  }
  if (kind === 'map') {
    let dark = 0, bright = 0, used = 0;
    const levels = [];
    for (let i = 0; i < d.length; i += 4) {
      if (d[i + 3] < 128) continue;
      const y = inSrgb(0.2126 * linear(d[i]) * tint[0] + 0.7152 * linear(d[i + 1]) * tint[1] + 0.0722 * linear(d[i + 2]) * tint[2]);
      used++; levels.push(y);
      if (y < LOOK.albedo.dark) dark++;
      if (y > LOOK.albedo.bright) bright++;
    }
    if (used) judgeAlbedo(partOf(levels.sort((a, b) => a - b), 0.5), { dark: dark / used, bright: bright / used, name, isMetal }, tell);
  }
  if (repeats && wide > 8) {
    // A step across the border far larger than the steps inside: the tiles show.
    const at = (x, y) => luma(d, (y * wide + x) * 4);
    const step = (length, across, pick) => {
      let border = 0, inner = 0;
      for (let j = 0; j < across; j++) { border += Math.abs(pick(0, j) - pick(length - 1, j)); for (let i = 1; i < length; i++) inner += Math.abs(pick(i, j) - pick(i - 1, j)) / (length - 1); }
      return { border: border / across, inner: inner / across };
    };
    for (const { border, inner } of [step(wide, high, at), step(high, wide, (y, x) => at(x, y))]) if (border > LOOK.seam * Math.max(inner, 1) && border > 12) { tell('note', 'seam', `${name}: its ${kind} repeats and its borders do not fit together: a line shows at every tile`); break; }
  }
}

/** Real surfaces are neither black nor white; light makes them so. */
function judgeAlbedo(middle, { dark = 0, bright = 0, name, isMetal }, tell) {
  if (isMetal) { if (middle < LOOK.albedo.metal) tell('note', 'metal', `${name} is metal with a base colour of ${Math.round(middle)} of 255: clean metal is above ${LOOK.albedo.metal}; darker means rust or paint, and that has metalness 0`); return; }
  if (middle < LOOK.albedo.dark / 2 || dark > 0.5) tell('note', 'albedo', `${name}: its base colour is almost black, so light hardly shows on it; coal is about 50 of 255`);
  else if (middle > LOOK.albedo.bright + 8 || bright > 0.5) tell('note', 'albedo', `${name}: its base colour is almost white, so it burns out in the sun; fresh snow is about 240 of 255`);
}

/**
 * Bumps are slopes of a height, so walking around a small square must end at the same height. When that holds
 * better with green turned over, green is upside down. No answer for noise.
 */
function flipped(d, wide, high) {
  let right = 0, wrong = 0;
  const slope = (x, y) => { const i = (y * wide + x) * 4, z = Math.max(0.1, d[i + 2] / 127.5 - 1); return [-(d[i] / 127.5 - 1) / z, (d[i + 1] / 127.5 - 1) / z]; }; // rows go down, green points up
  for (let y = 1; y < high - 1; y++) for (let x = 1; x < wide - 1; x++) {
    const p = slope(x, y + 1)[0] - slope(x, y - 1)[0], q = slope(x + 1, y)[1] - slope(x - 1, y)[1];
    right += (p - q) ** 2; wrong += (p + q) ** 2;
  }
  return right > 1e-4 * wide * high && wrong < 0.5 * right;
}

/**
 * `tools`: { main, redraw, read(wide, high), place, find, ground, textures, materials, nameOf, trianglesOf, isThree, hasPipeline }.
 * `hero`: name of what must stand out. `except`: kinds of findings that are meant so.
 * A fault is almost surely a mistake; a note is a place to look at.
 */
function lookAt(tools, hero, except) {
  const told = { fault: new Map(), note: new Map() };
  const tell = (level, kind, what) => { if (!except.includes(kind)) told[level].set(kind, [...(told[level].get(kind) ?? []), what]); };
  const few = list => [...new Set(list)].slice(0, 3).concat(new Set(list).size > 3 ? [`and ${new Set(list).size - 3} more like it`] : []);
  const saw = [], { wide, high } = LOOK.small;
  tools.redraw();
  const picture = tools.read(wide, high);
  if (!picture) return { saw: 'there is no canvas to look at', faults: [], notes: [] };
  saw.push(judgeLight(picture, tell));
  if (tools.isThree()) {
    const scene = lookAtScene(tools, tell);
    if (scene) saw.push(scene);
    drawAgain(tools, hero, saw, tell);
  }
  const lines = level => [...told[level]].flatMap(([kind, list]) => few(list).map(what => `${kind}: ${what}`));
  return { saw: saw.join('; '), faults: lines('fault'), notes: lines('note') };
}

/** Draws the scene again with one thing changed, and compares. All of it is put back. */
function drawAgain({ main, redraw, read, find, materials, nameOf, place, hasPipeline }, hero, saw, tell) {
  const { scene, camera, renderer } = main(), canvas = renderer?.domElement, { wide, high } = LOOK.small;
  if (!canvas?.width || !camera?.projectionMatrix) return;
  const big = { wide: Math.min(1280, canvas.width), high: Math.min(1280, canvas.width) / canvas.width * canvas.height | 0 };
  const shot = ({ wide, high }) => { redraw(); return read(wide, high); };
  const plain = shot(big);
  // A picture with noise in it cannot be compared with itself.
  if (difference(plain, shot(big), big.wide, big.high, 8).share > 0.0001) { saw.push('the picture changes while the game stands still, so flicker, shadows and the hero were not compared'); return; }
  const isAt = at => {
    const box = canvas.getBoundingClientRect(), x = box.left + at.x * box.width, y = box.top + at.y * box.height, hits = [];
    scene.traverse(o => { const it = o.visible && o.isMesh && place(o, camera)?.screen; if (it && Math.abs(it.x - x) * 2 <= it.w && Math.abs(it.y - y) * 2 <= it.h) hits.push({ name: nameOf(o), size: it.w * it.h }); });
    const names = [...new Set(hits.sort((a, b) => a.size - b.size).map(it => it.name))].slice(0, 3);
    return `around ${percent(at.x)} from the left and ${percent(at.y)} from the top${names.length ? ` (there: ${names.join(', ')})` : ''}`;
  };
  // Another near plane rounds the depths another way. Only surfaces in one place change by that.
  if (camera.isPerspectiveCamera || camera.isOrthographicCamera) {
    const { near } = camera, old = camera.projectionMatrix.clone();
    let moved;
    try { camera.near = near + (camera.isPerspectiveCamera ? near * 0.03 : (camera.far - near) * 0.0007); camera.updateProjectionMatrix(); moved = shot(big); } finally { camera.near = near; camera.updateProjectionMatrix(); camera.projectionMatrix.copy(old); }
    const { share, at } = difference(plain, moved, big.wide, big.high, LOOK.flicker.change);
    if (share > LOOK.flicker.pixels) tell('fault', 'flicker', `two surfaces lie in the same place and will flicker, ${isAt(at)}: move one by a centimetre or more, or give it polygonOffset; far away, raise camera.near`);
  }
  // Half a pixel to the side: a picture that is made well hardly changes.
  if (camera.isPerspectiveCamera) {
    const old = camera.projectionMatrix.clone();
    let moved;
    try { camera.projectionMatrix.elements[8] += 1 / canvas.width; moved = shot(big); } finally { camera.projectionMatrix.copy(old); }
    const { share, at } = difference(plain, moved, big.wide, big.high, LOOK.glitter.change);
    if (share > LOOK.glitter.share) tell('note', 'glitter', `${percent(share)} of the picture changes a lot when the camera moves half a pixel, most ${isAt(at)}: it glitters in motion; mipmaps, calmer textures, or antialias`);
  }
  // A RenderPipeline has its tone mapping built in, so it cannot be left out for a comparison.
  if (!hasPipeline()) judgeCurve({ scene, camera, renderer, place, materials, shot: () => shot({ wide, high }) }, tell);
  const lights = [];
  scene.traverse(o => { if (o.isLight && o.castShadow && o.visible) lights.push(o); });
  if (lights.length && renderer.shadowMap?.enabled !== false) {
    let bare;
    try { for (const l of lights) l.castShadow = false; bare = shot(big); } finally { for (const l of lights) l.castShadow = true; }
    const striped = stripes(plain, bare, big.wide, big.high);
    if (striped.share > 0.03) tell('note', 'stripes', `shadows are striped or full of dots, ${isAt(striped.at)}: if these are no leaves, set shadow.normalBias to 0.02 to 0.05`);
  }
  const who = hero ? find(hero) : null;
  if (hero && !who) throw new Error(`look: there is no object called ${hero}`);
  if (who) {
    const glow = colour => {
      const old = [];
      who.traverse(o => {
        if (!o.material) return;
        old.push([o, o.material]);
        const lit = materials(o).map(m => { const copy = m.clone(), to = copy.emissive ?? copy.color; to?.setRGB?.(...colour); if (copy.emissive) { copy.emissiveMap = null; copy.emissiveIntensity = 1; } return copy; });
        o.material = Array.isArray(o.material) ? lit : lit[0];
      });
      try { return shot({ wide, high }); } finally { for (const [o, material] of old) { for (const copy of materials(o)) copy.dispose(); o.material = material; } }
    };
    const a = glow([1, 0, 1]), b = glow([0, 1, 0]), mask = new Uint8Array(wide * high);
    for (let i = 0; i < mask.length; i++) mask[i] = Math.abs(a[i * 4] - b[i * 4]) + Math.abs(a[i * 4 + 1] - b[i * 4 + 1]) + Math.abs(a[i * 4 + 2] - b[i * 4 + 2]) > 120 ? 1 : 0;
    saw.push(judgeHero(shot({ wide, high }), mask, wide, high, hero, tell));
  }
  redraw();
}

/**
 * Paints one thing in a grey that shines by itself, and looks what comes out with and without the renderer's tone
 * mapping. Without it the same grey must come out; when it does not, something later changes the colours as well.
 */
function judgeCurve({ scene, camera, renderer, place, materials, shot }, tell) {
  let who = null, most = 0;
  scene.traverse(o => {
    for (let up = o; up; up = up.parent) if (!up.visible) return;
    const at = o.isMesh && !o.isInstancedMesh && materials(o).length === 1 && o.material.emissive && !o.material.transparent && place(o, camera), size = at?.screen && !at.outside ? at.screen.w * at.screen.h : 0;
    if (size > most) { most = size; who = o; }
  });
  if (!who) return;
  const { material } = who, { toneMapping } = renderer, grey = material.clone(), part = linear(LOOK.grey);
  const middle = colour => {
    grey.emissive.setRGB(...colour);
    return shot();
  };
  Object.assign(grey, { colorNode: null, emissiveNode: null, emissiveMap: null, emissiveIntensity: 1, map: null, aoMap: null, lightMap: null, envMapIntensity: 0, metalness: 0, roughness: 1, fog: false });
  grey.color?.setRGB(0, 0, 0);
  const levels = {};
  try {
    who.material = grey;
    const a = middle([1, 0, 1]), b = middle([0, 1, 0]), inside = [];
    for (let i = 0; i < a.length; i += 4) if (Math.abs(a[i] - b[i]) + Math.abs(a[i + 1] - b[i + 1]) + Math.abs(a[i + 2] - b[i + 2]) > 300) inside.push(i);
    if (inside.length < LOOK.hero.least) return;
    const level = () => { const d = middle([part, part, part]); return partOf(inside.map(i => luma(d, i)).sort((p, q) => p - q), 0.5); };
    levels.on = level();
    renderer.toneMapping = 0; grey.needsUpdate = true;
    levels.off = level();
  } finally { who.material = material; renderer.toneMapping = toneMapping; grey.dispose(); }
  const { on, off } = levels;
  if (off > 175) tell('fault', 'curve', `a middle grey of ${LOOK.grey} comes out as ${Math.round(off)}: the colours are turned into sRGB twice, so everything is pale; only the last pass may do it`);
  else if (off < 70) tell('fault', 'curve', `a middle grey of ${LOOK.grey} comes out as ${Math.round(off)}: the last pass does not turn the colours into sRGB, so everything is dark; end with an OutputPass or #include <colorspace_fragment>`);
  else if (toneMapping && Math.abs(on - off) > 6 && Math.abs(off - LOOK.grey) > 12) tell('note', 'curve', `the renderer has a tone mapping and a later pass changes brightness too (grey ${LOOK.grey} is ${Math.round(off)} after it): use one of them`);
}

/** Parts of the picture where the shadow gets lighter and darker again every few pixels. */
function stripes(shadowed, bare, wide, high) {
  const side = 16, found = [], part = new Float32Array(wide * high);
  for (let i = 0; i < part.length; i++) { const y = luma(bare, i * 4); part[i] = y < 25 ? 1 : Math.min(1, luma(shadowed, i * 4) / y); }
  /** How often it turns by more than a tenth on a line of the cell. */
  const turns = (start, step) => {
    let count = 0, extreme = part[start], way = 0;
    for (let i = 1; i < side; i++) {
      const now = part[start + i * step];
      if (way >= 0 && now > extreme || way <= 0 && now < extreme) { if (Math.abs(now - extreme) > 0.1 || way) way ||= Math.sign(now - extreme); if (way) extreme = now; continue; }
      if (way && Math.abs(now - extreme) > 0.1) { count++; way = -way; extreme = now; }
    }
    return count;
  };
  let cells = 0;
  for (let v = 0; v + side <= high; v += side) for (let u = 0; u + side <= wide; u += side) {
    let count = 0;
    for (let i = 0; i < side; i++) count += turns((v + i) * wide + u, 1) + turns(v * wide + u + i, wide);
    cells++;
    if (count > side * 4) found.push({ x: (u + side / 2) / wide, y: (v + side / 2) / high });
  }
  return { share: found.length / Math.max(1, cells), at: found[found.length >> 1] };
}

/** What the numbers of the scene say: textures, surfaces, shadows, models. */
function lookAtScene({ main, place, ground, textures, materials, nameOf, trianglesOf }, tell) {
  const { scene, camera, renderer } = main(), canvas = renderer?.domElement?.getBoundingClientRect(), screen = canvas ? canvas.width * canvas.height : 0;
  const shapes = new Set();
  const paint = document.createElement('canvas').getContext('2d', { willReadFrequently: true }), known = new Set(), all = new Set(), rough = [], density = [];
  let layers = 0, unread = 0;
  const pixels = image => {
    const wide = Math.min(128, image.width), high = Math.min(128, image.height);
    paint.canvas.width = wide; paint.canvas.height = high;
    try { paint.drawImage(image, 0, 0, wide, high); return { d: paint.getImageData(0, 0, wide, high).data, wide, high }; } catch { unread++; return null; }
  };
  scene.traverse(o => {
    for (let up = o; up; up = up.parent) if (!up.visible) return;
    if (o.isDirectionalLight && o.castShadow && o.shadow?.camera?.isOrthographicCamera) {
      const { camera: view, mapSize, bias, normalBias = 0 } = o.shadow, texel = (view.right - view.left) / view.zoom / mapSize.x, off = Math.abs(bias) * (view.far - view.near) + normalBias;
      if (texel > LOOK.shadow.texel) tell('note', 'shadow', `one dot of the shadow of ${nameOf(o)} is ${Math.round(texel * 100)} cm wide: let shadow.camera cover only what is near the hero, and follow the hero`);
      if (off > LOOK.shadow.off) tell('note', 'shadow', `the shadow of ${nameOf(o)} starts ${Math.round(off * 100)} cm away from what casts it, so things seem to float: lower bias and normalBias`);
    }
    if (o.isSkinnedMesh) {
      const e = o.matrixWorld.elements, sides = [0, 4, 8].map(i => Math.hypot(e[i], e[i + 1], e[i + 2])), weight = o.geometry.attributes.skinWeight;
      if (o.matrixWorld.determinant() < 0 || Math.max(...sides) > 1.05 * Math.min(...sides)) tell('note', 'model', `${nameOf(o)} has bones and is mirrored or stretched, so its light and its joints are wrong: apply the scale in Blender`);
      let off = 0;
      for (let i = 0; weight && i < weight.count; i++) if (Math.abs(weight.getX(i) + weight.getY(i) + weight.getZ(i) + weight.getW(i) - 1) > 0.02) off++;
      if (weight && off > weight.count * 0.01) tell('fault', 'model', `${nameOf(o)}: the bone weights of ${off} corners do not add up to 1, so it bends wrongly: normalise them (geometry.normalizeSkinWeights())`);
    }
    if (!o.material) return;
    if (o.isMesh && o.geometry && !shapes.has(o.geometry)) {
      shapes.add(o.geometry);
      const broken = seams(o);
      if (broken) tell('note', 'model', `${nameOf(o)}: at ${broken} corners the direction of the surface jumps a little, so a line shows in the light: merge the corners there, or copy the directions (Data Transfer in Blender)`);
    }
    const where = o.geometry && !o.isInstancedMesh ? place(o, camera) : null, at = where && !where.outside ? where.screen ?? { w: canvas?.width ?? 0, h: canvas?.height ?? 0 } : null; // no box: it is around the camera too
    const area = at && screen ? Math.min(at.w, canvas.width) * Math.min(at.h, canvas.height) / screen : 0;
    if (materials(o).some(m => m.transparent)) layers += area;
    if (area > 0.0005 && o.isMesh && trianglesOf(o) > 1000 && area * screen / trianglesOf(o) < 2) tell('note', 'detail', `${nameOf(o)} has ${trianglesOf(o)} triangles on ${Math.round(at.w)} x ${Math.round(at.h)} pixels: a simpler model at this distance (LOD) looks the same`);
    for (const m of materials(o)) {
      if (!all.has(m)) {
        all.add(m);
        if (m.isMeshStandardMaterial && !m.roughnessMap) rough.push(m.roughness);
        const isPlain = !m.map && !m.colorNode && m.color && !m.isMeshBasicMaterial && !m.transparent && !m.vertexColors && !o.instanceColor && !(m.emissiveIntensity > 0 && m.emissive && m.emissive.r + m.emissive.g + m.emissive.b > 0);
        if (m.metalness > 0.15 && m.metalness < 0.85 && !m.metalnessMap) tell('note', 'metal', `${nameOf(o)} is ${percent(m.metalness)} metal: real things are metal (1) or not (0)`);
        if (isPlain) judgeAlbedo(inSrgb(0.2126 * m.color.r + 0.7152 * m.color.g + 0.0722 * m.color.b), { name: nameOf(o), isMetal: m.metalness > 0.9 && !m.metalnessMap }, tell);
      }
      const uv = o.isMesh && m.map?.image?.width && !m.map.isRenderTargetTexture && !o.isInstancedMesh && uvDensity(o, m.map);
      if (uv) density.push({ name: nameOf(o), uv, area });
      if (uv && where?.screen && area > 0.02 && m.map.magFilter !== NEAREST) {
        const perMetre = Math.max(at.w, at.h) / Math.max(where.size.x, where.size.y, where.size.z, 1e-6);
        if (uv / perMetre < LOOK.blurry) tell('note', 'blurry', `the texture on ${nameOf(o)} is drawn ${(perMetre / uv).toFixed(1)} times its size: repeat it, or use a larger one`);
      }
      for (const kind of ['map', 'normalMap', 'roughnessMap', 'emissiveMap', 'aoMap']) {
        const t = m[kind], image = t?.image;
        if (!t?.isTexture || t.isRenderTargetTexture || known.has(`${kind} ${t.uuid}`) || !image?.width) continue;
        known.add(`${kind} ${t.uuid}`);
        const repeats = t.wrapS === REPEAT && t.wrapT === REPEAT && (t.repeat.x > 1 || t.repeat.y > 1), isSmall = at && (repeats || Math.max(at.w / t.repeat.x, at.h / t.repeat.y) * 2 < image.width);
        if ((t.minFilter === LINEAR || t.minFilter === NEAREST) && t.magFilter !== NEAREST && image.width > 64 && isSmall) tell('fault', 'mipmaps', `the ${kind} of ${nameOf(o)} has no mipmaps and is drawn small, so it glitters when the camera moves: minFilter = THREE.LinearMipmapLinearFilter`);
        if (t.isCompressedTexture) { unread++; continue; }
        const it = image.data ? null : pixels(image);
        if (it) judgeTexture(it.d, it.wide, it.high, { kind, name: nameOf(o), repeats, isMetal: m.metalness > 0.9 && !m.metalnessMap, tint: m.color ? [m.color.r, m.color.g, m.color.b] : [1, 1, 1] }, tell);
        if (it && kind === 'map' && !m.isMeshBasicMaterial && !repeats && o.isMesh && !o.isInstancedMesh && isPainted(o, it)) tell('note', 'painted', `the light seems painted into the map of ${nameOf(o)}: what looks up is brighter there, so the sun shines twice; fine for a hand-painted style`);
      }
    }
  });
  if (rough.length >= 5 && new Set(rough).size === 1) tell('note', 'rough', `all ${rough.length} materials have roughness ${rough[0]}: wet, worn and polished things answer light differently, 0.3 to 0.95`);
  if (all.size > LOOK.materials) tell('note', 'materials', `${all.size} materials: share them, each is a stop for the graphics card`);
  if (layers > LOOK.layers) tell('note', 'layers', `see-through things cover the screen ${layers.toFixed(1)} times over: phones draw every layer; smaller or fewer ones`);
  const dense = density.filter(it => it.area > 0.002).sort((a, b) => a.uv - b.uv);
  if (dense.length >= 2 && dense.at(-1).uv > LOOK.density * dense[0].uv) tell('note', 'density', `${dense.at(-1).name} has ${Math.round(dense.at(-1).uv)} texture pixels a metre and ${dense[0].name} ${Math.round(dense[0].uv)}: side by side one looks sharp and one blurred`);
  const bytes = renderer?.info?.memory?.texturesSize || [...textures(scene)].reduce((sum, t) => sum + (t.mipmaps?.[0]?.data ? t.mipmaps.reduce((n, it) => n + it.data.byteLength, 0) : (t.image?.width ?? 0) * (t.image?.height ?? 0) * 4 * 1.33), 0), mb = Math.round(bytes / 1048576);
  if (mb > LOOK.memory.desktop) tell('fault', 'memory', `the textures take ${mb} MB of graphics memory: above ${LOOK.memory.desktop} many computers stutter; smaller ones, or KTX2`);
  else if (mb > LOOK.memory.phone) tell('note', 'memory', `the textures take ${mb} MB of graphics memory: above ${LOOK.memory.phone} a phone may close the game; smaller ones, or KTX2`);
  floats(scene, { ground, nameOf, place, trianglesOf }, tell);
  return `${all.size} materials, ${known.size} textures of ${mb} MB${unread ? `, ${unread} of them compressed or closed and not read` : ''}`;
}

/** Texture pixels on one metre of the surface; null for a palette, where a face takes one colour from the texture. */
function uvDensity(o, map) {
  const { position, uv } = o.geometry.attributes, index = o.geometry.index, count = index?.count ?? position?.count ?? 0;
  if (!uv || count < 3) return null;
  const e = o.matrixWorld.elements, step = Math.max(1, Math.ceil(count / 3 / 500)) * 3;
  let flat = 0, real = 0;
  for (let i = 0; i + 2 < count; i += step) {
    const [a, b, c] = [0, 1, 2].map(k => (index ? index.getX(i + k) : i + k));
    const at = v => { const x = position.getX(v), y = position.getY(v), z = position.getZ(v); return [e[0] * x + e[4] * y + e[8] * z, e[1] * x + e[5] * y + e[9] * z, e[2] * x + e[6] * y + e[10] * z]; };
    const [p, q, r] = [at(a), at(b), at(c)], u = q.map((n, k) => n - p[k]), v = r.map((n, k) => n - p[k]);
    real += Math.hypot(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]);
    flat += Math.abs((uv.getX(b) - uv.getX(a)) * (uv.getY(c) - uv.getY(a)) - (uv.getX(c) - uv.getX(a)) * (uv.getY(b) - uv.getY(a)));
  }
  const texels = Math.sqrt(flat * map.image.width * map.image.height * Math.abs(map.repeat.x * map.repeat.y) / Math.max(real, 1e-12));
  return texels * Math.sqrt(real) < 8 ? null : texels;
}

/** Is the light painted on? Then what looks up is brighter in the texture itself, and stays so when the sun moves. */
function isPainted(o, { d, wide, high }) {
  const { normal, uv } = o.geometry.attributes, index = o.geometry.index, count = index?.count ?? uv?.count ?? 0;
  if (!uv || !normal || count < 300 || o.isSkinnedMesh) return false;
  const e = o.matrixWorld.elements, step = Math.max(1, Math.floor(count / 3 / 1000)) * 3, ups = [], lights = [];
  for (let i = 0; i + 2 < count; i += step) {
    const three = [0, 1, 2].map(k => (index ? index.getX(i + k) : i + k)), mean = get => three.reduce((sum, v) => sum + get(v), 0) / 3;
    const u = mean(v => uv.getX(v)), v = mean(k => uv.getY(k)), wrap = n => n - Math.floor(n);
    ups.push(mean(k => e[1] * normal.getX(k) + e[5] * normal.getY(k) + e[9] * normal.getZ(k)));
    const y = o.material.map?.flipY === false ? wrap(v) : 1 - wrap(v);
    lights.push(luma(d, (Math.min(high - 1, Math.floor(y * high)) * wide + Math.min(wide - 1, Math.floor(wrap(u) * wide))) * 4));
  }
  const mean = list => list.reduce((a, b) => a + b, 0) / list.length, p = mean(ups), q = mean(lights);
  let both = 0, a = 0, b = 0;
  ups.forEach((up, i) => { both += (up - p) * (lights[i] - q); a += (up - p) ** 2; b += (lights[i] - q) ** 2; });
  return b / lights.length > 100 && a / ups.length > 0.05 && both / Math.sqrt(a * b) > LOOK.painted;
}

/** Corners in one place whose directions differ a little: the light breaks there though the shape is smooth. */
function seams(o) {
  const { position, normal } = o.geometry.attributes, places = new Map();
  if (!position || !normal || position.count > 50000 || materialOf(o)?.flatShading) return 0;
  let off = 0, edges = 0;
  for (let i = 0; i < position.count; i++) {
    const key = [position.getX(i), position.getY(i), position.getZ(i)].map(n => Math.round(n * 1e4) || 0).join(), same = places.get(key) ?? [];
    for (const j of same) {
      const turn = Math.acos(Math.min(1, normal.getX(i) * normal.getX(j) + normal.getY(i) * normal.getY(j) + normal.getZ(i) * normal.getZ(j))) * 180 / Math.PI;
      if (turn > 4 && turn < 30) off++; else if (turn >= 30) edges++;
    }
    same.push(i); places.set(key, same);
  }
  // Many such corners are a style, as in low poly.
  return off >= 8 && off < places.size * 0.15 && edges < places.size ? off : 0;
}
const materialOf = o => [o.material].flat()[0];

/** Things that hang a little above the ground: too low to be meant so. */
function floats(scene, { ground, nameOf, place, trianglesOf }, tell) {
  let triangles = 0;
  scene.traverse(o => { triangles += trianglesOf(o) || 0; });
  const things = scene.children.filter(o => o.visible && !o.isLight && !o.isCamera && !o.isInstancedMesh && !o.isPoints && !o.isSprite);
  if (triangles * things.length > 2e7) return;
  const hanging = new Map();
  for (const o of things.slice(0, 60)) {
    let tall = 0; // of what throws a shadow; a flat mark on the ground may hang
    o.traverse(m => { if (m.isMesh && m.castShadow) tall = Math.max(tall, place(m)?.size.y ?? 0); });
    if (tall < 0.3) continue;
    const gap = Number(/^ground: floats ([\d.]+) above/.exec(ground(o) ?? '')?.[1]);
    if (gap >= 0.1 * tall && gap <= 0.4 * tall) { const kind = nameOf(o).replace(/[-_ .:#]*\d+$/, ''); hanging.set(kind, [...(hanging.get(kind) ?? []), `${nameOf(o)} hangs ${Math.round(gap * 100)} cm above the ground`]); }
  }
  // Many of one kind hang on purpose, as coins do.
  for (const same of hanging.values()) if (same.length < 3) for (const what of same) tell('note', 'floats', what);
}
