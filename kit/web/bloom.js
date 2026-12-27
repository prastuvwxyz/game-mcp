// What makes light look like light, on a 2D canvas, at a price a phone can pay. Lamps and trails are in kit/web/light.js.

const canvas = (w, h) => Object.assign(document.createElement('canvas'), { width: Math.max(1, Math.ceil(w)), height: Math.max(1, Math.ceil(h)) });

/** A round glow, made once for each colour and then only drawn larger and smaller: a new gradient in every frame costs far more. */
const made = new Map();
export function glow(g, x, y, wide, high, colour, alpha) {
  if (alpha < 0.01) return;
  const key = colour.join();
  if (!made.has(key)) {
    const c = canvas(128, 128), p = c.getContext('2d'), r = p.createRadialGradient(64, 64, 0, 64, 64, 64);
    for (let i = 0; i <= 8; i++) r.addColorStop(i / 8, `rgba(${key},${(1 - i / 8) ** 2.2})`);
    p.fillStyle = r; p.fillRect(0, 0, 128, 128); made.set(key, c);
  }
  g.save(); g.globalCompositeOperation = 'lighter'; g.globalAlpha = Math.min(1, alpha); g.drawImage(made.get(key), x - wide, y - high, wide * 2, high * 2); g.restore();
}

/**
 * Bright things shine over their edge. `paint(g)` draws them once more, in the same places, on black at a quarter of the size, with the
 * dark figures too, so that they hold the light back. Times itself: what is bright stays, grey cloth goes black, or it would shine too.
 * That is made smaller twice, and all three are laid over the picture.
 */
export class Bloom {
  #levels = [];
  constructor(power = 1) { this.power = power; }
  draw(g, wide, high, paint) {
    const [w, h] = [Math.ceil(wide / 4), Math.ceil(high / 4)];
    if (this.#levels[0]?.width !== w || this.#levels[0]?.height !== h) this.#levels = [1, 2, 4].map(n => canvas(w / n, h / n));
    const p = this.#levels[0].getContext('2d');
    p.setTransform(1, 0, 0, 1, 0, 0); p.globalCompositeOperation = 'source-over'; p.globalAlpha = 1; p.fillStyle = '#000'; p.fillRect(0, 0, w, h); p.setTransform(w / wide, 0, 0, h / high, 0, 0);
    paint(p);
    p.setTransform(1, 0, 0, 1, 0, 0); p.globalAlpha = 1; p.globalCompositeOperation = 'multiply'; p.drawImage(p.canvas, 0, 0);
    for (let i = 1; i < 3; i++) { const q = this.#levels[i].getContext('2d'); q.globalCompositeOperation = 'copy'; q.imageSmoothingQuality = 'high'; q.drawImage(this.#levels[i - 1], 0, 0, q.canvas.width, q.canvas.height); }
    g.save(); g.globalCompositeOperation = 'lighter'; g.imageSmoothingQuality = 'high';
    this.#levels.forEach((c, i) => { g.globalAlpha = Math.min(1, [0.34, 0.36, 0.42][i] * this.power); g.drawImage(c, 0, 0, wide, high); });
    g.restore();
  }
}

/**
 * Keeps a game smooth on a weak phone: give it the time of every frame, and draw as many pixels as `scale` says. It goes down when a
 * second was slow, and up again only after ten good ones, so that the picture does not jump to and fro.
 */
export class Quality {
  #steps; #at = 0; #sum = 0; #count = 0; #good = 0;
  constructor(steps = [2, 1.5, 1.1, 0.8]) { const most = globalThis.devicePixelRatio ?? 1; this.#steps = [Math.min(steps[0], most), ...steps.slice(1).filter(n => n < most)]; }
  get scale() { return this.#steps[this.#at]; }
  /** True when `scale` is another one now: make the canvas anew. Pauses are not counted. */
  frame(dt) {
    if (dt <= 0 || dt > 0.25) return false;
    this.#sum += dt; this.#count++;
    if (this.#sum < 1) return false;
    const mean = this.#sum / this.#count, old = this.#at;
    this.#sum = this.#count = 0;
    if (mean > 0.021) { this.#good = 0; this.#at = Math.min(this.#steps.length - 1, this.#at + 1); } else if (++this.#good >= 10) { this.#good = 0; this.#at = Math.max(0, this.#at - 1); }
    return old !== this.#at;
  }
}
