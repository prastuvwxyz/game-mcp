// Every model of the corner shop, built from a few round shapes: one geometry with colours each, so many of them draw at once.
import * as THREE from 'three';

/** Puts coloured parts together: [geometry, colour, x, y, z, { turn: [x, y, z], size: [x, y, z] }]. */
export function merged(parts) {
  const place = [], normal = [], color = [], paint = new THREE.Color(), at = new THREE.Matrix4(), spin = new THREE.Quaternion(), euler = new THREE.Euler();
  for (const [shape, tone, x = 0, y = 0, z = 0, { turn = [0, 0, 0], size = [1, 1, 1] } = {}] of parts) {
    const flat = shape.index ? shape.toNonIndexed() : shape.clone();
    flat.applyMatrix4(at.compose(new THREE.Vector3(x, y, z), spin.setFromEuler(euler.set(...turn)), new THREE.Vector3(...size)));
    place.push(...flat.attributes.position.array); normal.push(...flat.attributes.normal.array);
    paint.set(tone);
    for (let i = 0; i < flat.attributes.position.count; i++) color.push(paint.r, paint.g, paint.b);
  }
  const all = new THREE.BufferGeometry();
  for (const [name, list] of Object.entries({ position: place, normal, color })) all.setAttribute(name, new THREE.Float32BufferAttribute(list, 3));
  return all;
}
/** A box with round edges, its middle at 0. */
export function box(w, h, d, round = 0.04) {
  const r = Math.min(round, w / 2.01, h / 2.01, d / 2.01), x = w / 2 - r, y = h / 2 - r, shape = new THREE.Shape();
  shape.absarc(x - 0.001, y - 0.001, 0.001, 0, Math.PI / 2); shape.absarc(-x + 0.001, y - 0.001, 0.001, Math.PI / 2, Math.PI); shape.absarc(-x + 0.001, -y + 0.001, 0.001, Math.PI, Math.PI * 1.5); shape.absarc(x - 0.001, -y + 0.001, 0.001, Math.PI * 1.5, Math.PI * 2);
  const it = new THREE.ExtrudeGeometry(shape, { depth: d - 2 * r, bevelEnabled: true, bevelSize: r, bevelThickness: r, bevelSegments: 3, curveSegments: 1 });
  return it.translate(0, 0, -(d / 2 - r));
}
const ball = (r, w = 16, h = 12) => new THREE.SphereGeometry(r, w, h), rod = (top, low, h, n = 18) => new THREE.CylinderGeometry(top, low, h, n), pill = (r, h) => new THREE.CapsuleGeometry(r, h, 6, 14);
const FRONT = { turn: [Math.PI / 2, 0, 0] };

/** Goods stand on y = 0 and look to +z. */
export const goods = {
  crackers: () => merged([[box(0.24, 0.32, 0.12, 0.05), '#e8493f', 0, 0.16, 0], [rod(0.075, 0.075, 0.13), '#ffe2a0', 0, 0.17, 0, FRONT], [rod(0.045, 0.045, 0.14), '#f2a93b', 0, 0.17, 0, FRONT], [box(0.24, 0.035, 0.05, 0.01), '#ffffff', 0, 0.315, 0]]),
  coffee: () => merged([[rod(0.105, 0.105, 0.24), '#6b3d24', 0, 0.12, 0], [rod(0.108, 0.108, 0.1), '#f4e3c3', 0, 0.12, 0], [rod(0.112, 0.112, 0.05), '#c9452f', 0, 0.265, 0], [ball(0.03, 10, 8), '#6b3d24', 0, 0.12, 0.1, { size: [1, 1.4, 0.4] }]]),
  noodles: () => merged([[box(0.3, 0.24, 0.1, 0.045), '#f6b62c', 0, 0.12, 0], [box(0.3, 0.07, 0.102, 0.03), '#d8432f', 0, 0.075, 0], [new THREE.TorusGeometry(0.045, 0.013, 8, 18), '#fff3cf', 0.05, 0.16, 0.05], [new THREE.TorusGeometry(0.045, 0.013, 8, 18), '#fff3cf', -0.04, 0.16, 0.05]]),
  soap: () => merged([[box(0.18, 0.24, 0.12, 0.05), '#2bb3a3', 0, 0.12, 0], [rod(0.035, 0.045, 0.06), '#ffffff', 0, 0.26, 0], [box(0.1, 0.035, 0.05, 0.015), '#ffffff', 0.03, 0.3, 0], [box(0.12, 0.09, 0.125, 0.02), '#eafff8', 0, 0.12, 0]]),
  eggs: () => merged([[box(0.38, 0.09, 0.27, 0.03), '#8d9aa8', 0, 0.045, 0], ...[-0.12, 0, 0.12].flatMap(x => [-0.065, 0.065].map(z => [ball(0.058), z > 0 ? '#e9b98c' : '#f3cda4', x, 0.125, z, { size: [1, 1.25, 1] }]))]),
  rice: () => merged([[box(0.34, 0.36, 0.2, 0.09), '#f7f3e6', 0, 0.18, 0], [box(0.342, 0.13, 0.206, 0.06), '#3f8f4f', 0, 0.18, 0], [rod(0.07, 0.07, 0.215), '#ffe27a', 0, 0.18, 0, FRONT], [box(0.2, 0.06, 0.07, 0.025), '#e9e1c8', 0, 0.38, 0]]),
};

const SKIN = ['#c98d62', '#a86f48', '#e0ab80', '#8d5a3a'], SHIRT = ['#e2583e', '#2f7fb5', '#f0a92e', '#5b9e57', '#8b5bb0', '#e27a9c', '#2c9c95', '#f3efe2'], LEGS = ['#34425e', '#6a4a3a', '#2d2d38', '#7a7f55'], CLOTH = ['#f0c7b0', '#3c6e71', '#8a3b52', '#e9dcc0'];
/** A person 1.5 m tall who looks to +z. `look` is any number: the same number, the same person. */
export function person(look, { apron = null, cap = null } = {}) {
  const of = (list, by) => list[Math.floor(look / by) % list.length], skin = of(SKIN, 1), shirt = of(SHIRT, 3), kind = cap ? 'cap' : ['short', 'scarf', 'bun', 'cap', 'short', 'long'][Math.floor(look / 7) % 6], hair = of(['#2a1d1a', '#1d1a22', '#4a3226', '#8c8782'], 11), cloth = cap ?? of(CLOTH, 13);
  const top = [
    [pill(0.21, 0.3), shirt, 0, 0.74, 0, { size: [1, 1, 0.82] }], [ball(0.215, 20, 16), skin, 0, 1.25, 0],
    [ball(0.024, 8, 8), '#241a1a', -0.075, 1.27, 0.198], [ball(0.024, 8, 8), '#241a1a', 0.075, 1.27, 0.198], [ball(0.028, 8, 8), skin, 0, 1.225, 0.215],
    [box(0.075, 0.016, 0.02, 0.007), '#8c4238', 0, 1.165, 0.197],
    ...(apron ? [[box(0.31, 0.44, 0.05, 0.02), apron, 0, 0.68, 0.165], [box(0.18, 0.12, 0.05, 0.015), '#fff6df', 0, 0.63, 0.182]] : []),
    ...{
      short: [[ball(0.228, 20, 14), hair, 0, 1.3, -0.03, { size: [1, 0.86, 1] }]],
      scarf: [[ball(0.245, 20, 16), cloth, 0, 1.265, -0.045], [pill(0.2, 0.06), cloth, 0, 1.02, 0, { size: [1.05, 0.75, 0.95] }]],
      bun: [[ball(0.228, 20, 14), hair, 0, 1.3, -0.03, { size: [1, 0.86, 1] }], [ball(0.09), hair, 0, 1.5, -0.1]],
      long: [[ball(0.236, 20, 14), hair, 0, 1.28, -0.045], [box(0.4, 0.34, 0.15, 0.07), hair, 0, 1.1, -0.15]],
      cap: [[ball(0.224, 20, 14), hair, 0, 1.27, -0.035, { size: [1, 0.86, 1] }], [ball(0.232, 20, 10), cloth, 0, 1.335, -0.01, { size: [1, 0.7, 1] }], [box(0.25, 0.03, 0.2, 0.014), cloth, 0, 1.345, 0.22]],
    }[kind],
  ];
  const legs = of(LEGS, 5), material = matte(), group = new THREE.Group(), add = (parts, name, x = 0, y = 0) => { const it = new THREE.Mesh(merged(parts), material); it.name = name; it.position.set(x, y, 0); it.castShadow = true; group.add(it); return it; };
  add(top, 'body');
  const leg = [[pill(0.085, 0.24), legs, 0, -0.2, 0], [box(0.15, 0.09, 0.24, 0.04), '#f2eee4', 0, -0.4, 0.035]], arm = [[pill(0.062, 0.22), shirt, 0, -0.13, 0], [ball(0.07, 12, 10), skin, 0, -0.31, 0]];
  group.userData = { legs: [add(leg, 'left leg', -0.1, 0.46), add(leg, 'right leg', 0.1, 0.46)], arms: [add(arm, 'left arm', -0.25, 0.92), add(arm, 'right arm', 0.25, 0.92)] };
  group.userData.arms.forEach((it, i) => { it.rotation.z = i ? 0.16 : -0.16; });
  return group;
}
let shared = null;
export const matte = () => (shared ??= new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.82 }));

/** Bag on the counter. */
export const bag = () => merged([[box(0.44, 0.4, 0.3, 0.05), '#d9a066', 0, 0.2, 0], [box(0.38, 0.02, 0.24, 0.01), '#7c5230', 0, 0.4, 0]]);
export const scooter = () => merged([
  [rod(0.2, 0.2, 0.1, 22), '#2b2b33', -0.5, 0.2, 0, FRONT], [rod(0.2, 0.2, 0.1, 22), '#2b2b33', 0.55, 0.2, 0, FRONT], [rod(0.09, 0.09, 0.12), '#d9dde2', -0.5, 0.2, 0, FRONT], [rod(0.09, 0.09, 0.12), '#d9dde2', 0.55, 0.2, 0, FRONT],
  [box(0.62, 0.3, 0.26, 0.1), '#e2583e', -0.4, 0.46, 0], [box(0.6, 0.08, 0.24, 0.03), '#e2583e', 0.1, 0.27, 0], [box(0.1, 0.62, 0.3, 0.04), '#e2583e', 0.42, 0.55, 0, { turn: [0, 0, 0.22] }], [box(0.52, 0.09, 0.22, 0.04), '#33292b', -0.36, 0.65, 0],
  [rod(0.022, 0.022, 0.52), '#33292b', 0.35, 0.92, 0, FRONT], [ball(0.075), '#fff3c4', 0.46, 0.8, 0], [box(0.42, 0.38, 0.4, 0.04), '#f6b62c', -0.52, 0.9, 0],
]);
export const tree = () => merged([[rod(0.09, 0.15, 1.2), '#8a5a3c', 0, 0.6, 0], [ball(0.62, 12, 10), '#5fa052', 0, 1.65, 0], [ball(0.45, 12, 10), '#74b45e', 0.38, 1.95, 0.15], [ball(0.42, 12, 10), '#4f8f4b', -0.36, 1.9, -0.12], [rod(0.36, 0.28, 0.34), '#c8714a', 0, 0.14, 0]]);
export const lamp = () => merged([[rod(0.045, 0.07, 2.9), '#3d4a57', 0, 1.45, 0], [box(0.55, 0.06, 0.06, 0.02), '#3d4a57', -0.24, 2.88, 0], [rod(0.06, 0.17, 0.14), '#3d4a57', -0.48, 2.8, 0]]);
export const bench = () => merged([[box(1.1, 0.07, 0.36, 0.02), '#b77a4b', 0, 0.42, 0], [box(0.07, 0.4, 0.3, 0.02), '#7c5230', -0.42, 0.2, 0], [box(0.07, 0.4, 0.3, 0.02), '#7c5230', 0.42, 0.2, 0]]);
