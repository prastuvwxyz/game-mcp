# Simulators: shop, stall, workshop, station

Code: `kit/web/shop.js` (shelves, queue, money, book of the day) and `kit/web/days.js` (four keepers play 30 days in a moment). Unity: `kit/unity/Shop.cs`, `kit/unity/Days.cs`. `examples/shop` is a small one.

## The core, in this order

1. **One task for the hands**, 10 to 40 seconds: read an order, take the goods, give change. It has to be fun with grey boxes before anything else is built.
2. **Somebody waits.** Patience runs out, slower for the one being served.
3. **The evening**: what came in, the rent, order for tomorrow. A day of 2 to 4 minutes, so "one more day" is easy to say.
4. **Upgrades that take a chore away** or bring more people. First on the first evening, then one every 3 to 6 days. A bigger number alone is no upgrade.
5. **Trouble with a choice**: a neighbour who pays later, a power cut, a wrong delivery. Funny, rare, never a loss that nobody could avoid.
6. **A reason to come back**: a life, not only a counter. One person with a need (rent, a mother who is ill, a dream), people who remember, choices between work, food, rest and practice that show in the body, the room, the street. When all is bought and nobody is waited for, players leave.

**Taps**: count them for one customer. More than five is work; join steps, or let the first upgrade take one away.
**Learning**: one example teaches one case. Teach each new thing when it first comes: the first heavy parcel, the first angry customer, the first upgrade. Rows of a table show their range (`1 to 3 kg`), not one number.

## Rules without picture

- The whole shop is plain data: slots, queue, book, dice. Then a save is `JSON.stringify(shop)`, and a test can compare two shops.
- **Queue**: the place in the list is the spot on the floor. Do not let people look for a free spot; two will stand on one.
- **A person has a stage** (`ask`, `change`, `lend`), and every stage has a way out: served, refused, or out of patience.
- **Goods are counted, not simulated**: shelf, bag, on its way. Physics only for a thing that is thrown.
- **Money in whole coins**, every line of the book with a reason. Prices in a table.
- An act that makes no sense now is refused, and says why. Two taps in one moment then do no harm.
- The picture walks people to their spot. Rules never wait for the picture.

## Thirty days in a moment

```js
import { days } from '../kit/days.js';
const { problems, keepers } = days({
  start, step, act, day: s => s.book.day, money: s => s.book.money, isOver: s => s.scene === 'over',
  choices, // [{ id, worth, must? }]: what can be done now, and how good it is
  check, save, load, // sentences about broken rules; the state as text, and back
}, { days: 30, seed: 1 });
```

| It says | Do |
|---|---|
| the good keeper loses the shop | margins too thin, or rent grows faster than sales |
| doing nothing pays about as well | rent too low, or income that needs nobody |
| nothing to do for 60 seconds | more people, or something to tidy, sort, repair |
| the day does not end | somebody in the queue never leaves: give the stage a way out |
| a loaded game goes on differently | something lives outside the state: dice, a timer |
| the same seed gives another game | `Math.random()` or the clock in the rules |

Run it with 6 to 12 seeds. `good` should live, `idle` must not; `slow` (one act in six seconds) tells how hard the game is for beginners. Look at which day each upgrade is bought: a gap of ten days is a hole in the game.

Then play two days in the page with the same keys, and compare money and stars.

## The picture

- **One room seen from a corner** (guide: 2.5d, isometric): everything in view, one finger is enough. First person sells well on computers, and needs far more: hands, collisions, many models.
- Tap areas larger than the goods. The same goods as large buttons below, for thumbs and keys 1 to 6.
- The order hangs over the head of the person, with pictures; what is done gets a tick.
- Many equal goods: one `InstancedMesh` for each kind (guide: optimize).
- Day turns into evening: light says how late it is.

## Indonesia

Looked at on 26 December 2026. Since November, shop and street simulators have led the free charts there: a warung, a warteg, a kos, an angkringan, a repair kiosk.

- **What players know at once**: selling by the sachet, the debt book, QRIS, a rent that is due, prices like Rp 2.500. Write money as `Rp 12.500`.
- One title took most of the players; those that followed with the same idea stayed small. Take a job nobody has shown yet, not another warung.
- What reviews complain about: time that runs too fast, a story that only punishes, pictures that look machine-made, a purchase that did not arrive.
- It spreads by cards to share (day, money, funniest customer) and by updates each week.
- Small downloads, and offline play: many phones are weak and data costs money. Rewarded ads and cheap packs are usual (guide: styles for a light look).
- **Invent every brand and name.** Real noodles, phone credit and banks belong to somebody. Leave out games of chance: gambling is illegal there, and a simulated one costs you the age rating and trouble with the stores.
- Age rating (IGRS): look up the state of it before you publish. The rules were being changed during 2026.
- The stores refuse games that are nearly the same as others (Google: repetitive content; Apple: 4.1 and 4.3).
