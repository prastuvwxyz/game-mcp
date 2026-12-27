# Light

`inspect` with find "Light" lists them; `inspect` one light shows shadow map, bias and reach; `set` tries a value; `measure` finds the usual mistakes.

## It is black or flat

1. No light, or intensity 0. three.js Standard, Phong, Lambert and Toon materials need one; Basic does not.
2. Metal without anything to reflect: set `scene.environment` (web), or a reflection probe or skybox (Unity).
3. Units: since three.js r155 light is physical. A PointLight needs far more than 1; try 50 and look.
4. Everything bright and flat: too much ambient. Lower it until the dark side is dark but readable.
5. Colours washed out or dull: textures of colour need `colorSpace = SRGBColorSpace`; use one tone mapping (ACESFilmic, AgX or Neutral) and set the exposure last.

## A setup that works

- One directional light as the sun, warm, 30 to 50 degrees high, casting the only shadow.
- A weak hemisphere or sky light in the opposite, cooler colour.
- One rim or accent light for the hero, if needed. Then stop.

## Shadows

- None: `renderer.shadowMap.enabled`, `castShadow` on light and object, `receiveShadow` on the ground.
- Blocky or cut off: the shadow camera covers too much or too little. Fit it around what is seen, move it with the player.
- Stripes: raise `bias` in tiny steps (-0.0005) or `normalBias` (0.02). Shadow detached from the feet: too much.
- Cost: every shadow light draws the scene again, a point light six times. Bake what never moves; Unity: lightmaps, light probes for moving things.

Check with `shot` at the darkest and the brightest place of a level, and on a phone size.
