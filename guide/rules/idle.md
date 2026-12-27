# Idle: prices, numbers without a top, time away

Code: `kit/web/big.js`, and `kit/web/economy.js` to play days in a moment.

## Prices

`price({ base, growth }, owned, count)`; growth 1.07 (slow, many) to 1.15 (fast, few). `affordable(money, thing, owned)` is the button "buy all". Income of a thing grows by adding, its price by multiplying: so each thing gets slow, and the next one must be in sight by then.

| What | Start with |
|---|---|
| First purchase | after 5 to 10 seconds |
| Something new | every 1 to 3 minutes in the first quarter of an hour |
| A new thing | costs about 10 times the last one, earns about 8 times |
| First start over (prestige) | after 1 to 3 hours; the second round 2 to 4 times as fast |

These are places to begin, not laws. Let `economy` play it: `saver` and `greedy` should be less than twice apart, `lazy` must also arrive.

## Numbers

- A plain number does until 1e308. Take `Big` only for what goes further; every sum makes a new object.
- Big keeps 16 digits. One coin more on 1e20 is nothing; the player does not see it either.
- Copy with your own function: `structuredClone` keeps the digits of a Big and drops its sums. `economy` takes such a function as `copy`.
- Save it as text (`JSON.stringify` does). Never `Number(...)` it back: that is Infinity.
- It cuts instead of rounding, so 999,999 is not shown as 1.00M before it can be spent.

## Time

- Compute with seconds that passed, not with frames: `money += rate * seconds`. In the background a page gets one timer a second, or none.
- Away: on return, `seconds = min(now - saved, 8 h)`, one sum, and a window that says how much. Cap it, and say the cap.
- A clock set forward gives money. On a phone game alone: accept it. With other players: the server's time.
- Things that buy things (a farm that makes hens) in steps of at least 1 s, at most 1000 steps, not in one sum.

## On the screen

The number that matters is large and moves all the time. Show income per second and, on every button, how long until it can be paid. A thing that pays itself back fastest may glow. Digits of equal width (`font-variant-numeric: tabular-nums`), or the text shakes. Write text at most 10 times a second.

`examples/market/satay-rules.js` is a small one.
