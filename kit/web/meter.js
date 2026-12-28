// How loud each kind of sound really is after the mixer, worked out without playing it: for those who cannot hear, and faster
// than those who can. It found steps as loud as a rifle, and cries louder than the sword. For sound.js.

import { Sounds } from './sound.js';

/** Files that were loaded once, for all measurements. */
const known = new Map();

/**
 * `does(sounds)` plays something, as the game does. Returns { loud, from, to, peak }: the loudest 50 ms in dB below full, the
 * middle of `times` tries and their range, and the highest sample; above 1 it would be cut.
 */
export async function measure(files, does, { folder = '', mixer = () => null, times = 5, seconds = 2 } = {}) {
  const found = [];
  for (let k = 0; k < times; k++) {
    const audio = new OfflineAudioContext(2, 44100 * seconds, 44100), playing = [];
    Object.defineProperty(audio, 'state', { value: 'running' });
    const sounds = new Sounds(files, { folder, mixer: mixer(), make: () => audio }), play = sounds.play.bind(sounds);
    if (!known.has(files)) known.set(files, new Map());
    sounds.buffers = known.get(files); sounds.play = (...it) => { const one = play(...it); playing.push(one); return one; };
    await does(sounds); await Promise.all(playing);
    const heard = await audio.startRendering(), ears = [0, 1].map(it => heard.getChannelData(it)), part = 2205;
    let loud = 0, peak = 0;
    for (const ear of ears) for (let i = 0; i < ear.length; i += part) {
      let sum = 0;
      for (let j = i; j < Math.min(ear.length, i + part); j++) { sum += ear[j] ** 2; peak = Math.max(peak, Math.abs(ear[j])); }
      loud = Math.max(loud, Math.sqrt(sum / part));
    }
    found.push({ loud: 20 * Math.log10(loud + 1e-6), peak });
  }
  const louds = found.map(it => it.loud).sort((a, b) => a - b), round = it => Math.round(it * 10) / 10;
  return { loud: round(louds[times >> 1]), from: round(louds[0]), to: round(louds.at(-1)), peak: Math.max(...found.map(it => it.peak)) };
}

/**
 * Is the mix in order? `kinds`: { explosion: s => ..., blow: ..., cry: ..., step: ... }, the loudest first. Returns
 * [{ name, loud, peak, wrong }]: `wrong` says what is louder than the one before it, not heard at all, or cut.
 */
export async function mix(files, kinds, how) {
  const all = [];
  for (const [name, does] of Object.entries(kinds)) all.push({ name, ...await measure(files, does, how) });
  return all.map((it, i) => {
    const before = all[i - 1];
    const wrong = it.loud < -60 ? 'not heard' : it.peak > 1 ? 'too loud: it is cut' : before && it.loud > before.loud + 1 ? `louder than ${before.name}` : null;
    return { ...it, wrong };
  });
}
