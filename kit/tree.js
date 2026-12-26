// Broad-leaved trees made in code: a trunk that splits, and cards with leaves, for WebGPURenderer. Pass THREE from 'three/webgpu' and TSL from 'three/tsl'.

/** A cluster of leaves, painted once. */
function leaves(THREE, random, { size = 256, colours = ['#3f5a1f', '#4d6b26', '#5c7a2e', '#6b8a38'] } = {}) {
  const canvas = Object.assign(document.createElement('canvas'), { width: size, height: size }), c = canvas.getContext('2d');
  c.fillStyle = '#4d6b26'; c.globalAlpha = 0.004; c.fillRect(0, 0, size, size); c.globalAlpha = 1; // the colour under what cannot be seen, so mipmaps get no dark edge
  for (let i = 0; i < 95; i++) {
    const a = random() * 6.283, far = Math.sqrt(random()) * size * 0.4, long = size * (0.07 + random() * 0.05);
    c.save();
    c.translate(size / 2 + Math.cos(a) * far, size / 2 + Math.sin(a) * far); c.rotate(a + (random() - 0.5) * 1.8);
    c.fillStyle = colours[Math.floor(random() * colours.length)];
    c.beginPath(); c.moveTo(-long, 0); c.quadraticCurveTo(0, -long * 0.62, long, 0); c.quadraticCurveTo(0, long * 0.62, -long, 0); c.fill();
    c.strokeStyle = '#8aa055'; c.globalAlpha = 0.45; c.lineWidth = 1; c.beginPath(); c.moveTo(-long, 0); c.lineTo(long, 0); c.stroke();
    c.restore();
  }
  const picture = new THREE.CanvasTexture(canvas);
  picture.colorSpace = THREE.SRGBColorSpace; picture.anisotropy = 4;
  return picture;
}

/** One kind of tree; another `random` and `tall` make another kind. `cards`, `leaf` (their size) and `light` are for phones. `spots` are { x, y, z, scale, turn }. Returns a trunk and a crown, one draw each. */
export function trees(THREE, TSL, { spots, tall = 7, blow, bark = '#5b4a39', random = Math.random, cards = 620, leaf: big = 1, light = false }) {
  const { attribute, color, float, mix, mx_noise_float, normalViewGeometry, positionGeometry, positionLocal, texture, uv, vec3 } = TSL;
  const at = [], normal = [], index = [], tips = [], v = (x, y, z) => new THREE.Vector3(x, y, z);
  const branch = (from, way, long, thick, level) => {
    const rings = level === 2 && light ? 2 : 4, sides = level === 2 && light ? 3 : level ? 5 : 8, side = v(way.z, 0, -way.x).lengthSq() < 0.001 ? v(1, 0, 0) : v(way.z, 0, -way.x).normalize(), other = side.clone().cross(way).normalize(), first = at.length / 3;
    let p = from.clone(), go = way.clone();
    for (let r = 0; r <= rings; r++) {
      const t = r / rings, w = thick * (1 - t * 0.55) * (level === 0 && r === 0 ? 1.55 : 1);
      for (let s = 0; s < sides; s++) { const a = s / sides * 6.283, n = side.clone().multiplyScalar(Math.cos(a)).addScaledVector(other, Math.sin(a)); at.push(p.x + n.x * w, p.y + n.y * w, p.z + n.z * w); normal.push(n.x, n.y, n.z); }
      if (r) for (let s = 0; s < sides; s++) { const a = first + (r - 1) * sides + s, b = first + (r - 1) * sides + (s + 1) % sides; index.push(a, a + sides, b, b, a + sides, b + sides); }
      if (r < rings) { go = go.clone().add(v((random() - 0.5) * 0.35, level ? 0.1 : 0.05, (random() - 0.5) * 0.35)).normalize(); p = p.clone().addScaledVector(go, long / rings); }
      if (level === 2 && r > rings / 2 - 1) tips.push(p.clone());
    }
    if (level === 2) return;
    const sprouts = level ? 4 : 8;
    for (let i = 0; i < sprouts; i++) { const a = i / sprouts * 6.283 + random(), up = level ? 0.35 : 0.2 + i * 0.16; branch(p.clone().lerp(from, level ? random() * 0.5 : 0.62 - i * 0.085), v(Math.cos(a), up + random() * 0.4, Math.sin(a)).normalize(), long * (level ? 0.5 : 0.62 - i * 0.03) * (0.85 + random() * 0.3), thick * 0.42, level + 1); }
  };
  branch(v(0, -0.15, 0), v(0, 1, 0), tall * 0.5, tall * 0.027, 0);
  const wood = new THREE.BufferGeometry();
  wood.setAttribute('position', new THREE.Float32BufferAttribute(at, 3)); wood.setAttribute('normal', new THREE.Float32BufferAttribute(normal, 3)); wood.setIndex(index);
  const middle = tips.reduce((a, b) => a.add(b), v(0, 0, 0)).divideScalar(tips.length), far = Math.max(...tips.map(t => t.distanceTo(middle)));
  const lat = [], ln = [], luv = [], shade = [];
  for (let i = 0; i < cards; i++) {
    const c = tips[Math.floor(random() * tips.length)].clone().add(v(random() - 0.5, random() - 0.5, random() - 0.5).multiplyScalar(tall * 0.09)), s = tall * big * (0.075 + random() * 0.05);
    const x = v(random() - 0.5, (random() - 0.5) * 0.5, random() - 0.5).normalize(), y = v(random() - 0.5, random() * 0.9 + 0.2, random() - 0.5).cross(x).normalize();
    // Lit as one round crown, not as hundreds of flat cards.
    const out = c.clone().sub(middle), deep = Math.min(1, out.length() / far), n = out.normalize().add(v(0, 0.35, 0)).normalize();
    for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, -1], [1, 1], [-1, 1]]) { lat.push(c.x + (x.x * a + y.x * b) * s, c.y + (x.y * a + y.y * b) * s, c.z + (x.z * a + y.z * b) * s); ln.push(n.x, n.y, n.z); luv.push((a + 1) / 2, (b + 1) / 2); shade.push(0.3 + 0.7 * deep * deep); }
  }
  const crown = new THREE.BufferGeometry();
  crown.setAttribute('position', new THREE.Float32BufferAttribute(lat, 3)); crown.setAttribute('normal', new THREE.Float32BufferAttribute(ln, 3)); crown.setAttribute('uv', new THREE.Float32BufferAttribute(luv, 2)); crown.setAttribute('shade', new THREE.Float32BufferAttribute(shade, 1));
  const place = new Float32Array(spots.flatMap(s => [s.x, s.y, s.z]));
  const trunk = new THREE.MeshStandardNodeMaterial({ roughness: 0.95 }), leaf = new THREE.MeshLambertNodeMaterial({ side: THREE.DoubleSide, alphaTest: 0.42 });
  const grain = mx_noise_float(positionGeometry.mul(vec3(9, 1.6, 9))).mul(0.5).add(0.5);
  trunk.colorNode = mix(color(bark).mul(0.55), color(bark).mul(1.25), grain);
  const picture = texture(leaves(THREE, random), uv());
  leaf.colorNode = picture.rgb.mul(attribute('shade', 'float')).mul(mx_noise_float(attribute('place', 'vec3').mul(1.7)).mul(0.28).add(1));
  leaf.normalNode = normalViewGeometry; // not turned round for the back of a card
  leaf.opacityNode = picture.a;
  leaf.emissiveNode = picture.rgb.mul(attribute('shade', 'float')).mul(0.05);
  if (blow) { const sway = up => blow(attribute('place', 'vec3'), up).mul(0.55); trunk.positionNode = positionLocal.add(sway(positionGeometry.y.div(tall).max(0))); leaf.positionNode = positionLocal.add(sway(positionGeometry.y.div(tall).max(0))).add(blow(attribute('place', 'vec3').add(positionGeometry.mul(3)), float(0.4)).mul(0.5)); }
  const it = new THREE.Object3D(), group = new THREE.Group();
  for (const [geometry, material, name] of [[wood, trunk, 'trunks'], [crown, leaf, 'crowns']]) {
    geometry.setAttribute('place', new THREE.InstancedBufferAttribute(place, 3));
    const mesh = new THREE.InstancedMesh(geometry, material, spots.length);
    spots.forEach((s, i) => { it.position.set(s.x, s.y, s.z); it.rotation.y = s.turn; it.scale.setScalar(s.scale); it.updateMatrix(); mesh.setMatrixAt(i, it.matrix); });
    mesh.name = name; mesh.castShadow = mesh.receiveShadow = true;
    group.add(mesh);
  }
  group.name = 'trees';
  return group;
}
