// Pictures of three.js things, for a bag, a wheel of weapons, a shop: `icon.style.backgroundImage = `url(${photo(renderer, thing, 160)})`;`
import * as THREE from 'three';

/** The light of a studio: a warm one in front, a cold one from behind. */
export function studio(scene, { key = 3.2, rim = 4, sky = 1.1 } = {}) {
  const front = new THREE.DirectionalLight('#fff1dc', key), back = new THREE.DirectionalLight('#8fc4ff', rim); front.position.set(-2, 3, 4); back.position.set(3, 2, -4);
  scene.add(front, back, new THREE.HemisphereLight('#cfe0ff', '#3a2c28', sky)); return scene;
}

/** A picture of one thing with nothing behind it, from the front, turned by `turn`: for a bag, a wheel, a shop. */
export function photo(renderer, thing, size = 160, turn = [0.35, -0.5, 0]) {
  const scene = studio(new THREE.Scene()), hold = new THREE.Group(), copy = thing.clone(); copy.position.set(0, 0, 0); hold.add(copy); hold.rotation.set(...turn); scene.add(hold);
  const ball = new THREE.Box3().setFromObject(hold), mid = ball.getCenter(new THREE.Vector3()), wide = ball.getSize(new THREE.Vector3()), r = Math.max(wide.x, wide.y) * 0.54, eye = new THREE.OrthographicCamera(-r, r, r, -r, 0.01, 100); eye.position.set(mid.x, mid.y, mid.z + 20); eye.lookAt(mid);
  const target = new THREE.WebGLRenderTarget(size, size, { samples: 4 }), bytes = new Uint8Array(size * size * 4), was = renderer.getRenderTarget(), clear = renderer.getClearAlpha();
  renderer.setRenderTarget(target); renderer.setClearAlpha(0); renderer.clear(); renderer.render(scene, eye); renderer.readRenderTargetPixels(target, 0, 0, size, size, bytes); renderer.setRenderTarget(was); renderer.setClearAlpha(clear); target.dispose();
  const canvas = document.createElement('canvas'); canvas.width = canvas.height = size; const pen = canvas.getContext('2d'), image = pen.createImageData(size, size);
  // Upside down, and in light, not in colours: a picture wants both the other way.
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) { const from = ((size - 1 - y) * size + x) * 4, to = (y * size + x) * 4, a = bytes[from + 3]; for (let k = 0; k < 3; k++) image.data[to + k] = a ? 255 * Math.min(1, bytes[from + k] / a) ** (1 / 2.2) : 0; image.data[to + 3] = a; }
  pen.putImageData(image, 0, 0); return canvas.toDataURL();
}
