// Sounds put together while the game runs: an edge, a body and a tail, each from its own pile of recordings (piles.js).

import { Pile, choose } from './piles.js';

/**
 * Plays them, and never stops the game: what cannot be heard is left out, and `trouble` says why. `files` is the sounds.json of
 * `game-mcp sound make`, `folder` where it lies; every clip has its blow at `lands` seconds. A browser needs a click or key first.
 *   const sounds = new Sounds(await (await fetch('sounds/sounds.json')).json(), { folder: 'sounds/' });
 */
export class Sounds {
  buffers = new Map(); loaded = new Set(); voices = []; asked = new Set(); trouble = '';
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
      one.then(() => this.loaded.add(key), () => this.buffers.delete(key)); this.buffers.set(key, one);
    }
    return this.buffers.get(key);
  }
  #clip(pile, clip) { return this.buffer(pile, clip).catch(it => { this.trouble = `${this.files[pile][clip]}: ${it.message}`; }); }
  /** Await it before the game begins: one clip of each pile, so that nothing waits. The others load meanwhile; `rest` is done when all are there. */
  async ready(names = Object.keys(this.piles)) {
    const load = all => Promise.all(Array.from({ length: 6 }, async () => { while (all.length) await this.#clip(...all.shift()); }));
    const all = names.flatMap(it => Array.from({ length: this.piles[it].count }, (_, i) => [it, i]));
    await load(all.filter(it => it[1] === 0));
    this.rest = load(all.filter(it => it[1] > 0));
  }
  /** What plays on a bus, or `as` this name, goes away softly. */
  quiet(name, long = 1) {
    for (const it of this.asked) if (it.bus === name || it.as === name) it.isOver = true; // it was about to begin
    const now = this.audio?.currentTime ?? 0;
    for (const it of this.voices) if ((it.bus === name || it.as === name) && it.ends > now + long) { it.gain.gain.setTargetAtTime(0, now, long / 4); it.source.stop(now + long); it.ends = now + long; }
  }
  /**
   * `wait`: seconds until the blow lands in the animation. `pan` -1 left to 1 right. `fade`: seconds to come and to go, for wind and rain.
   * With a mixer also `bus`, `dull` (hertz: nothing above) and `echo`: see `heard` in mixer.js. `into`: a node of your own.
   */
  async play(parts, { wait = 0, pan = 0, loud = 1, force, bus = 'effects', dull, echo, fade = 0, into, as } = {}) {
    const asked = performance.now(), all = choose(parts, this.piles, { force, random: this.random }), has = (pile, clip) => this.loaded.has(`${pile} ${clip}`);
    // A clip that is not there yet comes too late: take one that is.
    for (const it of all) if (!has(it.pile, it.clip)) { const other = this.files[it.pile].findIndex((_, i) => has(it.pile, i)); if (other >= 0) it.clip = other; }
    const me = { bus, as }; this.asked.add(me);
    const [audio, ...loaded] = await Promise.all([this.wake().catch(it => { this.trouble = it.message; }), ...all.map(it => this.#clip(it.pile, it.clip))]);
    const chosen = all.filter((_, i) => loaded[i]), clips = loaded.filter(it => it);
    this.asked.delete(me);
    if (!audio || !chosen.length || me.isOver) return [];
    const now = audio.currentTime, starts = chosen.map(it => now - (performance.now() - asked) / 1000 + wait + it.late - this.lands / it.rate);
    // Loaded too late: all of it later.
    const later = Math.max(0, now - this.lands - Math.min(...starts));
    if (later > 1) return []; // a blow from long ago is worse than none
    this.voices = this.voices.filter(it => it.ends > now);
    chosen.forEach((it, i) => {
      const short = this.voices.filter(one => one.bus === 'effects');
      if (short.length >= this.max) { short[0].gain.gain.setTargetAtTime(0, now, 0.01); short[0].source.stop(now + 0.05); this.voices.splice(this.voices.indexOf(short[0]), 1); } // the oldest goes first
      const source = audio.createBufferSource(), gain = audio.createGain(), side = audio.createStereoPanner(), at = starts[i] + later;
      source.buffer = clips[i]; source.playbackRate.value = it.rate; gain.gain.value = it.loud * loud; side.pan.value = pan;
      let last = source.connect(gain).connect(side);
      const ends = at + clips[i].duration / it.rate;
      if (fade) { // on a gain of its own, or `quiet` would be undone by the fade
        const soft = Math.max(0, Math.min(fade, (ends - now) / 2)), slow = audio.createGain(); last = last.connect(slow);
        slow.gain.setValueAtTime(0, now); slow.gain.linearRampToValueAtTime(1, now + soft); slow.gain.setValueAtTime(1, ends - soft); slow.gain.linearRampToValueAtTime(0, ends);
      }
      last.connect(into ?? this.mixer?.way(bus, { dull, echo }) ?? this.out);
      source.start(Math.max(at, now), Math.max(0, (now - at) * it.rate));
      it.seconds = ends - now; this.voices.push({ source, gain, bus, as, ends });
    });
    return chosen;
  }
}
