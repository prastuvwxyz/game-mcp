// Drawn figures in a 3D world (2.5D), for three.js. Pass your THREE. The guide `2.5d` says when to use which kind.

/**
 * An upright picture that stands on its lower edge, takes light, throws a shadow and hides behind things.
 * `picture`: an image, or a canvas you draw on (then call `changed()`). `columns` and `rows`: frames in it. `width`, `height`: of one frame, in metres.
 * `feet`: how much of the frame lies under the feet, 0 to 1. `isLit: false` for what shines by itself.
 *   const hero = paper(THREE, { picture, columns: 8, rows: 5, width: 2, height: 2 });
 *   scene.add(hero.object); hero.show(frame, row, isFlipped); hero.face(camera);
 */
export function paper(THREE, { picture, columns = 1, rows = 1, width = 1, height = 1, feet = 0, isLit = true, isSharp = true }) {
  const map = new THREE.CanvasTexture(picture);
  map.colorSpace = THREE.SRGBColorSpace;
  if (isSharp) { map.magFilter = THREE.NearestFilter; map.minFilter = THREE.NearestFilter; map.generateMipmaps = false; }
  const geometry = new THREE.PlaneGeometry(width, height).translate(0, height * (0.5 - feet), 0), normal = geometry.attributes.normal;
  // Half up: a flat picture with its true normal turns black as soon as the light comes from the side.
  for (let i = 0; i < normal.count; i++) normal.setXYZ(i, 0, Math.SQRT1_2, Math.SQRT1_2);
  // Cut out, not see-through: so the order of drawing does not matter, and the shadow has the shape of the figure.
  const Material = isLit ? THREE.MeshLambertMaterial : THREE.MeshBasicMaterial, material = new Material({ map, alphaTest: 0.5, side: THREE.DoubleSide });
  const object = new THREE.Mesh(geometry, material), uv = geometry.attributes.uv;
  object.castShadow = isLit; object.receiveShadow = false; // its own shadow on it flickers
  let shown = '';
  function show(column = 0, row = 0, isFlipped = false) {
    const key = `${column},${row},${isFlipped}`;
    if (key === shown) return;
    shown = key;
    const [left, right] = [column / columns, (column + 1) / columns], [low, top] = [1 - (row + 1) / rows, 1 - row / rows];
    [[left, top], [right, top], [left, low], [right, low]].forEach(([u, v], i) => uv.setXY(i, isFlipped ? left + right - u : u, v));
    uv.needsUpdate = true;
  }
  show();
  return {
    object, material, show,
    changed() { map.needsUpdate = true; },
    /** Turns to the camera around the upright axis only, or a figure seen from above lies down. */
    face(camera) { object.rotation.y = Math.atan2(camera.position.x - object.position.x, camera.position.z - object.position.z); },
    dispose() { map.dispose(); geometry.dispose(); material.dispose(); },
  };
}

/**
 * Which picture shows a figure that looks along `angle` (0 is +x, a quarter turn is +z), seen by a camera at `eye`.
 * With 8 directions only 5 rows are drawn: 0 front, 1, 2 looks to the right, 3, 4 back. The rest is flipped. With 4: 0 front, 1 to the right, 2 back.
 * `last`: the answer before; it is kept until the figure turned well past the border, so it does not flicker between two.
 */
export function direction(angle, at, eye, count = 8, last = null) {
  const to = Math.atan2(eye.z - at.z, eye.x - at.x), turn = 2 * Math.PI / count, whole = v => ((v % count) + count) % count;
  const now = whole((to - angle) / turn); // 0: looks at the camera
  if (last) { const old = last.isFlipped ? count - last.row : last.row, off = Math.abs(now - old); if (Math.min(off, count - off) < 0.65) return last; }
  const step = whole(Math.round(now)), isFlipped = step > count / 2;
  return { row: isFlipped ? count - step : step, isFlipped };
}
