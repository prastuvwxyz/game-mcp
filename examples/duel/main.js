// The page: figures that show what the rules do, input, the loop, and the window.game hook.

import * as THREE from 'three';
import { Shake, follow } from './feel.js';
import { random } from './make.js';
import { Duel, HALF, SETS } from './rules.js';

const params = new URLSearchParams(location.search);
let seed = Number(params.get('seed') ?? Date.now()); // the next fight has the next one

// ---- Place
const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.shadowMap.enabled = true;
renderer.toneMapping = THREE.ACESFilmicToneMapping;
document.body.prepend(renderer.domElement);
const view = new THREE.Scene(), camera = new THREE.PerspectiveCamera(40, 1, 0.1, 120);
view.background = new THREE.Color('#8fa0c4');
view.fog = new THREE.Fog('#8fa0c4', 16, 46);
view.add(new THREE.HemisphereLight('#aab8ff', '#4a3a38', 1.5));
const sun = new THREE.DirectionalLight('#ffd2a0', 3.6);
sun.name = 'sun'; sun.position.set(-7, 11, 5); sun.castShadow = true; sun.shadow.mapSize.set(2048, 2048); sun.shadow.normalBias = 0.03;
Object.assign(sun.shadow.camera, { left: -10, right: 10, top: 10, bottom: -10, far: 40 });
view.add(sun);
const paint = (color, more = {}) => new THREE.MeshStandardMaterial({ color, roughness: 0.75, ...more });
function mesh(parent, name, geometry, material, x = 0, y = 0, z = 0) {
  const it = new THREE.Mesh(geometry, material);
  it.name = name; it.castShadow = it.receiveShadow = true; it.position.set(x, y, z); parent.add(it);
  return it;
}
const dice = random(5), hsl = (h, sat, l) => new THREE.Color().setHSL(h, sat, l);
/** Paving in rings, painted once: every stone its own grey, dark joints, a few with moss. */
function paving() {
  const it = document.createElement('canvas'), size = it.width = it.height = 1024, c = it.getContext('2d'), rings = 7;
  c.fillStyle = '#3b3a40'; c.fillRect(0, 0, size, size); c.translate(size / 2, size / 2);
  for (let ring = rings; ring > 0; ring--) {
    const out = ring / rings * size / 2, stones = ring === 1 ? 1 : ring * 6, skew = dice() * 6;
    for (let k = 0; k < stones; k++) {
      const from = skew + (k + 0.03) / stones * Math.PI * 2, to = skew + (k + 0.97) / stones * Math.PI * 2, mossy = dice() < 0.12;
      c.fillStyle = `#${hsl(mossy ? 0.24 : 0.09, mossy ? 0.16 : 0.07, (ring % 3 === 0 ? 0.44 : 0.56) + dice() * 0.09).getHexString()}`;
      c.beginPath(); c.arc(0, 0, out - 3, from, to); if (ring > 1) c.arc(0, 0, out - size / 2 / rings + 3, to, from, true); c.fill();
    }
  }
  const map = new THREE.CanvasTexture(it); map.colorSpace = THREE.SRGBColorSpace; map.anisotropy = 8;
  return map;
}
mesh(view, 'ground', new THREE.CylinderGeometry(45, 45, 1, 48), paint('#56683f'), 0, -0.8, 0);
mesh(view, 'plinth', new THREE.CylinderGeometry(HALF + 0.9, HALF + 1.3, 0.5, 64), paint('#6f6a68'), 0, -0.26, 0);
mesh(view, 'floor', new THREE.CircleGeometry(HALF + 0.75, 64).rotateX(-Math.PI / 2), paint('#ffffff', { map: paving() }), 0, 0, 0);
const stone = paint('#8b8580'), leaf = paint('#4c6b38', { flatShading: true }), bark = paint('#59463a'), iron = paint('#2d2a2e'), glow = new THREE.MeshBasicMaterial({ color: '#ffb45a' });
for (let i = 0; i < 14; i++) {
  const angle = i / 14 * Math.PI * 2 + 0.2, x = Math.cos(angle) * (HALF + 2.1), z = Math.sin(angle) * (HALF + 2.1), tall = [3.2, 1.1, 2.7, 3.6][i % 4];
  if (Math.sin(angle) > 0.45) continue; // not before the camera
  const all = new THREE.Group(); all.name = `pillar ${i + 1}`; all.position.set(x, -0.3, z); all.rotation.y = dice() * 3; view.add(all);
  mesh(all, 'foot', new THREE.BoxGeometry(1.15, 0.3, 1.15), stone, 0, 0.15, 0); mesh(all, 'shaft', new THREE.CylinderGeometry(0.38, 0.44, tall, 12), stone, 0, 0.3 + tall / 2, 0);
  if (tall > 2) mesh(all, 'head', new THREE.BoxGeometry(1.05, 0.28, 1.05), stone, 0, 0.42 + tall, 0);
  if (i % 4 === 1) { mesh(all, 'bowl', new THREE.CylinderGeometry(0.42, 0.2, 0.3, 12), iron, 0, 0.5 + tall, 0); mesh(all, 'fire', new THREE.ConeGeometry(0.24, 0.6, 7), glow, 0, 0.9 + tall, 0).castShadow = false; const light = new THREE.PointLight('#ff9a48', 14, 7); light.position.y = 1.3 + tall; all.add(light); }
}
for (let i = 0; i < 34; i++) {
  const angle = Math.PI + dice() * Math.PI, far = 13 + dice() * 15, size = 0.8 + dice() * 0.9, tree = new THREE.Group(); tree.name = `tree ${i + 1}`;
  tree.position.set(Math.cos(angle) * far * 1.25, -0.3, Math.sin(angle) * far); tree.scale.setScalar(size); tree.rotation.y = dice() * 6; view.add(tree);
  mesh(tree, 'trunk', new THREE.CylinderGeometry(0.16, 0.26, 1.6, 7), bark, 0, 0.8, 0);
  for (let k = 0; k < 3; k++) mesh(tree, 'leaves', new THREE.ConeGeometry(1.5 - k * 0.38, 1.7, 8), leaf, 0, 1.9 + k * 0.95, 0);
}

// ---- Figures. They look along +x, as the angle 0 of the rules.
const LOOKS = { hero: ['#3d7be0', '#e9d2b8', '#dfe8f5', 1], raider: ['#a8553c', '#d8a07a', '#c9c2b4', 0.95], brute: ['#5b4a78', '#8f7fb0', '#8d8696', 1.5] };
function figure(kind, id) {
  const [cloth, skin, metal, size] = LOOKS[kind], all = new THREE.Group(), body = new THREE.Group(), arm = new THREE.Group(), other = new THREE.Group(), own = [];
  const color = (value, more) => { const m = paint(value, more); own.push(m); return m; };
  const dress = color(cloth), face = color(skin), steel = color(metal, { roughness: 0.35 }), dark = color('#2b2733');
  all.name = id; all.scale.setScalar(size);
  const legs = [-0.15, 0.15].map((z, i) => { const leg = new THREE.Group(); leg.position.set(0, 0.52, z); mesh(leg, `leg ${i + 1}`, new THREE.CapsuleGeometry(0.1, 0.34, 4, 10), dark, 0, -0.25, 0); all.add(leg); return leg; });
  mesh(body, 'chest', new THREE.CapsuleGeometry(0.27, 0.32, 6, 16), dress, 0, 0.88, 0);
  mesh(body, 'belt', new THREE.CylinderGeometry(0.28, 0.29, 0.1, 16), dark, 0, 0.68, 0);
  mesh(body, 'head', new THREE.SphereGeometry(0.21, 20, 14), face, 0.02, 1.42, 0);
  mesh(body, 'helmet', new THREE.SphereGeometry(0.235, 20, 10, 0, Math.PI * 2, 0, Math.PI * 0.52), steel, 0, 1.45, 0);
  for (const z of [-0.08, 0.08]) mesh(body, 'eye', new THREE.SphereGeometry(0.032, 8, 6), dark, 0.205, 1.42, z);
  if (kind !== 'hero') for (const z of [-1, 1]) mesh(body, 'horn', new THREE.ConeGeometry(0.06, 0.24, 8).rotateX(z * 0.6), face, 0, 1.68, z * 0.17);
  for (const [it, z] of [[arm, 0.33], [other, -0.33]]) { it.position.set(0, 1.08, z); mesh(it, 'shoulder', new THREE.SphereGeometry(0.13, 12, 8), steel); mesh(it, 'arm', new THREE.CapsuleGeometry(0.075, 0.3, 4, 10).rotateZ(Math.PI / 2), dress, 0.22, 0, 0); body.add(it); }
  const long = kind === 'brute' ? 1 : 0.85;
  if (kind === 'brute') { mesh(arm, 'handle', new THREE.CylinderGeometry(0.04, 0.04, long, 8).rotateZ(Math.PI / 2), dark, 0.45 + long / 2, 0, 0); mesh(arm, 'hammer', new THREE.BoxGeometry(0.34, 0.34, 0.5), steel, 0.45 + long, 0, 0); }
  else { mesh(arm, 'guard', new THREE.BoxGeometry(0.05, 0.08, 0.28), dark, 0.46, 0, 0); mesh(arm, 'blade', new THREE.BoxGeometry(long, 0.025, 0.09), steel, 0.48 + long / 2, 0, 0); }
  if (kind === 'hero') mesh(other, 'shield', new THREE.CylinderGeometry(0.3, 0.3, 0.06, 20).rotateZ(Math.PI / 2), steel, 0.46, 0, 0);
  all.add(body);
  // On the ground: where the blow will land, and how soon. Orange can be blocked, red cannot.
  const mark = mesh(view, `${id} mark`, new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.3, depthWrite: false }), 0, 0.03, 0), fill = mesh(view, `${id} fill`, mark.geometry, mark.material.clone(), 0, 0.035, 0);
  mark.castShadow = fill.castShadow = mark.receiveShadow = fill.receiveShadow = false;
  view.add(all);
  const strip = new THREE.BufferGeometry(); strip.setAttribute('position', new THREE.BufferAttribute(new Float32Array(48), 3)); strip.setAttribute('color', new THREE.BufferAttribute(new Float32Array(64), 4));
  strip.setIndex(Array.from({ length: 7 }, (_, i) => [0, 1, 2, 2, 1, 3].map(k => k + i * 2)).flat());
  const fan = mesh(view, `${id} swoosh`, strip, new THREE.MeshBasicMaterial({ color: kind === 'hero' ? '#dff0ff' : '#ffd9b0', vertexColors: true, transparent: true, side: THREE.DoubleSide, depthWrite: false }));
  fan.frustumCulled = fan.castShadow = fan.receiveShadow = false;
  return { all, body, arm, other, legs, own, mark, fill, fan, path: [], marked: null, flash: 0, kick: 0, walk: 0, was: null, time: id.length * 17, pose: [...REST], shield: [-0.4, -0.9], angle: null, pace: 0, fall: 0 };
}
const sector = (range, arc) => { const g = new THREE.CircleGeometry(range, 40, -Math.min(arc, Math.PI * 2) / 2, Math.min(arc, Math.PI * 2)); return g.rotateX(-Math.PI / 2); };

const mix = (a, b, t) => a + (b - a) * Math.max(0, Math.min(1, t)), out = t => 1 - (1 - Math.max(0, Math.min(1, t))) ** 3;
/**
 * A blow as three poses: drawn back, landed, and hanging after it. [side and height of the arm, twist of the body, lean, crouch, step of the legs].
 * The whole body strikes: hips and shoulders turn first and the arm follows.
 */
const BLOWS = {
  slash: [[-1.5, 0.35, -0.7, -0.12, 0.05, -0.35], [1.3, -0.15, 0.75, 0.22, 0.12, 0.55], [1.7, -0.45, 0.9, 0.2, 0.08, 0.5]],
  slash2: [[1.7, 0.25, 0.85, -0.05, 0.08, -0.2], [-1.3, 0.1, -0.8, 0.22, 0.14, 0.6], [-1.7, 0.3, -0.95, 0.18, 0.08, 0.5]],
  finish: [[-0.5, 2.7, -0.5, -0.4, -0.06, -0.5], [0.15, -0.55, 0.35, 0.6, 0.26, 0.85], [0.3, -0.95, 0.4, 0.55, 0.22, 0.8]],
  smash: [[-0.4, 2.8, -0.6, -0.42, 0.02, -0.5], [0.05, -0.5, 0.35, 0.6, 0.24, 0.8], [0.2, -0.9, 0.4, 0.5, 0.2, 0.7]],
  chop: [[-0.9, 2.5, -0.75, -0.35, 0.02, -0.4], [0.35, -0.4, 0.55, 0.45, 0.16, 0.65], [0.6, -0.8, 0.65, 0.4, 0.12, 0.55]],
  slam: [[0, 2.9, 0, -0.45, -0.1, -0.3], [0, -0.75, 0, 0.7, 0.3, 0.4], [0, -0.95, 0, 0.62, 0.28, 0.4]],
};
const REST = [0.5, -0.75, 0, 0.05, 0.03, 0];
/** Where the body wants to be now, and how fast it gets there: half the way in `half` steps. */
function wanted(it, p) {
  const f = p.fighter, shield = [-0.4, -0.9];
  if (f.phase) {
    const m = f.moves[f.move], [back, land, hang] = BLOWS[f.move], t = f.at - m.before - m.active;
    if (f.phase === 'before') return { pose: back, shield, half: Math.max(1.2, m.before * 0.2) };
    if (f.phase === 'active') return { pose: land, shield, half: 0.7 };
    // It hangs a moment, then comes back slowly: that is what makes a blow heavy.
    return t < m.after * 0.4 ? { pose: hang, shield, half: 2.5 } : { pose: REST, shield, half: m.after * 0.16 };
  }
  const wave = Math.sin(it.time * 0.05);
  return {
    block: () => ({ pose: [1.1, -0.5, -0.45, 0.16, 0.13 + (f.at < f.window ? 0.03 : 0), -0.35], shield: [0.5, 0.2], half: 1.4 }),
    dodge: () => ({ pose: [0.9, -0.9, 0, 0.7, 0.3, 0], shield: [0.7, -0.6], half: 1.5 }),
    stun: () => ({ pose: [1.5, 0.5, f.at % 2 ? 0.5 : 0.42, -0.5, 0.1, -0.5], shield: [-1.1, 0.2], half: 1.2 }),
    open: () => ({ pose: [1.2 + Math.sin(f.at * 0.2) * 0.15, -1.35, Math.sin(f.at * 0.13) * 0.3, 0.42 + Math.sin(f.at * 0.17) * 0.1, 0.16, 0.2], shield: [-0.9, -1.3], half: 4 }),
    dead: () => ({ pose: [1.4, 0.3, 0.3, -0.3, 0.1, 0], shield: [-1.2, 0], half: 4 }),
    free: () => ({ pose: [REST[0] + wave * 0.05, REST[1] + wave * 0.06, 0, 0.05, 0.03 + wave * 0.012, 0], shield, half: 3.5 }),
  }[f.state]();
}
/** One step of 1/60 s of the picture. The rules say what happens; this only makes it look alive. */
function animate(it, p) {
  const f = p.fighter, { arm, other, body, all, legs } = it;
  it.flash = Math.max(0, it.flash - 1); it.kick *= 0.86;
  if (f.stop > 0) { all.position.x = p.x + (f.stop % 2 ? 0.035 : -0.035) * (f.state === 'stun' ? 1 : 0); return; } // frozen by the blow, and the victim shivers
  it.time++;
  const { pose, shield, half } = wanted(it, p), near = (a, b, h = half) => follow(a, b, h, 1);
  it.pose = it.pose.map((v, i) => near(v, pose[i], i === 2 || i === 5 ? half * 0.6 : half)); // hips first, the arm after them
  it.shield = it.shield.map((v, i) => near(v, shield[i]));
  const turn = Math.atan2(Math.sin(p.angle - it.angle), Math.cos(p.angle - it.angle)); it.angle += turn * (f.phase === 'active' ? 1 : 0.28);
  const dx = p.x - (it.was?.x ?? p.x), dy = p.y - (it.was?.y ?? p.y), pace = Math.hypot(dx, dy), ahead = dx * Math.cos(it.angle) + dy * Math.sin(it.angle);
  it.was = { x: p.x, y: p.y }; it.pace = near(it.pace, f.state === 'free' || f.state === 'block' ? Math.min(1, pace / 0.07) : 0, 4);
  it.walk += ahead < -0.005 ? -pace * 3.4 : pace * 3.4;
  const [side, up, twist, lean, crouch, stride] = it.pose, swing = Math.sin(it.walk), bob = Math.abs(Math.cos(it.walk)) * 0.06 * it.pace;
  arm.rotation.set(0, -side + swing * 0.35 * it.pace, up, 'YZX'); other.rotation.set(0, -it.shield[0] + swing * 0.35 * it.pace, it.shield[1], 'YZX');
  body.rotation.set(turn * 0.25, -twist - swing * 0.14 * it.pace, -(lean + 0.16 * it.pace * Math.sign(ahead || 1) - it.kick), 'YXZ');
  body.position.y = bob - crouch;
  // Feet stay on the ground when the body sinks: the legs spread instead.
  legs.forEach((leg, i) => { const way = i ? -1 : 1; leg.rotation.z = way * (swing * 0.75 * it.pace + stride * 0.75 + crouch * 0.6); leg.position.y = 0.52 - crouch * 0.5; });
  let roll = 0, lift = 0, squash = 1 + Math.min(0.12, it.kick * 0.25);
  if (f.state === 'dodge') { const t = out(f.at / 20); roll = -t * Math.PI * 2; lift = Math.sin(Math.min(1, f.at / 18) * Math.PI) * 0.16; squash = 0.86; }
  it.fall = f.state === 'dead' ? Math.min(1, it.fall + 0.012 + it.fall * 0.13) : 0; // slow, then all at once
  const bounce = it.fall === 1 && f.at < 34 ? Math.max(0, Math.sin((f.at - 20) * 0.45)) * 0.05 : 0, spin = roll + it.fall * 1.5, size = LOOKS[p.kind][3];
  all.scale.set(size * squash, size * (2 - squash), size * squash);
  all.rotation.set(0, -it.angle, spin, 'YZX');
  // A roll turns around the middle of the body, not around the feet.
  all.position.set(p.x + Math.sin(roll) * 0.6 * Math.cos(it.angle), lift + bounce + (roll ? 0.6 - Math.cos(roll) * 0.6 : it.fall * 0.2), p.y + Math.sin(roll) * 0.6 * Math.sin(it.angle));
  swoosh(it, p);
}
/** The path of the blade as a fading fan, from where it was to where it is. */
function swoosh(it, p) {
  const f = p.fighter, at = it.path; it.arm.updateWorldMatrix(true, false);
  if (f.phase === 'active' || (f.phase === 'after' && f.at < f.moves[f.move].before + f.moves[f.move].active + 2)) at.unshift([0.62, 1.42].map(x => it.arm.localToWorld(new THREE.Vector3(x, 0, 0)))); else at.pop();
  if (at.length > 7) at.pop();
  const { position, color } = it.fan.geometry.attributes, count = Math.max(0, at.length - 1);
  at.forEach(([a, b], i) => { position.setXYZ(i * 2, a.x, a.y, a.z); position.setXYZ(i * 2 + 1, b.x, b.y, b.z); const k = (1 - i / 7) ** 2; color.setXYZW(i * 2, 1, 1, 1, 0); color.setXYZW(i * 2 + 1, 1, 1, 1, k * 0.85); });
  position.needsUpdate = color.needsUpdate = true; it.fan.geometry.setDrawRange(0, count * 6); it.fan.visible = count > 0;
}
function pose(it, p) {
  const f = p.fighter;
  for (const m of it.own) m.emissive.set(f.state === 'open' ? '#5a4a10' : '#ffffff').multiplyScalar(f.state === 'open' && !it.flash ? 1 : it.flash / 18);

  const m = f.phase === 'before' || f.phase === 'active' ? f.moves[f.move] : null, show = m && p.kind !== 'hero';
  it.mark.visible = it.fill.visible = Boolean(show);
  if (!show) return;
  if (it.marked !== f.move) { it.mark.geometry.dispose(); it.mark.geometry = it.fill.geometry = sector(m.range, m.arc); it.marked = f.move; }
  for (const part of [it.mark, it.fill]) { part.position.x = p.x; part.position.z = p.y; part.rotation.y = -p.angle; part.material.color.set(m.unblockable ? '#ff2a3c' : '#ffa02e'); }
  it.fill.scale.setScalar(Math.max(0.01, Math.min(1, (f.at + 1) / m.before))); it.fill.material.opacity = f.phase === 'active' ? 0.85 : 0.4;
}

// ---- What lies over the picture: health in two layers, numbers, words
const over = document.querySelector('#over'), pen = over.getContext('2d'), card = document.querySelector('#card'), spot = new THREE.Vector3();
const onScreen = (x, y, z) => { spot.set(x, y, z).project(camera); return [(spot.x + 1) / 2 * innerWidth, (1 - spot.y) / 2 * innerHeight]; };
function bar(x, y, w, h, now, late, color) {
  pen.fillStyle = '#10121cc0'; pen.fillRect(x - 2, y - 2, w + 4, h + 4);
  pen.fillStyle = '#ffe9b0'; pen.fillRect(x, y, w * late, h);
  pen.fillStyle = color; pen.fillRect(x, y, w * now, h);
}
function drawOver() {
  pen.setTransform(over.width / innerWidth, 0, 0, over.height / innerHeight, 0, 0); pen.clearRect(0, 0, innerWidth, innerHeight);
  const { hero, wave } = duel, wide = Math.min(320, innerWidth - 40), playing = scene === 'play';
  const text = { title: '<b>Duel</b>\nWASD or arrows: move\nJ attack, three in a row   U heavy   K block   L dodge\nOrange: block it. Late, it is a parry.   Red: dodge.\n\nEnter or tap', play: '', won: '<b>Won</b>\nEnter or tap', lost: '<b>Lost</b>\nEnter or tap' }[scene];
  if (text !== told) card.innerHTML = told = text;
  if (!playing) return;
  bar(20, 20, wide, 16, hero.bar.now, hero.bar.late, '#4fd07a'); bar(20, 44, wide * 0.6, 6, hero.fighter.guard / hero.fighter.most.guard, 0, '#7db4ff');
  pen.textAlign = 'left'; pen.fillStyle = '#fff'; pen.font = '600 15px system-ui, sans-serif'; pen.fillText(`Wave ${Math.max(1, Math.min(3, wave))} of 3`, 20, 74);
  for (const p of duel.enemies) { const [x, y] = onScreen(p.x, p.kind === 'brute' ? 3 : 2, p.y); bar(x - 28, y, 56, 6, p.bar.now, p.bar.late, '#ef5b4a'); }
  pen.textAlign = 'center';
  for (const n of duel.numbers.all) {
    const p = duel.people.find(it => it.id === n.to); if (!p) continue;
    const [x, y] = onScreen(p.x, 1.9, p.y), size = 20 + Math.min(18, n.amount / 2) + (n.age < 6 ? 6 - n.age : 0);
    pen.globalAlpha = Math.min(1, (45 - n.age) / 15); pen.font = `800 ${size}px system-ui, sans-serif`; pen.lineWidth = 4; pen.strokeStyle = '#1a1420'; pen.fillStyle = n.kind === 'hurt' ? '#ff6b5e' : n.hits > 2 ? '#ffd34d' : '#fff';
    pen.strokeText(n.amount, x + n.lane * 22, y - 12 - n.age * 0.8); pen.fillText(n.amount, x + n.lane * 22, y - 12 - n.age * 0.8);
  }
  for (const w of words) { const [x, y] = onScreen(w.x, 2.3, w.y); pen.globalAlpha = Math.min(1, w.left / 15); pen.font = '800 26px system-ui, sans-serif'; pen.lineWidth = 5; pen.strokeStyle = '#1a1420'; pen.fillStyle = w.color; pen.strokeText(w.text, x, y - 30 + w.left * 0.4); pen.fillText(w.text, x, y - 30 + w.left * 0.4); }
  pen.globalAlpha = 1;
}

// ---- Scenes
let scene = 'title', duel = new Duel(seed), words = [], ended = 0, told = null;
const figures = new Map(), shake = new Shake({ far: 0.35 }), down = new Set(), hit = new Set(), stick = { id: null, x: 0, y: 0, dx: 0, dy: 0 };
function clear() {
  for (const it of figures.values()) { it.all.traverse(o => o.geometry?.dispose()); it.own.forEach(m => m.dispose()); it.mark.geometry.dispose(); it.mark.material.dispose(); it.fill.material.dispose(); it.fan.geometry.dispose(); it.fan.material.dispose(); view.remove(it.all, it.mark, it.fill, it.fan); }
  figures.clear();
}
const axis = (minus, plus) => (plus.some(k => down.has(k)) ? 1 : 0) - (minus.some(k => down.has(k)) ? 1 : 0);
function step() {
  if (scene !== 'play') {
    if (hit.has('Enter') || hit.has('Tap')) { clear(); duel = new Duel(seed++); words = []; scene = 'play'; }
    hit.clear(); return;
  }
  const x = axis(['KeyA', 'ArrowLeft'], ['KeyD', 'ArrowRight']) + stick.dx, y = axis(['KeyW', 'ArrowUp'], ['KeyS', 'ArrowDown']) + stick.dy;
  duel.step({ x, y, light: hit.has('KeyJ'), heavy: hit.has('KeyU'), dodge: hit.has('KeyL') || hit.has('Space'), block: down.has('KeyK') });
  hit.clear();
  for (const b of duel.blows) {
    const to = figures.get(b.to), at = duel.people.find(p => p.id === b.to);
    if (to && b.kind !== 'parry') { to.flash = b.damage ? 8 : 0; to.kick = b.damage ? 0.25 + b.stop * 0.03 : 0.15; }
    shake.add(b.kind === 'parry' ? 0.35 : 0.08 + b.stop * 0.03);
    const said = { block: ['Block', '#9cc7ff'], parry: ['Parry!', '#ffe27a'], break: ['Broken!', '#ff6b5e'] }[b.kind];
    if (said) words.push({ text: said[0], color: said[1], x: at.x, y: at.y, left: 40 });
  }
  words = words.filter(w => --w.left > 0);
  live();
  // The last fall is seen before the words come. The rules stand still by then, so the page counts.
  if (duel.scene === 'play') ended = 0; else if (++ended > 50) scene = duel.scene;
}
function live() {
  for (const p of duel.people) {
    if (!figures.has(p.id)) figures.set(p.id, figure(p.kind, p.id));
    const it = figures.get(p.id); it.angle ??= p.angle;
    animate(it, p);
  }
}
function draw() {
  if (!figures.size) live();
  for (const [id, it] of figures) { const p = duel.people.find(q => q.id === id); it.all.visible = Boolean(p); if (p) pose(it, p); else it.mark.visible = it.fill.visible = it.fan.visible = false; }
  const s = shake.update(1 / 60), back = Math.max(1, 1.35 / camera.aspect), { hero } = duel;
  camera.position.set(hero.x * 0.6 + s.x, 6.4 * back + s.y, 9.6 * back + hero.y * 0.6); camera.lookAt(hero.x * 0.6 + s.x, 0.7, hero.y * 0.6 - 0.6);
  renderer.render(view, camera); drawOver();
}
function fit() {
  const ratio = Math.min(devicePixelRatio, 2);
  renderer.setPixelRatio(ratio); renderer.setSize(innerWidth, innerHeight);
  over.width = innerWidth * ratio; over.height = innerHeight * ratio; over.style.width = `${innerWidth}px`; over.style.height = `${innerHeight}px`;
  camera.aspect = innerWidth / innerHeight; camera.updateProjectionMatrix(); draw();
}

// ---- Input: keys, or a stick on the left half and buttons
addEventListener('keydown', e => { if (!e.repeat) { down.add(e.code); hit.add(e.code); } });
addEventListener('keyup', e => down.delete(e.code));
addEventListener('blur', () => down.clear());
for (const button of document.querySelectorAll('button')) {
  button.addEventListener('pointerdown', e => { e.stopPropagation(); down.add(button.dataset.key); hit.add(button.dataset.key); if (scene !== 'play') hit.add('Tap'); });
  for (const end of ['pointerup', 'pointercancel', 'pointerleave']) button.addEventListener(end, () => down.delete(button.dataset.key));
}
addEventListener('pointerdown', e => { hit.add('Tap'); if (e.pointerType === 'touch' && e.clientX < innerWidth / 2) Object.assign(stick, { id: e.pointerId, x: e.clientX, y: e.clientY }); });
addEventListener('pointermove', e => { if (e.pointerId === stick.id) { const dx = e.clientX - stick.x, dy = e.clientY - stick.y, far = Math.hypot(dx, dy); Object.assign(stick, far > 12 ? { dx: dx / far, dy: dy / far } : { dx: 0, dy: 0 }); } });
for (const end of ['pointerup', 'pointercancel']) addEventListener(end, e => { if (e.pointerId === stick.id) Object.assign(stick, { id: null, dx: 0, dy: 0 }); });
addEventListener('resize', fit);
fit();

if (params.get('manual') !== '1') {
  let last = performance.now(), owed = 0;
  renderer.setAnimationLoop(now => {
    owed += Math.min((now - last) / 1000, 0.25); last = now;
    while (owed >= 1 / 60) { step(); owed -= 1 / 60; }
    draw();
  });
}
window.game = {
  get scene() { return scene; },
  get state() { return duel.told; },
  sets: SETS,
  press(code) { hit.add(code); },
  hold(code, on) { if (on) down.add(code); else down.delete(code); },
  step(n = 1) { for (let i = 0; i < n; i++) step(); draw(); },
};
