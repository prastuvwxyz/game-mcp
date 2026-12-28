// Music that follows the game: another part at the next bar, layers up and down. Made by `game-mcp music make`. Needs sound.js.
//   const music = new Music(await (await fetch('music/music.json')).json(), sounds, { folder: 'music/' });
//   await music.ready();   music.play('calm');   music.play('fight');   music.layer('drums', 0.3);   music.play('win');

/** How long before its time a part is handed to the audio, in seconds. A hidden page wakes a timer once a second. */
const AHEAD = 1.2;

export class Music {
  buffers = new Map(); layers = new Map(); now = null; next = null; wanted = null; trouble = '';
  /** `kind`: 'ogg' when the .wav files were pressed together. `every`: milliseconds between two looks at the clock; 0: call `update` yourself. */
  constructor(list, sounds, { folder = '', kind = 'wav', every = 100 } = {}) {
    Object.assign(this, { list, sounds, folder, kind });
    if (every) this.timer = setInterval(() => this.update(), every);
  }
  /** Loads these parts, or all. */
  async ready(parts = Object.keys(this.list.parts)) {
    const decoder = new OfflineAudioContext(2, 1, 44100), files = parts.flatMap(it => Object.values(this.list.parts[it].layers));
    await Promise.all(files.filter(it => !this.buffers.has(it)).map(async file => {
      try {
        const got = await fetch(this.folder + file.replace(/wav$/, this.kind));
        if (!got.ok) throw new Error(`${got.status}`);
        this.buffers.set(file, await decoder.decodeAudioData(await got.arrayBuffer()));
      } catch (it) { this.trouble = `${file}: ${it.message}`; }
    }));
  }
  /** At the next bar, or at once when nothing plays. A part that is heard `once` goes back to the one before, or is followed by nothing. `at`: 'end' waits until the part is over. */
  play(part, { at = 'bar' } = {}) {
    if (!this.list.parts[part]) throw new Error(`there is no part ${part}`);
    if (this.wanted?.part === part || !this.wanted && this.now?.part === part) return;
    this.wanted = part === this.now?.part ? null : { part, at };
    if (this.next && this.next.part !== part) { this.#stop(this.next, 0, 0.01); this.next = null; }
    this.update();
  }
  /** Louder or softer, 1 is as it was made: the drums away while the player hides. It stays so in every part. */
  layer(name, to, long = 0.8) { this.#layer(name).to = to; this.#layer(name).gain?.gain.setTargetAtTime(to, this.audio.currentTime, long / 3); }
  stop(long = 1.5) { for (const it of [this.now, this.next]) if (it) this.#stop(it, this.audio.currentTime, long); this.now = this.next = this.wanted = null; }
  /** The beat that is heard, counted from the start of the part: put a blow or a light on it. */
  get at() {
    if (!this.now || !this.audio) return null;
    const beat = Math.max(0, (this.audio.currentTime - this.now.begins) * this.list.bpm / 60);
    return { part: this.now.part, beat, bar: Math.floor(beat / this.list.beats) + 1 };
  }
  /** Seconds until the next beat: `sounds.play(parts, { wait: music.wait() })` lets something land on it. */
  wait(beats = 1) { const it = this.at, long = beats * 60 / this.list.bpm; return it ? long - (this.audio.currentTime - this.now.begins) % long : 0; }

  update() {
    const { audio } = this.sounds;
    if (!audio || audio.state !== 'running') return;
    if (audio !== this.audio) this.#begin(audio);
    const now = audio.currentTime;
    if (this.next && now >= this.next.begins) { this.now = this.next; this.next = null; }
    if (!this.now) { if (this.wanted) { this.now = this.#start(this.wanted.part, now + 0.06); this.wanted = null; } return; }
    const ends = this.now.begins + this.list.parts[this.now.part].seconds, bar = this.list.beats * 60 / this.list.bpm;
    if (this.wanted && !this.next) {
      const begins = this.wanted.at === 'end' ? ends : this.now.begins + Math.max(1, Math.ceil((now + 0.05 - this.now.begins) / bar)) * bar;
      if (begins > now + AHEAD + bar) return;
      const once = this.list.parts[this.wanted.part].once, back = this.now.back ?? this.now.part;
      this.next = this.#start(this.wanted.part, begins); if (once) this.next.back = back;
      // What rings goes on ringing into the first beat, and no further: behind it stands the next bar of the old part.
      if (begins < ends - 0.01) this.#stop(this.now, begins, 0.12);
      this.wanted = null;
    } else if (!this.next && ends - now < AHEAD) {
      const after = this.list.parts[this.now.part].once ? this.now.back : this.now.part;
      if (after) this.next = this.#start(after, ends); else if (now >= ends) this.now = null; // a win with nothing before it: then it is quiet
    }
  }
  /** A new context, the first or after a call: nothing of the old one plays. */
  #begin(audio) {
    if (this.now) this.wanted ??= { part: this.now.back ?? this.now.part, at: 'bar' };
    this.audio = audio; this.now = this.next = null;
    for (const it of this.layers.values()) it.gain = null;
  }
  #layer(name) {
    if (!this.layers.has(name)) this.layers.set(name, { to: 1, gain: null });
    const it = this.layers.get(name);
    if (!it.gain && this.audio) { it.gain = this.audio.createGain(); it.gain.gain.value = it.to; it.gain.connect(this.sounds.mixer?.buses.music.gain ?? this.sounds.out); }
    return it;
  }
  #start(part, begins) {
    const voices = [];
    for (const [name, file] of Object.entries(this.list.parts[part].layers)) {
      const buffer = this.buffers.get(file);
      if (!buffer) continue;
      const source = this.audio.createBufferSource(), gain = this.audio.createGain();
      source.buffer = buffer; source.connect(gain).connect(this.#layer(name).gain); source.onended = () => gain.disconnect(); source.start(begins); voices.push({ source, gain });
    }
    return { part, begins, voices };
  }
  #stop(it, at, long) { for (const { source, gain } of it.voices) { gain.gain.setTargetAtTime(0, at, long / 3); source.stop(at + long * 2); } }
}
