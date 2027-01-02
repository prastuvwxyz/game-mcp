# Balance and economy

Numbers cannot say whether a game is fun. They do say when it is broken: nobody can win, anybody can, money loses its worth, a thing is lost or doubled.

## Is there a game in it?

Write one good bot (guide: bot). `sweep` with `win`, or `--seeds 20 --win won` in a shell, plays every seed four times:

| Player | Plays |
|---|---|
| skilled | your bot as it is |
| careless | your bot, 0.3 s late, and at one change in five on the wrong keys for half a second |
| hasty | any of the bot's keys, without looking |
| idle | no key at all |

It fails when doing nothing wins, when pressing anything wins at least half as often as skill, or when the skilled one never does. It notes when careless wins as often as skilled. That is right for a game for small children, and a fault in a game of skill. `between` is where the true share lies: 10 of 10 may still be 72 %. For a difference of ten points, take 200 seeds.

Never weaken a limit to make the check pass. Change the game, or say why the limit was wrong.

## Does the choice matter?

For buttons no bot is needed: `game-mcp check . --choices "Take,Refuse" --score coins` (guide: check). For a way to play, let the bot read the word `CHOICE`, and play each choice with the same seeds:

```js
const price = CHOICE === 'greedy' ? 90 : CHOICE === 'fair' ? 50 : guess(state.customer);
```

`game-mcp play . --bot bot.js press:Enter step:1 bot:7200 --seeds 20 --choices fair,greedy,read --score coins`

(MCP: `sweep` with `choices` and `score`.) It fails when all end within a tenth of each other (the choice changes nothing), when one is best with nine of ten seeds (a right answer, not a choice), and when one is never best. Good is: another one wins, depending on the evening. That the clever way wins is right for a test of skill, and then no fault.

## The economy, days in a moment

`kit/web/economy.js` (Unity: `kit/unity/Economy.cs`) calls your own rules, without a picture, so they must live apart from the drawing (guide: code).

```js
// tests/economy.js: node tests/economy.js
import { economy } from '../kit/economy.js';
import { newFarm, tick, offers, buy } from '../src/domain/farm.js';
const { problems, buyers } = economy({
  start: newFarm, earn: tick, offers, buy, money: farm => farm.gold,
  goals: { barn: farm => farm.barn, tractor: farm => farm.tractor, harvest: farm => farm.fields >= 12 },
}, { days: 7, visits: 3, minutes: 20 });
console.table(Object.fromEntries(Object.entries(buyers).map(([name, it]) => [name, it.goals])));
if (problems.length) { console.error(problems.join('\n')); process.exit(1); }
```

An offer is `{ id: 'axe', price: 20, gain: 1 }`: `gain` is the extra money a second, for the saver. `buy(state, id)` refuses who cannot pay. `away(state, seconds)` is what happens between two visits; leave it out when nothing does. `goals` stand in the order players should get there.

Five kinds of players: greedy, saver, random, lazy, and payer when something costs real money (`real: true`). It tells:

| It says | Do |
|---|---|
| nothing bought for 30 minutes | the next price is too high, or the income stopped: lower it, or put something small between |
| money piles up | nothing worth buying: a new thing to spend on, or prices that grow faster |
| goals come faster and faster | income grows quicker than prices. Prices usually grow 1.07 to 1.5 times a level; add to the income, do not multiply it |
| a wall before a goal | spread the jump over several goals |
| nobody reaches the end without paying | the game is sold as free: give another way |
| a player with less can buy it; it took another price | a bug in `buy` |

The limits are a start, not a law. A price for real money must never be the only way, and prices, odds and what is sold must be clear to the player.

## Nothing is lost, nothing is doubled

- **It costs what it says.** `click:Buy step:1 expect:gold=80 expect:axe=1`.
- **A hurried finger.** Click twenty times with money for one: `click:Buy click:Buy ... wait:1000 expect:axe=1 expect:gold=0`. With a server also after `net:300`. The server decides, and an order has a number of its own, so the same order twice counts once.
- **A save is whole.** `keep:gold keep:bag.length reload keep:gold keep:bag.length`: the first `keep` remembers, every later one in the same script compares. Web only is `reload`: the page is loaded again and only the save is there.
- **A trade moves things.** With two players `keep` adds up what all have: `keep:gold player:1 click:Give wait:500 keep:gold`. Again with `net:offline` in the middle, and with `restart`.
- **Old saves.** Keep one save of each version you gave out, and load it in a test (guide: kit/web/rpg.js).
