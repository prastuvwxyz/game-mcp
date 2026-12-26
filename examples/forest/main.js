// The edge of a forest at a lake. Arrow keys walk, 1 to 4 choose morning, noon, evening or night, R is rain. Phones get a light version; `?light` and `?full` choose one.
import * as THREE from 'three/webgpu';
import * as TSL from 'three/tsl';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { HDRLoader } from 'three/addons/loaders/HDRLoader.js';
import { day } from './day.js';
import { trees } from './tree.js';
import { ao } from 'three/addons/tsl/display/GTAONode.js';
import { bloom } from 'three/addons/tsl/display/BloomNode.js';
import { grass, wind } from './grass.js';
import { ground, water } from './ground.js';
import { post, rain } from './look-gpu.js';

const START = { x: 1.9, z: 9.5, turn: 0.62 };
const LEVEL = -0.55, SIZE = 96;
const asked = new URLSearchParams(location.search);
const LIGHT = asked.has('light') || (!asked.has('full') && matchMedia('(pointer: coarse)').matches);
let seed = 7;
const random = () => { seed = (seed * 1664525 + 1013904223) >>> 0; return seed / 4294967296; };
const smooth = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };

/** Metres from the middle of the path. */
const fromPath = (x, z) => Math.abs(x - 2.2 * Math.sin(z * 0.16) - 1);
const fromLake = (x, z) => Math.hypot((x + 11) / 1.25, z + 9);
export function height(x, z) {
  const hills = Math.sin(x * 0.11 + 1) * Math.cos(z * 0.09) * 0.9 + Math.sin(x * 0.31 + z * 0.21) * 0.22 + Math.sin(z * 0.47 - x * 0.13) * 0.12;
  const out = Math.hypot(x, z), far = smooth(17, 42, out), rise = far * (5.5 + 2.2 * Math.sin(Math.atan2(z, x) * 3 + 1) + 1.1 * Math.sin(Math.atan2(z, x) * 7)), lake = 1 - smooth(6, 12.5, fromLake(x, z));
  const land = (hills + 0.35) * smooth(0, 5, fromPath(x, z) + 1.2) + rise;
  return land * (1 - lake) - lake * 2.4;
}

const renderer = new THREE.WebGPURenderer({ antialias: true });
renderer.setPixelRatio(Math.min(devicePixelRatio, LIGHT ? 1.25 : 2));
renderer.setSize(innerWidth, innerHeight);
renderer.shadowMap.enabled = true;
renderer.toneMapping = THREE.AgXToneMapping;
renderer.toneMappingExposure = 0.95;
document.body.append(renderer.domElement);
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(55, innerWidth / innerHeight, 0.1, 200);
const pictures = new THREE.TextureLoader(), models = new GLTFLoader();
const picture = async (name, isColour) => {
  const t = await pictures.loadAsync(`./assets/${name}.jpg`);
  t.wrapS = t.wrapT = THREE.RepeatWrapping; t.anisotropy = 8;
  if (isColour) t.colorSpace = THREE.SRGBColorSpace;
  return t;
};
const layer = async (name, more) => ({ map: await picture(`${name}_diff`, true), normal: await picture(`${name}_nor_gl`, false), ...more });
const [sky, meadow, forest, trail, rock, stones, fern] = await Promise.all([
  new HDRLoader().loadAsync('./assets/sky.hdr'),
  layer('leafy_grass', { size: 2.4, tint: [0.42, 0.6, 0.24], weight: at => at.noise.mul(0.5).add(0.6) }),
  layer('forrest_ground_01', { size: 2.6, tint: [0.6, 0.56, 0.45], weight: at => at.noise.oneMinus().mul(1.1) }),
  layer('rocky_trail', { size: 2.2, weight: at => at.mark.mul(1.5), tint: [0.62, 0.56, 0.47] }),
  layer('rock_face_03', { size: 4, weight: at => TSL.smoothstep(0.86, 0.7, at.flat).mul(1.6) }),
  models.loadAsync('./assets/rock_moss_set_01/rock_moss_set_01.gltf'),
  models.loadAsync('./assets/fern_02/fern_02.gltf'),
]);
sky.mapping = THREE.EquirectangularReflectionMapping;
scene.environment = sky;

const time = TSL.uniform(0), wet = TSL.uniform(0), blow = wind(TSL, time);
scene.add(ground(THREE, TSL, { size: SIZE, cells: LIGHT ? 110 : 180, wet, height, layers: [meadow, forest, trail, rock], marks: (x, z) => Math.max(1 - smooth(0.6, 1.7, fromPath(x, z)), 1 - smooth(0, 0.35, height(x, z) - LEVEL)) }));
scene.add(water(THREE, TSL, { size: 34, cells: LIGHT ? 60 : 120, level: LEVEL, height, time, at: [-11, -9] }));
const isGrassy = (x, z) => fromPath(x, z) > 1.3 && height(x, z) > LEVEL + 0.3;
const meadowGrass = grass(THREE, TSL, { count: LIGHT ? 7000 : 42000, blades: LIGHT ? 5 : 7, tall: 0.34, height, blow, random, where: r => { const a = r() * 6.283, d = Math.sqrt(r()) * (LIGHT ? 18 : 30), x = Math.cos(a) * d, z = Math.sin(a) * d; return isGrassy(x, z) && Math.sin(x * 0.6) * Math.cos(z * 0.5) + r() > 0.15 ? [x, z] : null; } });
scene.add(meadowGrass);

/** Puts copies of a model's parts on the ground, one draw for each part. */
function scatter(model, name, count, { where, scale: [least, most], sink = 0, pick = () => true, material = m => m, shadow = true }) {
  const parts = [];
  model.scene.updateMatrixWorld(true);
  model.scene.traverse(o => { if (o.isMesh && pick(o)) parts.push(o); });
  const spots = [];
  for (let tries = 0; spots.length < count && tries < count * 40; tries++) { const spot = where(random); if (spot) spots.push(spot); }
  const it = new THREE.Object3D();
  parts.forEach((part, k) => {
    const own = spots.filter((_, i) => i % parts.length === k), geometry = part.geometry.clone().applyMatrix4(part.matrixWorld);
    geometry.computeBoundingBox();
    const { min, max } = geometry.boundingBox;
    geometry.translate(-(min.x + max.x) / 2, -min.y, -(min.z + max.z) / 2);
    const mesh = new THREE.InstancedMesh(geometry, material(part.material), own.length);
    own.forEach(([x, z], i) => { const s = least + random() * (most - least); it.position.set(x, height(x, z) - sink * s, z); it.rotation.set(0, random() * 6.283, 0); it.scale.setScalar(s); it.updateMatrix(); mesh.setMatrixAt(i, it.matrix); });
    mesh.name = `${name} ${k + 1}`; mesh.castShadow = shadow; mesh.receiveShadow = true;
    scene.add(mesh);
  });
}
/** The model's own picture is coarse from near by: the grain of the cliff goes over it. */
function grained(old) {
  const { float, luminance, materialColor, normalMap, texture, triplanarTexture } = TSL, stone = new THREE.MeshStandardNodeMaterial({ map: old.map, normalMap: old.normalMap, roughness: 0.92 });
  stone.colorNode = materialColor.mul(luminance(triplanarTexture(texture(rock.map), null, null, float(0.9)).rgb).mul(3.2).add(0.35));
  return stone;
}
const triangles = o => o.geometry.index.count / 3;
const anywhere = d => r => { const x = (r() - 0.5) * d, z = (r() - 0.5) * d; return [x, z]; };
scatter(stones, 'stone', LIGHT ? 12 : 46, { pick: o => !LIGHT || triangles(o) < 6000, material: LIGHT ? m => m : grained, scale: [0.35, 1.3], sink: 0.12, where: r => { const [x, z] = anywhere(44)(r), up = height(x, z) - LEVEL; return fromPath(x, z) > 2.4 && Math.hypot(x - START.x, z - START.z) > 7 && ((up > -0.25 && up < 0.5) || r() > 0.93) ? [x, z] : null; } });
scatter(fern, 'fern', LIGHT ? 40 : 130, { pick: o => !LIGHT || triangles(o) < 1000, shadow: !LIGHT, scale: [0.7, 1.5], where: r => { const [x, z] = anywhere(46)(r); return isGrassy(x, z) && Math.hypot(x, z) > 7 ? [x, z] : null; } });

const wood = [];
for (let tries = 0; wood.length < (LIGHT ? 85 : 210) && tries < 16000; tries++) {
  const a = random() * 6.283, d = 9 + Math.sqrt(random()) * 37, x = Math.cos(a) * d, z = Math.sin(a) * d;
  if (fromPath(x, z) < 2.6 || height(x, z) < LEVEL + 0.45 || fromLake(x, z) < 13 || wood.some(t => Math.hypot(t.x - x, t.z - z) < 2.6)) continue;
  wood.push({ x, y: height(x, z) - 0.1, z, scale: 0.75 + random() * 0.75, turn: random() * 6.283 });
}
for (let kind = 0; kind < 3; kind++) scene.add(trees(THREE, TSL, { spots: wood.filter((_, i) => i % 3 === kind), blow, random, tall: 6 + kind * 1.6, bark: ['#5b4a39', '#6a5a48', '#4a4038'][kind], ...(LIGHT && { cards: 230, leaf: 1.5, light: true }) }));

const light = day(THREE, TSL, scene, { sky, turn: 34, shadow: LIGHT ? 1024 : 2048 });
const drops = rain(THREE, TSL, time, { count: LIGHT ? 2500 : 6000, random });
scene.add(drops);
const finish = LIGHT ? null : post(THREE, TSL, renderer, scene, camera, { ao, bloom });
const you = { ...START };
let hour = 10, steps = 0, isRaining = false;
const held = new Set();
function draw() {
  camera.position.set(you.x, Math.max(height(you.x, you.z), LEVEL) + 1.65, you.z);
  camera.rotation.set(-0.09, you.turn, 0, 'YXZ');
  light.set(hour, { x: you.x - Math.sin(you.turn) * 12, y: 0, z: you.z - Math.cos(you.turn) * 12 }, isRaining ? 1 : 0);
  drops.visible = isRaining;
  wet.value = isRaining ? 1 : 0;
  if (finish) finish.render(); else renderer.render(scene, camera);
}
const HOURS = { Digit1: 6.5, Digit2: 10, Digit3: 17.8, Digit4: 0 };
function press(key) { if (HOURS[key] !== undefined) hour = HOURS[key]; if (key === 'KeyR') isRaining = !isRaining; }
function step(count = 1) {
  for (let i = 0; i < count; i++) {
    steps++;
    if (held.has('ArrowLeft')) you.turn += 0.02;
    if (held.has('ArrowRight')) you.turn -= 0.02;
    const go = (held.has('ArrowUp') ? 1 : 0) - (held.has('ArrowDown') ? 1 : 0), x = you.x - Math.sin(you.turn) * go * 0.045, z = you.z - Math.cos(you.turn) * go * 0.045;
    if (height(x, z) > LEVEL - 0.35 && Math.hypot(x, z) < 26) Object.assign(you, { x, z });
  }
  time.value = steps / 60;
  draw();
}
addEventListener('resize', () => { renderer.setSize(innerWidth, innerHeight); camera.aspect = innerWidth / innerHeight; camera.updateProjectionMatrix(); draw(); });
await renderer.init();
draw();
window.game = { get scene() { return 'walk'; }, get state() { return { ...you, hour, isRaining, steps, backend: renderer.backend.isWebGPUBackend ? 'webgpu' : 'webgl2', isLight: LIGHT }; }, press, hold(key, down) { if (down) held.add(key); else held.delete(key); }, step };
if (!asked.has('manual')) {
  addEventListener('keydown', e => { press(e.code); held.add(e.code); }); addEventListener('keyup', e => held.delete(e.code));
  renderer.setAnimationLoop(() => step(1));
}
