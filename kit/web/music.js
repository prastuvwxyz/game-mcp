// Music that follows the game: another part at the next bar, layers up and down. Made by `game-mcp music make`. Needs sound.js.
//   const music = new Music(await (await fetch('music/music.json')).json(), sounds, { folder: 'music/' });
//   await music.ready();   music.play('calm');   music.play('fight');   music.play('win');
//   music.build(['low', 'chords', 'drums', 'tune'], combo / 20);   music.dull(health < 0.3 ? 900 : 20000);
//   sounds.play(parts, { wait: music.wait(0.5) });   // the last blow falls on the beat

/** How long before its time a part is handed to the audio, in seconds. A hidden page wakes a timer once a second. */
const AHEAD = 1.2;

export class Music {
  buffers = new Map(); loading = new Map(); layers = new Map(); now = null; next = null; wanted = null; trouble = '';
  /** `kind`: 'ogg' when the .wav files were pressed together. `every`: milliseconds between two looks at the clock; 0: call `update` yourself. */
  constructor(list, sounds, { folder = '', kind = 'wav', every = 100 } = {}) {
    Object.assign(this, { list, sounds, folder, kind });
    if (every) this.timer = setInterval(() => this.update(), every);
  }
  /** Loads these parts, or all. */
  async ready(parts = Object.keys(this.list.parts)) {
    const files = this.#with(parts).flatMap(it => Object.values(this.list.parts[it].layers));
    await Promise.all(files.map(it => this.#load(it)));
  }
  /** Asked for twice, it is loaded once; what failed may be asked for again. */
  #load(file) {
    this.decoder ??= new OfflineAudioContext(2, 1, 44100);
    if (!this.loading.has(file)) this.loading.set(file, fetch(this.folder + file.replace(/wav$/, this.kind))
      .then(got => { if (!got.ok) throw new Error(`${got.status}`); return got.arrayBuffer(); }).then(it => this.decoder.decodeAudioData(it)).then(it => { this.buffers.set(file, it); })
      .catch(it => { this.trouble = `${file}: ${it.message}`; this.loading.delete(file); }));
    return this.loading.get(file);
  }
  /** Loads these parts and what follows them. */
  #with(parts) { const all = new Set(parts); for (const it of all) if (this.list.parts[it]?.then) all.add(this.list.parts[it].then); return [...all]; }
  /** At the next bar, or at once when nothing plays. A part that is heard `once` goes back to the one before, or is followed by nothing. `at`: 'end' waits until the part is over. */
  play(part, { at = 'bar' } = {}) {
    if (!this.list.parts[part]) throw new Error(`there is no part ${part}`);
    if (this.wanted?.part === part || !this.wanted && this.now?.of === part) return;
    this.wanted = part === this.now?.of ? null : { part, at };
    if (this.next && this.next.of !== part) { this.#stop(this.next, 0, 0.01); this.next = null; }
    this.update();
  }
  /** Louder or softer, 1 is as it was made: the drums away while the player hides. It stays so in every part. */
  layer(name, to, long = 0.8) { this.#layer(name).to = to; this.#layer(name).gain?.gain.setTargetAtTime(to, this.audio.currentTime, long / 3); }
  /** The more there is of something, the more play: 0 is only the first of these layers, 1 all of them. For a combo, or enemies that are left. */
  build(names, share, long = 1.2) { names.forEach((name, i) => { const to = i ? Math.min(1, Math.max(0, share * (names.length - 1) - i + 1)) : 1; if (this.layers.get(name)?.to !== to) this.layer(name, to, long); }); }
  /** Nothing above so many hertz, as if under water: little health, a pause. 20000 opens it again. */
  dull(hertz, long = 0.6) { if (hertz === this.edge) return; this.edge = hertz; this.filter?.frequency.setTargetAtTime(hertz, this.audio.currentTime, long / 3); }
  edge = 20000;
  stop(long = 1.5) { for (const it of [this.now, this.next]) if (it) this.#stop(it, this.audio.currentTime, long); this.now = this.next = this.wanted = null; }
  /** The beat that is heard, counted from the start of the part: put a blow or a light on it. */
  get at() {
    if (!this.now || !this.audio) return null;
    const beat = Math.max(0, (this.audio.currentTime - this.now.begins) * this.list.bpm / 60);
    return { part: this.now.of, beat, bar: Math.floor(beat / this.list.beats) + 1 };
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
      const once = this.list.parts[this.wanted.part].once, back = this.now.back ?? this.now.of;
      this.next = this.#start(this.wanted.part, begins); if (once) this.next.back = back;
      // What rings goes on ringing into the first beat, and no further: behind it stands the next bar of the old part.
      if (begins < ends - 0.01) this.#stop(this.now, begins, 0.12);
      this.wanted = null;
    } else if (!this.next && ends - now < AHEAD) {
      const { once, then } = this.list.parts[this.now.part], after = once ? this.now.back : then ?? this.now.part;
      if (after) this.next = this.#start(after, ends, once ? after : this.now.of); else if (now >= ends) this.now = null; // a win with nothing before it: then it is quiet
    }
  }
  /** A new context, the first or after a call: nothing of the old one plays. */
  #begin(audio) {
    if (this.now) this.wanted ??= { part: this.now.back ?? this.now.of, at: 'bar' };
    this.audio = audio; this.now = this.next = null;
    this.filter = audio.createBiquadFilter(); this.filter.type = 'lowpass'; this.filter.Q.value = 0.5; this.filter.frequency.value = this.edge; this.filter.connect(this.sounds.mixer?.buses.music.gain ?? this.sounds.out);
    for (const it of this.layers.values()) it.gain = null;
  }
  #layer(name) {
    if (!this.layers.has(name)) this.layers.set(name, { to: 1, gain: null });
    const it = this.layers.get(name);
    if (!it.gain && this.audio) { it.gain = this.audio.createGain(); it.gain.gain.value = it.to; it.gain.connect(this.filter); }
    return it;
  }
  /** `of`: what the game asked for; a part that follows it by itself still counts as that. */
  #start(part, begins, of = part) {
    const voices = [];
    for (const [name, file] of Object.entries(this.list.parts[part].layers)) {
      const buffer = this.buffers.get(file);
      if (!buffer) continue;
      const source = this.audio.createBufferSource(), gain = this.audio.createGain();
      source.buffer = buffer; source.connect(gain).connect(this.#layer(name).gain); source.onended = () => gain.disconnect(); source.start(begins); voices.push({ source, gain });
    }
    return { part, of, begins, voices };
  }
  #stop(it, at, long) { for (const { source, gain } of it.voices) { gain.gain.setTargetAtTime(0, at, long / 3); source.stop(at + long * 2); } }
}
