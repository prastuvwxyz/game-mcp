// How a blow of water looks where it lands, for `burst.js`. `place` as in `burst-paint.js`.

import { LAND } from './burst-paint.js';

export const SPLASH = `${LAND}
  vec4 lay(vec4 under, vec3 c, float a) { return vec4(c * a, a) + under * (1. - a); }
  void main() {
    vec2 p = place.xy; float grown = 1. - pow(1. - min(1., age / .07), 3.), t = age / .6; vec4 sum = vec4(0);
    if (low > .5) {
      // Rings run over the ground.
      vec2 flat_ = p / vec2(1., FLAT); float r = length(flat_), wide = .3 + 1. * (1. - pow(1. - min(1., t), 2.)), wave = sin((r * 1.05 - age * 1.6) * 26. + round_(flat_, 1.6, 0.) * 3.), torn = round_(flat_, 3., r * 3.);
      float gone = smoothstep(.5, 1., t) * 1.4, ring = over(wave, .35 + t * .9 * torn + gone) * over(wide - r, 0.) * over(r, wide * .3 * t);
      sum = lay(sum, mix(own, hot, .35 * over(torn, .6)), ring * .95); sum = lay(sum, deep, over(wave, -.5) * (1. - ring) * over(wide * .94 - r, 0.) * over(.78 - t * (.6 + torn * .7) - gone * .4, 0.) * .8);
      // A crown of water stands up, its far wall first, and falls back.
      float high = sin(3.1416 * pow(min(t * 1.08, 1.), .62)) * .95, foot = .26 + .5 * (1. - pow(1. - min(1., t), 2.));
      for (int side = -1; side < 2; side += 2) {
        float near = float(side), up = max(0., p.y + near * FLAT * foot * .7), flare = foot * (1. + .55 * up), x = p.x / flare, base = -near * FLAT * foot * sqrt(max(0., 1. - x * x)), u = asin(clamp(x, -1., 1.)) + near * 7. + seed;
        float sway = (soft(vec2(p.x * 3. + seed, p.y * 2. + near)) - .5) * .5, finger = pow(soft(vec2(u * 2.3 + sway, 1. + age)), 1.5) * .9 + pow(soft(vec2(u * 6.3 + sway * 2., 5. + age * 2.)), 3.) * .8, tall = high * (near > 0. ? .48 : .95) * (.2 + finger), h = (p.y - base) / (tall + .001);
        float in_ = min(min(over(h, 0.), over(1. - h, 0.)), 1.) * step(.02, high) * step(abs(x), .995) * step(p.y, base + tall + .02) * step(base - .02, p.y);
        float streak = soft(vec2(u * 9. + h * .6, h * 1.4 - age * 3.)) * .7 + soft(vec2(u * 21., h * 2. - age * 4.)) * .3 + (near > 0. ? .08 : -.1);
        vec3 c = mix(deep, own, over(streak, .4)); c = mix(c, mix(own, hot, .5), over(streak, .62)); c = mix(c, hot, over(streak, .8));
        float rim = (1. - h) * tall; c = mix(c, hot, over(-rim, -.07 - .03 * finger)); c = mix(c, vec3(1), over(-rim, -.035)); c = mix(c, vec3(1), over(-h * tall, -.02) * (near > 0. ? 1. : 0.));
        sum = lay(sum, c, in_ * (near > 0. ? .95 : 1.));
      }
    } else {
      // In the air a sheet of water bursts and tears.
      p.y += t * t * .35; p /= 1. + t * .3;
      float r = length(p), far = .25 + .7 * (1. - pow(1. - min(1., t), 2.6)), arm = pow(round_(p, 2.4, 0.), 1.5) * .8 + pow(round_(p, 5.6, 4.), 2.5) * .9;
      float top = min(far * (.3 + arm), .9), hole = smoothstep(.06, .6, t) * far * (.95 - arm * .3), eaten = smoothstep(.15, 1., t) * (.35 + cloud(p * 6. + seed)) * .5;
      float f = min(top - r - eaten, r - hole * (.6 + .6 * cloud(p * 5. + seed + 3.)) - eaten * .6 + step(hole, .001));
      float streak = round_(p, 7., r * 2.5 - age * 5.) * .7 + round_(p, 15., r * 4.) * .3;
      vec3 c = mix(deep, own, over(streak, .32)); c = mix(c, mix(own, hot, .5), over(streak, .54)); c = mix(c, hot, over(streak, .74)); c = mix(c, vec3(1), over(-(top - r - eaten), -.045));
      sum = lay(sum, c, over(f, 0.));
      p = place.xy;
    }
    float s = star(p, grown, 1. - smoothstep(.06, .2, age)) - smoothstep(.1, .22, age) * 2.;
    sum = lay(sum, mix(own, hot, .7), over(s, .0)); sum = lay(sum, vec3(1), over(s, .16));
    colour = sum;
  }`;
