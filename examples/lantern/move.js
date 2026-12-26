// Moving through a world of tiles, with the kindnesses that make a jump feel fair.

const EDGE = 1e-6;
/**
 * `solid(x, y)` says what a tile is: false, true, 'oneway' (a floor to jump through from below), or a slope as [left, right], its height
 * at both sides from 0 to 1. Beside its high side goes a solid tile or the next slope.
 */
const isWall = kind => Boolean(kind) && kind !== 'oneway' && !Array.isArray(kind);

/** Does the box (x, y = its lowest corner, w, h) overlap a wall? */
export function touches({ x, y, w, h }, solid, tile = 1) {
  for (let cx = Math.floor(x / tile + EDGE); cx < (x + w) / tile - EDGE; cx++) {
    for (let cy = Math.floor(y / tile + EDGE); cy < (y + h) / tile - EDGE; cy++) if (isWall(solid(cx, cy))) return true;
  }
  return false;
}

/** The slope under the middle of the feet: { floor, top }, or null. */
function slope({ x, y, w }, solid, tile, below = 0) {
  const middle = (x + w / 2) / tile, cx = Math.floor(middle), cy = Math.floor((y - below) / tile + EDGE), kind = solid(cx, cy);
  return Array.isArray(kind) ? { top: (cy + 1) * tile, floor: (cy + kind[0] + (kind[1] - kind[0]) * (middle - cx)) * tile } : null;
}

/** On a slope the feet are lower than the tiles beside it: these are no walls then. */
function blocked(body, solid, tile) {
  const on = slope(body, solid, tile), y = on ? on.top : body.y;
  return touches({ x: body.x, y, w: body.w, h: body.h - (y - body.y) }, solid, tile);
}

/** The one-way floor that the feet pass on their way down from `from`, or null. */
function landing({ x, y, w }, from, solid, tile) {
  const cy = Math.floor(from / tile + EDGE) - 1, top = (cy + 1) * tile;
  if (y >= top) return null;
  for (let cx = Math.floor(x / tile + EDGE); cx < (x + w) / tile - EDGE; cx++) if (solid(cx, cy) === 'oneway') return top;
  return null;
}

/**
 * Moves a box and stops it at walls and floors, in parts smaller than a tile, so nothing passes through.
 * `nudge`: a head that hits a corner by less slips past. `body.drop` > 0 falls through one-way floors.
 */
export function slide(body, dt, solid, tile = 1, nudge = 0) {
  const hit = { left: false, right: false, up: false, down: false };
  const parts = Math.max(1, Math.ceil(Math.max(Math.abs(body.vx), Math.abs(body.vy)) * dt / (tile * 0.45)));
  for (let i = 0; i < parts; i++) {
    if (body.vx !== 0) {
      const was = slope(body, solid, tile);
      body.x += body.vx * dt / parts;
      // Over the top of a slope, onto the tile beside it.
      if (was && body.y < was.top && isWall(solid(Math.floor((body.x + body.w / 2) / tile), Math.floor(body.y / tile + EDGE)))) body.y = was.top;
      if (blocked(body, solid, tile)) stop(body, 'x', 'vx', 'w', hit, 'left', 'right', tile);
    }
    if (body.vy !== 0) {
      const from = body.y;
      body.y += body.vy * dt / parts;
      const floor = body.vy < 0 && !(body.drop > 0) ? landing(body, from, solid, tile) : null;
      if (blocked(body, solid, tile)) {
        if (!(body.vy > 0 && slip(body, solid, tile, nudge))) stop(body, 'y', 'vy', 'h', hit, 'down', 'up', tile);
      } else if (floor !== null) land(body, floor, hit);
    }
    const on = slope(body, solid, tile);
    if (on && body.y < on.floor) { if (body.vy > 0) body.y = on.floor; else land(body, on.floor, hit); }
  }
  return hit;
}
function land(body, y, hit) { Object.assign(body, { y, vy: 0 }); hit.down = true; }
/** Back to the edge of the tile it ran into. */
function stop(body, at, speed, size, hit, before, after, tile) {
  const isForward = body[speed] > 0;
  body[at] = isForward ? Math.floor((body[at] + body[size]) / tile - EDGE) * tile - body[size] : Math.ceil(body[at] / tile - EDGE) * tile;
  hit[isForward ? after : before] = true;
  body[speed] = 0;
}
function slip(body, solid, tile, nudge) {
  for (const x of [Math.ceil(body.x / tile - EDGE) * tile, Math.floor((body.x + body.w) / tile + EDGE) * tile - body.w]) if (Math.abs(x - body.x) <= nudge && !blocked({ ...body, x }, solid, tile)) { body.x = x; return true; }
  return false;
}

/**
 * A platform hero. y points up. `input`: { x: -1..1, y: -1..1, jump, dash: just pressed, held: jump still pressed }.
 * Gravity follows from the jump you want: height, and time to the top. Down and jump falls through a one-way floor.
 * `dash`: { speed, time, wait }, once in the air, without gravity while `body.dashing` > 0.
 */
export function platformer({ speed = 6, height = 2.5, rise = 0.35, fall = 1.6, late = 0.1, early = 0.1, accelerate = 60, nudge = 0.25, through = 0.2, dash = null } = {}) {
  const gravity = 2 * height / rise ** 2, leap = gravity * rise;
  return (body, input, dt, solid, tile = 1) => {
    const less = (...names) => names.forEach(name => { body[name] = Math.max(0, (body[name] ?? 0) - dt); });
    less('drop', 'dashing', 'tired', 'early', 'late');
    if (input.x) body.face = Math.sign(input.x);
    if (body.ground) body.canDash = true;
    const dashed = Boolean(dash && input.dash && body.canDash && body.tired === 0);
    if (dashed) {
      const y = input.y ?? 0, x = input.x || (y ? 0 : body.face ?? 1), far = Math.hypot(x, y);
      Object.assign(body, { dashing: dash.time, tired: dash.time + dash.wait, canDash: false, vx: x / far * dash.speed, vy: y / far * dash.speed });
    }
    if (body.dashing > 0) {
      if (input.jump) body.early = body.dashing + early; // comes right after the dash
      const hit = slide(body, dt, solid, tile, nudge * tile);
      body.ground = hit.down;
      if (body.dashing <= dt) { body.vx = Math.max(-speed, Math.min(speed, body.vx)); body.vy = Math.min(0, body.vy); }
      return { ...hit, jumped: false, dashed };
    }
    const change = accelerate * dt;
    body.vx += Math.max(-change, Math.min(change, input.x * speed - body.vx));
    const lower = { ...body, y: body.y - 0.01 * tile };
    const dropped = input.jump && input.y < 0 && body.ground && !blocked(lower, solid, tile) && landing(lower, body.y, solid, tile) !== null;
    if (dropped) Object.assign(body, { drop: through, ground: false, late: 0 });
    // Early: pressed just before landing counts. Late: so does just after the edge.
    if (input.jump && !dropped) body.early = early;
    if (body.ground) body.late = late;
    const jumped = body.early > 0 && body.late > 0;
    if (jumped) { body.vy = leap; body.early = body.late = 0; }
    // Let go early for a small jump; fall faster than you rise.
    const pull = body.vy < 0 ? fall : input.held ? 1 : 2.5;
    const before = body.vy, stood = body.ground && !jumped, was = slope(body, solid, tile);
    body.vy = Math.max(-30, body.vy - gravity * pull * dt);
    const next = body.vy;
    body.vy = (before + next) / 2; // the same height at any rate
    const hit = slide(body, dt, solid, tile, nudge * tile);
    if (!hit.up && !hit.down) body.vy = next;
    if (stood && !hit.down) { // downhill the feet stay down
      const reach = Math.abs(body.vx) * dt * 1.5 + 0.01 * tile, on = slope(body, solid, tile) ?? slope(body, solid, tile, reach);
      if (on && body.y >= on.floor && body.y - on.floor <= reach) land(body, on.floor, hit);
      else if (was && blocked({ ...body, y: body.y - reach }, solid, tile)) land(body, Math.floor(body.y / tile + EDGE) * tile, hit);
    }
    body.ground = hit.down;
    return { ...hit, jumped, dashed };
  };
}
