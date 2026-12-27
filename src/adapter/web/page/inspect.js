// Reads the scene, walks through it and changes it while it runs.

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
  if (isFlat()) throw new Error('path needs a 3D scene; for 2D search your own map with kit/web/path.js');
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

