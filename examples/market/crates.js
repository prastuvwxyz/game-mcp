import { crate } from './pictures.js';
import { LEVELS, Room } from './crates-rules.js';

const KEYS = { ArrowLeft: 'left', KeyA: 'left', ArrowRight: 'right', KeyD: 'right', ArrowUp: 'up', KeyW: 'up', ArrowDown: 'down', KeyS: 'down' }, TURNS = { left: 90, right: -90, up: 180, down: 0 };

export class Crates {
  constructor(box) {
    this.box = box;
    box.innerHTML = '<div class="crates"><div class="top"></div><svg></svg><div class="tools"><button class="pill" data-key="KeyZ">Undo <span class="key">Z</span></button><button class="pill" data-key="KeyR">Restart <span class="key">R</span></button><button class="pill" data-key="KeyH">Hint <span class="key">H</span></button><button class="pill go" data-key="Enter" hidden>Next room</button></div></div>';
    this.svg = box.querySelector('svg');
    box.querySelector('.tools').addEventListener('click', event => { const button = event.target.closest('button'); if (button) { this.key(button.dataset.key); button.blur(); } });
    let from = null;
    this.svg.addEventListener('pointerdown', event => { from = [event.clientX, event.clientY]; });
    this.svg.addEventListener('pointermove', event => { // each 34 px of a swipe is a step
      if (!from) return;
      const dx = event.clientX - from[0], dy = event.clientY - from[1];
      if (Math.max(Math.abs(dx), Math.abs(dy)) < 34) return;
      from = [event.clientX, event.clientY]; this.walk(Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? 'right' : 'left') : dy > 0 ? 'down' : 'up');
    });
    for (const end of ['pointerup', 'pointercancel', 'pointerleave']) this.svg.addEventListener(end, () => { from = null; });
    this.open(0);
  }
  get scene() { return this.room.isDone(this.now) ? (this.level === LEVELS.length - 1 ? 'won' : 'done') : 'play'; }
  get state() { return { level: this.level + 1, moves: this.past.length, best: this.best, crates: this.now.crates.filter(([x, y]) => this.room.marks.some(it => it[0] === x && it[1] === y)).length, me: this.now.me, isLost: this.room.isLost(this.now) }; }

  open(level) {
    this.level = level; this.room = new Room(LEVELS[level]); this.now = this.room.start; this.past = []; this.turn = 'down'; this.told = '';
    this.best = this.room.solve().way.length;
    const { width, height, marks } = this.room, cells = [];
    for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
      const at = `x="${x * 40}" y="${y * 40}"`;
      if (this.room.isWall(x, y)) cells.push(`<rect ${at} width="40" height="40" fill="#0f2028"/><rect x="${x * 40 + 1}" y="${y * 40 + 1}" width="38" height="${this.room.isWall(x, y + 1) ? 39 : 27}" rx="3" fill="#3c6673"/><path d="M${x * 40 + 4} ${y * 40 + 13}h32M${x * 40 + (y % 2 ? 14 : 25)} ${y * 40 + 2}v11" stroke="#2c4f5b" stroke-width="2"/>`);
      else cells.push(`<rect ${at} width="40" height="40" fill="${(x + y) % 2 ? '#d9c39a' : '#d1b98d'}"/><path d="M${x * 40} ${y * 40 + 39.5}h40" stroke="#bfa478"/>`);
    }
    for (const [x, y] of marks) cells.push(`<circle cx="${x * 40 + 20}" cy="${y * 40 + 20}" r="12" fill="none" stroke="#d8413c" stroke-width="4" stroke-dasharray="9 5"/>`);
    this.svg.setAttribute('viewBox', `-6 -6 ${width * 40 + 12} ${height * 40 + 12}`);
    this.svg.innerHTML = `${cells.join('')}${this.now.crates.map(() => `<g class="moves crate">${crate}</g>`).join('')}<g class="moves"><g class="me"><ellipse cx="0" cy="3" rx="14" ry="13" fill="#0003"/><path d="M-11 3q0-9 11-9t11 9v5q0 5-11 5t-11-5z" fill="#d8413c"/><circle r="12.5" fill="#f0c66a"/><circle r="8" fill="none" stroke="#c9973f" stroke-width="1.5"/><circle r="3" fill="#c9973f"/><path d="M-4 12.5q4 4 8 0" fill="none" stroke="#7c4a2b" stroke-width="3" stroke-linecap="round"/></g></g>`;
    [this.crates, this.me] = [[...this.svg.querySelectorAll('.crate')], this.svg.querySelector('.me')];
    this.show();
  }
  walk(way) {
    if (this.scene !== 'play') return;
    this.turn = way; this.told = '';
    const next = this.room.step(this.now, way);
    if (next) { this.past.push(this.now); this.now = next; }
    this.show();
  }
  key(code) {
    if (KEYS[code]) return this.walk(KEYS[code]);
    if (code === 'KeyZ' && this.past.length && this.scene === 'play') { this.now = this.past.pop(); this.told = ''; }
    if (code === 'KeyR') { this.now = this.room.start; this.past = []; this.told = ''; }
    if (code === 'KeyH' && this.scene === 'play') { const { way } = this.room.solve(this.now); this.told = way ? `Go ${way[0]}. ${way.length} steps to go.` : 'No way from here. Undo.'; }
    if (code === 'Enter' && this.scene === 'done') return this.open(this.level + 1);
    if (code === 'Enter' && this.scene === 'won') return this.open(0);
    this.show();
  }
  show() {
    const { scene, state } = this;
    this.now.crates.forEach(([x, y], i) => { this.crates[i].setAttribute('style', `transform: translate(${x * 40}px, ${y * 40}px)`); this.crates[i].classList.toggle('glow', this.room.marks.some(it => it[0] === x && it[1] === y)); });
    this.me.parentNode.setAttribute('style', `transform: translate(${this.now.me[0] * 40 + 20}px, ${this.now.me[1] * 40 + 20}px)`); this.me.setAttribute('transform', `rotate(${TURNS[this.turn]})`);
    this.box.querySelector('.top').textContent = this.told || (scene === 'play' ? (state.isLost ? 'That crate is stuck in the corner. Undo.' : `Room ${state.level} of ${LEVELS.length}   ·   ${state.moves} ${state.moves === 1 ? 'step' : 'steps'}`) : `${state.moves === this.best ? 'The shortest way there is' : `Done in ${state.moves} steps. ${this.best} is the shortest`}${scene === 'won' ? '. The warehouse is tidy!' : ''}`);
    const next = this.box.querySelector('.go'); next.hidden = scene === 'play'; next.textContent = scene === 'won' ? 'From the start' : 'Next room';
  }
}
