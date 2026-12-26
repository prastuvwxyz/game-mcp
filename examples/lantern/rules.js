// The rules: a keeper runs, jumps and dashes to the door, and finds fireflies on the way. No drawing, and only whole steps.
// y points up, one tile is 1.

import { platformer } from './move.js';
import { readMap } from './map.js';
import { LEVEL } from './level.js';

export const STEP = 1 / 60;
const SHAPES = { up: [0, 1], down: [1, 0], up1: [0, 0.5], up2: [0.5, 1], down1: [1, 0.5], down2: [0.5, 0], earth: true, plank: 'oneway' };
const map = readMap(LEVEL, {
  '.': {}, '#': { tile: 'earth' }, '/': { tile: 'up' }, '\\': { tile: 'down' }, 1: { tile: 'up1' }, 2: { tile: 'up2' }, 3: { tile: 'down1' }, 4: { tile: 'down2' }, '-': { tile: 'plank' },
  '^': { object: 'thorns' }, o: { object: 'firefly' }, C: { object: 'fire' }, D: { object: 'door' }, '@': { object: 'hero' },
}, 'air');
const placed = name => map.find(name).map(({ x, y }) => ({ x, y: map.height - 1 - y }));

export const world = { width: map.width, height: map.height, shapes: SHAPES, tile: (x, y) => map.tile(x, map.height - 1 - y), thorns: placed('thorns'), fires: placed('fire'), door: placed('door')[0] };
/** Beside the level is a wall, above it is air, below it nothing. */
export const solid = (x, y) => (x < 0 || x >= map.width ? true : SHAPES[world.tile(x, y)] ?? false);
export const DASH = { speed: 19, time: 0.15, wait: 0.15 };
const walk = platformer({ speed: 7, height: 3.3, rise: 0.38, accelerate: 75, dash: DASH });

/** A new game. Plain data, so it can be copied, saved and searched. */
export function start() {
  const [hero] = placed('hero');
  return {
    scene: 'play', steps: 0, falls: 0, gone: 0, fire: { ...hero }, found: placed('firefly').map(() => false),
    hero: { x: hero.x + 0.2, y: hero.y, w: 0.6, h: 1.3, vx: 0, vy: 0, face: 1 },
  };
}
export const flies = placed('firefly');

/** One step of 1/60 s. `input` as in `platformer`. Returns what happened, for sound and dust. */
export function step(game, input) {
  const { hero } = game, told = { jumped: false, dashed: false, landed: 0, found: null, fell: false, lit: false, won: false };
  if (game.scene !== 'play') return told;
  game.steps++;
  if (game.gone > 0) { // back at the last fire in half a second
    if (--game.gone === 0) game.hero = { x: game.fire.x + 0.2, y: game.fire.y, w: 0.6, h: 1.3, vx: 0, vy: 0, face: 1 };
    return told;
  }
  const wasIn = hero.ground, speed = hero.vy;
  Object.assign(told, walk(hero, input, STEP, solid));
  if (hero.ground && !wasIn) told.landed = -speed;
  const near = ({ x, y }, far) => Math.hypot(x + 0.5 - hero.x - hero.w / 2, y + 0.5 - hero.y - hero.h / 2) < far;
  flies.forEach((fly, i) => { if (!game.found[i] && near(fly, 0.95)) { game.found[i] = true; told.found = i; } });
  for (const fire of world.fires) if (near(fire, 1.2) && fire.x > game.fire.x) { game.fire = { ...fire }; told.lit = true; }
  // Thorns are smaller than they look: a scratch that touches nothing feels unfair.
  const isHurt = world.thorns.some(({ x, y }) => hero.x < x + 0.8 && hero.x + hero.w > x + 0.2 && hero.y < y + 0.45 && hero.y + hero.h > y);
  if (isHurt || hero.y < -3) { game.gone = 30; game.falls++; told.fell = true; }
  if (near(world.door, 0.7)) { game.scene = 'won'; told.won = true; }
  return told;
}
