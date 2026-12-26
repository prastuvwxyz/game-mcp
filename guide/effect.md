# Effects: a sheet of frames

`game-mcp effect slash slash.png`, in a shell, draws all frames of one effect in one .png and prints `columns`, `rows`, `frames`, `seconds` and `looped`. In the game it is one square with one texture: cheap on a phone, the same in every engine.

| Kind | For | Loops |
|---|---|---|
| lightning | A strike from the sky, a shock between two points (turn and stretch it) | no |
| slash | The trail of a sword or a claw | no |
| flame | Torch, burning ground, a hot fist | yes |
| burst | Hit, explosion, a thing picked up | no |

Colours go from the hot middle to the edge: `--colours '#ffffff,#ffe45c,#ff7a1a'`. Take them from the character, so an effect says who did it. The middle is nearly white, or it does not look hot.

## Show it

three.js:

```js
const sheet = { columns: 4, rows: 4, frames: 16, seconds: 0.5, looped: false }; // as printed
const map = new THREE.TextureLoader().load('slash.png');
map.colorSpace = THREE.SRGBColorSpace;
map.repeat.set(1 / sheet.columns, 1 / sheet.rows);
map.generateMipmaps = false; // small copies would mix the frames
map.minFilter = THREE.LinearFilter;
const effect = new THREE.Sprite(new THREE.SpriteMaterial({ map, depthWrite: false, blending: THREE.AdditiveBlending }));

function show(age) { // seconds since it began; false when it is over
  let frame = Math.floor((age / sheet.seconds) * sheet.frames);
  if (sheet.looped) frame %= sheet.frames;
  if (frame >= sheet.frames) return (effect.visible = false);
  map.offset.set((frame % sheet.columns) / sheet.columns, 1 - (Math.floor(frame / sheet.columns) + 1) / sheet.rows);
  return (effect.visible = true);
}
```

Two at once: `map.clone()` for each, as the place in the sheet belongs to the texture.

A Sprite always faces the camera: right for burst and flame. A slash belongs in the plane of the swing: use a Mesh with a PlaneGeometry and `side: THREE.DoubleSide`.

Unity: Particle System with Texture Sheet Animation (tiles = columns x rows), one particle, lifetime = seconds, shader Particles/Unlit, Additive. Import the texture without mip maps.

## Make it hit

- Start it on the frame of the contact, not of the key. Then stop the game for 0.05 s and push the enemy back: guide feel.
- Additive light is lost on a bright ground. There, use normal blending.
- One strong shape is read faster than five. Layer two at most: slash, then burst where it lands.
- An effect is over in 0.2 to 0.6 s. If it hides the next attack of the enemy, make it smaller.
