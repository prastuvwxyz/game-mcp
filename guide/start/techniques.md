# Techniques

Start from the problem. Most games need under ten of these. "Kit" is tested JavaScript in this guide (`kit/web/path.js`); copy the file into the game. Unity has much of it built in.

## Rules and time

| Problem | Technique | Kit / Unity | Not needed when |
|---|---|---|---|
| Different on every machine | Fixed step: collect frame time, run whole steps, draw in between | guide hook / FixedUpdate | nothing moves |
| A bug nobody can repeat | One seeded random for the rules | make.js / System.Random | |
| Undo, replay | Commands as data, in a list | | no undo |
| Everything knows everything | Events: "enemy died"; score, sound and quest listen | / C# event | a small game |
| Many kinds of units | Parts (health, mover, weapon) instead of family trees; data files | / ScriptableObject | under five kinds |
| 10,000 things that move | ECS: data in arrays, one function over all | / Entities | hundreds; measure first |

## Finding the way

| Problem | Technique | Kit / Unity |
|---|---|---|
| One walker, one goal | A*. On a grid without weights, plain breadth-first is enough | path.js / NavMesh |
| A crowd to one goal | Flow field: one search from the goal serves all | path.js |
| Walkers zigzag | Drop the points that can be seen from the last one | path.js `straighten` |
| Free 3D ground | NavMesh: the floor as polygons. Links for jumps and doors | three-pathfinding, recast / AI Navigation |
| Huge world | Search between regions first, then inside one | |
| They run into each other | Steering: arrive, separate | ai.js / NavMeshAgent |
| Slow | Search again every half second, not every step; share the load over steps | |

`path` checks the finished level: it says what a walker cannot reach.

## Enemies that seem to think

| Problem | Technique | Kit |
|---|---|---|
| Patrol, chase, attack | State machine. Start here | ai.js `machine` |
| Too many arrows between states | Behaviour tree: try this, else that | |
| Weighing several wishes | Score each action, take the best | ai.js `choose` |
| Plans of several steps | GOAP: search over actions. Rarely worth it | |
| It sees through walls | Sight: range, angle, and a ray | ai.js `sees` |
| Unfair | Show the attack before it lands, react after 0.2 s or more, only two attack at once | |

## Collision

Simple shapes, not the drawing. Broad first (who is near: `space.js`), then exact. Fast bullets: a ray from the old to the new place, or they pass through walls. Player: a capsule moved by code (`move.js`, CharacterController), not a loose physics body. Use a physics engine (Rapier, cannon-es, Unity) for things that must fall and tumble.

## Worlds from a seed

| Want | Technique | Kit |
|---|---|---|
| Hills, clouds, variation | Noise in layers | make.js `hills` |
| Dungeon | Rooms and corridors; join each room to the last | make.js `dungeon` |
| Caves | Cellular automaton, then keep the largest cave | |
| Tiles that fit | Wave function collapse. Can fail; try the next seed | |
| Trees that do not clump | Poisson disk: a least distance | |
| Fair loot | Weights, and a chance that grows with each miss | make.js `loot`, `fairChance` |

Always check the result in code: can the exit be reached? If not, next seed.

## Drawing much, cheaply

Outside the view: not drawn (automatic for each object, so split large ones). Far: LOD, then a flat picture. Hidden behind walls: occlusion culling (Unity). Many alike: instancing. Still: merged, light baked. Sparks: GPU particles. Grass, water, flags: move them in the vertex shader. Numbers: guide optimise.

## RPG and long games

Stats in a fixed order, effects over time, quests as data, saves with a version: rpg.js. Dialogue: nodes with choices and conditions, in a data file (Ink, Yarn). Texts by key from day one, if it will ever be translated.

## Online

Prediction, drawing others in the past, sending only changes: net.js and guide online. Shooters add lag compensation: the server looks back to what the shooter saw. MMO: send only what is near.

Sources: redblobgames.com (A*, tower defence), gafferongames.com (Fix Your Timestep), gabrielgambetta.com (prediction, interpolation), gameprogrammingpatterns.com.
