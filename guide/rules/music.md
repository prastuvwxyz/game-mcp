# Music: by its job first, then by its genre

`game-mcp music make song.json music/` plays a recipe: notes on real recordings or made waves, one .wav for each layer of each part, and `music.json` for `kit/web/music.js`. Recipes to start from: `kit/music/chip.json` (needs no recordings), `kit/music/kingdom.json` (real instruments).

## A game needs a set, not a song

| Where | Pieces | What makes it |
|---|---|---|
| screens | title, menu, get ready, win and defeat (`"once": true`, 2 to 4 bars) | the tune in full; menu: only a hint of it |
| in the game | walk, sneak, fight, danger, chase, boss and its phases | same speed and key, so they change at the bar |
| places | town, night, cave, puzzle | another speed is allowed: the change is slow |

Choose 4 or 5 notes and use them everywhere: slow on a horn in the title, low on trombones for the boss, wrong and lonely in the cave. That makes it one game.

- **Fight** is fast and has a tune. **Danger** has none: a heartbeat, a high tremble, two notes a half tone apart.
- **Horror** has no beat you could tap: long low notes, metal that is bowed, and much silence. `"level": -24`.
- **Boss** is heavier, not faster. Phase 2 is faster. Phase 3 brings the major key.
- What is heard for minutes needs a second version: `"then": "walk2"`, and `"then": "walk"` back.

## The recipe

- `players`: `from` recordings (the note is read from the file name, the octave and tuning from the sound) or `synth`. `range` says where degrees and chords are put. `loud`, `pan`, `room`, `late` (ms behind the beat), `duck` for the kick.
- Name the layers `low`, `drums`, `chords`, `tune` in every song. Then the game can treat all alike.
- `parts`: `bars`, `chords` (`Dm9 | G7`), and a line for each player. `like` takes everything from another part; `null` removes a player.
- A bar is shared evenly by what stands in it: `x..x ..x.` for drums (`X` hard, `g` hardly), `1 . 5 -` for notes. `1 3 5 8` follow the chord, `D4` does not, `c` is the whole chord, `-` holds, `~` slides, `^` and `_` are octaves, `!` and `?` hard and soft.

## Recordings

Free (CC0): VCSL and VSCO 2 CE (orchestra, harpsichord, organ, mallets, hand drums), Virtuosity Drums, Karoryfer Ergo (electric bass). No good free ones were found for rock guitar, choir and gamelan: choose another genre. A mbira is tuned to itself and sounds wrong beside others.

## Read the numbers: you cannot hear it

`make` prints how much softer than the whole each player is, in dB:

| Player | About |
|---|---|
| kick, bass | -4 to -7 |
| tune | -5 to -10; below -12 nobody will remember it |
| snare, chords | -9 to -13 |
| hi-hat, shaker | -15 to -24 |

- `on_a_phone` below 0.2: the bass is only felt on large speakers. Give it `push`, or the tune more.
- `findings` name what gives a machine away: every part with the same players, the same chords or the same bar, all on the beat, a tune that never breathes. They are hints. A strange note may be meant.
- Whether it is good, only a person knows. Make 2 or 3 that differ in more than their speed, let the person choose inside the game, and keep what was chosen.

## In the game

```js
const music = new Music(await (await fetch('music/music.json')).json(), sounds, { folder: 'music/' });
await music.ready(['walk', 'fight']);  music.ready();   // the rest meanwhile
music.play(near ? 'fight' : 'walk');                    // at the next bar; ask as often as you like
music.build(['low', 'drums', 'chords', 'tune'], heat);  // a combo brings one layer after the other
music.dull(health < 0.3 ? 1500 : 20000);                // little health takes the light out
sounds.play(blow, { wait: music.wait(1) });             // the last blow falls on the beat
```

- Go back to calm only after 2 or 3 quiet seconds, or it flutters.
- Two songs: let the old one play until `ready` of the new one is done, then `stop(0.7)`.
- .wav is large. With ffmpeg: `ffmpeg -i a.wav -c:a libopus -b:a 112k a.ogg`, or `flac` when the exact length matters, then `{ kind: 'ogg' }`. .mp3 adds silence at the start: a gap in every loop.
