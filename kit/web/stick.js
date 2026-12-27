/**
 * A stick for a thumb: it begins where the thumb lands, so nobody has to look for it. For the half of the screen that
 * has no buttons. It needs kit/web/hud.css.
 *
 *     const stick = new Stick(document.body, { side: 'left' });     // 'right' for left-handed players
 *     // in every step: x and y from -1 to 1, down is positive; { x: 0, y: 0 } when no finger is there
 *     hero.move(stick.x, stick.y);
 */
export class Stick {
  x = 0; y = 0; #finger = null; #end = new AbortController();

  /** `reach`: so many pixels to the edge. `dead`: a share in the middle that says nothing, as a thumb never lies still. */
  constructor(into, { side = 'left', reach = 56, dead = 0.15 } = {}) {
    this.reach = reach; this.dead = dead;
    this.area = into.appendChild(document.createElement('div'));
    this.area.className = `stick ${side}`; this.area.setAttribute('aria-hidden', 'true'); this.area.dataset.control = '';
    this.ring = this.area.appendChild(document.createElement('div')); this.knob = this.ring.appendChild(document.createElement('div'));
    this.area.onpointerdown = e => {
      if (this.#finger !== null) return;
      this.#finger = e.pointerId; this.area.setPointerCapture?.(e.pointerId); this.from = [e.clientX, e.clientY];
      this.ring.style.transform = `translate(${e.offsetX}px,${e.offsetY}px) translate(-50%,-50%)`; this.area.dataset.down = '';
    };
    this.area.onpointermove = e => { if (e.pointerId === this.#finger) this.#to(e.clientX - this.from[0], e.clientY - this.from[1]); };
    this.area.onpointerup = this.area.onpointercancel = e => { if (e.pointerId === this.#finger) this.let(); };
    addEventListener('blur', () => this.let(), { signal: this.#end.signal });
  }

  /** Away with it, for good. */
  remove() { this.#end.abort(); this.let(); this.area.remove(); }

  #to(dx, dy) {
    const far = Math.hypot(dx, dy), share = Math.min(1, far / this.reach), felt = Math.max(0, (share - this.dead) / (1 - this.dead));
    [this.x, this.y] = far ? [dx / far * felt, dy / far * felt] : [0, 0];
    this.knob.style.transform = far ? `translate(${dx / far * share * this.reach}px,${dy / far * share * this.reach}px)` : '';
  }

  let() { this.#finger = null; this.#to(0, 0); delete this.area.dataset.down; }
}
