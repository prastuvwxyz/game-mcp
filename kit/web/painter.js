// Paints flat colours with hard edges on a canvas of its own, by WebGL 2: for `blade.js` and `burst.js`.

const VERTEX = `#version 300 es
  in vec2 at; in vec3 way; uniform vec2 size; out vec3 place;
  void main() { place = way; gl_Position = vec4(at.x / size.x * 2. - 1., 1. - at.y / size.y * 2., 0., 1.); }`;
/** Before every painting: noise, and a hard edge. */
export const SHARED = `#version 300 es
  precision highp float; in vec3 place; out vec4 colour;
  uniform float time, age, grown, seed; uniform vec3 deep, own, hot;
  float dice(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
  float soft(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
    return mix(mix(dice(i), dice(i + vec2(1, 0)), f.x), mix(dice(i + vec2(0, 1)), dice(i + vec2(1, 1)), f.x), f.y); }
  float cloud(vec2 p) { return soft(p) * .55 + soft(p * 2.1 + 7.) * .3 + soft(p * 4.3 + 3.) * .15; }
  /** A hard edge, one pixel soft. */
  float over(float value, float line) { float w = clamp(fwidth(value), 1e-4, .12) * .8; return smoothstep(line - w, line + w, value); }`;

/** x, y in the drop, -1 to 1, y towards its tail; z: how hot or how bright. */
export const DROP = `#version 300 es
  precision highp float; in vec3 place; out vec4 colour; uniform vec3 deep, own, hot; uniform float water;
  void main() {
    float y = place.y, r = abs(place.x) / max((1. - smoothstep(-.3, 1., y)) * sqrt(max(0., 1. - pow(min(y, 0.) , 2.))), .001);
    float w = max(fwidth(r), 1e-3), a = 1. - smoothstep(1. - w, 1., r);
    vec3 c = water > .5 ? mix(mix(deep, own, .7), hot, 1. - smoothstep(.45, .6, length(place.xy - vec2(-.25, -.3)))) : mix(own, hot, place.z);
    if (water > .5) c = mix(c, hot, smoothstep(.62, .8, r));
    colour = vec4(c * a, a);
  }`;

const rgb = text => [1, 3, 5].map(n => parseInt(text.slice(n, n + 2), 16) / 255);
/** 0 to 1, always the same for one number. */
export const dice = seed => { let n = Math.imul(seed ^ 0x9e3779b9, 0x85ebca6b); n = Math.imul(n ^ n >>> 13, 0xc2b2ae35); return ((n ^ n >>> 16) >>> 0) / 2 ** 32; };

/** Adds one drop or spark at x, y that flies the way `go`: half its width, half its length, and how hot it is, 0 to 1. */
export function drop(values, x, y, go, size, stretch, hot) {
  const speed = Math.hypot(...go) || 1, way = [go[0] / speed, go[1] / speed];
  for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, -1], [1, 1], [-1, 1]]) values.push(x - way[1] * size * a - way[0] * stretch * b, y + way[0] * size * a - way[1] * stretch * b, a, b, hot);
}

/** `build` a painting from its fragment shader, `use` it with its numbers, `show` triangles: five numbers for each corner, x, y in pixels and `place`. */
export function painter(canvas, colours) {
  const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: true, preserveDrawingBuffer: true });
  if (!gl) throw new Error('This browser has no WebGL 2: show a sheet of `game-mcp effect` instead.');
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  for (const [place, count, from] of [[0, 2, 0], [1, 3, 8]]) { gl.enableVertexAttribArray(place); gl.vertexAttribPointer(place, count, gl.FLOAT, false, 20, from); }
  gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.viewport(0, 0, canvas.width, canvas.height);
  const tint = ['deep', 'own', 'hot'].map(name => [name, rgb(colours[name])]);
  return {
    gl,
    build(fragment) {
      const program = gl.createProgram();
      for (const [type, text] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, fragment]]) { const shader = gl.createShader(type); gl.shaderSource(shader, text); gl.compileShader(shader); gl.attachShader(program, shader); if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader)); }
      gl.bindAttribLocation(program, 0, 'at'); gl.bindAttribLocation(program, 1, 'way'); gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || 'The light could not be drawn.');
      return program;
    },
    use(program, numbers) {
      gl.useProgram(program); gl.uniform2f(gl.getUniformLocation(program, 'size'), canvas.width, canvas.height);
      for (const [name, value] of tint) gl.uniform3fv(gl.getUniformLocation(program, name), value);
      for (const name in numbers) gl.uniform1f(gl.getUniformLocation(program, name), numbers[name]);
    },
    show(values) { gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(values), gl.DYNAMIC_DRAW); gl.drawArrays(gl.TRIANGLES, 0, values.length / 5); },
    dispose() { gl.getExtension('WEBGL_lose_context')?.loseContext(); },
  };
}
