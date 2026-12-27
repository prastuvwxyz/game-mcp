// What motion.js watches: every thing by name and place, step by step.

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

