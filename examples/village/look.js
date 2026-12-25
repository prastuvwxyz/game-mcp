// Rain and post-processing for three.js. Pass your THREE, so there is only one of it in the game.

/** Rain around the camera. The GPU moves the drops, so ten thousand cost one draw call. `random` from make.js keeps pictures the same. */
export function rain(THREE, { count = 4000, area = 30, height = 16, speed = 18, length = 0.45, color = '#bcd2ff', opacity = 0.35, random = Math.random } = {}) {
  const at = new Float32Array(count * 6), end = new Float32Array(count * 2);
  for (let i = 0; i < count; i++) {
    const drop = [random(), random(), random()];
    at.set([...drop, ...drop], i * 6);
    end[i * 2 + 1] = 1;
  }
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.BufferAttribute(at, 3));
  geometry.setAttribute('end', new THREE.BufferAttribute(end, 1));
  const material = new THREE.ShaderMaterial({
    transparent: true, depthWrite: false,
    uniforms: { time: { value: 0 }, eye: { value: new THREE.Vector3() }, box: { value: new THREE.Vector3(area, height, area) }, fall: { value: new THREE.Vector2(speed, length) }, color: { value: new THREE.Color(color) }, opacity: { value: opacity } },
    vertexShader: `uniform float time; uniform vec3 eye, box; uniform vec2 fall; attribute float end;
      void main() {
        vec3 p = position * box;
        p.y -= time * fall.x;
        p = mod(p - eye, box) - box * 0.5 + eye; // the same drops always surround the camera
        p.y += end * fall.y;
        gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.0);
      }`,
    fragmentShader: 'uniform vec3 color; uniform float opacity; void main() { gl_FragColor = vec4(color, opacity);\n#include <tonemapping_fragment>\n#include <colorspace_fragment>\n}',
  });
  const object = new THREE.LineSegments(geometry, material);
  object.name = 'rain';
  object.frustumCulled = false;
  return {
    object,
    update(dt, camera) {
      material.uniforms.time.value += dt;
      material.uniforms.eye.value.copy(camera.position);
    },
  };
}

/** Bloom, contrast, saturation and dark corners in three small passes. Use renderer.toneMapping as usual; it is applied at the end. */
export function post(THREE, renderer, { bloom = 0.6, bright = 1, contrast = 1.08, saturation = 1.1, corners = 0.35 } = {}) {
  const target = scale => new THREE.WebGLRenderTarget(1, 1, { type: THREE.HalfFloatType, samples: scale === 1 ? 4 : 0, depthBuffer: scale === 1 });
  const full = target(1), glow = [target(4), target(4)];
  const view = new THREE.Scene(), camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2));
  quad.name = 'post-processing';
  quad.frustumCulled = false;
  view.add(quad);
  const pass = (uniforms, body, toneMapped = false) => new THREE.ShaderMaterial({
    uniforms, depthTest: false, depthWrite: false, toneMapped,
    vertexShader: 'varying vec2 at; void main() { at = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }',
    fragmentShader: `varying vec2 at; ${body}`,
  });
  // Only what is brighter than `bright` glows; blurred once sideways, once up and down, at a quarter of the size.
  const blur = pass({ image: { value: null }, by: { value: new THREE.Vector2() }, bright: { value: 0 } }, `
    uniform sampler2D image; uniform vec2 by; uniform float bright;
    void main() {
      vec3 sum = vec3(0.0); float all = 0.0;
      for (int i = -6; i <= 6; i++) { float w = exp(-float(i * i) / 14.0); sum += w * max(vec3(0.0), min(texture2D(image, at + by * float(i)).rgb, vec3(20.0)) - bright); all += w; }
      gl_FragColor = vec4(sum / all, 1.0);
    }`);
  const last = pass({ image: { value: full.texture }, glow: { value: glow[1].texture }, bloom: { value: bloom }, grade: { value: new THREE.Vector3(contrast, saturation, corners) } }, `
    uniform sampler2D image, glow; uniform float bloom; uniform vec3 grade;
    void main() {
      vec3 c = texture2D(image, at).rgb + texture2D(glow, at).rgb * bloom;
      c = mix(vec3(dot(c, vec3(0.2126, 0.7152, 0.0722))), c, grade.y);
      c = pow(max(c, 0.0) / 0.18, vec3(grade.x)) * 0.18; // contrast around middle grey
      c *= 1.0 - grade.z * smoothstep(0.35, 0.85, distance(at, vec2(0.5)));
      gl_FragColor = vec4(c, 1.0);
      #include <tonemapping_fragment>
      #include <colorspace_fragment>
    }`, true);
  const size = new THREE.Vector2();
  function draw(material, to) {
    quad.material = material;
    renderer.setRenderTarget(to);
    renderer.render(view, camera);
  }
  return {
    settings: last.uniforms,
    render(scene, eye) {
      renderer.getDrawingBufferSize(size);
      if (full.width !== size.x || full.height !== size.y) {
        full.setSize(size.x, size.y);
        for (const it of glow) it.setSize(Math.ceil(size.x / 4), Math.ceil(size.y / 4));
      }
      renderer.setRenderTarget(full);
      renderer.render(scene, eye);
      const { image, by, bright: least } = blur.uniforms;
      [image.value, least.value] = [full.texture, bright];
      by.value.set(1 / glow[0].width, 0);
      draw(blur, glow[0]);
      [image.value, least.value] = [glow[0].texture, 0];
      by.value.set(0, 1 / glow[0].height);
      draw(blur, glow[1]);
      draw(last, null);
    },
    dispose() { for (const it of [full, ...glow, blur, last, quad.geometry]) it.dispose(); },
  };
}
