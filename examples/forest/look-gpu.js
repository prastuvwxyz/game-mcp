// Rain and post-processing for WebGPURenderer (three.js, TSL); kit/web/look.js is the same for WebGLRenderer.
// Pass THREE from 'three/webgpu' and TSL from 'three/tsl'.

/** Rain around the camera, moved by the GPU in one draw. `time` is a uniform of seconds, so a test sees the same drops. */
export function rain(THREE, TSL, time, { count = 6000, area = 24, height = 14, speed = 15, length = 0.38, color = '#c9d6e6', opacity = 0.28, random = Math.random } = {}) {
  const { attribute, cameraPosition, mod, vec3 } = TSL;
  const at = new Float32Array(count * 6), end = new Float32Array(count * 2);
  for (let i = 0; i < count; i++) {
    const drop = [random(), random(), random()];
    at.set([...drop, ...drop], i * 6);
    end[i * 2 + 1] = 1;
  }
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.BufferAttribute(at, 3));
  geometry.setAttribute('end', new THREE.BufferAttribute(end, 1));
  const box = vec3(area, height, area), material = new THREE.LineBasicNodeMaterial({ color, opacity, transparent: true, depthWrite: false });
  // The same drops always surround the camera.
  const drop = mod(attribute('position', 'vec3').mul(box).sub(vec3(0, time.mul(speed), 0)).sub(cameraPosition), box).sub(box.mul(0.5)).add(cameraPosition);
  material.positionNode = drop.add(vec3(attribute('end', 'float').mul(0.06), attribute('end', 'float').mul(length), 0));
  const drops = new THREE.LineSegments(geometry, material);
  drops.name = 'rain';
  drops.frustumCulled = false;
  return drops;
}

/**
 * Dark in corners, glow, contrast, saturation and dark edges. `ao` and `bloom` are the functions of three's own addons
 * (tsl/display/GTAONode.js, BloomNode.js); leave one out and it costs nothing. Call `finish.render()` instead of renderer.render.
 */
export function post(THREE, TSL, renderer, scene, camera, { ao, bloom, glow = 0.35, bright = 1, contrast = 1.06, saturation = 1.08, corners = 0.25 } = {}) {
  const { distance, float, luminance, max, mix, pass, pow, renderOutput, screenUV, smoothstep, vec2, vec3, vec4 } = TSL;
  const finish = new THREE.RenderPipeline(renderer), drawn = pass(scene, camera), picture = drawn.getTextureNode('output');
  let colour = picture.rgb;
  if (ao) {
    const dark = ao(drawn.getTextureNode('depth'), null, camera);
    dark.resolutionScale = 0.5; dark.radius.value = 0.6;
    colour = colour.mul(mix(float(1), dark.getTextureNode().r, 0.8));
  }
  if (bloom) colour = colour.add(bloom(picture, glow, 0.4, bright).rgb);
  colour = mix(vec3(luminance(colour)), colour, saturation);
  colour = pow(max(colour, 0).div(0.18), vec3(contrast)).mul(0.18); // contrast around middle grey
  colour = colour.mul(smoothstep(0.35, 0.85, distance(screenUV, vec2(0.5))).mul(corners).oneMinus());
  finish.outputColorTransform = false;
  finish.outputNode = renderOutput(vec4(colour, 1)); // tone mapping and sRGB once, at the very end
  return finish;
}
