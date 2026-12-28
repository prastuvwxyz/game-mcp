# Effects: a sheet of frames

`game-mcp effect slash slash.png`, in a shell, draws all frames of one effect in one .png and prints `columns`, `rows`, `frames`, `seconds`, `looped` and `glows`. In the game it is one square with one texture: cheap on a phone, the same in every engine.

| Kind | For | Loops |
|---|---|---|
| lightning | A strike from the sky, a shock between two points (turn and stretch it) | no |
| slash | The trail of a sword or a claw | no |
| flame | Torch, burning ground, a hot fist | yes |
| burst | Explosion, a thing picked up | no |
| hit | A blow that lands | no |
| splash | Water thrown up: a landing in water, a blow of water | no |
| slam | A heavy blow on the ground: a flat ring, cracks, stones. Its ground is at 0.80 of the height, that of a splash at 0.86 | no |
| dust | A foot that lands, runs or stops; a heavy fall | no |

Colours go from the hot middle to the edge: `--colours '#ffffff,#ffe45c,#ff7a1a'`. Take them from the character, so an effect says who did it. The middle is nearly white, or it does not look hot.

`--ink` draws it flat, as by hand: a torn hard edge, 13 pictures a second, and the last colour is the outline: `--ink --colours '#ffffff,#8fdcff,#0c1216'`. Take it for flat, comic and anime figures: soft light beside a hard shape looks pasted on. It is not additive.

## Show it

three.js, with `kit/web/effects.js` (`game-mcp guide kit/web/effects.js --copy-to .`). All that use one sheet cost one draw call:

```js
import { EffectSheet, Trail } from './effects.js';
const hits = new EffectSheet(THREE, await new THREE.TextureLoader().loadAsync('hit.png'), sheet); // sheet: as printed
scene.add(hits.mesh);
hits.show(contact, { size: 1.5, turn: Math.random() * 6 }); // another turn each time, or hits look like stamps
dust.show(foot, { size: 1.2, low: true });                  // stands on the ground
slashes.show(middle, { size: 2, facing: swing });           // lies in the plane of the swing
hits.update(dt, camera);                                    // each frame, after the camera moved
```

A swing: a `Trail` follows the real blade, so it always fits the animation. For a figure of `game-mcp puppet`: fire or water, **guide puppet-parts**. The slash sheet is for claws, for 2D, and for a blow without a blade.

```js
const trail = new Trail(THREE, { color: '#ffd27a' });
scene.add(trail.mesh);
trail.update(dt, active ? grip : null, active ? point : null); // both ends of the edge, in the world
```

Unity: Particle System with Texture Sheet Animation (tiles = columns x rows), one particle, lifetime = seconds, shader Particles/Unlit, Additive when it `glows`, else Alpha. Import the texture without mip maps.

## Dark figures, and light

A silhouette is dark, not without colour: the field and the effects carry it. `kit/web/light.js` and `kit/web/bloom.js`, for a 2D canvas; the rules fit every engine.

- **The figure stays black, the blow is the lamp.** No outline around an effect here: it melts into the body and looks like a sticker. A sharp, nearly white heart, and light that falls off without a step: `drawTrail`, with `game-mcp figure --trail-points`.
- Four fifths of a slim figure are black, two thirds of one with a cape. Only what lies behind it (the inside of a cape, the far leg) is a little paler, never as pale as the field. Grey that shines looks like a hole: `Bloom` keeps it dark.
- Black on black is gone. Hold arms and weapon beside the body, not in front of it; where the near arm must cross it, `figure` draws light on its edge. Look at every move once as a black shape: is each hand still there?
- **The light touches things.** The edge of each body on that side (`rim`), the ground, the air behind the figures. This does more than a larger effect. Between blows the moon does it, weakly.
- **A theme is data:** colours of sky, hills, ground and mist, one lamp for the hero, one for the enemy. Two lamps far apart (blue, orange) say whose blow it was. Another level, another theme, the same sheets.
- The field is of middle tone behind the figures, or black is lost on it; it gets darker for 0.3 s when a heavy blow lands. Dust and mist stay near its colour.
- Order: sky, hills, light in the air, ground with a weak mirror, wide trail, bodies with their edges, heart of the trail, drops, blurred grass in front, bloom, dark corners.
- Cheap: what stands still is drawn once; `glow` is one picture for each colour; `Bloom` works at a quarter of the size; drops of one colour are one path; `Quality` draws fewer pixels on a slow phone.

## Make it hit

- Start it on the frame of the contact, not of the key. Then stop the game for 0.05 s and push the enemy back: guide feel.
- Additive light is lost on a bright ground, and takes its colour. There, use normal blending: `glows: false`.
- One strong shape is read faster than five. Layer two at most: the trail, then a hit where it lands.
- An effect is over in 0.2 to 0.6 s. If it hides the next attack of the enemy, make it smaller.
