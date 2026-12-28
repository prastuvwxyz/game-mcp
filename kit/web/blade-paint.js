// How fire and water look, for `blade.js`: flat colours with hard edges.
// `place`: how far along the swing (0 where it began, 1 at the blade), across it (0 hand, 1 tip), and the way back to the blade in blades.

import { REST } from './swing.js';

/** Colours from the depth to the heart. Take those of the figure. */
export const FLAME = { deep: '#d2280c', own: '#ff7a14', hot: '#ffd84a' }, WAVE = { deep: '#2f6fa8', own: '#6fb4dc', hot: '#e6f6ff' };

export const VERTEX = `#version 300 es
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
export const FIRE = `${SHARED}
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
export const WATER = `${SHARED}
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
