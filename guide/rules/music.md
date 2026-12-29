# Music: by its job first, then by its genre

`game-mcp music make song.json music/` plays a recipe: notes on real recordings or made waves, one .wav for each layer of each part, and `music.json` for `kit/web/music.js`. **Do not begin with an empty page.** `game-mcp music ideas "hide from a ghost in an old hotel" --recordings instruments --save .` writes three recipes, far apart, that `make` plays as they are; the third is from another world. **Go on from one of these files**, not from a new one. Render two, cross them if you like, and let a person choose. What comes to mind first (C major, C F G C, a tune up and down the scale) comes to everybody's.

**Read a whole recipe before you write your own:** `game-mcp guide kit/music/kingdom.json` prints one on real instruments, `game-mcp guide kit/music/chip.json` one that needs no recordings.

## A game needs a set, not a song

| Where | Pieces | What makes it |
|---|---|---|
| screens | title, menu, get ready, win and defeat (`"once": true`, 2 to 4 bars) | the tune in full; menu: only a hint of it |
| in the game | walk, sneak, fight, danger, chase, boss and its phases | same speed and key, so they change at the bar |
| places | town, night, cave, puzzle | another speed is allowed: the change is slow |

Take only what the game has: a cosy game needs no horror, a puzzle no chase. Find the moments of **this** game: the bite of a fish, the held breath under a bed.

Choose 4 or 5 notes and use them everywhere: slow on a horn in the title, low on trombones for the boss, wrong and lonely in the cave. That makes it one game.

- **Fight** is fast and has a tune. **Danger** has none: a heartbeat, a high tremble, two notes a half tone apart.
- **Horror** has no beat you could tap: long low notes with a slow `attack`, metal that is bowed, a large `room`, and much silence. A song of its own with `"level": -24`, or a part with `"loud": -8`.
- **Boss** is heavier, not faster. Phase 2 is faster. Phase 3 brings the major key.
- What is heard for minutes needs a second version: `"then": "walk2"`, and `"then": "walk"` back.

## The recipe

| Field | Value |
|---|---|
| `bpm`, `beats` | speed; beats in a bar: 3 for a waltz. Default 4 |
| `key` | `"D dorian"`; also slendro, hijaz, blues, ... a wrong name prints the list |
| `swing`, `swings` | 0.5 straight, 0.6 leans; which notes lean, 8 or 16 |
| `room` | `{ "long": 1.5, "dark": 0.5 }`: seconds of echo; how dull |
| `level` | of the whole song, dB: -16, or -24 for horror |
| `order` | parts one after the other, for `whole.wav` |
| player: `from` or `synth` | recordings, seen from the folder the recipe is in: a folder `cello`, or `cello/*_pp*.wav`, or a list; or `{ "wave": "saw", "voices": 5, "dark": 900 }` |
| player: `range` | `["C2", "G3"]` |
| player: `loud` | dB, not a share: 0 as it is, -6 half, -12 a quarter |
| player: `pan`, `room`, `push` | -1 to 1; 0 to 1; 0 to 1 |
| player: `late`, `loose`, `strum` | milliseconds |
| player: `rings` | true for drums, bells, harp, plucks: it is not cut off |
| part: `bars`, `chords`, `play`, `like`, `loud`, `once`, `then` | `play` holds a line for each player, or `{ "notes": "...", "loud": -6 }` |

`chords` alone is silent: somebody has to play `c` or `1 3 5`. A line that is shorter than the part begins again. Fewer chords than bars: they begin again too.

What is heard `once` goes back to the part before it, and has no `then`; `whole.wav` has only what `order` names.

- A folder without notes in its file names (drums, shaker, metal) is played with `x`, never with `1` or `D4`. The note of a recording is read from its file name, the octave and tuning from its sound. `range` says where degrees and chords are put; a note with a name may leave it.
- Name the layers `low`, `drums`, `chords`, `tune` in every song. Then the game can treat all alike.
- `like` takes everything from another part; `null` removes a player.
- A bar is shared evenly by what stands in it: `x..x ..x.` for drums (`X` hard, `g` hardly), `1 . 5 -` for notes. `1 3 5 8` follow the chord, `D4` does not, `c` is the whole chord, `.` is a rest, `-` holds, `%` is the bar before, `~` slides, `^` and `_` are octaves, `!` and `?` hard and soft.

## Recordings

`game-mcp guide kit/music/instruments.sh` prints a script that fetches 63 instruments, those you name. Free (CC0): VCSL and VSCO 2 CE (orchestra, harpsichord, organ, mallets, hand drums), Virtuosity Drums, Karoryfer Ergo (electric bass). No good free ones were found for rock guitar, choir and gamelan: choose another genre. A mbira is tuned to itself and sounds wrong beside others.

## Read the numbers: you cannot hear it

`make` prints how much softer than the whole each player is, in dB:

| Player | About |
|---|---|
| kick, bass | -4 to -7 |
| tune | -5 to -10; below -12 nobody will remember it |
| snare, chords | -9 to -13 |
| hi-hat, shaker | -15 to -24 |

- `on_a_phone` below 0.2: the bass is only felt on large speakers. Give it `push`, or the tune more.
- `findings` name what gives a machine away: every part with the same players, the same chords or the same bar, all on the beat, a tune that never breathes (a `.` at the end of a phrase; `-` holds on). They are hints. A strange note may be meant: in danger and horror it should be.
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
