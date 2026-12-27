// A thing that the game made with code, as a .glb file: loading it takes no time, making it again at every start does.
// Fewer triangles where nobody sees the difference; with `still` one mesh for each material.

const KEEP = { least: 300 /* triangles: a mesh this light stays as it is */, texture: 4096, kinds: { position: 3, normal: 3, color: 3, uv: 2, skinIndex: 4, skinWeight: 4 }, weights: { normal: 0.25, color: 0.5, uv: 1 } };

/** `tools`: { search, materials, things, nameOf, simplifier }. `simplifier` is meshoptimizer's. Gives { data, before, after, meshes, notes }. */
async function keepOf(tools, wanted, { still, share, error }) {
  const notes = new Set(), make = tools.things()[wanted], found = make ? [make()] : tools.search(wanted), [root] = found;
  if (found.length > 1) throw new Error(`${found.length} things match ${wanted}; use an #id from inspect`);
  if (!root) throw new Error(`nothing is called ${wanted}; put it into window.game.things, or see inspect`);
  root.updateWorldMatrix(true, true);
  const { simplifier } = tools;
  await simplifier.ready;
  const inverse = root.matrixWorld.clone().invert();
  let before = 0, after = 0;

  /** The corners of a mesh as plain lists, moved by `matrix`; and for each material its triangles. */
  function listsOf(o, matrix) {
    const { attributes: from, index, groups } = o.geometry, count = from.position.count, lists = {};
    for (const [key, size] of Object.entries(KEEP.kinds)) {
      if (!from[key] || (key === 'color' && !tools.materials(o).some(m => m.vertexColors))) continue;
      const out = lists[key] = new Float32Array(count * size);
      for (let i = 0; i < count; i++) for (let a = 0; a < Math.min(size, from[key].itemSize); a++) out[i * size + a] = from[key].getComponent(i, a);
    }
    if (!lists.normal) { o.geometry.computeVertexNormals(); return listsOf(o, matrix); }
    for (const key of Object.keys(from)) if (!(key in KEEP.kinds) && key !== 'tangent') notes.add(`${tools.nameOf(o)}: its ${key} is not in the file`);
    if (Object.keys(o.geometry.morphAttributes ?? {}).length) notes.add(`${tools.nameOf(o)}: its morph targets are not in the file`);
    let triangles = index ? Uint32Array.from(index.array) : Uint32Array.from({ length: count }, (_, i) => i);
    if (matrix) {
      const m = matrix.elements, turn = [m[5] * m[10] - m[6] * m[9], m[6] * m[8] - m[4] * m[10], m[4] * m[9] - m[5] * m[8], m[2] * m[9] - m[1] * m[10], m[0] * m[10] - m[2] * m[8], m[1] * m[8] - m[0] * m[9], m[1] * m[6] - m[2] * m[5], m[2] * m[4] - m[0] * m[6], m[0] * m[5] - m[1] * m[4]];
      const mirrored = matrix.determinant() < 0;
      for (let i = 0; i < count * 3; i += 3) {
        const [x, y, z] = lists.position.subarray(i, i + 3), [u, v, w] = lists.normal.subarray(i, i + 3);
        for (let a = 0; a < 3; a++) lists.position[i + a] = m[a] * x + m[4 + a] * y + m[8 + a] * z + m[12 + a];
        const n = [0, 1, 2].map(a => (turn[a] * u + turn[3 + a] * v + turn[6 + a] * w) * (mirrored ? -1 : 1)), l = Math.hypot(...n) || 1;
        for (let a = 0; a < 3; a++) lists.normal[i + a] = n[a] / l;
      }
      if (mirrored) for (let i = 0; i < triangles.length; i += 3) [triangles[i], triangles[i + 1]] = [triangles[i + 1], triangles[i]];
    }
    const all = tools.materials(o), end = Math.min(triangles.length, o.geometry.drawRange.start + o.geometry.drawRange.count);
    const parts = all.length > 1 && groups.length ? groups.map(g => [all[g.materialIndex], triangles.slice(g.start, Math.min(end, g.start + g.count))]) : [[all[0], triangles.slice(o.geometry.drawRange.start, end)]];
    return parts.filter(([m, list]) => m && list.length).map(([material, list]) => ({ material, lists, triangles: list }));
  }

  /** Corners that are the same in everything become one. Only what the triangles use stays. */
  function welded({ lists, triangles }) {
    const seen = new Map(), place = new Int32Array(lists.position.length / 3).fill(-1), kept = [], keys = Object.entries(lists).map(([key, list]) => [list, KEEP.kinds[key]]);
    const out = triangles.map(v => {
      if (place[v] < 0) {
        let name = '';
        for (const [list, size] of keys) for (let a = 0; a < size; a++) name += `${Math.round(list[v * size + a] * 1e4)},`;
        if (!seen.has(name)) { seen.set(name, kept.length); kept.push(v); }
        place[v] = seen.get(name);
      }
      return place[v];
    });
    return { lists: pick(lists, kept), triangles: out };
  }
  const pick = (lists, kept) => Object.fromEntries(Object.entries(lists).map(([key, list]) => {
    const size = KEEP.kinds[key], out = new Float32Array(kept.length * size);
    kept.forEach((v, i) => { for (let a = 0; a < size; a++) out[i * size + a] = list[v * size + a]; });
    return [key, out];
  }));

  function lighter(part) {
    const { lists, triangles } = welded(part), count = lists.position.length / 3, most = Math.max(KEEP.least, Math.ceil(triangles.length / 3 * share));
    before += part.triangles.length / 3;
    if (triangles.length / 3 <= most) { after += triangles.length / 3; return { ...part, lists, triangles }; }
    const seen = Object.keys(KEEP.weights).filter(key => lists[key]), wide = seen.reduce((sum, key) => sum + KEEP.kinds[key], 0), also = new Float32Array(count * wide);
    let at = 0;
    for (const key of seen) { const size = KEEP.kinds[key]; for (let i = 0; i < count; i++) for (let a = 0; a < size; a++) also[i * wide + at + a] = lists[key][i * size + a]; at += size; }
    const [left] = simplifier.simplifyWithAttributes(triangles, lists.position, 3, also, wide, seen.flatMap(key => Array(KEEP.kinds[key]).fill(KEEP.weights[key])), null, most * 3, error / simplifier.getScale(lists.position, 3));
    after += left.length / 3;
    return { ...part, ...welded({ lists, triangles: left }) };
  }

  // ---- The file
  const json = { asset: { version: '2.0', generator: 'game-mcp' }, extensionsUsed: ['KHR_mesh_quantization'], extensionsRequired: ['KHR_mesh_quantization'], scene: 0, scenes: [{ nodes: [0] }], nodes: [], meshes: [], materials: [], accessors: [], bufferViews: [] };
  const chunks = [], known = new Map(), pictures = new Map(), [FLOAT, BYTE, UBYTE, USHORT, UINT] = [5126, 5120, 5121, 5123, 5125];
  let size = 0;
  const view = (list, more = {}) => {
    const bytes = new Uint8Array(list.buffer, list.byteOffset, list.byteLength), pad = (4 - bytes.length % 4) % 4;
    json.bufferViews.push({ buffer: 0, byteOffset: size, byteLength: bytes.length, ...more });
    chunks.push(bytes, new Uint8Array(pad)); size += bytes.length + pad;
    return json.bufferViews.length - 1;
  };
  const accessor = (list, type, componentType, count, more = {}, byteStride = 0) => json.accessors.push({ bufferView: view(list, byteStride ? { byteStride } : {}), componentType, count, type, ...more }) - 1;
  /** 0..1 or -1..1 in small whole numbers, each corner at a multiple of four bytes. */
  const small = (list, wide, Kind, most) => { const count = list.length / wide, out = new Kind(count * 4); for (let i = 0; i < count; i++) for (let a = 0; a < wide; a++) out[i * 4 + a] = Math.round(Math.max(-1, Math.min(1, list[i * wide + a])) * most); return out; };

  async function pictureOf(texture) {
    if (!texture) return undefined;
    if (!pictures.has(texture)) {
      const { image } = texture, wide = image?.width, high = image?.height;
      if (!wide || !high || wide > KEEP.texture || high > KEEP.texture || ArrayBuffer.isView(image.data)) { notes.add(`the texture ${texture.name || '(no name)'} cannot be put into the file`); pictures.set(texture, undefined); return undefined; }
      const canvas = document.createElement('canvas');
      canvas.width = wide; canvas.height = high;
      const context = canvas.getContext('2d', { willReadFrequently: true });
      context.drawImage(image, 0, 0);
      const { data } = context.getImageData(0, 0, wide, high), clear = data.some((v, i) => i % 4 === 3 && v < 250), mimeType = clear ? 'image/png' : 'image/jpeg';
      const blob = await new Promise(done => canvas.toBlob(done, mimeType, 0.9)), wrap = { 1000: 10497, 1001: 33071, 1002: 33648 };
      (json.images ??= []).push({ bufferView: view(new Uint8Array(await blob.arrayBuffer())), mimeType });
      (json.samplers ??= []).push({ magFilter: 9729, minFilter: 9987, wrapS: wrap[texture.wrapS] ?? 10497, wrapT: wrap[texture.wrapT] ?? 10497 });
      (json.textures ??= []).push({ source: json.images.length - 1, sampler: json.samplers.length - 1 });
      pictures.set(texture, json.textures.length - 1);
    }
    const index = pictures.get(texture);
    return index === undefined ? undefined : { index };
  }
  async function materialOf(m) {
    if (known.has(m)) return known.get(m);
    if (m.isShaderMaterial || m.isRawShaderMaterial) notes.add(`${m.name || m.type}: its shader is not in the file; give it back by name after loading`);
    else if (!m.isMeshStandardMaterial) notes.add(`${m.name || m.type}: a ${m.type} comes back as MeshStandardMaterial; put your own there by name after loading`);
    const colour = m.color ?? { r: 1, g: 1, b: 1 }, out = { name: m.name || `material-${known.size + 1}`, pbrMetallicRoughness: { baseColorFactor: [colour.r, colour.g, colour.b, m.transparent ? m.opacity : 1], metallicFactor: m.metalness ?? 0, roughnessFactor: m.roughness ?? 1 } };
    if (m.side === 2) out.doubleSided = true;
    if (m.transparent) out.alphaMode = 'BLEND'; else if (m.alphaTest > 0) Object.assign(out, { alphaMode: 'MASK', alphaCutoff: m.alphaTest });
    if (m.emissive && m.emissiveIntensity > 0) out.emissiveFactor = [m.emissive.r, m.emissive.g, m.emissive.b].map(v => Math.min(1, v * m.emissiveIntensity));
    const [map, normal] = [await pictureOf(m.map), await pictureOf(m.normalMap)];
    if (map) out.pbrMetallicRoughness.baseColorTexture = map;
    if (normal) out.normalTexture = normal;
    for (const key of ['roughnessMap', 'metalnessMap', 'aoMap', 'emissiveMap', 'alphaMap', 'bumpMap']) if (m[key]) notes.add(`${out.name}: its ${key} is not in the file`);
    known.set(m, json.materials.push(out) - 1);
    return known.get(m);
  }
  async function primitiveOf({ material, lists, triangles }) {
    const count = lists.position.length / 3, low = [1, 1, 1].map(() => Infinity), high = low.map(() => -Infinity), attributes = {};
    lists.position.forEach((v, i) => { low[i % 3] = Math.min(low[i % 3], v); high[i % 3] = Math.max(high[i % 3], v); });
    attributes.POSITION = accessor(lists.position, 'VEC3', FLOAT, count, { min: low, max: high });
    attributes.NORMAL = accessor(small(lists.normal, 3, Int8Array, 127), 'VEC3', BYTE, count, { normalized: true }, 4);
    if (lists.color) attributes.COLOR_0 = accessor(small(lists.color, 3, Uint16Array, 65535), 'VEC3', USHORT, count, { normalized: true }, 8);
    const picture = material.map ?? material.normalMap;
    if (lists.uv && picture) attributes.TEXCOORD_0 = accessor(picture.flipY ? lists.uv.map((v, i) => (i % 2 ? 1 - v : v)) : lists.uv, 'VEC2', FLOAT, count);
    if (lists.skinIndex) {
      const weight = small(lists.skinWeight, 4, Uint8Array, 255);
      for (let i = 0; i < weight.length; i += 4) weight[i] += 255 - weight[i] - weight[i + 1] - weight[i + 2] - weight[i + 3]; // together exactly 1
      attributes.JOINTS_0 = accessor(Uint8Array.from(lists.skinIndex), 'VEC4', UBYTE, count);
      attributes.WEIGHTS_0 = accessor(weight, 'VEC4', UBYTE, count, { normalized: true });
    }
    const wide = count > 65535, indices = accessor(wide ? triangles : Uint16Array.from(triangles), 'SCALAR', wide ? UINT : USHORT, triangles.length);
    return { attributes, indices, material: await materialOf(material) };
  }
  async function meshFrom(name, parts) {
    const primitives = [];
    for (const part of parts) primitives.push(await primitiveOf(lighter(part))); // in turn: two may share a material that is not written yet
    return json.meshes.push({ name, primitives }) - 1;
  }

  if (still) {
    const kinds = new Map();
    json.nodes.push({ name: root.name || wanted, children: [] });
    root.traverseVisible(o => {
      if (!o.isMesh || !o.geometry?.attributes.position) return;
      if (o.isSkinnedMesh) { notes.add(`${tools.nameOf(o)} has bones and is left out: keep it by itself, without --still`); return; }
      const places = o.isInstancedMesh ? Array.from({ length: o.count }, (_, i) => { const m = o.matrixWorld.clone(); o.getMatrixAt(i, m); return m.premultiply(o.matrixWorld); }) : [o.matrixWorld];
      for (const place of places) for (const part of listsOf(o, place.clone().premultiply(inverse))) {
        const key = `${part.material.uuid} ${Object.keys(part.lists)}`;
        kinds.set(key, [...kinds.get(key) ?? [], part]);
      }
    });
    for (const parts of kinds.values()) {
      const lists = {}, total = parts.reduce((sum, it) => sum + it.lists.position.length / 3, 0), triangles = new Uint32Array(parts.reduce((sum, it) => sum + it.triangles.length, 0));
      for (const key of Object.keys(parts[0].lists)) lists[key] = new Float32Array(total * KEEP.kinds[key]);
      let corner = 0, at = 0;
      for (const it of parts) {
        for (const [key, list] of Object.entries(it.lists)) lists[key].set(list, corner * KEEP.kinds[key]);
        triangles.set(it.triangles.map(v => v + corner), at);
        corner += it.lists.position.length / 3; at += it.triangles.length;
      }
      const { material } = parts[0], name = `${root.name || wanted}-${material.name || json.meshes.length + 1}`;
      json.nodes[0].children.push(json.nodes.push({ name, mesh: await meshFrom(name, [{ material, lists, triangles }]) }) - 1);
    }
    if (!json.meshes.length) throw new Error(`${wanted} has no mesh without bones`);
  } else {
    const numbers = new Map(), skinned = [];
    await (async function add(o, isRoot) {
      const node = { name: o.name || (isRoot ? wanted : '') }, number = json.nodes.push(node) - 1, children = [];
      numbers.set(o, number);
      if (!isRoot) { o.updateMatrix(); node.matrix = [...o.matrix.elements]; }
      try { const extras = JSON.parse(JSON.stringify(o.userData ?? {})); if (Object.keys(extras).length) node.extras = extras; } catch { notes.add(`${tools.nameOf(o)}: its userData is not in the file`); }
      if (o.isInstancedMesh) notes.add(`${tools.nameOf(o)}: only the first of ${o.count} is in the file; --still keeps all`);
      if (o.isMesh && o.geometry?.attributes.position) node.mesh = await meshFrom(node.name, listsOf(o));
      if (o.isSkinnedMesh) skinned.push([node, o.skeleton]);
      if (o.isPoints || o.isLine || o.isSprite || o.isLight) notes.add(`${tools.nameOf(o)}: a ${o.type} is not in the file`);
      for (const child of o.children) children.push(await add(child, false));
      if (children.length) node.children = children;
      return number;
    })(root, true);
    for (const [node, skeleton] of skinned) {
      const joints = skeleton.bones.map(bone => numbers.get(bone));
      if (joints.includes(undefined)) throw new Error(`the bones of ${node.name} are outside of ${wanted}: keep the thing around both`);
      const same = (json.skins ??= []).findIndex(skin => String(skin.joints) === String(joints));
      node.skin = same >= 0 ? same : json.skins.push({ joints, inverseBindMatrices: accessor(new Float32Array(skeleton.boneInverses.flatMap(m => m.elements)), 'MAT4', FLOAT, joints.length) }) - 1;
    }
    if (!json.meshes.length) throw new Error(`${wanted} has no mesh`);
  }

  json.buffers = [{ byteLength: size }];
  const text = new TextEncoder().encode(JSON.stringify(json)), head = Math.ceil(text.length / 4) * 4, file = new Uint8Array(28 + head + size), words = new DataView(file.buffer);
  file.fill(32, 20, 20 + head); file.set(text, 20);
  [0x46546c67, 2, file.length, head, 0x4e4f534a].forEach((v, i) => words.setUint32(i * 4, v, true));
  words.setUint32(20 + head, size, true); words.setUint32(24 + head, 0x004e4942, true);
  let to = 28 + head;
  for (const chunk of chunks) { file.set(chunk, to); to += chunk.length; }
  const data = await new Promise(done => { const reader = new FileReader(); reader.onload = () => done(reader.result.split(',')[1]); reader.readAsDataURL(new Blob([file])); });
  return { data, before: Math.round(before), after: Math.round(after), notes: [...notes] };
}

