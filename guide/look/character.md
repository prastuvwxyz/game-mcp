# Characters made of parts, 3D and 2D

Make a character as parts that fit each other: you can finish one part at a time, and swap hair, armour and weapons in the game. Proven tools all work this way: Unity UMA and Unreal's modular characters in 3D, Spine skins and the LPC sprite generator in 2D.

## Four rules

1. **One skeleton.** Every part that bends is skinned to the same bones: same names, same rest pose. Only the body file owns the animations.
2. **Fixed borders.** Decide once where parts meet (neck, wrist, waist, ankle) and hide the border under a collar, cuff, belt or boot.
3. **Hard things hang on a bone.** Sword, shield, hat: no skinning, a child of the hand or head bone. The origin is where it is held.
4. **Hide what is covered.** Take away the skin under a boot, or it shows through when the leg bends.

## Order in 3D

1. Drawing: front, back, left, right, arms out, the same height in each. Count the fingers.
2. Body without clothes: shape, then count and look at hands and feet close up.
3. Few triangles, UV map, then bake the detail into a normal map.
4. Skeleton and weights. Walk, crouch, raise the arms **before** making clothes.
5. Head and hair, then clothes and boots, then one weapon. Each part is its own .glb.
6. Texture: last, when the shape is final.
7. `model` on all files together: `model check body.glb hair.glb boots.glb`.
8. Put them in the game; `inspect` and `measure`.

| Finding of `model` | What you see in the game |
|---|---|
| small holes | dark specks that do not go away when you repaint |
| bones not in the body | the part stays still while the body walks |
| bones in another place | the part floats next to the body |
| vertices follow no bone | long spikes back to the start |
| over the budget | slow on phones |

It does not judge beauty or count fingers: take pictures from all sides and close up.

## Joining parts in code

three.js: load each part, then let it follow the skeleton of the body.

```js
const bones = new Map(body.skeleton.bones.map((bone) => [bone.name, bone]));
function wear(part) {                       // part: a SkinnedMesh of another file
  const own = part.skeleton;
  part.bind(new THREE.Skeleton(own.bones.map((bone) => bones.get(bone.name)), own.boneInverses), part.bindMatrix);
  body.parent.add(part);
}
bones.get('Hand_R').add(sword);             // a hard thing
```

Unity: give the part's SkinnedMeshRenderer the `bones` and `rootBone` of the body, matched by name; a hard thing is a child of the hand bone. Many characters on screen: join the worn parts into one mesh.

## The same in 2D

| 3D | 2D, bones (Spine, DragonBones) | 2D, frames (LPC, Aseprite) |
|---|---|---|
| shared skeleton | shared bones, one slot for each part | same sheet: frame size, order, foot point |
| part | attachment in a slot, set by a skin | one picture layer with the same frames |
| covered skin hidden | draw order of the slots | order number of the layer |
| weapon on the hand bone | attachment on the hand bone | layer in front, one behind the body |

- A layer must have **every** animation the body has, or the armour vanishes on that move.
- Some parts need two layers: hair or a cape behind the body, and the rest in front.
- Recolour with a palette instead of drawing again.
- Join the layers into one sheet when the clothes change, not in every frame.
