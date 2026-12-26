// Enemies: what to do (a state machine, or choosing by score) and how to move (steering).
// Places are { x, y } on the map. In 3D pass the ground: { x: it.x, y: it.z }.

/**
 * States with `enter`, `update` and `next`. `next` returns the name of another state, or nothing to stay.
 *   const brain = machine({ patrol: { next: me => me.sees && 'chase' }, chase: { update: (me, dt) => {}, next: ... } }, 'patrol');
 *   brain.update(me, 1 / 60);
 */
export function machine(states, first) {
  let name = first, time = 0, entered = false;
  return {
    get state() { return name; },
    /** Seconds in this state. */
    get time() { return time; },
    update(me, dt) {
      if (!entered) { states[name].enter?.(me); entered = true; }
      const next = states[name].next?.(me, time);
      if (next && next !== name) {
        if (!states[next]) throw new Error(`no state ${next}`);
        states[name].exit?.(me);
        [name, time] = [next, 0];
        states[name].enter?.(me);
      }
      states[name].update?.(me, dt, time);
      time += dt;
    },
  };
}

/** Picks the action with the highest score from 0 to 1; 0 means impossible. Staying gets a small bonus, or an enemy dithers between two. */
export function choose(actions, me, current = null, stay = 0.1) {
  let best = null, top = 0;
  for (const action of actions) {
    const own = action.score(me), score = own + (action === current ? stay : 0);
    if (own > 0 && score > top) [best, top] = [action, score];
  }
  return best;
}

/**
 * Can `me` see `it`: near enough, in front, and with nothing between? `me.angle` in radians, `field` the whole angle.
 * @param {{ x: number, y: number, angle: number }} me
 * @param {{ x: number, y: number }} it
 * @param {{ range?: number, field?: number, blocked?: (me: any, it: any) => boolean }} [how]
 */
export function sees(me, it, { range = 10, field = Math.PI / 2, blocked = () => false } = {}) {
  const dx = it.x - me.x, dy = it.y - me.y;
  if (Math.hypot(dx, dy) > range) return false;
  const off = Math.atan2(dy, dx) - me.angle;
  return Math.abs(Math.atan2(Math.sin(off), Math.cos(off))) <= field / 2 && !blocked(me, it);
}

/** The speed to have when going to a place and stopping there without overshooting. */
export function arrive(me, goal, speed, slow = 2) {
  const dx = goal.x - me.x, dy = goal.y - me.y, far = Math.hypot(dx, dy);
  if (far < 1e-6) return { x: 0, y: 0 };
  const now = speed * Math.min(1, far / slow);
  return { x: dx / far * now, y: dy / far * now };
}

/** Pushes apart what stands closer than `room`, so a crowd does not become one pile. Pass only neighbours (see space.js). */
export function separate(me, others, room = 1, speed = 1) {
  let x = 0, y = 0;
  for (const other of others) {
    if (other === me) continue;
    const dx = me.x - other.x, dy = me.y - other.y, far = Math.hypot(dx, dy);
    if (far >= room) continue;
    // Two at the very same place: the order of their ids decides, not chance.
    const [nx, ny] = far > 1e-6 ? [dx / far, dy / far] : [(me.id ?? 0) < (other.id ?? 0) ? -1 : 1, 0];
    x += nx * (1 - far / room);
    y += ny * (1 - far / room);
  }
  return { x: x * speed, y: y * speed };
}

/** Where to aim so a shot at `speed` meets a target that keeps moving, or null when it cannot. */
export function lead(me, target, speed) {
  const dx = target.x - me.x, dy = target.y - me.y, { vx, vy } = target;
  const a = vx * vx + vy * vy - speed * speed, b = 2 * (dx * vx + dy * vy), c = dx * dx + dy * dy;
  if (c === 0) return { x: target.x, y: target.y, time: 0 };
  let time;
  if (Math.abs(a) < 1e-9) time = Math.abs(b) < 1e-9 ? -1 : -c / b;
  else {
    const root = b * b - 4 * a * c;
    if (root < 0) return null;
    const both = [(-b - Math.sqrt(root)) / (2 * a), (-b + Math.sqrt(root)) / (2 * a)].filter(t => t > 0);
    time = both.length ? Math.min(...both) : -1;
  }
  return time > 0 ? { x: target.x + vx * time, y: target.y + vy * time, time } : null;
}
