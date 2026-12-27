# Puzzle: prove it, then make it nice

A puzzle that cannot be solved is the worst bug of this genre, and no player can tell it from a hard one. So the rules come first, without a picture, and `kit/web/prove.js` tries everything.

## Order

1. **Rules as one function:** `moves(state)` returns new states. The state holds only what matters: no pictures, no animation, no time.
2. **`prove`** on a tiny level you solved by hand. Same length? Then the rules are right.
3. **Levels as text** in a file. A test proves every one of them, and stores the shortest length.
4. Picture, sound, undo.

| Kind | Take | What must hold |
|---|---|---|
| Push, slide, turn (Sokoban, 15 puzzle) | `prove` | a way exists; the shortest is not far below what you planned (under 60 %: somebody found a shortcut) |
| Fill in (sudoku, nonogram, lights) | `answers` | exactly one answer |
| Match and clear, falling blocks | a bot over 1000 seeds | there is always a move; a bag of 7 for fair pieces |
| Merge, sort by colour | `prove` from the dealt board | a way exists |
| Physics | the stored solution, played again | it still wins after every change |

## Making levels

- Backwards: begin at the solved board and undo moves at random. There is always a way, then `prove` says how short it became.
- Or deal at random, `prove`, and throw away what is unsolvable, too short, or solved by one kind of move.
- Difficulty is not the length alone. Look at `states` too: many choices that look good and are not make it hard.
- The first five levels teach one thing each, without text.

## When it takes too long

`isSure: false` means it gave up: no proof in either direction. First make equal states equal (`same`: sort boxes that are alike, count only the area the player can reach). Then tell it what is `lost`: a box in a corner. Then raise `limit`; 200,000 states take about a second.
Run it in the test or in a Worker, not in the frame.

## For the player

- Undo without a limit, and restart with one key. Keep the list of states; they are small.
- A hint: `prove` from where the player stands, show its first step.
- When the board is lost, say so softly, or let undo glow.
- Touch: the whole board fits above the thumb; tiles of at least 44 px.

`examples/market/crates-rules.js` is a small one, with hints.
