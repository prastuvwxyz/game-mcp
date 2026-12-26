// Small things that make a game feel good. All of them take dt, so they are the same at any frame rate.

/** Follows a value smoothly: camera, health bar. `half` is the time to cover half the way. Not `a += (b - a) * 0.1`, which depends on the frame rate. */
export const follow = (now, goal, half, dt) => goal + (now - goal) * 2 ** (-dt / half);

/** A spring that may overshoot: buttons, recoil, a squashed hero. `bounce` 0 none, near 1 a lot. */
export class Spring {
  value = 0; goal = 0; pace = 0; speed = 4; bounce = 0.4;
  constructor(value = 0, { speed = 4, bounce = 0.4 } = {}) { Object.assign(this, { value, goal: value, speed, bounce }); }
  update(dt) {
    const w = this.speed * 2 * Math.PI;
    for (let left = dt; left > 1e-9; left -= 1 / 240) { // short parts, so it can never explode
      const part = Math.min(left, 1 / 240);
      this.pace += (w * w * (this.goal - this.value) - 2 * (1 - this.bounce) * w * this.pace) * part;
      this.value += this.pace * part;
    }
    return this.value;
  }
}

/** Curves from 0 to 1. Out for what appears, in for what leaves. */
export const ease = {
  in: t => t * t * t,
  out: t => 1 - (1 - t) ** 3,
  both: t => (t < 0.5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2),
  back: t => 1 + 2.70158 * (t - 1) ** 3 + 1.70158 * (t - 1) ** 2,
};

/** Shakes the camera. Add 0.2 for a hit, 0.6 for an explosion; the picture moves by the square, so small stays small. Offer a switch to turn it off. */
export class Shake {
  far = 0.5; turn = 0.05; fade = 1.5; trauma = 0; time = 0;
  constructor({ far = 0.5, turn = 0.05, fade = 1.5 } = {}) { Object.assign(this, { far, turn, fade }); }
  add(amount) { this.trauma = Math.min(1, this.trauma + amount); }
  update(dt) {
    this.time += dt;
    this.trauma = Math.max(0, this.trauma - this.fade * dt);
    const s = this.trauma ** 2, wave = (a, b) => (Math.sin(this.time * a) + Math.sin(this.time * b)) / 2;
    return { x: s * this.far * wave(61, 83), y: s * this.far * wave(71, 53), turn: s * this.turn * wave(47, 67) };
  }
}

/** Freezes the game for a few hundredths of a second on a heavy hit. Feed it dt, use what comes back. */
export class HitStop {
  left = 0;
  hit(seconds = 0.06) { this.left = Math.max(this.left, seconds); }
  update(dt) {
    const stopped = Math.min(this.left, dt);
    this.left -= stopped;
    return dt - stopped;
  }
}
