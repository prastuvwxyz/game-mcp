// The same level with depth: earth as blocks with the painted picture on their front, and drawn figures that stand in it.
// The rules stay flat. x and y are theirs; z is only for the eye: + is towards the camera, and everybody walks at 0.

import * as THREE from 'three';
import { paper } from './paper.js';
import { post } from './look.js';
import { random } from './make.js';
import { TILE, paintLevel, paintSky, sheet } from './paint.js';
import { flies, world } from './rules.js';

const FRONT = 1.1, BACK = -2.4, BEYOND = 5, dice = random(9), FRAME = 72, FEET = 26; // the picture of the keeper has room for the scarf
const isEarth = (x, y) => { const shape = world.shapes[world.tile(x, y)]; return shape === true || Array.isArray(shape); };
const sharp = picture => { const map = new THREE.CanvasTexture(picture); map.colorSpace = THREE.SRGBColorSpace; map.magFilter = THREE.NearestFilter; map.anisotropy = 8; return map; };
function speckled(base, others, size = 64) {
  const [picture, pen] = sheet(size, size); pen.fillStyle = base; pen.fillRect(0, 0, size, size);
  for (let i = 0; i < size * 9; i++) { pen.fillStyle = others[dice.whole(0, others.length - 1)]; pen.fillRect(dice.whole(0, size), dice.whole(0, size), dice.whole(1, 3), 1); }
  const map = sharp(picture); map.wrapS = map.wrapT = THREE.RepeatWrapping; return map;
}
/** Collects four-cornered faces into one mesh. */
class Faces {
  at = []; uv = []; normal = [];
  add(corners, uvs, normal) { for (const i of [0, 1, 2, 0, 2, 3]) { this.at.push(...corners[i]); this.uv.push(...uvs[i]); this.normal.push(...normal); } }
  mesh(name, material) {
    const geometry = new THREE.BufferGeometry(), put = (key, list, size) => geometry.setAttribute(key, new THREE.BufferAttribute(new Float32Array(list), size));
    put('position', this.at, 3); put('uv', this.uv, 2); put('normal', this.normal, 3);
    const it = new THREE.Mesh(geometry, material); it.name = name; it.castShadow = it.receiveShadow = true; return it;
  }
}

export class Deep {
  constructor() {
    const level = paintLevel(false);
    this.renderer = new THREE.WebGLRenderer({ antialias: true });
    this.renderer.shadowMap.enabled = true; this.renderer.toneMapping = THREE.NoToneMapping; // the painted colours are the look; the light stays below white
    this.canvas = this.renderer.domElement; document.querySelector('#flat').after(this.canvas);
    this.scene = new THREE.Scene(); this.camera = new THREE.PerspectiveCamera(26, 1, 1, 160);
    this.scene.fog = new THREE.Fog('#a45f86', 24, 58);
    this.finish = post(THREE, this.renderer, { bloom: 0.5, bright: 0.85, contrast: 1, saturation: 1.04, corners: 0.3 });
    this.#light(); this.#earth(level); this.#behind(); this.#things(); this.#people();
  }
  show(isShown) { this.canvas.style.display = isShown ? '' : 'none'; }
  fit() {
    this.renderer.setPixelRatio(Math.min(devicePixelRatio, 2)); this.renderer.setSize(innerWidth, innerHeight);
    this.camera.aspect = innerWidth / innerHeight; this.camera.updateProjectionMatrix();
    this.far = Math.max(23, 17 / Math.max(0.9, this.camera.aspect) * 2.1);
    Object.assign(this.scene.fog, { near: this.far + 1, far: this.far + 35 }); // from the level on, wherever the camera is
  }

  #light() {
    this.scene.add(new THREE.HemisphereLight('#a99be0', '#7d5078', 2.1));
    this.sun = new THREE.DirectionalLight('#ffb58a', 1.9); this.sun.name = 'sun'; this.sun.castShadow = true;
    this.sun.shadow.mapSize.set(2048, 2048); this.sun.shadow.normalBias = 0.04; Object.assign(this.sun.shadow.camera, { left: -16, right: 16, top: 12, bottom: -12, near: 1, far: 60 });
    this.scene.add(this.sun, this.sun.target);
    this.lamp = new THREE.PointLight('#ffb866', 6, 8, 1.5); this.scene.add(this.lamp);
    this.near = [0, 1].map(() => { const light = new THREE.PointLight('#ffd86a', 0, 6, 1.8); this.scene.add(light); return light; }); // for the two nearest fireflies
  }
  #earth(level) {
    const front = new Faces(), top = new Faces(), side = new Faces(), W = world.width, H = world.height, blades = 3 / TILE;
    // Beyond both ends the level goes on as in a mirror, and below it is only earth.
    const back = x => (x < 0 ? -x - 1 : x >= W ? 2 * W - 1 - x : x), tile = (x, y) => world.shapes[world.tile(back(x), y)], isEarth = (x, y) => tile(x, y) === true || Array.isArray(tile(x, y));
    side.add([[-BEYOND, -9, FRONT], [W + BEYOND, -9, FRONT], [W + BEYOND, 0, FRONT], [-BEYOND, 0, FRONT]], [[0, 0], [(W + 2 * BEYOND) / 4, 0], [(W + 2 * BEYOND) / 4, 2.25], [0, 2.25]], [0, 0, 1]);
    for (let y = 0; y < H; y++) for (let x = -BEYOND; x < W + BEYOND; x++) {
      if (!isEarth(x, y)) continue;
      const u0 = (x < 0 || x >= W ? back(x) + 1 : x) / W, u1 = (x < 0 || x >= W ? back(x) : x + 1) / W, shape = tile(x, y), [l, r] = Array.isArray(shape) ? shape : [1, 1], isOpen = !isEarth(x, y + 1), up = isOpen ? blades : 0;
      front.add([[x, y, FRONT], [x + 1, y, FRONT], [x + 1, y + r + up, FRONT], [x, y + l + up, FRONT]], [[u0, y / H], [u1, y / H], [u1, (y + r + up) / H], [u0, (y + l + up) / H]], [0, 0, 1]);
      if (isOpen) { const n = [l - r, 1, 0].map(v => v / Math.hypot(l - r, 1)); top.add([[x, y + l, FRONT], [x + 1, y + r, FRONT], [x + 1, y + r, BACK], [x, y + l, BACK]], [[x / 4, 0], [(x + 1) / 4, 0], [(x + 1) / 4, 0.875], [x / 4, 0.875]], n); }
      for (const [dx, high, at] of [[-1, l, x], [1, r, x + 1]]) if (tile(x + dx, y) !== true && high) {
        const corners = [[at, y, FRONT], [at, y, BACK], [at, y + high, BACK], [at, y + high, FRONT]], uvs = [[0, y / 4], [0.875, y / 4], [0.875, (y + high) / 4], [0, (y + high) / 4]];
        side.add(dx > 0 ? corners : corners.reverse(), dx > 0 ? uvs : uvs.reverse(), [dx, 0, 0]);
      }
      if (y > 0 && !isEarth(x, y - 1)) side.add([[x, y, BACK], [x + 1, y, BACK], [x + 1, y, FRONT], [x, y, FRONT]], [[x / 4, 0], [(x + 1) / 4, 0], [(x + 1) / 4, 0.875], [x / 4, 0.875]], [0, -1, 0]);
    }
    const paint = (map, more) => new THREE.MeshLambertMaterial({ map, ...more });
    this.scene.add(front.mesh('front', paint(sharp(level), { alphaTest: 0.5 })), top.mesh('grass', paint(speckled('#6fae74', ['#5f9c69', '#7dbb78', '#8fcb7c', '#56905f']))), side.mesh('sides', paint(speckled('#5b3a52', ['#472c47', '#75506a', '#533349']))));
  }
  /** The top of the ground in column x, without what floats. */
  #ground(x) { let y = 0; const at = Math.max(0, Math.min(world.width - 1, Math.floor(x))); while (isEarth(at, y)) y++; return y; }
  #behind() {
    // Land that goes on behind the level, softer than the level itself, with trees on it.
    const soft = x => { let sum = 0; for (let i = -6; i <= 6; i++) sum += this.#ground(x + i); return sum / 13; };
    const height = (x, z) => soft(x) - 0.7 + Math.sin(x * 0.35 + z) * 0.3 + (-z - 2.4) * 0.05 * (1 + Math.sin(x * 0.17 + z * 0.3)), land = new THREE.PlaneGeometry(world.width + 80, 22, 186, 14).rotateX(-Math.PI / 2).translate(world.width / 2, 0, BACK - 11);
    const at = land.attributes.position; for (let i = 0; i < at.count; i++) { const z = at.getZ(i); at.setY(i, z > BACK - 0.1 ? -1 : height(at.getX(i), z)); } land.computeVertexNormals();
    const ground = new THREE.Mesh(land, new THREE.MeshLambertMaterial({ color: '#46705a' })); ground.name = 'land'; this.scene.add(ground);
    const kinds = [0, 1, 2].map(n => this.#pine(n)), count = 75, spot = new THREE.Object3D();
    kinds.forEach(({ geometry, material }, n) => {
      const trees = new THREE.InstancedMesh(geometry, material, count); trees.name = `pines ${n + 1}`; trees.castShadow = true;
      for (let i = 0; i < count; i++) { const x = dice() * (world.width + 50) - 25, z = -5.5 - dice() ** 0.8 * 18, size = 0.8 + dice() * 0.6; spot.position.set(x, height(x, z) - 0.15, z); spot.scale.set(size, size, 1); spot.updateMatrix(); trees.setMatrixAt(i, spot.matrix); }
      this.scene.add(trees);
    });
    // Tufts on the ground of the level, before and behind the keeper.
    const [tuft, pen] = sheet(12, 10); for (let i = 0; i < 9; i++) { const tall = dice.whole(4, 9); pen.fillStyle = ['#6fae74', '#a5d67e', '#569263'][i % 3]; pen.fillRect(1 + i, 10 - tall, 1, tall); }
    const grass = paper(THREE, { picture: tuft, width: 0.75, height: 0.62 }), spots = [];
    for (let x = 0; x < world.width; x++) for (let y = 0; y < world.height; y++) if (world.tile(x, y) === 'earth' && world.tile(x, y + 1) === 'air') for (let i = 0; i < 4; i++) spots.push([x + dice(), y + 1, i % 2 ? 0.45 + dice() * 0.6 : -0.5 - dice() * 1.7]);
    const many = new THREE.InstancedMesh(grass.object.geometry, grass.material, spots.length); many.name = 'tufts';
    spots.forEach(([x, y, z], i) => { spot.position.set(x, y, z); spot.scale.setScalar(z > 0 ? 0.5 + dice() * 0.35 : 0.7 + dice() * 0.6); spot.updateMatrix(); many.setMatrixAt(i, spot.matrix); }); this.scene.add(many);
    // Far away only pictures are left: the sky and the hills of the flat game, each at its own distance.
    const { sky, hills } = paintSky(480, 270); this.scene.background = sharp(sky);
    hills.slice(0, 2).forEach(({ row }, i) => {
      const map = sharp(row); map.wrapS = THREE.RepeatWrapping; map.repeat.set(1.6, 1);
      const it = new THREE.Mesh(new THREE.PlaneGeometry(260, 44), new THREE.MeshBasicMaterial({ map, alphaTest: 0.5, fog: false })); it.name = `hills ${i + 1}`; it.position.set(world.width / 2, 3 + i * 1.5, i ? -44 : -72); this.scene.add(it);
    });
  }
  #pine(n) {
    const [picture, pen] = sheet(40, 64), tones = [['#2f5c56', '#3f7564', '#549070'], ['#35506a', '#456784', '#5a7f96'], ['#5a4a78', '#6f5a8c', '#8a6f9c']][n];
    pen.fillStyle = '#4b3245'; pen.fillRect(18, 50, 4, 14);
    for (let part = 0; part < 4; part++) for (let i = 0; i < 18; i++) { const wide = Math.round((i / 18) * (9 + part * 3)) + (i % 3 === 0 ? 1 : 0), y = 2 + part * 12 + i; pen.fillStyle = tones[0]; pen.fillRect(20 - wide, y, wide * 2, 1); pen.fillStyle = tones[1]; pen.fillRect(20 - wide, y, wide, 1); if (i > 14) { pen.fillStyle = tones[2]; pen.fillRect(20 - wide, y, Math.round(wide * 0.6), 1); } }
    const { object, material } = paper(THREE, { picture, width: 2.5, height: 4 }); return { geometry: object.geometry, material };
  }
  #things() {
    const box = new THREE.BoxGeometry(1, 1, 1), add = (name, geometry, material, x, y, z, w = 1, h = 1, d = 1, to = this.scene) => { const it = new THREE.Mesh(geometry, material); it.name = name; it.position.set(x, y, z); it.scale.set(w, h, d); it.castShadow = it.receiveShadow = true; to.add(it); return it; };
    const flat = (color, more) => new THREE.MeshLambertMaterial({ color, flatShading: true, ...more }), wood = [flat('#c98c57'), flat('#b87b4b')], dark = flat('#6b4238'), stone = flat('#6d4a66');
    for (let y = 0; y < world.height; y++) for (let x = 0; x < world.width; x++) if (world.tile(x, y) === 'plank') {
      for (let i = 0; i < 2; i++) add('plank', box, wood[(x + i) % 2], x + 0.25 + i * 0.5, y + 0.9, -0.35, 0.47, 0.2, 2.5);
      if (world.tile(x - 1, y) !== 'plank' || world.tile(x + 1, y) !== 'plank') for (const z of [-1.3, 0.6]) add('beam', box, dark, x + 0.5, y + 0.7, z, 0.2, 0.25, 0.2);
    }
    const cone = new THREE.ConeGeometry(0.13, 1, 5), spots = world.thorns.flatMap(({ x, y }) => Array.from({ length: 7 }, () => [x + 0.1 + dice() * 0.8, y, BACK + 0.4 + dice() * (FRONT - BACK - 0.6), 0.45 + dice() * 0.4])), many = new THREE.InstancedMesh(cone, flat('#d2546f'), spots.length), spot = new THREE.Object3D();
    many.name = 'thorns'; many.castShadow = true; spots.forEach(([x, y, z, tall], i) => { spot.position.set(x, y + tall / 2, z); spot.scale.set(1, tall, 1); spot.rotation.set((dice() - 0.5) * 0.5, 0, (dice() - 0.5) * 0.5); spot.updateMatrix(); many.setMatrixAt(i, spot.matrix); }); this.scene.add(many);
    const { x, y } = world.door, shine = new THREE.MeshBasicMaterial({ color: new THREE.Color('#ffcf7d').multiplyScalar(1.6) });
    add('door light', box, shine, x + 0.5, y + 0.8, -0.7, 1, 1.6, 0.1); for (const side of [-0.1, 1.1]) add('post', box, stone, x + side, y + 0.9, -0.6, 0.25, 1.8, 0.6); add('lintel', box, stone, x + 0.5, y + 1.9, -0.6, 1.7, 0.3, 0.7);
    const light = new THREE.PointLight('#ffc96a', 9, 8, 1.5); light.position.set(x + 0.5, y + 1, 0.6); this.scene.add(light);
    this.fires = world.fires.map(fire => {
      const all = new THREE.Group(); all.name = 'fire'; all.position.set(fire.x + 0.5, fire.y, -0.8); this.scene.add(all);
      for (let i = 0; i < 7; i++) { const a = i / 7 * Math.PI * 2; add('stone', new THREE.DodecahedronGeometry(0.13), stone, Math.cos(a) * 0.38, 0.06, Math.sin(a) * 0.38, 1, 1, 1, all); }
      const flames = [['#ff5a1c', 0.24, 0.85], ['#ffa63a', 0.17, 0.62], ['#ffe9a0', 0.09, 0.38]].map(([color, wide, tall], i) => { const it = add('flame', new THREE.ConeGeometry(wide, tall, 6).translate(0, tall / 2, 0), new THREE.MeshBasicMaterial({ color: new THREE.Color(color).multiplyScalar(1.7) }), 0, 0.08, i * 0.05, 1, 1, 1, all); it.castShadow = it.receiveShadow = false; return it; });
      const lit = new THREE.PointLight('#ff9a48', 0, 9, 1.8); lit.position.set(0, 0.9, 0.5); all.add(lit);
      return { fire, flames, lit };
    });
  }
  #people() {
    const [picture, pen] = sheet(FRAME, FRAME); this.pen = pen;
    this.hero = paper(THREE, { picture, width: FRAME / TILE, height: FRAME / TILE, feet: FEET / FRAME }); this.hero.object.name = 'hero'; this.scene.add(this.hero.object);
    const [fly, ink] = sheet(9, 7); ink.fillStyle = '#ffffff'; ink.fillRect(0, 0, 3, 2); ink.fillRect(6, 0, 3, 2); ink.fillStyle = '#ffe58a'; ink.fillRect(3, 1, 3, 5); ink.fillStyle = '#fffbe0'; ink.fillRect(4, 2, 1, 3);
    this.flies = flies.map((_, i) => { const it = paper(THREE, { picture: fly, width: 9 / TILE, height: 7 / TILE, isLit: false }); it.material.color.multiplyScalar(2.2); it.object.name = `firefly ${i + 1}`; this.scene.add(it.object); return it; });
    this.bits = new THREE.InstancedMesh(new THREE.BoxGeometry(1, 1, 1), new THREE.MeshBasicMaterial(), 160); this.bits.name = 'dust'; this.bits.frustumCulled = false; this.scene.add(this.bits);
    this.ghosts = []; this.spot = new THREE.Object3D(); this.color = new THREE.Color();
  }

  /** `at` of the page is in pixels of the flat picture, y down. */
  draw({ game, steps, bits, ghosts, shadow, eye, hero: paintHero, jolt }) {
    const { hero } = game, x = hero.x + hero.w / 2, up = py => world.height - py / TILE, { pen, spot } = this;
    const wide = Math.tan(this.camera.fov * Math.PI / 360) * this.far * this.camera.aspect, ex = Math.max(wide - 1, Math.min(world.width - wide + 1, eye.x / TILE)) + jolt.x / TILE, ey = Math.max(3.6, up(eye.y) + 0.4) + jolt.y / TILE;
    this.camera.position.set(ex, ey + 4.2, this.far); this.camera.lookAt(ex, ey, 0);
    this.sun.position.set(ex - 14, ey + 13, 13); this.sun.target.position.set(ex, ey, 0);
    pen.clearRect(0, 0, FRAME, FRAME); this.hero.object.visible = !game.gone; this.lamp.intensity = 0; // hiding a light would compile every material again
    if (!game.gone) { const lamp = paintHero(pen, FRAME / 2, FRAME - FEET); this.hero.changed(); this.hero.object.position.set(x, hero.y, 0); this.lamp.position.set(x + (lamp.x - FRAME / 2) / TILE, hero.y + (FRAME - FEET - lamp.y) / TILE, 1.3); this.lamp.intensity = 6 + Math.sin(steps * 0.13) * 0.5; }
    const left = [];
    this.flies.forEach(({ object }, i) => { object.visible = !game.found[i]; object.position.set(flies[i].x + 0.5 + Math.sin(steps * 0.05 + i) * 0.2, flies[i].y + 0.3 + Math.sin(steps * 0.083 + i * 2) * 0.2, Math.sin(steps * 0.031 + i) * 0.3); object.scale.y = steps % 8 < 4 ? 1 : 0.75; if (object.visible) left.push(object.position); });
    left.sort((a, b) => Math.hypot(a.x - x, a.y - hero.y) - Math.hypot(b.x - x, b.y - hero.y)); this.near.forEach((light, i) => { light.intensity = left[i] ? 3 : 0; if (left[i]) light.position.copy(left[i]).setZ(0.8); });
    for (const { fire, flames, lit } of this.fires) { const isLit = game.fire.x >= fire.x; lit.intensity = isLit ? 9 + Math.sin(steps * 0.3) * 1.5 : 0; flames.forEach((it, i) => { it.visible = isLit; it.scale.y = 1 + Math.sin(steps * 0.31 + i * 2) * 0.16; it.rotation.z = Math.sin(steps * 0.2 + i) * 0.09; }); }
    this.bits.count = Math.min(160, bits.length);
    bits.slice(0, 160).forEach((it, i) => { spot.position.set(it.x / TILE, up(it.y), 0.3 + Math.sin(i * 2.4) * 0.5); spot.scale.setScalar(it.size / TILE * Math.min(1, it.life / it.most * 1.6)); spot.updateMatrix(); this.bits.setMatrixAt(i, spot.matrix); this.bits.setColorAt(i, this.color.set(it.color)); });
    this.bits.instanceMatrix.needsUpdate = true; if (this.bits.instanceColor) this.bits.instanceColor.needsUpdate = true;
    ghosts.forEach((it, i) => {
      if (!this.ghosts[i]) { const made = paper(THREE, { picture: shadow, width: 28 / TILE, height: 28 / TILE, feet: 2 / 28, isLit: false }); Object.assign(made.material, { transparent: true, depthWrite: false }); made.object.name = `ghost ${i + 1}`; this.scene.add(made.object); this.ghosts[i] = made; }
      const { object, material, show } = this.ghosts[i]; show(0, 0, it.face < 0); object.position.set(it.x + 0.3, it.y, -0.1 - i * 0.01); material.alphaTest = 0; material.opacity = it.left / 24;
    });
    this.ghosts.forEach((it, i) => { it.object.visible = i < ghosts.length; });
    this.finish.render(this.scene, this.camera);
  }
}
