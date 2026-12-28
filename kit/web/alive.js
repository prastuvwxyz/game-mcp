/**
 * What makes a HUD feel alive: it comes in, sways with the camera, counts instead of jumping, and lets coins fly to
 * their number. Only looks, no rules. It needs kit/web/hud.js.
 *
 *     const alive = new Alive(hud);
 *     alive.enter();                                           // at the start of a round, and after a film
 *     alive.fly('money', x, y, 6);                             // six coins from a place on the screen
 *     hud.step(dt, alive.step(dt, values, { x: vx, y: vy }));  // how fast the camera moves, -1 to 1
 */
const less = () => document.documentElement.dataset.motion === 'less';

/** A value on a spring: it goes a little too far, and comes back. */
class Spring {
  at = 0; speed = 0;
  constructor(stiff = 130, damped = 13) { this.stiff = stiff; this.damped = damped; }
  step(to, dt) { this.speed += ((to - this.at) * this.stiff - this.speed * this.damped) * dt; return this.at += this.speed * dt; }
}

export class Alive {
  #sway = [new Spring(), new Spring()]; #shown = new Map(); #coins = [];

  constructor(hud) {
    this.hud = hud;
    // Each corner comes from its own side, and what is nearer to the edge sways more.
    this.sides = Object.entries(hud.places).filter(([at]) => at !== 'mc').map(([at, el], i) => ({ el, x: { l: -1, c: 0, r: 1 }[at[1]], y: { t: -1, m: 0, b: 1 }[at[0]], spring: new Spring(150, 15), waits: i * 0.05 }));
    for (const it of this.sides) it.spring.at = 1;
  }

  enter() { this.sides.forEach((it, i) => { it.spring.at = 0; it.spring.speed = 0; it.waits = i * 0.05; }); }

  step(dt, values, { x = 0, y = 0 } = {}) {
    // A long frame would throw a spring off.
    dt = Math.min(dt, 1 / 30);
    const calm = less(), sx = this.#sway[0].step(calm ? 0 : -x * 14, dt), sy = this.#sway[1].step(calm ? 0 : -y * 10, dt);
    for (const it of this.sides) {
      it.waits -= dt; if (it.waits <= 0) it.spring.step(1, dt);
      const away = calm ? 0 : (1 - it.spring.at) * 180, far = 0.6 + 0.4 * Math.abs(it.x);
      // Only inwards: outside are the camera and the round corners of a phone.
      const inside = (by, side) => side < 0 ? Math.max(0, by) : side > 0 ? Math.min(0, by) : by;
      it.el.style.translate = `${(it.x * away + inside(sx * far, it.x)).toFixed(1)}px ${((it.x ? 0 : it.y * away) + inside(sy * far, it.y)).toFixed(1)}px`;
    }
    this.#coins = this.#coins.filter(coin => this.#move(coin, dt));
    return Object.fromEntries(Object.entries(values).map(([id, value]) => [id, this.hud.things.get(id)?.it.form === 'number' && typeof value === 'number' ? this.#count(id, value, dt) : value]));
  }

  /** Counts up in about half a second, however much it is. Down at once: what is spent is gone. */
  #count(id, to, dt) {
    const from = this.#shown.get(id) ?? to, left = to - from, now = left <= 0 || left < 1 || less() ? to : Math.min(to, from + Math.max(1, left * dt * 9));
    this.#shown.set(id, now); return Math.floor(now);
  }

  fly(id, x, y, count = 5) {
    const own = this.hud.things.get(id);
    if (!own || less()) return;
    const from = own.el.querySelector('i') ?? own.el, end = from.getBoundingClientRect(), to = [end.x + end.width / 2, end.y + end.height / 2];
    for (let i = 0; i < Math.min(count, 12); i++) {
      const el = document.body.appendChild(from.cloneNode()), turn = i * 2.4;
      el.className = 'coin'; el.setAttribute('aria-hidden', 'true');
      // First apart, then in a bow to the number.
      this.#coins.push({ el, own, age: -i * 0.045, from: [x, y], by: [x + Math.cos(turn) * 70, y + Math.sin(turn) * 50 - 40], to });
    }
  }

  #move(coin, dt) {
    coin.age += dt / 0.62;
    const t = Math.min(1, Math.max(0, coin.age)), e = t * t * (3 - 2 * t), a = (1 - e) ** 2, b = 2 * e * (1 - e) * 1.6, c = 1 - a - 2 * e * (1 - e), all = a + b + c;
    const [x, y] = [0, 1].map(i => (coin.from[i] * a + coin.by[i] * b + coin.to[i] * c) / all);
    coin.el.style.transform = `translate(${x}px,${y}px) translate(-50%,-50%) scale(${coin.age < 0 ? 0 : 1.15 - 0.45 * e}) rotate(${(1 - e) * 200}deg)`;
    if (t < 1) return true;
    coin.el.remove(); const { el } = coin.own; el.classList.remove('pop'); void el.offsetWidth; el.classList.add('pop');
    return false;
  }
}
