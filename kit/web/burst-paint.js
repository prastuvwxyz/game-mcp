// How a blow looks where it lands, for `burst.js`. `place`: x to the right and y upwards from the place of the blow, 1 is `size`.

import { SHARED } from './painter.js';

/** `age` in seconds, `low` 1 on the ground. A star of spikes for the first moment. */
export const LAND = `${SHARED}
  uniform float low;
  #define FLAT .27
  /** 1 in its heart, 0 at its edge. */
  float star(vec2 p, float grown, float thin) {
    float best = -1.; if (thin < .03) return best;
    for (int i = 0; i < 11; i++) {
      float n = float(i), a = (n + dice(vec2(n, seed)) * .8) / 11. * 6.2832, far = (.34 + .66 * pow(dice(vec2(seed, n + 3.)), 1.6)) * grown;
      if (low > .5) { a = 3.1416 * (.02 + .96 * (n + dice(vec2(n, seed)) * .7) / 11.); far *= .75 + .5 * sin(a); }
      vec2 way = vec2(cos(a), sin(a)); float along = dot(p, way), aside = abs(p.x * way.y - p.y * way.x);
      best = max(best, along < 0. ? 1. - length(p) / (.2 * thin + .001) : 1. - along / far - aside / (.17 * thin * (.5 + far) + .001));
    }
    return max(best, 1. - length(p * vec2(1., low > .5 ? 1.5 : 1.)) / (.36 * thin * grown + .001));
  }
  /** Noise around the middle, without a seam: so many waves. */
  float round_(vec2 p, float many, float more) { return soft(p / max(length(p), .001) * many + seed + more); }
  /** Depth of the circle on the ground at x: how far its edge lies before or behind the middle. */
  float edge(float x, float wide) { return FLAT * sqrt(max(0., wide * wide - x * x)); }`;

export const BURST = `${LAND}
  void main() {
    vec2 p = place.xy; float grown = 1. - pow(1. - min(1., age / .07), 3.), end = age / .55;
    float f = star(p, grown * 1.05, 1. - smoothstep(.05, .17, age)) * 1.35 - smoothstep(.09, .2, age) * 2.;
    // Flames: they stand on the ground, in the air they fly out to all sides.
    float r = length(p), rise = 1. - pow(1. - min(1., age / .16), 2.), g = -1.;
    if (low > .5) {
      // They spread like a fan and lean outwards; each has its own height, and they tear off at the top.
      float wide = .3 + .52 * rise, base = -.1 * sqrt(max(0., 1. - p.x * p.x / wide / wide)), y = p.y - base, fan = p.x / (1. + .5 * max(y, 0.)), x = fan / wide;
      float wind = (soft(vec2(fan * 2.6 + seed, y * 2.4 - age * 5.)) - .5) * .42 * smoothstep(0., .5, y), at = fan + wind;
      float tongue = .16 + 1.35 * pow(soft(vec2(at * 4.3 + seed, age * 1.6)), 2.) + .85 * pow(soft(vec2(at * 10. + seed, 4. + age * 4.)), 3.);
      float tall = pow(max(0., 1. - x * x), .5) * (.35 + 1.05 * rise) * tongue * (1. - .35 * end); tall = 1.45 * (1. - exp(-tall / 1.45));
      g = 1. - y / (tall + .001) + (cloud(vec2(at * 7., y * 2.2 - age * 6.) + seed) - .5) * .42 * smoothstep(.02, .2, y);
      g -= pow(end, 1.6) * (.3 + 1.5 * cloud(vec2(at * 4., y * 2.5 - age * 5.) + seed + 7.));
      if (y < 0. || abs(x) > 1.) g = -1.;
    } else {
      // Tongues to all sides, that tear away from the middle.
      vec2 q = p; q.y -= age * age * .9; r = length(q);
      float arm = pow(round_(q, 2.3, r * .5 - age * 1.2), 1.7) * 1.05 + pow(round_(q, 5.8, 4. - r * .8 - age * 2.), 2.6) * .95, top = min((.28 + .62 * rise) * (.24 + arm), 1.15), hole = smoothstep(.05, .5, age) * .62 * (.75 + .5 * round_(q, 3., 9.));
      g = min((top - r) / max(top - hole * .9, .08), (r - hole) * 9. + step(hole, .001) * 9.);
      g += (cloud(q * 6. + seed) - .5) * .4 - end * end * (.3 + cloud(q * 4. + seed + 3.));
    }
    f = max(f, g - 1.2 * smoothstep(.06, .015, age));
    // A ring of fire runs over the ground.
    if (low > .5) {
      float wide = .25 + 1. * (1. - pow(1. - min(1., age / .42), 2.2)), e = edge(p.x, wide), left = smoothstep(.55, .25, age);
      for (int side = -1; side < 2; side += 2) {
        float over_ = p.y + float(side) * e, tall = (.05 + .3 * pow(soft(vec2(p.x * 6. - p.y * 1.5 + float(side) * 9. + seed, age * 7.)), 2.2)) * left * (side > 0 ? 1. : .7) * smoothstep(wide, wide * .93, abs(p.x));
        float torn = soft(vec2(p.x * 5. + float(side) * 4. + seed, 3.)) * smoothstep(.12, .5, age) * 1.5, ring = over_ < 0. ? 1. + over_ / (.028 * left + .001) : 1. - over_ / (tall + .001);
        f = max(f, min(ring * .85, 1.) - torn - (abs(p.x) > wide ? 9. : 0.));
      }
    }
    vec3 c = mix(deep, own, over(f, .14)); c = mix(c, mix(own, hot, .6), over(f, .34)); c = mix(c, hot, over(f, .52)); c = mix(c, vec3(1., .985, .9), over(f, .74));
    float a = over(f, .02);
    colour = vec4(c * a, a);
  }`;
