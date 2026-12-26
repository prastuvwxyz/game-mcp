// Wind, and grass that bends in it, for WebGPURenderer (three.js, TSL). Pass THREE from 'three/webgpu' and TSL from 'three/tsl'.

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
  const { attribute, cameraViewMatrix, color, hash, instanceIndex, mix, positionLocal, vec4 } = TSL;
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
