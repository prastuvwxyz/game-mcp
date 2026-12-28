// A city at night for three.js: streets in a grid, houses with lit windows, lamps, palms. The same grid is the map, the
// way for the police and the line of the navigation (`way`).
//
//     const city = new City({ blocks: 6, seed: 7 }); scene.add(city.group); [x, z] = city.keepOut(x, z, 1); city.way(from, to) // corners
//
// Street i lies at x = i * city.pitch, and so do those along x.
import * as THREE from 'three';
import { build } from './bricks.js';
import { dice, road, shops, windows } from './facades.js';
import { stand } from './poles.js';

const PAINT = ['#3a2f55', '#243a5c', '#4b2b4a', '#2c4750', '#54323a', '#30304a'], NEON = ['#ff3d9a', '#29d9ff', '#ffb02e', '#9b5bff', '#3dffb0'];

export class City {
  group = new THREE.Group(); houses = []; lamps = [];

  constructor({ blocks = 6, pitch = 62, wide = 17, seed = 7 } = {}) {
    Object.assign(this, { blocks, pitch, wide, size: blocks * pitch }); const roll = dice(seed), place = [], normal = [], uv = [], colour = [], signs = [], poles = [], [face, light] = windows(roll);
    const side = (a, b, h, n, tone, u) => { const long = Math.hypot(b[0] - a[0], b[1] - a[1]); for (const [p, y, s] of [[a, 0, 0], [b, 0, 1], [b, h, 1], [a, 0, 0], [b, h, 1], [a, h, 0]]) { place.push(p[0], y, p[1]); normal.push(...n); uv.push(u + Math.round(long / 2.3) * s / 8, y / 2.9 / 16 + u); colour.push(tone.r, tone.g, tone.b); } };
    const low = [[], [], []], front = (a, b, n, u) => { const long = Math.round(Math.hypot(b[0] - a[0], b[1] - a[1]) / 4.6) / 8; for (const [p, y, s] of [[a, 0, 0], [b, 0, 1], [b, 3.4, 1], [a, 0, 0], [b, 3.4, 1], [a, 3.4, 0]]) { low[0].push(p[0], y, p[1]); low[1].push(...n); low[2].push(u + long * s, y / 3.4); } };
    for (let i = 0; i < blocks; i++) for (let k = 0; k < blocks; k++) {
      const x0 = i * pitch + wide / 2 + 3.4, z0 = k * pitch + wide / 2 + 3.4, room = pitch - wide - 6.8; if ((i * 7 + k * 3) % 11 === 4) { for (let n = 0; n < 9; n++) poles.push(['palm', x0 + roll() * room, z0 + roll() * room]); continue; } // a park
      const parts = roll() < 0.3 ? [[0, 0, 1, 1]] : [[0, 0, 0.49, 0.49], [0.51, 0, 0.49, 0.49], [0, 0.51, 0.49, 0.49], [0.51, 0.51, 0.49, 0.49]], mid = 1 - Math.hypot(i - blocks / 2 + 0.5, k - blocks / 2 + 0.5) / blocks;
      for (const [a, b, c, d] of parts) {
        const x = x0 + a * room, z = z0 + b * room, w = c * room, deep = d * room, h = 9 + roll() ** 1.6 * 62 * mid + mid * 8, tone = new THREE.Color(PAINT[Math.floor(roll() * PAINT.length)]), u = Math.floor(roll() * 8) / 8; this.houses.push({ x, z, w, d: deep, h });
        side([x, z + deep], [x + w, z + deep], h, [0, 0, 1], tone, u); side([x + w, z], [x, z], h, [0, 0, -1], tone, u); side([x + w, z + deep], [x + w, z], h, [1, 0, 0], tone, u); side([x, z], [x, z + deep], h, [-1, 0, 0], tone, u);
        for (const [p, q, n] of [[[x, z + deep + 0.08], [x + w, z + deep + 0.08], [0, 0, 1]], [[x + w, z - 0.08], [x, z - 0.08], [0, 0, -1]], [[x + w + 0.08, z + deep], [x + w + 0.08, z], [1, 0, 0]], [[x - 0.08, z], [x - 0.08, z + deep], [-1, 0, 0]]]) front(p, q, n, Math.floor(roll() * 8) / 8);
        signs.push({ box: [w + 1.3, 0.3, deep + 1.3], cut: 0.06, at: [x + w / 2, 3.55, z + deep / 2], colour: '#1d1b2e' });
        const neon = NEON[Math.floor(roll() * NEON.length)]; signs.push({ box: [w + 0.3, 0.8, deep + 0.3], cut: 0.05, at: [x + w / 2, h, z + deep / 2], colour: '#1b1a28' }, { box: [w * 0.4, 2, deep * 0.4], cut: 0.1, at: [x + w / 2, h + 1.2, z + deep / 2], colour: '#232235' });
        if (roll() < 0.5) signs.push({ box: [w + 0.5, 0.22, deep + 0.5], cut: 0.05, at: [x + w / 2, h - 0.8, z + deep / 2], colour: neon, of: 'light' }); if (roll() < 0.55) signs.push({ box: [w * 0.6, 1.5, 0.3], cut: 0.05, at: [x + w / 2, 4.4, z + (b ? deep + 0.2 : -0.2)], colour: neon, of: 'light' }); if (roll() < 0.45) signs.push({ box: [0.3, 5 + roll() * 7, 1.4], cut: 0.05, at: [x + (a ? w + 0.3 : -0.3), 11, z + deep * roll()], colour: neon, of: 'light' });
      }
    }
    const shaped = lists => { const it = new THREE.BufferGeometry(); ['position', 'normal', 'uv', 'color'].forEach((name, i) => lists[i] && it.setAttribute(name, new THREE.Float32BufferAttribute(lists[i], i === 2 ? 2 : 3))); return it; };
    this.group.add(new THREE.Mesh(shaped(low), new THREE.MeshBasicMaterial({ map: shops(roll) })), new THREE.Mesh(shaped([place, normal, uv, colour]), new THREE.MeshStandardMaterial({ map: face, emissiveMap: light, emissive: '#fff', emissiveIntensity: 1.25, vertexColors: true, roughness: 0.6 })), build(signs));
    const ground = new THREE.Mesh(new THREE.PlaneGeometry(this.size + pitch * 2, this.size + pitch * 2), new THREE.MeshStandardMaterial({ map: road(pitch, wide), roughness: 0.34, metalness: 0.15 })); ground.material.map.repeat.set(blocks + 2, blocks + 2); ground.rotation.x = -Math.PI / 2; ground.position.set(this.size / 2, 0, this.size / 2); ground.receiveShadow = true; this.group.add(ground);
    for (let i = 0; i <= blocks; i++) for (let k = 0; k <= blocks; k++) for (const [a, b, turn] of [[0.3, 0, 0], [0.72, 0, 0], [0, 0.28, 1], [0, 0.7, 1]]) { const x = i * pitch + a * pitch + (a ? 0 : wide / 2 + 1), z = k * pitch + b * pitch + (b ? 0 : wide / 2 + 1); if (x < this.size && z < this.size) { poles.push(['lamp', x, z, turn]); if ((i + k) % 2) poles.push(['palm', x + (turn ? 0.4 : 16), z + (turn ? 9 : 0.4)]); } }
    this.lamps = stand(this.group, poles, roll);
  }

  /** The way out of a house for something `r` wide: the nearest side. Also says what it hit. */
  keepOut(x, z, r) {
    for (const it of this.houses) { const a = x - (it.x - r), b = it.x + it.w + r - x, c = z - (it.z - r), d = it.z + it.d + r - z, least = Math.min(a, b, c, d); if (least > 0) return least === a ? [it.x - r, z, [-1, 0]] : least === b ? [it.x + it.w + r, z, [1, 0]] : least === c ? [x, it.z - r, [0, -1]] : [x, it.z + it.d + r, [0, 1]]; }
    const edge = this.wide / 2, X = Math.max(-edge, Math.min(this.size + edge, x)), Z = Math.max(-edge, Math.min(this.size + edge, z)); return [X, Z, X !== x || Z !== z ? [Math.sign(X - x), Math.sign(Z - z)] : null];
  }
  /** Corners from one place to another along the streets. */
  way(from, to) {
    const p = this.pitch, near = v => Math.max(0, Math.min(this.blocks, Math.round(v / p))) * p, offX = Math.abs(from.x - near(from.x)), offZ = Math.abs(from.z - near(from.z)), alongZ = offX < offZ; // on which street it starts
    const goal = Math.abs(to.x - near(to.x)) < Math.abs(to.z - near(to.z)) ? [near(to.x), to.z] : [to.x, near(to.z)], points = alongZ ? [[near(from.x), from.z], [near(from.x), near(goal[1])], [near(goal[0]), near(goal[1])], goal] : [[from.x, near(from.z)], [near(goal[0]), near(from.z)], [near(goal[0]), near(goal[1])], goal];
    return points.filter((it, i) => !i || Math.hypot(it[0] - points[i - 1][0], it[1] - points[i - 1][1]) > 0.5);
  }
  /** Is there no house between them? */
  sees(a, b) { const far = Math.hypot(b.x - a.x, b.z - a.z), n = Math.ceil(far / 5); for (let i = 1; i < n; i++) { const x = a.x + (b.x - a.x) * i / n, z = a.z + (b.z - a.z) * i / n; if (this.houses.some(h => x > h.x && x < h.x + h.w && z > h.z && z < h.z + h.d)) return false; } return true; }
}
