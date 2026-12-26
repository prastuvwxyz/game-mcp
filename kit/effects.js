// Shows effects in three.js: the sheets of `game-mcp effect`, and the trail behind a blade. Works with both renderers.
// Pass your THREE, so there is only one of it in the game. Feed update() the dt of the game: a hit stop then freezes effects too.

/**
 * All effects that use one sheet, in one draw call. `sheet` is what `game-mcp effect` printed; `map` its texture.
 * When more than `max` are shown at once, the oldest goes.
 */
export class EffectSheet {
  live = [];
  constructor(THREE, map, sheet, { max = 32 } = {}) {
    Object.assign(this, { THREE, sheet, max });
    map.colorSpace = THREE.SRGBColorSpace;
    map.generateMipmaps = false; // small copies would mix the frames
    map.minFilter = THREE.LinearFilter;
    const geometry = new THREE.BufferGeometry(), corners = max * 4;
    for (const [name, size] of [['position', 3], ['uv', 2], ['color', 3]]) geometry.setAttribute(name, new THREE.BufferAttribute(new Float32Array(corners * size), size).setUsage(THREE.DynamicDrawUsage));
    geometry.setIndex(Array.from({ length: max }, (_, i) => [0, 1, 2, 2, 1, 3].map(k => i * 4 + k)).flat());
    geometry.setDrawRange(0, 0);
    this.mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({
      map, vertexColors: true, transparent: true, depthWrite: false, side: THREE.DoubleSide, fog: !sheet.glows, toneMapped: false,
      blending: sheet.glows ? THREE.AdditiveBlending : THREE.NormalBlending,
    }));
    this.mesh.name = `effects ${sheet.kind}`;
    this.mesh.frustumCulled = false; // its squares are anywhere
    this.mesh.renderOrder = sheet.glows ? 2 : 1;
  }

  /**
   * Shows one at `at` (Vector3), `size` metres wide. It faces the camera, unless `facing` (Quaternion) says how it lies, as a slash
   * in the plane of its swing. `turn` in radians: give each hit another one, or they look like stamps. `low`: `at` is the ground
   * below it, for dust. `color` tints it. Returns it: change `at` to let it follow, or call stop().
   */
  show(at, { size = 1, turn = 0, facing = null, low = false, color = '#ffffff', speed = 1 } = {}) {
    if (this.live.length >= this.max) this.live.shift();
    const one = { at: at.clone(), size, turn, facing: facing?.clone(), low, color: new this.THREE.Color(color), speed, age: 0, stop: () => { one.age = Infinity; } };
    this.live.push(one);
    return one;
  }

  /** Call once for each frame that is drawn, after the camera has moved. */
  update(dt, camera) {
    const { sheet, THREE, live } = this, { position, uv, color } = this.mesh.geometry.attributes;
    for (const one of live) one.age += dt * one.speed;
    this.live = live.filter(one => one.age < (sheet.looped ? Infinity : sheet.seconds));
    const corner = new THREE.Vector3(), eye = camera.getWorldQuaternion(new THREE.Quaternion());
    this.live.forEach((one, i) => {
      const frame = Math.floor(one.age / sheet.seconds * sheet.frames + 1e-6) % sheet.frames;
      const column = frame % sheet.columns, row = Math.floor(frame / sheet.columns), c = Math.cos(one.turn), s = Math.sin(one.turn);
      for (let k = 0; k < 4; k++) {
        const right = k & 1, up = k >> 1, x = right - 0.5, y = up - (one.low ? 0.12 : 0.5);
        corner.set(x * c - y * s, x * s + y * c, 0).multiplyScalar(one.size).applyQuaternion(one.facing ?? eye).add(one.at);
        position.setXYZ(i * 4 + k, corner.x, corner.y, corner.z);
        uv.setXY(i * 4 + k, (column + right) / sheet.columns, 1 - (row + 1 - up) / sheet.rows);
        color.setXYZ(i * 4 + k, one.color.r, one.color.g, one.color.b);
      }
    });
    for (const part of [position, uv, color]) part.needsUpdate = true;
    this.mesh.geometry.setDrawRange(0, this.live.length * 6);
  }
}

/**
 * The light a blade leaves behind. Each step give it the two ends of the edge in the world: `trail.update(dt, grip, point)`,
 * or `null` when nothing swings; the rest then runs out by itself. A swing is only a few frames long, so the way between two
 * of them is made round. `seconds` is how long the light stays.
 */
export class Trail {
  past = [];
  constructor(THREE, { seconds = 0.14, color = '#ffd27a', max = 40, smooth = 5 } = {}) {
    Object.assign(this, { THREE, seconds, smooth, max, color: new THREE.Color(color) });
    const geometry = new THREE.BufferGeometry(), rows = max * smooth + 1;
    for (const name of ['position', 'color']) geometry.setAttribute(name, new THREE.BufferAttribute(new Float32Array(rows * 6), 3).setUsage(THREE.DynamicDrawUsage));
    geometry.setIndex(Array.from({ length: rows - 1 }, (_, i) => [0, 1, 2, 2, 1, 3].map(k => i * 2 + k)).flat());
    geometry.setDrawRange(0, 0);
    // Black adds nothing: the light fades by its colour.
    this.mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ vertexColors: true, transparent: true, depthWrite: false, side: THREE.DoubleSide, blending: THREE.AdditiveBlending, fog: false, toneMapped: false }));
    this.mesh.name = 'trail';
    this.mesh.frustumCulled = false;
    this.mesh.renderOrder = 2;
  }

  update(dt, grip = null, point = null) {
    for (const one of this.past) one.age += dt;
    if (grip && point) {
      if (this.ended) this.past = []; // a new swing is not tied to the last one
      if (dt > 0 || !this.past.length) this.past.unshift({ age: 0, ends: [grip.clone(), point.clone()] });
    }
    this.ended = !grip;
    this.past = this.past.filter(one => one.age < this.seconds).slice(0, this.max);
    const { position, color } = this.mesh.geometry.attributes, { past, smooth } = this;
    const rows = past.length > 1 ? (past.length - 1) * smooth + 1 : 0;
    for (let row = 0; row < rows; row++) {
      const i = Math.min(Math.floor(row / smooth), past.length - 2), t = row / smooth - i;
      const [a, b, c, d] = [i - 1, i, i + 1, i + 2].map(n => past[Math.max(0, Math.min(past.length - 1, n))]);
      const left = 1 - (b.age + (c.age - b.age) * t) / this.seconds;
      const [grip, point] = [0, 1].map(end => ['x', 'y', 'z'].map(k => { // Catmull-Rom: round, through every place the blade was
        const [p, q, r, s] = [a, b, c, d].map(one => one.ends[end][k]);
        return q + 0.5 * t * (r - p + t * (2 * p - 5 * q + 4 * r - s + t * (3 * (q - r) + s - p)));
      }));
      const wide = 0.7 * left; // only the outer part of the blade shines, and it runs out in a tip
      position.setXYZ(row * 2, ...point.map((n, k) => n + (grip[k] - n) * wide));
      position.setXYZ(row * 2 + 1, ...point);
      color.setXYZ(row * 2, 0, 0, 0);
      color.setXYZ(row * 2 + 1, ...['r', 'g', 'b'].map(k => this.color[k] * left * left));
    }
    position.needsUpdate = color.needsUpdate = true;
    this.mesh.geometry.setDrawRange(0, Math.max(0, rows - 1) * 6);
  }
}
