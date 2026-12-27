# A HUD that is read in a second

`game-mcp hud <genre> --screen phone|sideways|wide|tv` says what a player of that genre looks for, where, what goes wrong with each, which settings and screens belong to it. With `--folder hud` it writes a HUD and a settings menu that work: `plan.json` (yours to change), `skin.css` and `art/` (made anew each time), code from the kit, and a page to look at. `--has speech,online,-shop` says what this game has or lacks; that decides the settings, not the genre. `--check plan.json` looks at your own plan. `--list elements|settings|screens|ways|icons` shows all that is known.

## Decide, in this order

1. **What does the player decide** every second, every ten seconds, every minute? Write verbs: strike or step back, buy or save.
2. **Which value changes that decision?** A value without a decision goes out, or into a menu.
3. **What if it is missed?** Death: always there, at most 3 or 4 such things. A loss: `changed`, there when it moves. Nothing: another screen.
4. **How exact?** A number only where the player calculates. Else a bar, a few signs, or the world itself (`--list ways`).
5. **Where are the eyes?** Near the action, or a fixed corner. What empties within a second, stands beside the hero.
6. **Grey first.** The page in the folder is that test: it works before anything is beautiful.

## Places

- Compared with pictures of two or three games for each genre: there is no usual corner for a map (Dota 2 bottom left, League of Legends bottom right, Apex top left). Take what the genre does, then keep it.
- Phone sideways: moving left, actions right, both at the bottom; all else along the top. A computer's HUD does not fit there: maps and bars move up, health often goes over the hero's head.
- Phone upright: information above, actions in the lowest third, the middle free.
- An iPhone in the browser has no full screen and cannot be locked to one side: make both, or show "turn your phone".
- Measured share of the picture: 8% in a shooter, 28% in a strategy game (one game each). Keep the middle free.

## Behaviour (numbers without a source are first values: tune them)

| Thing | Do |
|---|---|
| Health falls | at once; a second layer waits 0.35 s and follows. A new blow starts the wait again, so a combo is one piece |
| Health low | a sign once at 30%, calm pulsing at 15%; never cover the middle now |
| Skill waits | a shade that empties; one flash when ready, then quiet |
| Pressed too early | a small shake, a dull sound, the reason: no mana is not "not yet" |
| Money | counts up in 0.4 to 0.8 s whatever the sum; down at once, with "-120" |
| Rests | full and safe things fade after 4 s, and are back in 0.1 s. Critical ones never fade |
| Messages | one at a time, 1.5 s and 0.06 s a letter; they wait during a boss and a film |
| Damage numbers | 0.6 to 0.9 s, at most ten, blows within 0.2 s added up |
| Sign outside the picture | on the edge, with an arrow, never under the HUD |
| Numbers | digits of one width; 12.3K; 0.4 health is "1", not "0"; round prices up and money down |
| Pressed | an answer within 0.1 s, on the way down |

Two states never differ by colour alone: another icon, hatching, a word. Good and bad effects have other frames; when they do not fit, the least important goes, not the oldest (Destiny 2 had to repair that).

## Look at it, and let it be measured

`play … --touch --width 390 --height 844` with `press:Enter step:200 hud layout shot:play`. `hud` takes two pictures, with the words and without, and says:

- **contrast**: words that cannot be read on this very picture (4.5 to 1, large 3 to 1), or would be lost over brighter parts of it
- **size**: under 11 px on a phone, 9 px at 800 high on a computer; **notch**: under the camera or the home bar of a phone
- **overlap**, **reach** (a button between the thumbs), **room**, **taps** (takes the finger from the game), **flash** (more than three a second)
- **emoji, font, cards, rank, digits**: habits of a first draft (guide: hudlook)

`hud:-font` leaves out what is meant so. Do it in the brightest place, the darkest and the fullest: one moment proves nothing about the next. `sight:grey shot:grey sight:no-green shot:eyes sight:usual` shows it without colours, and to eyes that see red and green alike: is everything still told apart? What is drawn inside the canvas it cannot see, so keep words and buttons on the page.

Then `reload` after changing a setting, and once with `settings.set('text-size', 200)`: nothing may be cut off.

A game with loot and skills (`action rpg`, `looter`, `mmorpg`) gets a playable small game with all its screens instead: guide deep.

## In the game

```js
hud.step(1 / 60, { health: { now, most }, score, dash: { wait: 0.4 } });   // in the step of the rules
```

`kit/web/alive.js` takes the stiffness out: the HUD comes in on springs, sways a little with the camera, numbers count, coins fly to their number (`alive.fly('money', x, y, 6)`). All of it stops with the setting for less motion.

It touches the page only when a value changed. Never read `innerText` or a size in the loop, move with `transform`, no `backdrop-filter` over the game. Unity: `art/` and `plan.json` fit too (UI Toolkit reads SVG); there is no C# code for it here yet.
