// A battlefield for three.js: ash, hills, the bones of a ship, a well of light in the middle; and soldiers by the hundred.
import * as THREE from 'three';
import { build } from './bricks.js';

const dice = seed => () => (seed = seed * 48271 % 2147483647) / 2147483647;
/** How high the ground is. Flat where it is fought over: `flat` are places [x, z, radius]. */
export const hills = flat => (x, z) => { const h = Math.sin(x * 0.021 + 1) * Math.cos(z * 0.018) * 4.4 + Math.sin(x * 0.05 + z * 0.043) * 1.5 + Math.max(0, Math.hypot(x, z) - 170) ** 1.5 * 0.02; let k = 1; for (const [a, b, r] of flat) k = Math.min(k, Math.max(0, Math.hypot(x - a, z - b) - r) / 26); return h * Math.min(1, k); };

export function ground(high, { size = 520, parts = 130, low = '#4a3a34', top = '#a5745a' } = {}) {
  const it = new THREE.PlaneGeometry(size, size, parts, parts).rotateX(-Math.PI / 2), at = it.attributes.position, tones = [], a = new THREE.Color(low), b = new THREE.Color(top), roll = dice(3); for (let i = 0; i < at.count; i++) { const h = high(at.getX(i), at.getZ(i)); at.setY(i, h); const c = a.clone().lerp(b, Math.max(0, Math.min(1, h / 9 + 0.38 + (roll() - 0.5) * 0.3))); tones.push(c.r, c.g, c.b); }
  it.setAttribute('color', new THREE.Float32BufferAttribute(tones, 3)); it.computeVertexNormals(); const mesh = new THREE.Mesh(it, new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.95 })); mesh.receiveShadow = true; return mesh;
}

/** What is left of the last war: ribs of a ship, fallen beams, rocks, wrecks that smoke. */
export function ruins(high, free, seed = 9) {
  const roll = dice(seed), parts = [], rust = ['#4b3a36', '#5b463c', '#3a3a42'], spot = r => { for (;;) { const x = (roll() - 0.5) * 380, z = (roll() - 0.5) * 380; if (free(x, z, r)) return [x, high(x, z), z]; } };
  for (let i = 0; i < 11; i++) for (const s of [-1, 1]) { const x = -95 + i * 13, z = -62 - Math.sin(i * 0.3) * 9, y = high(x, z); parts.push({ box: [1.7, 23 + Math.sin(i * 0.33) * 13, 2.7], cut: 0.35, thin: [0.4, 0.5], at: [x, y + 8, z + s * (16 - i * 0.4)], turn: [s * -0.42, 0, 0], colour: rust[i % 3], low: '#241b1a' }); }
  for (let i = 0; i < 34; i++) { const [x, y, z] = spot(8); parts.push({ box: [1.2 + roll() * 2, 1 + roll() * 2.2, 5 + roll() * 15], cut: 0.25, at: [x, y + roll() * 1.6, z], turn: [roll() * 0.6 - 0.2, roll() * 6, roll() * 0.4], colour: rust[i % 3], low: '#1f1817' }); }
  for (let i = 0; i < 70; i++) { const [x, y, z] = spot(4), s = 1 + roll() * 3.6; parts.push({ box: [s * 1.3, s, s], cut: s * 0.24, thin: [0.6, 0.7], at: [x, y + s * 0.25, z], turn: [roll(), roll() * 6, roll()], colour: '#6d5348', low: '#2e2320' }); }
  return build(parts);
}
/** The bodies of one nation: `many` soldiers in three calls. `lay(i, x, y, z, turn, lean, isThere)`, then `done()`. */
export function troops(many, [a, b, c]) {
  const one = build([{ box: [0.86, 0.8, 0.6], cut: 0.14, thin: [1.15, 0.9], at: [0, 1.55, 0], colour: a, low: '#3a2622' }, { box: [0.4, 0.4, 0.44], cut: 0.1, at: [0, 2.16, 0], colour: b }, { box: [0.3, 0.09, 0.06], cut: 0.02, at: [0, 2.18, -0.23], colour: c, of: 'light' }, { box: [0.28, 1.1, 0.34], cut: 0.07, at: [0.24, 0.56, 0], colour: b, low: '#15161b', both: true }, { box: [0.34, 0.36, 0.44], cut: 0.1, at: [0.52, 1.86, 0], colour: a, both: true }, { box: [0.2, 0.62, 0.22], cut: 0.05, at: [0.5, 1.45, -0.14], turn: [0.7, 0, 0], colour: b, both: true }, { box: [0.15, 0.22, 1.2], cut: 0.05, at: [0.2, 1.3, -0.52], colour: '#1b1d24', of: 'metal' }, { box: [0.6, 0.62, 0.3], cut: 0.08, at: [0, 1.6, 0.42], colour: b }]);
  const group = new THREE.Group(), all = one.children.map(it => { const m = new THREE.InstancedMesh(it.geometry, it.material, many); m.castShadow = it.castShadow; m.frustumCulled = false; group.add(m); return m; }), at = new THREE.Matrix4(), turn = new THREE.Quaternion(), way = new THREE.Euler(), place = new THREE.Vector3(), size = new THREE.Vector3();
  group.lay = (i, x, y, z, a, lean, isThere) => { at.compose(place.set(x, y, z), turn.setFromEuler(way.set(lean, -a, 0, 'YXZ')), size.setScalar(isThere ? 1 : 0)); for (const it of all) it.setMatrixAt(i, at); }; group.done = () => { for (const it of all) it.instanceMatrix.needsUpdate = true; }; return group;
}
/** The well in the middle: rings that turn around a column of light. */
export function well(colour = '#ffc56b') {
  const all = new THREE.Group(), rings = [[11, 0.8, 21], [15, 0.55, 28], [8, 0.5, 35]].map(([r, thick, y], i) => { const it = build([{ ring: [r, thick], turn: [Math.PI / 2, 0, 0], round: 24, colour: '#5d5560', of: 'metal' }, ...Array.from({ length: 6 }, (_, k) => ({ box: [2.4, 1.4, 1.2], cut: 0.2, at: [Math.sin(k * 1.047) * r, 0, Math.cos(k * 1.047) * r], turn: [0, k * 1.047, 0], colour: k % 2 ? '#7a6a58' : colour, of: k % 2 ? 'metal' : 'light' }))]); it.position.y = y; it.rotation.z = i * 0.09; all.add(it); return it; });
  const beam = [[1.1, 0.95], [3.4, 0.2], [7, 0.08]].map(([r, much]) => { const it = new THREE.Mesh(new THREE.CylinderGeometry(r, r, 260, 24, 1, true), new THREE.MeshBasicMaterial({ color: colour, transparent: true, opacity: much, blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide, fog: false })); it.position.y = 130; all.add(it); return it; });
  all.step = time => { rings.forEach((it, i) => { it.rotation.y = time * [0.12, -0.3, 0.06][i]; }); beam[1].scale.x = beam[1].scale.z = 1 + Math.sin(time * 3) * 0.12; }; return all;
}
