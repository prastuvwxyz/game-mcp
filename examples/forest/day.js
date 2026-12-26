// Sun, sky, fog and exposure through a day, for WebGPURenderer (three.js, TSL).

/** Key moments. Between them everything is blended. Hours 0 to 24; `up` is the height of the sun in degrees. */
const MOMENTS = [
  { hour: 0, up: 35, sun: '#a9bdf0', bright: 1.3, top: '#0a1230', low: '#24304f', fog: 0.012, air: 1.1, clouds: 0 },
  { hour: 5, up: 8, sun: '#8fa8e0', bright: 0.25, top: '#0d1734', low: '#3a3f57', fog: 0.028, air: 0.45, clouds: 0 },
  { hour: 6.5, up: 9, sun: '#ffb886', bright: 3.8, top: '#5b7fae', low: '#ecc9ab', fog: 0.016, air: 1, clouds: 0.1 },
  { hour: 10, up: 42, sun: '#fff1dc', bright: 3.4, top: '#3f78b8', low: '#c4d8e6', fog: 0.006, air: 0.9, clouds: 1 },
  { hour: 15, up: 42, sun: '#fff1dc', bright: 3.4, top: '#3f78b8', low: '#c4d8e6', fog: 0.006, air: 0.9, clouds: 1 },
  { hour: 17.8, up: 8, sun: '#ff9f5c', bright: 4.4, top: '#4d6796', low: '#e3b08c', fog: 0.0085, air: 1.25, clouds: 0.1 },
  { hour: 19.5, up: 8, sun: '#8fa8e0', bright: 0.25, top: '#0d1734', low: '#3b3850', fog: 0.02, air: 0.45, clouds: 0 },
  { hour: 24, up: 35, sun: '#a9bdf0', bright: 1.3, top: '#0a1230', low: '#24304f', fog: 0.012, air: 1.1, clouds: 0 },
];

/** `sky` is an equirectangular picture for the bright hours; `turn` where its sun stands, in degrees. */
export function day(THREE, TSL, scene, { sky, turn = 0, shadow = 2048, reach = 28 } = {}) {
  const { densityFogFactor, dot, equirectUV, fog, max, mix, positionWorldDirection, pow, smoothstep, texture, uniform } = TSL;
  const top = uniform(new THREE.Color()), low = uniform(new THREE.Color()), glow = uniform(new THREE.Color()), thick = uniform(0.01), clouds = uniform(0), to = uniform(new THREE.Vector3(0, 1, 0));
  const light = new THREE.DirectionalLight('#fff', 1);
  light.name = 'sun';
  light.castShadow = true;
  light.shadow.mapSize.set(shadow, shadow);
  Object.assign(light.shadow.camera, { left: -reach, right: reach, top: reach, bottom: -reach, near: 1, far: 120 });
  light.shadow.normalBias = 0.04;
  light.shadow.bias = -0.0002;
  scene.add(light, light.target);
  const air = way => {
    const near = max(dot(way, to), 0), plain = mix(low, top, smoothstep(-0.02, 0.55, way.y)).add(glow.mul(pow(near, 6).mul(0.35).add(pow(near, 900).mul(6))));
    return sky ? mix(plain, texture(sky, equirectUV(way)).rgb.min(8), clouds.mul(smoothstep(-0.02, 0.12, way.y))) : plain;
  };
  scene.backgroundNode = air(positionWorldDirection);
  scene.fogNode = fog(low.mul(0.9), densityFogFactor(thick));
  const sky2 = new THREE.HemisphereLight('#fff', '#6b6a48', 1);
  sky2.name = 'sky light';
  scene.add(sky2);
  const mixed = { a: new THREE.Color(), b: new THREE.Color() }, dull = new THREE.Color();
  return {
    sun: light,
    /** `centre` is whom the shadow follows, `grey` 0 to 1 a sky full of rain. */
    set(hour, centre = { x: 0, y: 0, z: 0 }, grey = 0) {
      const h = ((hour % 24) + 24) % 24, i = Math.max(1, MOMENTS.findIndex(m => m.hour >= h)), a = MOMENTS[i - 1], b = MOMENTS[i], t = (h - a.hour) / (b.hour - a.hour);
      const n = key => a[key] + (b[key] - a[key]) * t, c = (key, out) => out.copy(mixed.a.set(a[key])).lerp(mixed.b.set(b[key]), t);
      c('top', top.value); c('low', low.value); c('sun', light.color); glow.value.copy(light.color).multiplyScalar(n('bright') / 4);
      thick.value = n('fog'); clouds.value = n('clouds');
      light.intensity = n('bright') * (1 - grey * 0.8);
      dull.set('#8d98a3').multiplyScalar(0.15 + n('air') * 0.45); // the air of rain has no colour
      top.value.lerp(dull, grey * 0.9); low.value.lerp(dull, grey * 0.8); glow.value.multiplyScalar(1 - grey); clouds.value *= 1 - grey; thick.value += grey * 0.012;
      const high = n('up') * Math.PI / 180, round = turn * Math.PI / 180;
      to.value.set(Math.cos(high) * Math.cos(round), Math.sin(high), Math.cos(high) * Math.sin(round));
      light.target.position.set(centre.x, centre.y, centre.z);
      light.position.copy(light.target.position).addScaledVector(to.value, 60);
      sky2.color.copy(top.value).lerp(low.value, 0.6); sky2.intensity = n('air') * 2.6;
      scene.environmentIntensity = n('air') * (0.1 + clouds.value * 0.3);
    },
  };
}
