// The band, made of sine waves: metal rings in tones that do not fit each other, a drum falls in tone.
import { Ahead } from './beat.js';
import { TONES, drums } from './gong-rules.js';

export class Band {
  constructor() {
    this.audio = new AudioContext(); this.out = this.audio.createDynamicsCompressor(); this.out.connect(this.audio.destination); this.lines = [];
  }
  /** `began`: the second of the audio at which the song starts. */
  play(began, { notes = [], clicks = [] }) {
    const line = (list, sound) => this.lines.push(new Ahead(list.map(it => began + it.time), (time, i) => sound(time, list[i])));
    line(notes, (time, { tone }) => this.#metal(time, TONES[tone], 0.2, 0.9));
    line(clicks, time => this.#metal(time, 1200, 0.3, 0.08));
    if (notes.length) line(drums, (time, { kind }) => {
      if (kind === 'gong') this.#metal(time, 82, 0.5, 4); else if (kind === 'low') this.#drum(time, 130, 0.5); else if (kind === 'high') this.#drum(time, 260, 0.3); else this.#drum(time, 520, 0.07);
    });
    this.update();
  }
  update() { for (const it of this.lines) it.update(this.audio.currentTime); }
  stop() { this.lines = []; if (this.audio.state !== 'closed') this.audio.close(); }

  #wave(time, tone, loud, long, bend = tone) {
    const wave = this.audio.createOscillator(), level = this.audio.createGain();
    wave.frequency.setValueAtTime(tone, time); if (bend !== tone) wave.frequency.exponentialRampToValueAtTime(bend, time + long * 0.6);
    level.gain.setValueAtTime(0, time); level.gain.linearRampToValueAtTime(loud, time + 0.003); level.gain.exponentialRampToValueAtTime(0.0005, time + long);
    wave.connect(level).connect(this.out); wave.start(time); wave.stop(time + long);
  }
  #metal(time, tone, loud, long) { [[1, 1, 1], [2.76, 0.35, 0.5], [5.4, 0.16, 0.25], [1.006, 0.6, 0.9]].forEach(([by, part, rest]) => this.#wave(time, tone * by, loud * part, long * rest)); }
  #drum(time, tone, loud) { this.#wave(time, tone, loud, 0.22, tone * 0.45); }
}
