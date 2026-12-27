# Settings

What is in the game decides, not its genre: people speak, so subtitles; the camera turns, so its speed and up-down. `game-mcp hud <genre> --has speech,online` lists them, `*` marks what a player cannot do without; `--list settings` has all 179 with reason and source. Code: `kit/web/settings.js` (kept, first values from the system), `kit/web/menu.js` (the menu).

## First values decide

Most never open the menu. Assassin's Creed Origins began without subtitles, and 60% switched them on; Odyssey began with them, and 95% kept them. So: subtitles on, motion blur off, comfort on in VR, quality measured on the device. Over 40% changed the dead zone of the stick in Modern Warfare II: offer it, and show the stick live.

A setting does not excuse the design. The game is safe and readable before anybody opens a menu: at most three flashes a second for everyone.

## Where and how

- From the **title and the pause**. Before the first spoken word: language, text size, subtitles, sound; each can be skipped. At most four.
- Every change **at once**, to be seen behind or beside it, and saved without a button. Only what can make the screen black (resolution, window) goes back by itself after 15 s: `settings.attempt(id, value)`.
- The keys are not in the plan: only you know the actions. Add a row for each, `form: 'keys'`; for a gamepad listen yourself, the menu hears only the keyboard.
- Reset one page, not all; never the language and never the keys along with it.
- Groups of at most eight or nine, comfort not hidden under Picture. One line of help says what the **player** gets: "helps against sickness".
- With keys, stick, mouse and finger. One press, one step; the end leads to the beginning; back always leaves. What is chosen is seen by more than its colour.
- Three states where the system knows an answer: as the system, on, off.
- Kept by device: picture, sound, place of the buttons. Kept by account: language, subtitles, difficulty, keys. An old or broken save gives first values, never a crash.

## The ones that are forgotten

- Volume for music, effects and speech **each**, squared for the ear, and 0 is silent.
- Hold or press once, **for each** action; another way than tapping fast; vibration to 0; camera shake to 0, not only to less.
- Text to 200% in **all** menus, not only subtitles. Subtitles: two lines, about 40 letters each, a ground behind them, the name when the speaker changes.
- Mono sound in the game itself. Sounds that matter also as a sign.
- Difficulty at any time, and it says what changes. Assists do not take achievements away.
- A phone: 30 frames to save the battery, size and place of the buttons, left-handed.
- The save of a web game can be copied out: cleaning the browser deletes it.

## What stores ask for (read on 2026-12-27; read again before a release)

| Rule | In the settings |
|---|---|
| App Store 5.1.1 (v), Google Play | delete the account inside the game; Google also wants a web address for it |
| App Store 3.1.1 | restore purchases; chances of a loot box before buying (Google Play too) |
| App Store 5.1.1 (i), 5.1.2 (i) | the privacy text; a yes before tracking, no reward for it |
| App Store 4.5.4 | offers by notice only after a yes, and off in the game; the game runs without notices |
| App Store 1.2 | with chat: report, block, filter |

Chat has laws of its own in the USA (47 CFR 14) and the EU: voice as words and words as voice. The laws of Indonesia were not looked at. This is no legal advice.

## Test it

`press:Escape click:Sound layout hud shot:sound`, then change one, `reload`, and `expect` it to be there. Do the whole menu with the keyboard only. Then the extremes: text 200%, HUD 160%, high contrast, everything off.
