// The shop seen from a corner: an isometric camera that fits any window, the shelves, the people, day and night. It reads the rules and never changes them.
import * as THREE from 'three';
import { DAY, IDS } from './rules.js';
import { bag, bench, box, goods, lamp, matte, merged, person, scooter, tree } from './models.js';

const CELL = { w: 1.72, h: 0.98 }, MOST = 8, WALK = 2.4;
/** Where the n-th thing of a kind stands: shelf 0 at the back wall, shelf 1 (the second one) at the left. */
function placeOf(kind, n) {
  const side = Math.floor(n / MOST), i = n % MOST, along = (kind % 3 - 1) * CELL.w + (i % 4 - 1.5) * 0.38, y = kind < 3 ? 1.52 : 0.54, deep = Math.floor(i / 4) * -0.24;
  return side ? { x: -3.62 + deep, y, z: -0.2 - along, turn: Math.PI / 2 } : { x: 0.15 + along, y, z: -2.72 + deep, turn: 0 };
}
/** First at the counter, the others behind each other out to the street. */
const spotOf = i => (i ? { x: 0.95 + i * 1.02, z: 2.55 - Math.min(1, i - 0.6) * 0.15 } : { x: 0.35, z: 1.75 });
const DOOR = { x: 7.1, z: 2.6 };
const SKIES = [[0, '#bfe3ee', '#ffe9cf', 2.4, 2.1], [0.35, '#a9dcf0', '#fff8ec', 2.9, 2.3], [0.66, '#fbe0b4', '#ffd09a', 2.5, 1.8], [0.84, '#f3bb96', '#ffab78', 1.9, 1.4], [1, '#6a5494', '#c79ad6', 1.0, 0.95], [1.1, '#2a2b56', '#8f9cf0', 0.55, 0.75]];

export class View {
  #scene = new THREE.Scene(); camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0.1, 80); #people = new Map(); #stock = new Map(); #ray = new THREE.Raycaster(); #time = 0; #size = ''; #night = 0;
  constructor(canvas) {
    this.canvas = canvas;
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
    Object.assign(this.renderer.shadowMap, { enabled: true, type: THREE.PCFSoftShadowMap });
    this.renderer.toneMapping = THREE.NeutralToneMapping;
    this.camera.position.set(14, 14 * 0.816, 14); this.camera.lookAt(0, 0, 0);
    this.#build(); this.#lights();
  }
  #add(shape, name, x = 0, y = 0, z = 0, turn = 0, material = matte()) {
    const it = new THREE.Mesh(shape, material);
    it.name = name; it.position.set(x, y, z); it.rotation.y = turn; it.castShadow = it.receiveShadow = true;
    this.#scene.add(it);
    return it;
  }
  #build() {
    const planks = Array.from({ length: 7 }, (_, i) => [box(0.98, 0.1, 6.5, 0.015), i % 2 ? '#d8a878' : '#cf9c6b', -3.6 + i * 1.0, -0.05, 0]);
    this.#add(merged([[box(11.75, 0.5, 7.2, 0.14), '#8b6a58', 1.57, -0.4, 0.15], ...planks, [box(2.7, 0.14, 6.5, 0.03), '#d9d2c4', 4.35, -0.07, 0], ...Array.from({ length: 6 }, (_, i) => [box(2.62, 0.02, 0.03, 0.005), '#bdb5a6', 4.35, 0.005, -2.6 + i * 1.08]), [box(1.55, 0.1, 6.5, 0.03), '#6c7180', 6.5, -0.09, 0], ...[-2.3, -0.4, 1.5].map(z => [box(0.1, 0.02, 0.9, 0.005), '#f3efe2', 6.75, -0.035, z])]), 'ground').castShadow = false;
    // Walls: cream above, teal boards below, cut off so the inside is seen.
    this.#add(merged([[box(7.3, 3.1, 0.18, 0.03), '#f7e7c6', -0.55, 1.5, -3.3], [box(7.16, 0.95, 0.06, 0.02), '#3c8f8a', -0.5, 0.47, -3.2], [box(7.2, 0.07, 0.1, 0.02), '#2f716d', -0.5, 0.97, -3.18], [box(0.18, 3.1, 6.6, 0.03), '#f1dcb4', -4.15, 1.5, 0], [box(0.06, 0.95, 6.4, 0.02), '#388580', -4.04, 0.47, 0.05], [box(0.1, 0.07, 6.4, 0.02), '#2f716d', -4.02, 0.97, 0.05], [box(7.5, 0.12, 0.3, 0.03), '#c25d3c', -0.55, 3.1, -3.3], [box(0.3, 0.12, 6.7, 0.03), '#c25d3c', -4.15, 3.1, 0]]), 'walls');
    const rack = (lit, x, z, turn) => this.#add(merged([...[0.48, 1.46].map(y => [box(CELL.w * 3 + 0.24, 0.07, 0.62, 0.02), '#b9783f', 0, y, 0]), ...[-1.5, -0.5, 0.5, 1.5].map(i => [box(0.08, 2.42, 0.6, 0.02), '#9a5f2f', i * (CELL.w + 0.04), 1.2, 0]), [box(CELL.w * 3 + 0.3, 0.08, 0.66, 0.02), '#9a5f2f', 0, 2.42, 0], ...IDS.map((id, i) => [box(0.5, 0.12, 0.03, 0.01), lit, (i % 3 - 1) * CELL.w, i < 3 ? 1.46 : 0.48, 0.32])]), 'shelf', x, 0, z, turn);
    rack('#fff6df', 0.15, -2.86, 0);
    this.second = rack('#ffe27a', -3.72, -0.2, Math.PI / 2);
    this.#add(merged([[box(3.3, 0.86, 0.66, 0.04), '#c97b46', 0, 0.43, 0], [box(3.5, 0.09, 0.84, 0.03), '#f2dfba', 0, 0.9, 0], ...[-1.1, 0, 1.1].map(x => [box(0.9, 0.56, 0.05, 0.02), '#dd9a62', x, 0.43, 0.33]), [box(0.52, 0.2, 0.4, 0.04), '#41586b', -1.25, 1.04, 0], [box(0.46, 0.24, 0.05, 0.02), '#8fd0c9', -1.25, 1.24, -0.12, { turn: [-0.35, 0, 0] }]]), 'counter', 0.1, 0, 0.62);
    this.code = this.#add(merged([[box(0.26, 0.36, 0.03, 0.01), '#ffffff', 0, 1.14, 0.2], ...Array.from({ length: 25 }, (_, i) => [box(0.036, 0.036, 0.01, 0.002), (i * 7 + (i % 5) * 3) % 3 ? '#222a3a' : '#ffffff', (i % 5 - 2) * 0.04, 1.17 + (Math.floor(i / 5) - 2) * 0.04, 0.222])]), 'pay by phone', 1.28, 0, 0.62);
    this.bag = this.#add(bag(), 'bag', 0.35, 0.945, 0.68);
    this.scooter = this.#add(scooter(), 'scooter', 5.0, 0, -1.7, 0.5);
    this.#add(tree(), 'tree', 4.5, 0, -2.75); this.#add(lamp(), 'street lamp', 5.45, 0, 3.0); this.#add(bench(), 'bench', 3.75, 0, -0.9, Math.PI / 2);
    // Small things that make it a shop.
    this.#add(merged([[box(0.5, 0.62, 0.03, 0.01), '#fffaf0', -4.0, 2.1, 2.2, { turn: [0, Math.PI / 2, 0] }], [box(0.5, 0.18, 0.035, 0.01), '#d8432f', -3.99, 2.34, 2.2, { turn: [0, Math.PI / 2, 0] }], [box(0.72, 1.5, 0.7, 0.06), '#d9ebf0', -3.6, 0.75, 2.55], [box(0.05, 1.2, 0.54, 0.02), '#7fc4d6', -3.23, 0.8, 2.55], [box(0.05, 0.4, 0.04, 0.01), '#40545f', -3.19, 0.85, 2.3], ...[0, 1, 2].map(i => [new THREE.CylinderGeometry(0.17, 0.15, 0.42, 16), ['#e2583e', '#2f7fb5', '#5b9e57'][i], -2.9 + i * 0.42, 0.21, 2.95])]), 'corner');
    this.keeper = person(8, { apron: '#2f716d', cap: '#e2583e' }); this.keeper.name = 'keeper'; this.keeper.position.set(0.35, 0, -0.35); this.#scene.add(this.keeper);
    this.helper = person(45, { apron: '#e0a02c' }); this.helper.name = 'Adi'; this.helper.scale.setScalar(0.9); this.helper.position.set(-1.6, 0, -0.9); this.#scene.add(this.helper);
    this.#sign();
    IDS.forEach((id, kind) => {
      const all = new THREE.InstancedMesh(goods[id](), matte(), MOST * 2);
      Object.assign(all, { name: id, castShadow: true, receiveShadow: true, count: 0 }); all.frustumCulled = false;
      this.#scene.add(all); this.#stock.set(id, { all, shown: -1, kind });
    });
    // Invisible boxes, larger than the goods, to tap on.
    this.targets = IDS.flatMap((id, kind) => [0, 1].map(side => {
      const it = new THREE.Mesh(new THREE.BoxGeometry(CELL.w, CELL.h, 0.7), new THREE.MeshBasicMaterial({ visible: false })), at = placeOf(kind, side * MOST);
      it.position.set(side ? -3.72 : 0.15 + (kind % 3 - 1) * CELL.w, at.y + 0.36, side ? -0.2 - (kind % 3 - 1) * CELL.w : -2.8); it.rotation.y = at.turn; it.userData = { id, side };
      this.#scene.add(it);
      return it;
    }));
  }
  #sign() {
    const it = document.createElement('canvas'), pen = Object.assign(it, { width: 768, height: 160 }).getContext('2d');
    pen.fillStyle = '#c25d3c'; pen.fillRect(0, 0, 768, 160); pen.strokeStyle = '#ffe9b8'; pen.lineWidth = 8; pen.strokeRect(14, 14, 740, 132);
    pen.fillStyle = '#fff6df'; pen.font = '800 88px ui-rounded, "SF Pro Rounded", Nunito, system-ui, sans-serif'; pen.textAlign = 'center'; pen.textBaseline = 'middle'; pen.fillText('TOKO POJOK', 384, 86);
    const map = new THREE.CanvasTexture(it); map.colorSpace = THREE.SRGBColorSpace; map.anisotropy = 8;
    this.sign = new THREE.MeshStandardMaterial({ map, emissiveMap: map, emissive: '#ffffff', emissiveIntensity: 0.1, roughness: 0.7 });
    const board = this.#add(box(3.7, 0.77, 0.12, 0.02), 'sign', 0.15, 3.5, -3.22, 0, new THREE.MeshStandardMaterial({ color: '#8f3f27', roughness: 0.8 }));
    const face = new THREE.Mesh(new THREE.PlaneGeometry(3.6, 0.75), this.sign); face.position.z = 0.07; board.add(face);
  }
  #lights() {
    this.sky = new THREE.HemisphereLight('#ffffff', '#d9b79c', 1.5);
    this.sun = new THREE.DirectionalLight('#ffffff', 2.5);
    this.sun.castShadow = true; this.sun.shadow.mapSize.set(2048, 2048); this.sun.shadow.normalBias = 0.03; this.sun.shadow.radius = 5;
    Object.assign(this.sun.shadow.camera, { left: -8, right: 9, top: 8, bottom: -8, near: 1, far: 40 });
    this.sun.target.position.set(2, 0, 0);
    this.inside = new THREE.PointLight('#ffc170', 0, 11, 1.4); this.inside.position.set(-0.4, 2.7, 0.4);
    this.street = new THREE.PointLight('#ffd89a', 0, 7, 1.6); this.street.position.set(4.95, 2.6, 3.0);
    this.bulb = new THREE.Mesh(new THREE.SphereGeometry(0.12, 14, 10), new THREE.MeshBasicMaterial({ color: '#fff1c9' })); this.bulb.position.set(4.97, 2.7, 3.0);
    this.#scene.add(this.sky, this.sun, this.sun.target, this.inside, this.street, this.bulb);
  }
  /** Fits the shop between the edges that the texts leave free, in pixels. A tall window shows the shop, a wide one the street too. */
  #fit({ top, bottom, left, right }) {
    const wide = this.canvas.clientWidth, tall = this.canvas.clientHeight, ratio = Math.min(devicePixelRatio, 2), size = [wide, tall, ratio, top, bottom, left, right].join();
    if (size === this.#size || !wide || !tall) return;
    this.#size = size;
    this.renderer.setPixelRatio(ratio); this.renderer.setSize(wide, tall, false);
    this.camera.updateMatrixWorld();
    const isTall = wide < tall, corners = [[-4.2, 3.2, -3.4], [-4.2, 0, 3.4], [isTall ? 3.4 : 7.4, isTall ? 0 : -0.2, isTall ? 3.4 : 1.6], [isTall ? 3.2 : 7.4, 0, -3.3], [2, 3.95, -3.2]].map(at => new THREE.Vector3(...at).applyMatrix4(this.camera.matrixWorldInverse));
    const [xs, ys] = [corners.map(it => it.x), corners.map(it => it.y)], lowX = Math.min(...xs), highX = Math.max(...xs), lowY = Math.min(...ys), highY = Math.max(...ys);
    const freeW = Math.max(80, wide - left - right), freeH = Math.max(80, tall - top - bottom), unit = Math.max((highX - lowX) / freeW, (highY - lowY) / freeH) * 1.03; // metres in one pixel
    const middleX = (lowX + highX) / 2 - (left + freeW / 2 - wide / 2) * unit, middleY = (lowY + highY) / 2 + (top + freeH / 2 - tall / 2) * unit;
    Object.assign(this.camera, { left: middleX - wide / 2 * unit, right: middleX + wide / 2 * unit, top: middleY + tall / 2 * unit, bottom: middleY - tall / 2 * unit });
    this.camera.updateProjectionMatrix();
  }
  /** Which goods are under the finger? */
  at(x, y) {
    const area = this.canvas.getBoundingClientRect();
    this.#ray.setFromCamera(new THREE.Vector2((x - area.left) / area.width * 2 - 1, 1 - (y - area.top) / area.height * 2), this.camera);
    return this.#ray.intersectObjects(this.targets.filter(it => !it.userData.side || this.second.visible))[0]?.object.userData.id ?? null;
  }
  /** Where the head of a person is, in pixels; null when they are not there. */
  headOf(id) {
    const it = this.#people.get(id);
    if (!it) return null;
    const at = it.figure.position.clone().setY(1.6).project(this.camera);
    return { x: (at.x + 1) / 2 * this.canvas.clientWidth, y: (1 - at.y) / 2 * this.canvas.clientHeight };
  }
  leave(id, mood) { const it = this.#people.get(id); if (it) Object.assign(it, { goal: DOOR, isLeaving: true, mood }); }
  clear() { for (const [id, it] of this.#people) { this.#drop(it.figure); this.#people.delete(id); } }
  #drop(figure) { this.#scene.remove(figure); figure.traverse(it => it.geometry?.dispose()); }

  step(shop, dt) {
    this.#time += dt;
    shop.queue.forEach((who, i) => {
      if (!this.#people.has(who.id)) { const figure = person(who.look); figure.name = who.name; figure.position.set(DOOR.x, 0, DOOR.z); this.#scene.add(figure); this.#people.set(who.id, { figure, stride: 0, speed: 0 }); }
      Object.assign(this.#people.get(who.id), { goal: spotOf(i), turn: i ? -Math.PI / 2 : Math.PI });
    });
    for (const [id, it] of this.#people) {
      if (!it.isLeaving && !shop.queue.some(who => who.id === id)) this.leave(id);
      const { figure, goal } = it, dx = goal.x - figure.position.x, dz = goal.z - figure.position.z, far = Math.hypot(dx, dz), quick = it.isLeaving ? WALK : WALK * 1.9;
      // Leaving, they first step out of the line, then go home behind it.
      const lane = it.isLeaving && figure.position.x < DOOR.x - 1 ? 3.15 - figure.position.z : dz, way = Math.hypot(dx, lane) || 1, go = Math.min(far, quick * dt);
      if (far > 0.02) { figure.position.x += dx / way * go; figure.position.z += lane / way * go; it.stride += go * 6.5; }
      else if (it.isLeaving) { this.#drop(figure); this.#people.delete(id); continue; }
      const isMoving = far > 0.02, turn = isMoving ? Math.atan2(dx, lane) : it.turn, off = Math.atan2(Math.sin(turn - figure.rotation.y), Math.cos(turn - figure.rotation.y));
      figure.rotation.y += off * Math.min(1, dt * 11);
      it.speed += ((isMoving ? 1 : 0) - it.speed) * Math.min(1, dt * 14);
      this.#swing(figure, it.stride, it.speed, id);
      if (it.mood === 'angry') figure.rotation.z = Math.sin(this.#time * 22) * 0.03;
    }
    const isBusy = shop.queue[0]?.walk === 0;
    this.#swing(this.keeper, this.#time * 9, 0, 0); this.keeper.userData.arms.forEach((it, i) => { it.rotation.x = isBusy ? -0.7 + Math.sin(this.#time * 5 + i * 2) * 0.18 : 0; });
    this.helper.visible = shop.owned.includes('helper');
    if (this.helper.visible) { const to = isBusy ? Math.sin(this.#time * 1.6) * 1.3 - 0.9 : -1.6, was = this.helper.position.x; this.helper.position.x += (to - was) * Math.min(1, dt * 3); this.#swing(this.helper, this.helper.position.x * 7, Math.min(1, Math.abs(to - was) * 2), 3); this.helper.rotation.y = to > was ? 1 : -1; }
    const goal = shop.scene === 'open' ? shop.time / DAY : 1.1;
    this.#night += (Math.min(goal, 1.1) - this.#night) * Math.min(1, dt * 2.5);
  }
  #swing(figure, stride, speed, seed) {
    const { legs, arms } = figure.userData, by = Math.sin(stride) * 0.62 * speed;
    legs[0].rotation.x = by; legs[1].rotation.x = -by; arms[0].rotation.x = -by * 0.8; arms[1].rotation.x = by * 0.8;
    figure.position.y = Math.abs(Math.cos(stride)) * 0.045 * speed; figure.scale.y = figure.scale.x * (1 + Math.sin(this.#time * 2.2 + seed) * 0.008);
  }
  draw(shop, free) {
    this.#fit(free);
    const at = new THREE.Matrix4(), up = new THREE.Vector3(0, 1, 0), one = new THREE.Vector3(1, 1, 1), spin = new THREE.Quaternion();
    for (const slot of shop.slots) {
      const it = this.#stock.get(slot.item);
      if (it.shown === slot.count) continue;
      it.shown = it.all.count = slot.count;
      for (let i = 0; i < slot.count; i++) { const to = placeOf(it.kind, i); it.all.setMatrixAt(i, at.compose(new THREE.Vector3(to.x, to.y, to.z), spin.setFromAxisAngle(up, to.turn + ((i * 37 + it.kind * 11) % 7 - 3) * 0.03), one)); }
      it.all.instanceMatrix.needsUpdate = true;
    }
    this.second.visible = shop.owned.includes('shelf'); this.code.visible = shop.owned.includes('code'); this.scooter.visible = shop.owned.includes('scooter');
    const now = shop.queue[0], full = now?.walk === 0 ? Object.values(now.bag).reduce((sum, it) => sum + it, 0) : 0;
    this.bag.visible = full > 0; this.bag.scale.setScalar(Math.min(1.15, 0.72 + full * 0.06));
    const t = this.#night, i = Math.max(1, SKIES.findIndex(it => it[0] >= t)), [from, to] = [SKIES[i - 1], SKIES[i]], k = Math.max(0, Math.min(1, (t - from[0]) / (to[0] - from[0]))), mix = (a, b) => a + (b - a) * k;
    this.#scene.background = (this.#scene.background ?? new THREE.Color()).set(from[1]).lerp(new THREE.Color(to[1]), k);
    this.sun.color.set(from[2]).lerp(new THREE.Color(to[2]), k); this.sun.intensity = mix(from[3], to[3]); this.sky.intensity = mix(from[4], to[4]);
    const arc = 0.6 + Math.min(1, t) * 0.9; this.sun.position.set(2 + Math.cos(arc) * 13, 13 - t * 3, 3 + Math.sin(arc) * 9);
    const dark = Math.max(0, Math.min(1, (t - 0.72) / 0.3)), isBright = shop.owned.includes('lamp');
    this.inside.intensity = dark * 34; this.street.intensity = dark * 16; this.bulb.material.color.set(dark > 0.1 ? '#fff1c9' : '#c9d2d6'); this.sign.emissiveIntensity = 0.08 + (isBright ? 0.3 + dark * 0.75 : dark * 0.2);
    this.renderer.render(this.#scene, this.camera);
  }
  /** Small pictures of the goods for the buttons, drawn with the same models. */
  icons(size = 128) {
    const scene = new THREE.Scene(), camera = new THREE.OrthographicCamera(-0.25, 0.25, 0.25, -0.25, 0.1, 10), light = new THREE.DirectionalLight('#ffffff', 2.4), made = {};
    light.position.set(1.5, 3, 2.5); scene.add(new THREE.HemisphereLight('#ffffff', '#c9a98f', 2), light); camera.position.set(1.4, 1.35, 3); camera.lookAt(0, 0.17, 0);
    this.renderer.setPixelRatio(1); this.renderer.setSize(size, size, false); this.renderer.setClearColor(0, 0);
    for (const id of IDS) { const it = new THREE.Mesh(goods[id](), matte()); scene.add(it); this.renderer.render(scene, camera); made[id] = this.canvas.toDataURL(); scene.remove(it); it.geometry.dispose(); }
    this.#size = '';
    return made;
  }
}
