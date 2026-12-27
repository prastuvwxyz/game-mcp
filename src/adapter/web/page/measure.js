// Counts what a game draws, sends and keeps, and says what is too much.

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

