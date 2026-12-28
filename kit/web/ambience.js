// The place itself: a bed of wind or rain that never seems to repeat, things that happen now and then, and things that stand
// somewhere and sound, such as a fire. For sound.js with mixer.js. No dependencies.

import { heard } from './mixer.js';

/** `bed`: piles of long clips, 5 to 10 seconds. `now`: once in so many seconds, from any side. `room`: a name of ROOMS in mixer.js. */
export const PLACES = {
  forest: { room: 'forest', bed: [{ pile: 'forest', loud: 0.5 }], now: [{ pile: 'bird', every: [3, 9], loud: 0.35 }] },
  night: { room: 'forest', bed: [{ pile: 'crickets', loud: 0.4 }], now: [{ pile: 'owl', every: [12, 30], loud: 0.3 }] },
  cave: { room: 'cave', bed: [{ pile: 'cave', loud: 0.45 }], now: [{ pile: 'drip', every: [1.5, 5], loud: 0.3 }] },
  hut: { room: 'hut', bed: [], now: [{ pile: 'creak', every: [6, 18], loud: 0.2 }] },
  field: { room: 'open', bed: [{ pile: 'wind-bed', loud: 0.45 }], now: [{ pile: 'bird', every: [6, 15], loud: 0.2 }] },
  rain: { room: 'open', bed: [{ pile: 'rain', loud: 0.6 }], now: [{ pile: 'thunder', every: [15, 40], loud: 0.5 }] },
  shore: { room: 'open', bed: [{ pile: 'waves', loud: 0.6 }], now: [] },
};

export class Ambience {
  place = null; beds = []; next = []; spots = [];
  /** `spots`: [{ name, pile, x, z, near, far, loud }]. */
  constructor(sounds, { spots = [], places = PLACES, fade = 1.5, random = Math.random } = {}) { Object.assign(this, { sounds, places, fade, random }); this.spots = spots.map(it => ({ ...it, left: 0 })); }
  /** The old place goes while the new one comes. */
  enter(name) {
    if (name === this.place) return;
    this.place = name; const it = this.places[name];
    this.sounds.quiet('place', this.fade); this.sounds.mixer.enter(it.room);
    this.beds = it.bed.map(bed => ({ ...bed, left: 0 })); this.next = it.now.map(one => ({ ...one, left: this.#soon(one) }));
  }
  #soon({ every: [low, high] }) { return low + this.random() * (high - low); }
  /** In every step. `ears` as in `heard`. */
  update(dt, ears) {
    for (const bed of this.beds) this.#go(bed, dt, { loud: 1 });
    for (const one of this.next) if ((one.left -= dt) <= 0) { one.left = this.#soon(one); this.sounds.play([{ pile: one.pile, loud: one.loud }], { bus: 'place', pan: this.random() * 1.6 - 0.8, dull: 3000 + this.random() * 9000, loud: 0.5 + this.random() * 0.5 }); }
    for (const spot of this.spots) {
      const where = heard(ears, spot, spot);
      if (where.loud <= 0.001 && !spot.into) continue;
      spot.into = this.sounds.mixer.spot(spot.name, { ...where, loud: where.loud * (spot.loud ?? 1) });
      if (spot.into && where.loud > 0.001) this.#go({ pile: spot.pile, loud: 1 }, dt, { into: spot.into, bus: 'spot' }, spot);
    }
  }
  /** The next clip begins while the one before fades, so no loop is heard. */
  #go(part, dt, more, clock = part) {
    if ((clock.left -= dt) > 0 || clock.isWaiting) return;
    clock.isWaiting = true;
    this.sounds.play([{ pile: part.pile, loud: part.loud }], { bus: 'place', fade: this.fade, ...more }).then(([it]) => { clock.isWaiting = false; clock.left = it ? Math.max(0.5, it.seconds - this.fade) : 2; });
  }
}
