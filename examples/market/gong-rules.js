// The gong stall: a song made by code, four lanes. No sound and no picture here.
import { tempo } from './beat.js';
import { roll } from './cards.js';

/** Five tones of a slendro-like scale, in Hz, low to high. */
export const TONES = [262, 301, 345, 397, 456, 524, 602, 690];
export const LANES = 4, BEATS = 104;
export const song = tempo([{ beat: 0, bpm: 104 }, { beat: 48, bpm: 116 }, { beat: 80, bpm: 126 }], 2.2);

/** Notes to press: { time, beat, lane, tone }. Later parts are fuller; the same seed gives the same song. */
export function notes(seed = 1) {
  const luck = { seed }, list = [], tune = Array.from({ length: 8 }, () => Math.floor(roll(luck) * 5));
  let lane = 1;
  for (let beat = 0; beat < BEATS - 4; beat += 0.5) {
    const isWhole = beat % 1 === 0, part = beat < 16 ? 0 : beat < 48 ? 1 : 2, rest = beat % 16 >= 14; // a breath after each phrase
    const chance = isWhole ? [0.75, 0.9, 1][part] : [0, 0.25, 0.5][part];
    if (rest || roll(luck) >= chance) continue;
    const step = tune[Math.floor(beat) % 8] + (isWhole ? 0 : 1) + (beat >= 48 ? 2 : 0);
    const next = Math.min(LANES - 1, Math.floor(step / 2)); lane = isWhole || next !== lane ? next : (lane + 1) % LANES;
    list.push({ beat, time: song.time(beat), lane, tone: Math.min(TONES.length - 1, step) });
  }
  const last = { beat: BEATS - 4, lane: 0, tone: 0 }; list.push({ ...last, time: song.time(last.beat) });
  return list;
}
/** What sounds underneath: a large gong every 8 beats, drums between. */
export const drums = Array.from({ length: BEATS * 2 }, (_, i) => ({ time: song.time(i / 2), kind: i % 16 === 0 ? 'gong' : i % 4 === 0 ? 'low' : i % 4 === 2 ? 'high' : 'tick' }));
export const END = song.time(BEATS);
