// Many copies of a model, simpler the further away: full, simpler, then a flat picture (three.js, both renderers).

/**
 * The same shape with fewer triangles. `simplifier` is MeshoptSimplifier from three/addons/libs/meshopt_simplifier.module.js,
 * after `await MeshoptSimplifier.ready`. `share` of the triangles to keep; `error` how far a surface may move, as a share of
 * the size: this limit may stop it earlier. The corners are shared with the first model, so it costs hardly any memory.
 */
export function simpler(THREE, simplifier, geometry, share, error = 0.02) {
  const { index, attributes } = geometry;
  if (!index) throw new Error('needs an index: mergeVertices(geometry) from three/addons/utils/BufferGeometryUtils.js');
  const at = attributes.position, places = new Float32Array(at.count * 3);
  for (let i = 0; i < at.count; i++) places.set([at.getX(i), at.getY(i), at.getZ(i)], i * 3);
  const [kept] = simplifier.simplify(new Uint32Array(index.array), places, 3, Math.max(3, Math.floor(index.count * share / 3) * 3), error);
  const out = new THREE.BufferGeometry();
  for (const [name, attribute] of Object.entries(attributes)) out.setAttribute(name, attribute);
  out.setIndex(new THREE.BufferAttribute(at.count > 65535 ? kept : new Uint16Array(kept), 1));
  out.boundingBox = geometry.boundingBox; out.boundingSphere = geometry.boundingSphere;
  return out;
}

/** A photo of the model from the side, on a card with its feet at 0. `edge` is the colour its border fades to. */
export function picture(THREE, renderer, parts, { size = 128, edge = '#3f5a2a' } = {}) {
  const scene = new THREE.Scene(), sun = new THREE.DirectionalLight('#fff', 1.6), box = new THREE.Box3();
  for (const { geometry, material } of parts) {
    scene.add(new THREE.Mesh(geometry, material));
    geometry.computeBoundingBox();
    box.union(geometry.boundingBox);
  }
  sun.position.set(0.6, 1, 0.8);
  scene.add(sun, new THREE.HemisphereLight('#fff', '#998', 2));
  const wide = 2 * Math.max(-box.min.x, box.max.x, -box.min.z, box.max.z), high = box.max.y - box.min.y;
  const eye = new THREE.OrthographicCamera(-wide / 2, wide / 2, box.max.y, box.min.y, 0.1, wide * 4);
  eye.position.z = wide * 2;
  const target = new THREE.RenderTarget(Math.ceil(size * Math.min(1, wide / high)), Math.ceil(size * Math.min(1, high / wide)), { type: THREE.HalfFloatType, generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter });
  const before = { target: renderer.getRenderTarget(), color: renderer.getClearColor(new THREE.Color()).clone(), alpha: renderer.getClearAlpha() };
  renderer.setRenderTarget(target);
  renderer.setClearColor(edge, 0);
  renderer.clear();
  renderer.render(scene, eye);
  renderer.setRenderTarget(before.target);
  renderer.setClearColor(before.color, before.alpha);
  const geometry = new THREE.PlaneGeometry(wide, high).translate(0, high / 2 + box.min.y, 0), { normal: up, uv } = geometry.attributes;
  for (let i = 0; i < up.count; i++) up.setXYZ(i, 0, 1, 0); // lit like the ground, whichever way it turns
  if (renderer.isWebGPURenderer) for (let i = 0; i < uv.count; i++) uv.setY(i, 1 - uv.getY(i)); // its pictures begin at the top
  return { parts: [{ geometry, material: new THREE.MeshLambertMaterial({ map: target.texture, alphaTest: 0.4 }) }], isFlat: true, target };
}

/**
 * `levels`: [{ parts: [{ geometry, material }], to: 40 }, ..., { ...picture(...), to: 400 }], nearest first; `to` in metres.
 * `most` is how many copies there may be. One draw for each part of each level, however many copies there are.
 */
export function lod(THREE, { levels, most = 2000, shadowTo = 1 }) {
  const object = new THREE.Group(), groups = new Map(), it = new THREE.Object3D(), last = new THREE.Vector3(Infinity, 0, 0), counts = levels.map(() => 0);
  const meshes = levels.map(({ parts }, level) => parts.map(({ geometry, material }) => {
    const mesh = new THREE.InstancedMesh(geometry, material, most);
    mesh.name = `level ${level + 1}`;
    mesh.count = 0;
    mesh.frustumCulled = false; // the copies are everywhere
    mesh.castShadow = level < shadowTo; mesh.receiveShadow = true;
    object.add(mesh);
    return mesh;
  }));
  /** Goes back only a little later than it went, so nothing flips to and fro at the border. */
  const levelOf = (spot, d) => {
    let level = levels.findIndex(l => d < l.to);
    if (level < 0) level = levels.length;
    if (spot.level > level && d > (levels[level]?.to ?? 0) * 0.92) return level + 1;
    return level;
  };
  let isNew = true;
  return {
    object, counts,
    /** `spots`: [{ x, y, z, turn, scale }], under a name such as that of their tile. */
    put(name, spots) { groups.set(name, spots.map(spot => ({ turn: 0, scale: 1, ...spot, level: -1 }))); isNew = true; },
    take(name) { groups.delete(name); isNew = true; },
    /** Each step; it works only when the eye has moved a metre. */
    update(eye, step = 1) {
      if (!isNew && last.distanceTo(eye) < step) return false;
      isNew = false; last.copy(eye); counts.fill(0);
      let all = 0;
      for (const spots of groups.values()) {
        for (const spot of spots) {
          if (++all > most) throw new Error(`more than ${most} copies: raise most`);
          spot.level = levelOf(spot, Math.hypot(spot.x - eye.x, spot.y - eye.y, spot.z - eye.z));
          const flat = levels[spot.level];
          if (!flat) continue; // too far to see
          it.position.set(spot.x, spot.y, spot.z);
          it.rotation.y = flat.isFlat ? Math.atan2(eye.x - spot.x, eye.z - spot.z) : spot.turn;
          it.scale.setScalar(spot.scale);
          it.updateMatrix();
          for (const mesh of meshes[spot.level]) mesh.setMatrixAt(counts[spot.level], it.matrix);
          counts[spot.level]++;
        }
      }
      meshes.forEach((parts, level) => { for (const mesh of parts) { mesh.count = counts[level]; mesh.instanceMatrix.needsUpdate = true; } });
      return true;
    },
  };
}
