// The picture of the island. Everything in it was made by game-mcp from the recipes: run make.sh first.
import * as THREE from 'three';
import { GLTFLoader } from './made/vendor/loaders/GLTFLoader.js';
import { loadTerrain } from './made/kit/terrain.js';
import { EffectSheet, Trail } from './made/kit/effects.js';
import { Shake, follow } from './made/kit/feel.js';
import { random } from './made/kit/make.js';
import { Island, KINDS } from './rules.js';

const params = new URLSearchParams(location.search), seed = Number(params.get('seed') ?? 3), isTouch = matchMedia('(pointer: coarse)').matches;
const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.shadowMap.enabled = true;
renderer.toneMapping = THREE.ACESFilmicToneMapping;
document.body.prepend(renderer.domElement);
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(50, 1, 0.1, 420);
scene.background = new THREE.Color('#a9d4ee');
scene.fog = new THREE.Fog('#a9d4ee', 70, 230);
const sun = new THREE.DirectionalLight('#fff2d8', 3);
sun.castShadow = true;
sun.shadow.mapSize.setScalar(isTouch ? 1024 : 2048);
Object.assign(sun.shadow, { bias: -0.0005, normalBias: 0.04 });
Object.assign(sun.shadow.camera, { left: -26, right: 26, top: 26, bottom: -26, near: 1, far: 120 });
scene.add(sun, sun.target, new THREE.HemisphereLight('#cfe6ff', '#8a9a5a', 1.5));

// ---- Models
const loader = new GLTFLoader(), load = file => loader.loadAsync(file);
const shadows = (object, casts = true) => { object.traverse(o => { if (o.isMesh) { o.castShadow = casts && !o.material.transparent; o.receiveShadow = true; } }); return object; };
const model = async name => shadows((await load(`./made/${name}.glb`)).scene);

const land = await loadTerrain('./made/land');
for (const ground of await Promise.all(Object.keys(land.tiles).map(async name => {
  const [x, z] = name.split('_').map(n => (Number(n) + 0.5) * land.tile), tile = new THREE.LOD();
  for (const [file, from] of [[name, 0], [`${name}.far`, land.tile * 1.5]]) {
    const { scene: mesh } = await load(`./made/land/${file}.glb`);
    mesh.position.set(-land.tile / 2, 0, -land.tile / 2);
    tile.addLevel(shadows(mesh, false), from);
  }
  tile.position.set(x, 0, z);
  return tile;
}))) scene.add(ground);
// The sea goes on where the last tile ends: a plane with a hole for the land.
const square = half => [[-half, -half], [half, -half], [half, half], [-half, half]].map(p => new THREE.Vector2(...p)), wide = new THREE.Shape(square(700));
wide.holes.push(new THREE.Path(square(land.size / 2 - 1)));
const sea = new THREE.Mesh(new THREE.ShapeGeometry(wide).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: '#1f6fa8', roughness: 0.2 }));
sea.position.y = land.water - 0.1;
scene.add(sea);

const PATCH = 32;
/** Many of one model: a mesh for each patch of land, so those outside the view cost nothing, and a simpler one far away. */
async function plant(name, places, size) {
  const levels = await Promise.all([[name, 0], [`${name}.far`, 60]].map(async ([file, from]) => ({ from, meshes: (await model(file)).getObjectsByProperty('isMesh', true) })));
  const at = new THREE.Object3D();
  for (const [key, own] of Map.groupBy(places, p => `${Math.floor(p.x / PATCH)},${Math.floor(p.z / PATCH)}`)) {
    const [x, z] = key.split(',').map(n => (Number(n) + 0.5) * PATCH), group = new THREE.LOD();
    group.position.set(x, 0, z);
    for (const { from, meshes } of levels) {
      const level = new THREE.Group();
      for (const { geometry, material } of meshes) {
        const all = new THREE.InstancedMesh(geometry, material, own.length);
        own.forEach((p, i) => { at.position.set(p.x - x, p.y - 0.05, p.z - z); at.rotation.y = p.turn; at.scale.setScalar(size * p.size); at.updateMatrix(); all.setMatrixAt(i, at.matrix); });
        all.castShadow = from === 0; all.receiveShadow = true;
        level.add(all);
      }
      group.addLevel(level, from);
    }
    scene.add(group);
  }
}
const rng = random(seed), [villageX, , villageZ] = land.flats[0].at;
const isOpen = (x, z) => land.flats.every(f => Math.hypot(f.at[0] - x, f.at[2] - z) > f.radius) && [[2, 0], [-2, 0], [0, 2], [0, -2]].every(([a, b]) => land.at(x + a, z + b)?.kind !== 'path');
const wood = (count, apart, where) => land.scatter({ count, apart, random: rng, where: (it, x, z) => it.kind === 'grass' && it.up > 0.9 && isOpen(x, z) && where(it.height) }).map(p => ({ ...p, size: 0.75 + rng() * 0.5 }));
const firs = wood(130, 5, y => y > 8), trees = wood(60, 8, y => y < 13), bushes = wood(110, 3, () => true), rocks = wood(60, 4, () => true);
await Promise.all([plant('conifer', firs, 1.5), plant('tree', trees, 1.3), plant('bush', bushes, 1), plant('rock', rocks, 1.1)]);

const things = [...firs.map(p => ({ ...p, wide: 0.45 })), ...trees.map(p => ({ ...p, wide: 0.4 })), ...rocks.map(p => ({ ...p, wide: 0.7 * p.size }))];
const hides = firs.map(p => ({ ...p, wide: 3 * p.size }));
async function put(name, x, z, { size = 1, turn = 0, wide = 0.5 } = {}) {
  const it = await model(name);
  it.position.set(villageX + x, land.height(villageX + x, villageZ + z), villageZ + z);
  it.rotation.y = turn; it.scale.setScalar(size);
  things.push({ x: it.position.x, z: it.position.z, wide });
  if (wide > 1) hides.push({ x: it.position.x, z: it.position.z, wide: wide + 1 });
  scene.add(it);
}
await Promise.all([put('hut', -8, 4, { turn: 1.2, wide: 2.4 }), put('hut', 12, 2, { turn: -1.3, wide: 2.4 }), put('hut', -2, 14, { turn: 2.9, wide: 2.4 }), put('barrel', -4.6, 5.6), put('barrel', -4.9, 6.8, { turn: 2 }), put('lantern', 4.6, 1, { size: 1.6, wide: 0.3 }), put('lantern', -3, -5, { size: 1.6, wide: 0.3 })]);

// ---- Who moves. Clips are set to the step of the rules, so a blow lands when it looks so.
/** `clips`: what each state of a fighter shows; `beats`: at which share of a clip its blow begins to hurt. */
class Actor {
  constructor({ scene: body, animations }, { size = 1, lift = 0 } = {}) {
    this.root = new THREE.Group();
    body.scale.setScalar(size); body.position.y = lift * size;
    this.root.add(shadows(body));
    body.traverse(o => { if (o.isSkinnedMesh) o.frustumCulled = false; });
    this.mixer = new THREE.AnimationMixer(body);
    this.actions = Object.fromEntries(animations.map(clip => [clip.name, this.mixer.clipAction(clip)]));
    this.body = body;
    scene.add(this.root);
  }
  /** `share`: where in the clip it is, for one that plays once; without it the clip runs on by itself. */
  play(name, dt, { share = null, pace = 1, blend = 0.12 } = {}) {
    const next = this.actions[name];
    if (!next) throw new Error(`no clip ${name}; there are ${Object.keys(this.actions).join(', ')}`);
    if (this.name !== name || (share !== null && share < this.share)) {
      if (this.now && this.now !== next) { next.reset().play(); this.now.crossFadeTo(next, blend, false); } else next.reset().play();
      Object.assign(this, { name, now: next });
    }
    this.share = share ?? 0;
    next.timeScale = share === null ? pace : 0;
    if (share !== null) next.time = Math.min(0.999, share) * next.getClip().duration;
    this.mixer.update(dt);
  }
  stand({ x, y, z, angle }) { this.root.position.set(x, y, z); this.root.rotation.y = Math.PI / 2 - angle; }
}
// Another hero: `?hero=./made/hero/name.glb`, with what differs from the knight in name.json beside it.
const KNIGHT = { hand: 'sword', grip: [-0.01, 0.12, 0.16], tip: [-0.01, 0.6, 0.8] };
const heroFile = params.get('hero') ?? './made/knight.glb';
const look = params.has('hero') ? await fetch(heroFile.replace(/\.glb$/, '.json')).then(it => it.json()) : KNIGHT;
const hero = new Actor(await load(heroFile), look);
if (look.weapon) hold(await load(new URL(look.weapon, new URL(heroFile, location.href)).href));
const monsters = Object.fromEntries(await Promise.all(Object.keys(KINDS).map(async kind => [kind, `./made/${kind}.glb`])));
const chest = new Actor(await load('./made/chest.glb'), { size: 1.3 });

/** A weapon in a file of its own, bound to the same skeleton: it hangs on the bone that holds it. */
function hold({ scene: file }) {
  const skin = file.getObjectByProperty('isSkinnedMesh', true), i = skin.skeleton.bones.findIndex(bone => bone.name === look.hand);
  const weapon = new THREE.Mesh(skin.geometry, skin.material);
  weapon.matrixAutoUpdate = false;
  weapon.matrix.copy(skin.skeleton.boneInverses[i]).multiply(skin.bindMatrix);
  weapon.castShadow = true;
  hero.body.getObjectByName(look.hand).add(weapon);
  // Its edge goes from the hand to the point farthest from it.
  const { position } = skin.geometry.attributes, tip = new THREE.Vector3(), one = new THREE.Vector3();
  for (let n = 0; n < position.count; n++) if (one.fromBufferAttribute(position, n).applyMatrix4(weapon.matrix).lengthSq() > tip.lengthSq()) tip.copy(one);
  Object.assign(look, { tip: tip.toArray(), grip: tip.clone().multiplyScalar(0.35).toArray() });
}

// ---- Effects
const sheets = await fetch('./made/effects.json').then(it => it.json());
const texture = name => new THREE.TextureLoader().loadAsync(`./made/${name}.png`);
const effects = Object.fromEntries(await Promise.all(Object.entries(sheets).map(async ([name, sheet]) => [name, new EffectSheet(THREE, await texture(name), sheet)])));
const trail = new Trail(THREE, { color: look.glow ?? '#ffd27a', seconds: 0.12 }), shake = new Shake({ far: 0.25 });
scene.add(trail.mesh, ...Object.values(effects).map(it => it.mesh));

// ---- Play
let game, foes, eye;
const held = new Set(), pressed = new Set(), stick = { x: 0, y: 0 }, at = new THREE.Vector3();
async function begin() {
  const next = new Island(land, things), actors = new Map(await Promise.all(next.foes.map(async foe => [foe.id, new Actor(await load(monsters[foe.kind]), { size: KINDS[foe.kind].size })])));
  foes?.forEach(actor => scene.remove(actor.root));
  [game, foes, eye] = [next, actors, null];
}
await begin();
function keys() {
  const on = (...codes) => (codes.some(code => held.has(code) || pressed.has(code)) ? 1 : 0), slow = on('ShiftLeft', 'ShiftRight') ? 0.5 : 1;
  return {
    x: (on('KeyD', 'ArrowRight') - on('KeyA', 'ArrowLeft')) * slow + stick.x, y: (on('KeyS', 'ArrowDown') - on('KeyW', 'ArrowUp')) * slow + stick.y,
    attack: pressed.has('KeyJ'), dodge: pressed.has('Space'), use: pressed.has('KeyE'),
  };
}
function update(dt) {
  if (game.scene !== 'play' && pressed.has('Enter')) { pressed.clear(); begin(); return; }
  game.step(keys());
  pressed.clear();
  for (const e of game.events) {
    at.set(e.x, e.y + (e.kind === 'open' ? 0.9 : 0.8), e.z);
    if (e.kind === 'open') { effects.burst.show(at, { size: 4 }); continue; }
    if (e.by !== 'hero') shake.add(0.45);
    // Between the two, not inside the body.
    if (e.by === 'hero') at.lerp(new THREE.Vector3(game.hero.x, at.y, game.hero.z), 0.4);
    effects.hit.show(at, { size: 1.3 + e.wide, turn: game.steps });
    if (e.kind === 'fall') effects.dust.show(at.set(e.x, e.y, e.z), { size: 2 + e.wide * 2, low: true });
  }
  animate(dt);
}
const LANDS = 0.5;
/** Where a clip is when its blow begins in the middle of it, as those of `model make` do. */
const shareOf = (f, lands = LANDS) => { const { before, active, after } = f.moves[f.move]; return f.at < before ? f.at / before * lands : lands + (f.at - before) / (active + after) * (1 - lands); };
const CLIPS = { slime: { rest: 'Idle', go: 'Jump', strike: 'Attack' }, golem: { rest: 'Idle', go: 'Walk', strike: 'Slam' } };
function animate(dt) {
  const { hero: me } = game, f = me.fighter;
  hero.stand(me);
  if (f.state === 'attack') hero.play(f.move === 'slash' ? 'Attack' : 'Attack2', dt, { share: shareOf(f, look.lands?.[f.move]), blend: 0.06 });
  else if (f.state === 'dodge') hero.play('Jump', dt, { share: f.at / f.dodge.steps, blend: 0.06 });
  else if (f.state === 'stun') hero.play('Hit', dt, { share: f.at / f.left, blend: 0.05 });
  else if (f.state === 'dead') hero.play('Defeat', dt, { share: f.at / 90 });
  else hero.play(me.speed > 0.045 ? 'Run' : me.speed > 0.006 ? 'Walk' : 'Idle', dt, { pace: me.speed > 0.045 ? me.speed / 0.075 * (look.run ?? 1) : me.speed > 0.006 ? me.speed / 0.022 : 1 });
  if (me.speed > 0.06 && f.state === 'free' && game.steps % 16 === 0) effects.dust.show(at.set(me.x, me.y, me.z), { size: 0.7, low: true });
  if (f.state === 'dodge' && f.at === 1) effects.dust.show(at.set(me.x, me.y, me.z), { size: 1.4, low: true });
  for (const [id, actor] of foes) {
    const foe = game.foes.find(it => it.id === id);
    if (!foe) { scene.remove(actor.root); foes.delete(id); continue; }
    const g = foe.fighter, clips = CLIPS[foe.kind];
    actor.stand(foe);
    if (g.state === 'attack') actor.play(clips.strike, dt, { share: shareOf(g), blend: 0.08 });
    else if (g.state === 'dead') actor.play('Die', dt, { share: g.at / 70 });
    else actor.play(foe.speed ? clips.go : clips.rest, dt);
    // Struck: larger for a moment, whatever clip runs.
    actor.body.scale.setScalar(KINDS[foe.kind].size * (g.stop > 0 && g.state !== 'attack' ? 1.08 : 1));
    if (foe.kind === 'golem' && g.phase === 'active' && g.at === g.moves.strike.before) {
      effects.dust.show(at.set(foe.x + Math.cos(foe.angle) * 2.2, foe.y, foe.z + Math.sin(foe.angle) * 2.2), { size: 4, low: true });
      shake.add(0.4);
    }
  }
  chest.stand(game.chest);
  chest.play('Open', dt, { share: game.opened < 0 ? 0 : Math.min(0.5, (game.steps - game.opened) / 120) });
  hero.root.updateMatrixWorld(true);
  const ends = f.phase === 'active' || (f.phase === 'before' && f.moves[f.move].before - f.at < 5) ? blade() : [null, null];
  trail.update(dt, ...ends);
  view(dt);
  for (const it of Object.values(effects)) it.update(dt, camera);
}
/** Both ends of the edge in the world. */
function blade() {
  const bone = hero.body.getObjectByName(look.hand);
  return [look.grip, look.tip].map(p => bone.localToWorld(new THREE.Vector3(...p)));
}
function view(dt) {
  const { hero: me, look: way } = game, up = 3.1, shaken = shake.update(dt);
  // Nearer, when a hut or the branches of a tree are where it would be.
  let room = 6.2;
  while (room > 2.6 && hides.some(it => Math.hypot(me.x - Math.cos(way) * room - it.x, me.z - Math.sin(way) * room - it.z) < it.wide)) room -= 0.2;
  const back = eye ? follow(eye.back, room, room < eye.back ? 0.05 : 0.3, dt) : room;
  const x = me.x - Math.cos(way) * back, z = me.z - Math.sin(way) * back;
  // Above the ground behind too, or the camera looks through a hill.
  const want = Math.max(me.y + up, (land.height(x, z) ?? 0) + 1.1);
  eye = eye ? { back, y: follow(eye.y, want, 0.12, dt), foot: follow(eye.foot, me.y, 0.08, dt) } : { back, y: want, foot: me.y };
  camera.position.set(x + shaken.x, eye.y + shaken.y, z);
  camera.lookAt(me.x + Math.cos(way) * 1.5, eye.foot + 1.2, me.z + Math.sin(way) * 1.5);
  camera.updateMatrixWorld();
  sun.target.position.set(me.x + Math.cos(way) * 10, me.y, me.z + Math.sin(way) * 10);
  sun.position.copy(sun.target.position).add(at.set(28, 44, 16));
}
const bar = document.querySelector('#bar div'), goal = document.querySelector('#goal');
function draw() {
  bar.style.width = `${game.hero.fighter.hp}%`;
  if (goal.textContent !== game.goal) goal.textContent = game.goal;
  renderer.render(scene, camera);
}

// ---- Input
const press = (code, on) => { if (!on) held.delete(code); else if (!held.has(code)) { held.add(code); pressed.add(code); } };
addEventListener('keydown', e => { if (/^(Arrow|Space)/.test(e.code)) e.preventDefault(); if (!e.repeat) press(e.code, true); });
addEventListener('keyup', e => press(e.code, false));
addEventListener('blur', () => held.clear());
for (const button of document.querySelectorAll('[data-key]')) button.addEventListener('pointerdown', () => { pressed.add(button.dataset.key); if (game.scene !== 'play') pressed.add('Enter'); });
const ring = document.querySelector('#stick'), knob = ring.firstElementChild;
const lean = e => {
  const box = ring.getBoundingClientRect(), x = (e.clientX - box.x) / box.width * 2 - 1, y = (e.clientY - box.y) / box.height * 2 - 1, long = Math.max(1, Math.hypot(x, y));
  Object.assign(stick, { x: x / long, y: y / long });
  knob.style.transform = `translate(${stick.x * 36}px, ${stick.y * 36}px)`;
};
ring.addEventListener('pointerdown', e => { ring.setPointerCapture(e.pointerId); lean(e); });
ring.addEventListener('pointermove', e => { if (ring.hasPointerCapture(e.pointerId)) lean(e); });
for (const end of ['pointerup', 'pointercancel']) ring.addEventListener(end, () => { Object.assign(stick, { x: 0, y: 0 }); knob.style.transform = ''; });
function resize() { renderer.setPixelRatio(Math.min(devicePixelRatio, isTouch ? 1.5 : 2)); renderer.setSize(innerWidth, innerHeight); camera.aspect = innerWidth / innerHeight; camera.updateProjectionMatrix(); }
addEventListener('resize', () => { resize(); draw(); });
resize();
animate(1 / 60);
draw();

window.game = {
  get scene() { return game.scene; },
  get state() { return { ...game.told, triangles: renderer.info.render.triangles, calls: renderer.info.render.calls }; },
  press: code => pressed.add(code), hold: press,
  step(count = 1) { for (let i = 0; i < count; i++) update(1 / 60); draw(); },
};
if (!params.has('manual')) {
  let last = performance.now(), rest = 0;
  renderer.setAnimationLoop(now => { rest += Math.min(0.1, (now - last) / 1000); last = now; for (; rest >= 1 / 60; rest -= 1 / 60) update(1 / 60); draw(); });
}
