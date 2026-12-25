# Optimise

Measure, fix the first cause, measure again. Never several fixes at once.

## Budgets to start from

| | Phone | Desktop |
|---|---|---|
| Frame | 16.7 ms at 60, 33 ms at 30 | 16.7 ms |
| Draw calls | under about 200 to 300 | under about 1000 |
| Triangles | under about 500,000 to 1,000,000 | a few million |
| Texture size | 1024, 2048 for the hero | 2048 |
| First download (web) | under 10 MB | under 30 MB |

Starting points from practice, not laws. Test on the weakest phone you support.

## Read `measure`

- **step_ms** is the time of your code and of handing work to the GPU. Pictures are drawn in software here, so it says nothing about the frame rate of a real GPU; compare before and after on the same machine. High max with low median: something big happens now and then, such as loading or garbage collection.
- **before and after**: what grows and never shrinks is a leak. Measure 600 steps to be sure.
- **draw_calls** too high: InstancedMesh for repeats, merge what never moves, one atlas, fewer materials. Unity: SRP Batcher, static batching, GPU instancing.
- **triangles** too high: see `heaviest`. LOD, simpler models far away, terrain in tiles.
- **network**: guide online.

## The usual causes, in the order to try

1. Too much drawn: hidden, far or tiny objects. Distance limit, fog, LOD.
2. New objects every step: reuse vectors, pool bullets and effects.
3. Everything checks everything: a grid, so each enemy looks only at its neighbours.
4. Too many pixels: pixel ratio at most 2, fewer full-screen effects, less transparent overlap.
5. Shadows: one light, a smaller map, bake the rest.
6. Work that need not be done each step: spread path finding and AI over several steps.
7. Loading: compress meshes (Draco or Meshopt) and textures (KTX2; ASTC in Unity), load the next level while playing.

## Reliable

- Rules run in fixed steps and a seeded random, so a bug can be replayed.
- Cap the time of one frame (0.1 s), or a pause makes everything jump through walls.
- Handle a lost WebGL context, a hidden tab, a missing sound permission and a failed download.
- Save often, with a version, and never overwrite the last good save until the new one is written.
- Keep `play` scripts in CI: exit code 3 means something no longer holds.
