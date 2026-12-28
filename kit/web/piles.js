// Which recording comes next: drawn from piles, so that a sound hardly comes twice. For sound.js. No dependencies.

/** Every clip once before any comes back, and never the same twice in a row. */
export class Pile {
  left = [];
  constructor(count, random = Math.random) { Object.assign(this, { count, random }); }
  draw() {
    if (!this.left.length) {
      this.left = Array.from({ length: this.count }, (_, i) => i);
      for (let i = this.count - 1; i > 0; i--) { const j = Math.floor(this.random() * (i + 1)); [this.left[i], this.left[j]] = [this.left[j], this.left[i]]; }
      if (this.count > 1 && this.left.at(-1) === this.last) this.left.unshift(this.left.pop());
    }
    return this.last = this.left.pop();
  }
}

/**
 * Which clips one event plays. `parts`: [{ pile, loud = 1, size = 1, late = 0, chance = 1 }]; `piles`: name to Pile.
 * `force` 0 to 1: a touch is softer and duller, and leaves out what needs strength (`from: 0.6`).
 * Returns [{ pile, clip, loud, rate, late }], plain data for a test.
 */
export function choose(parts, piles, { force = 0.8, random = Math.random } = {}) {
  const between = (low, high) => low + random() * (high - low);
  return parts.filter(it => force >= (it.from ?? 0) && random() < (it.chance ?? 1) && piles[it.pile]).map(it => ({
    pile: it.pile, clip: piles[it.pile].draw(), late: (it.late ?? 0) + (it.late ? between(0, 0.012) : 0),
    loud: (it.loud ?? 1) * (0.35 + 0.65 * force) * between(0.75, 1), rate: between(0.93, 1.07) / (it.size ?? 1) * (0.94 + 0.08 * force),
  }));
}
