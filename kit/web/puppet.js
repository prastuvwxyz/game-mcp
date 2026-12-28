// A drawn figure that moves, bent anew for every picture of the screen. Its files: `game-mcp puppet hero.json hero-live.png --live`.

/**
 * `data`: the .json that was written, `picture`: the .png beside it, loaded. `height`: of the canvas in pixels, for a sharp or a small one.
 *   const hero = puppet({ data, picture });
 *   hero.draw(seconds, 'run');  // once for each picture of the screen; the first move without a name
 *   hero.draw(seconds, 'idle', { from: 'run', at: 0.31, share: 0.4 });  // 0.4 of the way from that moment of the run
 *   context.drawImage(hero.canvas, x - hero.foot[0], y - hero.foot[1]);  // x, y: where it stands
 * `hero.moves.attack` tells `seconds`, `looped`, `lands`, `air` and `ahead`. `hero.blade()`: where hand and tip of the weapon were drawn last.
 * In three.js give `hero.canvas` to `paper` and call its `changed()`.
 */
export function puppet({ data, picture, height = data.height }) {
  const canvas = document.createElement('canvas'), scale = height / data.height;
  canvas.width = Math.round(data.width * scale); canvas.height = Math.round(height);
  const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: true, preserveDrawingBuffer: true });
  if (!gl) throw new Error('This browser has no WebGL 2: show the sheet of frames instead.');
  const count = data.parts.map(({ net }) => (net[0] + 1) * (net[1] + 1)), all = count.reduce((a, b) => a + b, 0);
  const now = new Float32Array(all * 2), uv = new Float32Array(all * 2), corners = [];
  let first = 0;
  for (const { cut, net: [across, down] } of data.parts) {
    for (let y = 0; y <= down; y++) for (let x = 0; x <= across; x++) {
      const n = first + y * (across + 1) + x, right = cut[2] * x / across, low = cut[3] * y / down;
      uv.set([(cut[0] + right) / picture.width, (cut[1] + low) / picture.height], n * 2);
      if (x < across && y < down) corners.push(n, n + 1, n + across + 1, n + 1, n + across + 2, n + across + 1);
    }
    first += (across + 1) * (down + 1);
  }
  const program = gl.createProgram();
  for (const [kind, text] of [
    [gl.VERTEX_SHADER, `#version 300 es
      in vec2 at; in vec2 uv; uniform vec2 size; out vec2 place;
      void main() { place = uv; gl_Position = vec4(at.x / size.x * 2. - 1., 1. - at.y / size.y * 2., 0., 1.); }`],
    [gl.FRAGMENT_SHADER, `#version 300 es
      precision mediump float; in vec2 place; uniform sampler2D picture; out vec4 colour;
      void main() { colour = texture(picture, place); }`],
  ]) {
    const shader = gl.createShader(kind);
    gl.shaderSource(shader, text); gl.compileShader(shader); gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || 'The figure could not be drawn.');
  gl.useProgram(program);
  const buffer = (name, values, use) => {
    const own = gl.createBuffer(), place = gl.getAttribLocation(program, name);
    gl.bindBuffer(gl.ARRAY_BUFFER, own); gl.bufferData(gl.ARRAY_BUFFER, values, use);
    gl.enableVertexAttribArray(place); gl.vertexAttribPointer(place, 2, gl.FLOAT, false, 0, 0);
    return own;
  };
  buffer('uv', uv, gl.STATIC_DRAW);
  const places = buffer('at', now, gl.DYNAMIC_DRAW); // stays bound
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(corners), gl.STATIC_DRAW);
  gl.uniform2f(gl.getUniformLocation(program, 'size'), data.width, data.height);
  const texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true); // or a dark seam runs around each part
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, picture);
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  for (const side of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, side, gl.CLAMP_TO_EDGE);
  gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.viewport(0, 0, canvas.width, canvas.height);

  const moves = Object.fromEntries(data.moves.map((own, number) => [own.name, { ...own, number }]));

  /** Adds `share` of where every place is at this time of a move: through four moments (Catmull-Rom), so there is no corner in the way. */
  function add(seconds, name, share) {
    const own = moves[name];
    if (!own) throw new Error(`The figure has no move ${name}: ${Object.keys(moves).join(', ')}`);
    const { moments, looped, number } = own, part = seconds / own.seconds;
    const turn = looped ? (part - Math.floor(part)) * moments : Math.min(Math.max(part, 0), 1) * (moments - 1);
    const from = Math.floor(turn), t = turn - from, of = n => looped ? (from + n + moments) % moments : Math.min(Math.max(from + n, 0), moments - 1);
    const k = share / 20, weights = [(-t + 2 * t * t - t * t * t) * k, (2 - 5 * t * t + 3 * t * t * t) * k, (t + 4 * t * t - 3 * t * t * t) * k, (t * t * t - t * t) * k];
    for (let four = 0; four < 4; four++) {
      const weight = weights[four], moment = of(four - 1);
      let n = 0;
      for (const { ways } of data.parts) { const way = ways[number][moment]; for (let i = 0; i < way.length; i++) now[n++] += way[i] * weight; }
    }
  }

  /** Where every place of the nets is: x, y, x, y, … in pixels of `data`. */
  function placesAt(seconds, name = data.moves[0].name, mix = null) {
    now.fill(0);
    if (mix && mix.share < 1) { add(mix.at, mix.from, 1 - mix.share); add(seconds, name, mix.share); } else add(seconds, name, 1);
    return now;
  }

  /** Two places of the weapon as it was drawn last, in pixels of the canvas. */
  function blade() {
    if (!data.blade) return null;
    const { part, grip, tip } = data.blade, first = count.slice(0, part).reduce((a, b) => a + b, 0) * 2, [across] = data.parts[part].net;
    const corner = n => [now[first + n * 2], now[first + n * 2 + 1]], [a, b, c] = [corner(0), corner(across), corner(across + 1)];
    return [grip, tip].map(([u, v]) => [0, 1].map(k => (a[k] + (b[k] - a[k]) * u + (c[k] - a[k]) * v) * scale));
  }

  return {
    canvas, moves, blade, foot: data.foot.map(n => n * scale), places: placesAt,
    draw(seconds, name, mix) {
      gl.bindBuffer(gl.ARRAY_BUFFER, places); gl.bufferSubData(gl.ARRAY_BUFFER, 0, placesAt(seconds, name, mix));
      gl.clear(gl.COLOR_BUFFER_BIT); gl.drawElements(gl.TRIANGLES, corners.length, gl.UNSIGNED_SHORT, 0);
    },
    dispose() { gl.getExtension('WEBGL_lose_context')?.loseContext(); },
  };
}
