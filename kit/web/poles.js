// Lamps and palms along a street, each kind drawn in one call.
import * as THREE from 'three';
import { build } from './bricks.js';

/** `poles`: [kind, x, z, turn]. Gives where the lamps shine. */
export function stand(group, poles, roll) {
  const T = Math.PI / 2, parts = { lamp: [{ tube: [0.07, 0.11, 7.4], at: [0, 3.7, 0], colour: '#2b2d3b', of: 'metal' }, { box: [0.12, 0.12, 2.2], at: [0, 7.3, -1], colour: '#2b2d3b', of: 'metal' }, { box: [0.34, 0.1, 0.9], cut: 0.03, at: [0, 7.2, -1.9], colour: '#ffd9a0', of: 'light' }], palm: [{ tube: [0.13, 0.22, 6.6], at: [0, 3.3, 0], turn: [0.05, 0, 0.04], round: 7, colour: '#4a3540' }, ...Array.from({ length: 9 }, (_, i) => ({ box: [0.7, 0.07, 2.9], cut: 0.02, thin: [0.4, 1], at: [Math.sin(i * 0.7) * 1.25, 6.45 - (i % 3) * 0.24, Math.cos(i * 0.7) * 1.25], turn: [0.42 + (i % 3) * 0.2, i * 0.7, 0], colour: i % 2 ? '#1f5a4a' : '#2a6d50', low: '#12382f' }))] };
  for (const [kind, list] of Object.entries(parts)) { const all = poles.filter(it => it[0] === kind), at = new THREE.Matrix4(), one = build(list); for (const mesh of one.children) { const many = new THREE.InstancedMesh(mesh.geometry, mesh.material, all.length); all.forEach(([, x, z, turn = roll() * 6], i) => { at.makeRotationY(kind === 'lamp' ? (turn ? T : 0) : turn).setPosition(x, 0, z); many.setMatrixAt(i, at); }); group.add(many); } }
  return poles.filter(it => it[0] === 'lamp').map(([, x, z, turn]) => [x - (turn ? 1.9 : 0), 7.1, z - (turn ? 0 : 1.9)]);
}
