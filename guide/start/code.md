# How to lay out the code

One rule carries the rest: **the rules of the game know nothing of the picture.** They get input and a time step, change plain data, and say what happened. The picture, the sound and the tests read that.

## As big as the game

| Game | Layout |
|---|---|
| One mechanic, a few hundred lines | files: `rules`, `level`, `view`, `sound`, `main` |
| Many levels or enemies, or a file over about 300 lines | the layers below |
| RPG and larger | one folder per area (combat, inventory, quest, shop), each with these layers |

Do not start with the largest. Moving pure rules later is easy; untangling them from the picture is not.

## The layers

| Layer | Holds | May import |
|---|---|---|
| `domain` | the rules: hero, enemy, level, one step of a game | the kit |
| `usecase` | what a person does: start, pause, win, again, keep the record | domain |
| `adapter` | picture, keys, sound, saves, server | domain, the engine; not each other |
| `main` | makes the parts and joins them; the clock; the hook | all |

What a use case needs from outside (a store) it describes itself; the adapter follows that description, and a test gives it plain memory.

Often in the wrong place: hit stop and slow motion change the time of the rules, so they belong in the use case, not in the picture. Numbers for balance belong in the domain, colours in the picture.

## Domain-driven, as far as it helps

- **One word for one thing**, the same in the design, the code and the talk: `carrot`, `dash`, `scent`.
- **Who owns a rule keeps it.** The inventory refuses the item when it is full, not the button.
- **Events, not calls**, between areas: combat says "enemy died" with what others need to know; quest and shop listen.
- **The same word may differ per area.** An item has damage in combat and a price in the shop. Two small types, joined by an id.
- Skip repositories, factories and a service for each verb until something needs them.

## three.js

```text
index.html  jsconfig.json  package.json
src/
  domain/    game.js  hero.js  fox.js  island.js
  usecase/   session.js
  adapter/   keys.js  sound.js  storage.js  words.js
    view/    view.js  camera.js  sky.js  hero.js  models.js
  kit/       copied from this guide
  main.js
tests/  bots/  vendor/
```

- Files with functions `camera.js`, with a class `World.js`; `camelCase` values, `PascalCase` classes, always `===`.
- Only `adapter/view` imports three. `scene`, `camera` and `renderer` do not leave it.
- Make vectors, materials and geometries once, not each frame. Hide a light instead of removing it.
- Leaving a level: `dispose()` its geometries, materials and textures; removing them from the scene frees nothing on the GPU.
- Types without a build: `checkJs` and `strict` in `jsconfig.json`, shapes as JSDoc `@typedef`, then `tsc -p jsconfig.json`.

## Unity

```text
Assets/Game/
  Domain/   Game.Domain.asmdef     "noEngineReferences": true
  UseCase/  Game.UseCase.asmdef    references Domain
  Adapter/  Game.Adapter.asmdef    MonoBehaviours, input, sound, saves
  Data/     ScriptableObjects: numbers and content
  Tests/    Game.Tests.asmdef
Assets/ThirdParty/
```

- `noEngineReferences` makes the compiler refuse UnityEngine in the rules.
- One MonoBehaviour per file, named like the file. Namespaces follow the folders.
- `PascalCase` types, methods and properties; `_camelCase` private fields; interfaces start with `I`; `[SerializeField] private`, not public fields.
- No spaces in file names. Commit the `.meta` files.

## Tests that stay with the game

1. **Rules**, each on its own, without a browser: `node --test`. Unity: Edit Mode tests on `Game.Domain`.
2. **Whole games**: bots play 12 seeds, the ends are kept in a file. A change of the code must not change them; a change of the balance does, on purpose.
3. **Balance**: the careful bot wins more often than the greedy one, doing nothing never wins.
4. **The fence** (web; in Unity the asmdef does it): read the imports of every file and fail when one points outwards, or when the rules use `document`, `Date.now` or `Math.random`.
5. **The real thing**: one `game-mcp play` with a bot and an `expect`.

Moving code around? First record 2 and some pictures with the old code. Same input, same end, same pixels: then it was only moved.

## Saves

Write `{ version, ...data }`. Raise the version when the shape changes, with a step from each old version to the next and a test with an old save. A broken or forbidden store means a fresh start, never a crash. Leave a save from a newer version alone. Save when something is won or bought, not each frame.

Sources: discoverthreejs.com (World app, tips), the three.js manual on disposing, unity.com how-to pages on naming and project organisation, the Unity manual on assembly definitions, gameprogrammingpatterns.com.
