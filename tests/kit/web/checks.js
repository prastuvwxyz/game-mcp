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
import { WEIGHTS, Flashes, pop, fade, warn } from './impact.js';
import { Marks, impactFrame } from './marks.js';
import { Lamps, cutOf, wayOf, drawTrail, rim, tone } from './light.js';
import { Bloom, Quality, glow } from './bloom.js';
import { advantage, endless, mistakes } from './combo.js';
import { story, moves as fightMoves, starts as fightStarts } from './story.js';
import { economy } from './economy.js';
import * as shop_ from './shop.js';
import { runs } from './stand.js';
import * as THREE from './three.module.js';
import { EffectSheet, Trail } from './effects.js';
import { paper, direction } from './paper.js';
import { puppet } from './puppet.js';
import { bladeLight } from './blade.js';
import { hitLight, LASTS } from './burst.js';
import { swingOf, blowOf, REST } from './swing.js';
import { resolver, roll, shuffle, draw as drawCards, worth } from './cards.js';
import { Settings } from './settings.js';
import { habits } from './habits.js';
import * as gear from './gear.js';
import * as packing from './pack.js';
import * as rigging from './rig.js';
import * as trade from './exchange.js';
import { Heat } from './heat.js';
import { Screens } from './screens.js';
import { due } from './loop.js';
import { Mouse } from './mouse.js';
import { Wheel, slice as sliceOf } from './wheel.js';
import { War } from './war.js';
import { sectors } from './sectors.js';
import { way as wayInCity } from './ways.js';
import * as widgets from './widgets.js';
import { prove, answers } from './prove.js';
import { Big, price, affordable } from './big.js';
import { songClock, tempo, Judge, lateness, Ahead } from './beat.js';
import { Input, BUTTONS } from './input.js';
import { Pile, choose as chooseSounds } from './piles.js';
import { Sounds } from './sound.js';
import { WEAPONS, MATERIALS, blow, strike, swings } from './blows.js';
import { Mixer, ROOMS, clap, heard } from './mixer.js';
import { Music } from './music.js';
import { GUNS, RELOAD, SPELLS, GROUNDS, WEAR, CREATURES, MENU, shoot, reload, spellAt, footstep, cry, menu } from './cues.js';
import { measure, mix } from './meter.js';
import { Ambience, PLACES } from './ambience.js';
import { Predict, Others, changed, limit } from './net.js';

// The hook comes first and says when the checks are over. Some of them wait for sound to be made, and a page that is
// quiet for a moment without a hook counts as loaded.
let over;
window.game = { scene: 'checking', state: {}, over: new Promise(done => { over = done; }), press() {}, hold() {}, step() {} };
for (const wrong of ['error', 'unhandledrejection']) addEventListener(wrong, over);

const failures = [];
let checks = 0;
const same = (what, got, want) => { checks++; if (JSON.stringify(got) !== JSON.stringify(want)) failures.push(`${what}: got ${JSON.stringify(got)}, want ${JSON.stringify(want)}`); };
const near = (what, got, want, by = 1e-6) => { checks++; if (!(Math.abs(got - want) <= by)) failures.push(`${what}: got ${got}, want ${want}`); };
const map = (...rows) => (x, y) => rows[y]?.[x] === '.';
const length = path => path.slice(1).reduce((sum, p, i) => sum + Math.hypot(p.x - path[i].x, p.y - path[i].y), 0);

// sound: every blow has its parts, no clip comes twice in a row, and it plays from real files
{
  const dice = random(3), pile = new Pile(7, dice), drawn = Array.from({ length: 700 }, () => pile.draw());
  same('no clip twice in a row', drawn.some((it, i) => it === drawn[i - 1]), false);
  same('every clip comes equally often', [0, 1, 2, 3, 4, 5, 6].map(it => drawn.filter(one => one === it).length), Array(7).fill(100));
  same('a pile of one still gives', [new Pile(1).draw(), new Pile(1).draw()], [0, 0]);
  const names = new Set(Object.values(WEAPONS).flatMap(it => [...it.swing, ...it.contact, ...Object.values(it.on ?? {}).flat()]).concat(Object.values(MATERIALS).flatMap(it => ['cut', 'stab', 'blunt', 'tail'].flatMap(way => it[way] ?? []))).map(it => it.pile));
  const piles = Object.fromEntries([...names].map(it => [it, new Pile(10, dice)]));
  const kinds = new Set();
  for (const weapon in WEAPONS) for (const material in MATERIALS) {
    const parts = blow(weapon, material), chosen = chooseSounds(parts, piles, { force: 1, random: dice });
    if (chosen.length < 2 || chosen.some(it => !(it.loud > 0 && it.rate > 0.3 && it.rate < 3))) failures.push(`${weapon} on ${material}: ${JSON.stringify(chosen)}`);
    kinds.add(JSON.stringify(parts));
  }
  same('each weapon sounds different on each material', kinds.size, Object.keys(WEAPONS).length * Object.keys(MATERIALS).length);
  const ring = material => blow('sword', material).find(it => it.pile === 'clash').loud;
  same('flesh swallows the ring of a sword', ring('flesh') < 0.4 * ring('stone'), true);
  const loud = force => chooseSounds([{ pile: 'thud' }], piles, { force, random: () => 0.5 })[0].loud;
  same('a touch is softer', loud(0.1) < 0.5 * loud(1), true);
  same('a touch leaves out the wet tail', chooseSounds(blow('sword', 'flesh'), piles, { force: 0.1, random: () => 0 }).some(it => it.pile === 'flesh-tail'), false);
  same('a missing pile is left out', chooseSounds(blow('sword', 'flesh'), { slice: new Pile(2) }, { random: dice }).map(it => it.pile), ['slice']);
  // The files are what `game-mcp sound make` wrote.
  const files = await (await fetch('sounds/sounds.json')).json(), sounds = new Sounds(files, { folder: 'sounds/', random: dice });
  await sounds.ready(); const first = sounds.loaded.size; await sounds.rest;
  same('one of each first', first >= Object.keys(files).length, true);
  const clip = await sounds.buffer('swish', 0), heard = clip.getChannelData(0), top = heard.reduce((best, it, i) => Math.abs(it) > Math.abs(heard[best]) ? i : best, 0);
  near('the blow is at 0.03 s', top / clip.sampleRate, 0.03, 0.01);
  same('all clips are there', sounds.buffers.size, Object.values(files).flat().length);
  const contexts = [], node = () => new Proxy({}, { get: (_, key) => key === 'connect' ? it => it : key === 'start' ? () => started++ : key === 'stop' ? () => {} : { value: 0 }, set: () => true });
  let started = 0;
  const context = state => ({ state, currentTime: 5, destination: {}, resume: () => new Promise(() => {}), async close() { this.state = 'closed'; }, createDynamicsCompressor: node, createGain: node, createStereoPanner: node, createBufferSource: node });
  // A game that has just begun: what is there is played now, what is not loads for the next time.
  const slow = new Sounds(files, { folder: 'sounds/', random: dice, make: () => context('running') });
  await slow.buffer('swish', 1); await null;
  const nows = []; for (let i = 0; i < 6; i++) nows.push((await slow.play([{ pile: 'swish' }]))[0].clip);
  same('nothing waits for a clip', nows, Array(6).fill(1));
  // Audio that is stuck, then one that runs: two sounds at once share the new one, and nothing is thrown.
  const make = () => { const one = context(contexts.length ? 'running' : 'interrupted'); contexts.push(one); return one; };
  const stuck = new Sounds(files, { folder: 'sounds/', make, touched: () => true });
  await stuck.ready();
  started = 0;
  const both = await Promise.all([stuck.play([{ pile: 'swish' }]), stuck.play([{ pile: 'thud' }])]);
  same('both are heard, on one new context', [both.map(it => it.length), started, contexts.map(it => it.state)], [[1, 1], 2, ['closed', 'running']]);
  const early = new Sounds(files, { folder: 'sounds/', make: () => context('suspended'), touched: () => false });
  same('before a click it is silent and says so', [await early.play([{ pile: 'thud' }]), early.trouble], [[], 'no click or key yet']);
  const broken = new Sounds({ ...files, gone: ['gone.wav'] }, { folder: 'sounds/', make: () => context('running') });
  same('a missing file leaves the others', (await broken.play([{ pile: 'gone' }, { pile: 'thud' }])).map(it => it.pile), ['thud']);
  same('and is named', broken.trouble.startsWith('gone.wav'), true);
}

// the mixer, places and cues, with real audio that is worked out instead of played
{
  const ears = { x: 0, z: 0, angle: -Math.PI / 2 }, at = (x, z, more) => heard(ears, { x, z }, more);
  same('right is right, left is left', [at(5, 0).pan > 0.8, at(-5, 0).pan < -0.8, Math.abs(at(0, -5).pan) < 1e-9], [true, true, true]);
  same('it follows the ears', heard({ ...ears, angle: Math.PI / 2 }, { x: 5, z: 0 }).pan < -0.8, true);
  same('near is whole, far is nothing', [at(1, 0).loud, at(40, 0).loud, at(90, 0).loud], [1, 0, 0]);
  same('further is softer, duller, with more echo', [5, 10, 20, 35].map(it => at(it, 0)).every((it, i, all) => !i || it.loud < all[i - 1].loud && it.dull < all[i - 1].dull && it.echo > all[i - 1].echo), true);
  same('a wall makes it dull', [at(5, 0, { walls: 1 }).dull <= 900, at(5, 0, { walls: 1 }).loud < 0.5 * at(5, 0).loud], [true, true]);
  same('at the ears itself it is no trouble', Object.values(at(0, 0)).every(Number.isFinite), true);
  const energy = (it, from, to) => it.slice(from * 8000, to * 8000).reduce((sum, one) => sum + one * one, 0);
  for (const name in ROOMS) {
    const [left, right] = clap(ROOMS[name], 8000, random(2));
    same(`${name}: each ear its own, and it dies away`, [left.some((it, i) => it !== right[i]), left.every(Number.isFinite), energy(left, ROOMS[name].first + ROOMS[name].long * 0.7, 9) < 0.02 * energy(left, 0, 9)], [true, true, true]);
  }
  // A blade that turns a half circle of 1.2 m in 0.2 s, after it stood still.
  const arc = (long, wait) => Array.from({ length: 60 }, (_, i) => { const t = Math.min(1, Math.max(0, (i / 60 - wait) / long)), turn = Math.PI * (t * t * (3 - 2 * t)); return { x: 1.2 * Math.cos(turn), y: 1, z: 1.2 * Math.sin(turn) }; });
  const [quick, ...rest] = swings(arc(0.2, 0.3), 1 / 60), [slow] = swings(arc(0.5, 0.3), 1 / 60);
  near('a swing is loudest where it is fastest', quick.at, 0.4, 0.02);
  same('one swing is one, slow is softer and deeper', [rest.length, slow.force < quick.force, slow.size > quick.size, swings(arc(3, 0), 1 / 60).length], [0, true, true, 0]);
  // Every cue asks for piles that a game can have.
  const hushed = [], asked = [], fake = { quiet: name => hushed.push(name), play: (parts, how) => { asked.push({ parts, how }); return Promise.resolve([]); } };
  for (const it in GUNS) shoot(fake, it, { shots: 2 });
  near('a burst is on time', asked.filter(it => it.parts === GUNS.smg.shot)[1].how.wait - asked.filter(it => it.parts === GUNS.smg.shot)[0].how.wait, GUNS.smg.gap);
  same('a quick hand is quicker', reload(fake, { faster: 2 }) < reload(fake), true);
  spellAt(fake, 'fire', 'cast', { wait: 0.5 }); near('a cast is loudest when it leaves the hand', asked.at(-1).how.wait + 0.25, 0.5);
  hushed.length = 0; spellAt(fake, 'fire', 'fly', { as: 'bolt 1' }); spellAt(fake, 'fire', 'hit', { as: 'bolt 1' }); same('the hit silences what flew', [asked.at(-2).how.as, hushed], ['bolt 1', ['bolt 1']]);
  for (const it in SPELLS) for (const moment of ['cast', 'fly', 'hit']) spellAt(fake, it, moment);
  for (const it in GROUNDS) { footstep(fake, it, { pace: 1, wear: 'armour' }); const run = asked.pop(); footstep(fake, it, { pace: 0 }); const sneak = asked.pop(); same(`${it}: a run is more than a sneak`, run.how.force > 2 * sneak.how.force && run.parts.length > sneak.parts.length, true); asked.push(run); }
  for (const it in CREATURES) for (const does of ['idle', 'attack', 'hurt', 'death']) cry(fake, it, does);
  for (const it in MENU) menu(fake, it);
  same('every cue has parts with a name', asked.every(it => it.parts.every(one => typeof one.pile === 'string' && !one.pile.includes('undefined'))), true);

  // Real nodes: what comes out of the mixer is measured.
  const files = await (await fetch('sounds/sounds.json')).json(), out = async (does, seconds = 2) => {
    const audio = new OfflineAudioContext(2, 44100 * seconds, 44100); Object.defineProperty(audio, 'state', { value: 'running' });
    const mixer = new Mixer(), sounds = new Sounds(files, { folder: 'sounds/', mixer, make: () => audio, random: random(4) });
    await sounds.ready(); await does(sounds, mixer);
    const heardOf = await audio.startRendering(), sum = (channel, from = 0, to = seconds) => Math.sqrt(heardOf.getChannelData(channel).slice(from * 44100, to * 44100).reduce((all, it) => all + it * it, 0) / ((to - from) * 44100));
    return { left: sum(0), right: sum(1), tail: sum(0, 0.7, 1.6), top: heardOf.getChannelData(0).reduce((most, it) => Math.max(most, Math.abs(it)), 0) };
  };
  const thud = where => sounds => sounds.play([{ pile: 'thud' }], { wait: 0.05, ...where });
  const plain = await out(thud()), right = await out(thud({ pan: 0.9 })), cave = await out((sounds, mixer) => { sounds.audio = null; mixer.room = 'cave'; return thud()(sounds); });
  same('it is heard, and not too loud', [plain.left > 0.001, plain.top <= 1.05], [true, true]);
  same('pan reaches the right ear', right.right > 3 * right.left, true);
  same('a cave answers', cave.tail > 8 * plain.tail, true);
  const soft = await out(sounds => sounds.play([{ pile: 'thud' }], { fade: 5 }));
  same('a short clip can fade too', soft.left > 0, true);
  const cut = await out(async sounds => { await sounds.play([{ pile: 'thud' }], { as: 'one' }); sounds.quiet('other', 0.01); }), hush = await out(async sounds => { await sounds.play([{ pile: 'thud' }], { as: 'one' }); sounds.quiet('one', 0.01); });
  same('only the named one is silenced', hush.left < 0.6 * cut.left, true);
  // Asked to be quiet before it began, or while it still grows: silent, and it does not come back.
  const never = await out(async sounds => { const one = sounds.play([{ pile: 'thud' }], { as: 'one' }); sounds.quiet('one', 0.01); same('what was about to begin does not', await one, []); });
  const grows = await out(async sounds => { await sounds.play([{ pile: 'swish' }], { as: 'one', fade: 0.1 }); sounds.quiet('one', 0.01); });
  same('silent is silent', [never.left < 1e-6, grows.left < 0.1 * hush.left + 1e-3], [true, true]);
  // The meter finds what is out of order.
  const thudAt = loud => sounds => sounds.play([{ pile: 'thud' }], { wait: 0.05, loud }), how = { folder: 'sounds/', mixer: () => new Mixer(), times: 3, seconds: 1 };
  const [blowOf, stepOf, noneOf] = await mix(files, { blow: thudAt(0.3), step: thudAt(1), none: thudAt(0) }, how);
  same('a step louder than a blow is told', [blowOf.wrong, stepOf.wrong, noneOf.wrong], [null, 'louder than blow', 'not heard']);
  same('softer is softer', (await measure(files, thudAt(0.1), how)).loud < blowOf.loud - 5, true);
  // After an interruption the clock begins again: music must not stay down.
  { const mixer = new Mixer(); mixer.until = 500; mixer.build(new OfflineAudioContext(2, 100, 44100)); same('a new context forgets the speech of the old', mixer.until, 0); }
  const off = await out((sounds, mixer) => { mixer.volumes.effects = 0; return thud()(sounds); }), menuOff = await out((sounds, mixer) => { mixer.volumes.menu = 0; return thud()(sounds); });
  same('each volume is its own', [off.left < 1e-6, menuOff.left > 0.001], [true, true]);
  const duck = async speaks => out(async (sounds, mixer) => { await sounds.wake(); if (speaks) mixer.speak(2); await sounds.play([{ pile: 'thud' }], { wait: 0.6, bus: 'music' }); });
  same('music steps back for a voice', (await duck(true)).left < 0.6 * (await duck(false)).left, true);

  // Music, on a clock that is moved by hand: which part begins when. A bar is half a second here.
  {
    const list = await (await fetch('music/music.json')).json(), begun = [], edges = [], gains = [], node = more => ({ connect(to) { return to; }, disconnect() {}, ...more }), knob = log => ({ value: 1, setTargetAtTime(to) { log.push(to); this.value = to; } });
    const fake = () => ({ state: 'running', currentTime: 0, createGain: () => node({ gain: knob(gains) }), createBiquadFilter: () => node({ frequency: knob(edges), Q: {} }), createBufferSource: () => node({ start(at) { this.at = at; begun.push(this); }, stop(at) { this.ends = at; } }) });
    const sounds = { audio: fake(), out: node() }, music = new Music(list, sounds, { folder: 'music/', every: 0 });
    await Promise.all([music.ready(['calm']), music.ready(['calm'])]);
    same('what follows a part is loaded with it, each file once', [...music.buffers.keys()].sort(), ['calm-low.wav', 'calm-tune.wav', 'calm2-low.wav', 'calm2-tune.wav']);
    await music.ready();
    const names = new Map([...music.buffers].map(([file, buffer]) => [buffer, file.split('-')[0]])), told = () => [...new Set(begun.map(it => `${names.get(it.buffer)} ${it.at.toFixed(2)}`))], to = time => { for (let t = sounds.audio.currentTime; t < time - 0.001;) { t += 0.05; sounds.audio.currentTime = t; music.update(); } };
    music.play('calm'); to(2.3);
    same('a part is followed by its second version, without a gap', told(), ['calm 0.06', 'calm2 1.06', 'calm 2.06', 'calm2 3.06']);
    same('which still counts as the same part', [music.at.part, music.at.bar], ['calm', 1]);
    const before = begun.length; music.play('calm'); to(2.4); same('asked for again it goes on', begun.length, before);
    begun.length = 0; music.play('fight'); to(3);
    same('another part begins at the next bar', told()[0], 'fight 2.56');
    same('and a beat can be waited for', Math.abs((sounds.audio.currentTime + music.wait(1) - 2.56) / 0.25 % 1 - Math.round((sounds.audio.currentTime + music.wait(1) - 2.56) / 0.25 % 1)) < 1e-6, true);
    // Into a fight and out of it before the bar is over: the fight is never heard.
    music.play('calm'); const fights = begun.length; music.play('fight'); to(3.7); same('a change of mind counts', [music.now.of, begun.slice(fights).some(it => names.get(it.buffer) === 'calm' && it.ends === undefined)], ['fight', false]);
    begun.length = 0; music.play('win'); to(4.8); same('a win is heard once, then what was before', told().slice(0, 2), ['win 4.06', 'fight 4.56']);
    music.build(['low', 'tune'], 0.5); same('half a combo is half of the second layer', [music.layers.get('low').to, music.layers.get('tune').to], [1, 0.5]);
    music.dull(900); music.dull(900); same('the light is taken out once', edges, [900]);
    begun.length = 0; sounds.audio = fake(); music.update(); same('a new context goes on with the part', [told(), music.layers.get('tune').gain.gain.value], [['fight 0.06'], 0.5]);
    music.stop(); begun.length = 0; to(3); same('stopped is stopped', told(), []);
    music.play('win'); to(6); same('a win with nothing before it is followed by nothing', [told().length, music.now], [1, null]);
    const lost = new Music({ ...list, parts: { calm: { ...list.parts.calm, then: undefined, layers: { low: 'none.wav' } } } }, sounds, { folder: 'music/', every: 0 }); await lost.ready(); same('a missing file is named and stops nothing', [lost.trouble.startsWith('none.wav'), lost.play('calm')], [true, undefined]);
  }

  // A place: a bed that goes on, things now and then, a fire that comes nearer.
  const played = [], quiet = [], entered = [], levels = [];
  const world = { play: (parts, how) => { played.push([parts[0].pile, how.bus]); return Promise.resolve([{ seconds: 6 }]); }, quiet: bus => quiet.push(bus), mixer: { enter: it => entered.push(it), spot: (_, it) => { levels.push(it.loud); return {}; } } };
  const place = new Ambience(world, { spots: [{ name: 'fire', pile: 'fire', x: 10, z: 0, near: 1, far: 12 }], random: random(6) });
  place.enter('forest'); place.enter('forest');
  for (let i = 0; i < 60 * 30; i++) { place.update(1 / 60, { x: i / 180, z: 0 }); await null; }
  const count = name => played.filter(it => it[0] === name).length;
  same('the bed never stops, and birds come now and then', [count('forest') >= 6 && count('forest') <= 8, count('bird') >= 3 && count('bird') <= 10], [true, true]);
  same('the fire grows as the ears come nearer', levels.at(-1) > levels[0] && count('fire') > 3, true);
  place.enter('cave');
  same('a new place, a new room', [entered, quiet.length], [['forest', 'cave'], 2]);
  same('every place has a room', Object.values(PLACES).every(it => ROOMS[it.room]), true);
}

// input: keys and a gamepad that is held here
{
  const held = { index: 0, connected: true, mapping: 'standard', axes: [0, 0, 0, 0], buttons: BUTTONS.map(() => ({ value: 0 })) }, real = navigator.getGamepads;
  navigator.getGamepads = () => [null, held];
  const input = new Input({ jump: ['Space', 'pad:a'], fire: ['KeyF', 'pad:rt'] }), step = () => { input.read(); const now = [input.pressed('jump'), input.held('jump')]; input.end(); return now; };
  held.buttons[0].value = 1;
  same('input: a button that stays down is pressed once', [step(), step()], [[true, true], [false, true]]);
  same('input: the gamepad was used last', input.used, 'pad');
  held.buttons[0].value = 0;
  same('input: and is up again', step(), [false, false]);
  input.key('Space', true); input.key('Space', false);
  same('input: a key that was down between two steps counts', step(), [true, false]);
  same('input: the keyboard was used last', input.used, 'keys');
  held.axes = [0.15, 0.1, 0, 0]; input.read();
  same('input: an old stick is at rest', input.stick('left'), { x: 0, y: 0 });
  held.axes = [0.8, -0.8, 0, 0]; input.read();
  near('input: a corner is not faster', Math.hypot(...Object.values(input.stick('left'))), 1);
  held.axes = [0, 0, 0.21, 0]; input.read();
  near('input: from the edge of the middle it begins slowly', input.stick('right').x, 0.0133, 0.001);
  input.bind('fire', ['Space']); input.key('Space', true);
  same('input: a key does one thing', [input.held('fire'), input.held('jump')], [true, false]);
  navigator.getGamepads = real;
}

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

// impact
{
same('a look for each level of a fight', WEIGHTS.length, LEVELS.length);
same('a heavier blow never shows less', Object.keys(WEIGHTS[0]).filter(key => WEIGHTS.some((w, i) => i && w[key] < WEIGHTS[i - 1][key])), []);
const flashes = new Flashes(); same('three flashes in a second', [0, 0.1, 0.2, 0.3, 1.05].map(t => flashes.ask(t)), [true, true, true, false, true]);
flashes.on = false; same('and a switch for none', flashes.ask(9), false);
same('a number jumps over its size', [pop(0), Math.round(pop(0.08) * 100), pop(0.3)], [0.4, 135, 1]);
near('all of it at first', fade(0, 1), 1); near('nothing at the end', fade(1, 1), 0);
const paper2 = Object.assign(document.createElement('canvas'), { width: 400, height: 300 }), g = paper2.getContext('2d', { willReadFrequently: true }), drawn = () => g.getImageData(0, 0, 400, 300).data.some(n => n > 0);
for (const kind of ['ring', 'cut', 'focus', 'streaks', 'feet', 'puff', 'hoop', 'ripple', 'roar', 'stone', 'glint']) {
  const marks = new Marks(); g.clearRect(0, 0, 400, 300); marks.add(kind, 200, 150, { size: 0.5 }); marks.step(0.1); marks.draw(g);
  same(`${kind} is seen, and then gone`, [drawn(), (marks.step(2), marks.all.length)], [true, 0]);
}
same('no such mark', (() => { try { new Marks().add('bang', 0, 0); return 'made'; } catch (e) { return e.message; } })(), 'no mark bang');
g.clearRect(0, 0, 400, 300); warn(g, 200, 150, 80, 0.5); same('a sign on the ground', drawn(), true);
same('an impact frame turns around', [0, 1].map(step => impactFrame(g, 400, 300, 200, 150, step)), ['#0a0d0f', '#ffffff']);
}

// light
{
const blue = [100, 200, 255], bright = (g, w, h) => { const d = g.getImageData(0, 0, w, h).data; let sum = 0; for (let i = 0; i < d.length; i += 4) sum += d[i + 2] * d[i + 3] / 255; return sum; };
same('from deep to nearly white', [tone(blue, 0.6), tone(blue, 1)], ['rgba(100,200,255,1)', 'rgba(233,247,255,1)']);
const lamps = new Lamps(); lamps.add(0, 0, blue, 1, 0.5); lamps.add(90, 0, blue, 1, 0.5);
same('the near lamp counts', [lamps.near(80, 0, 100).x, lamps.near(500, 0, 100)], [90, null]); lamps.step(0.6); same('and lamps go out', lamps.all.length, 0);
// A blade that stands, goes a quarter round in 5 of 20 frames, and stands.
const turn = i => Math.PI / 2 * Math.max(0, Math.min(1, (i - 40) / 20)), blade = Array.from({ length: 77 }, (_, i) => [Math.cos(turn(i)) * 20, -80 + Math.sin(turn(i)) * 20, Math.cos(turn(i)) * 60, -80 + Math.sin(turn(i)) * 60]);
const swung = { blade, frames: 20, seconds: 0.6, lands: 14, columns: 1, width: 40, height: 100, foot: [20, 100] };
same('only the fast part is a cut', cutOf(swung).map(n => Math.round(n / 4)), [10, 15]);
same('no trail before it', wayOf(swung, 8, 0, 0, 1), null); near('its end is the tip', wayOf(swung, 15, 0, 0, 1).tip[1], -20, 0.01); near('turned around', wayOf(swung, 15, 0, 0, 1, -1).dots[0][1][0], -60, 1);
same('it goes out', [wayOf(swung, 15, 0, 0, 1).power > wayOf(swung, 17, 0, 0, 1).power, wayOf(swung, 19.9, 0, 0, 1, 1, 0.1)?.power ?? 0], [true, 0]);
const field = Object.assign(document.createElement('canvas'), { width: 200, height: 200 }), g = field.getContext('2d', { willReadFrequently: true });
for (const behind of [true, false]) { g.clearRect(0, 0, 200, 200); drawTrail(g, wayOf(swung, 15, 100, 150, 1), blue, behind); same('the trail is seen', bright(g, 200, 200) > 1000, true); }
const man = Object.assign(document.createElement('canvas'), { width: 40, height: 100 }), m = man.getContext('2d'); m.fillRect(10, 0, 20, 100);
g.clearRect(0, 0, 200, 200); rim(g, man, swung, 0, 100, 150, 1, 1, { x: 200, y: 100, colour: blue, power: 1 }, 100);
const lit = x => g.getImageData(x, 100, 1, 1).data[3] > 0; same('light on the side of the lamp only', [lit(109), lit(100), lit(91)], [true, false, false]);
g.fillStyle = '#000'; g.fillRect(0, 0, 200, 200); new Bloom().draw(g, 200, 200, p => { p.fillStyle = '#fff'; p.fillRect(90, 90, 20, 20); });
const at = x => g.getImageData(x, 100, 1, 1).data[0]; same('it shines over its edge, and less far away', [at(116) > 0, at(116) > at(130), at(190)], [true, true, 0]);
g.fillStyle = '#262626'; g.fillRect(0, 0, 200, 200); new Bloom().draw(g, 200, 200, p => { p.fillStyle = '#262626'; p.fillRect(0, 0, 200, 200); }); same('grey does not', at(100) < 0x26 + 8, true); g.fillStyle = '#000';
g.fillRect(0, 0, 200, 200); glow(g, 100, 100, 50, 50, blue, 1); same('a glow ends', [bright(g, 200, 200) > 0, at(160)], [true, 0]);
const quality = new Quality([1, 0.7, 0.5]), seconds = (n, dt) => { for (let i = 0; i < n / dt; i++) quality.frame(dt); return quality.scale; };
same('smaller when slow, and back after a while', [seconds(1.1, 0.03), seconds(5, 0.016), seconds(8, 0.016)], [0.7, 0.7, 1]);
}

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

// shop: shelves, queue, book
{
  const { put, take, count, space, join, wait, newBook, earn, pay, closeDay, notes, handed } = shop_, slots = [{ item: 'tea', count: 2, room: 4 }, { item: null, count: 0, room: 3 }];
  same('shelf: fills its own slot, then an empty one', [space(slots, 'tea'), put(slots, 'tea', 4), slots.map(it => it.count)], [5, 0, [4, 2]]);
  same('shelf: what does not fit comes back', [put(slots, 'tea', 3), put(slots, 'egg', 1), count(slots, 'tea')], [2, 1, 7]);
  same('shelf: takes no more than there is', [take(slots, 'tea', 9, false), slots.map(it => it.item)], [7, [null, null]]);
  refused('half an egg', () => put(slots, 'egg', 0.5));
  const queue = [];
  same('queue: full is full', ['a', 'b', 'c'].map((id, i) => join(queue, { id, patience: 3 - i }, 2)), [true, true, false]);
  same('queue: who had enough leaves, the others move up', [wait(queue, 2).map(it => it.id), queue.map(it => it.id)], [['b'], ['a']]);
  const book = newBook(50); earn(book, 25, 'sales');
  same('book: every coin has a reason', [pay(book, 80, 'rent'), pay(book, 70, 'rent'), book.money, book.lines], [false, true, 5, { sales: 25, rent: -70 }]);
  same('book: a day ends', [closeDay(book).day, book.day, book.lines, book.past.length], [1, 2, {}, 1]);
  refused('half a coin', () => earn(book, 0.5, 'sales')); refused('a coin less', () => pay(book, -5, 'rent'));
  same('notes', [notes(88, [1, 2, 5, 10, 20, 50]), notes(3, [2]), handed(13, [5, 10, 50])], [[50, 20, 10, 5, 2, 1], null, [13, 15, 20, 50]]);
  // days: a sound stand, and the same with one fault each
  const words = { sound: null, debt: 'the money is -10', clock: 'a loaded game goes on differently', stuck: 'the day does not end', error: 'sell: nobody there', poor: 'the good keeper loses', broken: 'too many cups', free: 'doing nothing pays' };
  const played = runs();
  same('days: finds each fault', played.filter(it => (words[it.fault] ? !it.problems.join().includes(words[it.fault]) : it.problems.length)).map(it => `${it.fault}: ${it.problems}`), []);
  same('days: who does nothing loses the shop', [played[0].keepers.idle.isOver, played[0].keepers.good.days], [true, 10]);
}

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

// puppet: a drawn figure bent anew for every picture of the screen
{
  const picture = document.createElement('canvas'), ink = picture.getContext('2d'); picture.width = 40; picture.height = 20;
  ink.fillStyle = '#f00'; ink.fillRect(0, 0, 20, 20); ink.fillStyle = '#00f'; ink.fillRect(20, 0, 20, 20);
  const square = (x, y) => [x, y, x + 20, y, x, y + 20, x + 20, y + 20].map(n => n * 10), body = square(10, 10), still = Array(16).fill(body);
  const wave = Array.from({ length: 16 }, (_, i) => square(20 + 10 * Math.sin(i / 16 * 2 * Math.PI), 10).map(Math.round));
  const data = { width: 60, height: 40, foot: [30, 40], blade: { part: 1, grip: [0, 0.5], tip: [1, 0.5] },
    moves: [{ name: 'idle', seconds: 2, looped: true, moments: 16 }, { name: 'attack', seconds: 1, looped: false, moments: 2, lands: 0.5 }], parts: [
      { name: 'body', cut: [0, 0, 20, 20], net: [1, 1], ways: [still, [body, body]] },
      { name: 'arm', cut: [20, 0, 20, 20], net: [1, 1], ways: [wave, [square(20, 10), square(40, 10)]] },
    ] };
  const hero = puppet({ data, picture }), x = (...when) => hero.places(...when)[8];
  near('goes through what was kept', x(0.5), 30, 0.01); near('and smoothly between', x(2 * 2.5 / 16), 20 + 10 * Math.sin(2.5 / 16 * 2 * Math.PI), 0.05);
  near('without a jump at the end', x(1.9999), x(0), 0.02); same('what stays stays', Array.from(hero.places(0.7).slice(0, 2)), [10, 10]);
  same('a blow ends and stays there', [x(0, 'attack'), x(1, 'attack'), x(9, 'attack')], [20, 40, 40]);
  same('a soft change between two moves', x(1, 'attack', { from: 'idle', at: 0, share: 0.25 }), 25);
  hero.places(1, 'attack'); same('hand and tip of the weapon', hero.blade(), [[40, 20], [60, 20]]); same('what a move is', hero.moves.attack.lands, 0.5);
  const look = document.createElement('canvas'); look.width = 60; look.height = 40;
  const seen = (seconds, at) => { hero.draw(seconds); const g = look.getContext('2d'); g.clearRect(0, 0, 60, 40); g.drawImage(hero.canvas, 0, 0); return Array.from(g.getImageData(at, 20, 1, 1).data); };
  same('the later part lies in front', [seen(0, 15), seen(0, 25), seen(1.5, 15)], [[255, 0, 0, 255], [0, 0, 255, 255], [0, 0, 255, 255]]);
  same('clear around the figure', [seen(0, 5), seen(0.5, 25)], [[0, 0, 0, 0], [255, 0, 0, 255]]);
  hero.dispose();
  const large = puppet({ data, picture, height: 80 }); same('as large as you ask', [large.canvas.width, large.canvas.height, ...large.foot], [120, 80, 60, 80]); large.dispose();
}

// blade: fire and water follow the way of the blade, and are gone after a while
{
  const picture = document.createElement('canvas'); picture.width = picture.height = 20;
  // An arm of 10 pixels and a blade of 60 turn from straight up to straight ahead in the middle of a second.
  const moments = 31, turned = Array.from({ length: moments }, (_, i) => { const t = Math.min(1, Math.max(0, i / 30 * 3 - 1)), a = t * t * (3 - 2 * t) * Math.PI / 2, [x, y] = [Math.sin(a), -Math.cos(a)], at = (far, aside) => [100 + x * far - y * aside, 100 + y * far + x * aside]; return [...at(10, -4), ...at(70, -4), ...at(10, 4), ...at(70, 4)].map(n => Math.round(n * 10)); });
  const data = { width: 200, height: 160, foot: [100, 150], blade: { part: 0, grip: [0, 0.5], tip: [1, 0.5] }, moves: [{ name: 'idle', seconds: 1, looped: true, moments: 1 }, { name: 'attack', seconds: 1, looped: false, moments, lands: 0.6 }],
    parts: [{ name: 'sword', cut: [0, 0, 20, 20], net: [1, 1], ways: [[turned[0]], turned] }] };
  const hero = puppet({ data, picture }), [from, to] = blowOf(hero, 'attack');
  same('the blow is where the blade is fast', [from > 0.3 && from < 0.45, to > 0.58 && to < 0.72], [true, true]);
  same('no swing without a blow', [blowOf(hero, 'idle'), swingOf(hero, 'attack', from), swingOf(hero, 'attack', to + REST + 0.01)], [null, null, null]);
  const over = swingOf(hero, 'attack', to + 0.1); near('it ends at the tip', over.dots.at(-1)[1][0], 170, 1.5); near('and tells how long it is over', over.age, 0.1);
  same('it stays above the ground', swingOf(hero, 'attack', to, { ground: 60 }).dots.every(dot => dot.every(p => p[1] <= 60)), true);
  for (const kind of ['fire', 'water']) {
    const light = bladeLight({ hero, kind }), look = document.createElement('canvas'); look.width = light.canvas.width; look.height = light.canvas.height; const g = look.getContext('2d');
    const seen = (seconds, seed) => { light.draw(swingOf(hero, 'attack', seconds), { seed }); g.clearRect(0, 0, look.width, look.height); g.drawImage(light.canvas, 0, 0); return g.getImageData(0, 0, look.width, look.height).data; };
    const full = pixels => { let n = 0; for (let i = 3; i < pixels.length; i += 4) n += pixels[i] > 128; return n; }, whole = seen(to, 1), [a, b] = light.foot, at = (x, y) => whole[((y - 150 + b) * look.width + x - 100 + a) * 4 + 3];
    same(`${kind}: on the way of the tip, not at the hand`, [at(147, 53) > 128, at(105, 95)], [true, 0]); same(`${kind}: less and less`, full(whole) > full(seen(to + REST * 0.9, 1)) * 3, true);
    same(`${kind}: each blow is another`, seen(to, 2).some((n, i) => n !== whole[i]), true);
    // Nothing is cut off: no blow touches the border of its canvas.
    const edge = pixels => { let n = 0; for (let i = 0; i < look.width * look.height; i++) if (i < look.width || i >= look.width * (look.height - 1) || i % look.width === 0 || i % look.width === look.width - 1) n = Math.max(n, pixels[i * 4 + 3]); return n; };
    same(`${kind}: whole at its border`, Math.max(...Array.from({ length: 12 }, (_, i) => edge(seen(from + 0.03 + (to + REST - from - 0.04) * i / 11, i)))), 0); light.dispose();
  }
  hero.dispose();
}

// burst: where a blow lands
for (const kind of ['fire', 'water']) for (const low of [false, true]) {
  const burst = hitLight({ size: 60, kind }), look = document.createElement('canvas'), what = `${kind} ${low ? 'on the ground' : 'in the air'}`; look.width = burst.canvas.width; look.height = burst.canvas.height; const g = look.getContext('2d');
  const seen = (age, seed = 1) => { burst.draw(age, { seed, low }); g.clearRect(0, 0, look.width, look.height); g.drawImage(burst.canvas, 0, 0); return g.getImageData(0, 0, look.width, look.height).data; };
  const full = (pixels, from = 0, to = look.height) => { let n = 0; for (let i = from * look.width; i < to * look.width; i++) n += pixels[i * 4 + 3] > 128; return n; };
  const early = seen(0.08), [x, y] = burst.foot;
  same(`${what}: bright in the middle`, early[(Math.round(y - 6) * look.width + Math.round(x)) * 4] > 230, true); same(`${what}: nearly gone at the end`, full(early) > full(seen(LASTS - 0.01)) * 3, true);
  same(`${what}: over`, [burst.draw(LASTS), burst.draw(-0.01), burst.draw(0.1)], [false, false, true]); same(`${what}: each is another`, seen(0.08, 2).some((n, i) => n !== early[i]), true);
  if (low) same(`${what}: stands on it`, full(early, 0, Math.round(y)) > full(early, Math.round(y)) * 2, true);
  const edge = pixels => { let n = 0; for (let i = 0; i < look.width * look.height; i++) if (i < look.width || i >= look.width * (look.height - 1) || i % look.width === 0 || i % look.width === look.width - 1) n = Math.max(n, pixels[i * 4 + 3]); return n; };
  same(`${what}: whole at its border`, Math.max(...Array.from({ length: 40 }, (_, i) => edge(seen(0.02 + i % 10 * 0.06, i)))), 0); burst.dispose();
}

const threw = run => { try { run(); return null; } catch (error) { return error.message; } };

// cards: effects that set off effects
{
  const effects = {
    hit(state, it) { state[it.to] -= it.amount; it.left = state[it.to]; },
    both(_, { amount }) { return [{ do: 'hit', to: 'enemy', amount }, { do: 'hit', to: 'me', amount: 1 }]; },
    heal(state, { amount }) { state.me += amount; },
  };
  const thorns = { on: 'hit', if: (_, it) => it.to === 'me', then: () => [{ do: 'hit', to: 'enemy', amount: 2 }] };
  const rules = resolver({ effects, triggers: state => state.relics, over: state => state.enemy <= 0 });
  const state = { me: 10, enemy: 10, relics: [thorns] }, log = rules(state, [{ do: 'both', amount: 3 }, { do: 'heal', amount: 5 }]);
  same('what an effect sets off comes before what waits', log.map(it => [it.do, it.amount, it.by]), [['both', 3, null], ['hit', 3, 0], ['hit', 1, 0], ['hit', 2, 2], ['heal', 5, null]]);
  same('what came of it is in the log', log.map(it => it.left), [null, 7, 9, 5, null].map(it => it ?? undefined));
  same('the card itself stays as it was', JSON.stringify(thorns.then()), '[{"do":"hit","to":"enemy","amount":2}]');
  same('and the state agrees', [state.me, state.enemy], [14, 5]);
  same('nothing happens after the end', rules({ me: 1, enemy: 3, relics: [] }, [{ do: 'hit', to: 'enemy', amount: 3 }, { do: 'hit', to: 'me', amount: 1 }]).length, 1);
  same('an endless chain is told', threw(() => rules({ me: 1, enemy: 9, relics: [{ on: 'heal', then: () => [{ do: 'heal', amount: 1 }] }] }, [{ do: 'heal', amount: 1 }]))?.startsWith('effects without an end'), true);
  same('an unknown effect is told', threw(() => rules({ relics: [] }, [{ do: 'hti' }])), 'no effect is called hti');

  const piles = { seed: 7, deck: shuffle({ seed: 7 }, Array.from({ length: 12 }, (_, i) => i)), hand: [], used: [] }, copy = structuredClone(piles);
  const turns = its => { const out = []; for (let i = 0; i < 20; i++) { out.push(...drawCards(its, 5)); its.used.push(...its.hand.splice(0)); } return out; };
  const drawn = turns(piles);
  same('a copy goes on with the same luck', turns(copy), drawn);
  same('no card is lost or doubled', [...piles.deck, ...piles.hand, ...piles.used].sort((a, b) => a - b), Array.from({ length: 12 }, (_, i) => i));
  same('five every turn', drawn.length, 100);
  const few = { seed: 1, deck: [1], hand: [], used: [] }; same('an empty deck gives what there is', [drawCards(few, 5), few.hand], [[1], [1]]);
  const full = { seed: 1, deck: [1, 2, 3], hand: [4, 5], used: [] }; same('a full hand takes no more', [drawCards(full, 3, 3).length, full.deck.length], [1, 2]);
  const die = { seed: 3 }, rolls = Array.from({ length: 20000 }, () => roll(die)); near('a fair die', rolls.reduce((a, b) => a + b) / rolls.length, 0.5, 0.01); same('from 0 to below 1', rolls.every(it => it >= 0 && it < 1), true);
  const where = [0, 0, 0, 0], order = { seed: 5 }; for (let i = 0; i < 8000; i++) where[shuffle(order, [0, 1, 2, 3]).indexOf(0)]++; same('a fair shuffle', where.every(it => Math.abs(it - 2000) < 150), true);

  // Bots: "strong" wins 70 of 100, everything else 50.
  const luck = { seed: 11 }, games = Array.from({ length: 2000 }, () => { const cards = ['strong', 'plain', 'dull'].filter(() => roll(luck) < 0.5); return { cards, isWon: roll(luck) < (cards.includes('strong') ? 0.7 : 0.5) }; }), told = worth(games);
  same('finds the strong card, and only that', told.filter(it => it.isSure).map(it => it.name), ['strong']); near('and by how much', told[0].gain, 0.2, 0.06);
  same('one win is no proof', worth([{ cards: ['a'], isWon: true }, { cards: [], isWon: false }])[0].isSure, false);
}

// prove: known facts of known puzzles
{
  const swap = (s, a, b) => { const t = [...s]; [t[a], t[b]] = [t[b], t[a]]; return t.join(''); };
  const slide = s => { const at = s.indexOf('0'), x = at % 3, list = []; if (x) list.push({ name: 'L', state: swap(s, at, at - 1) }); if (x < 2) list.push({ name: 'R', state: swap(s, at, at + 1) }); if (at > 2) list.push({ name: 'U', state: swap(s, at, at - 3) }); if (at < 6) list.push({ name: 'D', state: swap(s, at, at + 3) }); return list; };
  const eight = start => prove({ start, moves: slide, won: s => s === '123456780', same: s => s });
  same('the farthest sliding puzzle takes 31 moves', eight('867254301').way?.length, 31);
  const never = eight('123456870'); same('two tiles swapped: proof that there is no way', [never.way, never.isSure, never.states], [null, true, 181440]);
  same('gives up honestly', prove({ start: '867254301', moves: slide, won: s => s === '123456780', same: s => s, limit: 1000 }), { way: null, isSure: false, states: 1000 });
  same('already won', eight('123456780').way, []);

  // Boxes to push: # wall, . goal. The box may not be pushed into a corner.
  const push = (rows, isCareful) => {
    const wall = (x, y) => rows[y][x] === '#', find = sign => rows.flatMap((row, y) => [...row].flatMap((it, x) => (sign.includes(it) ? [[x, y]] : []))), goals = find('.').map(String), has = (list, x, y) => list.some(b => b[0] === x && b[1] === y);
    return prove({
      start: { me: find('@')[0], boxes: find('$') }, won: s => s.boxes.every(b => goals.includes(String(b))), same: s => `${s.me}|${s.boxes.map(String).sort().join('|')}`,
      moves: s => [['L', -1, 0], ['R', 1, 0], ['U', 0, -1], ['D', 0, 1]].flatMap(([name, dx, dy]) => { const [x, y] = [s.me[0] + dx, s.me[1] + dy]; if (wall(x, y)) return []; const isPushed = has(s.boxes, x, y); if (isPushed && (wall(x + dx, y + dy) || has(s.boxes, x + dx, y + dy))) return []; return [{ name, state: { me: [x, y], boxes: s.boxes.map(b => (b[0] === x && b[1] === y ? [x + dx, y + dy] : b)) } }]; }),
      lost: isCareful ? s => s.boxes.some(([x, y]) => !goals.includes(`${x},${y}`) && (wall(x - 1, y) || wall(x + 1, y)) && (wall(x, y - 1) || wall(x, y + 1))) : undefined,
    });
  };
  const room = ['#######', '#     #', '# $@$ #', '#  .  #', '#   . #', '#######'], [all, less] = [push(room, false), push(room, true)];
  same('knowing corners changes the work, not the answer', [less.way.length === all.way.length, less.states < all.states], [true, true]);
  same('a box in a corner is lost', push(['#####', '#$ @#', '#  .#', '#####'], true), { way: null, isSure: true, states: 1 });

  const four = text => ({ start: text, done: s => !s.includes('0'), choices(s) { const at = s.indexOf('0'), x = at % 4, y = at >> 2, used = new Set(); for (let i = 0; i < 4; i++) { used.add(s[y * 4 + i]); used.add(s[i * 4 + x]); used.add(s[(y & 2) * 4 + (i >> 1) * 4 + (x & 2) + (i & 1)]); } return ['1', '2', '3', '4'].filter(it => !used.has(it)).map(it => s.slice(0, at) + it + s.slice(at + 1)); } });
  same('there are 288 sudokus of 4 by 4', answers({ ...four('0'.repeat(16)), stop: 999 }).found.length, 288);
  same('stops at two', answers(four('0'.repeat(16))).found.length, 2);
  const one = answers(four('1000003000020400')); same('counts the answers of a real one', [one.found, one.isSure], [answers({ ...four('0'.repeat(16)), stop: 999 }).found.filter(it => /^1.....3....2.4..$/.test(it)), true]);
  same('none fits', answers(four('1100000000000000')).found.length > 0 ? 'some' : 'none', 'none');
}

// big: against whole numbers of any length
{
  const dice = random(31), any = () => BigInt(dice.whole(1, 999999)) * 10n ** BigInt(dice.whole(0, 60)), text = n => { const s = String(n < 0n ? -n : n); return `${n < 0n ? '-' : ''}${s[0]}.${s.slice(1, 18)}e${s.length - 1}`; };
  const off = (got, want) => { const b = Big.of(text(want)); return b.m === 0 ? Math.abs(got.m) : got.e === b.e ? Math.abs(got.m - b.m) : Math.abs(got.over(b).number() - 1); };
  let worst = 0, wrong = 0;
  for (let i = 0; i < 3000; i++) { const [a, b] = [any(), any()], [x, y] = [Big.of(text(a)), Big.of(text(b))]; worst = Math.max(worst, off(x.plus(y), a + b), off(x.times(y), a * b)); if (x.compare(y) !== (a < b ? -1 : a > b ? 1 : 0)) wrong++; if (a !== b && x.minus(y).compare(0) !== (a > b ? 1 : -1)) wrong++; }
  near('sums and products', worst, 0, 1e-13); same('order', wrong, 0);
  same('beyond every number', [String(Big.of('1.5e400').times('2e400')), JSON.stringify({ gold: Big.of(1e300).times(1e300) }), Big.of('1e400').number()], [String(Big.of('3e800')), '{"gold":"1e600"}', Infinity]);
  same('saved and read again', Big.of(JSON.parse(JSON.stringify(Big.of('7.25e999')))).compare('7.25e999'), 0);
  same('nothing left', [Big.of(1000).minus(1000).number(), Big.of(5).minus(8).number(), Big.of(0).plus(3).number(), Big.of(5e-324).number()], [0, -3, 3, 5e-324]);
  same('written', [0, 7, 1.5, 950, 999.999, 1000, 1234, 12345, 999999, 1e6, 4.56e13, 1e15, 1e18, 1e93, -2500].map(it => String(Big.of(it))), ['0', '7', '1.5', '950', '999.99', '1.00K', '1.23K', '12.3K', '999K', '1.00M', '45.6T', '1.00aa', '1.00ab', '1.00ba', '-2.50K']);
  same('names never end', String(Big.of(`1e${3 * (5 + 676)}`)), '1.00aaa');
  same('not a number is told', ['x', NaN, Infinity, '1e999e9'].map(it => threw(() => Big.of(it)) !== null), [true, true, true, true]);
  near('a power', Big.of(1.15).power(5000).log10(), 5000 * Math.log10(1.15), 1e-9);
  const cow = { base: 15, growth: 1.15 }; let sum = 0; for (let i = 7; i < 27; i++) sum += 15 * 1.15 ** i; near('twenty at once cost what they cost one by one', price(cow, 7, 20).number() / sum, 1, 1e-12);
  let bad = 0; for (let i = 0; i < 400; i++) { const it = { base: dice.whole(1, 500), growth: 1 + dice.whole(1, 30) / 100 }, owned = dice.whole(0, 300), money = price(it, owned).times(1 + dice() * 1000), n = affordable(money, it, owned); if (n < 1 || !money.isAtLeast(price(it, owned, n)) || money.isAtLeast(price(it, owned, n + 1))) bad++; } same('buys as many as the money pays, and no more', bad, 0);
  same('exactly enough', [affordable(15, cow, 0), affordable(14.99, cow, 0), affordable(100, { base: 10, growth: 1 }, 5)], [1, 0, 10]);
}

// beat: the loudspeaker is the clock
{
  let now = 1000; const audio = { currentTime: 5, getOutputTimestamp: () => ({ contextTime: 4.8, performanceTime: 990 }) }, clock = songClock(audio, { now: () => now });
  same('before the start', clock.at(), -Infinity); same('begins a little later', clock.start(0.1), 5.1);
  near('what is heard now', clock.at(), 4.81 - 5.1, 1e-9); near('a key that went down 6 ms ago', clock.at(994), 4.804 - 5.1, 1e-9);
  clock.late = 0.05; near('a late player', clock.at(), 4.76 - 5.1, 1e-9);
  const old = songClock({ currentTime: 5, outputLatency: 0.03, getOutputTimestamp: () => ({ contextTime: 0, performanceTime: 0 }) }, { now: () => now }); old.start(0); near('a browser without the measure', old.at(), -0.03, 1e-9);

  const song = tempo([{ beat: 0, bpm: 120 }, { beat: 32, bpm: 90 }], 0.25); same('seconds of beats', [song.time(0), song.time(32), song.time(35)], [0.25, 16.25, 18.25]);
  let far = 0; for (let beat = -4; beat < 64; beat += 0.37) far = Math.max(far, Math.abs(song.beat(song.time(beat)) - beat)); near('there and back', far, 0, 1e-9);
  same('a wrong song is told', [threw(() => tempo([{ beat: 1, bpm: 100 }])) !== null, threw(() => tempo([{ beat: 0, bpm: 0 }])) !== null], [true, true]);

  const notes = Array.from({ length: 200 }, (_, i) => ({ time: i * 0.25, lane: i % 4 })), play = error => { const judge = new Judge(notes); for (const { time, lane } of notes) { judge.missed(time); judge.press(time + error, lane); } judge.missed(999); return [judge.score, judge.best, judge.counts.miss]; };
  same('a perfect player', play(0), [1, 200, 0]); near('a player always 80 ms late', play(0.08)[0], 0.6, 1e-9); same('one always 200 ms late', play(0.2), [0, 0, 200]);
  const judge = new Judge([{ time: 1, lane: 0 }, { time: 1.1, lane: 0 }, { time: 1.05, lane: 1 }]);
  same('the wrong lane does nothing', judge.press(1, 2), null); same('too early does nothing', judge.press(0.5, 0), null);
  same('two close notes: the first one first', [judge.press(1.06, 0).note.time, judge.press(1.1, 0).note.time], [1, 1.1]);
  same('a miss ends the combo', [judge.combo, judge.missed(2).length, judge.combo, judge.isOver], [2, 1, 0, true]);
  near('finds how late a player is', lateness([0.11, 0.12, 0.1, 0.13, 0.12, 0.11, 0.4, 0.12]), 0.12, 0.006); same('and says when it cannot tell', [lateness([0.1]), lateness([-0.3, 0.2, 0.1, -0.1, 0.4, 0, 0.25, -0.2])], [null, null]);
  const sent = [], ahead = new Ahead([0, 0.5, 1, 1.5], (time, i) => sent.push(i)); ahead.update(0); ahead.update(0.31); ahead.update(0.4); ahead.update(5); same('every sound once, before its time', sent, [0, 1, 2, 3]);
}

{
  const list = [
    { id: 'volume', group: 'a', form: 'slider', from: 0, to: 100, value: 100 }, { id: 'music', group: 'a', form: 'slider', from: 0, to: 100, value: 50 },
    { id: 'hold', group: 'b', form: 'choice', options: ['Hold', 'Press'], value: 'Hold' }, { id: 'language', group: 'b', form: 'choice', options: ['English', 'Indonesia'], value: 'English' },
    { id: 'jump', group: 'b', form: 'keys', value: ['Space'] }];
  const store = new Map([['old', '{"music": 900, "hold": "Fly", "gone": 1}'], ['broken', '{']]), kept = { getItem: k => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) }, open = key => new Settings(list, { key, store: kept, page: null });
  same('an old save: too much is cut, what is not known is the first value', ['music', 'hold'].map(id => open('old').get(id)), [100, 'Hold']);
  same('a broken save is no crash', open('broken').get('music'), 50);
  const it = open('new'), heard = []; it.on((id, value) => heard.push([id, value])); it.set('jump', ['KeyW']); it.set('language', 'Indonesia');
  same('it is kept', open('new').get('jump'), ['KeyW']); same('it is told', heard[0], ['jump', ['KeyW']]);
  it.reset('b'); same('back to first values, but never the language and never the keys', [it.get('jump'), it.get('language')], [['KeyW'], 'Indonesia']);
  near('half is a quarter for the ear', it.loudness('music'), 0.25, 1e-9); it.set('volume', 0); same('no volume is silence', it.loudness('music'), 0);
  let refused = 0; for (const bad of [() => it.set('hold', 'Fly'), () => it.set('volume', NaN), () => it.get('nope')]) try { bad(); } catch { refused++; }
  same('nonsense is refused', refused, 3);
  it.set('volume', 80); it.attempt('volume', 10, 0.02); const keep = it.attempt('music', 20, 0.02); keep(); await new Promise(done => setTimeout(done, 120));
  same('goes back by itself unless it is confirmed', [it.get('volume'), it.get('music')], [80, 20]);
}

{
  const list = [{ id: 'mode', group: 'a', form: 'choice', options: ['a', 'b', 'c'], value: 'a' }, { id: 'jump', group: 'a', form: 'keys', value: ['KeyW'] }], kept = new Map(), store = { getItem: it => kept.get(it) ?? null, setItem: (it, to) => kept.set(it, to) };
  const all = new Settings(list, { store, page: null }), saved = () => JSON.parse(kept.get('settings')).mode; all.set('jump', ['KeyZ']);
  all.attempt('mode', 'b', 0.01); all.attempt('mode', 'c', 0.03); same('what is tried is not kept', saved(), 'a'); await new Promise(done => setTimeout(done, 80)); same('tried twice, back to the first', [all.get('mode'), saved()], ['a', 'a']);
  const sure = all.attempt('mode', 'b', 0.02); sure(); await new Promise(done => setTimeout(done, 50)); same('said yes to', [all.get('mode'), saved()], ['b', 'b']); all.attempt('mode', 'c', 0.02); all.set('mode', 'a'); await new Promise(done => setTimeout(done, 50)); same('a choice ends the try', all.get('mode'), 'a');
  all.set('mode', 'c'); all.attempt('mode', 'b', 0.02); all.reset('a'); await new Promise(done => setTimeout(done, 50)); same('and so do the first values', all.get('mode'), 'a');
  try { all.attempt('mode', 'x', 0.01); } catch { /* not one of them */ } all.set('mode', 'c'); await new Promise(done => setTimeout(done, 40)); same('nonsense tries nothing', all.get('mode'), 'c'); all.reset('a'); same('keys stay', [all.get('mode'), all.get('jump')], ['a', ['KeyZ']]);
}

{
  const sword = { id: 's', name: 'Sword', kind: 'weapon', rarity: 1, level: 2, price: 90, stats: { attack: 12, luck: 2 } }, old = { id: 'o', name: 'Old', kind: 'weapon', rarity: 0, price: 10, stats: { attack: 9, speed: 3 } }, food = { id: 'f', name: 'Food', kind: 'use', rarity: 0, price: 5, stats: {}, count: 2 };
  const hero = { money: 100, room: 3, bag: [], worn: { weapon: old }, points: 2, learned: {} }, kinds = ['weapon', 'ring'];
  same('what changes, the most first', gear.compare(old, sword).map(it => [it.stat, it.by]), [['attack', 3], ['speed', -3], ['luck', 2]]);
  same('an arrow up only when nothing is lost', [gear.verdict(old, sword), gear.verdict(null, sword), gear.verdict(sword, sword), gear.verdict(sword, { stats: { attack: 1 } })], ['mixed', 'better', 'same', 'worse']);
  same('the same thing goes on its pile', [gear.add(hero, food), gear.add(hero, { ...food, id: 'f2' }), hero.bag.length, hero.bag[0].count], [null, null, 1, 4]);
  gear.add(hero, sword); gear.add(hero, { ...sword, id: 's2' }); same('a full bag takes nothing more', gear.add(hero, { ...sword, id: 's3' }), 'full');
  same('too high a level', gear.wear(hero, 's', kinds, 1), 'level'); same('food is not worn', gear.wear(hero, 'f', kinds, 9), 'slot');
  same('worn with a full bag: they change places', [gear.wear(hero, 's', kinds, 2), hero.worn.weapon.id, hero.bag.map(it => it.id)], [null, 's', ['f', 'o', 's2']]);
  same('no room to take it off', gear.takeOff(hero, 'weapon'), 'full'); same('from everything worn', gear.total(hero, 'attack', 5), 17);
  same('one of the pile', [gear.takeOut(hero, 'f').count, hero.bag[0].count], [1, 3]); gear.sort(hero, 'rarity'); same('sorted when asked', hero.bag.map(it => it.id), ['s2', 'f', 'o']);
  const was = hero.money; gear.sell(hero, 's2'); same('sold for a quarter', hero.money - was, 22); same('buying and selling makes no money', gear.worth(sword) < sword.price, true);
  { const many = { ...food, id: 'm', name: 'Arrow', price: 25, count: 5 }, poor = { money: 130, room: 9, bag: [], worn: {} }; gear.buy(poor, many); for (let i = 0; i < 5; i++) gear.sell(poor, 'm'); same('a pile sold one by one makes no money', poor.money, 35); }
  same('too dear', gear.buy(hero, { ...sword, price: 999 }), 'money'); same('bought', [gear.buy(hero, { ...sword, id: 'n' }), hero.money], [null, 32]);
  const tree = [{ id: 'a', most: 2 }, { id: 'b', needs: ['a'], cost: 2 }, { id: 'c', level: 5 }];
  same('first the one before it', gear.learn(tree, hero, 'b', 9), 'needs'); same('learned', [gear.learn(tree, hero, 'a', 9), hero.points, hero.learned.a], [null, 1, 1]); same('too few points', gear.learn(tree, hero, 'b', 9), 'points'); same('not yet', gear.learn(tree, hero, 'c', 4), 'level');
  gear.learn(tree, hero, 'a', 9); same('no more than there is', gear.learn(tree, hero, 'a', 9), 'full'); gear.forget(tree, hero); same('all points come back', [hero.points, hero.learned], [2, {}]);
  same('a save is plain data', JSON.parse(JSON.stringify(hero)), hero);
}

{
  const own = { wide: 4, high: 2, items: [] }, gun = { id: 'g', kind: 'gun', size: [3, 1] }, long = { id: 'l', kind: 'pipe', size: [2, 1] };
  same('it lies where there is room', [packing.add(own, gun), own.items[0].x, own.items[0].y], [null, 0, 0]); packing.add(own, { id: 'b', kind: 'box', size: [2, 1] }); same('no room left for two', packing.add(own, { ...long, size: [2, 2] }), 'full');
  same('nothing on top of another', [packing.move(own, 'b', 0, 0), packing.move(own, 'b', 9, 0), packing.move(own, 'b', 2, 1)], ['taken', 'taken', null]);
  const tall = { wide: 2, high: 3, items: [{ id: 'a', kind: 'x', size: [1, 3], x: 0, y: 0 }] }; same('it is turned to fit', [packing.add(tall, { id: 'c', kind: 'y', size: [3, 1] }), tall.items[1].turned], [null, true]);
  const pile = { wide: 1, high: 2, items: [] }; packing.add(pile, { id: 'p', kind: 'shell', size: [1, 1], most: 6, count: 4 }); same('all of it or nothing', [packing.add(pile, { id: 'q', kind: 'shell', size: [1, 1], most: 6, count: 5 }), packing.count(pile, 'shell'), packing.add(pile, { id: 'r', kind: 'shell', size: [1, 1], most: 6, count: 5 }), packing.count(pile, 'shell')], [null, 9, 'full', 9]);
  same('spent from the smallest pile', [packing.spend(pile, 'shell', 4), packing.count(pile, 'shell'), packing.spend(pile, 'shell', 99)], [4, 5, 5]);
  const mix = { wide: 2, high: 1, items: [] }; packing.add(mix, { id: '1', kind: 'herb', size: [1, 1] }); packing.add(mix, { id: '2', kind: 'oil', size: [1, 1] }); const big = [{ of: ['oil', 'herb'], gives: { kind: 'kit', size: [3, 1] } }]; same('too large: nothing has happened', [packing.combine(mix, '1', '2', big), mix.items.length, packing.combine(mix, '1', '1', big)], ['full', 2, 'useless']); big[0].gives.size = [2, 1]; same('two become one', [packing.combine(mix, '1', '2', big), mix.items.map(it => it.kind)], [null, ['kit']]);
}
{
  const heat = new Heat(); heat.crime(1); same('one star', heat.stars, 1); heat.crime(1); heat.crime(0.3); same('the same blow counts once', heat.stars, 1); for (let i = 0; i < 60; i++) heat.step(1 / 60, true); heat.crime(3.6); same('and then more', heat.stars, 3); for (let i = 0; i < 600; i++) heat.step(1 / 60, true); same('seen, it stays', [heat.stars, heat.isHidden], [3, false]); for (let i = 0; i < 60 * 16; i++) heat.step(1 / 60, false); same('out of sight it ends', heat.stars, 0);
  same('up, right, down, left', [[0, -1], [1, 0], [0, 1], [-1, 0]].map(it => sliceOf(...it, 4)), [0, 1, 2, 3]);
  const grid = { pitch: 60, blocks: 6 }; same('straight on in the same street', wayInCity(grid, { x: 240, z: 120 }, { x: 240, z: 93 }), [[240, 120], [240, 93]]); same('no way back and forth', wayInCity(grid, { x: 124, z: 214 }, { x: 240, z: 93 }), [[120, 214], [120, 180], [240, 180], [240, 93]]);
}
{
  const legs = { id: 'l', slot: 'legs', weight: 0, power: 10, carry: 30, stats: { speed: 9 } }, core = { id: 'c', slot: 'core', weight: 10, power: -40, stats: { armour: 5 } }, arm = (id, weight, power, damage) => ({ id, slot: 'arm', weight, power, stats: { damage } }), own = { legs, core, left: arm('a', 5, 5, 3), right: arm('b', 5, 5, 3) };
  same('it says why not', [rigging.refuse(own, 'left', arm('h', 16, 1, 9)), rigging.refuse(own, 'left', arm('p', 1, 26, 9)), rigging.refuse(own, 'head', arm('x', 1, 1, 1)), rigging.refuse(own, 'left', arm('o', 15, 25, 9))], ['weight', 'power', 'slot', null]); same('and leaves it as it was', [rigging.fit(own, 'left', arm('h', 16, 1, 9)), own.left.id], ['weight', 'a']); same('what changes, the most first', rigging.changes(own, 'left', arm('o', 15, 25, 9))[0], { stat: 'damage', now: 6, then: 12, by: 6 });
  const market = { offers: [{ kind: 'ore', count: 2, price: 12 }, { kind: 'ore', count: 3, price: 10 }], past: { ore: [10] } }, purse = { money: 60, goods: {} }; same('the cheapest first', trade.quote(market.offers, 'ore', 4), 42); same('bought', [trade.buy(market, purse, 'ore', 4), purse.money, purse.goods.ore, market.offers.length], [null, 18, 4, 1]); same('no more than there is, or than I have', [trade.buy(market, purse, 'ore', 2), trade.offer(market, purse, 'ore', 5, 1)], ['few', 'few']); same('the fee goes at once', [trade.offer(market, purse, 'ore', 4, 50), purse.money, purse.goods.ore], [null, 8, 0]);
  const land = sectors({ rings: 1, owner: (q, r) => (r > 0 ? 'iron' : 'wild') }); same('seven places, two are ours', [land.list.length, land.list.filter(it => it.owner === 'iron').length, land.next(land.by.get('0,0')).length, land.isFront(land.by.get('0,0')), land.isFront(land.by.get('1,-1'))], [7, 2, 6, true, false]);
  const fight = () => { const war = new War({ places: [{ id: 'A', x: 0, z: 0 }], bases: { iron: [0, 60], light: [-60, -30], wild: [60, -30] }, each: 8, lasts: 60 }), seen = { shot: 0, fell: 0, taken: 0, won: 0 }; for (let i = 0; i < 60 * 61; i++) for (const it of war.step(1 / 60)) for (const k in seen) if (it[k]) seen[k]++; return [war, seen]; }, [war, seen] = fight(); same('they shoot, fall, take the place, and it ends once', [seen.shot > 50, seen.fell > 5, seen.taken > 0, seen.won, war.men.every(it => Number.isFinite(it.x + it.z + it.turn))], [true, true, true, 1, true]); same('the same dice, the same war', fight()[0].score, war.score);
}
{
  const mix = { wide: 4, high: 1, items: [] }, mixes = [{ of: ['oil', 'herb'], gives: { kind: 'kit', size: [1, 1] } }]; packing.add(mix, { id: 'a', kind: 'oil', size: [1, 1], most: 3, count: 2 }); packing.add(mix, { id: 'b', kind: 'herb', size: [1, 1], most: 3, count: 2 }); packing.combine(mix, 'a', 'b', mixes); packing.combine(mix, 'a', 'b', mixes); same('no name twice', new Set(mix.items.map(it => it.id)).size, 2);
  const market = { offers: [{ kind: 'ore', count: 5, price: 9 }], past: { ore: [9] } }, purse = { money: 100, goods: { ore: 10 } }; same('nothing from nothing', [trade.offer(market, purse, 'ore', -5, 100), trade.offer(market, purse, 'ore', 2, -1), trade.offer(market, purse, 'ore', 0.5, 10), trade.buy(market, purse, 'ore', 0), trade.buy(market, purse, 'ore', -3), purse.money, purse.goods.ore], ['few', 'few', 'few', 'few', 'few', 100, 10]);
  trade.offer(market, purse, 'ore', 10, 8); same('nobody buys his own', trade.quote(market.offers, 'ore', 5), 45); const mine = market.offers.find(it => it.isMine); trade.takeBack(market, purse, mine); trade.takeBack(market, purse, mine); same('back once, without the fee', [purse.goods.ore, purse.money, market.offers.length], [10, 96, 1]); trade.offer(market, purse, 'ore', 10, 8); const again = market.offers.find(it => it.isMine); trade.sold(market, purse, again); trade.sold(market, purse, again); same('paid once', [purse.money, purse.goods.ore], [172, 0]);
  const heat = new Heat(); heat.crime(0.45); heat.crime(4.5); same('the worst counts', heat.stars, 3);
  const steps = hz => { const count = due(); let sum = 0; for (let i = 1; i <= hz * 2; i++) sum += count(i * 1000 / hz); return sum; }; same('the same speed on every screen', [30, 60, 90, 120, 144].map(hz => Math.abs(steps(hz) - 120) <= 2), Array(5).fill(true)); const count = due(); count(0); same('after a pause it goes on', count(60000), 4);
}
{ // the mouse: a menu lets it go, the first Escape opens the menu. A browser without a window keeps no mouse, so it is played here
  const canvas = document.createElement('canvas'), turned = []; let inside = null, scene = 'play', lost = 0; const tell = it => { inside = it; document.dispatchEvent(new Event('pointerlockchange')); };
  Object.defineProperty(document, 'pointerLockElement', { get: () => inside, configurable: true }); document.exitPointerLock = () => tell(null); canvas.requestPointerLock = () => tell(canvas); const push = () => document.dispatchEvent(new MouseEvent('mousemove', { movementX: 3 }));
  const mouse = new Mouse(canvas, { move: dx => turned.push(dx), isPlaying: () => scene === 'play', lost: () => { lost++; scene = 'menu'; } }); push(); mouse.keep(); push(); scene = 'menu'; mouse.free(); push(); same('a menu lets it go', [turned.length, inside, lost], [1, null, 0]); scene = 'play'; mouse.again(); same('and back after it', inside === canvas, true); tell(null); same('Escape opens the menu once', [lost, scene], [1, 'menu']);
  delete document.pointerLockElement; delete document.exitPointerLock;
  const chosen = [], wheel = new Wheel(document.body, { items: () => ['a', 'b', 'c', 'd'].map(id => ({ id, name: id })), choose: id => chosen.push(id) }); wheel.root.style.cssText = 'position:fixed;left:0;top:0;width:200px;height:200px'; const up = (x, y) => { wheel.open(); wheel.root.dispatchEvent(new PointerEvent('pointerup', { clientX: x, clientY: y })); }; up(100, 100); up(100, 700); same('beside the ring nothing is chosen', [chosen, wheel.isOpen], [[], false]); up(170, 100); same('on it, that one', chosen, ['b']); wheel.root.remove();
}
{ // what a place lays on its things lies there at once, and a slow machine is not late
  const page = it => { it.append(Object.assign(document.createElement('button'), { className: 'mark', textContent: 'x' })); }, seen = [], place = { views: { a: [0, 0], b: [1, 0] }, paint: (pen, w, h, [at]) => { seen.push(at); document.querySelectorAll('.mark').forEach(it => { it.style.left = '7px'; }); } };
  const screens = new Screens(document.body, { place, tabs: [{ id: 'a', name: 'A', icon: 'bag', draw: page }, { id: 'b', name: 'B', icon: 'bag', draw: page }] }); screens.open('a'); screens.show('b'); same('on its way', screens.root.hasAttribute('data-walks'), true); same('laid at once', document.querySelector('.mark').style.left, '7px'); const until = performance.now() + 900; while (performance.now() < until); screens.draw(); same('one slow picture later the camera is there', [seen.at(-1) > 0.99, screens.root.hasAttribute('data-walks')], [true, false]); screens.shut(); screens.remove();
}
{ // names and signs from another player are never HTML
  const evil = 'x)"><img src=x onerror="window.evil=1">', el = () => document.body.appendChild(document.createElement('div')), all = [el(), el(), el()]; widgets.effects()(all[0], [{ id: 'a', icon: evil, left: 1, of: 2 }]); widgets.team()(all[1], [{ id: 'b', icon: evil, name: evil, health: 1 }]); widgets.hotbar()(all[2], [{ id: 'c', icon: evil, key: evil }]); await new Promise(done => setTimeout(done, 30)); same('no HTML from a name', [all.map(it => it.querySelectorAll('img').length), window.evil], [[0, 0, 0], undefined]); all.forEach(it => it.remove());
}

{
  // The parts that play already: whoever pays attention gets more than any habit, and nobody gets nothing.
  for (const [part, { nothing, fixed, clever }] of Object.entries(habits())) {
    same(`${part}: doing nothing gives nothing`, nothing, 0);
    for (const [habit, got] of Object.entries(fixed)) same(`${part}: ${habit} gets ${got}, clever ${clever}`, clever > got * 1.2, true);
  }
}

Object.assign(window.game, { scene: 'done', state: { checks, failures } });
over();
