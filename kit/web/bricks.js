/**
 * Things of a few boxes, tubes and balls for three.js: one mesh for each stuff, with cut edges that catch the light. For
 * props, cars, machines, and for the pictures of them in a bag. Larger or finer things: `game-mcp model` (guide: make).
 *
 *     const lamp = build([{ tube: [0.1, 0.12, 0.3], at: [0, 0.15, 0], colour: '#333', of: 'metal' }, { ball: [0.09], at: [0, 0.3, 0], colour: '#ffd', of: 'light' }]);
 *     scene.add(lamp);                                       // a picture of it for a bag: kit/web/photo.js
 *
 * A part: `box: [w, h, d]` with `cut` (its edge) and `thin: [x, z]` (how much of the top is left: a roof, a nose),
 * `tube: [top, bottom, height]`, `ball: [r]`, `ring: [r, thick]`; then `at`, `turn` (radians), `size` (three factors), `of`:
 * 'stuff' | 'metal' | 'light' | 'glass'. `both: true` makes it a second time on the other side of x = 0.
 * `low: '#colour'`: it turns into that towards its foot, as cloth and walls do.
 */
import * as THREE from 'three';

const STUFF = {
  stuff: () => new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.82 }),
  metal: () => new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.38, metalness: 0.55 }),
  glass: () => new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.12, metalness: 0.2 }),
  light: () => new THREE.MeshBasicMaterial({ vertexColors: true, toneMapped: false }),
};

/** A box whose edges are cut: 6 sides, 12 edges, 8 corners. */
export function cutBox([w, h, d], cut = Math.min(w, h, d) * 0.12, [tx, tz] = [1, 1]) {
  const half = [w / 2, h / 2, d / 2], out = [];
  // The corner (a, b, c), each -1 or 1, seen from the side `axis`: pushed in along the two others.
  const at = (s, axis) => { const p = s.map((it, i) => it * (half[i] - (i === axis ? 0 : cut))), k = (p[1] / h) + 0.5; return [p[0] * (1 + (tx - 1) * k), p[1], p[2] * (1 + (tz - 1) * k)]; };
  const face = points => { // turned so that it looks outwards
    const [a, b, c] = points.map(it => new THREE.Vector3(...it)), n = b.clone().sub(a).cross(c.clone().sub(a)), mid = a.clone().add(b).add(c);
    const all = n.dot(mid) < 0 ? [...points].reverse() : points; for (let i = 2; i < all.length; i++) out.push(...all[0], ...all[i - 1], ...all[i]);
  };
  for (const axis of [0, 1, 2]) for (const s of [-1, 1]) {
    const [u, v] = [0, 1, 2].filter(it => it !== axis), corner = (a, b) => { const it = [0, 0, 0]; it[axis] = s; it[u] = a; it[v] = b; return it; };
    face([corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)].map(it => at(it, axis)));
    if (s === 1) for (const a of [-1, 1]) for (const b of [-1, 1]) { const one = corner(0, 0); one[axis] = -1; one[u] = a; one[v] = b; const two = [...one]; two[axis] = 1; face([at(one, u), at(two, u), at(two, v), at(one, v)]); }
  }
  for (const a of [-1, 1]) for (const b of [-1, 1]) for (const c of [-1, 1]) face([0, 1, 2].map(axis => at([a, b, c], axis)));
  const it = new THREE.BufferGeometry(); it.setAttribute('position', new THREE.Float32BufferAttribute(out, 3)); it.computeVertexNormals(); return it;
}

function geometry(it) {
  const round = it.round ?? 14;
  if (it.box) return cutBox(it.box, it.cut, it.thin);
  if (it.tube) return new THREE.CylinderGeometry(...it.tube, round);
  if (it.ring) return new THREE.TorusGeometry(...it.ring, 8, round * 2);
  return new THREE.SphereGeometry(it.ball[0], round, Math.ceil(round * 0.7));
}

const X = new THREE.Vector3(-1, 1, 1);
/** One group, with a mesh for each stuff. Its names: `stuff`, `metal`, `glass`, `light`. */
export function build(parts, own = {}) {
  const lists = {};
  for (const it of parts) for (const isOther of it.both ? [false, true] : [false]) {
    let shape = geometry(it); if (shape.index) shape = shape.toNonIndexed();
    if (it.size) shape.scale(...it.size); if (it.turn) shape.applyMatrix4(new THREE.Matrix4().makeRotationFromEuler(new THREE.Euler(...it.turn))); shape.translate(...(it.at ?? [0, 0, 0]));
    const place = shape.attributes.position.array, normal = shape.attributes.normal.array;
    if (isOther) for (let i = 0; i < place.length; i += 9) { // a mirror turns every triangle around
      for (const list of [place, normal]) for (let k = 0; k < 3; k++) { const a = list[i + 3 + k]; list[i + 3 + k] = list[i + 6 + k]; list[i + 6 + k] = a; } for (let k = 0; k < 9; k += 3) { place[i + k] *= X.x; normal[i + k] *= X.x; }
    }
    const list = lists[it.of ?? 'stuff'] ??= { place: [], normal: [], colour: [] }, { r, g, b } = new THREE.Color(it.colour ?? '#888');
    for (const v of place) list.place.push(v); for (const v of normal) list.normal.push(v); const foot = it.low && new THREE.Color(it.low); let least = Infinity, most = -Infinity; if (foot) for (let i = 1; i < place.length; i += 3) { least = Math.min(least, place[i]); most = Math.max(most, place[i]); }
    for (let i = 0; i < place.length; i += 3) { const k = foot ? 1 - (place[i + 1] - least) / (most - least || 1) : 0; list.colour.push(...(foot ? [r + (foot.r - r) * k, g + (foot.g - g) * k, b + (foot.b - b) * k] : [r, g, b])); }
    shape.dispose();
  }
  const group = new THREE.Group();
  for (const [of, { place, normal, colour }] of Object.entries(lists)) {
    const shape = new THREE.BufferGeometry(); for (const [name, list] of [['position', place], ['normal', normal], ['color', colour]]) shape.setAttribute(name, new THREE.Float32BufferAttribute(list, 3));
    const mesh = new THREE.Mesh(shape, own[of] ?? (STUFF[of].shared ??= STUFF[of]())); mesh.name = of; mesh.castShadow = of !== 'light'; mesh.receiveShadow = of !== 'light'; group.add(mesh);
  }
  return group;
}
