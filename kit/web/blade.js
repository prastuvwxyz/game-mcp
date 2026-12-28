// Fire or water that follows a real blade, drawn anew for every picture of the screen. The blade is that of a figure from `puppet.js`.

import { boxOf } from './swing.js';
import { VERTEX, FIRE, WATER, DROP, FLAME, WAVE } from './blade-paint.js';

/** One vertex: place, how far along the swing (0 where it began, 1 at the blade), across it (0 hand, 1 tip), length of the way back to the blade in blades. */
const EACH = 5, ROWS = 12, INSIDE = -0.15, OUTSIDE = 1.8;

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
  const box = boxOf(hero, OUTSIDE - 0.95), [left, top] = box, canvas = document.createElement('canvas'), wide = canvas.width = box[2] - left, tall = canvas.height = box[3] - top, water = kind === 'water';
  const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: true, preserveDrawingBuffer: true });
  if (!gl) throw new Error('This browser has no WebGL 2: show a sheet of `game-mcp effect slash` instead.');
  const build = (vertex, fragment) => {
    const program = gl.createProgram();
    for (const [type, text] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) { const shader = gl.createShader(type); gl.shaderSource(shader, text); gl.compileShader(shader); gl.attachShader(program, shader); }
    gl.bindAttribLocation(program, 0, 'at'); gl.bindAttribLocation(program, 1, 'way'); gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || 'The light of the blade could not be drawn.');
    return program;
  };
  const strip = build(VERTEX, water ? WATER : FIRE), drops = build(VERTEX, DROP);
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
