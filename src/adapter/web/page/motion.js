// Looks at everything that moves, every step, and says what no player should see: things that jump, rush, sit
// in each other, blink, tremble or fall out of the world. Runs inside the function that page.js closes.

/** Limits. The game's own movement is the measure wherever it can be, as games differ in size and speed. */
const MOTION = {
  jump: { times: 4, sizes: 0.35 }, // so many times the steps before and after; this part of its own size
  elsewhere: 5, // sizes: further than this it was put somewhere, as at a new start. Told, but no mistake
  rush: { times: 4, sizes: 2, steps: 3, known: 30 }, // against the fast steps of its kind, of which so many are needed; a dash is about three times a walk
  inside: { widths: 0.25, steps: 30 }, // `wide` is how wide it stands on the ground. Half its height above another is on top of it, not in it
  gone: 2, // steps out of sight; a hero that blinks when hurt is gone for longer
  tremble: { steps: 6, sizes: 0.01 },
  turn: { angle: Math.PI / 2, within: 10, times: 3 },
  feet: { low: 0.12, least: 20, slip: 0.35, off: 0.25, way: 0.5 }, // on the ground: in the lowest part of its own lift; steps; share of the way; how far apart both speeds are; sizes it must have gone
  flash: { wide: 48, high: 27, change: 60, blocks: 13 }, // 1 % of the picture
  most: 20_000 * 60, // positions kept
};

/** One recording. `things` gives what can be seen now: { key, name, kind, size, high, wide, solid, x, y, z, turn, parent }, and `feet` [{ x, y, z }] of a figure with bones. */
function newMotion(things, picture) {
  const tracks = new Map(), flashes = [];
  let step = 0, kept = 0, full = false, before = null, last = null;

  function lookAtPicture() {
    const { wide, high, change, blocks } = MOTION.flash, now = picture(wide, high);
    if (before && last && now) {
      const spot = [];
      for (let i = 0; i < wide * high; i++) {
        const far = (a, b) => Math.max(...[0, 1, 2].map(c => Math.abs(a[i * 4 + c] - b[i * 4 + c])));
        if (far(last, before) > change && far(last, now) > change && far(before, now) < change / 3) spot.push(i);
      }
      if (spot.length >= blocks) {
        const mean = f => spot.reduce((sum, i) => sum + f(i), 0) / spot.length;
        flashes.push({ step: step - 1, part: spot.length / (wide * high), x: mean(i => i % wide + 0.5) / wide, y: mean(i => Math.floor(i / wide) + 0.5) / high });
      }
    }
    [before, last] = [last, now];
  }

  return {
    look() {
      step++;
      if (picture) lookAtPicture();
      if (full) return;
      for (const it of things()) {
        let track = tracks.get(it.key);
        if (!track) tracks.set(it.key, track = { ...it, from: step, at: [], gaps: [], moved: false });
        const old = track.at.at(-1), next = { step, x: it.x, y: it.y, z: it.z, turn: it.turn };
        if (!track.moved && old && Math.hypot(it.x - old.x, it.y - old.y, it.z - old.z) > 1e-6) track.moved = true;
        if (old && old.step < step - 1) track.gaps.push({ step: old.step, long: step - old.step - 1 });
        // What has never moved needs its last place only.
        if (!track.moved && old) track.at[0] = next;
        else { track.at.push(next); kept++; }
        track.size = Math.max(track.size, it.size);
        if (it.feet) (track.walk ??= []).push({ step, x: it.x, y: it.y, z: it.z, feet: it.feet });
      }
      full = kept > MOTION.most;
    },
    end: floor => ({ steps: step, full, ...judge([...tracks.values()], step, floor), flashes }),
  };
}

const quantile = (list, part) => (list.length ? list.toSorted((a, b) => a - b)[Math.min(list.length - 1, Math.floor(list.length * part))] : 0);

function judge(tracks, steps, floor) {
  const found = [], elsewhere = [], moving = tracks.filter(t => t.moved), byKey = new Map(tracks.map(t => [t.key, t]));
  // A hand moves because its owner does. Only the owner is judged.
  const owned = t => { for (let p = t.parent; p !== undefined; p = byKey.get(p)?.parent) if (byKey.get(p)?.moved) return true; return false; };
  const actors = moving.filter(t => !owned(t) && t.size > 0);
  const when = n => `step ${n} (${(n / 60).toFixed(2)} s)`, say = n => (Math.abs(n) >= 100 ? n.toFixed(0) : Number(n.toFixed(2)));
  const place = p => `(${[p.x, p.y, p.z].map(say).join(', ')})`;
  const add = (kind, track, at, text) => {
    const same = found.find(f => f.kind === kind && f.track.kind === track.kind);
    if (same) { same.more++; return; }
    found.push({ kind, track, at, text, more: 0 });
  };

  for (const t of actors) {
    t.pace = t.at.slice(1).map((p, i) => { const o = t.at[i]; return { from: o, to: p, far: p.step === o.step + 1 ? Math.hypot(p.x - o.x, p.y - o.y, p.z - o.z) : null }; });
  }
  // Where one of its kind was a step ago: the pictures changed places, as when a list gets shorter. Nobody sees a jump.
  const tookPlace = (t, { from, to }) => actors.some(o => o !== t && o.kind === t.kind && o.at.some(p => p.step === from.step && Math.hypot(p.x - to.x, p.y - to.y, p.z - to.z) < t.size * MOTION.jump.sizes));
  for (const t of actors) {
    const { pace, size } = t, far = i => pace[i]?.far ?? 0, rushed = new Set();
    // Rush: a run of steps far faster than its kind ever is.
    const others = actors.filter(o => o.kind === t.kind).flatMap(o => o.pace.map(p => p.far)).filter(d => d > size * 1e-3), median = quantile(others, 0.5);
    for (let i = 0; i < pace.length; i++) {
      let end = i;
      while (far(end) > median * MOTION.rush.times && far(end) > size * 0.05) end++;
      // From end to end: what trembles goes nowhere.
      const long = end - i, a = pace[i].from, b = pace[Math.max(i, end - 1)].to, way = Math.hypot(b.x - a.x, b.y - a.y, b.z - a.z);
      if (long >= MOTION.rush.steps && way > size * MOTION.rush.sizes) {
        const run = new Set(pace.slice(i, end).map(p => p.far)), usual = quantile(others.filter(d => !run.has(d)), 0.95);
        if (others.length - long >= MOTION.rush.known && way / long > usual * MOTION.rush.times) {
          add('rush', t, pace[i].from.step, `${t.name} rushes ${say(way)} from ${place(pace[i].from)} to ${place(pace[end - 1].to)} in ${long} steps, ${say(way / long / usual)} times its fastest: should it be there at once, or hidden on the way?`);
          for (let k = i; k < end; k++) rushed.add(k);
        }
      }
      i = Math.max(i, end);
    }
    // Jump: one or two steps far longer than those before and after.
    for (let i = 0; i < pace.length; i++) {
      if (rushed.has(i) || pace[i].far === null) continue;
      for (const long of [1, 2]) {
        const near = Math.max(far(i - 2), far(i - 1), far(i + long), far(i + long + 1)), least = Math.min(...Array.from({ length: long }, (_, k) => far(i + k)));
        if (least > near * MOTION.jump.times && least > size * MOTION.jump.sizes) {
          if (tookPlace(t, pace[i])) break;
          if (far(i) > size * MOTION.elsewhere) { elsewhere.push(`${t.name} at step ${pace[i].from.step} from ${place(pace[i].from)} to ${place(pace[i].to)}`); break; }
          add('jump', t, pace[i].from.step, `${t.name} jumps ${say(far(i))} in one step, from ${place(pace[i].from)} to ${place(pace[i].to)}; the steps around it are ${say(near)} or less`);
          i += long - 1;
          break;
        }
      }
    }
    // Tremble: back and forth, step after step.
    let turns = 0;
    for (let i = 1; i < pace.length; i++) {
      const a = pace[i - 1], b = pace[i], back = (a.to.x - a.from.x) * (b.to.x - b.from.x) + (a.to.y - a.from.y) * (b.to.y - b.from.y) + (a.to.z - a.from.z) * (b.to.z - b.from.z) < 0;
      turns = back && Math.min(far(i - 1), far(i)) > size * MOTION.tremble.sizes ? turns + 1 : 0;
      if (turns === MOTION.tremble.steps) add('tremble', t, a.from.step - turns + 1, `${t.name} trembles: it goes back and forth every step at ${place(b.to)}`);
    }
    // Turning round and back again.
    const flips = [];
    t.at.forEach((p, i) => { const o = t.at[i - 1]; if (o?.turn && p.turn && p.step === o.step + 1 && 2 * Math.acos(Math.min(1, Math.abs(p.turn.reduce((sum, v, k) => sum + v * o.turn[k], 0)))) > MOTION.turn.angle) flips.push(p.step); });
    const quick = flips.findIndex((s, i) => flips[i + MOTION.turn.times - 1] - s <= MOTION.turn.within * (MOTION.turn.times - 1));
    if (quick >= 0) add('turn', t, flips[quick], `${t.name} turns round again and again: ${MOTION.turn.times} times in ${flips[quick + MOTION.turn.times - 1] - flips[quick] + 1} steps`);
    const lost = floor !== null && t.at.find(p => p.y < floor - Math.max(size, 1));
    if (lost) add('fall', t, lost.step, `${t.name} is at ${place(lost)}, under everything else: it fell out of the world`);
  }
  // Feet that slide: the one on the ground should stay where it is while the body goes on.
  for (const t of tracks) {
    if (!t.walk) continue;
    const tall = Math.max(t.size, byKey.get(t.parent)?.size ?? 0), count = t.walk[0].feet.length;
    const down = Array.from({ length: count }, (_, i) => { const lifts = t.walk.map(p => p.feet[i].y - p.y), low = quantile(lifts, 0.02); return low + Math.max(tall * 0.002, (quantile(lifts, 0.98) - low) * MOTION.feet.low); });
    const legs = []; // how far the legs alone would have carried it, step by step
    let far = 0, body = 0, slip = 0;
    for (let k = 1; k < t.walk.length; k++) {
      const a = t.walk[k - 1], b = t.walk[k], dx = b.x - a.x, dz = b.z - a.z, way = Math.hypot(dx, dz);
      if (b.step !== a.step + 1 || way < tall * 1e-3 || way > tall * MOTION.jump.sizes) continue;
      far += way;
      for (let i = 0; i < count; i++) {
        if (a.feet[i].y - a.y > down[i] || b.feet[i].y - b.y > down[i]) continue;
        const fx = b.feet[i].x - a.feet[i].x, fz = b.feet[i].z - a.feet[i].z;
        body += way; slip += Math.hypot(fx, fz);
        legs.push(way - (fx * dx + fz * dz) / way);
      }
    }
    if (legs.length < MOTION.feet.least || far < tall * MOTION.feet.way || slip < body * MOTION.feet.slip) continue;
    const speed = body / legs.length * 60, own = quantile(legs, 0.5) * 60; // the middle: a foot that lifts already is no measure
    if (Math.abs(speed - own) < speed * MOTION.feet.off) continue; // the clip itself is loose: no speed makes that better
    add('feet', t, t.walk[0].step, `the feet of ${t.name} slide: the body goes ${say(speed)} a second, and the legs ${own < speed * 0.1 ? 'do not walk' : `walk ${say(own)}. Play the clip ${say(speed / own)} times as fast, or move the body at ${say(own)}`}`);
  }
  // Blink: also for what stands still. Its parts go with it, so only the outermost is named.
  for (const t of tracks) {
    const gaps = t.gaps.filter(g => g.long <= MOTION.gone);
    t.blinks = gaps.map(g => g.step).join();
    if (gaps.length && byKey.get(t.parent)?.blinks !== t.blinks) {
      add('blink', t, gaps[0].step + 1, `${t.name} is gone for ${gaps[0].long} step${gaps[0].long > 1 ? 's' : ''} and back again${gaps.length > 1 ? `, ${gaps.length} times` : ''}`);
    }
  }
  // Inside each other: two of a kind in one spot. A label on its owner is of another kind.
  const solid = tracks.filter(t => t.solid && !owned(t)), places = new Map(solid.map(t => [t, new Map(t.at.map(p => [p.step, p]))]));
  const placeAt = (t, n) => (t.moved ? places.get(t).get(n) : n >= t.from ? t.at[0] : undefined);
  solid.forEach((one, i) => solid.slice(i + 1).forEach(two => {
    if (one.kind !== two.kind || !(one.moved || two.moved)) return;
    const [a, b] = one.moved ? [one, two] : [two, one], size = Math.min(a.size, b.size), wide = Math.min(a.wide, b.wide), high = Math.min(a.high ?? size, b.high ?? size);
    let long = 0, most = 0, start = 0, best = null;
    for (const p of a.at) {
      const q = placeAt(b, p.step);
      const off = q && Math.hypot(p.x - q.x, p.z - q.z);
      long = q && off < wide * MOTION.inside.widths && Math.abs(p.y - q.y) < high / 2 ? long + 1 : 0;
      if (long === 1) start = p.step;
      if (long > most) { most = long; best = { start, p, off }; }
    }
    if (most >= MOTION.inside.steps) add('inside', a, best.start, `${a.name} and ${b.name} are in the same spot for ${most} steps, ${say(best.off)} apart, at ${place(best.p)}`);
  }));
  return {
    actors: actors.length,
    elsewhere,
    findings: found.sort((a, b) => a.at - b.at).map(f => `${when(f.at)}: ${f.text}${f.more ? ` (and ${f.more} more like it)` : ''}`),
  };
}
