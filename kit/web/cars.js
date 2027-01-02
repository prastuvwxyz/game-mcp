// Cars from a few parts (bricks.js), and how a car moves on a flat street. Forward is -z; `wheels` turn and steer.
import * as THREE from 'three';
import { build } from './bricks.js';

const T = Math.PI / 2, glass = '#0d1420', black = '#15161c';
const wheel = r => [{ tube: [r, r, 0.26], turn: [0, 0, T], round: 20, colour: '#121217' }, { tube: [r * 0.64, r * 0.64, 0.28], turn: [0, 0, T], round: 10, colour: '#a8adba', of: 'metal' }, { tube: [r * 0.2, r * 0.2, 0.3], turn: [0, 0, T], round: 8, colour: '#33353f', of: 'metal' }];

/** kind: 'sport' | 'sedan' | 'van' | 'police'. The paint is a material of its own, so that it can be changed at any time. */
export function car(kind = 'sedan', colour = '#d9303e') {
  const all = new THREE.Group(), paint = new THREE.MeshStandardMaterial({ color: colour, roughness: 0.22, metalness: 0.55, envMapIntensity: 1.5 }), low = kind === 'sport', tall = kind === 'van', L = tall ? 4.9 : 4.5, W = 1.92, h = low ? 0.46 : 0.58, y = low ? 0.5 : 0.58, base = low ? 1.36 : 1.42;
  const body = build([ // in the colour of the paint
    { box: [W, h, L], cut: 0.13, at: [0, y, 0] }, { box: [W * 0.94, low ? 0.2 : 0.26, L * 0.36], cut: 0.09, thin: [0.94, 0.86], at: [0, y + h / 2 + 0.05, -L * 0.29] }, { box: [W * 0.94, low ? 0.24 : 0.26, L * 0.2], cut: 0.08, thin: [0.94, 0.9], at: [0, y + h / 2 + 0.07, L * 0.385] },
    tall ? { box: [W * 0.97, 1.05, L * 0.68], cut: 0.12, thin: [0.92, 0.93], at: [0, y + h / 2 + 0.5, L * 0.13] } : { box: [W * 0.7, 0.07, L * 0.25], cut: 0.03, at: [0, y + h / 2 + (low ? 0.53 : 0.64), L * 0.09] }, ...[-0.31, 0.31].map(z => ({ box: [0.16, 0.34, 1.02], cut: 0.07, at: [W / 2 - 0.02, y + 0.08, z * L], both: true })), ...(low ? [{ box: [W * 0.9, 0.06, 0.3], cut: 0.02, at: [0, y + 0.62, L * 0.46] }, { box: [0.06, 0.26, 0.2], cut: 0.02, at: [W * 0.36, y + 0.48, L * 0.46], both: true }] : []),
  ].map(it => ({ ...it, colour: '#fff' })), { stuff: paint });
  const rest = build([
    ...(tall ? [{ box: [W * 0.9, 0.44, 0.1], cut: 0.03, at: [0, y + 0.86, -L * 0.205], turn: [0.16, 0, 0], colour: glass, of: 'glass' }, { box: [0.05, 0.4, 1.1], cut: 0.02, at: [W * 0.462, y + 0.88, -L * 0.05], colour: glass, of: 'glass', both: true }] : [{ box: [W * 0.88, low ? 0.5 : 0.6, L * 0.47], cut: 0.08, thin: [0.8, 0.56], at: [0, y + h / 2 + (low ? 0.25 : 0.32), L * 0.09], colour: glass, of: 'glass' }]),
    { box: [W * 0.99, 0.16, L * 0.96], cut: 0.05, at: [0, y - h / 2 + 0.03, 0], colour: black }, { box: [W * 0.66, 0.17, 0.08], cut: 0.03, at: [0, y - 0.03, -L / 2], colour: black }, { box: [0.46, 0.12, 0.1], cut: 0.03, at: [W * 0.33, y + 0.13, -L / 2 + 0.03], turn: [0, -0.16, -0.1], colour: '#e9f4ff', of: 'light', both: true }, { box: [low ? 0.72 : 0.42, 0.1, 0.06], cut: 0.02, at: [W * (low ? 0.27 : 0.35), y + 0.15, L / 2], colour: '#ff2038', of: 'light', both: true },
    { box: [0.5, 0.14, 0.05], cut: 0.01, at: [0, y - 0.06, L / 2 + 0.01], colour: '#d7d9e0' }, { tube: [0.06, 0.06, 0.16], at: [0.5, y - 0.21, L / 2], turn: [T, 0, 0], colour: '#8a8e9a', of: 'metal', both: true }, { box: [0.22, 0.13, 0.12], cut: 0.04, at: [W / 2 + 0.05, y + h / 2 + 0.16, -L * 0.12], colour: black, both: true }, ...[-1, 1].map(s => ({ box: [0.012, 0.02, L * 0.3], cut: 0.003, at: [s * (W / 2 + 0.004), y + 0.06, 0.1], colour: '#3a3c48' })),
    ...(kind === 'police' ? [{ box: [W + 0.03, 0.34, L * 0.36], cut: 0.04, at: [0, y + 0.02, 0.1], colour: '#f1f3f8' }, { box: [1.1, 0.08, 0.26], cut: 0.03, at: [0, y + h / 2 + 0.72, L * 0.07], colour: black }, { box: [0.62, 0.09, 0.05], cut: 0.02, at: [0, y - 0.18, -L / 2 - 0.08], colour: '#4c505c', of: 'metal' }] : []),
  ]); all.add(body, rest); all.paint = paint; all.lights = [];
  if (kind === 'police') for (const [s, tone] of [[-1, '#ff2440'], [1, '#2f6bff']]) { const it = build([{ box: [0.46, 0.15, 0.22], cut: 0.05, at: [s * 0.27, y + h / 2 + 0.82, L * 0.07], colour: tone, of: 'light' }]); all.add(it); all.lights.push(it); }
  const r = low ? 0.37 : 0.35; all.wheels = [[-1, -1], [1, -1], [-1, 1], [1, 1]].map(([a, b]) => { const hold = new THREE.Group(), it = build(wheel(r)); hold.position.set(a * (W / 2 - 0.09), r, b * base); hold.add(it); all.add(hold); return { hold, it, isFront: b < 0 }; });
  all.roll = (far, steer) => all.wheels.forEach(({ hold, it, isFront }) => { it.rotation.x -= far / r; if (isFront) hold.rotation.y = -steer * 0.5; }); return all;
}

/** One step of a car: `it` has { x, z, turn, vx, vz }, `want` { gas: -1 to 1, steer: -1 to 1, brake }. It slides when the hand brake is on. Returns how fast it goes ahead. */
export function drive(it, { gas = 0, steer = 0, brake = false }, dt, { most = 42, push = 15, grip = 7 } = {}) {
  const sin = Math.sin(it.turn), cos = Math.cos(it.turn), ahead = it.vx * sin - it.vz * cos, side = it.vx * cos + it.vz * sin, sign = Math.sign(gas), isStopping = sign && Math.sign(ahead) === -sign && Math.abs(ahead) > 1;
  let v = ahead + gas * dt * (isStopping ? push * 2.4 : push * Math.max(0, 1 - Math.abs(ahead) / (gas < 0 ? most * 0.35 : most))); v *= Math.exp(-dt * (brake ? 0.9 : gas ? 0.05 : 0.45)); const s = side * Math.exp(-dt * (brake ? 1.1 : grip));
  it.turn += steer * dt * 2.5 * Math.min(1, Math.abs(ahead) / 7) * Math.sign(ahead || 1) * (1 - Math.min(0.55, Math.abs(ahead) / most * 0.6)) * (brake ? 1.55 : 1); it.slide = Math.abs(s);
  const a = Math.sin(it.turn), b = Math.cos(it.turn); it.vx = a * v + b * s; it.vz = -b * v + a * s; it.x += it.vx * dt; it.z += it.vz * dt; return v;
}
