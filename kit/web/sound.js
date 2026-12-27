// Sounds put together while the game runs: an edge, a body and a tail, each from its own pile of recordings. No dependencies.

/** Every clip once before any comes back, and never the same twice in a row. */
export class Pile {
  left = [];
  constructor(count, random = Math.random) { Object.assign(this, { count, random }); }
  draw() {
    if (!this.left.length) {
      this.left = Array.from({ length: this.count }, (_, i) => i);
      for (let i = this.count - 1; i > 0; i--) { const j = Math.floor(this.random() * (i + 1)); [this.left[i], this.left[j]] = [this.left[j], this.left[i]]; }
      if (this.count > 1 && this.left.at(-1) === this.last) this.left.unshift(this.left.pop());
    }
    return this.last = this.left.pop();
  }
}

/**
 * Which clips one event plays. `parts`: [{ pile, loud = 1, size = 1, late = 0, chance = 1 }]; `piles`: name to Pile.
 * `force` 0 to 1: a touch is softer and duller, and leaves out what needs strength (`from: 0.6`).
 * Returns [{ pile, clip, loud, rate, late }], plain data for a test.
 */
export function choose(parts, piles, { force = 0.8, random = Math.random } = {}) {
  const between = (low, high) => low + random() * (high - low);
  return parts.filter(it => force >= (it.from ?? 0) && random() < (it.chance ?? 1) && piles[it.pile]).map(it => ({
    pile: it.pile, clip: piles[it.pile].draw(), late: (it.late ?? 0) + (it.late ? between(0, 0.012) : 0),
    loud: (it.loud ?? 1) * (0.35 + 0.65 * force) * between(0.75, 1), rate: between(0.93, 1.07) / (it.size ?? 1) * (0.94 + 0.08 * force),
  }));
}

/**
 * Plays them, and never stops the game: what cannot be heard is left out, and `trouble` says why. `files` is the sounds.json of
 * `game-mcp sound make`, `folder` where it lies; every clip has its blow at `lands` seconds. A browser needs a click or key first.
 *   const sounds = new Sounds(await (await fetch('sounds/sounds.json')).json(), { folder: 'sounds/' });
 */
export class Sounds {
  buffers = new Map(); voices = []; trouble = '';
  constructor(files, { folder = '', lands = 0.03, max = 24, mixer = null, make = () => new AudioContext(), random = Math.random, touched = () => navigator.userActivation?.hasBeenActive ?? true } = {}) {
    Object.assign(this, { files, folder, lands, max, mixer, make, random, touched });
    this.piles = Object.fromEntries(Object.entries(files).map(([name, all]) => [name, new Pile(all.length, random)]));
  }
  /** A context that runs. A browser may interrupt one for good, as after a call: then a new one. */
  wake() { return this.waking ??= this.#wake().finally(() => { this.waking = null; }); } // one for all that play at once
  async #wake() {
    for (let i = 0; i < 2; i++) {
      if (!this.audio || this.audio.state === 'closed') { this.audio = this.make(); this.voices = []; this.#mix(); }
      if (this.audio.state === 'running') return this.audio;
      await Promise.race([this.audio.resume().catch(() => {}), new Promise(done => setTimeout(done, 400))]);
      if (this.audio.state === 'running') return this.audio;
      if (!this.touched()) throw new Error('no click or key yet');
      this.audio.close().catch(() => {}); this.audio = null;
    }
    throw new Error('the browser gives no sound now');
  }
  /** One volume, and nothing above full. More volumes, echo, places: mixer.js. */
  #mix() {
    if (this.mixer) return this.mixer.build(this.audio);
    const { audio } = this, limit = this.out = audio.createDynamicsCompressor();
    for (const [name, value] of [['threshold', -14], ['knee', 6], ['ratio', 8], ['attack', 0.002], ['release', 0.08]]) limit[name].value = value;
    this.level = audio.createGain(); this.level.gain.value = this.volume;
    limit.connect(this.level).connect(audio.destination);
  }
  volume = 1;
  setVolume(to) { this.volume = to; if (this.level) this.level.gain.value = to; } // without a mixer
  buffer(pile, clip) {
    const key = `${pile} ${clip}`;
    if (!this.buffers.has(key)) {
      // Decoding needs no running context, and a clip that failed is asked for again.
      this.decoder ??= new OfflineAudioContext(1, 1, 44100);
      const one = fetch(this.folder + this.files[pile][clip]).then(it => { if (!it.ok) throw new Error(`${it.status}`); return it.arrayBuffer(); }).then(it => this.decoder.decodeAudioData(it));
      one.catch(() => this.buffers.delete(key)); this.buffers.set(key, one);
    }
    return this.buffers.get(key);
  }
  #clip(pile, clip) { return this.buffer(pile, clip).catch(it => { this.trouble = `${this.files[pile][clip]}: ${it.message}`; }); }
  /** Before the first fight, a few at a time. */
  async ready(names = Object.keys(this.piles)) {
    const all = names.flatMap(it => Array.from({ length: this.piles[it].count }, (_, i) => [it, i]));
    await Promise.all(Array.from({ length: 6 }, async () => { while (all.length) await this.#clip(...all.shift()); }));
  }
  /** What is playing on a bus goes away softly. */
  quiet(bus, long = 1) {
    const now = this.audio?.currentTime ?? 0;
    for (const it of this.voices) if (it.bus === bus && it.ends > now + long) { it.gain.gain.setTargetAtTime(0, now, long / 4); it.source.stop(now + long); it.ends = now + long; }
  }
  /**
   * `wait`: seconds until the blow lands in the animation. `pan` -1 left to 1 right. `fade`: seconds to come and to go, for wind and rain.
   * With a mixer also `bus`, `dull` (hertz: nothing above) and `echo`: see `heard` in mixer.js. `into`: a node of your own.
   */
  async play(parts, { wait = 0, pan = 0, loud = 1, force, bus = 'effects', dull, echo, fade = 0, into } = {}) {
    const asked = performance.now(), all = choose(parts, this.piles, { force, random: this.random });
    const [audio, ...loaded] = await Promise.all([this.wake().catch(it => { this.trouble = it.message; }), ...all.map(it => this.#clip(it.pile, it.clip))]);
    const chosen = all.filter((_, i) => loaded[i]), clips = loaded.filter(it => it);
    if (!audio || !chosen.length) return [];
    const now = audio.currentTime, starts = chosen.map(it => now - (performance.now() - asked) / 1000 + wait + it.late - this.lands / it.rate);
    // Loaded too late: all of it comes later, together.
    const later = Math.max(0, now - this.lands - Math.min(...starts));
    if (later > 1) return []; // a blow from long ago is worse than none
    this.voices = this.voices.filter(it => it.ends > now);
    chosen.forEach((it, i) => {
      const short = this.voices.filter(one => one.bus === 'effects');
      if (short.length >= this.max) { short[0].source.stop(); this.voices.splice(this.voices.indexOf(short[0]), 1); } // the oldest goes first
      const source = audio.createBufferSource(), gain = audio.createGain(), side = audio.createStereoPanner(), at = starts[i] + later;
      source.buffer = clips[i]; source.playbackRate.value = it.rate; gain.gain.value = it.loud * loud; side.pan.value = pan;
      source.connect(gain).connect(side).connect(into ?? this.mixer?.way(bus, { dull, echo }) ?? this.out);
      const ends = at + clips[i].duration / it.rate;
      if (fade) { const soft = Math.max(0, Math.min(fade, (ends - now) / 2)); gain.gain.setValueAtTime(0, now); gain.gain.linearRampToValueAtTime(it.loud * loud, now + soft); gain.gain.setValueAtTime(it.loud * loud, ends - soft); gain.gain.linearRampToValueAtTime(0, ends); }
      source.start(Math.max(at, now), Math.max(0, (now - at) * it.rate));
      it.seconds = ends - now; this.voices.push({ source, gain, bus, ends });
    });
    return chosen;
  }
}
