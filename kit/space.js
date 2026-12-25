// Who is near? Without this, everyone checks everyone, and twice the enemies cost four times as much.

/** Things with x and y, sorted into squares. Make the square about as large as the usual question. */
export class Space {
  #cells = new Map();
  constructor(size = 2) { this.size = size; }
  #cell(n) { return Math.floor(n / this.size); }

  /** Forget everything and sort these in: simplest, and quick enough to do every step. */
  fill(things) {
    this.#cells.clear();
    for (const thing of things) {
      const key = `${this.#cell(thing.x)},${this.#cell(thing.y)}`, cell = this.#cells.get(key);
      if (cell) cell.push(thing); else this.#cells.set(key, [thing]);
    }
  }

  /** Everything within `range` of a point. */
  near(x, y, range) {
    const found = [];
    for (let cx = this.#cell(x - range); cx <= this.#cell(x + range); cx++) {
      for (let cy = this.#cell(y - range); cy <= this.#cell(y + range); cy++) {
        for (const thing of this.#cells.get(`${cx},${cy}`) ?? []) {
          if ((thing.x - x) ** 2 + (thing.y - y) ** 2 <= range * range) found.push(thing);
        }
      }
    }
    return found;
  }
}

/** Reuses objects instead of making new ones, so memory does not grow and nothing stutters. */
export class Pool {
  #free = [];
  constructor(make, reset = () => {}) { Object.assign(this, { make, reset, live: new Set() }); }
  take(...args) {
    const it = this.#free.pop() ?? this.make();
    this.reset(it, ...args);
    this.live.add(it);
    return it;
  }
  give(it) { if (this.live.delete(it)) this.#free.push(it); }
}
