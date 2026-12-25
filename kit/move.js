// Moving through a world of tiles, with the small kindnesses that make a jump feel fair.

/** Moves a box by its speed and stops it at solid tiles. One axis at a time, in parts smaller than a tile, so nothing is fast enough to pass through a wall. */
export function slide(body, dt, solid, tile = 1) {
  const hit = { left: false, right: false, up: false, down: false };
  const parts = Math.max(1, Math.ceil(Math.max(Math.abs(body.vx), Math.abs(body.vy)) * dt / (tile * 0.5)));
  for (let i = 0; i < parts; i++) {
    for (const [at, speed, size, before, after] of [['x', 'vx', 'w', 'left', 'right'], ['y', 'vy', 'h', 'down', 'up']]) {
      if (body[speed] === 0) continue;
      body[at] += body[speed] * dt / parts;
      if (!touches(body, solid, tile)) continue;
      // Back to the edge of the tile it ran into.
      if (body[speed] > 0) {
        body[at] = Math.floor((body[at] + body[size]) / tile - EDGE) * tile - body[size];
        hit[after] = true;
      } else {
        body[at] = Math.ceil(body[at] / tile - EDGE) * tile;
        hit[before] = true;
      }
      body[speed] = 0;
    }
  }
  return hit;
}

const EDGE = 1e-6;
/** Does the box (x, y = its lowest corner, w, h) overlap a solid tile? */
export function touches({ x, y, w, h }, solid, tile = 1) {
  for (let cx = Math.floor(x / tile + EDGE); cx < (x + w) / tile - EDGE; cx++) {
    for (let cy = Math.floor(y / tile + EDGE); cy < (y + h) / tile - EDGE; cy++) if (solid(cx, cy)) return true;
  }
  return false;
}

/**
 * A platform hero. y points up. `input` is { x: -1..1, jump: just pressed, held: still pressed }.
 * Speed and gravity follow from the jump you want: how high, and how long until the top.
 */
export function platformer({ speed = 6, height = 2.5, rise = 0.35, fall = 1.6, late = 0.1, early = 0.1, accelerate = 60 } = {}) {
  const gravity = 2 * height / (rise * rise), leap = gravity * rise;
  return (body, input, dt, solid, tile = 1) => {
    const want = input.x * speed, change = accelerate * dt;
    body.vx += Math.max(-change, Math.min(change, want - body.vx));
    // Early: pressed just before landing still counts. Late: just after the edge still jumps.
    body.early = input.jump ? early : Math.max(0, (body.early ?? 0) - dt);
    body.late = body.ground ? late : Math.max(0, (body.late ?? 0) - dt);
    const jumped = body.early > 0 && body.late > 0; // for the sound and the dust
    if (jumped) {
      body.vy = leap;
      body.early = body.late = 0;
    }
    // Let go early for a small jump; fall faster than you rise.
    const pull = body.vy < 0 ? fall : input.held ? 1 : 2.5;
    const before = body.vy;
    body.vy = Math.max(-30, body.vy - gravity * pull * dt);
    const next = body.vy;
    body.vy = (before + next) / 2; // the same height at any step length
    const hit = slide(body, dt, solid, tile);
    if (!hit.up && !hit.down) body.vy = next;
    body.ground = hit.down;
    return { ...hit, jumped };
  };
}
