// War machines from parts (bricks.js): what is chosen in the bay is what stands on the field. Forward is -z.
//
//     const it = mech({ head: 'visor', core: 'bulwark', left: 'gatling', right: 'cannon', legs: 'biped', back: 'missiles' }, TONES.iron);
//     it.walk(time, pace);  it.point('right')   // where a part is in the world, for a line to its name
import * as THREE from 'three';
import { build } from './bricks.js';
import { ARMS, BACKS, CORES, HEADS, LEGS } from './mechparts.js';

export const TONES = { iron: ['#b3402c', '#3a3f4a', '#ffb24d'], light: ['#e6dcc0', '#8a6a2c', '#7fe8ff'], wild: ['#2f7a5c', '#2a3340', '#c6ff6a'] };
const dark = '#191c23', box = (size, at, colour, more) => ({ box: size, at, colour, ...more });

export function mech({ head, core, left, right, legs, back }, [a, b, c]) {
  const all = new THREE.Group(), body = new THREE.Group(), [leg, off, high] = LEGS[legs](a, b, c), at = {}, foot = `#${new THREE.Color(a).multiplyScalar(0.34).getHexString()}`, used = parts => parts.map(it => (it.colour === a && !it.of ? { low: foot, ...it } : it)), put = (name, parts, x, y, z, into = body) => { const it = build(used(parts)); it.position.set(x, y, z); into.add(it); return (at[name] = it); };
  put('core', CORES[core](a, b, c), 0, 0, 0); put('head', HEADS[head](a, b, c), 0, 1.42, -0.12); put('back', BACKS[back](a, b, c), 0, 0, 0); put('left', ARMS[left](a, b, c), -1.72, 0.95, 0); put('right', ARMS[right](a, b, c), 1.72, 0.95, 0); body.position.y = high + 0.1; all.add(body);
  const hips = put('legs', [box([1.5, 0.5, 0.9], [0, 0, 0], dark, { cut: 0.12 })], 0, high, 0, all), pair = [-1, 1].map(s => { const it = build(used(leg)); it.position.set(s * off, high, 0); if (s < 0) it.scale.x = -1; all.add(it); return it; });
  all.high = high; all.body = body; const spot = { left: [0, -1, -1], right: [0, -1, -1], legs: [0, -high * 0.6, 0], head: [0, 0.4, 0], core: [0, 0.8, -0.8], back: [0, 1.4, 0.9] };
  all.point = name => at[name].localToWorld(new THREE.Vector3(...spot[name]));
  all.walk = (time, pace, aim = 0) => { const t = time * 6.2, isRolling = legs === 'tracks'; pair.forEach((it, i) => { it.rotation.x = isRolling ? 0 : Math.sin(t + i * Math.PI) * 0.46 * pace; }); body.position.y = high + 0.1 + (isRolling ? Math.sin(time * 40) * 0.012 * pace : Math.abs(Math.cos(t)) * 0.17 * pace) + Math.sin(time * 1.7) * 0.025; body.rotation.z = Math.sin(t) * 0.03 * pace; body.rotation.y = aim; at.head.rotation.y = Math.sin(time * 0.6) * 0.22 * (1 - pace); at.left.rotation.x = Math.sin(t) * 0.1 * pace; at.right.rotation.x = -Math.sin(t) * 0.1 * pace; hips.rotation.y = 0; };
  all.kick = (name, much) => { at[name].position.z = much * 0.42; }; return all;
}
