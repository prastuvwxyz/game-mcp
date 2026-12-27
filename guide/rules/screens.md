# The screens around a game

`game-mcp hud <genre>` names those that yours needs; `--list screens` says for each what it holds, how to leave it, and the usual mistake.

## Rules for all

- **One main action**, the largest, always in the same place. Two of them: two screens.
- **Back does the same everywhere**: Escape, B, the back gesture. No screen without a way out.
- Buttons say what happens: "Delete save", not "Yes". The safe one is chosen at first. Never only "hold to confirm": some cannot hold (Xbox guideline 115).
- What was chosen last is chosen again on return.
- Input counts from the first frame; closing is quicker than opening. A sudden window ignores presses for 0.3 s, so nobody buys by mistake.
- At most two levels deep. Five tabs at most on a phone.

Bag, skills, quests and a shop with coins are written already: guide deep.

## Those that decide whether somebody stays

- **First start**: playing within ten seconds. No login (App Store 5.1.1 v), no wall of rights at once.
- **Title**: the game itself moves behind a name drawn for it. With a save, *Continue* is first, and *New game* never stands above it.
- **Pause**: the same key opens and closes. The sound goes down. An online game says that it does not stop. After it, half a second before anything can hit.
- **Again**: why, what stays, how near it was; *Again* under the same thumb, back in play within two seconds. No shop here.
- **Result**: one word, one number to beat, what was gained; a press jumps to the end, the next goes on. All of it under three seconds.
- **Choose one of three**: name, what it does in one sentence, how it fits what I have. The game stands still, and a press from the fight does not choose.
- **Shop**: what I have, what it costs in real money, what is left after. Back is as large as Buy. It never opens by itself.
- **Dialog**: a press shows the whole line, the next goes on. The choice says what will really be said. Earlier words can be read again.
- **Settings**: guide settings.

## When something is missing

| State | Say |
|---|---|
| Empty | what will be here, and one way to get it |
| Loading | nothing under half a second; after ten the real progress and a way out; never back, never stuck at 99% |
| Error | what failed, whether my progress is safe, one thing to do. The code small, below |
| Offline | the game goes on where it can; a small sign, not a window each time |
| Line lost | under 2 s nothing; then "connecting again"; then a choice, and what becomes of the match |
| Gamepad gone | stand still at once, go on only after a press; online show it without covering the game |
| Buying hangs | "in progress", and Buy cannot be pressed twice (guide: wallet) |

## Check

Walk through all with the keyboard, then with a finger on 390x844 and 844x390: `click:Shop layout shot:shop press:Escape expect:scene=title`. Every screen, once with the longest language and text at 200%.
