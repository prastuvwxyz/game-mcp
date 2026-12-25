// The rules: no browser, no three.js, and no Math.random, so a seed replays exactly.

export const STEP = 1 / 60;
export const HALF = 10; // the arena reaches from -HALF to HALF on x and z

const HERO = { speed: 6, reach: 5, cooldown: 0.4, hp: 5 };
const ENEMY = { speed: 2, touch: 0.8, every: 1.2, fastest: 0.25 };
const BOLT = { speed: 14, touch: 0.6, life: 1 };

export function makeRng(seed) { // mulberry32
  let s = seed | 0;
  return () => {
    s = (s + 0x6d2b79f5) | 0;
    let t = Math.imul(s ^ (s >>> 15), s | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function newState() {
  return { time: 0, score: 0, hero: { x: 0, z: 0, hp: HERO.hp, cooldown: 0 }, enemies: [], bolts: [], spawnIn: 0.5 };
}

const clamp = v => Math.max(-HALF, Math.min(HALF, v));
const gap = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);

/** One fixed step. `move` is { x, z }, each -1, 0 or 1. */
export function update(state, move, rng) {
  const { hero } = state;
  state.time += STEP;

  const length = Math.hypot(move.x, move.z) || 1;
  hero.x = clamp(hero.x + (move.x / length) * HERO.speed * STEP);
  hero.z = clamp(hero.z + (move.z / length) * HERO.speed * STEP);

  state.spawnIn -= STEP;
  if (state.spawnIn <= 0) {
    state.spawnIn = Math.max(ENEMY.fastest, ENEMY.every - state.time * 0.03); // the wave thickens
    const along = rng() * 2 * HALF - HALF;
    const side = rng() < 0.5 ? -HALF : HALF;
    state.enemies.push(rng() < 0.5 ? { x: side, z: along } : { x: along, z: side });
  }

  for (const enemy of state.enemies) {
    const distance = gap(hero, enemy) || 1;
    enemy.x += ((hero.x - enemy.x) / distance) * ENEMY.speed * STEP;
    enemy.z += ((hero.z - enemy.z) / distance) * ENEMY.speed * STEP;
  }

  hero.cooldown = Math.max(0, hero.cooldown - STEP);
  const target = state.enemies.filter(e => gap(hero, e) <= HERO.reach).sort((a, b) => gap(hero, a) - gap(hero, b))[0];
  if (target && hero.cooldown === 0) {
    const distance = gap(hero, target) || 1;
    hero.cooldown = HERO.cooldown;
    state.bolts.push({ x: hero.x, z: hero.z, dx: (target.x - hero.x) / distance, dz: (target.z - hero.z) / distance, life: BOLT.life });
  }

  for (const bolt of state.bolts) {
    bolt.x += bolt.dx * BOLT.speed * STEP;
    bolt.z += bolt.dz * BOLT.speed * STEP;
    bolt.life -= STEP;
    const hit = state.enemies.findIndex(e => gap(bolt, e) <= BOLT.touch);
    if (hit >= 0) { state.enemies.splice(hit, 1); bolt.life = 0; state.score += 1; }
  }
  state.bolts = state.bolts.filter(b => b.life > 0);

  const before = state.enemies.length;
  state.enemies = state.enemies.filter(e => gap(hero, e) > ENEMY.touch);
  hero.hp = Math.max(0, hero.hp - (before - state.enemies.length));
}
