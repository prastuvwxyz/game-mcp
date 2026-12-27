# Combat

Tested code: `kit/web/fight.js` (attacks, combo, block, parry, dodge, stun), `kit/web/melee.js` (who is touched, help with aiming, whose turn it is, health bar, damage numbers), `kit/web/combo.js` (finds unfair moves), `kit/web/impact.js` and `kit/web/marks.js` (what a blow shows). For Unity the same rules in `kit/unity/Fight.cs` and `kit/unity/Melee.cs`. A whole game with them: `examples/duel` in the repository.

Numbers are starting points, in steps of 1/60 s.

## An attack is data

| | before | active | after |
|---|---|---|---|
| light, 1 and 2 | 5 | 3 | 10 to 12 |
| last of a combo | 9 | 4 | 26 |
| heavy | 16 | 4 | 24 |
| of an enemy | 30, a big one 44 | 4 | 34 to 44 |

- `before` is what the other one sees coming. An enemy needs 24 or more, or nobody can answer.
- `after` is the price. Without it, pressing the button all the time wins.
- `cancel` says when the next move may begin, and whether the blow must have landed (`on`). For the hero's light blows take `'any'`: a combo that only goes on after a hit starts the first swing again and again, and feels stiff.
- A button pressed too early waits 8 steps. Without that the game seems to lose presses.

## The loop

```js
hero.press('light');                       // when the button goes down
for (const f of fighters) f.step();
const blows = exchange(fighters, (a, b, move) => reaches(place(a), place(b), a.moves[move]));
for (const blow of blows) show(blow);      // push, flash, shake, sound, number
```

The rules decide, the picture follows `fighter.phase`. So the fight is the same on every machine, and can be tested without drawing.

## Every threat has an answer

- One colour on the ground for "block it", another for "dodge it". Show where and how soon: a shape that fills up.
- Block costs guard. In its first 10 steps it is a parry, and the attacker stands open. Tapping block gives half of that.
- Dodge: 26 steps, unhurt from 2 to 14.
- `Turns(2)`: two enemies attack at once, the others circle. More than that is noise.
- `poise`: a strong enemy is not stopped by a light blow, or it never gets to act.

## What makes a blow feel heavy

1. Both freeze for 3 to 13 steps (`blow.stop`), and the victim shivers.
2. The whole body strikes: hips and shoulders turn first and the arm follows. It draws back, lands fast, hangs a moment, returns slowly.
3. A push, a flash, a short shake, the trail of the blade, a sound.
4. Health in two layers, so one sees how much it took.
5. A step forward in the blow, and `aim` to turn a little towards the target. The direction of the player always wins.

## What a blow shows

`kit/web/impact.js`, for a 2D canvas; the numbers fit every engine. `WEIGHTS[move.level]` says what goes with it, and all starts in the same step.

| | light | heavy | last of a combo |
|---|---|---|---|
| both freeze | 3 to 6 steps | 9 | 13, and an impact frame |
| victim | white 0.05 s, 10 % wider, springs back | white 0.1 s, 22 % | 30 %, colours part by 12 px |
| over it | the line of the blade, 8 to 12 sparks | ring, 14 focus lines | field dark for 0.2 s, number twice as large |

- **Of one hand.** Silhouettes: light, guide effect. Comic and other flat figures: `game-mcp effect --ink`, outlines, 13 pictures a second. Nothing fades: it gets thin or small, and is gone.
- `impactFrame` of `kit/web/marks.js`, only for the last of a combo: three pictures of black on white, turned around, black, with thorns that point at the blow.
- **Two to four at once.** With all of them on every blow nothing is heavy any more.
- Quick in, slow out: there in 0.04 to 0.16 s, gone in 0.2 to 0.7 s.
- A dash: a copy every 0.025 s that fades in 0.28 s, lines, five stones, sparks when it stops. A landing: wider by a fifth, lines from the feet, dust.
- A big enemy says it first: `warn` fills the place on the ground, blinks faster, and stands still just before. Dodged in the last moment: a word, a ring, a third of the speed for 0.3 s.
- It enters with a fall in the dark, a roar, and only then its name and its bar. At 40 % health it roars again and gets faster. When it dies: freeze, six small bursts, one large.
- `Flashes`: at most three bright ones in a second, and a switch for none.

## A jump that is not stiff

Figure 1.7 m high = 190 units; the numbers scale with it.

- Five pictures that cannot be taken for each other, as black shapes: down, one long line forwards, small at the top, legs open for the ground, down. One pose that is only moved up and down is what looks stiff. The whole body leans the way it flies; hair and cloth stay behind: down on the way up, up in the fall.
- Down for 0.09 s (0.04 from a run), then up at 1000 a second. Gravity 3000 up, 2100 at the top, 4400 in the fall. Key let go early: 5600, a small jump. In the air the speed sideways changes slowly; it does not stop when the key is let go.
- Second jump in the air: 900 up, whatever the speed was, with `flip`, three clouds and a flat ring under the feet, a copy every 0.05 s.
- Narrower by a fifth at the start, wider by a fifth to a third on landing, both on a `Spring`. The legs of a landing give way for 0.26 s, but walking cuts that after 0.1 s.
- A key pressed 0.12 s too early still counts.

## A blow out of every state

The same button: what she is doing chooses the move, `fighter.starts = { light: 'thrust' }`.

| She | Move | before, active, after | |
|---|---|---|---|
| is in the air | `aerial` | 7, 5, 9 | hangs until it is over, stops beside the enemy |
| is in the second jump | `plunge` | 9, until the ground, 24 | up a little, then 2300 a second; lands in front of the enemy, with a ring of water or dust. Hold a frame between the marks of `air` |
| dashes | `thrust` | 7, 4, 15 | the dash is cut short from its 7th step |
| runs, not yet near | `cleave` | 11, 6, 14 | begins in the pose of the run, and keeps its speed for a moment |

Begin in the pose she is in, never in the one she stands in: a run that stands up first looks broken. And the blow counts when the blade is in front, not before: `lands` of the sheet is that frame. Let the ground ones go on into the second blow of the combo, and `aerial` into `plunge`. A long way in costs a long `after`: `plunge` that misses is open.

Walking: a tenth of a second to full speed. At once feels stiff, longer feels like ice.

## Order of building

1. One hero, one enemy that stands still, one attack. Go on only when hitting it is fun.
2. The enemy attacks, with a sign. Block and dodge.
3. Combo, parry, heavy attack.
4. Two enemies and turns. Then waves.
5. A big enemy with its own answer.

## Check

- `mistakes(moves, starts, LEVELS, { sign: 24 })` before anyone plays: a combo without end, a move safe on a block, an attack nobody sees coming.
- Let simple players fight 40 times without drawing: one with care, the same one 15 steps late, one that only presses attack, only blocks, only dodges, does nothing. Care should win 8 of 10 or more, a lazy way 2 of 10 at most. If pressing attack wins, give enemies more `poise` and damage before more health.
- A bot in the page (`guide bot`) decides every 6 steps. It must let a button go before it presses it again, and look about 13 steps ahead.
- Look at one blow in single pictures: `press:KeyJ step:3 shot:a step:3 shot:b step:3 shot:c`. Each should show another pose.
- Then a person plays. Numbers say it is fair, not that it feels good.
