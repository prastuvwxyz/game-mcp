# A bot that plays

A script presses the same keys every time. A bot looks at the state and reacts, so it can win, lose, and show how hard the game is.

`bot:3600` in a script lets it play 3600 steps at most. It stops when `scene` becomes another one, such as `won`. Its code is given apart: `bot` in `play` and `sweep`, or `--bot file` in a shell.

The code is the body of a function. Every 6 steps, a tenth of a second, it gets `state`, `scene` and `memory`, and returns the keys that are down until the next time. Return nothing to let go. `memory` is an empty object that stays while the game is open.

## Web

```js
const near = (list) => list.toSorted((a, b) => gap(a) - gap(b))[0];
const gap = it => Math.hypot(it.x - state.hero.x, it.z - state.hero.z);
const goal = near(state.coins.filter(c => !c.taken)), danger = near(state.enemies);
const away = danger && gap(danger) < 4 ? -1 : 1, to = away < 0 ? danger : goal;
if (!to) return;
const x = (to.x - state.hero.x) * away, z = (to.z - state.hero.z) * away;
return [x > 0.3 && 'ArrowRight', x < -0.3 && 'ArrowLeft', z > 0.3 && 'ArrowDown', z < -0.3 && 'ArrowUp'].filter(Boolean);
```

`state` is a copy: changing it changes nothing. The page's own globals are in reach too.

## Unity

```csharp
var s = (MyGame.State)state;                       // the type your hook gives
var keys = new System.Collections.Generic.List<string>();
if (s.goal.x > s.hero.x + 0.3) keys.Add("ArrowRight");
if (s.goal.x < s.hero.x - 0.3) keys.Add("ArrowLeft");
return keys;                                       // or null
```

## Use it

- **Can it be won?** `play` with `press:Enter step:1 bot:7200 expect:scene=won shot:end`.
- **How hard is it?** `sweep` the same script without the `expect` over 20 seeds or more. `scenes` says how often each ending came, how long it took, and with which seeds.
- **Look at a loss.** `play` with that seed. The same seed, script and bot give the same game, as long as the bot does not use `Math.random()` or the clock.
- **Compare players.** `sweep` with `win` also plays carelessly, without looking and not at all (guide: balance). Write a careful one and a greedy one. When careful is not better, the danger does not matter. When a bot that does nothing survives, there is no danger.
- A key that acts once, such as a jump, must be let go before it works again: return it one time, not the next.
- A bot sees everything and never tires. It measures how hard the rules are, not whether a person has fun.

## With a server, and with friends

A server runs at normal speed, so use `bot:1800,live`. With several players open, every one of them plays the bot, each with its own `state` and `memory`; it ends when the scene of all has changed. Give them different aims by what only they have, such as `state.hero.id % 2`.
