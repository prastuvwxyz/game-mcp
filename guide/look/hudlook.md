# A HUD that belongs to this game

Two ways. **Soft** is what you get without `--style`: no frames, as in the games most people play. **Framed** (`--style comic --thing sign`) is for a world that asks for its own things.

## Soft: what the most downloaded games do

Seen in the store pictures of 36 games from the charts of the USA and Indonesia, on 2026-12-27:

- **A value is a pill, only as large as its number**, and its icon is larger than the pill and hangs over its edge (Royal Match, Township, Pixel Flow!). Each icon has the colour of its thing: a gold coin, a red heart. One colour for all is what makes a HUD stiff.
- **Action is round**: the main button half as large again as the others, coloured, the others clear glass in an arc around the thumb, signs without words (EA Sports FC, Badminton 27, Genshin Impact, Stumble Guys).
- **Bars are thin with round ends** (Zenless Zone Zero, Ragnarok). No box around bar, icon and number together.
- **Few**: two to four small things while playing. Block Blast! has three.
- **Fat round letters**, white with a dark edge on the picture, dark on a light pill.
- **It gives way**: pressed, a button shrinks and springs back; a bar that is hit shakes; a number that grows jumps.

`--thing glass` (fights, wide worlds: flat signs, thin bars), `cream` (farm, shop, cards), `clear` (sport, races), `candy` (puzzle, runner, party); the genre chooses. Your own colours: `--colours`. The font, Nunito, may be shipped with its licence beside it.

## Framed

A large dark see-through card with a glow comes from no world, so every first draft has it. Forbidding it does not help: the next habit is cream paper with a serif. **Begin with a thing.** In this world, what shows information? A school report, the board of a food stall, the dashboard of a minibus, a scroll, a visor.

## Steps

1. One sentence: "This HUD is the ___ of ___ who ___." If it would fit another game, look again.
2. Three directions from **three different things**, not three colours of one:
   `game-mcp hud racing --folder a --thing sign --style flat`, `--folder b --thing tape`, `--folder c --thing plate`. Look at all three over the real game.
3. Choose, and write it down in `docs/art.md`: the thing, one odd shape used everywhere, line, three colours, two fonts, one verb for how it moves.
4. Replace a frame or icon by your own drawing where it matters most: the files in `art/` are plain SVG. Keep the names.

`--style` is the way of drawing, the same as for `figure`, so hero and HUD are of one hand. `--thing` is what the frames are made of:

| Thing | Belongs to |
|---|---|
| plate, viewfinder, tape | machines, soldiers, space, flight, horror on film |
| wood, blackboard, sign, ticket | farm, shop, street, fair, racing |
| page, scroll, card, banner | tales, detectives, knights, card games |
| cloth, stone, brush, bubble, tile | cosy, ruins, swords and ink, comics, board games |

`--colours '#f4e8cd,#2b2017,#b5382a,#3f6f7a'` is paper, ink, accent, second: take them from a picture of your game, then move one until it stands out. Exit code 3 means that words cannot be read in them.

## Rules that keep it whole

- **Colour**: one strong, one neutral with a tint, one for danger. Persona 5 took red and gave up nearly all others; Zelda: Breath of the Wild one warm white.
- **Sizes**: three steps at least, each half as large again. The number that decides the next second is two to three times its neighbours.
- **Words that all know go out**: no "HEALTH", no "SCORE". Players learn it from what moves.
- **Fonts**: one with character for names and numbers, one plain for long text. Put your own file beside the game as `HudFont` (`@font-face`); it is taken first. Fonts under the OFL may be shipped: note them in the credits.
- **Weight to one side**: tied to the edges, one side heavier. All in the middle and mirrored says nothing.
- **Light on one state only**: ready, or danger. When all glows, nothing does.
- **Motion** has the verb of its thing: torn, stamped, folded, dripping, heavy. Not everything fades and slides in 0.3 s. A menu never makes the player wait: any button ends its motion (NieR: Automata).
- **One break of the rules**, for the greatest moment.

## Without a bar

`--list ways` has values shown by the world: lights on the back, a ring beside the hero, wind to the goal, the crowd getting louder. They fail when the player must calculate, when the value has more than four or five steps, or when sound is off. So: one sign in the world, and one ordinary one that can be switched on.

The games named there and with the elements are mostly from memory; look at a picture before you copy anything, and copy the thought, not the drawing.

## Is it done?

- Every part answers "what is it made from?"
- Cover the title: could it be another game?
- Seen from two metres, or blurred (`sight:blurred shot:far`): is the most important thing still the first one seen?
- `hud` finds no emoji, no cards, no font that every page has.
