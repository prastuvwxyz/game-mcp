// The deck of a carrier, a place for kit/web/screens.js: a platform (bay.js), a table of light (sectors.js), the hold
// (exchange.js). The camera walks along.
//
//     const deck = makeDeck({ renderer, land, nations, state });  deck.show(machine);   // a mech of mechs.js
//
// A line goes from [data-slot] to its part; [data-sector] lies on its field.
import * as THREE from 'three';
import { build } from './bricks.js';

const T = Math.PI / 2, POSES = { // where the camera stands and looks, wide and upright; and how far the picture is shifted
  rig: [[4.6, 4.6, -13.5], [0, 2.7, 0], [6.4, 6, -21], [0, 0.6, 0]], war: [[59.4, 10, 8.6], [62.3, 0, 0.4], [60, 20, 10], [60, 0, 3.2]], market: [[118, 5, -12], [124, 2.6, 4], [120, 5, -16], [124, 1, 0]],
};
function hall() {
  const wall = '#20242f', rib = '#2f3542', warm = '#ffb35c', cold = '#5fc8ff', all = [{ box: [220, 0.4, 60], cut: 0.05, at: [60, -0.3, 6], colour: '#1b1e27', of: 'metal' }, { box: [220, 26, 1], cut: 0.1, at: [60, 12, 22], colour: wall, low: '#12141b' }];
  for (let i = -4; i < 17; i++) { const x = i * 9, up = Math.abs(x - 60) < 16 ? 30 : 0; all.push({ box: [1.4, 25, 2.4], cut: 0.3, at: [x, 12, 20.6], colour: rib, of: 'metal' }, { box: [0.16, 9, 0.2], cut: 0.04, at: [x + 0.95, 7, 19.3], colour: i % 3 ? cold : warm, of: 'light' }, { box: [1.1, 1.1, 40], cut: 0.2, at: [x, 20 + up, 4], colour: rib }, { box: [5.6, 0.12, 0.5], cut: 0.03, at: [x + 4.5, 18.7 + up, 9], colour: '#d8ecff', of: 'light' }, { box: [6.4, 5.5, 0.4], cut: 0.2, at: [x + 4.5, 5, 21.2], colour: '#282d3a' }, { box: [5, 0.14, 0.3], cut: 0.03, at: [x + 4.5, 8.2, 20.9], colour: warm, of: 'light' }); }
  // The platform with its arms; crates and barrels in the hold.
  all.push({ tube: [5.2, 5.8, 0.7], at: [0, 0.1, 0], round: 8, colour: '#2c313d', of: 'metal' }, { ring: [5, 0.07], at: [0, 0.47, 0], turn: [T, 0, 0], round: 24, colour: warm, of: 'light' }); for (const s of [-1, 1]) all.push({ box: [1.4, 11, 1.6], cut: 0.3, at: [s * 8.4, 5.4, 3], colour: '#c58a2c', low: '#5b3f18' }, { box: [4.4, 0.8, 1], cut: 0.2, at: [s * 6.3, 7.6, 3], colour: rib, of: 'metal' }, { box: [0.6, 1.4, 0.8], cut: 0.12, at: [s * 4.2, 7.1, 3], colour: '#c58a2c' }, ...[0, 1, 2, 3].map(i => ({ box: [1.44, 0.3, 1.64], cut: 0.05, at: [s * 8.4, 1.2 + i * 1.1, 3], turn: [0, 0, 0.5], colour: '#17181e' })));
  for (let i = 0; i < 34; i++) { const a = Math.sin(i * 12.9) * 0.5 + 0.5, x = 111 + (i % 9) * 3.3, y = Math.floor(i / 9) * 2.4 + 1.1; if (a > 0.2 + Math.floor(i / 9) * 0.2) all.push({ box: [2.9, 2.2, 2.6], cut: 0.14, at: [x, y, 6 + a * 2], turn: [0, (a - 0.5) * 0.2, 0], colour: ['#8a4a34', '#3d5a63', '#7d6a3c', '#4b4f63'][i % 4], low: '#1d1c22' }, { box: [1.4, 0.16, 0.1], cut: 0.03, at: [x, y + 0.5, 4.6 + a * 2], colour: i % 2 ? warm : cold, of: 'light' }); }
  all.push({ tube: [5.7, 6.4, 1], at: [60, -0.2, 0], round: 6, colour: '#262b37', of: 'metal' }, { ring: [5.6, 0.07], at: [60, 0.34, 0], turn: [T, 0, 0], round: 24, colour: cold, of: 'light' }); return build(all);
}

export function makeDeck({ renderer, land, nations, state }) {
  const scene = new THREE.Scene(), eye = new THREE.PerspectiveCamera(38, 1, 0.1, 160), stand = new THREE.Group(), table = new THREE.Group(), key = new THREE.SpotLight('#ffe2bd', 900, 60, 0.5, 0.6, 1.6), rim = new THREE.SpotLight('#6fb4ff', 1500, 60, 0.6, 0.6, 1.6), low = new THREE.PointLight('#ff9a4a', 60, 22, 1.6); let now = null, last = 0;
  scene.background = new THREE.Color('#0b0d14'); scene.fog = new THREE.Fog('#0f131d', 22, 70); key.position.set(9, 14, -13); rim.position.set(-10, 13, 11); low.position.set(0, 1.2, -4); key.castShadow = true; key.shadow.mapSize.set(1024, 1024); key.shadow.bias = -0.002; table.position.set(60, 0.6, 0); scene.add(hall(), stand, table, key, key.target, rim, rim.target, low, new THREE.HemisphereLight('#7f95c4', '#2a1d18', 0.95)); key.target.position.y = rim.target.position.y = 2;
  const six = new THREE.CylinderGeometry(0.93, 0.93, 1, 6), edge = new THREE.EdgesGeometry(six), hexes = new Map(land.list.map(it => { const hold = new THREE.Group(), body = new THREE.Mesh(six, new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.4, blending: THREE.AdditiveBlending, depthWrite: false })), line = new THREE.LineSegments(edge, new THREE.LineBasicMaterial({ transparent: true, opacity: 0.9 })); hold.position.set(it.x, 0, it.z); hold.add(body, line); table.add(hold); return [it.id, { hold, body, line, it }]; }));
  const lamp = new THREE.PointLight('#64d4ff', 16, 26, 1.3); lamp.position.set(60, 3, 0); scene.add(lamp); const work = new THREE.PointLight('#ffcf96', 420, 46, 1.5); work.position.set(121, 9, -5); scene.add(work); const seen = (v, w, h) => { const p = v.clone().project(eye); return [(p.x + 1) / 2 * w, (1 - p.y) / 2 * h]; };

  return {
    views: { rig: [0, 0], war: [1, 0], market: [2, 0] },
    show(machine) { if (machine === now) return; now?.traverse(it => it.geometry?.dispose()); now = machine; stand.clear(); machine.position.set(0, 0.45, 0); machine.rotation.set(0, 0, 0); stand.add(machine); },
    paint(pen, w, h, [at], time) {
      const isTall = w < h, all = Object.values(POSES), i = Math.min(1, Math.floor(at)), t = at - i, k = t * t * (3 - 2 * t), pose = n => all[n].slice(isTall ? 2 : 0, isTall ? 4 : 2).map(it => new THREE.Vector3(...it)), [a, b] = [pose(i), pose(i + 1)], dt = Math.min(0.1, time - last); last = time;
      eye.aspect = w / h; eye.fov = isTall ? 46 : 38; eye.position.copy(a[0].lerp(b[0], k)); eye.lookAt(a[1].lerp(b[1], k)); eye.updateProjectionMatrix(); stand.rotation.y = 0.32 + Math.sin(time * 0.35) * 0.2; now?.walk(time, 0); low.intensity = 60 + Math.sin(time * 5) * 5;
      for (const { hold, body, line, it } of hexes.values()) { const isIt = it.id === state.sector, tone = nations[it.owner].colour, isFront = land.isFront(it), high = 0.18 + it.yields * 0.13 + (isIt ? 0.75 : 0), s = hold.scale; body.material.color.set(tone); line.material.color.set(isIt ? '#ffffff' : tone); body.material.opacity = isIt ? 0.75 : isFront ? 0.4 + 0.12 * Math.sin(time * 3 + it.q) : 0.24; s.y += (high - s.y) * Math.min(1, dt * 9 + (dt ? 0 : 1)); hold.position.y = s.y / 2 + 0.1; }
      renderer.setPixelRatio(Math.min(2, devicePixelRatio || 1)); renderer.setSize(w, h, false); renderer.render(scene, eye); pen.drawImage(renderer.domElement, 0, 0, w, h); const root = document.querySelector('.menu.screens'), from = root.getBoundingClientRect();
      for (const el of root.querySelectorAll('[data-sector]')) { const { hold, it } = hexes.get(el.dataset.sector), [x, y] = seen(new THREE.Vector3(60 + it.x, 0.7 + hold.scale.y, it.z), w, h); el.style.left = `${x}px`; el.style.top = `${y}px`; }
      if (now && at < 0.4) for (const el of root.querySelectorAll('[data-slot]')) { const b_ = el.getBoundingClientRect(), [x, y] = seen(now.point(el.dataset.slot), w, h), isOn = el.getAttribute('aria-pressed') === 'true', isLeft = b_.left - from.left + b_.width / 2 < x, x0 = (isLeft ? b_.right : b_.left) - from.left, y0 = b_.top - from.top + b_.height / 2, bend = x0 + (x - x0) * 0.35; pen.globalAlpha = (1 - at * 2.5) * (isOn ? 1 : 0.45); pen.strokeStyle = pen.fillStyle = isOn ? '#ffc56b' : '#a9c8e8'; pen.lineWidth = isOn ? 2.4 : 1.2; pen.beginPath(); pen.moveTo(x0, y0); pen.lineTo(bend, y0); pen.lineTo(x, y); pen.stroke(); pen.beginPath(); pen.arc(x, y, isOn ? 6 : 3.4, 0, 7); pen.fill(); if (isOn) { pen.beginPath(); pen.arc(x, y, 12 + Math.sin(time * 5) * 2, 0, 7); pen.stroke(); } pen.globalAlpha = 1; }
    },
  };
}
