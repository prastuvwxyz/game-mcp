// Who walks in the house of the small game of fear. From boxes and balls (bricks.js), moved without a skeleton.
import * as THREE from 'three';
import { build } from './bricks.js';

const skin = '#7a7163', gown = '#4b4e44';

/** Thin, too long in the arms, never quite still. `walk(time, pace, reach)` moves it. */
export function follower() {
  const all = new THREE.Group(), limb = (parts, at) => { const it = build(parts); it.position.set(...at); all.add(it); return it; };
  // The gown hangs in folds from the shoulders; the hair hides the face, for a face that is seen is only a mask.
  const folds = Array.from({ length: 9 }, (_, i) => { const a = i / 9 * Math.PI * 2; return { box: [0.2, 0.95 + (i % 3) * 0.07, 0.05], cut: 0.018, thin: [0.62, 1], at: [Math.sin(a) * 0.17, -0.27 - (i % 3) * 0.035, Math.cos(a) * 0.12], turn: [0.1 * Math.cos(a) * -1, a, 0], colour: i % 2 ? '#41443a' : '#383b32', low: i % 4 ? '#15130f' : '#1c0705' }; });
  const body = limb([{ box: [0.36, 0.5, 0.17], cut: 0.07, thin: [1.16, 0.8], at: [0, 0.4, 0], colour: gown, low: '#33352d' }, { box: [0.44, 0.1, 0.13], cut: 0.045, at: [0, 0.65, 0], colour: skin, low: gown }, ...folds, ...[[0.04, 0.44], [0.07, 0.36], [0.02, 0.3], [0.06, 0.22]].map(([x, y], i) => ({ box: [0.09 - i * 0.012, 0.13, 0.02], cut: 0.01, at: [x, y, 0.09], turn: [0, 0, i], colour: '#1a0403' }))], [0, 1.12, 0]);
  const strands = Array.from({ length: 17 }, (_, i) => { const a = (i / 17) * Math.PI * 2 + 0.2, front = Math.cos(a) > 0.5; return { box: [0.052, 0.5 + (i % 4) * 0.09, 0.022], cut: 0.008, thin: [1.5, 1], at: [Math.sin(a) * 0.115, 0.07 - (i % 4) * 0.045, Math.cos(a) * 0.12 + 0.02 + (front ? 0.02 : 0)], turn: [0, a, (i % 3 - 1) * 0.05], colour: i % 3 ? '#0d0b0a' : '#1b1613', low: '#050404' }; }).filter((_, i) => i !== 0);
  const head = limb([{ ball: [0.12], size: [0.86, 1.25, 1], at: [0, 0.2, 0.02], colour: skin, low: '#5b5146' }, { ball: [0.127], size: [0.95, 0.9, 1.02], at: [0, 0.27, 0.01], colour: '#0d0b0a' }, { tube: [0.04, 0.05, 0.2], at: [0, 0, 0], colour: '#6f6557' }, { ball: [0.02], at: [0.045, 0.2, 0.122], colour: '#d8d2bd' }, { ball: [0.009], at: [0.045, 0.2, 0.142], colour: '#000' }, { ball: [0.035], size: [0.7, 2, 0.5], at: [0.01, 0.09, 0.11], colour: '#120404' }, ...strands], [0, 1.86, 0.03]);
  const arm = s => limb([{ box: [0.06, 0.55, 0.065], cut: 0.024, at: [0, -0.26, 0], colour: skin, low: '#6d6354' }, { ball: [0.036], at: [0, -0.53, 0], colour: '#6d6354' }, { box: [0.05, 0.6, 0.055], cut: 0.02, at: [0, -0.8, 0.05], turn: [-0.18, 0, 0], colour: '#7d7261', low: '#3c332a' }, ...[-0.03, -0.01, 0.012, 0.034].map((x, i) => ({ box: [0.012, 0.26 - (i % 2) * 0.04, 0.016], cut: 0.004, thin: [2, 1.5], at: [x, -1.2, 0.13], turn: [-0.25, 0, x * 5], colour: '#4a4035', low: '#0f0b08' }))], [s * 0.22, 1.79, 0]);
  const leg = s => limb([{ box: [0.08, 0.9, 0.09], cut: 0.03, at: [0, -0.43, 0], colour: '#756a59', low: '#2b231c' }, { box: [0.075, 0.05, 0.22], cut: 0.02, at: [0, -0.87, 0.05], colour: '#3a3027' }], [s * 0.08, 0.9, 0]);
  const arms = [arm(-1), arm(1)], legs = [leg(-1), leg(1)];
  all.walk = (time, pace, reach) => { const t = time * 5.2, jerk = Math.sin(time * 23) * Math.sin(time * 3.7) > 0.72 ? 0.35 : 0; legs.forEach((it, i) => { it.rotation.x = Math.sin(t + i * Math.PI) * 0.42 * pace; }); arms.forEach((it, i) => { it.rotation.x = -reach * 1.35 + Math.sin(t + i * Math.PI) * 0.2 * pace * (1 - reach); it.rotation.z = (i ? 1 : -1) * 0.06; }); head.rotation.z = 0.3 + jerk; head.rotation.x = 0.12; body.rotation.x = 0.1 + reach * 0.1; all.position.y = Math.abs(Math.sin(t)) * 0.03 * pace; };
  all.walk(0, 0, 0); return all;
}
