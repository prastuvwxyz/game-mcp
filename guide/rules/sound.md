# Sounds that fit what happens

There is no "hit sound". A sword on mud and a sword on stone share only the sword. So keep small piles of real recordings, and put a sound together when it is needed: 10 edges, 20 bodies and 10 tails are 2000 cuts out of 40 files.

You may not be able to hear. Then numbers and other people's recordings are your ears, and a person listens at the end.

`guide recordings` names free packs, and `kit/sounds/guns.json` and `spells.json` are designs to begin with.

## In this order

1. **Collect** recordings of the real thing, CC0 or your own from a phone. Read the licence on the page of each pack; "various" is a no. Write them into `ASSETS.md`.
2. **Cut** long ones: `game-mcp sound cut guns/ --to takes`. For swings `--before 0.2`, for a burst of shots `--apart 0.09 --before 0.03`.
3. **Sort** them into piles by what they are. Name each file in full; a search for "hit" or "wave" once put a seal, a boss and a microwave among the sparks. Write a name with a star, `takes/spark-*.wav`, and read `from` in what `sound make` prints: the recordings in each clip.
4. **Make**: `game-mcp sound make recipe.json game/sounds` gives every clip the same loudness and puts its blow at 0.03 s. It writes `sounds.json`, the list for `kit/web/sound.js`.
5. **Compare**: `game-mcp sound check game/sounds --like takes/ice` says what differs from the real ones, and what to do.
6. **For what does not exist**, such as a spell, look for one that a sound designer made (CC0) and lay your own snap and debris over it. What is made by numbers alone sounds cheap. Offer two or three different ideas and let a person choose; carry the choice over to the others.
7. **Play it in the game**, with the picture. Let a person mark good and bad: at most ten at a time, or they get tired and guess.

## What goes wrong

| It sounds | Because | Do |
|---|---|---|
| strange, like a toy | all of it is made by numbers | a real recording as the body; made layers only add weight, sparks, room |
| dull | too little above 4000 Hz: ice needs 0.55 to 0.97, a clash of swords 0.9 | a sharp layer at the moment of the blow |
| like a church | it rings for 0.4 s where real ones take 0.15 | more `damp`, less `room` |
| wet, where it is cut | slime was used for flesh | a dry slice first, wet cloth on a body below it, wet only 0.2 loud at the end |
| like fireworks | no gun was recorded | a real shot, a low thud below it, the shell 0.4 s later |
| the same again and again | one file | piles, never the same clip twice in a row, a slightly other height and loudness |
| late | loaded on the first click; two compressors in a row; the game asks after the animation | `await sounds.ready()` before the game begins, `mixer.js`, and measure from the key to the first loud sample: under 0.06 s |
| not on the moment | a cast is loudest 0.28 s after it begins; what flew sounds on after it hit; a pass is heard after the arrow landed | tell `spellAt` when it leaves the hand, give a flight a name with `as`, no pass below 7 m |
| weak, though it is a real gun | in an open field a shot has 1 to 9 % below 150 Hz | layers: a snap of 0.02 s, the real shot, a punch at 0.5, a falling tone at 0.3, `push` 0.45; look at `body` in `sound check` |

## The recipe

```json
{ "things": { "clash": ["clash-1.wav", "clash-2.wav"], "stone": ["stone-1.wav"] },
  "sounds": {
    "clash": { "versions": 10, "layers": [{ "way": "play", "from": "clash", "lands": 0.03, "long": 0.5, "damp": 0.5 }] },
    "spell": { "versions": 6, "push": 0.3, "room": { "long": 0.8, "loud": 0.2 }, "layers": [
      { "way": "play", "from": "stone", "lands": 0.03, "size": 1.3 },
      { "way": "air", "tone": 3500, "to": 170, "long": 0.7, "swell": 0.02, "wide": 0.9, "flutter": 0.5, "loud": 0.6 },
      { "way": "crackle", "tone": 3000, "to": 1300, "density": 190, "long": 0.9, "swell": 0.05, "loud": 0.3 }] } } }
```

- `play` a recording; `strike` or `rub` it, which takes only its tones. `air` is wind, a swing, the roar of fire; `crackle` embers, ice, sparks; `bubble` water; `glow` magic, and lightning with `wobble`.
- `lands` puts the loudest moment of each layer on the same second. `size` 2 is deeper and longer, `damp` 1 dies at once, `hard` is a hammer instead of a mallet, `bend` slides in semitones, `swell` says when it is loudest.
- `hits` puts the beginning of a layer on the second, not its loudest moment: for a low thud, which would begin before the crack it belongs to.
- `level` is how loud it is to the ear, instead of its highest moment: steps -22, voices -18, wind and rain -26. Without it a bed of wind drowns the fight, and one bird makes a forest silent. Leave `lands` out for voices, coins and other sounds of two notes, or the first one is cut off.
- `push` presses it together, `room` is the place, `inside` lets it happen within a thing. Spells have three sounds: cast, flight, hit; the hit is the loudest.

## In the game

```js
import { Sounds } from './sound.js';
import { strike } from './blows.js';
const sounds = new Sounds(await (await fetch('sounds/sounds.json')).json(), { folder: 'sounds/' });
await sounds.ready();
strike(sounds, 'sword', 'flesh', { lands: 0.2, force: 0.9 });   // the blow of the animation lands in 0.2 s
```

`kit/web/blows.js` has 14 weapons and 11 materials as data, `kit/web/cues.js` guns, spells, steps, creatures and the menu. Both name the piles they need. A pile that is missing is left out, so start with `swish`, `clash`, `slice`, `thud` and the material of your first enemy.

- No sound? Read `sounds.trouble`: a missing file, or no click yet. The game goes on.
- The place: `new Sounds(files, { mixer: new Mixer() })`, then `mixer.enter('cave')`, and `heard(ears, enemy)` as options of every sound. `kit/web/ambience.js` does wind, birds, fires and rivers.
- A footstep when the foot comes down, not on a timer. `swings` tells from the path of the blade when it is fastest and how hard it is.
- Measure the mix, do not guess: `mix` in `kit/web/meter.js` takes your kinds of sound, the loudest first, and says what is out of order. A good order: explosion, gun and blow, 3 dB less for a cry, 6 for a swing, 12 to 15 for steps and wind. If a step is near a gun, something presses too hard.
- Loudness follows `force`; a touch is softer and has no wet tail. Steps are 0.3 of a blow.
- At most 24 at once; the oldest goes first. Music goes down while someone speaks.
- Viral sounds have owners too. Take the pattern (a rising tone for each hit in a row, silence just before the blow), not the recording.
- Test the choice, not the ears: `choose` and `blow` return plain data.
