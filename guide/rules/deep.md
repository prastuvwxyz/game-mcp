# A deep game: bag, skills, quests, shop

`game-mcp hud "action rpg" --folder hud` writes all of this as a small game that can be played: town, monsters, loot, a friend, a giant. Same for `looter` and `mmorpg`. Any `--look`. Copy the files, keep your own data. Fear, crime and war have other menus: guide worlds.

| File | Has |
|---|---|
| `gear.js` | the rules, without a picture: `add wear takeOff takeOut sort compare verdict`, `learn refuse forget`, `buy sell`. Each gives null, or why not |
| `screens.js` `.css` | the window with tabs: one way in, one way out, the finger stays where it was; keys, stick, mouse, touch |
| `bag.js` `.css` | what is worn, what is carried, what a thing would change |
| `place.js` `.css` | made anew with each look: the place where all of it is, one of the four below. `brush.js` has the camera, `parts.css` what they share |
| `skills.js`, `pages.js` | the tree; quests and the shop |
| `widgets.js` `.css` | effects with their time, team, map, skills with keys, `Modes` |

## A place, not a window

A rounded card over a dimmed game, tabs as pills, a table of numbers, one bright and one grey button: that is a web page, and every first draft is one. Ask **where** the player is when they open the bag.

| Place | bag | skills | quests | shop | Looks |
|---|---|---|---|---|---|
| `camp` | a blanket by the fire | stars | a map | a cart | throne, starlight, relic, frost, village, ash |
| `arena` | the hero on a stage, things in a row below | a way over hills | posters | steps | brawl, candy, royal, broadcast, arcade... |
| `hangar` | cells of light, a beam | rings of a reactor | a globe | a wall of glass | neon, hexa, glass, tactical, zero... |
| `sketch` | stickers in a book | a tree that grows | a list | a catalogue and a receipt | notebook, cream, mint, stall... |

Another look in another place: `--place hangar`. A `place.js` and `place.css` that you wrote yourself stay. Between the pages the camera moves; nothing slides in.
- The hero is large, stands in the light of the place, and what is worn is around them: `--hero my.png` (nothing behind it; without it a knight from a recipe).
- Things are pictures of things, not signs in boxes: `game-mcp model picture sword.json sword.png --turn=20,10,-45` draws a recipe (guide: make) with the light of a studio. They are in `art/`; for your own, `:root{--thing-sword:url(my.png)}` after `skin.css`.
- Your own place: a file with `views` (where the camera looks for each page), `paint(pen, w, h, view, time, colours, box)` and, when the tree grows another way, `spot(node, wide, high)` in percent; and a CSS file like `arena.css` that says where the parts lie. **Another place is another arrangement, not another picture behind the same one.** What would this world use: a kitchen, a cockpit, an aquarium?
- Then put it beside three pictures of real games of the kind. Could it be one of them?

## The fight on the picture

- Phone: one large attack at the bottom right, skills in an arc around it, six at most. A computer: a row at the bottom centre with the key on each.
- A skill tells three things apart: it waits (a shade that empties), no mana (grey), not learned.
- Effects: bad ones have another frame and stand first; then what ends soonest; what does not fit is "+3".
- The team: health only. Who is hurt beats by itself, who is down gets a cross.
- Map: north up, the hero in the middle, every kind another form as well as another colour, the goal on the edge while it is far.
- The boss bar is there only near the boss.

## The same HUD is three HUDs

```js
const modes = new Modes(hud, { fight: ['boss', 'skills', 'buffs'], way: ['goal', 'skills', 'money'], town: ['money', 'goal'] });
modes.step(dt, isAngry ? 'fight' : inTown ? 'town' : 'way');
```

What no mode names, such as health, is always there. The first mode begins at once and is left only 2.5 seconds after it ended, or the HUD flickers between two blows.

## The bag

- An arrow up only when **nothing** gets worse. More attack and less speed is "◆", and the player decides.
- Numbers of now and then side by side, the largest change first. Not a paragraph.
- Rarity is colour **and** the number of dots.
- Wearing works with a full bag: the two change places. Dropping can be undone. It sorts only when asked.
- A red number on the tab for new things; it goes when the thing was looked at.

## The tree and the shop

- What is locked says what it needs, by name. What can be learned now has a ring.
- Now and next, side by side, before the point is spent. All points can be taken back.
- The price stands on the thing, and what is left after it beside the button. Selling pays a quarter: test that buying and selling never makes money.
- Real money is another matter: guide wallet.

## Quests

One is followed, and stands on the HUD as a few words with a count, with its place on the map. The rest waits in the list, finished ones last.

## Test it with keys

`play hud step:60 press:KeyI step:1 hud layout shot:bag press:KeyE step:60 hud layout shot:skills press:Escape hold:KeyD step:240 hold:KeyJ step:60 hud shot:fight`

Then the rules alone, in thousands of rounds: can a bag get stuck, can money come from nothing, is every skill reachable? (guide: balance)
