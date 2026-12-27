# Rhythm: the loudspeaker is the clock

Code: `kit/web/beat.js`. Frames come late, timers come late, the sound does not. A game that counts frames is 50 ms off after a minute, and a player feels 20.

## Three times, one clock

```js
const clock = songClock(audio), song = tempo([{ beat: 0, bpm: 120 }]);
source.start(clock.start());                        // the song, decoded with decodeAudioData, not an <audio> element
function frame() { const now = clock.at(); drawNotes(now); judge.missed(now); ahead.update(audio.currentTime); }
onkeydown = e => { if (!e.repeat) judge.press(clock.at(e.timeStamp), lane(e)); }; // when it went down, not when we looked
```

- `clock.at` uses `getOutputTimestamp`: what is heard, not what was sent. The step is even, where `audio.currentTime` alone jumps.
- Notes are placed by **beat** and turned into seconds by `tempo`. A change of speed is then one line.
- A note's place is a function of the time: `y = line - (note.time - now) * speed`. Never `y += speed`.
- `Ahead` hands sounds to the audio 0.2 s early; it plays them to the sample.

## Judging

Perfect 45 ms, good 90, ok 135 to either side is friendly. Hard games use 16 to 40. Only the nearest open note in reach of its lane is taken, the earlier one first; a key far from any note does nothing. Show early or late, not only "good".

## Each player is late in their own way

Bluetooth adds 100 to 300 ms, a television 50. Offer a test: 16 clicks, the player taps along, `lateness(judge.errors)` gives the number for `clock.late`, or null when the taps are too far apart. Show it and let the player change it. Touch: listen to `pointerdown`, not to `click`.

## The song

Know its bpm and the second of beat 0, or everything is wrong by the same amount. A song made by code (as in `examples/market`) has both for free. Check the licence of a bought one for streaming too.

## Check

- A bot that presses at the exact time gets every note perfect; one that is 80 ms late gets "good" on all. The same at 30 and 144 frames a second.
- In game-mcp the clock of the page stands still between steps: let the game take its time from `step` when `?manual=1`, and from the audio otherwise. Test the audio once by ear.
- Other players: colour alone does not tell lanes apart, flashes stay under three a second, and a slower song is a setting.
