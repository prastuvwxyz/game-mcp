# A HUD that belongs to this game

**Look first, then choose.** `game-mcp hud racing --folder hud --look all`, then `game-mcp serve hud`: the HUD of your genre in 30 looks beside each other, the ones that suit it first. Take one: `--look zero`. Without `--look` you get one that suits; another `--seed`, another one. `--list looks` says for each what it is and in which games such a form was seen.

## Looks: what the most downloaded games do

From the store pictures of 336 games in the charts of the USA, Indonesia, Japan and Korea, on 2026-12-27. There is no one modern look, there are families:

| The world is | Looks |
|---|---|
| a fight, a wide world | glass, starlight, zero, hexa, relic, ash |
| weapons, races, sport | tactical, asphalt, speedline, gauge, broadcast, clear |
| a puzzle, a quick game | royal, jelly, candy, blast, smash, players |
| a farm, a shop, a home | village, cream, stall, mint |
| kingdoms, survival | frost, throne, brawl |
| music, paper, pixels, tables | idol, neon, notebook, arcade, manager |

What nearly all of them share:

- **A value is only as large as its number**, and its sign has the colour of its thing: a gold coin, a red heart. One colour for all signs is what makes a HUD stiff.
- **The main button is half as large again** as the others and has the loud colour; the others stand in an arc around the thumb, with signs instead of words.
- **Two to four small things** while playing. Block Blast! has three.
- **What belongs together is one thing**: the main bar has a medal (your hero's face: `#hud-health > i { background-image: url(face.png) }`), and the smaller bars lean on it. Rows of bars that stand apart look like a form.
- **It gives way**: pressed, a button shrinks and springs back; a bar that is hit shakes; a number that grows jumps.

Your own: `--colours '#142036,#fbf0d2,#d9a441'` (paper, ink, accent, second) on any look. `skin.css` is written anew each time, so put your own rules in a file after it. The fonts are under the Open Font License and lie beside it with their text.

## Frames of a thing

For a world that asks for wood, tickets or ink: `--style comic --thing sign`.

A large dark see-through card with a glow comes from no world, so every first draft has it. Forbidding it does not help: the next habit is cream paper with a serif. **Begin with a thing.** In this world, what shows information? A school report, the board of a food stall, the dashboard of a minibus, a scroll, a visor.

## Steps

1. One sentence: "This HUD is the ___ of ___ who ___." If it would fit another game, look again.
2. Three directions from **three different things**, not three colours of one:
   `game-mcp hud racing --folder a --thing sign --style flat`, `--folder b --thing tape`, `--folder c --thing plate`. Look at all three over the real game.
3. Choose, and write it down in `docs/art.md`: the thing, one odd shape used everywhere, line, three colours, two fonts, one verb for how it moves.
4. Replace a frame or icon by your own drawing where it matters most: in a CSS file of yours after `skin.css`, `:root{--icon-coin:url(coin.png)}`. `skin.css` and `art/` are made anew each time; `art/` holds the drawings as SVG, to begin from.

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
