# Genres: what to build first, what to test

For each: the core to build first, the state worth showing in the hook, and a check. Names in the checks are examples.

| Genre | Build first | State to show | Check |
|---|---|---|---|
| Action, shooter (guide: combat) | move, aim, hit, die | hp, enemies, wave, score | `hold:KeyW step:300 expect:hp>0`; `sweep` for fair spawns |
| Platformer | jump that feels right, one level | x, y, onGround, deaths | `press:Space step:10 expect:hero.y>1`; can every gap be crossed? guide kit/web/solve.js finds the keys |
| Puzzle (guide: puzzle) | rules without drawing | board, moves, solved | kit/web/prove.js: is every board solvable, and how short? |
| Cards (guide: cards) | effects as data, one fight | hand, energy, hp, what the enemy will do | 1000 runs of a bot: win rate per card |
| Idle (guide: idle) | one thing to buy, then five | money, rate, owned | kit/web/economy.js: days in a moment; no wall, no explosion |
| Rhythm (guide: rhythm) | one lane, clicks instead of music | song time, combo, errors | a bot with no error gets everything |
| RPG | stats, one fight, one quest, save | level, xp, gold, inventory, quests | finish the quest; save, reload, compare |
| Shop, job simulator (guide: simulator) | one task for the hands, one day | day, money, stock, queue | kit/web/days.js: a bot keeps it for 30 days |
| Racing | car on a flat road | speed, lap, position | `hold:KeyW step:600 expect:speed>20` |
| Strategy, tower defence | economy of the first five minutes | gold, units, wave | `sweep`: does one opening always win? |
| Survival, craft, open world | gather, craft, one night | hunger, inventory, day, loaded tiles | `measure` while walking: objects must not grow |
| Endless, casual | one-button loop, restart in a second | score, speed | `sweep`: median length of a run |
| Multiplayer match | two players in one room | players, tick, ping | two players, `net:200`, `net:offline` (guide: online) |
| MMO | one zone, many bots | players near, zone, tick time | load test on the server (guide: online) |

## RPG

- Items, skills, monsters and quests are data (JSON, ScriptableObject) with an id. Code has no `if (item == "Sword")`.
- One function computes final stats: base + level + equipment + effects, in a fixed order. Test it without a scene.
- A quest is a list of steps with a condition each. Check: accept, do it, hand in; also hand in twice.
- Save with a version number, and keep one old save as a test that loading still works.
- Economy: `sweep` an hour of play. Gold that only grows means prices stop mattering; add something to spend it on.

## MMO

An MMO is an operations job as much as a game. Start with one zone and 20 players, and only grow what is fun. Three problems decide it: who sees whom (send a player only what is near), where a character lives (one server owns it at a time), and trade (every item and coin moves in one database transaction).
