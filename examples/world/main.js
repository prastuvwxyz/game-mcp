// Four square kilometres of hills that never hold more than LIMIT bytes. Arrows drive, Space is faster, L leaves out the levels of detail.
import * as THREE from 'three';
import { mergeGeometries, mergeVertices } from './vendor/BufferGeometryUtils.js';
import { MeshoptSimplifier } from './vendor/meshopt_simplifier.module.js';
import { lod, picture, simpler } from './lod.js';
import { World } from './world.js';

const SIZE = 2000, TILE = 80, CELLS = 32, DOTS = 256, LIMIT = 20e6;
const SEED = Number(new URLSearchParams(location.search).get('seed') ?? 7);
/** The same place always looks the same, whenever its tile is loaded. */
const hash = (x, z, k = 0) => { let h = Math.imul(x | 0, 374761393) ^ Math.imul(z | 0, 668265263) ^ Math.imul(k + SEED, 1442695041); h = Math.imul(h ^ (h >>> 13), 1274126177); return ((h ^ (h >>> 16)) >>> 0) / 4294967296; };
const smooth = t => t * t * (3 - 2 * t);
const noise = (x, z) => {
  const i = Math.floor(x), j = Math.floor(z), u = smooth(x - i), v = smooth(z - j);
  return (hash(i, j) * (1 - u) + hash(i + 1, j) * u) * (1 - v) + (hash(i, j + 1) * (1 - u) + hash(i + 1, j + 1) * u) * v;
};
const height = (x, z) => noise(x / 210, z / 210) * 46 + noise(x / 60, z / 60) * 9 + noise(x / 17, z / 17) * 1.2;
const woods = (x, z) => noise(x / 130 + 40, z / 130 + 9) + (noise(x / 24, z / 24) - 0.5) * 0.12, isWood = (x, z) => woods(x, z) > 0.5;

const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
renderer.toneMapping = THREE.ACESFilmicToneMapping;
document.body.append(renderer.domElement);
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(60, 1, 0.3, 420), label = document.getElementById('label');
scene.background = new THREE.Color('#a9c1d4');
scene.fog = new THREE.Fog('#a9c1d4', 90, 250);
const sun = new THREE.DirectionalLight('#fff1d6', 2.6);
sun.position.set(0.5, 1, 0.3);
scene.add(sun, new THREE.HemisphereLight('#cfe2f5', '#6d6a48', 1.5));

// ---- Models with far too many triangles, and their simpler levels
await MeshoptSimplifier.ready;
/** A ball with bumps, as from a scan. */
function lump(detail, squash, rough, seed) {
  const ball = new THREE.IcosahedronGeometry(1, detail);
  ball.deleteAttribute('normal'); ball.deleteAttribute('uv');
  const shape = mergeVertices(ball), at = shape.attributes.position, v = new THREE.Vector3();
  for (let i = 0; i < at.count; i++) {
    v.fromBufferAttribute(at, i);
    const d = 1 + rough * (noise(v.x * 2 + seed, v.y * 2 + v.z * 2.3) - 0.5) + rough * 0.35 * (noise(v.x * 6 + seed, v.y * 6 + v.z * 7) - 0.5);
    at.setXYZ(i, v.x * d, v.y * d * squash, v.z * d);
  }
  shape.computeVertexNormals();
  return shape;
}
const paint = color => new THREE.MeshStandardMaterial({ color, roughness: 0.95 });
const stoneShape = lump(24, 0.7, 0.9, 3), crownShape = mergeGeometries([[0, 5.6, 0, 1.7], [1.2, 4.5, 0.4, 1.3], [-1.1, 4.7, 0.6, 1.35], [0.2, 4.4, -1.2, 1.3], [-0.3, 4.1, 1.2, 1.1]].map(([x, y, z, size], i) => lump(11, 0.85, 0.55, 11 + i * 7).scale(size, size, size).translate(x, y, z)));
const trunkShape = new THREE.CylinderGeometry(0.16, 0.32, 3.6, 14, 6).translate(0, 1.7, 0);
const stone = paint('#8b8378'), leaf = paint('#4f7034'), bark = paint('#5e4a38');
const less = (shape, share) => simpler(THREE, MeshoptSimplifier, shape, share, 0.2);
const far = [{ geometry: less(crownShape, 0.03), material: leaf }, { geometry: less(trunkShape, 0.2), material: bark }];
const treeLevels = [
  { parts: [{ geometry: crownShape, material: leaf }, { geometry: trunkShape, material: bark }], to: 25 },
  { parts: [{ geometry: less(crownShape, 0.2), material: leaf }, { geometry: trunkShape, material: bark }], to: 60 },
  { parts: far, to: 110 },
  { ...picture(THREE, renderer, treeParts(), { edge: '#3c5a27' }), to: 270 },
];
function treeParts() { return [{ geometry: crownShape, material: leaf }, { geometry: trunkShape, material: bark }]; }
const stoneLevels = [{ parts: [{ geometry: stoneShape, material: stone }], to: 18 }, { parts: [{ geometry: less(stoneShape, 0.12), material: stone }], to: 60 }, { parts: [{ geometry: less(stoneShape, 0.01), material: stone }], to: 270 }];
const all = levels => [{ ...levels[0], to: 270 }];
const wood = [lod(THREE, { levels: treeLevels, most: 6000 }), lod(THREE, { levels: all(treeLevels), most: 6000 })];
const rocks = [lod(THREE, { levels: stoneLevels, most: 1500 }), lod(THREE, { levels: all(stoneLevels), most: 1500 })];
wood.forEach(it => { it.object.name = 'trees'; }); rocks.forEach(it => { it.object.name = 'stones'; });
scene.add(...wood.map(it => it.object), ...rocks.map(it => it.object));
let plain = 0;
/** Shared by all tiles: small bumps, so the ground is not smooth near by. */
const blades = (() => {
  const wide = 128, dots = new Uint8Array(wide * wide * 4);
  for (let i = 0; i < wide * wide; i++) dots.fill(60 + hash(i % wide, Math.floor(i / wide), 99) * 190, i * 4, i * 4 + 4);
  const it = new THREE.DataTexture(dots, wide, wide);
  it.wrapS = it.wrapT = THREE.RepeatWrapping;
  it.repeat.set(26, 26);
  Object.assign(it, { generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, anisotropy: 4, needsUpdate: true });
  return it;
})();

// ---- A tile: ground with its own picture, and where trees and stones stand
const made = { tiles: 0, dropped: 0 };
function load(i, j) {
  if (Math.abs((i + 0.5) * TILE) > SIZE / 2 || Math.abs((j + 0.5) * TILE) > SIZE / 2) return null; // the end of the world
  const n = CELLS + 1, at = new Float32Array(n * n * 3), up = new Float32Array(n * n * 3), uv = new Float32Array(n * n * 2), index = new Uint16Array(CELLS * CELLS * 6), v = new THREE.Vector3();
  for (let b = 0, k = 0; b < n; b++) {
    for (let a = 0; a < n; a++, k++) {
      const x = (i + a / CELLS) * TILE, z = (j + b / CELLS) * TILE;
      at.set([x, height(x, z), z], k * 3);
      v.set(height(x - 1, z) - height(x + 1, z), 2, height(x, z - 1) - height(x, z + 1)).normalize().toArray(up, k * 3); // from the hills, so no line between tiles
      uv.set([(a / CELLS * (DOTS - 1) + 0.5) / DOTS, (b / CELLS * (DOTS - 1) + 0.5) / DOTS], k * 2);
      if (a < CELLS && b < CELLS) index.set([k, k + n, k + 1, k + 1, k + n, k + n + 1], (b * CELLS + a) * 6);
    }
  }
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.BufferAttribute(at, 3)); geometry.setAttribute('normal', new THREE.BufferAttribute(up, 3)); geometry.setAttribute('uv', new THREE.BufferAttribute(uv, 2));
  geometry.setIndex(new THREE.BufferAttribute(index, 1));
  const dots = new Uint8Array(DOTS * DOTS * 4), step = TILE / (DOTS - 1);
  for (let b = 0, k = 0; b < DOTS; b++) {
    for (let a = 0; a < DOTS; a++, k += 4) {
      const x = i * TILE + a * step, z = j * TILE + b * step, dry = noise(x / 23, z / 23), fine = 0.84 + 0.3 * noise(x * 1.7, z * 1.7), dark = 1 - 0.28 * smooth(Math.min(1, Math.max(0, (woods(x, z) - 0.42) * 7)));
      dots.set([(88 + dry * 50) * fine * dark, (104 + dry * 14) * fine * dark, (52 + dry * 16) * fine * dark, 255], k);
    }
  }
  const map = new THREE.DataTexture(dots, DOTS, DOTS);
  Object.assign(map, { colorSpace: THREE.SRGBColorSpace, generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, anisotropy: 4, needsUpdate: true });
  const ground = new THREE.Mesh(geometry, new THREE.MeshLambertMaterial({ map, bumpMap: blades, bumpScale: 5 }));
  ground.name = 'ground';
  const trees = [], stones = [];
  for (let k = 0; k < 170; k++) {
    const x = (i + hash(i, j, k * 5 + 1)) * TILE, z = (j + hash(i, j, k * 5 + 2)) * TILE, spot = { x, y: height(x, z) - 0.15, z, turn: hash(i, j, k * 5 + 3) * 6.283, scale: 0.75 + hash(i, j, k * 5 + 4) * 0.7 };
    if (k < 8) stones.push({ ...spot, scale: spot.scale * 1.1 }); else if (isWood(x, z)) trees.push(spot);
  }
  scene.add(ground);
  for (const it of wood) it.put(`${i},${j}`, trees);
  for (const it of rocks) it.put(`${i},${j}`, stones);
  made.tiles++;
  return { ground, bytes: at.byteLength + up.byteLength + uv.byteLength + index.byteLength + Math.ceil(dots.byteLength * 4 / 3) + (trees.length + stones.length) * 64 };
}
function free(things, i, j) {
  if (!things) return;
  scene.remove(things.ground);
  things.ground.geometry.dispose(); things.ground.material.map.dispose(); things.ground.material.dispose();
  for (const it of [...wood, ...rocks]) it.take(`${i},${j}`);
  made.dropped++;
}
const world = new World({ size: TILE, near: 3.4, far: 4.4, limit: LIMIT, load, free, weigh: things => things?.bytes ?? 0 });

// ---- Driving
/** Begins on open ground with a wood ahead. */
function begin() {
  let best = null;
  for (let k = 0; k < 400; k++) {
    const x = (hash(k, 1) - 0.5) * 900, z = (hash(k, 2) - 0.5) * 900, turn = hash(k, 3) * 6.283, at = d => [x - Math.sin(turn) * d, z - Math.cos(turn) * d];
    const score = (isWood(...at(0)) || isWood(...at(12)) ? 0 : 1) * [25, 45, 70, 100, 140].filter(d => isWood(...at(d))).length + (height(x, z) - height(...at(90))) / 20;
    if (!best || score > best.score) best = { score, x, z, turn };
  }
  return { x: best.x, z: best.z, turn: best.turn };
}
const you = begin(), held = new Set();
let steps = 0;
function resize() { renderer.setSize(innerWidth, innerHeight); camera.aspect = innerWidth / innerHeight; camera.updateProjectionMatrix(); }
function move() {
  steps++;
  const go = (held.has('ArrowUp') ? 1 : 0) - (held.has('ArrowDown') ? 1 : 0), fast = held.has('Space') ? 1.2 : 0.4, way = { x: -Math.sin(you.turn) * go * fast, z: -Math.cos(you.turn) * go * fast };
  if (held.has('ArrowLeft')) you.turn += 0.025;
  if (held.has('ArrowRight')) you.turn -= 0.025;
  world.update(you.x, you.z, { x: way.x * 90, z: way.z * 90 });
  const x = you.x + way.x, z = you.z + way.z;
  if (Math.max(Math.abs(x), Math.abs(z)) < SIZE / 2 - 5 && world.has(x, z)) Object.assign(you, { x, z });
}
function draw() {
  camera.position.set(you.x, height(you.x, you.z) + 2.6, you.z);
  camera.rotation.set(-0.05, you.turn, 0, 'YXZ');
  [wood, rocks].forEach(pair => pair.forEach((it, k) => { it.object.visible = k === plain; if (k === plain) it.update(camera.position); }));
  renderer.render(scene, camera);
  const s = state();
  label.textContent = `${s.megabytes} of ${LIMIT / 1e6} MB, ${s.tiles} tiles (${s.dropped} dropped)\ntrees: ${s.trees.join(' + ')}\n${Math.round(renderer.info.render.triangles / 1000)} thousand triangles, levels of detail ${plain ? 'off' : 'on'}`;
}
const state = () => ({ x: you.x, z: you.z, steps, tiles: world.tiles.filter(t => t.things).length, made: made.tiles, dropped: made.dropped, megabytes: Math.round(world.weight / 1e5) / 10, isFull: world.isFull, failed: world.failed.length, levels: !plain, trees: [...wood[plain].counts] });
const press = key => { if (key === 'KeyL') plain = 1 - plain; };
addEventListener('resize', () => { resize(); draw(); });
resize();
for (let i = 0; i < 60; i++) world.update(you.x, you.z);
draw();
window.game = { scene: 'drive', get state() { return state(); }, press, hold(key, down) { if (down) held.add(key); else held.delete(key); }, step(count = 1) { for (let i = 0; i < count; i++) move(); draw(); } };
if (!new URLSearchParams(location.search).has('manual')) {
  addEventListener('keydown', e => { if (!e.repeat) press(e.code); held.add(e.code); }); addEventListener('keyup', e => held.delete(e.code)); addEventListener('blur', () => held.clear());
  renderer.setAnimationLoop(() => window.game.step(1));
}
