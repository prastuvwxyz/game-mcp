// Fire or water that follows a real blade, drawn anew for every picture of the screen. The blade is that of a figure from `puppet.js`.

/** One vertex: place, how far along the swing (0 where it began, 1 at the blade), across it (0 hand, 1 tip), length of the way back to the blade in blades. */
/** Seconds until the last of it is gone. */
export const REST = 0.36;
const EACH = 5, STEPS = 72, ROWS = 12, INSIDE = -0.15, OUTSIDE = 1.8;

/** The part of a move in which the blade is fast, in seconds: from, to. Null without a blow. */
export function blowOf(hero, name) {
  const move = hero.moves[name], cuts = hero.blows ??= {};
  if (name in cuts) return cuts[name];
  if (!move.lands || !hero.blade()) return cuts[name] = null;
  const steps = Math.ceil(move.seconds * 120), tips = Array.from({ length: steps + 1 }, (_, i) => { hero.places(i / steps * move.seconds, name); return hero.blade()[1]; });
  const pace = tips.map((p, i) => i ? Math.hypot(p[0] - tips[i - 1][0], p[1] - tips[i - 1][1]) : 0), lands = Math.round(move.lands * steps);
  // Close to the blow: drawing back can be as fast.
  const early = Math.max(0, lands - 18), near = pace.slice(early, lands + 9), most = Math.max(...near);
  let from = early + near.indexOf(most), to = from;
  while (from > 0 && pace[from - 1] > most * 0.2) from--;
  while (to < steps && pace[to + 1] > most * 0.1) to++;
  return cuts[name] = [from, to].map(n => n / steps * move.seconds);
}

/**
 * The way of the blade up to `seconds` of a move, in pixels of `hero.canvas`: `dots` of hand and tip, oldest first; `age` is how long the swing is over.
 * Null before the blow, and `REST` seconds after it; until then it may be asked although the figure does something else already.
 * `ground`: it runs along it and not through it; Infinity in the air. Ask before `hero.draw`: it asks the figure for earlier moments.
 */
export function swingOf(hero, name, seconds, { ground = hero.foot[1] } = {}) {
  const cut = blowOf(hero, name);
  if (!cut || seconds <= cut[0] + 0.01 || seconds > cut[1] + REST) return null;
  const to = Math.min(seconds, cut[1]);
  const dots = Array.from({ length: STEPS + 1 }, (_, i) => { hero.places(cut[0] + (to - cut[0]) * i / STEPS, name); return hero.blade().map(([x, y]) => [x, Math.min(y, ground)]); });
  return { dots, age: Math.max(0, seconds - cut[1]), whole: (to - cut[0]) / (cut[1] - cut[0]) };
}

const VERTEX = `#version 300 es
  in vec2 at; in vec3 way; uniform vec2 size; out vec3 place;
  void main() { place = way; gl_Position = vec4(at.x / size.x * 2. - 1., 1. - at.y / size.y * 2., 0., 1.); }`;
const SHARED = `#version 300 es
  precision highp float; in vec3 place; out vec4 colour;
  #define REST ${REST}
  uniform float time, age, grown, seed; uniform vec3 deep, own, hot;
  float dice(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
  float soft(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
    return mix(mix(dice(i), dice(i + vec2(1, 0)), f.x), mix(dice(i + vec2(0, 1)), dice(i + vec2(1, 1)), f.x), f.y); }
  float cloud(vec2 p) { return soft(p) * .55 + soft(p * 2.1 + 7.) * .3 + soft(p * 4.3 + 3.) * .15; }
  /** A hard edge, one pixel soft. */
  float over(float value, float line) { float w = max(fwidth(value), 1e-4) * .8; return smoothstep(line - w, line + w, value); }
  /** When the blade has gone on, its end is no longer hidden behind it: it runs out to a point. */
  float point(float u) { return mix(1., pow(smoothstep(0., .2, 1. - u), .8), smoothstep(0., .07, age)); }`;
const FIRE = `${SHARED}
  void main() {
    float u = place.x, d = 1. - place.y, s = place.z, gone = age / REST;
    float wide = (.02 + .66 * pow(smoothstep(0., .8, u), 1.2)) * (1. - .5 * smoothstep(.84, 1., u)) * (.5 + .5 * grown) * (1. + gone * .7) * point(u);
    // Tongues on the inside: their tips lag behind the blade. Few large ones, and small ones on them.
    float in_ = max(d, 0.), back = s - in_ * 1.7;
    float tongue = pow(soft(vec2(back * 2.1 - time * 2.4, seed)), 1.7) * 1.05 + pow(soft(vec2(back * 5.3 - time * 4.4, seed + 9.)), 2.) * .6;
    float f = 1. - in_ / max(wide * (.24 + tongue), .001);
    // Flow along the way.
    float flow = cloud(vec2(back * .9 - time * 3., in_ * 6. + s * .5) + seed);
    f += (flow - .5) * .55 * smoothstep(0., .12, in_);
    // Outside a few short ones, that lean back too.
    float out_ = max(-d, 0.), lean = s - out_ * 3.2, spike = pow(soft(vec2(lean * 3.1 - time * 2.6, seed + 21.)), 3.) * (.34 + gone * .3) * smoothstep(1., .75, u) * smoothstep(0., .35, u) * point(u) + .012 * smoothstep(0., .2, u) * point(u) + .0001;
    if (d < 0.) f = (1. - out_ / spike) * .62;
    f = min(f, smoothstep(0., .05, u) * 2.);
    f -= gone * (.12 + pow(soft(vec2(back * 2.6 - time * 2., in_ * 3. + seed + 40.)), 1.3) * 1.9) * (1.5 - u * .6) + pow(gone, 3.) * .5;
    vec3 c = mix(deep, own, over(f, .13)); c = mix(c, mix(own, hot, .6), over(f, .34)); c = mix(c, hot, over(f, .52)); c = mix(c, vec3(1., .985, .9), over(f, .76 + gone * .3));
    float a = over(f, .02);
    colour = vec4(c * a, a);
  }`;
const WATER = `${SHARED}
  void main() {
    float u = place.x, d = 1. - place.y, s = place.z, gone = age / REST;
    float wide = (.04 + .6 * pow(smoothstep(0., .84, u), 1.2)) * (1. - .5 * smoothstep(.82, 1., u)) * (.5 + .5 * grown) * point(u);
    // The crest: waves that lean back and break into fingers.
    float out_ = max(-d, 0.), lean = s - out_ * 2.6;
    float crest = pow(soft(vec2(lean * 2. - time * 1.6, seed)), 2.2) * .2 + pow(soft(vec2(lean * 5.2 - time * 2.4, seed + 5.)), 4.) * .22;
    crest = crest * smoothstep(1., .7, u) * smoothstep(0., .3, u) + .012 * smoothstep(0., .2, u) * point(u) + .0001;
    float in_ = max(d, 0.), back = s - in_ * 1.1, wave = .62 + .55 * soft(vec2(back * 1.5 - time * 1.4, seed + 11.)) + .2 * pow(soft(vec2(back * 4.6 - time * 2., seed + 3.)), 2.);
    float low = wide * wave, share = in_ / max(low, .001);
    float f = d < 0. ? 1. - out_ / crest : (1. - share) * 3.;
    f = min(f, smoothstep(0., .05, u) * 2.);
    // It tears into long threads.
    float holes = cloud(vec2(back * 1.5 - time, in_ * 9. + s * .4) + seed);
    f -= gone * 1.9 * (holes * 1.35 + .05) * (1.45 - u * .5) * (d < 0. ? 1. : 1.7);
    // Long streaks along the way.
    float bend = soft(vec2(s * .8 - time, seed + 2.)) * .5, run = soft(vec2(s * .45 - time * .7, in_ * 11. + bend * 3. + seed)) * .6 + soft(vec2(s * .7 - time * .9, in_ * 23. + bend * 5. + seed)) * .4;
    float light = run - share * .22 + .12;
    vec3 c = mix(deep, own, over(light, .36)); c = mix(c, mix(own, hot, .55), over(light, .56)); c = mix(c, hot, over(light, .74));
    // Foam on the crest, torn towards the inside, and a thin bright line on the inner edge.
    float foam = d - (.012 + .12 * pow(soft(vec2(back * 3.4 - time * 1.8, seed + 31.)), 1.6) + .05 * soft(vec2(back * 11. - time * 3., in_ * 14. + seed))) * smoothstep(0., .5, u) * (.6 + .4 * grown);
    c = mix(c, mix(own, hot, .75), over(-foam, -.03)); c = mix(c, vec3(1.), over(-foam, 0.)); c = mix(c, hot, over(share, .9));
    float a = over(f, 0.);
    colour = vec4(c * a, a) * mix(.9, 1., over(-foam, 0.));
  }`;
const DROP_VERTEX = `#version 300 es
  in vec2 at; in vec3 way; uniform vec2 size; out vec3 place;
  void main() { place = way; gl_Position = vec4(at.x / size.x * 2. - 1., 1. - at.y / size.y * 2., 0., 1.); }`;
/** x, y in the drop, -1 to 1, y towards its tail; z: how hot or how bright. */
const DROP = `#version 300 es
  precision highp float; in vec3 place; out vec4 colour; uniform vec3 deep, own, hot; uniform float water;
  void main() {
    float y = place.y, r = abs(place.x) / max((1. - smoothstep(-.3, 1., y)) * sqrt(max(0., 1. - pow(min(y, 0.) , 2.))), .001);
    float w = max(fwidth(r), 1e-3), a = 1. - smoothstep(1. - w, 1., r);
    vec3 c = water > .5 ? mix(mix(deep, own, .7), hot, 1. - smoothstep(.45, .6, length(place.xy - vec2(-.25, -.3)))) : mix(own, hot, place.z);
    if (water > .5) c = mix(c, hot, smoothstep(.62, .8, r));
    colour = vec4(c * a, a);
  }`;

/** All that the blows of a figure can reach: left, top, right, bottom in pixels of `hero.canvas`. */
function boxOf(hero) {
  const box = [Infinity, Infinity, -Infinity, -Infinity];
  for (const name in hero.moves) {
    const cut = blowOf(hero, name);
    for (let i = 0; cut && i <= 24; i++) {
      hero.places(cut[0] + (cut[1] - cut[0]) * i / 24, name);
      const [hand, tip] = hero.blade(), far = Math.hypot(tip[0] - hand[0], tip[1] - hand[1]) * (OUTSIDE - 0.95);
      for (const [x, y] of [hand, tip]) { box[0] = Math.min(box[0], x - far); box[1] = Math.min(box[1], y - far); box[2] = Math.max(box[2], x + far); box[3] = Math.max(box[3], y + far); }
    }
  }
  if (box[0] === Infinity) throw new Error('No move of this figure has a blow with a weapon.');
  return [Math.floor(box[0]), Math.floor(box[1]), Math.ceil(box[2]), Math.ceil(box[3])];
}

/** Colours from the depth to the heart. Take those of the figure. */
export const FLAME = { deep: '#d2280c', own: '#ff7a14', hot: '#ffd84a' }, WAVE = { deep: '#2f6fa8', own: '#6fb4dc', hot: '#e6f6ff' };
const rgb = text => [1, 3, 5].map(n => parseInt(text.slice(n, n + 2), 16) / 255);
const dice = seed => { let n = Math.imul(seed ^ 0x9e3779b9, 0x85ebca6b); n = Math.imul(n ^ n >>> 13, 0xc2b2ae35); return ((n ^ n >>> 16) >>> 0) / 2 ** 32; };

/**
 * One for each figure that strikes. Its canvas is as large as all blows of the figure need, with what flies away from the blade.
 *   const fire = bladeLight({ hero, kind: 'fire' });
 *   const swing = swingOf(hero, 'attack', seconds);          // before hero.draw
 *   if (swing) { fire.draw(swing, { seed }); context.drawImage(fire.canvas, x - fire.foot[0], y - fire.foot[1]); }  // behind the figure
 * `seed`: another number for each blow, or all look the same. It needs a WebGL context of its own.
 */
export function bladeLight({ hero, kind = 'fire', colours = kind === 'water' ? WAVE : FLAME }) {
  const box = boxOf(hero), [left, top] = box, canvas = document.createElement('canvas'), wide = canvas.width = box[2] - left, tall = canvas.height = box[3] - top, water = kind === 'water';
  const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: true, preserveDrawingBuffer: true });
  if (!gl) throw new Error('This browser has no WebGL 2: show a sheet of `game-mcp effect slash` instead.');
  const build = (vertex, fragment) => {
    const program = gl.createProgram();
    for (const [type, text] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) { const shader = gl.createShader(type); gl.shaderSource(shader, text); gl.compileShader(shader); gl.attachShader(program, shader); }
    gl.bindAttribLocation(program, 0, 'at'); gl.bindAttribLocation(program, 1, 'way'); gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || 'The light of the blade could not be drawn.');
    return program;
  };
  const strip = build(VERTEX, water ? WATER : FIRE), drops = build(DROP_VERTEX, DROP);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  for (const [place, count, from] of [[0, 2, 0], [1, 3, 8]]) { gl.enableVertexAttribArray(place); gl.vertexAttribPointer(place, count, gl.FLOAT, false, EACH * 4, from); }
  gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.viewport(0, 0, wide, tall);
  const tint = ['deep', 'own', 'hot'].map(name => [name, rgb(colours[name])]);
  const use = (program, numbers) => {
    gl.useProgram(program); gl.uniform2f(gl.getUniformLocation(program, 'size'), wide, tall);
    for (const [name, value] of tint) gl.uniform3fv(gl.getUniformLocation(program, name), value);
    for (const name in numbers) gl.uniform1f(gl.getUniformLocation(program, name), numbers[name]);
  };
  const show = (values, shape) => { gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(values), gl.DYNAMIC_DRAW); gl.drawArrays(shape, 0, values.length / EACH); };

  function ribbon({ dots }) {
    const last = dots.length - 1, blade = Math.hypot(dots[last][1][0] - dots[last][0][0], dots[last][1][1] - dots[last][0][1]) || 1, values = [], back = Array(last + 1).fill(0);
    for (let i = last - 1; i >= 0; i--) back[i] = back[i + 1] + Math.hypot(dots[i][1][0] - dots[i + 1][1][0], dots[i][1][1] - dots[i + 1][1][1]) / blade;
    // In rows: across one long field the drawing would break along its diagonal.
    const corner = (i, row) => { const [hand, tip] = dots[i], v = INSIDE + (OUTSIDE - INSIDE) * row / ROWS; values.push(hand[0] + (tip[0] - hand[0]) * v - left, hand[1] + (tip[1] - hand[1]) * v - top, i / last, v, back[i]); };
    for (let i = 0; i < last; i++) for (let row = 0; row < ROWS; row++) for (const [a, b] of [[0, 0], [1, 0], [0, 1], [1, 0], [1, 1], [0, 1]]) corner(i + a, row + b);
    return { values, blade };
  }

  /** What flies off the tip: where it is follows from its age alone, so a slow or a stopped game shows it slow or still. */
  function flying({ dots, age, whole }, seed, blade) {
    const values = [], last = dots.length - 1, count = water ? 46 : 38, long = 0.16;
    for (let i = 0; i < count; i++) {
      const own = n => dice(seed * 977 + i * 31 + n), born = 0.12 + own(1) * 0.86, at = Math.floor(born * last / (whole || 1));
      if (at >= last) continue; // the blade is not there yet
      const old = age + (whole - born) * long, life = (water ? 0.3 : 0.24) + own(2) * 0.26, share = old / life;
      if (share >= 1) continue;
      const [hand, tip] = dots[at], next = dots[at + 1][1], run = Math.hypot(next[0] - tip[0], next[1] - tip[1]) || 1, along = [(next[0] - tip[0]) / run, (next[1] - tip[1]) / run], reach = Math.hypot(tip[0] - hand[0], tip[1] - hand[1]) || 1, out = [(tip[0] - hand[0]) / reach, (tip[1] - hand[1]) / reach];
      const start = 0.8 + own(3) * 0.28, pace = blade * (0.5 + own(4) * 1.5), aside = blade * (own(5) * 1.1 - 0.15), fall = blade * (water ? 2.6 : -0.9);
      const go = [along[0] * pace + out[0] * aside, along[1] * pace + out[1] * aside + fall * old], x = hand[0] + (tip[0] - hand[0]) * start + (along[0] * pace + out[0] * aside) * old - left, y = hand[1] + (tip[1] - hand[1]) * start + (along[1] * pace + out[1] * aside) * old + fall * old * old / 2 - top;
      // It is gone before it reaches the border of the canvas.
      const room = Math.min(1, Math.max(0, Math.min(x, y, wide - x, tall - y) / blade * 5 - 0.6));
      if (!room) continue;
      const size = blade * (water ? 0.012 + own(6) ** 3 * 0.04 : 0.008 + own(6) ** 3 * 0.022) * (1 - share ** 3) * room, speed = Math.hypot(...go) || 1, way = [go[0] / speed, go[1] / speed], stretch = size * (water ? 1.3 + speed / blade * 0.5 : 2 + speed / blade * 1.6);
      const corner = (a, b) => values.push(x - way[1] * size * a - way[0] * stretch * b, y + way[0] * size * a - way[1] * stretch * b, a, b, 1 - share);
      for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, -1], [1, 1], [-1, 1]]) corner(a, b);
    }
    return values;
  }

  return {
    canvas, foot: [hero.foot[0] - left, hero.foot[1] - top],
    draw(swing, { seed = 1 } = {}) {
      const { values, blade } = ribbon(swing);
      gl.clear(gl.COLOR_BUFFER_BIT);
      use(strip, { time: swing.age + swing.whole * 0.16, age: swing.age, grown: swing.whole, seed: dice(seed) * 40 }); show(values, gl.TRIANGLES);
      use(drops, { water: water ? 1 : 0 }); show(flying(swing, seed, blade), gl.TRIANGLES);
    },
    dispose() { gl.getExtension('WEBGL_lose_context')?.loseContext(); },
  };
}
