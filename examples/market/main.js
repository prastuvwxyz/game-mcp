// Night Market: four stalls, four kinds of game. Each stall is a class with step(dt), key(code), scene and state; its rules are in their own file.
import { Crates } from './crates.js';
import { Gong } from './gong.js';
import { Satay } from './satay.js';
import { Shadow } from './shadow.js';
import { crate, gong, puppet, skewer } from './pictures.js';

const STEP = 1 / 60, params = new URLSearchParams(location.search), isManual = params.get('manual') === '1', seed = Number(params.get('seed') ?? 1);
const stage = document.querySelector('#stage'), back = document.querySelector('#back');
const STALLS = [
  { id: 'crates', Stall: Crates, name: 'Warehouse', about: 'Push the crates onto their marks.', color: '#2b6ca3', picture: `<svg viewBox="0 0 90 84">${[[2, 42], [44, 42], [23, 2]].map(([x, y]) => `<g transform="translate(${x} ${y})">${crate}</g>`).join('')}</svg>` },
  { id: 'shadow', Stall: Shadow, name: 'Shadow play', about: 'Three fights with a hand of cards.', color: '#a3201f', picture: `<svg viewBox="-62 -132 134 182"><g transform="translate(-24 0)">${puppet('hero', -70)}</g><g transform="translate(40 0) scale(-1 1)">${puppet('monkey', -40)}</g></svg>` },
  { id: 'satay', Stall: Satay, name: 'Satay stand', about: 'Fan the coals. Buy a second grill. Then a ship.', color: '#2f8f6b', picture: `<svg viewBox="0 0 120 110">${skewer(30, 56, -9, 0)}${skewer(60, 54, 0, 1)}${skewer(90, 56, 9, 0)}</svg>` },
  { id: 'gong', Stall: Gong, name: 'Gong', about: 'Four keys, one song, one minute.', color: '#7a3b86', picture: `<svg viewBox="0 0 120 120"><path d="M8 112V10H112V112" fill="none" stroke="#5f2f2a" stroke-width="8"/><path d="M38 14v22M82 14v22" stroke="#5f2f2a" stroke-width="3"/>${gong(60, 68, 38)}</svg>` },
];
let open = null; // { id, stall }

function street() {
  open?.stall.close?.(); open = null; back.hidden = true;
  stage.innerHTML = `<div class="street"><h1>Night Market</h1><div class="stalls">${STALLS.map((it, i) => `<button class="stall" data-id="${it.id}" style="--color:${it.color}"><div class="awning"></div><div class="inside">${it.picture}</div><div class="desk"><b>${i + 1}&ensp;${it.name}</b><span>${it.about}</span></div></button>`).join('')}</div></div>`;
}
function enter(id) {
  const { Stall } = STALLS.find(it => it.id === id);
  stage.innerHTML = ''; back.hidden = false; back.blur();
  open = { id, stall: new Stall(stage, { seed, isManual }) };
}
stage.addEventListener('click', event => { const id = event.target.closest('.stall')?.dataset.id; if (id) enter(id); });
back.addEventListener('click', street);
function key(code, moment) {
  if (code === 'Escape') return street();
  if (open) return open.stall.key?.(code, moment);
  const it = STALLS[Number(code.replace('Digit', '')) - 1]; if (it) enter(it.id);
}
addEventListener('keydown', event => { if (event.repeat || event.metaKey || event.ctrlKey) return; if (/^(Arrow|Space)/.test(event.code)) event.preventDefault(); key(event.code, event.timeStamp); });

/** Night sky, a few roofs, and bulbs on a wire. */
document.querySelector('#sky').innerHTML = `<svg viewBox="0 0 1600 900" preserveAspectRatio="xMidYMid slice"><defs><linearGradient id="n" x2="0" y2="1"><stop stop-color="#12122e"/><stop offset=".6" stop-color="#3a2657"/><stop offset="1" stop-color="#8a4157"/></linearGradient><radialGradient id="b"><stop stop-color="#ffdf96" stop-opacity=".75"/><stop offset="1" stop-color="#ffb45a" stop-opacity="0"/></radialGradient></defs><rect width="1600" height="900" fill="url(#n)"/>${Array.from({ length: 70 }, (_, i) => `<circle cx="${(i * 733) % 1600}" cy="${(i * 257) % 420}" r="${1 + i % 3 * 0.5}" fill="#fff" opacity="${0.25 + i % 4 * 0.15}"/>`).join('')}<path d="M0 700H90V610H130L170 570 210 610H300V660H420V560H470L520 500 570 560H640V640H800V590L850 550 900 590V650H1040V540H1180V620H1290L1340 575 1390 620H1500V660H1600V900H0Z" fill="#1d1633"/>${[[0, 0], [533, 1], [1066, 0]].map(([x]) => `<path d="M${x} 60Q${x + 266} 190 ${x + 533} 60" fill="none" stroke="#0d0b1c" stroke-width="3"/>${Array.from({ length: 7 }, (_, i) => { const t = (i + 0.5) / 7, bx = x + 533 * t, by = 60 + 260 * t * (1 - t); return `<circle cx="${bx}" cy="${by + 10}" r="46" fill="url(#b)"/><circle cx="${bx}" cy="${by + 10}" r="8" fill="#ffe9b0"/>`; }).join('')}`).join('')}<rect y="800" width="1600" height="100" fill="#171029"/></svg>`;

street();
if (params.has('stall')) enter(params.get('stall'));
if (!isManual) {
  let last = performance.now(), owed = 0;
  const frame = now => { owed += Math.min(0.25, (now - last) / 1000); last = now; while (owed >= STEP) { open?.stall.step?.(STEP); owed -= STEP; } open?.stall.draw?.(); requestAnimationFrame(frame); };
  requestAnimationFrame(frame);
}
window.game = {
  get scene() { return open ? open.stall.scene : 'menu'; },
  get state() { return { stall: open?.id ?? null, ...open?.stall.state }; },
  press(code) { key(code); },
  hold() {},
  step(n = 1) { for (let i = 0; i < n; i++) open?.stall.step?.(STEP); open?.stall.draw?.(); },
};
