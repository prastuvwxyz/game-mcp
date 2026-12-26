// Ground, grass and water for WebGPURenderer (three.js, TSL). Pass THREE from 'three/webgpu' and TSL from 'three/tsl'.
// `height(x, z)` is yours: the same function places trees and lets people stand on the ground.

/** A square of ground. Each layer has a `map`, a `normal`, its `size` in metres, and `weight(node)`: how much of it lies where. */
export function ground(THREE, TSL, { size = 60, cells = 160, height, layers, marks = () => 0, tint }) {
  const { attribute, float, max, mix, mx_noise_float, normalMap, normalWorldGeometry, positionWorld, texture, uv, vec3, luminance } = TSL;
  const geometry = new THREE.PlaneGeometry(size, size, cells, cells).rotateX(-Math.PI / 2), { position } = geometry.attributes;
  const mark = new Float32Array(position.count);
  for (let i = 0; i < position.count; i++) {
    const x = position.getX(i), z = position.getZ(i);
    position.setY(i, height(x, z));
    mark[i] = marks(x, z);
  }
  geometry.setAttribute('mark', new THREE.BufferAttribute(mark, 1));
  geometry.computeVertexNormals();
  const at = { flat: normalWorldGeometry.y, high: positionWorld.y, mark: attribute('mark', 'float'), noise: mx_noise_float(positionWorld.xz.mul(0.35)).mul(0.5).add(0.5) };
  // What is light in a picture stands higher, so stones look out of the sand instead of fading into it.
  const drawn = layers.map(layer => {
    const where = uv().mul(size / layer.size), near = texture(layer.map, where), far = texture(layer.map, where.mul(0.21));
    const colour = near.rgb.mul(0.65).add(far.rgb.mul(0.35)).mul(layer.tint ? vec3(...layer.tint) : 1);
    return { colour, normal: texture(layer.normal, where).rgb, stands: float(layer.weight(at)).clamp(0, 1).mul(luminance(near.rgb).mul(0.8).add(0.6)) };
  });
  const top = drawn.map(it => it.stands).reduce((a, b) => max(a, b)).sub(0.18);
  const shares = drawn.map(it => max(it.stands.sub(top), 0).toVar()), all = shares.reduce((a, b) => a.add(b)).max(0.0001);
  const blend = pick => drawn.map((it, i) => pick(it).mul(shares[i])).reduce((a, b) => a.add(b)).div(all);
  const material = new THREE.MeshLambertNodeMaterial();
  // Large, faint spots: the eye no longer finds the tiles.
  const spots = mx_noise_float(positionWorld.xz.mul(0.09)).mul(0.16).add(1);
  material.colorNode = blend(it => it.colour).mul(spots).mul(tint ? tint(at) : 1);
  material.normalNode = normalMap(blend(it => it.normal), float(1));
  const mesh = new THREE.Mesh(geometry, material);
  mesh.name = 'ground';
  mesh.receiveShadow = true;
  return mesh;
}

/** Wind as a node: how far a point at `up` (0 at the root, 1 at the tip) moves. Trees and grass share it, so a gust goes through both. */
export function wind(TSL, time, { strength = 0.25, speed = 1 } = {}) {
  const { mx_noise_float, sin, vec3 } = TSL;
  return (place, up) => {
    const gust = mx_noise_float(place.xz.mul(0.12).sub(time.mul(0.35 * speed))).mul(0.7).add(0.5), flutter = sin(time.mul(5 * speed).add(place.x.mul(3)).add(place.z.mul(2))).mul(0.12);
    return vec3(1, -0.25, 0.45).mul(gust.add(flutter)).mul(up.mul(up)).mul(strength);
  };
}

/** Tufts of grass in one draw. `where(random)` gives [x, z] or nothing. */
export function grass(THREE, TSL, { count = 9000, blades = 7, tall = 0.42, height, where, blow, root = '#2f3a16', tip = '#6f8436', random = Math.random }) {
  const { attribute, color, float, instanceIndex, mix, hash, positionLocal, positionWorld, normalView, cameraViewMatrix, vec3, vec4, uniform } = TSL;
  const at = [], up = [];
  for (let i = 0; i < blades; i++) {
    const a = random() * 6.283, far = Math.sqrt(random()) * 0.24, x = Math.cos(a) * far, z = Math.sin(a) * far, turn = random() * 3.14, lean = (random() - 0.5) * 0.3, t = tall * (0.6 + random() * 0.6), w = 0.011;
    const [c, s] = [Math.cos(turn) * w, Math.sin(turn) * w], half = [x + lean * 0.3, t * 0.55, z + lean * 0.2], top = [x + lean, t, z + lean * 0.6];
    const corners = [[x - c, 0, z - s, 0], [x + c, 0, z + s, 0], [half[0] + c * 0.8, half[1], half[2] + s * 0.8, 0.55], [half[0] - c * 0.8, half[1], half[2] - s * 0.8, 0.55], [...top, 1]];
    for (const k of [0, 1, 2, 0, 2, 3, 3, 2, 4]) { at.push(...corners[k].slice(0, 3)); up.push(corners[k][3]); }
  }
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(at, 3));
  geometry.setAttribute('up', new THREE.Float32BufferAttribute(up, 1));
  geometry.setAttribute('normal', new THREE.Float32BufferAttribute(at.map((_, i) => (i % 3 === 1 ? 1 : 0)), 3));
  const high = attribute('up', 'float'), material = new THREE.MeshLambertNodeMaterial({ side: THREE.DoubleSide });
  // The root has the colour of the ground and the light of the ground, so nobody sees where it begins.
  material.colorNode = mix(color(root), mix(color(tip), color('#9a8c4e'), hash(instanceIndex).pow(3)), high.mul(high.mul(0.4).add(0.6)));
  material.normalNode = cameraViewMatrix.mul(vec4(0, 1, 0, 0)).xyz.normalize();
  if (blow) material.positionNode = positionLocal.add(blow(attribute('place', 'vec3'), high));
  const mesh = new THREE.InstancedMesh(geometry, material, count), it = new THREE.Object3D(), place = new Float32Array(count * 3);
  let n = 0;
  for (let tries = 0; n < count && tries < count * 8; tries++) {
    const spot = where(random);
    if (!spot) continue;
    it.position.set(spot[0], height(...spot) - 0.02, spot[1]);
    it.rotation.y = random() * 6.283;
    it.scale.setScalar(0.7 + random() * 0.7);
    it.updateMatrix();
    mesh.setMatrixAt(n, it.matrix);
    place.set(it.position.toArray(), n++ * 3);
  }
  mesh.count = n;
  geometry.setAttribute('place', new THREE.InstancedBufferAttribute(place, 3));
  mesh.name = 'grass';
  mesh.receiveShadow = true;
  return mesh;
}

/** Still water at height `level`. How deep it is stands in its corners, so phones need no second picture of the scene. */
export function water(THREE, TSL, { size = 40, cells = 120, level = 0, height, time, at = [0, 0], shallow = '#5d7f6b', deep = '#0f2f38' }) {
  const { attribute, color, mix, mx_noise_float, mx_noise_vec3, normalView, cameraViewMatrix, positionWorld, smoothstep, vec3, vec4, float } = TSL;
  const geometry = new THREE.PlaneGeometry(size, size, cells, cells).rotateX(-Math.PI / 2), { position } = geometry.attributes;
  const depth = new Float32Array(position.count);
  for (let i = 0; i < position.count; i++) depth[i] = level - height(position.getX(i) + at[0], position.getZ(i) + at[1]);
  geometry.setAttribute('depth', new THREE.BufferAttribute(depth, 1));
  const down = attribute('depth', 'float'), p = positionWorld.xz, wave = (scale, speed) => mx_noise_vec3(vec3(p.x.mul(scale).add(time.mul(speed)), p.y.mul(scale).sub(time.mul(speed * 0.6)), time.mul(0.25))).xy;
  const slope = wave(0.9, 0.22).mul(0.035).add(wave(3.1, -0.4).mul(0.03));
  const material = new THREE.MeshStandardNodeMaterial({ transparent: true, metalness: 0, roughness: 0.06, depthWrite: false });
  material.normalNode = cameraViewMatrix.mul(vec4(vec3(slope.x, 1, slope.y).normalize(), 0)).xyz.normalize();
  const edge = smoothstep(0.1, 0.0, down.add(mx_noise_float(vec3(p.mul(2.4), time.mul(0.4))).mul(0.05)));
  material.colorNode = mix(mix(color(shallow), color(deep), smoothstep(0.05, 1.3, down)), color('#dfe6e0'), edge.mul(0.55));
  material.opacityNode = smoothstep(0.0, 0.07, down).mul(mix(float(0.45), float(0.96), smoothstep(0.05, 1.0, down)));
  const mesh = new THREE.Mesh(geometry, material);
  mesh.name = 'water';
  mesh.position.set(at[0], level, at[1]);
  mesh.receiveShadow = true;
  return mesh;
}
