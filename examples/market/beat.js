// Time for rhythm games: the loudspeaker is the clock, never the number of frames. Guide: rhythm.

/**
 * Seconds of the song that are heard at a moment. `audio`: an AudioContext.
 *   const clock = songClock(audio); source.start(clock.start());   // begins a little later, so nothing is cut
 *   clock.at()                   // for the picture
 *   clock.at(event.timeStamp)    // for a key: when it went down, not when the frame came to look
 * `late`: how much later than measured this player hears and presses, in seconds, from `lateness`. Bluetooth is 0.1 to 0.3.
 */
export function songClock(audio, { late = 0, now = () => performance.now() } = {}) {
  let began = null;
  return {
    late,
    start(wait = 0.1) { began = audio.currentTime + wait; return began; },
    /** Moment in milliseconds, as in event.timeStamp and requestAnimationFrame. */
    at(moment = now()) {
      if (began === null) return -Infinity;
      const heard = audio.getOutputTimestamp?.() ?? {};
      // Before the first sound some browsers answer 0; then the clock of the audio itself has to do.
      const seconds = heard.performanceTime > 0 ? heard.contextTime + (moment - heard.performanceTime) / 1000 : audio.currentTime - (audio.outputLatency || audio.baseLatency || 0) + (moment - now()) / 1000;
      return seconds - began - this.late;
    },
  };
}

/** Beats and seconds of a song that changes its speed: `changes` [{ beat: 0, bpm: 120 }, { beat: 32, bpm: 90 }], `first`: second of beat 0. */
export function tempo(changes, first = 0) {
  if (changes[0]?.beat !== 0 || changes.some((it, i) => !(it.bpm > 0) || (i && it.beat <= changes[i - 1].beat))) throw new Error('changes begin at beat 0, go up, and have a bpm above 0');
  const parts = [];
  for (const { beat, bpm } of changes) { const last = parts.at(-1); parts.push({ beat, long: 60 / bpm, time: last ? last.time + (beat - last.beat) * last.long : first }); }
  const part = (key, value) => parts.findLast(it => it[key] <= value) ?? parts[0];
  return {
    time(beat) { const it = part('beat', beat); return it.time + (beat - it.beat) * it.long; },
    beat(time) { const it = part('time', time); return it.beat + (time - it.time) / it.long; },
  };
}

/** Seconds to either side, best first. */
export const WINDOWS = [{ name: 'perfect', within: 0.045, points: 1 }, { name: 'good', within: 0.09, points: 0.6 }, { name: 'ok', within: 0.135, points: 0.2 }];

/** Which note a key meant, and how well. `notes`: [{ time, lane }] in seconds. */
export class Judge {
  #open; #points = 0;
  constructor(notes, windows = WINDOWS) {
    this.windows = windows; this.last = windows.at(-1).within; this.total = notes.length;
    this.combo = 0; this.best = 0; this.errors = []; this.counts = Object.fromEntries([...windows.map(it => [it.name, 0]), ['miss', 0]]);
    this.#open = notes.toSorted((a, b) => a.time - b.time);
  }
  /** A key at `time` takes the earliest open note of its lane that is near enough. null: no note there, nothing happens. error above 0: too late. */
  press(time, lane = 0) {
    const at = this.#open.findIndex(it => it.lane === undefined || it.lane === lane ? Math.abs(time - it.time) <= this.last : false);
    if (at < 0) return null;
    const [note] = this.#open.splice(at, 1), error = time - note.time, { name, points } = this.windows.find(it => Math.abs(error) <= it.within);
    this.#points += points; this.counts[name]++; this.errors.push(error); this.best = Math.max(this.best, ++this.combo);
    return { note, name, error };
  }
  /** Call it every frame: the notes that are over and were not hit. */
  missed(time) {
    const over = this.#open.filter(it => time - it.time > this.last);
    if (over.length) { this.#open = this.#open.filter(it => !over.includes(it)); this.counts.miss += over.length; this.combo = 0; }
    return over;
  }
  /** 0 to 1 of all notes, so it only grows. */
  get score() { return this.total ? this.#points / this.total : 0; }
  get isOver() { return this.#open.length === 0; }
}

/** From the errors of a quiet test (16 clicks or more): how late this player is, or null when they are too far apart to tell. Add it to `clock.late`. */
export function lateness(errors, { least = 8, spread = 0.04 } = {}) {
  if (errors.length < least) return null;
  const middle = list => { const sorted = list.toSorted((a, b) => a - b), half = sorted.length >> 1; return sorted.length % 2 ? sorted[half] : (sorted[half - 1] + sorted[half]) / 2; };
  const late = middle(errors);
  return middle(errors.map(it => Math.abs(it - late))) > spread ? null : late;
}

/** Hands sounds to the audio a little before their time: a timer alone is up to 20 ms off. Call `update` every frame, and every 100 ms in a hidden page. */
export class Ahead {
  #next = 0;
  /** `times`: seconds of the audio, going up. `play(time, index)` calls source.start(time). */
  constructor(times, play, window = 0.2) { this.times = times; this.play = play; this.window = window; }
  update(now) { for (; this.times[this.#next] < now + this.window; this.#next++) this.play(this.times[this.#next], this.#next); }
}
