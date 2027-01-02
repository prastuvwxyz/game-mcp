// The case of kit/web/case.js as a real one: open on a table under a lamp, with the things in it. A place for screens.js:
//
//     const state = {}, table = caseTable({ renderer, state, model: kind => myThings[kind] });
//     new Screens(document.body, { place: table, tabs: [{ id: 'case', draw: pack({ …, state }) }, …] });
//
// The page says where the boxes are, and the case goes there: so it fits every screen, and what is pressed is what is seen.
// A model lies in the plane of x and y and is seen along z; it is made as large as its boxes allow.
import * as THREE from 'three';
import { build } from './bricks.js';
import { size } from './pack.js';
import { planks, worn } from './worn.js';

const EDGE = 0.34, DEEP = 0.75;

function shell(wide, high) {
  const W = wide + EDGE * 2, H = high + EDGE * 2, hide = '#3b2418', dark = '#24140d', brass = '#8f7038', all = [];
  for (const [w, h, x, y] of [[W, EDGE, 0, (H - EDGE) / 2], [W, EDGE, 0, -(H - EDGE) / 2], [EDGE, H, (W - EDGE) / 2, 0], [EDGE, H, -(W - EDGE) / 2, 0]]) all.push({ box: [w, h, DEEP * 1.5], cut: 0.08, at: [x, y, -DEEP * 0.4], colour: hide });
  for (const x of [-1, 1]) for (const y of [-1, 1]) all.push({ box: [0.62, 0.62, 0.3], cut: 0.1, at: [x * (W / 2 - 0.24), y * (H / 2 - 0.24), DEEP * 0.3], colour: brass, of: 'metal' });
  // The lid stands open behind it; the handle and two locks are in front.
  all.push({ box: [W, 1.1, 0.5], cut: 0.12, at: [0, H / 2 + 0.6, 0.1], turn: [-0.5, 0, 0], colour: dark }, { box: [W * 0.94, 0.14, 0.14], at: [0, H / 2 + 0.98, 0.5], colour: brass, of: 'metal' });
  for (const x of [-0.3, 0.3]) all.push({ box: [0.5, 0.42, 0.2], cut: 0.06, at: [W * x, -H / 2 - 0.05, 0.12], colour: brass, of: 'metal' }, { ball: [0.09], at: [W * x, -H / 2 - 0.05, 0.24], colour: '#3a2712', of: 'metal' });
  all.push({ box: [W * 0.26, 0.24, 0.3], cut: 0.1, at: [0, -H / 2 - 0.42, 0], colour: dark }, ...[-1, 1].map(s => ({ box: [0.2, 0.5, 0.26], cut: 0.06, at: [s * W * 0.12, -H / 2 - 0.2, 0], colour: brass, of: 'metal' })));
  return build(all);
}

export function caseTable({ renderer, state, model, table = '#4a382b' }) {
  const scene = new THREE.Scene(), eye = new THREE.PerspectiveCamera(30, 1, 0.1, 200), lamp = new THREE.SpotLight('#ffdcaa', 620, 0, 0.62, 0.7, 1.7), rim = new THREE.DirectionalLight('#6d9ac9', 0.8);
  lamp.position.set(-5, 6, 13); lamp.castShadow = true; lamp.shadow.mapSize.set(1024, 1024); lamp.shadow.bias = -0.002; lamp.shadow.radius = 5; rim.position.set(6, 3, 5); scene.add(lamp, lamp.target, rim, new THREE.HemisphereLight('#8fa3c4', '#20140c', 0.5));
  const wood = new THREE.Mesh(new THREE.PlaneGeometry(200, 120), new THREE.MeshStandardMaterial({ map: worn(table, planks, { many: 20, size: 512 }), roughness: 0.8 })); wood.position.z = -DEEP * 1.15; wood.receiveShadow = true; scene.add(wood);
  const box = new THREE.Group(), lying = new Map(), shown = new THREE.Group(); scene.add(box, shown); let of = null, place = null, large = null, was = 0;
  const cloth = () => { const { wide, high } = state.pack, felt = worn('#2f3a35', (pen, px) => { pen.strokeStyle = 'rgb(0 0 0 / .6)'; pen.lineWidth = 7; pen.strokeRect(0, 0, px, px); pen.strokeStyle = 'rgb(220 240 220 / .12)'; pen.lineWidth = 2; pen.strokeRect(6, 6, px - 12, px - 12); }, { size: 128 }); felt.repeat.set(wide, high); const it = new THREE.Mesh(new THREE.PlaneGeometry(wide, high), new THREE.MeshStandardMaterial({ map: felt, roughness: 1 })); it.position.z = -DEEP * 0.5; it.receiveShadow = true; return it; };
  /** As large as w to h allow; turned for the case. */
  const laid = (kind, w, h) => { const hold = new THREE.Group(), it = model(kind).clone(), b = new THREE.Box3().setFromObject(it), s = b.getSize(new THREE.Vector3()), m = b.getCenter(new THREE.Vector3()); it.position.sub(m); hold.add(it); hold.scale.setScalar(Math.min(w / s.x, h / s.y)); return hold; };

  return {
    views: { case: [0, 0], plan: [1, 0], notes: [2, 0] }, scene,
    paint(pen, w, h, [at], time) {
      const page = document.querySelector('.screens .pack'), root = page?.closest('.screens').getBoundingClientRect(), dt = Math.min(0.1, Math.max(0, time - was)); was = time;
      if (page) { const b = page.getBoundingClientRect(); place = [b.left - root.left, b.top - root.top, b.width, b.height]; }
      const { wide, high, items } = state.pack, [x, y, across] = place ?? [w * 0.1, h * 0.2, w * 0.5], unit = across / wide, cx = x + across / 2, cy = y + unit * high / 2;
      if (of !== state.pack) { of = state.pack; box.clear(); box.add(shell(wide, high), cloth()); lying.clear(); }
      // The middle of the case is the middle of the lens, wherever on the screen it is: seen straight from above.
      const W = 2 * Math.max(cx, w - cx), H = 2 * Math.max(cy, h - cy), far = 24; eye.fov = 2 * Math.atan(H / unit / 2 / far) * 180 / Math.PI; eye.aspect = W / H; eye.position.set(at * w / unit, 0, far); eye.setViewOffset(W, H, W / 2 - cx, H / 2 - cy, w, h); lamp.position.x = -5 + eye.position.x; lamp.target.position.x = eye.position.x + (w / 2 - cx) / unit * 0.5;
      for (const [id, it] of lying) if (!items.some(a => a.id === id)) { box.remove(it); lying.delete(id); }
      for (const it of items) {
        const [a, b] = it.size; let el = lying.get(it.id); if (!el) { el = laid(it.kind, a * 0.88, b * 0.86); lying.set(it.id, el); box.add(el); el.position.z = 3; }
        const up = state.lifted?.id === it.id, now = up ? { ...it, ...state.lifted } : it, [p, q] = size(now), goal = [now.x + p / 2 - wide / 2, high / 2 - now.y - q / 2, up ? 1.5 : it.id === state.chosen ? 0.35 : 0], k = dt ? 1 - Math.exp(-dt * 16) : 1;
        ['x', 'y', 'z'].forEach((axis, i) => { el.position[axis] += (goal[i] - el.position[axis]) * k; }); const turn = now.turned ? -Math.PI / 2 : 0; el.rotation.z += (turn - el.rotation.z) * k; el.rotation.y = up ? Math.sin(time * 3) * 0.08 : 0;
      }
      const photo = document.querySelector('.screens .photo'), chosen = items.find(it => it.id === state.chosen); shown.visible = !!(photo?.offsetWidth && chosen);
      if (shown.visible) {
        const b = photo.getBoundingClientRect(), near = 4, less = (far - near) / far; if (large !== chosen.kind) { large = chosen.kind; shown.clear(); shown.add(laid(chosen.kind, 1, 1)); }
        const s = Math.min(b.width, b.height * 1.5) / unit * less * 0.74; shown.scale.setScalar(s); shown.position.set((b.left - root.left + b.width / 2 - cx) / unit * less, -(b.top - root.top + b.height / 2 - cy) / unit * less, near); shown.rotation.set(0.25 + Math.sin(time * 0.7) * 0.12, Math.sin(time * 0.9) * 0.7, 0);
      }
      const fine = Math.min(2, devicePixelRatio || 1); renderer.setPixelRatio(fine); renderer.setSize(w, h, false); renderer.render(scene, eye); pen.drawImage(renderer.domElement, 0, 0, w, h);
    },
  };
}
