// Corner shop: the page. Rules in rules.js, picture in view.js, texts in hud.js; here they meet input, sound, the save and the loop.
import { Hud, rp } from './hud.js';
import { GOODS, IDS, NOTES, act, first, load, save, start, step } from './rules.js';
import { View } from './view.js';

const STEP = 1 / 60, SAVE = 'corner-shop', params = new URLSearchParams(location.search), isManual = params.get('manual') === '1';
const canvas = document.querySelector('canvas'), view = new View(canvas), hud = new Hud(document.querySelector('#hud'), view.icons(), what => run(what));
const newSeed = () => Number(params.get('seed') ?? (isManual ? 1 : Date.now() % 100000));
let shop = (!isManual && kept()) || start(newSeed()), isTitle = true, steps = 0;

function kept() { try { const it = load(localStorage.getItem(SAVE)); return it?.version === 1 && it.scene !== 'over' ? it : null; } catch { return null; } }
function keep() { if (!isManual) try { localStorage.setItem(SAVE, save(shop)); } catch { /* private window: play without a save */ } }

// ---- Sound: short tones after the first tap
let audio = null;
function tone(notes, { type = 'triangle', loud = 0.09, long = 0.16, gap = 0.07 } = {}) {
  if (!audio || audio.state !== 'running') return;
  notes.forEach((hertz, i) => {
    const at = audio.currentTime + i * gap, voice = audio.createOscillator(), gain = audio.createGain();
    voice.type = type; voice.frequency.value = hertz; gain.gain.setValueAtTime(loud, at); gain.gain.exponentialRampToValueAtTime(0.0008, at + long);
    voice.connect(gain).connect(audio.destination); voice.start(at); voice.stop(at + long);
  });
}
const SOUNDS = { arrive: () => tone([1047, 1319], { type: 'sine', loud: 0.05, long: 0.5, gap: 0.12 }), bag: () => tone([392, 523]), served: () => tone([784, 988, 1319]), stock: () => tone([262, 330]), no: () => tone([196, 165], { type: 'square', loud: 0.035 }), note: () => tone([1568], { type: 'sine', loud: 0.04, long: 0.08 }), leave: () => tone([330, 262, 208], { gap: 0.13 }), bought: () => tone([523, 659, 784, 1047], { gap: 0.1, long: 0.4 }), evening: () => tone([523, 440, 349], { type: 'sine', gap: 0.2, long: 0.7 }), lent: () => tone([523, 622]), ordered: () => tone([880, 880], { type: 'sine', loud: 0.05 }) };

/** What the rules told, made visible. */
function show(events) {
  for (const { kind, person, sum, why, id, debt, mood } of events) {
    const head = person ? view.headOf(person.id) : null;
    if (kind !== 'no' || why) SOUNDS[kind]?.();
    if (kind === 'served' && sum) hud.float(`+${rp(sum)}`, 'good-news', head);
    if (kind === 'no' && why) hud.float(why, 'bad-news', head);
    if (kind === 'mistake') hud.float(`${rp(sum)} too much`, 'bad-news', head && { x: head.x, y: head.y + 34 });
    if (kind === 'leave') { view.leave(person.id, mood); hud.float(`${person.name} leaves`, 'bad-news', head); }
    if (kind === 'stock' && shop.scene === 'open') hud.float(`${GOODS[id].name} came in`, 'good-news');
    if (kind === 'debt') hud.float(debt.isGood ? `${debt.name} paid back ${rp(debt.sum)}` : `${debt.name} never paid`, debt.isGood ? 'good-news' : 'bad-news', { x: innerWidth / 2, y: 90 });
    if (['evening', 'open', 'bought'].includes(kind)) keep();
  }
}
function run(what) {
  if (!audio && !isManual) audio = new AudioContext();
  audio?.resume();
  if (what === 'begin') isTitle = false;
  else if (what === 'again') { shop = start(newSeed() + shop.book.day); view.clear(); isTitle = false; keep(); }
  else if (!isTitle) show(act(shop, what));
}

const scene = () => (isTitle ? 'title' : shop.scene);
/** One set of keys: digits are goods, then notes, then orders. */
function key(code) {
  const digit = Number(code.match(/^(?:Digit|Numpad)(\d)$/)?.[1]) - 1, now = scene(), stage = first(shop)?.stage;
  if (code === 'Enter') return run({ title: 'begin', over: 'again', evening: 'open' }[now] ?? 'give');
  if (now === 'evening' && IDS[digit]) return run(`order:${IDS[digit]}`);
  if (now !== 'open') return;
  if (stage === 'change') { const notes = NOTES.filter(it => it < first(shop).paid); if (notes[digit]) run(`note:${notes[digit]}`); if (code === 'Backspace') run('back'); return; }
  if (stage === 'lend') { if (code === 'KeyY') run('yes'); if (code === 'KeyN') run('no'); return; }
  if (IDS[digit]) run(`good:${IDS[digit]}`); else if (code === 'Space') run('sorry');
}
addEventListener('keydown', event => {
  if (event.repeat || event.metaKey || event.ctrlKey || event.altKey) return;
  if ((event.code === 'Enter' || event.code === 'Space') && event.target.closest?.('button')) return; // the button takes it
  if (['Space', 'Backspace'].includes(event.code)) event.preventDefault();
  key(event.code);
});
canvas.addEventListener('pointerdown', event => { const id = view.at(event.clientX, event.clientY); if (id && scene() === 'open') run(`good:${id}`); });
canvas.addEventListener('pointermove', event => { canvas.style.cursor = scene() === 'open' && view.at(event.clientX, event.clientY) ? 'pointer' : ''; });
addEventListener('pagehide', () => { if (!isTitle) keep(); });

function tick() { if (!isTitle) show(step(shop, STEP)); view.step(shop, STEP); hud.step(STEP); steps++; }
function draw() { hud.draw(shop, scene()); view.draw(shop, hud.free); hud.point(shop, scene(), id => view.headOf(id)); }

if (!isManual) {
  let last = performance.now(), owed = 0;
  const frame = now => { owed += Math.min(0.1, (now - last) / 1000); last = now; while (owed >= STEP) { tick(); owed -= STEP; } draw(); requestAnimationFrame(frame); };
  requestAnimationFrame(frame);
}
draw();
window.game = {
  get scene() { return scene(); },
  get state() {
    const { book, stars, queue, slots, owned, debts, late, time, today, coming } = shop;
    return { day: book.day, money: book.money, time: Math.round(time * 10) / 10, stars, late, owned, debts: debts.length, coming: coming.length, ...today, stock: Object.fromEntries(slots.map(it => [it.item, it.count])), queue: queue.map(it => ({ name: it.name, stage: it.walk ? 'walks' : it.stage, wants: it.wants, bag: it.bag, paid: it.paid, given: it.given, patience: Math.round(it.patience) })) };
  },
  press(code) { key(code); },
  hold() {},
  step(n = 1) { for (let i = 0; i < n; i++) tick(); draw(); },
  /** For tests: does one of the choices of rules.js. */
  act: run, get shop() { return shop; }, view,
};
