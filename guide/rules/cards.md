# Cards: effects as data, one place that carries them out

Code: `kit/web/cards.js`. A card is data: `{ name: 'Bash', cost: 2, effects: [{ do: 'hit', to: 'enemy', amount: 8 }, { do: 'weaken', to: 'enemy', amount: 2 }] }`. No `if (card.name === ...)` anywhere.

## The queue

`resolver` does effects one after the other. What an effect sets off (thorns, relics, poison) comes right after it, before all that waits. Two things follow:

- The order is the same every time, so a player can learn it, and a test can hold it.
- The rules are done at once and return a **log**. The picture plays the log, 0.15 to 0.4 seconds a line. Never wait for an animation in the rules.

Compute an amount in one function, in a fixed order: base, plus strength, times weak, minus block, rounded down once. The number on the card comes from the same function, or the card lies.

An endless chain throws. Two cards that make each other free are often wanted by players; then end the turn after so many cards instead.

## Luck

`roll(state)` keeps the die in the state. A save goes on with the same luck, a bug report is a seed and a list of moves, and a bot may try a move on a copy. Use a second seed for the map and the rewards, or one more draw changes the whole journey.

## Balance

1. A bot that tries every order of the hand on copies and keeps the best end of turn. It plays better than a beginner; that is enough.
2. 1000 runs. The error of a rate is about 1 / sqrt(runs): 1000 runs, 3 in a hundred.
3. `worth(games)`: how much more often is a game won with this card? Look at a gain above 0.1 or below -0.1. A card that is only strong with another one shows up when you count pairs.
4. How long is a turn, how long a fight? Aim at 3 to 5 decisions a turn.

Two players: the one who begins should win 48 to 52 of 100 with equal decks. The server draws the cards and never sends the other hand (guide: online).

## On the screen

Hand in a fan at the lower edge; the card under the pointer grows and comes to the front; the number turns green or red when an effect changes it. Show what the enemy will do, before the turn. Drag up or tap twice to play. All words on a card in at most two lines.

`examples/market/shadow-rules.js` is a small one, with its bot.
