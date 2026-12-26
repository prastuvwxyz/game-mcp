// A large world in square tiles: loads what is near, drops what is far, and stays under a limit. Knows no engine.

/**
 * `load(x, z)` gives the things of a tile, or a promise of them; `free(things, x, z)` takes them away for good (dispose).
 * Distances are in tiles. `far` is larger than `near`, or a player on a border loads and drops the same tile again and again.
 * `weigh(things)` is what a tile costs, `limit` the most all of them may cost together, for example in bytes.
 */
export class World {
  #tiles = new Map();
  #weights = new Map();
  #from = { x: 0, z: 0 };

  constructor({ size = 64, near = 3, far = near + 1, limit = Infinity, atOnce = 1, load, free, weigh = () => 1 }) {
    if (!(far > near)) throw new Error('far must be larger than near');
    Object.assign(this, { size, near, far, limit, atOnce, load, free, weigh });
    /** A tile that is wanted did not fit: lower `near`, make tiles lighter, or raise the limit. */
    this.isFull = false;
    this.weight = 0;
  }

  /** Call it each step. `ahead` is how far the player gets in a second or two, so what lies there is loaded first. */
  update(x, z, ahead = { x: 0, z: 0 }) {
    const from = { x: x / this.size, z: z / this.size }, to = { x: (x + ahead.x) / this.size, z: (z + ahead.z) / this.size };
    const away = (it, at = from) => Math.hypot(it.x + 0.5 - at.x, it.z + 0.5 - at.z);
    this.#from = from;
    for (const it of [...this.#tiles.values()]) if (away(it) > this.far) this.#drop(it);
    const missing = [], reach = Math.ceil(this.near);
    for (let i = Math.floor(from.x) - reach; i <= from.x + reach; i++) {
      for (let j = Math.floor(from.z) - reach; j <= from.z + reach; j++) {
        const it = { x: i, z: j };
        if (away(it) <= this.near && !this.#tiles.has(`${i},${j}`)) missing.push(it);
      }
    }
    // The tile under the player first, then what lies ahead.
    const order = it => (away(it) < 1 ? -1 : away(it, to));
    missing.sort((a, b) => order(a) - order(b));
    this.isFull = false;
    let begun = 0, waiting = 0;
    for (const it of this.#tiles.values()) if (it.state === 'loading') waiting++;
    for (const it of missing) {
      if (begun + waiting >= this.atOnce) break;
      if (!this.#makeRoom(this.#guess(it), away(it))) { this.isFull = true; break; }
      begun++;
      this.#begin(it, this.#guess(it));
    }
  }

  /** Whether the ground at this place is there. Do not let the player walk where it is not. */
  has(x, z) { return this.#tiles.get(`${Math.floor(x / this.size)},${Math.floor(z / this.size)}`)?.state === 'ready'; }

  /** What could not be loaded; it is tried again when the player comes back. */
  get failed() { return [...this.#tiles.values()].filter(it => it.state === 'failed').map(({ x, z, error }) => ({ x, z, error })); }

  get tiles() { return [...this.#tiles.values()].filter(it => it.state === 'ready').map(({ x, z, things }) => ({ x, z, things })); }

  /** Everything away, for another level. */
  clear() { for (const it of [...this.#tiles.values()]) this.#drop(it); }

  /** What this tile cost before, or the heaviest so far. */
  #guess(it) { return this.#weights.get(`${it.x},${it.z}`) ?? Math.max(0, ...[...this.#tiles.values()].map(t => t.weight)); }

  /** Only gives up tiles that are at least one further away: else two tiles would push each other out for ever. */
  #makeRoom(weight, distance) {
    const away = it => Math.hypot(it.x + 0.5 - this.#from.x, it.z + 0.5 - this.#from.z);
    while (this.weight + weight > this.limit) {
      const last = [...this.#tiles.values()].filter(it => it.weight > 0).sort((a, b) => away(b) - away(a))[0];
      if (!last || away(last) < distance + 1) return false;
      this.#drop(last);
    }
    return true;
  }

  #begin({ x, z }, guess) {
    const it = { x, z, state: 'loading', weight: guess, things: null }, key = `${x},${z}`;
    const weighs = weight => { this.weight += weight - it.weight; it.weight = weight; };
    this.#tiles.set(key, it);
    this.weight += guess;
    const arrive = things => {
      if (this.#tiles.get(key) !== it) { this.free(things, x, z); return; } // the player has left again
      Object.assign(it, { things, state: 'ready' });
      weighs(this.weigh(things));
      this.#weights.set(key, it.weight);
      this.#makeRoom(0, 0); // heavier than guessed
    };
    const fail = error => { weighs(0); Object.assign(it, { state: 'failed', error: String(error?.message ?? error) }); };
    try {
      const things = this.load(x, z);
      if (typeof things?.then === 'function') things.then(arrive).catch(fail); else arrive(things);
    } catch (error) { fail(error); }
  }

  #drop(it) {
    this.#tiles.delete(`${it.x},${it.z}`);
    this.weight -= it.weight;
    if (it.state === 'ready') this.free(it.things, it.x, it.z);
  }
}
