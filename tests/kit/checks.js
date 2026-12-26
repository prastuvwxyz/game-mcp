// Runs in the browser, from tests/kit.rs. window.failures lists what does not hold.
import { findPath, straighten, clear, flowField } from './path.js';
import { machine, choose, sees, arrive, separate, lead } from './ai.js';
import { Space, Pool } from './space.js';
import { World } from './world.js';
import { lod, simpler } from './lod.js';
import { slide, platformer, touches } from './move.js';
import { follow, Spring, ease, Shake, HitStop } from './feel.js';
import { random, loot, fairChance, hills, dungeon } from './make.js';
import { readMap, readTiled, edges, pieces, source, joined, quarters, CASES } from './map.js';
import { loadTerrain } from './terrain.js';
import { solve } from './solve.js';
import { stat, damage, needed, gain, Effects, advance, saves } from './rpg.js';
import { Fighter, exchange, LEVELS } from './fight.js';
import { sideOf, reaches, sweeps, aim as aimAt, Turns, Bar, Numbers } from './melee.js';
import { advantage, endless, mistakes } from './combo.js';
import { story, moves as fightMoves, starts as fightStarts } from './story.js';
import { economy } from './economy.js';
import * as THREE from './three.module.js';
import { EffectSheet, Trail } from './effects.js';
import { paper, direction } from './paper.js';
import { Predict, Others, changed, limit } from './net.js';

const failures = [];
let checks = 0;
const same = (what, got, want) => { checks++; if (JSON.stringify(got) !== JSON.stringify(want)) failures.push(`${what}: got ${JSON.stringify(got)}, want ${JSON.stringify(want)}`); };
const near = (what, got, want, by = 1e-6) => { checks++; if (!(Math.abs(got - want) <= by)) failures.push(`${what}: got ${got}, want ${want}`); };
const map = (...rows) => (x, y) => rows[y]?.[x] === '.';
const length = path => path.slice(1).reduce((sum, p, i) => sum + Math.hypot(p.x - path[i].x, p.y - path[i].y), 0);

// terrain: made by the tool just before, see tests/all/kit.rs
{
  const land = await loadTerrain('./island');
  // The reader against the drawn mesh: the middle of every 50th triangle of a tile.
  const file = await (await fetch('./island/-1_0.glb')).arrayBuffer(), view = new DataView(file), long = view.getUint32(12, true);
  const json = JSON.parse(new TextDecoder().decode(new Uint8Array(file, 20, long))), { attributes, indices } = json.meshes[0].primitives[0];
  const start = i => 28 + long + json.bufferViews[json.accessors[i].bufferView].byteOffset;
  let worst = 0;
  for (let t = 0; t < 2048; t += 50) {
    const middle = [0, 0, 0];
    for (let k = 0; k < 3; k++) { const i = view.getUint16(start(indices) + (t * 3 + k) * 2, true); for (let n = 0; n < 3; n++) middle[n] += view.getFloat32(start(attributes.POSITION) + (i * 3 + n) * 4, true) / 3; }
    worst = Math.max(worst, Math.abs(land.height(middle[0] - land.tile, middle[2]) - middle[1]));
  }
  near('terrain: stands on the drawn triangle', worst, 0, 1e-3);
  for (const flat of land.flats) near(`terrain: the height of ${flat.name}`, land.height(flat.at[0], flat.at[2]), flat.at[1], 1e-3);
  same('terrain: a path is a path', land.at(-10, 45).kind, 'path');
  same('terrain: nothing beside it', [land.at(500, 0), land.name(9, 0), land.name(-2, 1)], [null, null, '-2_1']);
  same('terrain: nobody stands in the sea', [land.free(-126, -126), land.free(-10, 45)], [false, true]);
  const places = () => land.scatter({ count: 40, apart: 6, random: random(3) });
  const trees = places();
  same('terrain: scatters all, always the same', [trees.length, trees], [40, places()]);
  same('terrain: only on grass and apart', [trees.every(p => land.at(p.x, p.z).kind === 'grass'), trees.every((p, i) => trees.every((q, j) => i === j || Math.hypot(p.x - q.x, p.z - q.z) >= 6))], [true, true]);
}

// path
const wall = map('.....', '.###.', '...#.', '.#.#.', '...#.');
const way = findPath(wall, { x: 2, y: 2 }, { x: 4, y: 4 });
same('ends', [way[0], way.at(-1)], [{ x: 2, y: 2 }, { x: 4, y: 4 }]);
same('only free cells', way.every(p => wall(p.x, p.y)), true);
same('no way', findPath(map('.#.'), { x: 0, y: 0 }, { x: 2, y: 0 }), null);
same('not through a corner', findPath(map('.#', '#.'), { x: 0, y: 0 }, { x: 1, y: 1 }), null);
same('already there', findPath(map('.'), { x: 0, y: 0 }, { x: 0, y: 0 }), [{ x: 0, y: 0 }]);
const open = (x, y) => x >= 0 && y >= 0 && x < 9 && y < 9;
same('straight line', straighten(open, findPath(open, { x: 0, y: 0 }, { x: 8, y: 3 })), [{ x: 0, y: 0 }, { x: 8, y: 3 }]);
same('sees over a corner', clear(map('.#', '#.'), { x: 0, y: 0 }, { x: 1, y: 1 }), false);
for (let seed = 1; seed <= 60; seed++) {
  // A* against the flow field, which searches everything: the same length on random maps.
  const rng = random(seed), blocked = new Set(Array.from({ length: 50 }, () => `${rng.whole(0, 11)},${rng.whole(0, 11)}`));
  const free = (x, y) => x >= 0 && y >= 0 && x < 12 && y < 12 && !blocked.has(`${x},${y}`);
  const a = { x: 0, y: 0 }, b = { x: 11, y: 11 };
  if (!free(a.x, a.y) || !free(b.x, b.y)) continue;
  const path = findPath(free, a, b), next = flowField(free, b), walked = [a];
  while (next(walked.at(-1).x, walked.at(-1).y)) walked.push(next(walked.at(-1).x, walked.at(-1).y));
  same(`way exists ${seed}`, path !== null, walked.length > 1);
  if (!path) continue;
  near(`shortest ${seed}`, length(path), length(walked), 1e-6);
  const short = straighten(free, path);
  same(`straight is not longer ${seed}`, length(short) <= length(path) + 1e-9, true);
  same(`straight stays free ${seed}`, short.slice(1).every((p, i) => clear(free, short[i], p)), true);
}

// fight: every number of the data, measured by playing it
const duel = (a = {}, b = {}) => [new Fighter({ id: 'a', moves: fightMoves, starts: fightStarts, ...a }), new Fighter({ id: 'b', moves: fightMoves, starts: fightStarts, ...b })];
const beat = (pair, touch = 'front') => { for (const f of pair) f.step(); return exchange(pair, (from, to) => (from.id === 'a' || touch === 'both') && (touch === 'both' ? 'front' : touch)); };
const until = (pair, holds, touch, most = 400) => { let n = 0; while (!holds() && n < most) { beat(pair, touch); n++; } return n; };
for (const [name, button] of [['slash', 'light'], ['smash', 'heavy'], ['grab', 'grab']]) {
  const move = fightMoves[name], pair = duel(), [a] = pair, phases = { before: 0, active: 0, after: 0 };
  a.press(button);
  while (a.phase) { phases[a.phase]++; beat(pair, false); }
  same(`${name} lasts as its data says`, phases, { before: move.before, active: move.active, after: move.after });
  const again = duel(), hits = []; again[0].press(button);
  for (let i = 0; i < 90; i++) hits.push(...beat(again));
  same(`${name} hits once`, hits.map(h => [h.kind, h.damage, h.push]), [['hit', move.damage, move.push ?? 0]]);
  for (const kind of ['hit', 'block']) {
    if (move.unblockable && kind === 'block') continue;
    const race = duel({}, { parry: 0, guard: 999 }); race[1].guarding = kind === 'block'; beat(race, false); race[0].press(button);
    until(race, () => race[1].stop > 0);
    const wait = f => (f.state === 'free' || (f.state === 'block' && f.at >= f.left));
    let first = [0, 0]; for (let n = 1; n < 90; n++) { beat(race, false); race.forEach((f, i) => { if (!first[i] && wait(f)) first[i] = n; }); }
    same(`${name}: who acts first after a ${kind}`, first[1] - first[0], advantage(move, LEVELS, kind));
  }
}
for (const [early, works] of [[8, true], [10, false]]) { // steps before the end of the move
  const pair = duel(), [a] = pair; a.press('heavy');
  until(pair, () => a.at === 40 - early, false); a.press('light'); until(pair, () => a.move !== 'smash', false);
  same(`a button ${early} steps early`, a.move === 'slash', works);
}
const safe = []; for (let at = 0; at < 26; at++) { const pair = duel(), [a, b] = pair; b.press('dodge'); b.at = at - 1; Object.assign(a, { state: 'attack', move: 'slash', at: 5 }); if (!beat(pair).length) safe.push(at); }
same('a dodge is safe as long as it says', [safe[0], safe.at(-1), safe.length], [2, 13, 12]);
const parried = tapped => { let n = 0; for (let wait = 0; wait < 30; wait++) { const pair = duel(), [a, b] = pair; if (tapped) { b.guarding = true; beat(pair, false); b.guarding = false; beat(pair, false); } b.guarding = true; for (let i = 0; i < wait; i++) beat(pair, false); Object.assign(a, { state: 'attack', move: 'slash', at: 5 }); if (beat(pair)[0]?.kind === 'parry') n++; } return n; };
same('a parry needs timing, and tapping halves it', [parried(false), parried(true)], [10, 5]);
const both = duel(); for (const f of both) f.press('light'); let traded = []; while (!traded.length) traded = beat(both, 'both');
same('both hurt in the same step', traded.map(t => t.to), ['b', 'a']);
const chain = duel(), said = []; for (let i = 0; i < 120; i++) { if (i % 3 === 0) chain[0].press('light'); said.push(...beat(chain).map(h => `${h.move} ${h.damage}`)); if (said.length === 3) break; }
same('a combo of three, each a tenth less', said, ['slash 8', 'slash2 8', 'finish 12']);
const wall3 = duel({}, { guard: 50, parry: 0 }); wall3[1].guarding = true; const kinds = []; for (let i = 0; i < 200; i++) { wall3[0].press('heavy'); kinds.push(...beat(wall3).map(h => h.kind)); if (kinds.length === 2) break; }
same('blocking for ever breaks', kinds, ['block', 'break']);
same('no block from behind, none against a grab', ['back', 'front'].map((side, i) => { const pair = duel({}, { parry: 0 }); pair[1].guarding = true; beat(pair, false); pair[0].press(['light', 'grab'][i]); let got = []; while (!got.length) got = beat(pair, side); return got[0].kind; }), ['hit', 'hit']);
same('a heavy body is not stopped at once', (() => { const pair = duel({}, { poise: 40 }), out = []; for (let i = 0; i < 200 && out.length < 3; i++) { pair[0].press('light'); out.push(...beat(pair).map(h => h.kind)); } return out.slice(0, 3); })(), ['armour', 'armour', 'hit']);
same('a combo that ends', endless(fightMoves, fightStarts, LEVELS), null);
const jab = { jab: { before: 3, active: 2, after: 5, level: 0, damage: 1 } };
same('one that does not', endless(jab, { light: 'jab' }, LEVELS), ['jab']);
same('and it is true', (() => { const pair = duel({ moves: jab, starts: { light: 'jab' } }, { hp: 9999 }); let most = 0; for (let i = 0; i < 900; i++) { pair[0].press('light'); beat(pair); most = Math.max(most, pair[1].combo); } return most > 50; })(), true);
same('what is wrong with it', mistakes(jab, { light: 'jab' }, LEVELS, { sign: 24 }).length, 2);
same('buttons that lead nowhere', (() => { try { duel({ moves: { x: { before: 1, active: 1, after: 1, level: 0, damage: 1, cancel: { from: 0, to: 1, on: 'any', into: { light: 'y' } } } } }); return 'made'; } catch (e) { return e.message; } })(), 'move x: no move y');
const fought = story(7, 4000).told.join('\n');
same('a long fight has everything in it', ['hit', 'block', 'parry', 'break', 'armour', 'last'].filter(it => !fought.includes(` ${it}`)), []);

// melee
{
const me = { x: 0, y: 0, angle: 0 };
same('in the arc, beside it, behind, too far', [[1, 0], [0, 1.2], [-1, 0], [3, 0]].map(([x, y]) => reaches(me, { x, y, angle: Math.PI })), ['front', false, false, false]);
same('from behind', reaches(me, { x: 1, y: 0, angle: 0 }), 'back');
same('across the seam of the circle', sideOf({ x: -1, y: -0.1 }, { x: 0, y: 0, angle: Math.PI - 0.1 }), 'front');
same('a fast blade skips nobody', [sweeps([0, 0, 0, 2], [3, 0, 3, 2], { x: 1.5, y: 1 }, 0.2), sweeps([0, 0, 0, 2], [3, 0, 3, 2], { x: 1.5, y: 2.5 }, 0.2), sweeps([1, 1, 1, 1], [1, 1, 1, 1], { x: 1.1, y: 1 }, 0.2)], [true, false, true]);
const [ahead2, aside] = [{ x: 2, y: 0.4 }, { x: 0.8, y: 0.9 }], aimed = aimAt(me, [me, aside, ahead2, { x: -1, y: 0 }]);
same('goes for the one in front', aimed.target === ahead2, true);
near('turns towards it', aimed.angle, Math.atan2(0.4, 2));
same('nobody there', aimAt(me, [me]), { target: null, angle: 0 });
const turns = new Turns(2, 5); same('two at once', ['a', 'b', 'c'].map(id => turns.ask(id, 5)), [true, true, false]);
turns.begin('a'); same('a better place takes a turn not begun', [turns.ask('c', 1), turns.has('a'), turns.has('b')], [true, true, false]);
for (let i = 0; i < 5; i++) turns.step(); same('a lost turn comes back', turns.taken, 0);
const life = new Bar(); life.set(0.5); same('health falls at once', [life.now, life.late], [0.5, 1]);
for (let i = 0; i < 24; i++) life.step(); same('the rest waits', life.late, 1); for (let i = 0; i < 60; i++) life.step(); same('and follows', life.late, 0.5);
life.set(0.8); same('healing shows at once', life.late, 0.8);
const shown = new Numbers(2); shown.add('x', 5); shown.add('x', 7); shown.add('y', 1); same('close hits are one number', shown.all.map(n => [n.to, n.amount, n.hits]), [['x', 12, 2], ['y', 1, 1]]);
shown.add('z', 1); same('never more than fit', shown.all.map(n => n.to), ['y', 'z']); for (let i = 0; i < 45; i++) shown.step(); same('they go away', shown.all.length, 0);
}

// ai
const log = [], brain = machine({
  patrol: { enter: () => log.push('patrol'), next: me => me.sees && 'chase' },
  chase: { enter: () => log.push('chase'), next: (me, time) => !me.sees && time > 1 && 'patrol' },
}, 'patrol');
for (const [sees, times] of [[false, 3], [true, 2], [false, 30], [false, 40]]) for (let i = 0; i < times; i++) brain.update({ sees }, 1 / 60);
same('states', log, ['patrol', 'chase', 'patrol']);
const flee = { score: me => 1 - me.hp }, fight = { score: me => me.hp };
same('choice', [choose([flee, fight], { hp: 0.9 }) === fight, choose([flee, fight], { hp: 0.52 }, flee) === flee], [true, true]);
const guard = { x: 0, y: 0, angle: Math.PI };
same('sees', [sees(guard, { x: -5, y: 1 }), sees(guard, { x: 5, y: 0 }), sees(guard, { x: -50, y: 0 }), sees(guard, { x: -5, y: -0.1 }), sees(guard, { x: -5, y: 0 }, { blocked: () => true })], [true, false, false, true, false]);
const walker = { x: 0, y: 0 };
for (let i = 0; i < 600; i++) { const v = arrive(walker, { x: 5, y: 0 }, 4); walker.x += v.x / 60; }
near('arrives', walker.x, 5, 0.01);
const pair = [{ id: 1, x: 0, y: 0 }, { id: 2, x: 0, y: 0 }];
same('apart', [separate(pair[0], pair).x < 0, separate(pair[1], pair).x > 0], [true, true]);
const aim = lead({ x: 0, y: 0 }, { x: 10, y: 0, vx: 0, vy: 3 }, 5);
near('lead', Math.hypot(aim.x, aim.y), 5 * aim.time);
same('too fast to hit', lead({ x: 0, y: 0 }, { x: 10, y: 0, vx: 9, vy: 0 }, 5), null);

// space
const rng = random(5), crowd = Array.from({ length: 300 }, () => ({ x: rng() * 40 - 20, y: rng() * 40 - 20 })), space = new Space(3);
space.fill(crowd);
for (const range of [0.5, 3, 11]) same(`near ${range}`, space.near(-1, 2, range).length, crowd.filter(c => Math.hypot(c.x + 1, c.y - 2) <= range).length);
let made = 0;
const pool = new Pool(() => ({ n: ++made }), (it, x) => { it.x = x; }), one = pool.take(1);
pool.give(one); pool.give(one);
same('reused', [pool.take(2) === one, pool.take(3) === one, made], [true, false, 2]);

// move
const ground = (x, y) => y < 0 || x > 9;
const box = { x: 0, y: 5, w: 0.8, h: 1.6, vx: 0, vy: -500 };
same('lands', [slide(box, 1 / 60, ground).down, box.y, box.vy], [true, 0, 0]);
box.vx = 5000;
same('stops at a wall', slide(box, 1 / 60, ground).right, true);
near('beside the wall', box.x, 10 - 0.8);
same('stands still at the wall', slide({ ...box, vx: 0, vy: 0 }, 1 / 60, ground), { left: false, right: false, up: false, down: false });
const left = { x: 3, y: 0, w: 1, h: 1, vx: -900, vy: 0 };
slide(left, 1 / 60, x => x < 0);
near('stops at the left', left.x, 0);
for (const rate of [30, 60, 144]) {
  const step = platformer({ height: 2.5 }), hero = { x: 0, y: 0, w: 0.8, h: 1.6, vx: 0, vy: 0 };
  step(hero, { x: 0 }, 1 / rate, ground);
  let top = 0;
  for (let i = 0; i < rate * 2; i++) { step(hero, { x: 0, jump: i === 0, held: true }, 1 / rate, ground); top = Math.max(top, hero.y); }
  near(`jump height at ${rate}`, top, 2.5, 0.02);
  same(`lands again at ${rate}`, [hero.ground, hero.y], [true, 0]);
}
const cliff = (x, y) => y < 0 && x < 2, jumper = wait => {
  const step = platformer(), hero = { x: 1, y: 0, w: 0.8, h: 1.6, vx: 6, vy: 0 };
  let off = 0;
  for (let i = 0; i < 60; i++) {
    step(hero, { x: 1, jump: off === wait, held: true }, 1 / 60, cliff);
    if (!hero.ground && hero.x > 1.5) off++;
    if (hero.vy > 5) return true;
  }
  return false;
};
same('late jump', [jumper(3), jumper(20)], [true, false]);
{
  // A picture of the world, the lowest row last: # wall, - one-way, / and \ slopes, 1 2 half slopes up, 3 4 half slopes down.
  const KINDS = { '#': true, '-': 'oneway', '/': [0, 1], '\\': [1, 0], 1: [0, 0.5], 2: [0.5, 1], 3: [1, 0.5], 4: [0.5, 0] };
  const world = (...rows) => (x, y) => (x < 0 || y < 0 ? true : KINDS[rows[rows.length - 1 - y]?.[x]] ?? x >= rows[0].length);
  const walker = (x, y, more) => ({ x, y, w: 0.8, h: 1.6, vx: 0, vy: 0, ...more }), run = (hero, solid, input, steps, options, each = () => {}) => {
    const step = platformer(options);
    for (let i = 0; i < steps; i++) { const told = step(hero, typeof input === 'function' ? input(i) : input, 1 / 60, solid); each(told, i); }
    return hero;
  };
  for (const [name, hill] of [['steep', world('               ', '     /##\\      ', '    /####\\     ', '###############')], ['gentle', world('               ', '     12#34     ', '###############')]]) {
    const top = name === 'steep' ? 3 : 2;
    for (const way of [1, -1]) {
      const hero = walker(way > 0 ? 1 : 13, 1), from = hero.x; let highest = 0, inAir = 0, slowest = 9;
      run(hero, hill, { x: 0 }, 2);
      run(hero, hill, { x: way }, 110, {}, (told, i) => { highest = Math.max(highest, hero.y); if (!hero.ground) inAir++; if (i > 10 && i < 90) slowest = Math.min(slowest, Math.abs(hero.vx)); });
      near(`${name} hill, over the top ${way}`, highest, top); near(`${name}: down again ${way}`, hero.y, 1);
      same(`${name}: feet stay on the ground ${way}`, inAir, 0); near(`${name}: no step in the way ${way}`, slowest, 6);
      same(`${name}: got across ${way}`, Math.abs(hero.x - from) > 9, true);
    }
  }
  const stand = walker(4.6, 4); run(stand, world('          ', '          ', '    /###  ', '##########'), { x: 0 }, 90); near('stands still on a slope', stand.y, 2); near('and does not slide', stand.x, 4.6);
  const hop = walker(4.3, 1.8), hill = world('       ', '       ', '    /##', '#######'); run(hop, hill, { x: 0 }, 5); let up = 0; run(hop, hill, i => ({ x: 0, jump: i === 0, held: true }), 60, {}, () => { up = Math.max(up, hop.y); }); near('jumps from a slope', up - hop.y, 2.5, 0.05);

  const shelf = world('     ', '     ', '     ', '--#--', '     ', '     ', '#####'), one = walker(0, 1); let through = 0;
  run(one, shelf, i => ({ x: 0, jump: i === 2, held: true }), 90, { height: 3.5 }, () => { through = Math.max(through, one.y); });
  same('up through a one-way floor, and lands on it', [one.y, one.ground, through > 4], [4, true, true]);
  run(one, shelf, i => ({ x: 0, y: -1, jump: i === 0 }), 60); same('down and jump falls through', [one.y, one.ground], [1, true]);
  const fast = walker(0, 40, { vy: -30 }); run(fast, shelf, { x: 0 }, 120); same('nobody falls through a one-way floor', fast.y, 4);
  const firm = walker(2.1, 4); run(firm, shelf, { x: 0 }, 2); run(firm, shelf, i => ({ x: 0, y: -1, jump: i === 0 }), 3); same('not through a wall', firm.y > 4, true);
  const side = walker(0, 2.9); run(side, shelf, { x: 0 }, 1); same('no pull up onto a one-way floor', side.y < 2.95, true);

  const roof = world('#### ####', '         ', '         ', '         ', '#########'), corner = off => { const hero = walker(4.1 + off, 1); let most = 0; run(hero, roof, i => ({ x: 0, jump: i === 2, held: true }), 60, { height: 3 }, () => { most = Math.max(most, hero.y); }); return most > 3; };
  same('a corner is slipped past, a roof is not', [0, 0.2, -0.2, 0.5, -0.5].map(corner), [true, true, true, false, false]);

  const open = world(' '.repeat(40), '#'.repeat(40)), dash = { speed: 20, time: 0.15, wait: 0.2 }, dasher = walker(5, 1);
  run(dasher, open, { x: 0 }, 2); let dashes = 0; run(dasher, open, { x: 1, dash: true }, 9, { dash }, told => { dashes += told.dashed; }); same('one dash', dashes, 1); near('as far as speed and time say', dasher.x, 8);
  const flyer = walker(5, 1); run(flyer, open, { x: 0 }, 2); let inAir = 0; run(flyer, open, i => ({ x: 1, jump: i === 0, held: true, dash: i > 10 }), 40, { dash, height: 4, rise: 0.5 }, told => { inAir += told.dashed; }); same('once in the air', inAir, 1);
  const wall = walker(5, 1); run(wall, (x, y) => y < 0 || x === 8 || y === 0, i => ({ x: 1, dash: i === 1 }), 20, { dash: { ...dash, speed: 400 } }); near('a dash stops at a wall', wall.x, 7.2);
  const idle = walker(5, 1, { face: -1 }); run(idle, open, i => ({ x: 0, dash: i === 2 }), 8, { dash }); same('a dash without a direction goes where one looks', idle.x < 4, true);

  const eager = walker(5, 1); run(eager, open, { x: 0 }, 2); let leapt = -1; run(eager, open, i => ({ x: 1, dash: i === 0, jump: i === 3, held: true }), 20, { dash }, (told, i) => { if (told.jumped) leapt = i; }); same('a jump pressed in a dash comes right after it', leapt >= 9 && leapt <= 11, true);
  const bridge = world('         ', '         ', '\\        ', '#--------', '#########'), crosser = walker(0, 3); let falls = 0; run(crosser, bridge, { x: 0 }, 60); run(crosser, bridge, { x: 1 }, 50, {}, () => { if (!crosser.ground) falls++; }); same('from a slope onto planks', [falls, crosser.y], [0, 2]);

  // Anywhere at random: never inside a wall, never through the floor.
  const chance = random(11); let bad = 0, steps = 0, slopes = 0;
  for (let n = 0; n < 120; n++) {
    const wide = 14, floor = [1]; for (let x = 1; x < wide; x++) floor.push(Math.max(1, Math.min(4, floor[x - 1] + chance.whole(-1, 1))));
    const shelves = new Set(); for (let i = 0; i < 6; i++) shelves.add(`${chance.whole(0, wide - 1)},${chance.whole(6, 8)}`);
    const solid = (x, y) => (x < 0 || x >= wide || y < 0 || y > 11 ? true : y < floor[x] ? (y === floor[x] - 1 && y > 0 && floor[x - 1] === floor[x] - 1 && (floor[x + 1] ?? 9) >= floor[x] ? [0, 1] : y === floor[x] - 1 && y > 0 && floor[x + 1] === floor[x] - 1 && (floor[x - 1] ?? 9) >= floor[x] ? [1, 0] : true) : shelves.has(`${x},${y}`) ? 'oneway' : false);
    const hero = walker(chance() * 12, 6), step = platformer({ dash }); let input = { x: 0 };
    for (let i = 0; i < 300; i++) {
      if (i % 12 === 0) input = { x: chance.whole(-1, 1), y: chance.whole(-1, 1), held: chance() < 0.5 };
      step(hero, { ...input, jump: chance() < 0.05, dash: chance() < 0.03 }, 1 / 60, solid); steps++;
      const middle = hero.x + hero.w / 2, kind = solid(Math.floor(middle), Math.floor(hero.y + 1e-6)), low = Array.isArray(kind); slopes += low;
      if (hero.x < -1e-6 || hero.x + hero.w > wide + 1e-6 || touches({ ...hero, y: low ? Math.floor(hero.y + 1e-6) + 1 : hero.y, h: 0.5 }, solid)) bad++;
      if (low && hero.y + 1e-6 < Math.floor(hero.y + 1e-6) + kind[0] + (kind[1] - kind[0]) * (middle % 1)) bad++;
    }
  }
  same('never inside a wall or a slope', bad, 0); same('and it was on slopes often', slopes > 500, true);
}

// feel
let slow = 0, fast = 0;
for (let i = 0; i < 30; i++) slow = follow(slow, 10, 0.2, 1 / 30);
for (let i = 0; i < 120; i++) fast = follow(fast, 10, 0.2, 1 / 120);
near('same at any rate', slow, fast);
const spring = new Spring(0);
spring.goal = 1;
let peak = 0;
for (let i = 0; i < 300; i++) peak = Math.max(peak, spring.update(i === 9 ? 3 : 1 / 60));
same('overshoots, then rests', [peak > 1.02 && peak < 2, Math.abs(spring.value - 1) < 0.001], [true, true]);
same('curves', Object.values(ease).map(f => [Math.round(f(0) * 1e9) / 1e9, f(1)]), [[0, 1], [0, 1], [0, 1], [0, 1]]);
const shake = new Shake();
shake.add(5);
same('shakes', Math.abs(shake.update(1 / 60).x) <= 0.5, true);
for (let i = 0; i < 60; i++) shake.update(1 / 60);
near('stops shaking', shake.update(1 / 60).x, 0);
const stop = new HitStop();
stop.hit(0.05);
near('hit stop', stop.update(0.02) + stop.update(0.02) + stop.update(0.02), 0.01);

// make
same('the same seed', [random(7)(), random(7)() === random(8)()], [random(7)(), false]);
const dice = random(1), counts = {};
for (let i = 0; i < 10000; i++) { const { name } = loot([{ name: 'rare', weight: 1 }, { name: 'common', weight: 9 }], dice); counts[name] = (counts[name] ?? 0) + 1; }
near('loot', counts.rare / 10000, 0.1, 0.015);
const chance = fairChance(0.001, 10), wins = Array.from({ length: 10 }, () => chance(() => 0.5));
same('certain at last', [wins.indexOf(true), chance(() => 0.5)], [9, false]);
const land = hills(3), sample = Array.from({ length: 2000 }, (_, i) => land(i * 0.7 - 500, i * 1.3));
same('hills stay in range', sample.every(h => h >= -1 && h <= 1) && Math.max(...sample) > 0.3 && Math.min(...sample) < -0.3, true);
near('hills are smooth', land(-3.0001, 5), land(-2.9999, 5), 0.001);
for (let seed = 1; seed <= 40; seed++) {
  const level = dungeon(random(seed)), [first, ...rest] = level.rooms;
  same(`rooms ${seed}`, level.rooms.length >= 5, true);
  same(`all reached ${seed}`, rest.every(room => findPath(level.free, first.middle, room.middle)), true);
  same(`closed ${seed}`, Array.from({ length: 48 }, (_, x) => level.free(x, 0) || level.free(x, 31)).includes(true), false);
}

// solve
const runner = platformer();
const canCross = gap => {
  const solid = (x, y) => y < 0 && (x < 5 || x >= 5 + gap);
  return solve({
    start: { x: 1, y: 0, w: 0.8, h: 0.9, vx: 0, vy: 0, ground: true },
    moves: [{ keys: 'step:6', x: 1 }, { keys: 'press:Space step:6', x: 1, jump: true }, { keys: 'hold:Space step:6', x: 1, held: true }],
    play: (state, { x, jump, held }) => { const next = { ...state }; for (let i = 0; i < 6; i++) runner(next, { x, jump: jump && i === 0, held: jump || held }, 1 / 60, solid); return next.y > -1 ? next : null; },
    won: s => s.ground && s.x > 5 + gap, score: s => s.x, same: s => `${s.x.toFixed(1)},${s.y.toFixed(1)}`, rounds: 60,
  });
};
same('a gap that can be jumped', canCross(3)?.filter(m => m.jump).length, 1);
same('a gap that is too wide', canCross(12), null);
const leaper = { x: 1, y: 0, w: 0.8, h: 0.9, vx: 0, vy: 0, ground: true }, flat2 = (x, y) => y < 0;
same('a jump is reported once', [runner(leaper, { x: 0, jump: true, held: true }, 1 / 60, flat2).jumped, runner(leaper, { x: 0, jump: false, held: true }, 1 / 60, flat2).jumped], [true, false]);

// rpg
same('stat', [stat(10, [{ add: 5 }, { percent: 20 }, { percent: 30 }]), stat(10, [{ percent: 30 }, { percent: 20 }, { add: 5 }]), stat(10, [{ add: -99 }])], [22.5, 22.5, 0]);
same('damage', [damage(50, 0), damage(50, 100), damage(50, -5)], [50, 25, 50]);
same('levels', gain({ level: 1, xp: 0 }, needed(1) + needed(2) + 5), { level: 3, xp: 5 });
const effects = new Effects(), me = { hp: 10 };
effects.add({ id: 'poison', left: 3, every: 1, tick: it => it.hp-- });
for (let i = 0; i < 300; i++) effects.update(me, 1 / 60);
same('poison', [me.hp, effects.has('poison')], [7, false]);
const quest = { steps: [{ event: 'talk' }, { event: 'kill wolf', count: 2 }] };
let progress, ends = 0;
for (const event of ['kill wolf', 'talk', 'kill wolf', 'talk', 'kill wolf', 'kill wolf', 'talk']) { progress = advance(quest, progress, event); ends += progress.done; }
same('quest', [ends, progress.step], [1, 2]);
const box2 = new Map(), store = { getItem: k => box2.get(k) ?? null, setItem: (k, v) => box2.set(k, v) };
saves(store, 'game', 1).save({ gold: 5 });
const newer = saves(store, 'game', 2, { 1: old => ({ coins: old.gold }) });
same('old save', newer.load(), { coins: 5 });
newer.save({ coins: 6 }); newer.save({ coins: 7 });
box2.set('game', '{"version":2,"da');
same('broken save', newer.load(), { coins: 6 });
same('no save', saves(store, 'other', 1).load(), null);

for (const effect of [{ id: 'fire', left: 3, every: 1, tick: it => it.hp-- }]) { me.hp = 10; effects.add(effect); effects.update(me, 60); }
same('a long frame does not burn longer', me.hp, 7);
const refused = (name, run) => { let threw = false; try { run(); } catch { threw = true; } same(name, threw, true); };
refused('an effect without a rhythm', () => effects.add({ id: 'x', left: 1, every: 0, tick() {} }));
refused('endless xp', () => gain({ level: 1, xp: 0 }, Infinity));
refused('a missing upgrade', () => saves(store, 'game', 3, { 1: old => old }));
const future = '{"version":9,"data":{"coins":99}}';
box2.set('game', future);
newer.save({ coins: 1 });
same('a save from a newer game is kept', [box2.get('game.unread'), newer.load()], [future, { coins: 1 }]);
refused('a room larger than the map', () => dungeon(random(1), { width: 8, height: 8 }));
const idle = { score: () => 0.05 }, gone = { score: () => 0 };
same('an impossible action is dropped', [choose([idle, gone], {}, gone) === idle, choose([gone], {}, gone)], [true, null]);
same('a target on top of you', lead({ x: 1, y: 1 }, { x: 1, y: 1, vx: 0, vy: 0 }, 5), { x: 1, y: 1, time: 0 });

// net
const move = (state, input) => ({ x: Math.min(5, state.x + input) }), hero = new Predict({ x: 0 }, move);
let server = { x: 0 };
const sent = [1, 1, 1].map(n => hero.input(n));
same('moves at once', hero.state, { x: 3 });
server = move(server, sent[0].input);
hero.correct(server, 1);
same('the server agrees', [hero.state, hero.unseen], [{ x: 3 }, 2]);
hero.correct({ x: 0 }, 2);
same('the server corrects', hero.state, { x: 1 });
hero.correct({ x: 9 }, 1);
same('a late old message is ignored', hero.state, { x: 1 });
const others = new Others(0.1);
others.add(0, { x: 0, y: 0, name: 'a' }); others.add(0.1, { x: 1, y: 50, name: 'a' }); others.add(0.05, { x: 9 });
near('between two', others.at(0.15).x, 0.5);
same('a jump is not slid across', others.at(0.15).y, 50);
same('too late', others.at(9), { x: 1, y: 50, name: 'a' });
same('changed', [changed({ a: 1, b: [1] }, { a: 1, b: [2] }), changed({ a: 1 }, { a: 1 })], [{ b: [2] }, null]);
const chat = limit(2, 3);
same('limit', [chat(0), chat(0), chat(0), chat(0), chat(0.5), chat(0.5)], [true, true, true, false, true, false]);

// map
const town = readMap(['####', '#@T#', '#..#', '####'], { '#': { tile: 'wall', solid: true }, '.': {}, '@': { object: 'hero' }, T: { object: 'tree', solid: true } }, 'grass');
same('map', [town.tile(1, 1), town.tile(0, 0), town.tile(9, 9), town.find('tree')], ['grass', 'wall', null, [{ name: 'tree', x: 2, y: 1 }]]);
same('walk on the map', findPath(town.free, town.find('hero')[0], { x: 2, y: 2 }).length, 3);
same('outside is closed', [town.free(-1, 0), town.free(2, 1), town.free(1, 2)], [false, false, true]);
same('edges', [edges(town, 1, 1), edges(town, 0, 0)], [6, 6]);
for (const bad of [['##', '#'], ['?']]) { let threw = false; try { readMap(bad, { '#': {} }, 'grass'); } catch { threw = true; } same('a wrong map is refused', threw, true); }
const tiled = readTiled({ width: 2, height: 1, tilewidth: 16, tileheight: 16, layers: [
  { type: 'tilelayer', name: 'ground', data: [3, 0x80000004] }, { type: 'tilelayer', name: 'solid', data: [0, 1] },
  { type: 'objectgroup', objects: [{ name: 'chest', x: 16, y: 0, properties: [{ name: 'gold', value: 5 }] }] }] });
same('Tiled', [tiled.tile(0, 0), tiled.tile(1, 0), tiled.free(1, 0), tiled.objects], [3, 4, false, [{ name: 'chest', x: 1, y: 0, gold: 5 }]]);
refused('an endless Tiled map', () => readTiled({ infinite: true, layers: [] }));
same('a picture in a group', readTiled({ width: 1, height: 2, tilewidth: 16, tileheight: 16, layers: [{ type: 'group', layers: [{ type: 'objectgroup', objects: [{ name: 'tree', gid: 3, x: 0, y: 32, width: 16, height: 16 }] }] }] }).objects, [{ name: 'tree', x: 0, y: 1 }]);
same('a turned tile', [tiled.turn(0, 0), tiled.turn(1, 0), tiled.turn(9, 9)], [0, 4, 0]);
{
  // Tiled: turned by 90 degrees clockwise is diagonal + flipped left to right, by 180 both flips, by 270 diagonal + upside down.
  const corners = turn => [[0, 0], [1, 0], [1, 1], [0, 1]].map(([x, y]) => source(turn, x, y).join(''));
  same('corners of a turned tile', [0, 5, 6, 3, 4].map(corners), [['00', '10', '11', '01'], ['01', '00', '10', '11'], ['11', '01', '00', '10'], ['10', '11', '01', '00'], ['10', '00', '01', '11']]);
  same('47 cases', [CASES.length, new Set(CASES).size, CASES[0], CASES[46]], [47, 47, 0, 255]);
  const signs = { '#': { tile: 'wall' }, '.': {} }, at = (rows, ...more) => joined(readMap(rows, signs, 'grass'), 1, 1, ...more);
  same('joined', [at(['...', '.#.', '...']), at(['###', '###', '###']), CASES[at(['#.#', '.#.', '#.#'])], CASES[at(['.#.', '###', '.#.'])], CASES[at(['##.', '##.', '...'])]], [0, 46, 0, 85, 193]);
  const alone = readMap(['#'], signs, 'grass'); same('beyond the map', [joined(alone, 0, 0), joined(alone, 0, 0, false)], [46, 0]);
  same('quarters', quarters(readMap(['##.', '##.', '.#.'], signs, 'grass'), 1, 1), ['full', 'side', 'side', 'inner']);
  same('quarters of one alone and of a row', [quarters(alone, 0, 0, false), quarters(readMap(['...', '###', '...'], signs, 'grass'), 1, 1)], [Array(4).fill('outer'), Array(4).fill('level')]);
  // The quarters say the same as the 47: every case has its own four.
  const seen = new Set(); for (const bits of CASES) { const rows = [[7, 0, 1], [6, 8, 2], [5, 4, 3]].map(row => row.map(i => (i === 8 || bits >> i & 1 ? '#' : '.')).join('')), map = readMap(rows, signs, 'grass'); same(`case ${bits}`, CASES[joined(map, 1, 1)], bits); seen.add(quarters(map, 1, 1).join()); } same('47 sets of quarters', seen.size, 47);
}
const cut = pieces({ width: 40, height: 20 }, 16);
same('pieces', [cut.length, cut.reduce((sum, p) => sum + p.width * p.height, 0)], [6, 800]);

// economy: one that holds, and the same with one fault each
const shop = ({ grow = 1.5, gain = 1.25, stops = Infinity, ends = Infinity, charge = 1, checks = true, gem = 0 } = {}) => {
  const price = s => Math.round(20 * grow ** s.level);
  return {
    start: () => ({ gold: 0, rate: 1, level: 0 }),
    earn: (s, seconds) => { if (s.level < stops) s.gold += s.rate * seconds; },
    money: s => s.gold,
    offers: s => [...(s.level < ends ? [{ id: 'up', price: price(s), gain: s.rate * (gain - 1) }] : []), ...(gem ? [{ id: 'gem', price: 1, real: true }] : [])],
    buy: (s, id) => {
      if (id === 'gem') { s.level += gem; return; }
      if (checks && s.gold < price(s)) return;
      s.gold -= price(s) * charge; s.level++; s.rate *= gain;
    },
    goals: { five: s => s.level >= 5, ten: s => s.level >= 10, fifteen: s => s.level >= 15, twenty: s => s.level >= 20 },
  };
};
const told = (faults, ...words) => { const all = economy(shop(faults)).problems.join('\n'); same(`economy ${JSON.stringify(faults)}`, words.filter(word => !all.includes(word)), []); };
const sound = economy(shop());
same('a sound economy', [sound.problems, sound.buyers.greedy.goals], [[], { five: 2.5, ten: 8.7, fifteen: 24.1, twenty: 62.3 }]);
same('the lazy one is slower', sound.buyers.lazy.goals.twenty > sound.buyers.greedy.goals.twenty, true);
same('the same twice', economy(shop()), sound);
told({ stops: 5 }, 'greedy, saver, random, lazy: nothing bought for 30 minutes', 'nobody reaches twenty');
told({ grow: 3 }, 'nothing bought');
told({ gain: 2 }, 'faster and faster');
told({ ends: 6 }, 'money piles up');
told({ checks: false }, 'can buy it');
told({ charge: 0.5 }, 'took 10');
told({ stops: 5, gem: 20 }, 'nobody reaches twenty in 7 days without paying');
same('who pays gets there', economy(shop({ stops: 5, gem: 20 })).buyers.payer.goals.twenty !== null, true);
refused('no goal', () => economy({ ...shop(), goals: {} }));

// effects
const eye = new THREE.PerspectiveCamera(), sheet = { kind: 'hit', columns: 2, rows: 2, frames: 4, seconds: 0.4, looped: false, glows: true };
const spot = (part, i) => [part.getX(i), part.getY(i)].map(n => +n.toFixed(4));
const hits = new EffectSheet(THREE, new THREE.Texture(), sheet, { max: 2 }), drawn = () => hits.mesh.geometry.drawRange.count / 6;
const first = hits.show(new THREE.Vector3(3, 0, 0), { size: 2 });
hits.update(0, eye);
const { position: corners, uv } = hits.mesh.geometry.attributes;
same('a square around its place', [spot(corners, 0), spot(corners, 3)], [[2, -1], [4, 1]]);
same('the first frame is at the top left', [spot(uv, 0), spot(uv, 3)], [[0, 0.5], [0.5, 1]]);
hits.update(0.25, eye);
same('the third frame is below it', [spot(uv, 0), spot(uv, 3)], [[0, 0], [0.5, 0.5]]);
hits.update(0, eye);
near('stands still in a hit stop', first.age, 0.25);
hits.show(new THREE.Vector3()); hits.show(new THREE.Vector3());
hits.update(0, eye);
same('the oldest goes', [drawn(), hits.live.includes(first)], [2, false]);
hits.live[0].stop(); hits.update(0, eye);
same('stopped', drawn(), 1);
hits.update(0.41, eye);
same('over', drawn(), 0);
const fire = new EffectSheet(THREE, new THREE.Texture(), { ...sheet, looped: true });
fire.show(new THREE.Vector3(), { low: true }); fire.update(4.05, eye);
same('a fire burns on', fire.live.length, 1);
near('stands on the ground', fire.mesh.geometry.attributes.position.getY(0), -0.12);
const trail = new Trail(THREE, { seconds: 0.1, smooth: 4 }), blade = trail.mesh.geometry;
const swing = turn => trail.update(1 / 60, new THREE.Vector3(), new THREE.Vector3(Math.cos(turn), Math.sin(turn), 0));
swing(0);
same('one place is no trail', blade.drawRange.count, 0);
for (const turn of [0.4, 0.8, 1.2]) swing(turn);
same('a trail between four places', blade.drawRange.count, 3 * 4 * 6);
const radius = Array.from({ length: 9 }, (_, i) => Math.hypot(...spot(blade.attributes.position, (i + 2) * 2 + 1)));
same('round between the places', radius.every(r => Math.abs(r - 1) < 0.01), true);
trail.update(1 / 60); swing(3);
same('a new swing starts anew', trail.past.length, 1);
trail.update(0.11);
same('it runs out', [trail.past.length, blade.drawRange.count], [0, 0]);

// levels of detail
{
  const shape = () => new THREE.BoxGeometry(1, 1, 1), part = geometry => [{ geometry, material: new THREE.MeshBasicMaterial() }];
  const half = simpler(THREE, { simplify: (index, places, stride, wanted) => [index.slice(0, wanted), 0] }, shape(), 0.5);
  same('fewer triangles, the same corners', [half.index.count, half.attributes.position.count], [18, 24]);
  const many = lod(THREE, { most: 5, levels: [{ parts: part(shape()), to: 10 }, { parts: part(half), to: 50 }] }), eye = new THREE.Vector3();
  many.put('a', [{ x: 5, y: 0, z: 0 }, { x: 30, y: 0, z: 0 }, { x: 90, y: 0, z: 0 }]);
  many.update(eye);
  same('near, far, and out of sight', [...many.counts], [1, 1]);
  same('nothing to do for a small move', many.update(eye.set(0.5, 0, 0)), false);
  const levels = [15.5, 14.5, 15.5, 14.5].map(x => { many.update(eye.set(x, 0, 0)); return many.counts[0]; });
  same('nothing flips to and fro at a border', levels, [0, 0, 0, 0]);
  many.take('a'); many.update(eye);
  same('taken away', [...many.counts], [0, 0]);
  let told = '';
  try { many.put('b', Array.from({ length: 6 }, () => ({ x: 0, y: 0, z: 0 }))); many.update(eye); } catch (error) { told = error.message; }
  same('says when there are too many', told.includes('more than 5'), true);
}

window.failures = failures;
// world
{
  const log = [], tiny = more => new World({ size: 10, near: 2, far: 3, atOnce: 99, load: (x, z) => { log.push(`+${x},${z}`); return { x, z }; }, free: ({ x, z }) => log.push(`-${x},${z}`), ...more });
  const w = tiny();
  same('nothing at first', w.has(5, 5), false);
  w.update(5, 5);
  same('the ground under the player', [w.has(5, 5), w.has(-5, 5), w.has(500, 5)], [true, true, false]);
  same('a circle of tiles', w.tiles.length, 13);
  const begun = log.length;
  for (let i = 0; i < 50; i++) w.update(i % 2 ? 9.9 : 10.1, 5);
  same('no tile comes and goes at a border', log.slice(begun).filter(it => it[0] === '-').length, 0);
  w.update(1000, 5);
  same('what is far is dropped', w.tiles.every(t => t.x > 90), true);
  w.clear();
  same('all is given back', [log.filter(it => it[0] === '+').length, w.tiles.length, w.weight], [log.filter(it => it[0] === '-').length, 0, 0]);

  const one = tiny({ atOnce: 1 }), order = log.length;
  for (let i = 0; i < 3; i++) one.update(5, 5, { x: 20, z: 0 });
  same('under the player first, then ahead', [log[order], one.tiles.length, Number(log[order + 1].split(',')[0]) > 0], ['+0,0', 3, true]);

  // A long random walk, with tiles of random weight: never above the limit, and always ground under the player.
  let held = 0, worst = 0, gaps = 0, full = 0;
  const rng = random(5), tight = new World({ size: 10, near: 3, far: 4, atOnce: 4, limit: 60, load: (x, z) => { const it = { weight: 1 + Math.abs((x * 7 + z * 13) % 6) }; held += it.weight; return it; }, free: it => { held -= it.weight; }, weigh: it => it.weight });
  const at = { x: 0, z: 0 };
  for (let i = 0; i < 4000; i++) {
    at.x += rng.whole(-1, 3); at.z += rng.whole(-2, 2);
    tight.update(at.x, at.z);
    worst = Math.max(worst, held); full += tight.isFull;
    if (!tight.has(at.x, at.z)) gaps++;
    if (held !== tight.weight) failures.push(`counts ${tight.weight}, holds ${held}`);
  }
  same('never above the limit', worst <= 60, true);
  same('always ground under the player', gaps, 0);
  same('says that not everything fits', full > 0, true);

  // Loading takes time: the player may have left, and a file may be missing.
  const late = [], freed = [];
  const slow = new World({ size: 10, near: 1, far: 2, atOnce: 99, limit: 100, weigh: () => 7, load: (x, z) => new Promise((done, fail) => late.push({ x, z, done, fail })), free: it => freed.push(it) });
  slow.update(5, 5);
  same('not there before it is loaded', slow.has(5, 5), false);
  const [first] = late.splice(0);
  slow.update(500, 5);
  first.done('too late');
  late[0].fail(new Error('404'));
  late[1].done('there');
  await new Promise(done => setTimeout(done, 0));
  same('what arrives too late is given back', freed, ['too late']);
  same('says what could not be loaded', slow.failed.map(it => it.error), ['404']);
  same('counts only what is there', slow.tiles.length, 1);
}

// paper: drawn figures in a 3D world
{
  const at = { x: 3, z: 4 }, east = { x: 13, z: 4 }, south = { x: 3, z: 14 }, turn = Math.PI / 4;
  const seen = (angle, eye, count) => { const { row, isFlipped } = direction(angle, at, eye, count); return isFlipped ? -row : row; };
  same('8 directions, seen from +z', [2, 1, 0, -1, -2, -3, 4, 3].map((_, i) => seen(i * turn, south)), [2, 1, 0, -1, -2, -3, 4, 3]);
  same('4 directions, seen from +x', [0, 1, 2, 3].map(i => seen(i * 2 * turn, east, 4)), [0, -1, 2, 1]);
  same('many turns are the same', seen(2 * turn + 20 * Math.PI, south), 0);
  const front = direction(2 * turn, at, south);
  same('stays a little past the border', direction(1.4 * turn, at, south, 8, front) === front, true);
  same('and then changes', direction(1.3 * turn, at, south, 8, front).row, 1);
  const back = direction(6 * turn, at, south);
  same('stays past the back too', [direction(5.4 * turn, at, south, 8, back) === back, direction(6.6 * turn, at, south, 8, back) === back], [true, true]);

  const picture = document.createElement('canvas'); picture.width = 40; picture.height = 20;
  const hero = paper(THREE, { picture, columns: 4, rows: 2, width: 2, height: 2, feet: 0.25 }), { geometry } = hero.object, uv = () => Array.from(geometry.attributes.uv.array);
  hero.show(1, 1); same('one frame of the sheet', uv(), [0.25, 0.5, 0.5, 0.5, 0.25, 0, 0.5, 0]);
  hero.show(1, 1, true); same('the same frame flipped', uv(), [0.5, 0.5, 0.25, 0.5, 0.5, 0, 0.25, 0]);
  geometry.computeBoundingBox(); same('stands on its feet', [geometry.boundingBox.min.y, geometry.boundingBox.max.y], [-0.5, 1.5]);
  hero.object.position.set(1, 0, 1); hero.face({ position: { x: 5, y: 30, z: 1 } }); near('turns to the camera, upright', hero.object.rotation.y, Math.PI / 2); same('does not lean', [hero.object.rotation.x, hero.object.rotation.z], [0, 0]);
  hero.dispose();
}

window.game = { scene: 'done', state: { checks, failures }, press() {}, hold() {}, step() {} };
