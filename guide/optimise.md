# Optimise

Measure, fix the first cause, measure again. Never several fixes at once.

## Budgets to start from

| | Phone | Desktop |
|---|---|---|
| Frame | 16.7 ms at 60, 33 ms at 30 | 16.7 ms |
| Draw calls | under about 200 | under about 1000 |
| Triangles | under about 500,000 | a few million |
| Texture size | 1024, 2048 for the hero | 2048 |
| First download (web) | under 10 MB | under 30 MB |

Starting points from practice, not laws. Test on the weakest phone you support.

## Read `speed` (web)

`game-mcp speed my-game press:Enter step:300` plays the script, then times the frame it ends on with the real graphics card. End on the heaviest moment: the big fight, the widest view.

- **start**: how long a player waits. `ready_ms` until the page is at rest, `longest_ms` the longest time in which no tap is answered, `busiest` the script that did it, `mb` and `files` what was loaded. Its `findings` say what is too much. Time the start on this machine; a phone is often 3 to 5 times slower.
- **causes**, the most costly first. Each was left out and the time compared, so it is measured, not guessed. `saves_ms` is what you win without it. An empty list: nothing stands out.
- **its pixels**: costs less in a smaller window. A simpler material, less see-through area. **draw calls**: too many separate things. **triangles**: guide heavy. **rules**: your own code.
- **saves_at_half_size_ms** is large: the whole picture costs pixels. Lower the pixel ratio before anything else.
- **fps** has no limit here; a player's screen shows 60 or 120 at most. It is this machine, one still moment, without loading or sound. A phone is often many times slower: leave much room, and try the real phone. An emulator uses the computer's card and says nothing.
- `--against ../old-build`: which of two builds is faster, or that the difference is noise. Do nothing else on the machine meanwhile.

Too heavy to `play` or `look` at in software, or WebGPU only: `--gpu` (MCP: `open` with `gpu`). Pictures then differ a little between machines, so not for tests that compare them.

## On a real phone

`game-mcp serve my-game --phone`, open the address on a phone in the same Wi-Fi, play for a minute or two. It prints when the game was there, then every 5 seconds the pictures a second, and FOUND for what is wrong. Do this early: a game that started in 5 s on a fast computer took 18 s on an iPhone, and ran at 60 fps for half a minute before the warm phone fell to 45. Everyone in that Wi-Fi can read the folder meanwhile.

What helped there, in this order: models as files instead of made by code at every start (18 s became 1 s); all that never moves merged into one mesh for each material; half the pictures while nobody touches the screen and only small things move.

## Read `measure`

- **step_ms** is the time of your code and of handing work to the GPU. Pictures are drawn in software here, so for the frame rate use `speed`. High max with low median: something big happens now and then, such as loading or garbage collection.
- **before and after**: what grows and never shrinks is a leak. Measure 600 steps to be sure.
- **draw_calls** too high: InstancedMesh for repeats, merge what never moves, one atlas, fewer materials. Unity: SRP Batcher, static batching, GPU instancing.
- **triangles** too high: see `heaviest`. guide heavy.
- **network**: guide online.

## The usual causes, in the order to try

1. Too much drawn: hidden, far or tiny objects. Distance limit, fog, LOD.
2. New objects every step: reuse vectors, pool bullets and effects.
3. Everything checks everything: a grid, so each enemy looks only at its neighbours.
4. Too many pixels: pixel ratio at most 2, fewer full-screen effects, less transparent overlap.
5. Shadows: one light, a smaller map, bake the rest.
6. Work that need not be done each step: spread path finding and AI over several steps.
7. A slow start: things that code makes at every start. Make them once and keep them as files (.glb), make the rest when it is needed, a little in each step, or in a Worker. Show a picture that moves meanwhile.
8. Loading (guide heavy): compress meshes (Draco or Meshopt) and textures (KTX2; ASTC in Unity), load the next level while playing.

## Reliable

- Rules run in fixed steps and a seeded random, so a bug can be replayed.
- Cap the time of one frame (0.1 s), or a pause makes everything jump through walls.
- Handle a lost WebGL context, a hidden tab, a missing sound permission and a failed download.
- Save often, with a version, and never overwrite the last good save until the new one is written.
- Keep `play` scripts in CI: exit code 3 means something no longer holds.
