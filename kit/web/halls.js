// A house for three.js from a list of rooms and doors: walls with holes where the doors are, floors, doors that open.
// The same list is the plan on paper (kit/web/rooms.js) and the way of who follows you (`way`).
//
//     const house = new House({ rooms: [{ id: 'hall', name: 'Hall', x: 0, z: 0, w: 16, d: 3 }], doors: [{ id: 'd1', x: 4, z: 0, between: ['hall', 'ward'], lock: 'brass key' }] });
//     scene.add(house.group);  [x, z] = house.walk(from, to, 0.3);  house.open('d1');  house.step(dt);
//
// A door lies on the wall of both rooms: with x between two whole numbers along a wall of one z, or the other way round.
import * as THREE from 'three';
import { build } from './bricks.js';
import { paintedWall, tiles, worn } from './worn.js';

const HIGH = 2.8, WIDE = 1.1, TALL = 2.15;

export class House {
  group = new THREE.Group(); solid = [];

  constructor({ rooms, doors }, { wall = ['#a9a78c', '#4c6258', '#2a332e'], floor = '#6f7468' } = {}) {
    Object.assign(this, { rooms, by: new Map(rooms.map(it => [it.id, it])) }); this.doors = doors.map(it => ({ ...it, isOpen: false, wide: 0 }));
    const walls = [], floors = [], tops = [];
    for (const r of rooms) {
      const { x, z, w, d } = r; floors.push([[x, 0, z + d], [x + w, 0, z + d], [x + w, 0, z], [x, 0, z], [0, 1, 0], w, d]); tops.push([[x, HIGH, z], [x + w, HIGH, z], [x + w, HIGH, z + d], [x, HIGH, z + d], [0, -1, 0], w, d]);
      // Each side from left to right as it is seen from inside, with what it has to leave open.
      for (const [from, to, n] of [[[x, z], [x + w, z], [0, 0, 1]], [[x + w, z], [x + w, z + d], [-1, 0, 0]], [[x + w, z + d], [x, z + d], [0, 0, -1]], [[x, z + d], [x, z], [1, 0, 0]]]) {
        const long = Math.hypot(to[0] - from[0], to[1] - from[1]), way = [(to[0] - from[0]) / long, (to[1] - from[1]) / long], at = s => [from[0] + way[0] * s, from[1] + way[1] * s];
        const holes = doors.filter(it => it.between.includes(r.id)).map(it => [(it.x - from[0]) * way[0] + (it.z - from[1]) * way[1], Math.abs((it.x - from[0]) * way[1] - (it.z - from[1]) * way[0])]).filter(([s, off]) => off < 0.01 && s > 0 && s < long).map(([s]) => s).sort((a, b) => a - b);
        const piece = (a, b, low, high) => { const [p, q] = [at(a), at(b)]; walls.push([[p[0], low, p[1]], [q[0], low, q[1]], [q[0], high, q[1]], [p[0], high, p[1]], n, b - a, high - low, a, low]); };
        let last = 0; for (const s of holes) { piece(last, s - WIDE / 2, 0, HIGH); piece(s - WIDE / 2, s + WIDE / 2, TALL, HIGH); last = s + WIDE / 2; } piece(last, long, 0, HIGH);
      }
    }
    const stuff = map => new THREE.MeshStandardMaterial({ map, roughness: 0.86 });
    this.#add(walls, stuff(worn(wall[0], paintedWall(wall[1], wall[2]), { size: 512 })), HIGH); this.#add(floors, stuff(worn(floor, tiles, { size: 512, seed: 5 })), 2.4); this.#add(tops, stuff(worn('#6d6a5c', null, { size: 128 })), 3);
    for (const it of this.doors) { // the leaf hangs at one side of its frame
      const isAlong = rooms.some(r => it.between.includes(r.id) && (r.z === it.z || r.z + r.d === it.z)), leaf = build([{ box: [WIDE - 0.08, TALL - 0.06, 0.07], cut: 0.012, at: [WIDE / 2, TALL / 2, 0], colour: it.colour ?? '#5b4a38' }, ...[-1, 1].flatMap(s => [{ box: [0.62, 0.7, 0.02], cut: 0.01, at: [WIDE / 2, 1.5, s * 0.04], colour: '#40342a' }, { ball: [0.045], at: [WIDE - 0.14, 1.02, s * 0.08], colour: '#c9a45c', of: 'metal' }])]), hinge = new THREE.Group();
      const frame = build([{ box: [0.1, TALL, 0.2], cut: 0.01, at: [WIDE / 2 + 0.04, TALL / 2, 0], colour: '#2f2620', both: true }, { box: [WIDE + 0.18, 0.1, 0.2], cut: 0.01, at: [0, TALL + 0.04, 0], colour: '#2f2620' }]);
      for (const el of [hinge, frame]) { el.position.set(it.x, 0, it.z); el.rotation.y = isAlong ? 0 : Math.PI / 2; this.group.add(el); } leaf.position.x = -WIDE / 2; hinge.add(leaf); Object.assign(it, { leaf, isAlong });
    }
  }

  #add(list, material, scale) {
    const place = [], normal = [], uv = [];
    for (const [a, b, c, d, n, w, h, u = 0, v = 0] of list) { const at = [[u, v], [u + w, v], [u + w, v + h], [u, v + h]].map(it => it.map(x => x / scale)), points = [a, b, c, d]; for (const i of [0, 1, 2, 0, 2, 3]) { place.push(...points[i]); normal.push(...n); uv.push(...at[i]); } }
    const it = new THREE.BufferGeometry(); for (const [name, all, size] of [['position', place, 3], ['normal', normal, 3], ['uv', uv, 2]]) it.setAttribute(name, new THREE.Float32BufferAttribute(all, size));
    material.side = THREE.DoubleSide; const mesh = new THREE.Mesh(it, material); mesh.receiveShadow = true; this.group.add(mesh);
  }

  roomAt(x, z) { return this.rooms.find(r => x >= r.x && x <= r.x + r.w && z >= r.z && z <= r.z + r.d) ?? null; }
  open(id) { const it = this.doors.find(a => a.id === id); it.isOpen = true; it.lock = null; }
  step(dt) { for (const it of this.doors) { it.wide += ((it.isOpen ? 1 : 0) - it.wide) * (1 - Math.exp(-dt * 5)); it.leaf.rotation.y = -it.wide * 1.9; } }

  /** May somebody `r` wide stand there? In a room and off its walls, or in an open door. */
  isFree(x, z, r = 0.3) {
    if (this.solid.some(s => Math.hypot(x - s.x, z - s.z) < s.r + r)) return false;
    return this.rooms.some(a => x > a.x + r && x < a.x + a.w - r && z > a.z + r && z < a.z + a.d - r) || this.doors.some(it => { const along = it.isAlong ? x - it.x : z - it.z, off = it.isAlong ? z - it.z : x - it.x; return it.isOpen && Math.abs(along) < WIDE / 2 - r * 0.7 && Math.abs(off) < r + 0.25; });
  }
  /** Where a step really ends: along the wall when it goes into one. */
  walk([x, z], [a, b], r) { return this.isFree(a, b, r) ? [a, b] : this.isFree(a, z, r) ? [a, z] : this.isFree(x, b, r) ? [x, b] : [x, z]; }

  /** The doors from one room to another, the fewest; `through(door)` says which may be used. */
  way(from, to, through = it => it.isOpen) {
    const came = new Map([[from, null]]), queue = [from];
    while (queue.length) { const at = queue.shift(); if (at === to) break; for (const it of this.doors) if (it.between.includes(at) && through(it)) { const next = it.between.find(id => id !== at); if (!came.has(next)) { came.set(next, [at, it]); queue.push(next); } } }
    if (!came.has(to)) return null; const doors = []; for (let at = to; came.get(at); at = came.get(at)[0]) doors.unshift(came.get(at)[1]); return doors;
  }
}
