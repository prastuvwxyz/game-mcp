// One map, drawn flat or in 3D, and one look built up in eight stages.
// Keys: 1 to 8 choose the stage, V changes between 2D and 3D, arrows walk.

import * as THREE from 'three';
import { readMap } from './map.js';
import { post, rain } from './look.js';
import { random } from './make.js';

// ---- 1. The map is data. Everything below is made from it.
const map = readMap([
  '##########################',
  '#TT.....T...~~~....TT...T#',
  '#T..H.......~~~......H..T#',
  '#..........~~~..........T#',
  '#.....L....~~~....L......#',
  '#..=====...~~~...=====...#',
  '#..=...====bbb====...=...#',
  '#..=.@.=...~~~...=...=...#',
  '#..=...=...~~~...=.C.=...#',
  '#..=====..~~~....=====...#',
  '#.........~~~........H...#',
  '#T..H....L~~~...T.......T#',
  '#TT.......~~~..TTT.....TT#',
  '##########################',
], {
  '#': { tile: 'wall', solid: true }, '~': { tile: 'water', solid: true }, '=': { tile: 'path' }, b: { tile: 'bridge' }, '.': { tile: 'grass' },
  T: { object: 'tree', solid: true }, H: { object: 'house', solid: true }, L: { object: 'lantern', solid: true }, C: { object: 'chest' }, '@': { object: 'hero' },
}, 'grass');
const STAGES = ['Model', 'Base color', 'Texture', 'Shading', 'Lighting', 'Fog', 'Rain', 'Post-processing'];

const params = new URLSearchParams(location.search), manual = params.get('manual') === '1';
let stage = 0, flat = false, score = 0;
const [start] = map.find('hero'), hero = { x: start.x, y: start.y };
const chests = map.find('chest').map(c => ({ ...c, open: false }));

// ---- 2. Rules: they know the map, not the drawing.
const down = new Set(), axis = (minus, plus) => (down.has(plus) ? 1 : 0) - (down.has(minus) ? 1 : 0);
let time = 0;
function update(dt) {
  time += dt;
  for (const [key, by] of [['x', axis('ArrowLeft', 'ArrowRight')], ['y', axis('ArrowUp', 'ArrowDown')]]) {
    const next = { ...hero, [key]: hero[key] + by * 4 * dt }, r = 0.3;
    const free = [[-r, -r], [r, -r], [-r, r], [r, r]].every(([dx, dy]) => map.free(Math.round(next.x + dx), Math.round(next.y + dy)));
    if (free) hero[key] = next[key];
  }
  for (const c of chests) if (!c.open && Math.hypot(c.x - hero.x, c.y - hero.y) < 0.7) { c.open = true; score++; }
}
function press(code) {
  if (/^Digit[1-8]$/.test(code)) dress(Number(code.at(-1)) - 1);
  if (code === 'KeyV') flat = !flat;
}

// ---- 3. Flat: a tile is a square, an object is a picture on top.
const paper = document.body.appendChild(document.createElement('canvas')), pen = paper.getContext('2d');
const COLORS = { grass: '#6fa35a', path: '#c9a873', wall: '#8b8f98', water: '#3f86c4', bridge: '#9a6b3f' };
const SIGNS = { tree: ['#2f6b3a', 0.45], house: ['#b5533c', 0.48], lantern: ['#ffd36b', 0.2], chest: ['#e0a030', 0.28], hero: ['#f4f4ff', 0.32] };
function drawFlat() {
  const size = Math.floor(Math.min(innerWidth / map.width, innerHeight / map.height));
  const left = (innerWidth - size * map.width) / 2, top = (innerHeight - size * map.height) / 2;
  pen.fillStyle = '#10151c';
  pen.fillRect(0, 0, paper.width, paper.height);
  for (let y = 0; y < map.height; y++) for (let x = 0; x < map.width; x++) {
    pen.fillStyle = COLORS[map.tile(x, y)];
    pen.fillRect(left + x * size, top + y * size, size - 1, size - 1);
  }
  for (const { name, x, y } of [...map.objects.filter(o => o.name !== 'hero'), { name: 'hero', ...hero }]) {
    const [color, r] = SIGNS[name], cx = left + (x + 0.5) * size, cy = top + (y + 0.5) * size;
    pen.fillStyle = color;
    pen.beginPath();
    if (name === 'house' || name === 'chest') pen.rect(cx - r * size, cy - r * size, 2 * r * size, 2 * r * size);
    else pen.arc(cx, cy, r * size, 0, 7);
    pen.fill();
  }
}

// ---- 4. In 3D: a tile is a block, an object is a model. x stays x, the map's y becomes z.
const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.shadowMap.enabled = true;
document.body.prepend(renderer.domElement);
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(42, 1, 0.1, 120);
const rng = random(7);

/** A small picture painted by code, so the example needs no files. */
function texture(base, marks) {
  const canvas = Object.assign(document.createElement('canvas'), { width: 64, height: 64 }), brush = canvas.getContext('2d');
  brush.fillStyle = base;
  brush.fillRect(0, 0, 64, 64);
  marks(brush);
  const image = new THREE.CanvasTexture(canvas);
  image.colorSpace = THREE.SRGBColorSpace; // a picture of colours, not of numbers
  image.anisotropy = 4;
  return image;
}
const dots = (colors, count, w, h) => brush => { for (let i = 0; i < count; i++) { brush.fillStyle = rng.pick(colors); brush.fillRect(rng() * 64, rng() * 64, w, h); } };
const lines = (color, step) => brush => { brush.fillStyle = color; for (let y = 0; y < 64; y += step) brush.fillRect(0, y, 64, 2); };
const bricks = brush => { brush.fillStyle = '#5d626b'; for (let row = 0; row < 4; row++) { brush.fillRect(0, row * 16, 64, 2); for (let x = 0; x < 64; x += 32) brush.fillRect(x + (row % 2) * 16, row * 16, 2, 16); } };
const PAINTS = {
  grass: ['#6fa35a', dots(['#5b8f49', '#83b86a', '#4f7f40'], 260, 2, 5), 1], path: ['#c9a873', dots(['#b39262', '#dcc193', '#a5845a'], 90, 6, 4), 1],
  wall: ['#8b8f98', bricks, 0.9], water: ['#3f86c4', lines('#5b9dd6', 16), 0.08], wood: ['#9a6b3f', lines('#6e4a29', 8), 0.8],
  plaster: ['#e6d8bd', dots(['#d8c8a8', '#efe4cf'], 60, 7, 3), 0.95], roof: ['#b5533c', lines('#8a3a28', 8), 0.8],
  leaves: ['#2f6b3a', dots(['#3d8049', '#24552d'], 160, 5, 5), 1], metal: ['#e0a030', dots(['#f0b850'], 10, 8, 3), 0.35], cloth: ['#dfe6ff', dots(['#c5d0f5'], 40, 4, 4), 0.9],
};
const pictures = Object.fromEntries(Object.entries(PAINTS).map(([name, [base, marks]]) => [name, texture(base, marks)]));
const parts = []; // [mesh, name of its paint]
const add = (name, geometry, paint, x, y, z, parent = scene) => {
  const mesh = new THREE.Mesh(geometry);
  mesh.name = name;
  mesh.position.set(x, y, z);
  mesh.castShadow = mesh.receiveShadow = true;
  parent.add(mesh);
  parts.push([mesh, paint]);
  return mesh;
};

// The same tile many times is one InstancedMesh: one draw call for all grass.
const block = new THREE.BoxGeometry(1, 1, 1), HEIGHTS = { grass: 0, path: 0.02, wall: 0.74, water: -0.25, bridge: 0.08 };
for (const [tile, top] of Object.entries(HEIGHTS)) {
  const cells = [];
  for (let y = 0; y < map.height; y++) for (let x = 0; x < map.width; x++) if (map.tile(x, y) === tile) cells.push([x, y]);
  const many = new THREE.InstancedMesh(block, undefined, cells.length), place = new THREE.Matrix4();
  cells.forEach(([x, y], i) => many.setMatrixAt(i, place.makeTranslation(x, top - 0.5, y)));
  many.name = tile;
  many.receiveShadow = true;
  many.castShadow = tile === 'wall';
  scene.add(many);
  parts.push([many, tile === 'bridge' ? 'wood' : tile]);
}
const lamps = [];
const MODELS = {
  tree(at) { const size = 0.85 + rng() * 0.4; add('trunk', new THREE.CylinderGeometry(0.1, 0.15, 0.8, 7), 'wood', 0, 0.4, 0, at); add('leaves', new THREE.ConeGeometry(0.62, 1.3, 8), 'leaves', 0, 1.3, 0, at); add('leaves', new THREE.ConeGeometry(0.45, 1, 8), 'leaves', 0, 1.95, 0, at); at.scale.setScalar(size); },
  house(at) { add('walls', new THREE.BoxGeometry(1.7, 1.1, 1.5), 'plaster', 0, 0.55, 0, at); const roof = add('roof', new THREE.ConeGeometry(1.45, 0.9, 4), 'roof', 0, 1.55, 0, at); roof.rotation.y = Math.PI / 4; add('door', new THREE.BoxGeometry(0.34, 0.62, 0.06), 'wood', 0, 0.31, 0.76, at); },
  lantern(at) {
    add('post', new THREE.CylinderGeometry(0.05, 0.07, 1.4, 6), 'wood', 0, 0.7, 0, at);
    const bulb = new THREE.Mesh(new THREE.SphereGeometry(0.16, 12, 8)), light = new THREE.PointLight('#ffb765', 0, 9, 1.8);
    bulb.name = 'bulb'; light.name = 'lantern light';
    bulb.position.y = light.position.y = 1.5;
    at.add(bulb, light);
    lamps.push({ bulb, light });
  },
  chest(at) { add('box', new THREE.BoxGeometry(0.6, 0.4, 0.42), 'metal', 0, 0.22, 0, at); },
  hero(at) { add('body', new THREE.CapsuleGeometry(0.24, 0.5, 5, 12), 'cloth', 0, 0.5, 0, at); },
};
const models = map.objects.map(({ name, x, y }) => {
  const at = new THREE.Group();
  at.name = name;
  at.position.set(x, 0, y);
  scene.add(at);
  MODELS[name](at);
  return at;
});
const heroModel = models.find(m => m.name === 'hero');

const sky = new THREE.HemisphereLight('#cfe0ff', '#4a5a3a', 0), sun = new THREE.DirectionalLight('#ffd9a8', 0);
sky.name = 'sky';
sun.name = 'sun';
sun.position.set(-9, 12, 7);
sun.castShadow = true;
sun.shadow.mapSize.set(2048, 2048);
sun.shadow.normalBias = 0.03;
Object.assign(sun.shadow.camera, { left: -17, right: 17, top: 14, bottom: -14, near: 1, far: 45 });
const middle = new THREE.Group();
middle.position.set(map.width / 2, 0, map.height / 2);
middle.add(sun, sun.target);
scene.add(sky, middle);
const drops = rain(THREE, { random: rng, opacity: 0.5 });
scene.add(drops.object);
const finish = post(THREE, renderer, { bloom: 0.8, bright: 1.1, contrast: 1.03, saturation: 1.05, corners: 0.3 });

// ---- 5. The look, one stage at a time. Each keeps what the ones before it added.
function dress(next) {
  stage = next;
  const has = name => stage >= STAGES.indexOf(name);
  for (const paint of Object.keys(PAINTS)) {
    const [base, , rough] = PAINTS[paint], picture = has('Texture') ? { map: pictures[paint] } : { color: base };
    const wet = has('Rain') && (paint === 'path' || paint === 'wall') ? 0.35 : rough;
    const material = !has('Base color') ? new THREE.MeshBasicMaterial({ color: '#9fb4cc', wireframe: true })
      : !has('Shading') ? new THREE.MeshBasicMaterial(picture)
      : new THREE.MeshStandardMaterial({ ...picture, roughness: wet, metalness: paint === 'metal' ? 0.4 : 0 });
    for (const [mesh, name] of parts) if (name === paint) mesh.material = material;
  }
  // Before the lighting stage: even light from everywhere. After it: a low sun, and lanterns that count.
  sky.intensity = has('Lighting') ? 0.55 : 2.6;
  sun.intensity = !has('Lighting') ? 0 : has('Rain') ? 0.9 : 2.2;
  for (const { bulb, light } of lamps) {
    light.intensity = has('Lighting') ? 14 : 0;
    bulb.material = has('Lighting') ? new THREE.MeshStandardMaterial({ color: '#000', emissive: '#ffb765', emissiveIntensity: 4 }) : new THREE.MeshBasicMaterial({ color: '#ffd36b', wireframe: !has('Base color') });
  }
  const air = has('Rain') ? '#5f7184' : has('Lighting') ? '#8fa6bd' : has('Base color') ? '#a9c4dc' : '#10151c';
  scene.background = new THREE.Color(air);
  scene.fog = has('Fog') ? new THREE.Fog(air, 9, 27) : null; // the colour of the sky, or its end shows as a line
  drops.object.visible = has('Rain');
  renderer.toneMapping = has('Lighting') ? THREE.ACESFilmicToneMapping : THREE.NoToneMapping;
  renderer.toneMappingExposure = 1.15;
}

function draw() {
  document.querySelector('#label').textContent = flat ? 'The map, flat' : `${stage + 1}. ${STAGES[stage]}`;
  paper.style.display = flat ? 'block' : 'none';
  if (flat) { drawFlat(); return; }
  heroModel.position.set(hero.x, 0, hero.y);
  models.forEach(m => { if (m.name === 'chest') m.visible = !chests.find(c => c.x === m.position.x && c.y === m.position.z).open; });
  camera.position.set(hero.x + 3, 7.5, hero.y + 10);
  camera.lookAt(hero.x + 3, 0.5, hero.y - 1);
  if (stage === STAGES.length - 1) finish.render(scene, camera); else renderer.render(scene, camera);
}
function fit() {
  renderer.setSize(innerWidth, innerHeight);
  Object.assign(paper, { width: innerWidth, height: innerHeight });
  camera.aspect = innerWidth / innerHeight;
  camera.updateProjectionMatrix();
  draw();
}

const STEP = 1 / 60;
function step() { update(STEP); drops.update(STEP, camera); }
addEventListener('keydown', e => { down.add(e.code); press(e.code); });
addEventListener('keyup', e => down.delete(e.code));
addEventListener('blur', () => down.clear());
addEventListener('resize', fit);
dress(STAGES.length - 1);
fit();
if (!manual) {
  let last = performance.now(), owed = 0;
  renderer.setAnimationLoop(now => {
    owed += Math.min((now - last) / 1000, 0.25);
    last = now;
    for (; owed >= STEP; owed -= STEP) step();
    draw();
  });
}

window.game = {
  get scene() { return flat ? '2d' : '3d'; },
  get state() { return { stage: STAGES[stage], hero, score, chests }; },
  press,
  hold(code, on) { if (on) down.add(code); else down.delete(code); },
  step(n = 1) { for (let i = 0; i < n; i++) step(); draw(); },
};
