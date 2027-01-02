# Fear, crime, war: three games that are not a bag with tabs

`game-mcp hud horror --folder hud`, `hud "open world crime"` and `hud "faction war"` each write a small 3D game with its HUD and its screens (three.js lies beside it). Play them, then take what you need. For loot, skills and shops: guide deep.

First question for each: **what is the menu in this world?** A case on a table, a phone in the hand, the deck of a ship. Not a window over the game.

## Fear

The less stands on the picture, the more the player looks into the dark.

| Usual HUD | here | File |
|---|---|---|
| health bar | a heart on a monitor, three states with a word | `pulse.js` |
| list of things | a case where things must fit, be turned, be combined | `pack.js` rules, `case.js` page, `casetable.js` in 3D |
| map with a dot | the plan the hero draws: only rooms seen, red while something is left there | `rooms.js` |
| quest log | sheets of paper, read on a table | `rooms.js` |

- Ammo only while aiming, or for a moment after a shot. The prompt only for what is in front.
- The case is small on purpose: every find asks what stays behind. Give too little room, never too little to win.
- Who follows needs rules the player can learn: here it goes to light and noise, opens doors, and is slower than a run. A note says so.
- One lamp with a shadow is enough. `halls.js` builds the house, the plan and the ways from one list of rooms.
- Dark is not black: look with `shot` on a phone in daylight, and keep the setting for brightness.

## Crime in an open city

| Usual | here | File |
|---|---|---|
| pause menu | the hero's phone: map, messages with work, garage, bank, settings | `phone.js`, `apps.js` |
| list of tools | a wheel held open while time goes slowly, chosen by direction | `wheel.js` |
| alarm level | stars: seen, they are full; only looked for, they go dark one by one | `heat.js` |

- What is changed on the phone is seen behind it: the paint on the car, the way on the road.
- The police know only where you were seen last. When they always know, nobody can escape, and a bot shows it at once.
- The line of the navigation is the shortest one and never turns back (`ways.js`). It is on the small map, the phone and in the way of the police.
- Speed stands where the thumb is not, and never over the road.

## War of nations

| Usual | here | File |
|---|---|---|
| kills | the score of each nation, the time, who holds which place | `nations.js`, rules in `war.js` |
| slots | names around the machine with a line to each part | `bay.js`, `rig.js`, `mechs.js` |
| list of servers | a table of light with the land; only what lies beside ours can be fought over | `sectors.js` |
| shop | what players offer each other, the cheapest first, with the way of the price | `exchange.js` |

- Nations have a sign and a colour. Without the sign, one man in twelve shoots his friends.
- A part has a cost that hurts: weight for the legs, power from the core. When the best fits everywhere there is nothing to choose.
- A fee on every offer, or players push prices up and down for nothing.
- A hundred soldiers are three calls (`troops` in `field.js`). Text is on the HUD, never above each head.
- It is one computer here. For real players: guide online, and the rules run on the server.

## Test them

- `hud layout` on `size:390x844`, `size:844x390` and `size:1280x720`, in the game and on every page.
- **A bot that plays to the end.** It found, in these three: a line that sent the car around for ever, police nobody could lose, a door nothing came through.
- With "Less movement" on, the camera and the lamps stand still. With "Bright flashes" off, no lamp flickers.
- `loop.js`: the same speed at 60 and 120 Hz. `mouse.js`: a menu lets the mouse go, or nothing in it can be clicked. `end.js`: every end has a way to begin again.
- On a phone, can each action and the settings be reached without a key?
- On a weak phone: fewer points (`setPixelRatio(1)`), shadows off, half the soldiers.
