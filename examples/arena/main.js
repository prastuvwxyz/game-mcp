// The page: three.js drawing, input, scenes, the loop, and the window.game hook.

import * as THREE from 'three';
import { HALF, STEP, makeRng, newState, update } from './rules.js';

const params = new URLSearchParams(location.search);
const manual = params.get('manual') === '1';
let seed = Number(params.get('seed') ?? Date.now());

// ---- Picture
const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.shadowMap.enabled = true;
document.body.prepend(renderer.domElement);
const view = new THREE.Scene();
view.background = new THREE.Color('#1c2430');
const camera = new THREE.PerspectiveCamera(45, 1, 0.1, 100);
view.add(new THREE.HemisphereLight('#dfe9ff', '#3a4a3a', 1.6));
const sun = new THREE.DirectionalLight('#fff2d8', 2.4);
sun.name = 'sun';
sun.position.set(6, 14, 8);
sun.castShadow = true;
Object.assign(sun.shadow.camera, { left: -12, right: 12, top: 12, bottom: -12 });
view.add(sun);

const paint = color => new THREE.MeshStandardMaterial({ color, roughness: 0.7 });
const mesh = (name, geometry, material) => {
  const m = new THREE.Mesh(geometry, material);
  m.name = name;
  m.castShadow = m.receiveShadow = true;
  view.add(m);
  return m;
};
const floor = mesh('floor', new THREE.BoxGeometry(HALF * 2 + 2, 1, HALF * 2 + 2), paint('#5f8f5a'));
floor.position.y = -0.5;
const hero = mesh('hero', new THREE.CapsuleGeometry(0.45, 0.8, 6, 16), paint('#3f8cff'));
const enemyShape = new THREE.ConeGeometry(0.55, 1.3, 6), enemyPaint = paint('#e2553d');
const boltShape = new THREE.SphereGeometry(0.18, 12, 8), boltPaint = new THREE.MeshBasicMaterial({ color: '#ffe27a' });

const pools = { enemies: [], bolts: [] };
function place(name, items, y, shape, material) {
  const pool = pools[name];
  while (pool.length < items.length) pool.push(mesh(name, shape, material));
  pool.forEach((m, i) => {
    m.visible = i < items.length;
    if (m.visible) m.position.set(items[i].x, y, items[i].z);
  });
}

const hud = document.querySelector('#hud'), card = document.querySelector('#card');
function draw() {
  hero.visible = scene !== 'title'; // the title text sits where the hero starts
  hero.position.set(state.hero.x, 0.85, state.hero.z);
  place('enemies', state.enemies, 0.65, enemyShape, enemyPaint);
  place('bolts', state.bolts, 0.9, boltShape, boltPaint);
  hud.textContent = scene === 'title' ? '' : `HP ${state.hero.hp}   Score ${state.score}`;
  card.textContent = { title: 'Arena\nEnter or tap to start', play: '', over: `Game over\nScore ${state.score}` }[scene];
  renderer.render(view, camera);
}
function fit() {
  renderer.setSize(innerWidth, innerHeight);
  camera.aspect = innerWidth / innerHeight;
  const back = Math.max(1, 1.5 / camera.aspect); // a portrait phone sees the full width too
  camera.position.set(0, 23 * back, 19 * back);
  camera.lookAt(0, 0, 1);
  camera.updateProjectionMatrix();
  draw();
}

// ---- Input
const down = new Set(), hit = new Set();
addEventListener('keydown', e => { if (!e.repeat) { down.add(e.code); hit.add(e.code); } });
addEventListener('keyup', e => down.delete(e.code));
addEventListener('blur', () => down.clear());
// A finger is a stick: the hero walks the way it is dragged, from where it went down.
let stick = null;
const DRAG = 12;
addEventListener('pointerdown', e => { hit.add('Tap'); stick = { x: e.clientX, y: e.clientY, dx: 0, dy: 0 }; });
addEventListener('pointermove', e => { if (stick) { stick.dx = e.clientX - stick.x; stick.dy = e.clientY - stick.y; } });
for (const end of ['pointerup', 'pointercancel']) addEventListener(end, () => { stick = null; });
const drag = by => Math.abs(by ?? 0) > DRAG ? Math.sign(by) : 0;
const axis = (minus, plus) => (down.has(plus) ? 1 : 0) - (down.has(minus) ? 1 : 0);

// ---- Scenes and loop
let scene = 'title', state = newState(), rng = makeRng(seed);
function step() {
  if (scene === 'play') {
    update(state, { x: axis('ArrowLeft', 'ArrowRight') || drag(stick?.dx), z: axis('ArrowUp', 'ArrowDown') || drag(stick?.dy) }, rng);
    if (state.hero.hp === 0) scene = 'over';
  } else if (hit.has('Enter') || hit.has('Tap')) {
    state = newState();
    rng = makeRng(seed++); // another fight each time
    scene = 'play';
  }
  hit.clear();
}

addEventListener('resize', fit);
fit();

if (!manual) {
  let last = performance.now(), owed = 0;
  renderer.setAnimationLoop(now => {
    owed += Math.min((now - last) / 1000, 0.25); // a stall never fast-forwards the game
    last = now;
    while (owed >= STEP) { step(); owed -= STEP; }
    draw();
  });
}

window.game = {
  get scene() { return scene; },
  get state() { return state; },
  press(code) { hit.add(code); },
  hold(code, on) { if (on) down.add(code); else down.delete(code); },
  step(n = 1) { for (let i = 0; i < n; i++) step(); draw(); },
};
