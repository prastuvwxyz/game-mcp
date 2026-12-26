import { Judge, lateness, songClock } from './beat.js';
import { END, LANES, notes, song } from './gong-rules.js';
import { Band } from './gong-sound.js';

const KEYS = { KeyD: 0, KeyF: 1, KeyJ: 2, KeyK: 3, ArrowLeft: 0, ArrowDown: 1, ArrowUp: 2, ArrowRight: 3 }, NAMES = ['D', 'F', 'J', 'K'], COLORS = ['#ffb44a', '#5fd0b5', '#7fb2ff', '#ff8fb1'], AHEAD = 1.5;
const CLICKS = Array.from({ length: 16 }, (_, i) => ({ time: 1.5 + i * 0.6 })), PLACE = 'night-market-late';

export class Gong {
  constructor(box, { seed, isManual }) {
    this.box = box; this.isManual = isManual; this.seed = seed; this.scene = 'ready'; this.flash = [0, 0, 0, 0]; this.sparks = []; this.last = null; this.time = 0; this.count = 0;
    let late = 0; try { late = isManual ? 0 : Number(localStorage.getItem(PLACE)) || 0; } catch { /* forbidden */ } this.late = late;
    box.innerHTML = '<div class="gong"><canvas></canvas><div class="score"></div><div class="say"></div></div>';
    this.canvas = box.querySelector('canvas'); this.pen = this.canvas.getContext('2d');
    this.canvas.addEventListener('pointerdown', event => { const { left, wide } = this.lanes(); this.hit(Math.max(0, Math.min(LANES - 1, Math.floor((event.clientX - left) / wide))), event.timeStamp); });
    box.querySelector('.say').addEventListener('click', event => { const button = event.target.closest('button'); if (button) this.key(button.dataset.key); });
    this.say();
  }
  close() { this.band?.stop(); }
  get state() { const { judge } = this; return { time: +this.now().toFixed(2), score: judge ? +judge.score.toFixed(3) : 0, combo: judge?.combo ?? 0, best: judge?.best ?? 0, late: this.late, ...judge?.counts, next: this.notes?.find(it => !it.isDone && it.time >= this.now() - 0.135) ?? null }; }

  /** The audio is the clock; without it (a test) the steps are. */
  now(moment) { return this.clock ? this.clock.at(moment) : this.time; }
  begin(scene) {
    this.scene = scene; this.time = 0; this.sparks = []; this.last = null;
    this.notes = scene === 'test' ? CLICKS.map(it => ({ ...it })) : notes(this.seed);
    this.judge = new Judge(this.notes, scene === 'test' ? [{ name: 'heard', within: 0.29, points: 1 }] : undefined);
    if (!this.isManual) {
      this.band?.stop(); this.band = new Band(); this.clock = songClock(this.band.audio, { late: scene === 'test' ? 0 : this.late });
      this.band.play(this.clock.start(0.15), scene === 'test' ? { clicks: CLICKS } : { notes: this.notes });
    }
    this.say();
  }
  key(code, moment) {
    if (this.scene === 'play' || this.scene === 'test') { if (code in KEYS || (this.scene === 'test' && code === 'Space')) this.hit(KEYS[code] ?? 0, moment); return; }
    if (code === 'Enter' || code === 'Space') this.begin('play');
    if (code === 'KeyT') this.begin('test');
  }
  hit(lane, moment) {
    if (this.scene !== 'play' && this.scene !== 'test') return;
    this.flash[lane] = 1;
    const got = this.judge.press(this.now(moment), lane);
    if (!got) return;
    got.note.isDone = true; this.last = { text: got.name, side: Math.abs(got.error) < 0.045 ? '' : got.error > 0 ? 'late' : 'early', age: 0 };
    this.sparks.push({ lane, age: 0, isGood: got.name === 'perfect' });
  }
  step(dt) {
    this.time += dt; this.count += dt;
    if (this.last) this.last.age += dt;
    this.flash = this.flash.map(it => Math.max(0, it - dt * 6)); this.sparks = this.sparks.filter(it => (it.age += dt) < 0.4);
    if (this.scene !== 'play' && this.scene !== 'test') return;
    const now = this.now(); this.band?.update();
    for (const note of this.judge.missed(now)) { note.isDone = true; if (this.scene === 'play') this.last = { text: 'miss', side: '', age: 0 }; }
    if (this.scene === 'play' && now > END) { this.scene = 'done'; this.say(); }
    if (this.scene === 'test' && now > CLICKS.at(-1).time + 0.6) {
      const found = lateness(this.judge.errors); this.scene = 'ready'; this.band?.stop(); this.clock = null;
      if (found !== null) { this.late = +found.toFixed(3); try { localStorage.setItem(PLACE, this.late); } catch { /* forbidden */ } }
      this.say(found === null ? 'Those taps were too far apart to tell. Try again, with the clicks.' : `You are ${Math.round(Math.abs(found) * 1000)} ms ${found > 0 ? 'late' : 'early'}. The game now knows.`);
    }
  }
  say(text = '') {
    const box = this.box.querySelector('.say'), { judge } = this; box.hidden = this.scene === 'play' || this.scene === 'test'; box.style.display = box.hidden ? 'none' : '';
    const buttons = `<button class="pill go" data-key="Enter">${this.scene === 'done' ? 'Play again' : 'Play'} <span class="key">Enter</span></button><button class="pill" data-key="KeyT">Timing test <span class="key">T</span></button>`;
    box.innerHTML = this.scene === 'done' ? `<h2>${Math.round(judge.score * 100)} of 100</h2><p>${judge.counts.perfect} perfect, ${judge.counts.good} good, ${judge.counts.ok} ok, ${judge.counts.miss} missed. Longest row ${judge.best}.</p>${buttons}` : `<h2>Gong</h2><p>${text || 'Press D F J K, or tap a lane, when a note reaches the line.<br>With wireless headphones, do the timing test first.'}</p>${buttons}`;
  }
  lanes() { const width = this.canvas.clientWidth, wide = Math.min(110, width / LANES * 0.94); return { wide, left: (width - wide * LANES) / 2 }; }
  draw() {
    const { canvas, pen } = this, ratio = Math.min(2, devicePixelRatio), W = canvas.clientWidth, H = canvas.clientHeight;
    if (canvas.width !== Math.round(W * ratio) || canvas.height !== Math.round(H * ratio)) { canvas.width = Math.round(W * ratio); canvas.height = Math.round(H * ratio); }
    pen.setTransform(ratio, 0, 0, ratio, 0, 0); pen.clearRect(0, 0, W, H);
    const now = this.now(), { wide, left } = this.lanes(), line = H - Math.max(84, H * 0.16), isOn = this.scene === 'play' || this.scene === 'test', beat = isOn ? song.beat(now) : this.count * 1.5, pulse = Math.max(0, 1 - (beat - Math.floor(beat)) * 3);
    // The gong behind the lanes breathes with the beat.
    const size = Math.min(W, H) * (0.36 + pulse * 0.012), circle = (r, color) => { pen.fillStyle = color; pen.beginPath(); pen.arc(W / 2, H * 0.42, r, 0, 7); pen.fill(); };
    pen.globalAlpha = 0.5; circle(size, '#8a5a2a'); circle(size * 0.93, '#b9823a'); circle(size * 0.7, '#a87231'); circle(size * 0.66, '#b9823a'); circle(size * 0.27, '#e0b25a'); pen.globalAlpha = 1;
    for (let lane = 0; lane < LANES; lane++) {
      const x = left + lane * wide;
      pen.fillStyle = `rgba(20, 10, 38, ${lane % 2 ? 0.66 : 0.74})`; pen.fillRect(x, 0, wide, H);
      if (this.flash[lane]) { const glow = pen.createLinearGradient(0, line, 0, line - H * 0.4); glow.addColorStop(0, COLORS[lane]); glow.addColorStop(1, '#0000'); pen.globalAlpha = this.flash[lane] * 0.45; pen.fillStyle = glow; pen.fillRect(x, line - H * 0.4, wide, H * 0.4); pen.globalAlpha = 1; }
      this.shape(lane, x + wide / 2, line, wide * 0.27 * (1 + this.flash[lane] * 0.12), true);
      pen.fillStyle = COLORS[lane]; pen.font = '700 18px ui-rounded, system-ui'; pen.textAlign = 'center'; pen.fillText(NAMES[lane], x + wide / 2, line + wide * 0.27 + 30);
    }
    pen.fillStyle = '#fff6'; pen.fillRect(left, line - 1, wide * LANES, 2);
    if (isOn) for (const note of this.notes) { // the place is a function of the time, never a sum of steps
      const y = line - (note.time - now) / AHEAD * line;
      if (note.isDone || y < -40 || y > H + 40) continue;
      if (note.lane === undefined) { pen.fillStyle = '#ffd27a'; pen.fillRect(left, y - 6, wide * LANES, 12); } else this.shape(note.lane, left + (note.lane + 0.5) * wide, y, wide * 0.27, false);
    }
    for (const it of this.sparks) { const x = left + (it.lane + 0.5) * wide; pen.strokeStyle = COLORS[it.lane]; pen.globalAlpha = 1 - it.age / 0.4; pen.lineWidth = it.isGood ? 6 : 3; pen.beginPath(); pen.arc(x, line, wide * (0.3 + it.age * 1.1), 0, 7); pen.stroke(); pen.globalAlpha = 1; }
    if (isOn && this.last && this.last.age < 0.5) { pen.globalAlpha = 1 - this.last.age * 2; pen.fillStyle = this.last.text === 'miss' ? '#ff8a8a' : '#fff'; pen.font = `800 ${Math.min(40, wide * 0.4)}px ui-rounded, system-ui`; pen.fillText(this.last.text, W / 2, line - 110); if (this.last.side) { pen.font = '600 18px ui-rounded, system-ui'; pen.fillText(this.last.side, W / 2, line - 84); } pen.globalAlpha = 1; }
    this.box.querySelector('.score').textContent = this.scene === 'play' ? `${Math.round(this.judge.score * 100)}   ×${this.judge.combo}` : '';
  }
  /** Each lane has a shape of its own, not only a colour. */
  shape(lane, x, y, r, isHollow) {
    const { pen } = this; pen.beginPath();
    if (lane === 0) pen.arc(x, y, r, 0, 7); else { const corners = [0, 4, 3, 4][lane], turn = [0, Math.PI / 4, -Math.PI / 2, 0][lane], far = [0, 1.15, 1.2, 1.15][lane]; for (let i = 0; i < corners; i++) { const a = turn + i / corners * Math.PI * 2; pen.lineTo(x + Math.cos(a) * r * far, y + Math.sin(a) * r * far); } pen.closePath(); }
    pen.lineJoin = 'round'; pen.strokeStyle = COLORS[lane]; pen.lineWidth = isHollow ? 4 : 6; pen.stroke(); if (!isHollow) { pen.fillStyle = COLORS[lane]; pen.fill(); pen.fillStyle = '#fff8'; pen.beginPath(); pen.arc(x, y, r * 0.3, 0, 7); pen.fill(); }
  }
}
